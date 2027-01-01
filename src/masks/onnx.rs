//! People cut out without Apple's frameworks (ADR 0033, the Windows and Linux route): BiRefNet-portrait
//! draws the outline and RTMO (a one-stage body pose model, Apache-2.0) says where people are, both
//! on the AI runtime already installed for search (CUDA, DirectML, else the CPU), so there is no
//! Python or PyTorch to download. The models are kept loaded while there's work and let go after
//! [`IDLE`].
//!
//! BiRefNet cuts out the picture's subject, person or not; RTMO's bodies keep it to people, as
//! Vision's segmentation does on a Mac ([`gate`]).

use super::who::{One, Who};
use crate::faces::heads::{Cue, Joint, Pose, Seen};
use anyhow::{Context, Result, anyhow, bail};
use half::f16;
use image::{GrayImage, Luma, RgbImage, imageops::FilterType};
use ort::session::Session;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The models: their pinned addresses, names here and SHA-256.
pub const CUT_URL: &str =
    "https://huggingface.co/onnx-community/BiRefNet-portrait-ONNX/resolve/dd7167f6a8b54ff7efc29a4c988938d79866464f/onnx/model_fp16.onnx";
pub const CUT_FILE: &str = "birefnet-portrait-fp16.onnx";
pub const CUT_SHA256: &str = "4c05930c0b6f1418d02eb1de81c46fe37638ba54f5a93adeb5c674521db10110";
pub const POSE_URL: &str = "https://huggingface.co/Xenova/RTMO-m/resolve/3aba1280472b98ee2bf663482e27e243038d23fe/onnx/model.onnx";
pub const POSE_FILE: &str = "rtmo-m.onnx";
pub const POSE_SHA256: &str = "76d82c45e5c4810baf587ecf2638d15cbf7ed196afb2055e977382532021b59e";
/// SAM 3 (SAM License) in half precision at 644 px: the picture's encoder and the decoder that finds
/// every person in it. The exports at 1008 px compute in full precision and filled a 12 GB card.
/// Its text encoder (700 MB) isn't needed: [`PERSON`] is its answer to "person".
pub const SEE_URL: &str =
    "https://huggingface.co/greenjava/sam3-onnx/resolve/5bf26e2b8230f2a0de95d3f306674322f2a3442e/fp16/vision-encoder.onnx";
pub const SEE_FILE: &str = "sam3-644-vision-encoder-fp16.onnx";
pub const SEE_SHA256: &str = "616dfb9a435a0b052f852418caf74745fa5b8b2373dbc140eb7fa730b45f4dc9";
pub const WHO_URL: &str =
    "https://huggingface.co/greenjava/sam3-onnx/resolve/5bf26e2b8230f2a0de95d3f306674322f2a3442e/fp16/decoder-text.onnx";
pub const WHO_FILE: &str = "sam3-644-decoder-fp16.onnx";
pub const WHO_SHA256: &str = "bd60a1a8bf4cd05b10c7bc5cb818ca7f1bdfc600a684ec4702da113bb1989361";
/// The licence SAM 3 comes under, which must go with it.
pub const LICENCE_URL: &str = "https://huggingface.co/greenjava/sam3-onnx/resolve/5bf26e2b8230f2a0de95d3f306674322f2a3442e/LICENSE";
pub const LICENCE_FILE: &str = "SAM-LICENSE.txt";
/// SAM 3's text features for "person": its three tokens × 256, little-endian f32.
static PERSON: &[u8] = include_bytes!("../../assets/masks/sam3-person.f32");
/// All the downloads.
pub const BYTES: u64 = 1_549_000_000;
/// What's installed, as the components list shows it (bump with either model).
pub const VERSION: &str = "2 (BiRefNet-portrait dd7167f, SAM 3 5bf26e2, RTMO-m 3aba128)";

const CUT_PX: u32 = 1024;
const POSE_PX: u32 = 640;
const SEE_PX: u32 = 644;
/// SAM 3's masks are this wide and high, and its text prompt this many tokens.
const WHO_PX: usize = 184;
const TOKENS: usize = 32;
/// SAM 3 is at least this sure of a person (measured as the ones below: 0.3 and 0.4 split one
/// dancer into more).
const PERSON_SURE: f32 = 0.5;
/// A body RTMO is at least this sure of is a person. This and the next three are measured:
/// `examples/peoplecompare.rs` on 78 club photos against a Mac's people.
const BODY_SURE: f32 = 0.5;
/// How far a body's box is grown before it bounds the cut-out (a share of the box): hair, a hand
/// or a hem past the joints the box was drawn round.
const BOX_GROW: f32 = 0.06;
/// A joint RTMO is at least this sure of is there.
const JOINT_SURE: f32 = 0.3;
/// Poses this near each other ([`apart`]) are one body seen in two turns.
const SAME_POSE: f32 = 0.12;
/// Boxes sharing this much are one body seen in two turns (partners in an embrace share less).
const SAME_BODY: f32 = 0.65;
/// A piece of the cut-out at least this much inside the bodies' boxes is theirs, whole.
const THEIRS: f32 = 0.5;
/// Models with nothing to do for this long are let go (they hold a few GB of the GPU's memory).
const IDLE: Duration = Duration::from_secs(600);

/// COCO's 17 joints, in RTMO's order.
const JOINTS: [&str; 17] = [
    "nose",
    "left_eye",
    "right_eye",
    "left_ear",
    "right_ear",
    "left_shoulder",
    "right_shoulder",
    "left_elbow",
    "right_elbow",
    "left_wrist",
    "right_wrist",
    "left_hip",
    "right_hip",
    "left_knee",
    "right_knee",
    "left_ankle",
    "right_ankle",
];

fn file(name: &str) -> PathBuf {
    crate::components::dir(super::cutout::COMPONENT).join(name)
}

/// Both models and the AI runtime are installed.
pub fn available() -> bool {
    crate::components::installed(super::cutout::COMPONENT).is_some()
        && file(CUT_FILE).is_file()
        && file(POSE_FILE).is_file()
        && crate::ml::runtime_path().is_file()
}

fn e<T: std::fmt::Display>(x: T) -> anyhow::Error {
    anyhow!("{x}")
}

/// A loaded model, and whether it is on the GPU (it can still fall back to the CPU).
struct Net {
    session: Session,
    gpu: bool,
    used: Instant,
}

static CUT: Mutex<Option<Net>> = Mutex::new(None);
static POSE: Mutex<Option<Net>> = Mutex::new(None);
static SEE: Mutex<Option<Net>> = Mutex::new(None);
static WHO: Mutex<Option<Net>> = Mutex::new(None);
static NETS: [&Mutex<Option<Net>>; 4] = [&CUT, &POSE, &SEE, &WHO];

fn load(name: &str, gpu: bool) -> Result<Net> {
    let t = Instant::now();
    let p = file(name);
    let build = |eps: Vec<ort::ep::ExecutionProviderDispatch>| -> Result<Session> {
        // Half the cores: on the CPU a cut-out takes many seconds, and the app stays usable.
        // (On the graphics card they'd only wait for it, and waiting they keep a core busy each: the picture work's.)
        let on_card = !eps.is_empty();
        let threads = if on_card { 1 } else { std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1)) };
        Session::builder(crate::ml::init_runtime()?)
            .map_err(e)?
            .with_execution_providers(eps)
            .map_err(e)?
            .with_memory_pattern(false)
            .map_err(e)?
            .with_parallel_execution(false)
            .map_err(e)?
            .with_intra_threads(threads)
            .map_err(e)?
            .with_intra_op_spinning(!on_card)
            .map_err(e)?
            .commit_from_file(&p)
            .map_err(e)
            .with_context(|| format!("loading {}", p.display()))
    };
    let (session, on) = if gpu && std::env::var("EMBA_EP").as_deref() != Ok("cpu") {
        let (on, eps) = crate::ml::gpu_providers_lean();
        match build(eps) {
            Ok(s) => (s, Some(on)),
            Err(why) => {
                tracing::warn!("{name} doesn't load on {on}, using the CPU ({why:#})");
                (build(vec![])?, None)
            }
        }
    } else {
        (build(vec![])?, None)
    };
    tracing::info!("person cut-outs: {name} loaded on {} in {} ms", on.unwrap_or("the CPU"), t.elapsed().as_millis());
    Ok(Net { session, gpu: on.is_some(), used: Instant::now() })
}

/// Run `f` with the model, loading it if needed; one that fails on the GPU (out of memory) is run
/// again on the CPU.
fn with_net<R>(slot: &Mutex<Option<Net>>, name: &str, mut f: impl FnMut(&mut Session) -> Result<R>) -> Result<R> {
    let t = Instant::now();
    let mut g = slot.lock().unwrap_or_else(|p| p.into_inner());
    let waited = t.elapsed().as_millis();
    if g.is_none() {
        *g = Some(load(name, true)?);
        start_reaper();
    }
    let Some(n) = g.as_mut() else { bail!("{name} isn't loaded") };
    n.used = Instant::now();
    let r = f(&mut n.session);
    let r = match r {
        Err(why) if n.gpu => {
            tracing::warn!("{name} failed on the GPU, using the CPU ({why:#})");
            // The GPU's memory is given back before the CPU copy loads.
            *g = None;
            let n = g.insert(load(name, false)?);
            f(&mut n.session)
        }
        r => r,
    };
    if let Some(n) = g.as_mut() {
        tracing::debug!("{name}: waited {waited} ms, ran {} ms", n.used.elapsed().as_millis());
        n.used = Instant::now();
    }
    r
}

/// Let idle models go (one watcher thread).
fn start_reaper() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            loop {
                std::thread::sleep(Duration::from_secs(30));
                for slot in NETS {
                    if let Ok(mut g) = slot.try_lock()
                        && g.as_ref().is_some_and(|n| n.used.elapsed() > IDLE)
                    {
                        *g = None;
                    }
                }
            }
        });
    });
}

/// Let the models go now (tests; quitting; before the component is replaced).
pub fn stop() {
    for slot in NETS {
        *slot.lock().unwrap_or_else(|p| p.into_inner()) = None;
    }
}

/// BiRefNet's cut-out of `img`, its size: the Mac worker's pre- and post-processing
/// (`assets/masks/birefnet_worker.py`).
pub(crate) fn cut(img: &RgbImage) -> Result<GrayImage> {
    let small = image::imageops::resize(img, CUT_PX, CUT_PX, FilterType::Lanczos3);
    let max = small.as_raw().iter().copied().max().unwrap_or(0).max(1) as f32;
    const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
    const STD: [f32; 3] = [0.229, 0.224, 0.225];
    let n = (CUT_PX * CUT_PX) as usize;
    let mut data = vec![0f32; 3 * n];
    for (i, p) in small.pixels().enumerate() {
        for c in 0..3 {
            data[c * n + i] = (p[c] as f32 / max - MEAN[c]) / STD[c];
        }
    }
    let side = CUT_PX as usize;
    let mask = with_net(&CUT, CUT_FILE, |s| {
        let input = ort::value::TensorRef::from_array_view(([1usize, 3, side, side], &data[..])).map_err(e)?;
        let out = s.run(ort::inputs!["input_image" => input]).map_err(e)?;
        let v = out["output_image"].try_extract_tensor::<f32>().map_err(e)?.1;
        spread(v, n)
    })?;
    let m = GrayImage::from_raw(CUT_PX, CUT_PX, mask).ok_or_else(|| anyhow!("the cut-out has the wrong size"))?;
    Ok(image::imageops::resize(&m, img.width(), img.height(), FilterType::Lanczos3))
}

/// The model's `n` raw values as a mask: their sigmoid, spread over 0…255.
fn spread(v: &[f32], n: usize) -> Result<Vec<u8>> {
    if v.len() != n || v.iter().any(|x| !x.is_finite()) {
        bail!("BiRefNet returned {} values, or some that aren't numbers", v.len());
    }
    let p: Vec<f32> = v.iter().map(|x| 1.0 / (1.0 + (-x).exp())).collect();
    let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    Ok(p.iter().map(|x| ((x - lo) / (hi - lo).max(1e-6) * 255.0) as u8).collect())
}

/// SAM 3 is installed with the rest.
pub fn tells_apart() -> bool {
    available() && file(SEE_FILE).is_file() && file(WHO_FILE).is_file()
}

/// Every person in `img`, each with a mask of their own. The last few answers are kept: the outline
/// and the split of one photo both ask.
pub fn people(img: &RgbImage) -> Result<Arc<Who>> {
    static LAST: Mutex<VecDeque<(String, Arc<Who>)>> = Mutex::new(VecDeque::new());
    let last = || LAST.lock().unwrap_or_else(|p| p.into_inner());
    let key = super::cutout::key(img);
    if let Some((_, w)) = last().iter().find(|(k, _)| *k == key) {
        return Ok(w.clone());
    }
    let w = Arc::new(find_people(img)?);
    let mut l = last();
    l.push_front((key, w.clone()));
    l.truncate(4);
    Ok(w)
}

fn find_people(img: &RgbImage) -> Result<Who> {
    let small = image::imageops::resize(img, SEE_PX, SEE_PX, FilterType::Triangle);
    let side = SEE_PX as usize;
    let n = side * side;
    let mut data = vec![f16::ZERO; 3 * n];
    for (i, p) in small.pixels().enumerate() {
        for c in 0..3 {
            data[c * n + i] = f16::from_f32(p[c] as f32 / 127.5 - 1.0);
        }
    }
    const SEEN: [&str; 6] = ["fpn_feat_0", "fpn_feat_1", "fpn_feat_2", "fpn_pos_0", "fpn_pos_1", "fpn_pos_2"];
    let seen = with_net(&SEE, SEE_FILE, |s| {
        let input = ort::value::TensorRef::from_array_view(([1usize, 3, side, side], &data[..])).map_err(e)?;
        let out = s.run(ort::inputs!["pixel_values" => input]).map_err(e)?;
        SEEN.iter()
            .map(|k| {
                let (shape, v) = out[*k].try_extract_tensor::<f16>().map_err(e)?;
                Ok((shape.iter().map(|d| *d as usize).collect::<Vec<_>>(), v.to_vec()))
            })
            .collect::<Result<Vec<_>>>()
    })?;
    // The prompt: "person" and its two marks, the rest of the tokens empty.
    let mut text = vec![f16::ZERO; TOKENS * 256];
    for (t, b) in text.iter_mut().zip(PERSON.as_chunks::<4>().0) {
        *t = f16::from_f32(f32::from_le_bytes(*b));
    }
    let told = PERSON.len() / 4 / 256;
    let empty: Vec<bool> = (0..TOKENS).map(|k| k >= told).collect();
    with_net(&WHO, WHO_FILE, |s| {
        let mut inputs = ort::inputs![
            "text_features" => ort::value::TensorRef::from_array_view(([TOKENS, 1, 256], &text[..])).map_err(e)?,
            "text_mask" => ort::value::TensorRef::from_array_view(([1usize, TOKENS], &empty[..])).map_err(e)?,
            "text_ids" => ort::value::TensorRef::from_array_view(([1usize], &[0i64][..])).map_err(e)?,
        ];
        for (name, (shape, v)) in SEEN.iter().zip(&seen) {
            inputs.push(((*name).into(), ort::value::TensorRef::from_array_view((shape.clone(), &v[..])).map_err(e)?.into()));
        }
        let out = s.run(inputs).map_err(e)?;
        let v = |k: &str| -> Result<Vec<f32>> { Ok(out[k].try_extract_tensor::<f16>().map_err(e)?.1.iter().map(|x| x.to_f32()).collect()) };
        told_apart(&v("pred_logits")?, &v("presence_logits")?, &v("pred_masks")?)
    })
}

/// SAM 3's answer as people: each guess's score is its own times how sure SAM 3 is that anyone is
/// there at all.
fn told_apart(scores: &[f32], presence: &[f32], masks: &[f32]) -> Result<Who> {
    let sure = |x: f32| 1.0 / (1.0 + (-x).exp());
    let there = sure(*presence.first().context("SAM 3 returned nothing")?);
    if masks.len() != scores.len() * WHO_PX * WHO_PX || !there.is_finite() {
        bail!("SAM 3 returned {} values for {} guesses", masks.len(), scores.len());
    }
    let people = scores
        .iter()
        .zip(masks.as_chunks::<{ WHO_PX * WHO_PX }>().0)
        .map(|(s, m)| (sure(*s) * there, m))
        .filter(|(s, _)| *s >= PERSON_SURE)
        .map(|(score, m)| One { score, mask: m.to_vec() })
        .collect();
    Ok(Who::new(WHO_PX, people))
}

/// The bodies in `img` (px of it), as `faces::heads` has them: a pose and a box each. Looked for four
/// ways up, as Vision is asked: a dancer dipped, or a tilted camera, is upright in one of them.
pub fn bodies(img: &RgbImage) -> Result<Seen> {
    let mut all = Seen { w: img.width(), h: img.height(), ..Default::default() };
    for q in 0..4u8 {
        all = all.merge(bodies_upright(&crate::faces::heads::turn(img, q))?.unturned(q));
    }
    Ok(once_each(all))
}

/// The same body found in several turns, once: the surest.
fn once_each(mut s: Seen) -> Seen {
    let mut found: Vec<(Cue, Pose)> = s.boxes.drain(..).zip(s.poses.drain(..)).collect();
    found.sort_by(|a, b| b.0.score.total_cmp(&a.0.score));
    for (b, p) in found {
        if s.boxes.iter().zip(&s.poses).all(|(k, kp)| overlap(&k.rect, &b.rect) < SAME_BODY && apart(kp, &p, &k.rect) > SAME_POSE) {
            s.boxes.push(b);
            s.poses.push(p);
        }
    }
    s
}

/// Two boxes' overlap: what they share of what they cover together.
fn overlap(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let w = ((a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0])).max(0.0);
    let h = ((a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1])).max(0.0);
    w * h / (a[2] * a[3] + b[2] * b[3] - w * h).max(1e-6)
}

/// How far `b`'s joints are from `a`'s, whichever joint each is nearest to (a body found upside down
/// has its limbs mixed up), as a share of `a`'s box; far when either has no joints.
fn apart(a: &Pose, b: &Pose, rect: &[f32; 4]) -> f32 {
    if a.joints.is_empty() || b.joints.is_empty() {
        return f32::MAX;
    }
    let sum: f32 =
        b.joints.iter().map(|j| a.joints.iter().map(|k| (j.at[0] - k.at[0]).hypot(j.at[1] - k.at[1])).fold(f32::MAX, f32::min)).sum();
    sum / b.joints.len() as f32 / rect[2].hypot(rect[3]).max(1.0)
}

fn bodies_upright(img: &RgbImage) -> Result<Seen> {
    let (w, h) = img.dimensions();
    let k = POSE_PX as f32 / w.max(h).max(1) as f32;
    let small = image::imageops::resize(
        img,
        ((w as f32 * k).round() as u32).clamp(1, POSE_PX),
        ((h as f32 * k).round() as u32).clamp(1, POSE_PX),
        FilterType::Triangle,
    );
    let side = POSE_PX as usize;
    let n = side * side;
    // Blue, green, red, 0…255, grey where the picture isn't, as RTMO was trained.
    let mut data = vec![114f32; 3 * n];
    for (x, y, p) in small.enumerate_pixels() {
        let i = y as usize * side + x as usize;
        for c in 0..3 {
            data[c * n + i] = p[2 - c] as f32;
        }
    }
    with_net(&POSE, POSE_FILE, |s| {
        let input = ort::value::TensorRef::from_array_view(([1usize, 3, side, side], &data[..])).map_err(e)?;
        let out = s.run(ort::inputs!["input" => input]).map_err(e)?;
        let dets = out["dets"].try_extract_tensor::<f32>().map_err(e)?.1;
        let points = out["keypoints"].try_extract_tensor::<f32>().map_err(e)?.1;
        Ok(seen(dets, points, 1.0 / k, w, h))
    })
}

/// RTMO's answer (`dets` five values a body: its corners and score; `points` three a joint), with
/// what it is sure of brought back to a `w`×`h` picture by `scale`.
fn seen(dets: &[f32], points: &[f32], scale: f32, w: u32, h: u32) -> Seen {
    let mut out = Seen { w, h, ..Default::default() };
    for (d, p) in dets.as_chunks::<5>().0.iter().zip(points.as_chunks::<{ JOINTS.len() * 3 }>().0) {
        let score = d[4];
        if score.is_nan() || score < BODY_SURE {
            continue;
        }
        let mut joints: Vec<Joint> = JOINTS
            .iter()
            .zip(p.as_chunks::<3>().0)
            .map(|(name, v)| Joint { name: (*name).into(), at: [v[0] * scale, v[1] * scale], score: v[2] })
            .collect();
        // Vision's neck: midway between the shoulders.
        let (l, r) = (&joints[5], &joints[6]);
        let neck = Joint { name: "neck".into(), at: [(l.at[0] + r.at[0]) / 2.0, (l.at[1] + r.at[1]) / 2.0], score: l.score.min(r.score) };
        joints.push(neck);
        // RTMO places every joint, seen or not: its guesses would draw limbs over the next person.
        joints.retain(|j| j.score >= JOINT_SURE);
        out.poses.push(Pose { joints, score });
        out.boxes.push(Cue { rect: [d[0] * scale, d[1] * scale, (d[2] - d[0]) * scale, (d[3] - d[1]) * scale], score });
    }
    out
}

/// Where people may be (255), at the picture's size: every body's box, grown by [`BOX_GROW`], and
/// the whole of each piece of the cut-out that is mostly in them ([`THEIRS`]): a skirt or a leg past
/// the box would otherwise end in a straight line. It stands where Vision's segmentation does in
/// [`super::combine::person`].
///
/// SAM 3's people (`who`) add to it, never bound it: in the dark it misses black trousers the
/// cut-out has.
pub(super) fn gate(seen: &Seen, who: Option<&Who>, cut: &GrayImage) -> GrayImage {
    let mut g = GrayImage::new(seen.w, seen.h);
    for b in &seen.boxes {
        let [x, y, w, h] = b.rect;
        let (gx, gy) = (w * BOX_GROW, h * BOX_GROW);
        let to = |v: f32, max: u32| v.round().clamp(0.0, max as f32) as u32;
        for py in to(y - gy, seen.h)..to(y + h + gy, seen.h) {
            for px in to(x - gx, seen.w)..to(x + w + gx, seen.w) {
                g.put_pixel(px, py, Luma([255]));
            }
        }
    }
    if let Some(who) = who {
        for (p, m) in g.pixels_mut().zip(who.anyone(seen.w, seen.h).pixels()) {
            p[0] = p[0].max(m[0]);
        }
    }
    let on: Vec<bool> = cut.pixels().map(|p| p[0] > 127).collect();
    let (piece, sizes) = crate::develop::people::pieces(&on, seen.w as usize, seen.h as usize);
    let mut inside = vec![0usize; sizes.len()];
    for (&k, p) in piece.iter().zip(g.pixels()) {
        inside[k as usize] += usize::from(p[0] > 0);
    }
    for (&k, p) in piece.iter().zip(g.pixels_mut()) {
        if k != 0 && inside[k as usize] as f32 >= THEIRS * sizes[k as usize] as f32 {
            p[0] = 255;
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_come_back_to_the_picture_and_unsure_ones_are_left_out() {
        let dets = [10.0, 20.0, 110.0, 220.0, 0.9, 0.0, 0.0, 50.0, 50.0, 0.1];
        let mut points = vec![0f32; 2 * 17 * 3];
        points[5 * 3..5 * 3 + 3].copy_from_slice(&[80.0, 60.0, 0.8]);
        points[6 * 3..6 * 3 + 3].copy_from_slice(&[40.0, 60.0, 0.6]);
        let s = seen(&dets, &points, 2.0, 400, 600);
        assert_eq!((s.poses.len(), s.boxes.len()), (1, 1));
        assert_eq!(s.boxes[0].rect, [20.0, 40.0, 200.0, 400.0]);
        let neck = s.poses[0].joints.iter().find(|j| j.name == "neck").expect("a neck");
        assert_eq!((neck.at, neck.score), ([120.0, 120.0], 0.6));
    }

    #[test]
    fn the_cut_out_is_kept_to_the_bodies() {
        let (w, h) = (200, 100);
        let mut s = Seen { w, h, ..Default::default() };
        s.boxes.push(Cue { rect: [20.0, 10.0, 50.0, 80.0], score: 0.9 });
        // A subject beside the person (a drink, a trunk) is cut out too.
        let cut = GrayImage::from_fn(w, h, |x, _| Luma([if (30..60).contains(&x) || (140..160).contains(&x) { 255 } else { 0 }]));
        let m = super::super::combine::person(&cut, &gate(&s, None, &cut), &[]);
        assert_eq!((m.get_pixel(45, 50)[0], m.get_pixel(150, 50)[0]), (255, 0));
        assert_eq!(m.get_pixel(45, 99)[0], 255, "the person past their box isn't cut off in a line");
    }

    #[test]
    fn a_body_seen_in_two_turns_is_one() {
        let body = |x: f32, score: f32| (Cue { rect: [x, 0.0, 100.0, 200.0], score }, Pose { joints: vec![], score });
        let (boxes, poses) = [body(0.0, 0.6), body(8.0, 0.9), body(70.0, 0.5)].into_iter().unzip();
        let s = once_each(Seen { w: 400, h: 400, boxes, poses, ..Default::default() });
        assert_eq!(s.boxes.iter().map(|b| b.score).collect::<Vec<_>>(), [0.9, 0.5], "the surest, and the partner beside them");
        assert_eq!(s.poses.len(), 2);
    }

    #[test]
    fn raw_values_spread_over_the_whole_range() {
        assert_eq!(spread(&[-20.0, 0.0, 20.0], 3).expect("a mask"), vec![0, 127, 255]);
        assert!(spread(&[f32::NAN; 3], 3).is_err(), "a broken run isn't a mask");
        assert!(spread(&[0.0; 2], 3).is_err());
    }

    #[test]
    fn a_person_no_body_was_found_on_is_kept_and_none_is_trimmed() {
        let cut = GrayImage::from_fn(100, 100, |x, _| Luma([if !(45..55).contains(&x) { 255 } else { 0 }]));
        let mask = (0..100).map(|i| if i % 10 >= 6 && i / 10 < 7 { 5.0 } else { -5.0 }).collect();
        let who = Who::new(10, vec![One { score: 0.9, mask }]);
        let s = Seen { w: 100, h: 100, ..Default::default() };
        assert!(gate(&s, None, &cut).pixels().all(|p| p[0] == 0));
        let g = gate(&s, Some(&who), &cut);
        assert_eq!((g.get_pixel(80, 20)[0], g.get_pixel(20, 20)[0]), (255, 0));
        assert_eq!(g.get_pixel(80, 95)[0], 255, "the dark legs its mask misses");
    }

    #[test]
    fn unsure_people_and_an_empty_picture_are_left_out() {
        let masks = vec![1.0; 2 * WHO_PX * WHO_PX];
        assert_eq!(told_apart(&[3.0, -3.0], &[4.0], &masks).unwrap().people.len(), 1);
        assert!(told_apart(&[3.0, 3.0], &[-4.0], &masks).unwrap().people.is_empty());
        assert!(told_apart(&[3.0], &[4.0], &masks).is_err());
    }
}
