//! The studio finish (`emba render --glossy`): a person in front of a paper or painted backdrop, brought to a
//! magazine finish. The backdrop becomes a clean set (creases, scuffs, rolls and cast shadows gone, the shade
//! under the feet kept), the face is lit to a set lightness ahead of the body, skin keeps its shade and shine with its
//! colour turning between them, and is lightly airbrushed where it is uneven.
//!
//! It works in the raw's linear light, before the profile's tone curve. Nothing is brightened through a soft
//! mask, which is what draws halos: each pixel is a share `a` of the person and `1 − a` of the backdrop behind
//! them (`I = a·F + (1 − a)·B`), so the backdrop's part is taken away, the person's part is lit, and the clean
//! backdrop is put behind it in the same share. `a` comes from the pixel's own colour between the backdrop's and
//! the person's beside it, at the sensor's resolution; the cut-out only says where to look and decides where
//! the two colours are alike.
//!
//! The result is measured ([`Edges`]): light or colour past the edge, colours on the edge that neither side
//! has, and parts of the person gone.

use crate::backdrop::*;
pub use crate::backdrop::{
    check::Edges,
    skin::{Shape, Skin},
};
use crate::compute;
use crate::develop::autocrop::Framed;
use crate::faces::Regions;
use image::GrayImage;
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// The rest of the skin is lit this much under the face (L*).
const UNDER: f32 = 3.0;

/// How much brighter than the camera drew it the face is lit (L*): a glow, well short of another skin.
const GLOW: f32 = 7.5;

/// How much stronger than the camera drew it skin's colour is made.
const RICH: f32 = 1.06;

/// And more so in its shade, which turns grey when only light is given to it.
const WARM: f32 = 0.16;

/// How much of the unevenness of the light on skin is taken out.
const EVEN: f32 = 0.2;

/// Stops given to dark hair round the face.
const HAIR: f32 = 0.75;

/// How much lighter than the body the face is at least (L*).
const LEAD: f32 = 7.5;

/// Stops more that skin's own shine is given, for each stop it stands above the skin round it.
const GLOSS: f32 = 0.45;

/// Light given to teeth (L*), and the share of their yellow taken out.
const TEETH: f32 = 3.0;

const WHITER_TEETH: f32 = 0.35;

/// Light given to the eyes (L*), and the share of the colour cast on their whites taken out.
const EYE_LIGHT: f32 = 4.0;

const WHITER_EYES: f32 = 0.5;

/// Light given to coloured cloth that is dark, and taken from what glares (stops), and how much fuller its colour is made.
const POP: f32 = 0.22;

const FULLER: f32 = 0.07;

/// How much deeper the person's shade is drawn (L*, at most).
const CONTRAST: f32 = 3.00;

/// Share of the blotches and small bumps on the body's skin taken out, and on the face's. The body's is a little: with a
/// quarter out, and [`UNEVEN`] at a half, bare legs and backs came out a third flatter than the camera drew them.
const AIRBRUSH: f32 = 0.12;

const AIRBRUSH_FACE: f32 = 0.25;

/// Share of the creases across a back or behind a knee taken out.
const CREASES: f32 = 0.10;

/// How much richer than the face's the body's colour is made.
const BODY: f32 = 1.08;

/// How strongly skin's colour turns with the light on it, from its shade to its shine.
const ROUND: f32 = 1.00;

/// Share of the face's shine held back.
const CALM_FACE: f32 = 0.12;

/// How much more is taken out where skin is uneven, as on legs folded or pressed.
const UNEVEN: f32 = 0.15;

/// Share of the backdrop's own grain kept.
const GRAIN: f32 = 0.35;

/// The backdrop's cast shadows mostly out, its falling light opened up, the feet's own shade kept.
const SET: Clean = Clean { shadows: 0.7, falloff: 0.6, ground: 0.85 };

/// Light given back to the lower body, where a studio's light falls off (stops).
const LEGS: f32 = 0.2;

/// How far dark, strongly coloured cloth is lifted so its colour pops, in stops.
const CLOTH: f32 = 0.65;

/// How much stronger lips' colour and a coloured backdrop's are made.
const LIPS: f32 = 0.3;

/// Contrast given to the eyes.
const EYES: f32 = 0.12;

const VIVID: f32 = 0.14;

/// Share of the uneven colour of a white or coloured set taken out.
const ONE: f32 = 0.75;

/// Lightness a white set and a coloured one are brought to.
const WHITE: f32 = 95.0;

const COLOURED: f32 = 53.0;

/// The least of each that finished skin has: a little under the least in thirty portraits the owner finished by hand.
const SHAPE: Shape = Shape { shade: 16.0, shine: 11.0, turn: 2.0, lead: Some(-1.5) };

/// What was done.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct Report {
    /// Stops the face and the backdrop were given.
    pub face_ev: f32,
    pub backdrop_ev: f32,
    /// The skin it kept to.
    pub skin: Skin,
    pub edges: Edges,
    /// How alive the finished skin looks. None with too little of the body bare to tell.
    pub shape: Option<Shape>,
    /// Where the person is in the frame, for a crop.
    pub framed: Option<Framed>,
}

impl Report {
    /// What is dull about the skin, in words: outside what the owner's own finished portraits have.
    pub fn dull(&self) -> Vec<&'static str> {
        let Some(s) = self.shape else { return vec![] };
        let all = [
            (s.shade < SHAPE.shade, "skin without shade, flat"),
            (s.shine < SHAPE.shine, "skin without shine, matte"),
            (s.turn < SHAPE.turn, "skin of one colour all over"),
            (s.lead.zip(SHAPE.lead).is_some_and(|(is, least)| is < least), "a face darker than the body"),
        ];
        all.into_iter().filter(|(is, _)| *is).map(|(_, what)| what).collect()
    }
}

/// The stops, −1…2.2, that bring `p` to lightness `want` through `look`.
fn stops_to(look: Look, p: P, want: f32) -> f32 {
    let at = |i: usize| -1.0 + i as f32 * 0.05;
    let l = |i: usize| lab(look(p.map(|v| v * at(i).exp2())))[0];
    let mut before = l(0);
    if before >= want {
        return at(0);
    }
    for i in 1..=64 {
        let now = l(i);
        if now >= want {
            return at(i - 1) + 0.05 * (want - before) / (now - before).max(1e-6);
        }
        before = now;
    }
    at(64)
}

/// [`finish`]'s longest sum, for the graphics card.
static ON_CARD: compute::Program = compute::Program::new("studio finish", include_str!("glossy.wgsl"), &["across", "main"]);

/// What the edges are measured by, for the graphics card.
static PLATES: compute::Program = compute::Program::new("check's colours", include_str!("plates.wgsl"), &["main"]);

/// Who is in the picture, all of it upright.
pub(crate) struct Found<'a> {
    /// The person's cut-out.
    pub(crate) mask: &'a GrayImage,
    /// Its outline was looked at closely.
    pub(crate) close: bool,
    /// Their faces' outlines (fractions).
    pub(crate) faces: &'a [Regions],
    /// The outline before it was looked at closely: what only that one has is asked about by the check. None: as `mask`.
    pub(crate) before: Option<&'a GrayImage>,
    /// What to do otherwise than the first time; an error when there is nothing of it there.
    pub(crate) again: Option<Again>,
}

/// What `before` had of the person and `now` hasn't, where it is broad.
fn lost_whole(now: &Map<1>, before: &Map<1>) -> Map<1> {
    let lost = now.each(|k, [v]| [(before.v[k][0] > 0.5 && v <= 0.5) as u8 as f32]);
    opened(&lost, (now.w.max(now.h) as f32 * 14.0 / CHECK as f32).round().max(2.0) as usize)
}

/// Finishes `px` in place: upright, white-balanced linear camera light in, display sRGB out. `tone` is the person's skin
/// (None: as this photo has it), `look` the camera profile and `profile` the same as the graphics card takes it.
pub(crate) fn finish(
    px: &mut Vec<P>,
    w: usize,
    h: usize,
    &Found { mask, before, close, faces, ref again }: &Found,
    tone: Option<Skin>,
    look: Look,
    profile: Option<&compute::Profile>,
) -> anyhow::Result<Report> {
    let mut t = std::time::Instant::now();
    let mut lap = |what: &str| {
        tracing::debug!("finish: {what} {} ms", t.elapsed().as_millis());
        t = std::time::Instant::now();
    };
    let i = Map { w, h, v: std::mem::take(px) };
    let m = Map { w: mask.width() as usize, h: mask.height() as usize, v: mask.pixels().map(|p| [p[0] as f32 / 255.0]).collect() };
    let rows: Vec<usize> = (0..m.h).filter(|y| m.v[y * m.w..(y + 1) * m.w].iter().any(|v| v[0] > 0.5)).collect();
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else { anyhow::bail!("no person was found in it") };
    // Cut off by the frame's lower edge, the person has no feet in it: what is lowest there isn't on a floor.
    let whole = if last + 1 + m.h / 100 >= m.h { 1.0 } else { 0.8 };
    let cut = Cut { top: *first as f32 / m.h as f32, tall: (last - first + 1) as f32 / m.h as f32 * whole / 0.8, m, close };

    // The face and a little round it.
    let grown = largest(faces).map(|f| {
        let o = hull(&f.contour);
        let n = o.len().max(1) as f32;
        let c = o.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
        o.iter().map(|p| [c[0] + 1.3 * (p[0] - c[0]), c[1] + 1.3 * (p[1] - c[1])]).collect::<Vec<_>>()
    });
    // In profile none is found: the head's share of a standing person, then.
    let head = cut.top + 0.15 * cut.tall;
    let by_face = |u: f32, v: f32| grown.as_ref().map_or(v < head, |o| inside(o, u, v));
    let found = cut.m.clone();
    lap("start");
    let cut = put_right(&i, cut, &by_face);
    // (What was found late, a loose lace, is theirs as well.)
    let found = found.each(|k, [v]| [v.max(cut.m.v[k][0])]);
    // (So is a broad piece only the first outline had, lost whole; what is along this one is shade, or a gap it closed over.)
    let found = match before {
        Some(f) => {
            let f = Map { w: f.width() as usize, h: f.height() as usize, v: f.pixels().map(|p| [p[0] as f32 / 255.0]).collect() };
            let (w, h) = (found.w, found.h);
            let f = f.sized(w, h);
            let broad = lost_whole(&found, &f);
            found.each(|k, [v]| [v.max(broad.v[k][0])])
        }
        None => found,
    };
    lap("put right");
    let Matte { a, back, own, hair: dark_hair, near, shade, soft } =
        matte(&i, &cut, &by_face, profile.map(|_| Face { outline: grown.as_deref(), head }), again.as_ref());
    anyhow::ensure!(!matches!(again, Some(Again::Moved(_))) || soft, "nothing moved there");
    lap("matte");
    let (set, ground) = clean_set(&back, &near, &cut, SET);
    let shown: Vec<&P> = {
        let n = near.sized(set.w, set.h);
        set.v.iter().zip(n.v).filter(|(_, n)| n[0] < 0.01).map(|(p, _)| p).collect()
    };
    let typical = lab(look(percentiles(shown.iter().copied(), 0.5)));
    let vivid = polar(typical).0 > 20.0 && typical[0] > 25.0;

    lap("the set");
    // The broad maps: where skin is, how it's lit, what each part needs.
    let small = i.long(GRID);
    let (gw, gh) = (small.w, small.h);
    let g = gw.max(gh) as f32 / CHECK as f32;
    let long = gw.max(gh) as f32;
    let who = a.sized(gw, gh);
    let seen = small.each(|_, p| lab(look(p)));
    let skin = seen.each(|k, p| [ss(0.9, 1.0, who.v[k][0]) * skin_like(p)]);
    let calm = skin.blur(5.0 * g);
    let skin = skin.each(|k, [s]| [s * ss(0.35, 0.75, calm.v[k][0])]);
    let face = largest(faces);
    let outline = face.map(|f| hull(&f.contour));
    let in_face = Map::of(gw, gh, |x, y| {
        let (u, v) = ((x as f32 + 0.5) / gw as f32, (y as f32 + 0.5) / gh as f32);
        let is = match &outline {
            Some(o) => inside(o, u, v),
            // Turned away: the head's share of a standing person.
            None => v < cut.top + 0.17 * cut.tall && who.v[y * gw + x][0] > 0.5,
        };
        [is as u8 as f32]
    });
    let teeth = Map::of(gw, gh, |x, y| {
        let is = face.is_some_and(|f| inside(&f.lips, (x as f32 + 0.5) / gw as f32, (y as f32 + 0.5) / gh as f32));
        [is as u8 as f32]
    });
    let lips = teeth.blur(1.5 * g);
    let eyes = Map::of(gw, gh, |x, y| {
        let (u, v) = ((x as f32 + 0.5) / gw as f32, (y as f32 + 0.5) / gh as f32);
        [face.is_some_and(|f| f.eyes.iter().any(|e| inside(e, u, v))) as u8 as f32]
    })
    .blur(1.5 * g);
    let of_skin = |on_face: bool| -> Vec<&P> {
        let picked = |k: usize| skin.v[k][0] > 0.5 && (in_face.v[k][0] > 0.5) == on_face;
        small.v.iter().enumerate().filter(|(k, _)| picked(*k)).map(|(_, p)| p).collect()
    };
    let (on_face, on_body) = (of_skin(true), of_skin(false));
    let few = (gw * gh) / 40_000;
    if on_face.len() < few && on_body.len() < few {
        anyhow::bail!("no skin was found to light it by");
    }
    // (With the face turned away the head may be mostly hair, and brown hair passes for skin in deep shade.)
    let middle = |of: &[&P]| luma(percentiles(of.iter().copied(), 0.5));
    let by_head = on_face.len() >= few && (outline.is_some() || on_body.len() < few || middle(&on_face) > 0.5 * middle(&on_body));
    let face_skin = percentiles(if by_head { on_face.iter() } else { on_body.iter() }.copied(), 0.5);
    let body_skin = if on_body.len() >= 4 * few { percentiles(on_body.iter().copied(), 0.5) } else { face_skin };
    let shot = lab(look(face_skin));
    let tone = tone.unwrap_or_else(|| Skin { light: shot[0], strength: polar(shot).0, hue: polar(shot).1 });
    let face_ev = stops_to(look, face_skin, tone.light + GLOW);
    let lit_skin = lab(look(face_skin.map(|v| v * face_ev.exp2())));
    let richer = (tone.strength * RICH / polar(lit_skin).0.max(1.0)).clamp(0.85, 1.3);
    let body_ev = 0.9 * stops_to(look, body_skin, tone.light + GLOW - UNDER).min(face_ev + 0.3);
    let level = luma(face_skin).max(1e-4).log2() - 0.12;
    let wide = 0.012 * long;
    let floor_lit = if vivid { lit_by_floor(&seen, &who, &skin, tone, g) } else { skin.each(|_, _| [0.0]) };
    // Skin a coloured floor lights is skin to the light as well: taken for cloth on one side of a line, a shin is brightened
    // there in patches, and a thigh's underside, which falls into shade, comes out with a bright band below a dark one.
    let flesh = skin.each(|k, [s]| [1.0 - (1.0 - s) * (1.0 - floor_lit.v[k][0])]);
    let lit = small.each(|_, p| [luma(p).max(1e-4).log2()]).blur_by(&flesh, wide);
    let much = flesh.blur(wide).each(|_, [v]| [ss(0.02, 0.2, v)]);
    let ev = lit.each(|k, [l]| {
        let t = much.v[k][0];
        [(face_ev + ((level - l) * EVEN).clamp(-1.1, 0.8)) * t + body_ev * (1.0 - t)]
    });
    // The face is where the light is: it stands clear of the body by at least so much, as a beauty light has it.
    let round_face = in_face.each(|k, [f]| [f * ss(0.5, 1.0, who.v[k][0])]).blur(0.3 * wide);
    let light = |p: P, ev: f32| lab(look(p.map(|v| v * ev.exp2())))[0];
    let body_lit = light(body_skin, face_ev + (level - luma(body_skin).max(1e-4).log2()) * EVEN);
    // (But never darker than it was shot. A stop is some fourteen steps of L*.)
    let spare = (body_lit - light(body_skin, 0.0) - 2.0).max(0.0) / 14.0;
    // (Unless the light fell on an arm and not on the face: it comes down behind that all the same.)
    let ahead = (body_lit - lit_skin[0]).max(0.0);
    let spare = spare.max((ahead + ahead.min(2.0)) / 14.0);
    let step_back = ((LEAD - (lit_skin[0] - body_lit)) / 14.0).clamp(0.0, 0.8).min(spare);
    let ev = ev.each(|k, [e]| [e - step_back * (1.0 - round_face.v[k][0]) * much.v[k][0]]);
    let ev = ev.each(|k, [e]| [e + LEGS * ss(0.45, 0.95, (((k / gw) as f32 + 0.5) / gh as f32 - cut.top) / cut.tall)]);
    let ev = ev.blur_by(&who.each(|_, [a]| [a.max(0.001)]), 0.008 * long);
    let (mut cx, mut cy, mut n) = (0.0, 0.0, 0.0f32);
    for (k, _) in in_face.v.iter().enumerate().filter(|(k, f)| f[0] > 0.5 && who.v[*k][0] > 0.5) {
        (cx, cy, n) = (cx + (k % gw) as f32, cy + (k / gw) as f32, n + 1.0);
    }
    let (cx, cy, radius) = (cx / n.max(1.0), cy / n.max(1.0), (n.max(1.0) / std::f32::consts::PI).sqrt());
    let hair = seen
        .each(|k, p| {
            let (x, y) = ((k % gw) as f32, (k / gw) as f32);
            let near_face = 1.0 - ss(1.6, 2.8, (x - cx).hypot(y - cy - 0.4 * radius) / radius);
            [(1.0 - ss(18.0, 34.0, p[0] + face_ev * 8.0)) * ss(0.5, 1.0, who.v[k][0]) * near_face]
        })
        .blur(2.0 * g);
    // Dark hair stays dark: lifted with a face in shade, hair the light already falls on would turn grey.
    let tint = seen.each(|k, p| [p[0], polar(p).0, who.v[k][0]]).blur(9.0 * g);
    let ev = ev.each(|k, [e]| {
        let (x, y) = ((k % gw) as f32, (k / gw) as f32);
        let [l, c, on] = tint.v[k];
        let is = (1.0 - ss(3.2, 4.5, (x - cx).hypot(y - cy - 0.8 * radius) / radius))
            * (1.0 - ss(40.0, 52.0, l))
            * (1.0 - ss(15.0, 22.0, c))
            * (1.0 - flesh.v[k][0])
            * ss(0.6, 0.95, on);
        let over = (l + 9.0 * e - 27.0).max(0.0) / 9.0;
        [e - is * over.min(e.max(0.0))]
    });
    let hair = hair.each(|k, [v]| [v * (1.0 - ss(20.0, 30.0, tint.v[k][0]))]);
    let by_skin = flesh.blur(12.0 * g);
    // Strongly coloured cloth is lit up to its colour; black and white cloth stay.
    let ev = ev.each(|k, [e]| {
        let [l, c, on] = tint.v[k];
        // (A colour in the dark is told by how much of it there is for its light; one already bright needs none.)
        let strong = ss(38.0, 52.0, c).max(ss(20.0, 28.0, c) * ss(0.8, 1.2, c / l.max(1.0)));
        let dark = 1.0 - ss(30.0, 52.0, l + 9.0 * e);
        // (Skin the coloured floor lights looks like cloth by its colour, but lies against skin.)
        let lit_skin = if vivid { ss(0.05, 0.3, by_skin.v[k][0]) } else { 0.0 };
        [e + CLOTH * strong * dark * (1.0 - flesh.v[k][0]) * (1.0 - lit_skin) * ss(0.6, 0.95, on)]
    });
    // And its colour is at its fullest neither in the dark nor in a glare.
    let cloth = tint.each(|k, [l, c, on]| {
        let strong = ss(38.0, 52.0, c).max(ss(20.0, 28.0, c) * ss(0.8, 1.2, c / l.max(1.0)));
        let lit_skin = if vivid { ss(0.05, 0.3, by_skin.v[k][0]) } else { 0.0 };
        [strong * (1.0 - flesh.v[k][0]) * (1.0 - lit_skin) * ss(0.6, 0.95, on)]
    });
    let ev = ev.each(|k, [e]| {
        let l = tint.v[k][0] + 9.0 * e;
        [e + POP * cloth.v[k][0] * ((1.0 - ss(34.0, 52.0, l)) - ss(56.0, 72.0, l))]
    });
    let ev = ev.blur_by(&who.each(|_, [a]| [a.max(0.001)]), 2.5 * g);
    // Shine: how far skin stands above the skin round it, by a limb's or a shoulder's shape and not by a vein's.
    let base = small.each(|_, p| [luma(p)]).blur_by(&skin.each(|_, [s]| [s + 1e-6]), 22.0 * g);
    let face_soft = in_face.blur(8.0 * g);
    let shine = small.each(|_, p| [luma(p)]).blur_by(&skin.each(|_, [s]| [s + 1e-6]), 5.0 * g);
    let ev = ev.each(|k, [e]| {
        let over = (shine.v[k][0].max(1e-4).log2() - base.v[k][0].max(1e-4).log2() - 0.12).max(0.0);
        [e + HAIR * hair.v[k][0] + (GLOSS * (1.0 - face_soft.v[k][0]) - CALM_FACE * face_soft.v[k][0]) * over.min(0.5) * skin.v[k][0]]
    });

    // A white set goes to near white and a coloured one to its best; a dark one stays.
    let backdrop_ev = match (typical[0], polar(typical).0) {
        (l, c) if c < 9.0 && l > 45.0 => stops_to(look, percentiles(shown.iter().copied(), 0.85), WHITE),
        (l, c) if c > 20.0 && l > 25.0 => stops_to(look, percentiles(shown.iter().copied(), 0.75), COLOURED),
        _ => 0.0,
    };
    // One paper, one colour: what the room's light and the next roll tint it goes; a dark set keeps its own.
    let paper = percentiles(shown.iter().copied(), 0.5);
    // White paper is white, whatever warmth the lamps left on it.
    let paper = if backdrop_ev != 0.0 && !vivid { paper.map(|v| v + (luma(paper) - v) * 0.8) } else { paper };
    let white = backdrop_ev != 0.0 && !vivid;
    let one = if backdrop_ev == 0.0 && !vivid { 0.0 } else { ONE };
    let set = set.each(|_, p| {
        let k = luma(p) / luma(paper).max(1e-5);
        std::array::from_fn(|c| (p[c] + (paper[c] * k - p[c]) * one) * backdrop_ev.exp2())
    });

    lap("broad maps");
    // (Skin that is deep by nature isn't in shade: it turns about that.)
    let pivot = (lit_skin[0] - 4.0).clamp(12.0, 80.0);
    let reach = w.max(h) as f32 / CHECK as f32;
    let checked = i.long(CHECK).each(|_, p| look(p));
    let (edge_blur, most_blur) = (1.2 * reach, reach);
    let (whole, smeared) = (AtomicUsize::new(0), AtomicUsize::new(0));
    // The same sums on the graphics card, when there is one.
    let on_card = |profile: &compute::Profile| -> anyhow::Result<Vec<P>> {
        let mut maps = compute::Maps(vec![]);
        for m in [&back, &set, &own, &dark_hair] {
            maps.add(m.w, m.h, &m.v);
        }
        for m in [&ev, &shade, &ground, &skin, &teeth, &lips, &eyes, &face_soft, &floor_lit, &cloth, &cut.m] {
            maps.add(m.w, m.h, &m.v);
        }
        let numbers = [
            ("edge_blur", edge_blur),
            ("most_blur", most_blur),
            ("cut_top", cut.top),
            ("cut_tall", cut.tall),
            ("white", white as u8 as f32),
            ("vivid", vivid as u8 as f32),
            ("pivot", pivot),
            ("tone_hue", tone.hue),
            ("tone_strength", tone.strength),
            ("richer", richer),
            ("GRAIN", GRAIN),
            ("BODY", BODY),
            ("ROUND", ROUND),
            ("WARM", WARM),
            ("LIPS", LIPS),
            ("FULLER", FULLER),
            ("VIVID", VIVID),
            ("CONTRAST", CONTRAST),
            ("TEETH", TEETH),
            ("WHITER_TEETH", WHITER_TEETH),
            ("EYES", EYES),
            ("EYE_LIGHT", EYE_LIGHT),
            ("WHITER_EYES", WHITER_EYES),
        ];
        // (Three Gaussian widths, as `Map::blur` reaches.)
        let margin = (3.0 * edge_blur.max(most_blur)).ceil() as usize;
        let job = compute::Job { w, h, per: 4, between: 2, gives: 3, margin, numbers: &numbers, maps: &maps, profile: Some(profile) };
        let src = |from: usize, to: &mut [f32]| {
            let (v, a) = (&i.v[from..], &a.v[from..]);
            to.as_chunks_mut::<4>().0.par_iter_mut().zip(v).zip(a).for_each(|((o, p), a)| *o = [p[0], p[1], p[2], a[0]]);
        };
        let mut made = vec![[0f32; 3]; w * h];
        let dst = |from: usize, is: &[f32]| made[from..].par_iter_mut().zip(is.as_chunks::<3>().0).for_each(|(p, o)| *p = *o);
        let [all, off] = ON_CARD.run(&job, src, dst)?;
        whole.store(all as usize, Relaxed);
        smeared.store(off as usize, Relaxed);
        Ok(made)
    };
    let made = profile
        .filter(|_| compute::available())
        .and_then(|p| on_card(p).inspect_err(|e| tracing::warn!("the finish is made on the processor: {e:#}")).ok());
    let (v, at_edge) = match made {
        Some(v) => {
            let a = a.long(CHECK);
            let blur = edge_blur * a.w as f32 / w as f32;
            (v, a.blur(blur))
        }
        None => {
            let edge = a.blur(edge_blur);
            let most = i.each(|_, p| [p[0].max(p[1]).max(p[2])]).blur(most_blur);
            let mut v = i.v;
            v.par_iter_mut().enumerate().for_each(|(k, p)| {
                let was = *p;
                let (u, t) = (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
                let [a] = a.v[k];
                // Round the feet the photo's own shade stays, where it is deeper than what was laid there.
                let [left] = shade.at(u, t);
                let plain = back.at(u, t);
                let b = plain.map(|v| v * left);
                let c = set.at(u, t).map(|v| v * (left / ground.at(u, t)[0]).min(1.0));
                let [ev] = ev.at(u, t);
                // Bright cloth rolls off instead of clipping.
                let top = most.v[k][0] * ev.exp2();
                let rolled = if top > 0.5 { 1.0 - 0.5 * (-(top - 0.5) / 0.5).exp() } else { top };
                let gain = ev.exp2() * rolled.max(1e-5) / top.max(1e-5);
                let at = Rim {
                    edge: edge.v[k][0],
                    own: own.at(u, t),
                    hair: dark_hair.at(u, t),
                    low: ss(0.82, 0.88, (t - cut.top) / cut.tall.max(1e-3)),
                    white,
                };
                let (mine, a) = persons_part(was, b, a, &at, look);
                let s = ss(0.0, 0.25, a);
                // On the backdrop only grain is kept: a crease's edge or a paper's stands well above it.
                let most = 0.04 * luma(b).max(1e-4);
                let grain: P = mine.map(|v| v * (-0.5 * (v / most).powi(2)).exp() * GRAIN * luma(c) / luma(b).max(1e-4));
                let o = lab(look(std::array::from_fn(|j| (grain[j] * (1.0 - s) + mine[j] * gain * s + (1.0 - a) * c[j]).max(0.0))));
                let (mut l, (mut c, mut hue)) = (o[0], polar(o));
                let person = ss(0.9, 1.0, a);
                let red = person * (1.0 - ss(38.0, 46.0, hue)) * ss(-5.0, 10.0, hue) * ss(42.0, 55.0, c);
                // (On the edge only as far as it is skin: the backdrop in it, turned to skin's hue, is a grey line.)
                let s = skin.at(u, t)[0] * ss(0.2, 1.0, a);
                let tooth = if l > 52.0 { teeth.at(u, t)[0] * ss(52.0, 66.0, l) * (1.0 - ss(20.0, 30.0, c)) } else { 0.0 };
                // Skin keeps to the person's own hue, and its colour doesn't run away in shade.
                hue += (tone.hue - hue) * 0.45 * s;
                let richer = richer * (1.0 + (BODY - 1.0) * (1.0 - face_soft.at(u, t)[0]));
                // Lit skin isn't one colour: its shade is deep and red, its light pale and golden. With one colour all over it
                // looks painted. (A coloured set's own light does some of it.)
                {
                    let much = s * (1.0 - 0.4 * face_soft.at(u, t)[0]) * ROUND;
                    // (There the shade is rich already.)
                    let (turn, fuller, paler) = if vivid {
                        (5.0 * ss(50.0, 82.0, l) - 1.5, 0.0, 0.33 * ss(56.0, 78.0, l))
                    } else {
                        (7.0 * ss(56.0, 86.0, l) - 1.0, 0.17 * ss(22.0, 44.0, l) * (1.0 - ss(58.0, 71.0, l)), 0.22 * ss(66.0, 84.0, l))
                    };
                    hue += much * turn;
                    c *= 1.0 + much * (fuller - paler);
                }
                c *= 1.0 + (richer - 1.0 + WARM * (1.0 - ss(42.0, 68.0, l))) * s;
                c -= (c - 1.4 * tone.strength).max(0.0) * 0.5 * s;
                hue += red * (33.0 - hue).clamp(0.0, 8.0);
                c *= 1.0 + 0.1 * red;
                // Skin the coloured floor lights is still skin: a breath of the floor's colour, not all of it.
                let lit = floor_lit.at(u, t)[0] * ss(0.2, 1.0, a);
                if lit > 0.0 {
                    let to = (tone.hue - 7.0 - hue + 540.0).rem_euclid(360.0) - 180.0;
                    hue += to.max(0.0) * 0.85 * lit;
                    c -= (c - 1.15 * tone.strength).max(0.0) * 0.8 * lit;
                }
                let lip = lips.at(u, t)[0] * (1.0 - ss(40.0, 52.0, hue)) * ss(14.0, 22.0, c);
                c *= 1.0 + LIPS * lip;
                c *= 1.0 + FULLER * cloth.at(u, t)[0] * person * (1.0 - skin.at(u, t)[0]);
                if vivid {
                    c *= 1.0 + VIVID * (1.0 - ss(0.0, 0.5, a));
                }
                // Contrast turns about the face's own lightness: shade goes deeper, light only a little up, the face stays.
                let bend = |x: f32| 4.0 * x * (1.0 - x);
                l += CONTRAST
                    * person
                    * skin.at(u, t)[0]
                    * (1.0 - face_soft.at(u, t)[0])
                    * if l < pivot { -bend(l.max(0.0) / pivot) } else { 0.4 * bend((l - pivot) / (100.0 - pivot)) };
                l += TEETH * tooth - 2.0 * red;
                c *= 1.0 - WHITER_TEETH * tooth;
                // Eyes: the white and the glint up, the lashes and the pupil as they are.
                let eye = eyes.at(u, t)[0];
                l += eye * (EYES * (l - 30.0).max(0.0) + EYE_LIGHT * ss(0.0, 20.0, l)) * (1.0 - ss(80.0, 100.0, l));
                // (The iris keeps its colour; only what is light and nearly colourless is the white.)
                c *= 1.0 - WHITER_EYES * eye * ss(42.0, 58.0, l) * (1.0 - ss(22.0, 34.0, c));
                let (sin, cos) = hue.to_radians().sin_cos();
                // What was the person's own in the photo has to be that still, only lit.
                let surely = if left < 0.97 { 0.95 } else { 0.65 };
                if edge.v[k][0] < 0.999
                    && cut.m.at(u, t)[0] > surely
                    && alone(was, plain, side_of(was, plain, own.at(u, t), dark_hair.at(u, t))) >= 1.0
                {
                    let lit = lab(look(was.map(|v| v * gain)));
                    whole.fetch_add(1, Relaxed);
                    if (o[0] - lit[0]).hypot((o[1] - lit[1]).hypot(o[2] - lit[2])) > 10.0 {
                        smeared.fetch_add(1, Relaxed);
                    }
                }
                *p = unlab([l, c * cos, c * sin * (1.0 - 0.5 * tooth)]).map(|v| 0.012 + 0.988 * v);
            });
            (v, edge.long(CHECK))
        }
    };
    let mut out = Map { w, h, v };
    lap("per pixel");
    // The airbrush: blotches and small bumps on skin go down, its pores (finer) and its shape (broader) stay, and so
    // does what stands out clearly, a mole, a tattoo or the net of a stocking.
    let blotches = {
        let small = out.long(CHECK).each(|_, p| [lab(p)[0]]);
        let r = small.w.max(small.h) as f32 / CHECK as f32;
        let on = skin.sized(small.w, small.h).each(|_, [s]| [ss(0.5, 0.95, s) + 1e-4]);
        let face = in_face.blur(6.0 * g).sized(small.w, small.h);
        let (fine, broad) = (small.blur_by(&on, 0.8 * r), small.blur_by(&on, 6.0 * r));
        // (A crease across a back is wider than that.)
        let wide = small.blur_by(&on, 14.0 * r);
        // (A vein or a raised mark goes down as a whole: with only its faint parts gone, the rest would stand there as
        // shiny beads. What is darker than skin is sooner a mole or a net.)
        let gentle = |v: f32| v * (-(v / if v > 0.0 { 14.0 } else { 8.0 }).powi(2)).exp();
        // How uneven it is hereabouts: smooth skin is hardly touched, uneven skin more.
        let bumps = fine.each(|k, [f]| [(gentle(f - broad.v[k][0]) + gentle(broad.v[k][0] - wide.v[k][0])).abs()]).blur_by(&on, 30.0 * r);
        fine.each(|k, [f]| {
            let face = face.v[k][0];
            let more = UNEVEN * ss(0.6, 1.5, bumps.v[k][0]) * (1.0 - face);
            let much = AIRBRUSH + (AIRBRUSH_FACE - AIRBRUSH) * face;
            let crease = CREASES * (1.0 - face);
            let (d, c) = (gentle(f - broad.v[k][0]), gentle(broad.v[k][0] - wide.v[k][0]));
            [(d * (much + more).min(0.85) + c * (crease + more).min(0.7)) * ss(0.6, 1.0, on.v[k][0])]
        })
    };
    out.v.par_iter_mut().enumerate().for_each(|(k, p)| {
        let [down] = blotches.at(((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
        if down.abs() > 0.02 {
            let q = lab(*p);
            *p = unlab([q[0] - down, q[1], q[2]]);
        }
    });
    lap("airbrush");
    // A share guessed a little off leaves a light line on an edge of skin: down with what the photo has none of.
    let steeper = 2.2 * (face_ev.max(backdrop_ev).max(0.0) / 3.0).exp2();
    let small = out.long(CHECK);
    let r = small.w.max(small.h) as f32 / CHECK as f32;
    let (now, before) = (light_lines(&small.each(|_, p| lab(p)), r), light_lines(&checked.each(|_, p| lab(p)), r));
    let before = before.most(((3.0 * r).round() as usize).max(1));
    let extra = now.each(|k, [v]| {
        let e = at_edge.v[k][0];
        [(v - steeper * before.v[k][0] - 0.5).max(0.0) * ss(0.01, 0.08, e) * (1.0 - ss(0.985, 1.0, e))]
    });
    out.v.par_iter_mut().enumerate().for_each(|(k, p)| {
        let (u, t) = (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
        let [down] = extra.at(u, t);
        if down > 0.05 {
            let down = down * skin_like(lab(look(own.at(u, t))));
            let q = lab(*p);
            *p = unlab([q[0] - down, q[1], q[2]]);
        }
    });
    lap("light lines");
    // (Last, so the airbrush takes none of it back.)
    let crisper = face.map_or(0.0, |f| crisp::features(&mut out, f));
    if crisper > 0.0 {
        tracing::debug!("finish: soft features made crisper by {crisper:.2}");
    }
    lap("features");
    let more = if vivid { VIVID } else { 0.0 };
    let (cw, ch) = (checked.w, checked.h);
    let plate = |m: &Map<3>, lift: bool| {
        Map::of(cw, ch, |x, y| {
            let p = look(m.at((x as f32 + 0.5) / cw as f32, (y as f32 + 0.5) / ch as f32));
            let (l, a, b) = lab(p).into();
            let k = if lift { 1.0 + more } else { 1.0 };
            let p = unlab([l, a * k, b * k]);
            lab(if lift { p.map(|v| 0.012 + 0.988 * v) } else { p })
        })
    };
    let small = out.long(CHECK);
    let on_card = |profile: &compute::Profile| -> anyhow::Result<[Map<3>; 4]> {
        let mut maps = compute::Maps(vec![]);
        maps.add(set.w, set.h, &set.v);
        maps.add(back.w, back.h, &back.v);
        let numbers = [("more", more)];
        let job =
            compute::Job { w: cw, h: ch, per: 6, between: 0, gives: 12, margin: 0, numbers: &numbers, maps: &maps, profile: Some(profile) };
        let src = |from: usize, to: &mut [f32]| {
            let (a, b) = (&small.v[from..], &checked.v[from..]);
            to.as_chunks_mut::<6>().0.par_iter_mut().zip(a).zip(b).for_each(|((o, a), b)| *o = [a[0], a[1], a[2], b[0], b[1], b[2]]);
        };
        let mut all: [Map<3>; 4] = std::array::from_fn(|_| Map { w: cw, h: ch, v: vec![[0.0; 3]; cw * ch] });
        let dst = |from: usize, is: &[f32]| {
            let is = is.as_chunks::<12>().0;
            all.par_iter_mut().enumerate().for_each(|(n, m)| {
                m.v[from..].par_iter_mut().zip(is).for_each(|(p, o)| *p = [o[3 * n], o[3 * n + 1], o[3 * n + 2]]);
            });
        };
        PLATES.run(&job, src, dst)?;
        Ok(all)
    };
    let made = profile
        .filter(|_| compute::available())
        .and_then(|p| on_card(p).inspect_err(|e| tracing::warn!("the check's colours are made on the processor: {e:#}")).ok());
    let [is, was, clean, plain] =
        made.unwrap_or_else(|| [small.each(|_, p| lab(p)), checked.each(|_, p| lab(p)), plate(&set, true), plate(&back, false)]);
    lap("check's colours");
    let mut edges = measure(&is, &was, &clean, &plain, &a, &cut.m, &Lit { ev: face_ev.max(backdrop_ev), on_face: &by_face, found: &found });
    edges.smeared = 100.0 * smeared.into_inner() as f32 / whole.into_inner().max(1) as f32;

    // (Turned away there is no face to compare.)
    let shape =
        Shape::of(&out.long(GRID).each(|_, p| lab(p)), &skin, &in_face).map(|s| Shape { lead: s.lead.filter(|_| outline.is_some()), ..s });

    lap("measure");
    *px = out.v;
    Ok(Report { face_ev, backdrop_ev, skin: tone, edges, shape, framed: Framed::of(mask, faces) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(p: P) -> P {
        p.map(|v| {
            let v = v.clamp(0.0, 1.0);
            if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
        })
    }

    const W: usize = 400;
    const H: usize = 600;

    /// A figure of skin (its edge soft over two pixels) before a pink backdrop with a crease and a cast shadow, and its cut-out.
    fn studio(cut_wider: f32) -> (Vec<P>, GrayImage) {
        let from_edge = |x: usize, y: usize| {
            let (dx, dy) = ((x as f32 - 200.0) / 60.0, (y as f32 - 320.0) / 220.0);
            (1.0 - dx.hypot(dy)) * 60.0
        };
        let px = (0..W * H).map(|k| {
            let (x, y) = (k % W, k / W);
            let a = (from_edge(x, y) / 2.0 + 0.5).clamp(0.0, 1.0);
            let crease = if (90..94).contains(&x) { 0.85 } else { 1.0 };
            let shadow = 1.0 - 0.4 * (-((x as f32 - 290.0) / 25.0).powi(2)).exp();
            let b = [0.40, 0.06, 0.16].map(|v: f32| v * crease * shadow);
            let f = [0.20, 0.11, 0.07];
            std::array::from_fn(|c| a * f[c] + (1.0 - a) * b[c])
        });
        let mask = GrayImage::from_fn(W as u32, H as u32, |x, y| {
            image::Luma([(((from_edge(x as usize, y as usize) + cut_wider) / 3.0 + 0.5).clamp(0.0, 1.0) * 255.0) as u8])
        });
        (px.collect(), mask)
    }

    #[test]
    fn the_set_is_cleaned_and_the_edge_holds_even_when_the_cut_out_is_off_by_a_pixel() {
        for wider in [-1.0, 0.0, 1.0] {
            let (mut px, mask) = studio(wider);
            let r = finish(&mut px, W, H, &Found { mask: &mask, close: false, faces: &[], before: None, again: None }, None, &look, None)
                .unwrap();
            assert!(r.edges.ok, "cut-out {wider} px: {:?}", r.edges);
            let at = |x: usize, y: usize| lab(px[y * W + x]);
            assert!((at(92, 300)[0] - at(80, 300)[0]).abs() < 1.5, "the crease is gone");
            assert!((at(290, 300)[0] - at(370, 300)[0]).abs() < 7.0, "the shadow is lifted: {} {}", at(290, 300)[0], at(370, 300)[0]);
            assert!(px.iter().flatten().all(|v| v.is_finite()));
        }
    }

    /// The graphics card's sums against the processor's, on a photo with skin, an edge, shade and a coloured set. (On
    /// Mesa's software card where there is no other; without even that there is nothing to compare.)
    #[test]
    fn the_card_gives_the_same_picture() {
        if !compute::available() {
            return eprintln!("no graphics card, not even a software one: not compared");
        }
        let camera = super::super::adobe::Look::made_up();
        let (px, mask) = studio(0.0);
        let px: Vec<P> = px.into_iter().enumerate().map(|(k, p)| p.map(|v| v * (0.4 + 0.9 * (k / W) as f32 / H as f32))).collect();
        let made = |profile| {
            let mut px = px.clone();
            let r = finish(
                &mut px,
                W,
                H,
                &Found { mask: &mask, close: false, faces: &[], before: None, again: None },
                None,
                &|p| camera.apply(p),
                profile,
            )
            .unwrap();
            (px, r.edges.smeared)
        };
        let ((one, a), (two, b)) = (made(None), made(Some(&camera.for_card())));
        assert!(one != two, "the card was asked");
        let off = one.iter().flatten().zip(two.iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(off < 1.0 / 255.0, "off by {off}");
        assert!((a - b).abs() < 0.5, "{a} {b}");
    }

    /// How long each step takes on a photo's full size, on the processor and on the card:
    /// `EMBA_COMPUTE= cargo test --release -p emba --lib -- --ignored --nocapture how_long_the_finish_takes`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn how_long_the_finish_takes() {
        let _ = tracing_subscriber::fmt().with_max_level(tracing::Level::DEBUG).with_target(false).without_time().try_init();
        let camera = super::super::adobe::Look::made_up();
        let (px, mask) = studio(0.0);
        const K: usize = 12;
        let (w, h) = (W * K, H * K);
        let light = |i: usize| 0.4 + 0.9 * (i / w) as f32 / h as f32;
        let big: Vec<P> = (0..w * h).into_par_iter().map(|i| px[i / w / K * W + i % w / K].map(|v| v * light(i))).collect();
        let mut seen = vec![];
        for profile in [None, Some(camera.for_card()), Some(camera.for_card())] {
            let (mut px, t) = (big.clone(), std::time::Instant::now());
            finish(
                &mut px,
                w,
                h,
                &Found { mask: &mask, close: false, faces: &[], before: None, again: None },
                None,
                &|p| camera.apply(p),
                profile.as_ref(),
            )
            .unwrap();
            println!("== {}: {} ms", if profile.is_some() { "the card" } else { "the processor" }, t.elapsed().as_millis());
            seen.push(px);
        }
        let off = seen[0].iter().flatten().zip(seen[1].iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        println!("== off by {:.2} of 255 at most", off * 255.0);
    }

    #[test]
    fn a_halo_a_fringe_and_a_cut_edge_are_each_caught() {
        let (px, mask) = studio(0.0);
        let photo = Map { w: W, h: H, v: px }.each(|_, p| lab(look(p)));
        let m = Map { w: W, h: H, v: mask.pixels().map(|p| [p[0] as f32 / 255.0]).collect() };
        let bg = [0.40, 0.06, 0.16];
        let set = Map { w: W, h: H, v: vec![lab(look(bg)); W * H] };
        let good = photo.each(|k, p| std::array::from_fn(|c| m.v[k][0] * p[c] + (1.0 - m.v[k][0]) * set.v[k][c]));
        let see = |out: &Map<3>, a: &Map<1>| measure(out, &photo, &set, &set, a, &m, &Lit { ev: 0.0, on_face: &|_, _| false, found: &m });
        assert!(see(&good, &m).ok, "{:?}", see(&good, &m));
        let d = m.away(|v| v > 0.5);
        let glow = good.each(|k, p| [p[0] + if d.v[k][0] > 0.0 { 12.0 * (-d.v[k][0] / 4.0).exp() } else { 0.0 }, p[1], p[2]]);
        assert!(see(&glow, &m).halo >= 1.5, "{:?}", see(&glow, &m));
        let rim = good.each(|k, p| if (0.2..0.8).contains(&m.v[k][0]) { [p[0], p[1] - 60.0, p[2]] } else { p });
        assert!(see(&rim, &m).fringe >= FRINGE, "{:?}", see(&rim, &m));
        let thin = m.each(|k, [v]| [if k % W < 160 { 0.0 } else { v }]);
        let cut = good.each(|k, p| if thin.v[k][0] == 0.0 { set.v[k] } else { p });
        assert!(see(&cut, &thin).eaten >= EATEN, "{:?}", see(&cut, &thin));
        // A patch of shade left beside the person, cut off sharp.
        let patch =
            good.each(|k, p| if (262..272).contains(&(k % W)) && (260..380).contains(&(k / W)) { [p[0] - 25.0, p[1], p[2]] } else { p });
        // A thin light line drawn round the person.
        let inner = m.away(|v| v <= 0.5);
        let drawn = good.each(|k, p| if inner.v[k][0] == 1.0 { [p[0].max(set.v[k][0]) + 14.0, p[1], p[2]] } else { p });
        assert!(see(&drawn, &m).lines >= LINES, "{:?}", see(&drawn, &m));
        assert!(see(&patch, &m).torn >= TORN, "{:?}", see(&patch, &m));
    }

    /// A shin lit here as skin and there as cloth came out in brown patches nobody had; a knee's own shade is no fault.
    #[test]
    fn patches_of_light_on_skin_are_caught_and_its_own_shade_is_not() {
        const W: usize = 1168;
        const H: usize = 1752;
        let m = Map::of(W, H, |x, y| [((400..768).contains(&x) && (200..1600).contains(&y)) as u8 as f32]);
        let bg = lab(look([0.40, 0.06, 0.16]));
        let round = |x: usize, y: usize, cy: f32| (-((x as f32 - 584.0).powi(2) + (y as f32 - cy).powi(2)) / (2.0 * 20.0 * 20.0)).exp();
        let leg = |patch: f32| {
            Map::of(W, H, |x, y| match m.v[y * W + x][0] > 0.5 {
                true => [62.0 - 12.0 * round(x, y, 600.0) - patch * round(x, y, 1100.0), 22.0, 26.0],
                false => bg,
            })
        };
        let set = Map { w: W, h: H, v: vec![bg; W * H] };
        let see = |out: &Map<3>| measure(out, &leg(0.0), &set, &set, &m, &m, &Lit { ev: 0.0, on_face: &|_, _| false, found: &m });
        assert!(see(&leg(0.0)).patchy == 0.0);
        let r = see(&leg(12.0));
        assert!(r.patchy >= PATCHY && !r.ok && (r.at[1] - 1100.0 / 1752.0).abs() < 0.03, "{r:?}");
    }

    #[test]
    fn a_nail_turned_pink_and_a_mark_on_the_clean_backdrop_are_caught() {
        // As large as a photo is checked at, near enough: a nail's tip is some pixels across there.
        const W: usize = 1200;
        const H: usize = 1800;
        let m = Map::of(W, H, |x, y| {
            let (dx, dy) = ((x as f32 - 600.0) / 180.0, (y as f32 - 960.0) / 660.0);
            [((1.0 - dx.hypot(dy)) * 180.0 / 4.0 + 0.5).clamp(0.0, 1.0)]
        });
        let paper = Map { w: W, h: H, v: vec![lab([0.85; 3]); W * H] };
        // A yellow nail on the edge of the hand.
        let nail = |k: usize| (900..990).contains(&(k / W)) && k % W > 720;
        let drawn = |tip: P| {
            let (skin, tip) = (lab([0.78, 0.6, 0.48]), lab(tip));
            m.each(|k, [a]| {
                let f = if nail(k) { tip } else { skin };
                std::array::from_fn(|c| a * f[c] + (1.0 - a) * paper.v[k][c])
            })
        };
        let photo = drawn([0.95, 0.85, 0.1]);
        let see = |out: &Map<3>| measure(out, &photo, &paper, &paper, &m, &m, &Lit { ev: 0.0, on_face: &|_, _| false, found: &m });
        assert!(see(&photo).stained < STAINED && see(&photo).ok, "{:?}", see(&photo));
        let pink = drawn([0.9, 0.6, 0.55]);
        assert!(see(&pink).stained >= STAINED && !see(&pink).ok, "{:?}", see(&pink));
        let mark =
            photo.each(|k, p| if k / W == 600 && (960..1050).contains(&(k % W)) { [p[0] - 8.0, p[1] + 25.0, p[2] + 15.0] } else { p });
        let r = see(&mark);
        assert!(r.stained >= STAINED && !r.ok, "{r:?}");
        assert!((r.at[0] - 0.8375).abs() < 0.06 && (r.at[1] - 0.333).abs() < 0.04, "it says where: {r:?}");
    }

    #[test]
    fn skin_stays_as_deep_as_it_is_and_a_dark_frame_is_brought_to_it() {
        let skin_at = |px: &[P]| lab(px[320 * W + 200]);
        for depth in [0.35, 1.0, 2.2] {
            let (mut px, mask) = studio(0.0);
            px.iter_mut().for_each(|p| *p = p.map(|v| v * depth));
            let was = lab(look(px[320 * W + 200]));
            finish(&mut px, W, H, &Found { mask: &mask, close: false, faces: &[], before: None, again: None }, None, &look, None).unwrap();
            let is = skin_at(&px);
            // (The body stands back from the face, but is never darker than it was.)
            assert!((0.0..GLOW + 1.0).contains(&(is[0] - was[0])), "{depth}: {was:?} → {is:?}");
            assert!((polar(is).1 - polar(was).1).abs() < 3.0, "{depth}: {was:?} → {is:?}");
        }
        let (mut px, mask) = studio(0.0);
        let want = Skin { light: 55.0, strength: 28.0, hue: 52.0 };
        px.iter_mut().for_each(|p| *p = p.map(|v| v * 0.6));
        let r = finish(&mut px, W, H, &Found { mask: &mask, close: false, faces: &[], before: None, again: None }, Some(want), &look, None)
            .unwrap();
        // (Their own lightness, near enough, up to the glow.)
        assert!((-4.0..GLOW + 1.0).contains(&(skin_at(&px)[0] - 55.0)), "{:?} {r:?}", skin_at(&px));
    }

    #[test]
    fn matte_skin_is_told_from_lit_skin() {
        let all = Map { w: W, h: H, v: vec![[1.0]; W * H] };
        let none = Map { w: W, h: H, v: vec![[0.0]; W * H] };
        // An arm across the frame: the light falls on its middle.
        let arm = |deep: f32, turn: f32| {
            Map::of(W, H, |x, _| {
                let t = (std::f32::consts::PI * (x as f32 + 0.5) / W as f32).sin();
                let (c, h) = (34.0 + turn * (0.5 - t), 55f32.to_radians());
                [45.0 + deep * (t - 0.6), c * h.cos(), c * h.sin()]
            })
        };
        let dull = |seen: &Map<3>| {
            let shape = Shape::of(seen, &all, &none);
            assert!(shape.is_some());
            let skin = Skin { light: 60.0, strength: 30.0, hue: 55.0 };
            let edges = measure(seen, seen, seen, seen, &all, &all, &Lit { ev: 0.0, on_face: &|_, _| false, found: &all });
            Report { face_ev: 0.0, backdrop_ev: 0.0, skin, edges, shape, framed: None }.dull()
        };
        assert_eq!(dull(&arm(70.0, 14.0)), Vec::<&str>::new());
        assert_eq!(dull(&arm(4.0, 0.0)).len(), 3);
        assert_eq!(dull(&arm(70.0, 0.0)), ["skin of one colour all over"]);
    }

    /// A sash gone from the outline is asked about, the sliver of shade an outline gave up isn't.
    #[test]
    fn a_broad_piece_lost_since_the_first_outline_is_told() {
        let whole = Map::of(1168, 1752, |x, _| [(300..700).contains(&x) as u8 as f32]);
        let now = Map::of(1168, 1752, |x, y| [((310..700).contains(&x) && !((400..430).contains(&x) && y > 900)) as u8 as f32]);
        let lost = lost_whole(&now, &whole);
        assert_eq!((lost.v[1000 * 1168 + 415][0], lost.v[1000 * 1168 + 304][0], lost.v[1000 * 1168 + 500][0]), (1.0, 0.0, 0.0));
    }

    #[test]
    fn a_picture_without_a_person_says_so() {
        let (mut px, _) = studio(0.0);
        let e = finish(
            &mut px,
            W,
            H,
            &Found { mask: &GrayImage::new(W as u32, H as u32), close: false, faces: &[], before: None, again: None },
            None,
            &look,
            None,
        )
        .unwrap_err();
        assert!(e.to_string().contains("no person"));
    }

    #[test]
    fn a_hole_in_a_hand_is_caught_and_a_black_shoe_in_its_own_shade_is_not() {
        const W: usize = 1200;
        const H: usize = 1800;
        let found = Map::of(W, H, |x, y| {
            let (dx, dy) = ((x as f32 - 600.0) / 180.0, (y as f32 - 960.0) / 660.0);
            [((1.0 - dx.hypot(dy)) * 180.0 / 4.0 + 0.5).clamp(0.0, 1.0)]
        });
        let set = Map { w: W, h: H, v: vec![lab([0.80, 0.2, 0.45]); W * H] };
        let drawn = |m: &Map<1>, own: P, back: &Map<3>| m.each(|k, [a]| std::array::from_fn(|c| a * own[c] + (1.0 - a) * back.v[k][c]));
        // The cut-out was put right wrongly: a small hole in it, far less than one per cent of the outline.
        let holed = found.each(|k, [v]| [if (560..580).contains(&(k % W)) && (900..916).contains(&(k / W)) { 0.0 } else { v }]);
        let skin = lab([0.78, 0.6, 0.48]);
        let photo = drawn(&found, skin, &set);
        let see = |out: &Map<3>, photo: &Map<3>, back: &Map<3>, m: &Map<1>| {
            measure(out, photo, &set, back, m, m, &Lit { ev: 0.0, on_face: &|_, _| false, found: &found })
        };
        assert!(see(&photo, &photo, &set, &found).ok);
        let hole = see(&drawn(&holed, skin, &set), &photo, &set, &holed);
        assert!(hole.eaten >= EATEN && hole.torn >= TORN && !hole.ok, "{hole:?}");
        assert!((hole.at[0] - 0.475).abs() < 0.02 && (hole.at[1] - 0.504).abs() < 0.02, "it says where: {:?}", hole.at);
        // Black on black there is no edge in the photo, and one before the clean backdrop.
        let (black, night) = ([4.0, 0.0, 0.0], Map { w: W, h: H, v: vec![[7.0, 2.0, 0.0]; W * H] });
        let shoe = see(&drawn(&found, black, &set), &drawn(&found, black, &night), &night, &found);
        assert!(shoe.torn < TORN && shoe.eaten < EATEN, "{shoe:?}");
        // An arm on white paper melts into its shade: clean to its outline is right, a scrap of the shade with it isn't.
        let (white, own) = (Map { w: W, h: H, v: vec![[88.0, 0.0, 1.0]; W * H] }, [42.0, 14.0, 22.0]);
        let wider = |by: f32| {
            Map::of(W, H, |x, y| {
                let (dx, dy) = ((x as f32 - 600.0) / (180.0 + by), (y as f32 - 960.0) / (660.0 + by));
                [((1.0 - dx.hypot(dy)) * 180.0 / 4.0 + 0.5).clamp(0.0, 1.0)]
            })
        };
        let shade = wider(14.0).blur(7.0);
        let floor = white.each(|k, p| std::array::from_fn(|c| p[c] + ([40.0, 6.0, 9.0][c] - p[c]) * shade.v[k][0]));
        let arm = drawn(&found, own, &floor);
        let onto =
            |out: &Map<3>, m: &Map<1>| measure(out, &arm, &white, &white, m, m, &Lit { ev: 0.0, on_face: &|_, _| false, found: &found });
        let clean = onto(&drawn(&found, own, &white), &found);
        assert!(clean.torn < TORN, "{clean:?}");
        let scrap = wider(12.0).each(|k, [v]| [if (700..1100).contains(&(k / W)) { v } else { found.v[k][0] }]);
        let scrap = onto(&drawn(&scrap, own, &white), &scrap);
        assert!(scrap.torn >= TORN, "{scrap:?}");
    }
}
