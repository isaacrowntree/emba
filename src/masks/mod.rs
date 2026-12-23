//! Mask sources (ADR 0033): where a mask of something in a picture comes from, behind one call,
//! [`mask`]. A source says which [`Concept`]s it offers; the first that has an answer gives it, and
//! one still working on a better answer marks the one given as provisional.
//!
//! Built in, best first:
//! - **person** (`birefnet+vision`): BiRefNet's cut-out ([`cutout`], the `person-cutout`
//!   component) kept to where Apple Vision sees people, grown along their limbs ([`combine`]);
//! - **vision**: Apple Vision's accurate person segmentation (macOS);
//! - **birefnet**: the cut-out alone, as [`Concept::Subject`] (everything the picture is about,
//!   people or not).
//!
//! Other code adds its own with [`register`] (a face-retouch tool's face and skin masks, a sky or
//! sea for straightening): registered sources come before the built-in ones. Nothing here knows
//! about photos or edits: a source gets a picture (upright, as it's shown) and gives a grey mask
//! (0…255) at any size, read by fractions.

pub mod combine;
pub mod cutout;
pub mod fake;
pub mod onnx;
pub mod who;

use image::{GrayImage, RgbImage};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// What a mask is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Concept {
    /// People, each whole: hair, hands, clothes.
    Person,
    /// Whatever the picture is about (salient foreground), people or not.
    Subject,
    Face,
    Skin,
    Sky,
    Water,
}

/// A source's answer for one picture and concept.
pub enum Answer {
    /// The mask (0…255, any size).
    Mask(GrayImage),
    /// Looked: there's none of it in the picture.
    Nothing,
    /// Being worked out ([`on_landed`] says when it's there): ask the next source meanwhile.
    Pending,
    /// Can't now (it failed this session): ask the next source; what it gives isn't kept for good.
    Failed,
    /// Can't here (not installed, not this OS): ask the next source.
    Unavailable,
}

/// Something that makes masks.
pub trait Source: Send + Sync {
    fn id(&self) -> &'static str;
    fn offers(&self, c: Concept) -> bool;
    /// `origin`: the photo the picture was made from, passed on to [`on_landed`].
    fn mask(&self, img: &RgbImage, c: Concept, origin: Option<&Path>) -> Answer;
}

/// A mask and where it came from.
pub struct Found {
    pub mask: GrayImage,
    pub source: &'static str,
    /// A better source is still working (or failed this session): show it, don't keep it.
    pub provisional: bool,
}

static REGISTERED: RwLock<Vec<Arc<dyn Source>>> = RwLock::new(Vec::new());

/// Add a source; it's asked before the built-in ones (the latest registered first).
pub fn register(s: Arc<dyn Source>) {
    REGISTERED.write().unwrap_or_else(|p| p.into_inner()).insert(0, s);
}

/// Every source, in the order they're asked.
pub fn sources() -> Vec<Arc<dyn Source>> {
    let mut v = REGISTERED.read().unwrap_or_else(|p| p.into_inner()).clone();
    v.push(Arc::new(PersonCut));
    v.push(Arc::new(VisionPerson));
    v.push(Arc::new(Cutout));
    v
}

/// The mask of `c` in `img` from the first source with an answer; None when no source offers it
/// or there's none of it in the picture (`Found::provisional` then says nothing).
pub fn mask(img: &RgbImage, c: Concept, origin: Option<&Path>) -> Option<Found> {
    mask_from(&sources(), img, c, origin).0
}

/// As [`mask`], and whether that answer is for now only: a source is still working (or failed this
/// session) and what's here, a stand-in or nothing at all, isn't to be kept.
pub fn mask_or_waiting(img: &RgbImage, c: Concept, origin: Option<&Path>) -> (Option<Found>, bool) {
    mask_from(&sources(), img, c, origin)
}

fn mask_from(sources: &[Arc<dyn Source>], img: &RgbImage, c: Concept, origin: Option<&Path>) -> (Option<Found>, bool) {
    let mut provisional = false;
    for s in sources.iter().filter(|s| s.offers(c)) {
        match s.mask(img, c, origin) {
            Answer::Mask(mask) => return (Some(Found { mask, source: s.id(), provisional }), provisional),
            Answer::Nothing => return (None, false),
            Answer::Pending | Answer::Failed => provisional = true,
            Answer::Unavailable => {}
        }
    }
    (None, provisional)
}

/// People can be found and outlined on this machine: Apple Vision, or the cut-out component's own
/// models ([`onnx`]).
pub fn finds_people() -> bool {
    vision_works() || onnx::available()
}

/// The bodies in `img`: Vision's, four ways up, else RTMO's.
pub(crate) fn bodies(img: &RgbImage) -> Option<crate::faces::heads::Seen> {
    if vision_works() {
        return crate::faces::heads::look(img, None);
    }
    if !onnx::available() {
        return None;
    }
    onnx::bodies(img).inspect_err(|e| tracing::warn!("looking for people failed ({e:#})")).ok()
}

/// Each person in `img` as a mask of their own, where this machine has SAM 3 ([`onnx`]); None: they
/// are told apart by their skeletons.
pub fn people(img: &RgbImage) -> Option<Arc<who::Who>> {
    if vision_works() || !onnx::tells_apart() {
        return None;
    }
    onnx::people(img).inspect_err(|e| tracing::warn!("telling people apart failed ({e:#})")).ok()
}

/// Apple Vision finds people here.
pub(crate) fn vision_works() -> bool {
    #[cfg(target_os = "macos")]
    return !matches!(std::env::var("EMBA_FACES").as_deref(), Ok("onnx") | Ok("off")) && crate::faces::vision::available();
    #[cfg(not(target_os = "macos"))]
    false
}

/// What decides a [`Concept::Person`] mask, for cache keys of what's made from one: changes when the
/// cut-out component is installed, updated or removed.
pub fn person_tag() -> String {
    format!("cutout={}", cutout::tag())
}

static BACKGROUND: AtomicBool = AtomicBool::new(false);

/// Slow sources work in the background (the app) instead of making the caller wait (the CLI,
/// examples, tests: the default).
pub fn work_in_background(on: bool) {
    BACKGROUND.store(on, Ordering::SeqCst);
}

pub fn background() -> bool {
    BACKGROUND.load(Ordering::SeqCst) && !waits()
}

thread_local! {
    static WAITS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run `f`, a picture that leaves Emba (an export, a share), with this thread waiting for people
/// masks even in the app, where nothing could stand in for one: without Vision a photo whose
/// cut-out is still queued would leave with its ellipses alone. With Vision, its mask stands in.
pub fn finished<R>(f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            WAITS.set(self.0);
        }
    }
    let _back = Back(WAITS.replace(!vision_works()));
    f()
}

/// This thread is making a picture that waits for its masks ([`finished`]): a stand-in held in
/// memory isn't good enough.
pub(crate) fn waits() -> bool {
    WAITS.get()
}

type Listener = Box<dyn Fn(&Path) + Send + Sync>;
static LISTENERS: Mutex<Vec<Listener>> = Mutex::new(Vec::new());

/// Call `f` with the photo whenever a pending mask for it is settled (made, or failed for good).
pub fn on_landed(f: impl Fn(&Path) + Send + Sync + 'static) {
    LISTENERS.lock().unwrap_or_else(|p| p.into_inner()).push(Box::new(f));
}

/// As [`on_landed`], called before every listener added with it: caches made from masks forget
/// the photo before anyone is told to fetch it again.
pub(crate) fn on_landed_first(f: impl Fn(&Path) + Send + Sync + 'static) {
    LISTENERS.lock().unwrap_or_else(|p| p.into_inner()).insert(0, Box::new(f));
}

pub(crate) fn landed(origin: &Path) {
    for f in LISTENERS.lock().unwrap_or_else(|p| p.into_inner()).iter() {
        f(origin);
    }
}

// ---------- the built-in sources ----------

/// Apple Vision's accurate person segmentation.
struct VisionPerson;

impl Source for VisionPerson {
    fn id(&self) -> &'static str {
        "vision"
    }
    fn offers(&self, c: Concept) -> bool {
        c == Concept::Person
    }
    #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
    fn mask(&self, img: &RgbImage, _c: Concept, _origin: Option<&Path>) -> Answer {
        match vision_person(img) {
            Some(Some(m)) => Answer::Mask(m),
            Some(None) => Answer::Nothing,
            None => Answer::Unavailable,
        }
    }
}

/// Vision's person mask: Some(None) when it finds no one, None where it can't run.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn vision_person(img: &RgbImage) -> Option<Option<GrayImage>> {
    #[cfg(target_os = "macos")]
    {
        if !vision_works() {
            return None;
        }
        let g = crate::faces::vision::person_matte(img).ok()?;
        Some(g.filter(|g| g.pixels().any(|p| p[0] > 127)))
    }
    #[cfg(not(target_os = "macos"))]
    None
}

/// BiRefNet's cut-out alone: the picture's subject.
struct Cutout;

impl Source for Cutout {
    fn id(&self) -> &'static str {
        "birefnet"
    }
    fn offers(&self, c: Concept) -> bool {
        c == Concept::Subject
    }
    fn mask(&self, img: &RgbImage, _c: Concept, origin: Option<&Path>) -> Answer {
        match cutout::get(img, origin) {
            cutout::Cut::Ready(m) => Answer::Mask(m),
            cutout::Cut::Queued => Answer::Pending,
            cutout::Cut::Failed => Answer::Failed,
            cutout::Cut::No => Answer::Unavailable,
        }
    }
}

/// People from the cut-out's outline within Vision's people ([`combine`]).
struct PersonCut;

impl Source for PersonCut {
    fn id(&self) -> &'static str {
        "birefnet+vision"
    }
    fn offers(&self, c: Concept) -> bool {
        c == Concept::Person
    }
    fn mask(&self, img: &RgbImage, _c: Concept, origin: Option<&Path>) -> Answer {
        if !cutout::available() {
            return Answer::Unavailable;
        }
        let Some(vision) = vision_person(img) else { return cut_by_pose(img, origin) };
        let Some(vision) = vision else { return Answer::Nothing };
        let cut = match cutout::get(img, origin) {
            cutout::Cut::Ready(m) => m,
            cutout::Cut::Queued => return Answer::Pending,
            cutout::Cut::Failed => return Answer::Failed,
            cutout::Cut::No => return Answer::Unavailable,
        };
        let reach = crate::faces::heads::look(img, None)
            .map(|seen| {
                crate::develop::people::reach(&crate::develop::people::bodies_of(&seen, img), img.width() as f32, img.height() as f32)
            })
            .unwrap_or_default();
        let m = combine::person(&cut, &vision, &reach);
        if m.pixels().any(|p| p[0] > 127) { Answer::Mask(m) } else { Answer::Mask(vision) }
    }
}

/// The cut-out kept to the bodies RTMO finds, where there's no Vision.
fn cut_by_pose(img: &RgbImage, origin: Option<&Path>) -> Answer {
    if !onnx::available() {
        return Answer::Unavailable;
    }
    let Some(seen) = bodies(img) else { return Answer::Failed };
    let who = people(img);
    if seen.poses.is_empty() && who.as_ref().is_none_or(|w| w.people.is_empty()) {
        return Answer::Nothing;
    }
    let cut = match cutout::get(img, origin) {
        cutout::Cut::Ready(m) => m,
        cutout::Cut::Queued => return Answer::Pending,
        cutout::Cut::Failed => return Answer::Failed,
        cutout::Cut::No => return Answer::Unavailable,
    };
    let (w, h) = (img.width() as f32, img.height() as f32);
    let reach = crate::develop::people::reach(&crate::develop::people::bodies_of(&seen, img), w, h);
    let m = combine::person(&cut, &onnx::gate(&seen, who.as_deref(), &cut), &reach);
    if m.pixels().any(|p| p[0] > 127) { Answer::Mask(m) } else { Answer::Nothing }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(&'static str, Concept, fn() -> Answer);
    impl Source for Fixed {
        fn id(&self) -> &'static str {
            self.0
        }
        fn offers(&self, c: Concept) -> bool {
            c == self.1
        }
        fn mask(&self, _: &RgbImage, _: Concept, _: Option<&Path>) -> Answer {
            (self.2)()
        }
    }

    fn src(id: &'static str, c: Concept, a: fn() -> Answer) -> Arc<dyn Source> {
        Arc::new(Fixed(id, c, a))
    }

    #[test]
    fn the_first_answer_wins_and_a_pending_one_marks_it_provisional() {
        let img = RgbImage::new(4, 4);
        let m = || Answer::Mask(GrayImage::from_pixel(4, 4, image::Luma([255])));
        let list =
            vec![src("sky-only", Concept::Sky, m), src("slow", Concept::Person, || Answer::Pending), src("quick", Concept::Person, m)];
        let f = mask_from(&list, &img, Concept::Person, None).0.expect("a mask");
        assert_eq!((f.source, f.provisional), ("quick", true));
        let list = vec![src("quick", Concept::Person, m)];
        assert!(!mask_from(&list, &img, Concept::Person, None).0.expect("a mask").provisional);
        let list = vec![src("broken", Concept::Person, || Answer::Failed), src("quick", Concept::Person, m)];
        assert!(mask_from(&list, &img, Concept::Person, None).0.expect("a mask").provisional, "a failed better source isn't kept for good");
        let list = vec![src("absent", Concept::Person, || Answer::Unavailable), src("quick", Concept::Person, m)];
        assert!(!mask_from(&list, &img, Concept::Person, None).0.expect("a mask").provisional, "an absent one changes nothing");
        let list = vec![src("empty", Concept::Person, || Answer::Nothing), src("quick", Concept::Person, m)];
        assert!(mask_from(&list, &img, Concept::Person, None).0.is_none(), "no one there is an answer");
        assert!(mask_from(&list, &img, Concept::Face, None).0.is_none(), "no source offers faces");
        let list = vec![src("slow", Concept::Person, || Answer::Pending)];
        let (f, waiting) = mask_from(&list, &img, Concept::Person, None);
        assert!(f.is_none() && waiting, "nothing to stand in: not taken for no one there");
    }

    #[test]
    fn a_finished_picture_waits_for_its_masks() {
        assert!(!waits());
        assert_eq!(finished(waits), !vision_works());
        assert!(!waits(), "only while it's made");
    }

    #[test]
    fn registered_sources_come_first() {
        register(src("faces-test", Concept::Face, || Answer::Mask(GrayImage::from_pixel(2, 2, image::Luma([200])))));
        let f = mask(&RgbImage::new(2, 2), Concept::Face, None).expect("the registered source answers");
        assert_eq!(f.source, "faces-test");
        assert_eq!(sources()[0].id(), "faces-test");
    }
}
