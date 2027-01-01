//! The finished edges, measured: halos, fringes, bits gone, steps and lines the photo does not have.

use super::*;
use rayon::prelude::*;

/// Each fault is judged by its largest single piece: a share of the whole outline hides a hole in a hand, and adds up
/// what nobody sees. In pixels of a picture [`CHECK`] long; all were set on photos sorted by eye.
///
/// The longest hard step the photo has nothing of.
pub(crate) const TORN: f32 = 20.0;

/// The largest bit of the person that is gone.
pub(crate) const EATEN: f32 = 20.0;

/// The most of a thin light line: its length by how far it stands out.
pub(crate) const LINES: f32 = 280.0;

/// How much colour the photo doesn't have, in any one place, per cent.
pub(crate) const STAINED: f32 = 0.4;

/// How much of someone's skin is in patches or bands of light the photo doesn't have.
pub(crate) const PATCHY: f32 = 250.0;

pub(crate) const FRINGE: f32 = 4.5;
pub(crate) const HALO: f32 = 1.5;

/// Darker than this (L*) a photo shows no edge even where there is one: a black shoe in its own shade.
const UNSEEN: f32 = 12.0;

/// How the finished picture's edges measure, in L*a*b* steps.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct Edges {
    /// Light or colour just outside the person that the clean backdrop doesn't have (95th percentile).
    pub halo: f32,
    /// Colour on the edge that neither the person nor the backdrop beside it has (99th percentile).
    pub fringe: f32,
    /// The largest piece that is plainly the person's in the photo and gone from the result (a finger, a hole in a
    /// hand), in pixels of a picture 3504 long.
    pub eaten: f32,
    /// Edge pixels that were the person's own colour in the photo and aren't in the result, per cent of them. Told, not judged: lit
    /// anew, an edge that looks right can be some way off.
    pub smeared: f32,
    /// The longest hard step at the person where the photo has none, in pixels of a picture 3504 long.
    pub torn: f32,
    /// A thin line along the outline, lighter than both sides, that the photo doesn't have: of the most
    /// visible one, its length by how far it stands out.
    pub lines: f32,
    /// Colour the photo doesn't have: marks laid on a clean backdrop, or something on the edge turned to another
    /// colour (a yellow nail's tip gone pink). The most of it in one place, per cent.
    pub stained: f32,
    /// Patches or bands of light and dark on skin that the photo doesn't have, in pixels of a picture 3504 long.
    pub patchy: f32,
    /// Where the worst of it is, fractions of the upright picture.
    pub at: [f32; 2],
    /// All of them within what can't be seen.
    pub ok: bool,
}

/// Light lines (L*): what stands above everything a few pixels to its sides. (Dark ones are creases and soles.)
pub(crate) fn light_lines(of: &Map<3>, r: f32) -> Map<1> {
    let thin = ((2.0 * r).round() as usize).max(1);
    let l = of.each(|_, p| [p[0]]).blur(0.6);
    let open = l.each(|_, [v]| [-v]).most(thin).each(|_, [v]| [-v]).most(thin);
    l.each(|k, [v]| [v - open.v[k][0]])
}

/// Patches of light on skin that the photo doesn't have (a shin lit here as skin and there as cloth): how far each
/// pixel stands from the skin round it, past what the same place does in the photo. At half of [`CHECK`].
fn patches(out: &Map<3>, photo: &Map<3>) -> Map<1> {
    let (out, photo) = (out.long(CHECK / 2), photo.long(CHECK / 2));
    let r = out.w.max(out.h) as f32 / (CHECK / 2) as f32;
    // (By its colour as it is now: in the photo a coloured floor may have hidden it.)
    let skin = out.each(|_, p| {
        let (c, hue) = polar(p);
        [((28.0..75.0).contains(&hue) && (14.0..58.0).contains(&c) && p[0] > 15.0) as u8 as f32]
    });
    let skin = skin.each(|_, [v]| [-v]).most(2).each(|_, [v]| [-v]);
    let on = skin.each(|_, [v]| [v + 1e-4]);
    let stands = |of: &Map<3>| {
        let l = of.each(|_, p| [p[0]]);
        let wide = l.blur_by(&on, 22.0 * r);
        l.blur_by(&on, 4.0 * r).each(|k, [v]| [(v - wide.v[k][0]).abs()])
    };
    let (now, before) = (stands(&out), stands(&photo).most(((4.0 * r).round() as usize).max(1)));
    let well_in = skin.blur(12.0 * r);
    now.each(|k, [v]| {
        let past = v - 2.0 * before.v[k][0] - 2.5;
        [(skin.v[k][0] > 0.5 && well_in.v[k][0] > 0.6 && past > 0.0) as u8 as f32]
    })
}

impl Edges {
    /// Another try at a hard edge that isn't there in the photo: plainly less of it, and nothing else gone wrong for it.
    pub(crate) fn better_than(&self, was: &Edges) -> bool {
        let fine = |now: f32, was: f32, limit: f32| now < limit || now <= 1.05 * was;
        self.torn < 0.7 * was.torn
            && fine(self.eaten, was.eaten, EATEN)
            && fine(self.stained, was.stained, STAINED)
            && fine(self.patchy, was.patchy, PATCHY)
            && fine(self.lines, was.lines, LINES)
            && fine(self.fringe, was.fringe, FRINGE)
            && fine(self.halo, was.halo, HALO)
    }

    /// What is wrong, in words, the gravest first: the first is what [`Edges::at`] points to.
    pub fn faults(&self) -> Vec<&'static str> {
        let all = [
            (self.eaten >= EATEN, "a bit of the person is missing"),
            (self.torn >= TORN, "a hard edge the photo doesn't have"),
            (self.stained >= STAINED, "a colour the photo doesn't have"),
            (self.patchy >= PATCHY, "patches on the skin the photo doesn't have"),
            (self.lines >= LINES, "a light line along the edge"),
            (self.fringe >= FRINGE, "a coloured fringe"),
            (self.halo >= HALO, "a halo"),
        ];
        all.into_iter().filter(|(is, _)| *is).map(|(_, what)| what).collect()
    }
}

/// The largest piece of what `is` there, by weight, and the pixels of it. A gap of a pixel or two doesn't part one.
fn largest_piece(w: usize, h: usize, is: impl Fn(usize) -> f32) -> (f32, Vec<usize>) {
    let v = Map { w, h, v: (0..w * h).map(|k| [is(k).max(0.0)]).collect() };
    let (of, n) = joined(&v.most(1).v.iter().map(|v| v[0] > 0.0).collect::<Vec<_>>(), w, h);
    let mut sum = vec![0f32; n + 1];
    of.iter().zip(&v.v).for_each(|(p, v)| sum[*p as usize] += v[0]);
    let best = (1..=n).max_by(|i, j| sum[*i].total_cmp(&sum[*j])).unwrap_or(0);
    let of_it = (0..w * h).filter(|k| best > 0 && of[*k] as usize == best && v.v[*k][0] > 0.0).collect();
    (if best > 0 { sum[best] } else { 0.0 }, of_it)
}

/// What was done to a picture that its edges are judged by.
pub(crate) struct Lit<'a> {
    /// The stops it was lit by, which steepen every step a little.
    pub(crate) ev: f32,
    pub(crate) on_face: Where<'a>,
    /// The cut-out as it was found. The one the picture was made by can't tell of what was wrongly taken from it.
    pub(crate) found: &'a Map<1>,
}

/// The edges of a finished picture (L*a*b*, as all four) against the photo's, with the clean backdrop and the photo's.
pub(crate) fn measure(out: &Map<3>, photo: &Map<3>, set: &Map<3>, back: &Map<3>, a: &Map<1>, cut: &Map<1>, lit: &Lit) -> Edges {
    let (w, h) = (out.w, out.h);
    let r = w.max(h) as f32 / CHECK as f32;
    let (a, m) = (a.sized(w, h), cut.sized(w, h));
    let far = m.away(|v| v >= 0.02);
    // An edge pixel is a mix of the two sides: how far it falls outside the range of what is beside it.
    let ((inner, outer), deep) = rayon::join(|| rayon::join(|| m.away(|v| v > 0.97), || m.away(|v| v < 0.03)), || m.away(|v| v <= 0.97));
    let side: Vec<bool> = m.v.iter().zip(&deep.v).map(|(m, d)| m[0] < 0.01 || (d[0] > 1.0 && d[0] < 16.0 * r + 2.0)).collect();
    let band: Vec<bool> = (0..w * h).map(|k| inner.v[k][0] < 14.0 * r && outer.v[k][0] < 14.0 * r && deep.v[k][0] <= 1.0).collect();
    let soft = out.blur(0.6);
    let soft_photo = photo.blur(0.6);
    let apart = |a: P, b: P| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f32>().sqrt();
    let steeper = 2.2 * (lit.ev.max(0.0) / 3.0).exp2();
    // Each asks one thing, and none needs another's answer: side by side.
    let halo = || {
        let over: Map<3> = out.each(|k, p| std::array::from_fn(|c| p[c] - set.v[k][c])).blur(1.5 * r);
        let ring = over.v.iter().zip(&far.v).filter(|(_, d)| d[0] > 3.0 * r && d[0] < 40.0 * r);
        percentile(ring.map(|(d, _)| (d[0].max(0.0).powi(2) + 0.25 * (d[1].powi(2) + d[2].powi(2))).sqrt()).collect(), 0.95)
    };
    let fringe = || {
        let mut beyond = vec![0f32; w * h];
        let reach = ((16.0 * r).round() as usize).max(2);
        let range = |of: &Map<3>, clean: &Map<3>, c: usize| -> Vec<f32> {
            let pick = |s: f32| of.each(|k, p| [if side[k] { s * p[c] } else { -999.0 }]).most(reach);
            let (hi, lo) = (pick(1.0), pick(-1.0));
            let past = |k: usize| match band[k] && hi.v[k][0] > -900.0 {
                true => (of.v[k][c] - hi.v[k][0].max(clean.v[k][c])).max((-lo.v[k][0]).min(clean.v[k][c]) - of.v[k][c]).max(0.0),
                false => 0.0,
            };
            (0..w * h).into_par_iter().map(past).collect()
        };
        for c in 0..3 {
            // A glint or a coloured strand the photo has there is the person's.
            let (now, before) = rayon::join(|| range(&soft, set, c), || range(&soft_photo, back, c));
            beyond.par_iter_mut().enumerate().for_each(|(k, b)| *b = b.max(now[k] - 1.5 * before[k]));
        }
        let fringe = percentile(beyond.iter().zip(&band).filter(|(_, b)| **b).map(|(v, _)| *v).collect(), 0.99);

        (beyond, fringe)
    };
    let eaten = || {
        let found = lit.found.sized(w, h);
        let calm = |of: &Map<3>| of.blur(0.8 * r.max(0.4));
        let (c_out, c_photo) = (calm(out), calm(photo));
        let gone = |k: usize| {
            let (p, b) = (c_photo.v[k], back.v[k]);
            let (was, is) = (apart(p, b), apart(c_out.v[k], set.v[k]));
            // Shade on the backdrop has its hue: that going is what was wanted.
            let ((c, hue), (bc, bh)) = (polar(p), polar(b));
            let shade = match bc > 15.0 {
                true => c > 0.4 * bc && ((hue - bh + 540.0).rem_euclid(360.0) - 180.0).abs() < 12.0,
                false => c < bc + 6.0 && p[0] < b[0] && p[0] > 0.45 * b[0],
            };
            let face = (lit.on_face)((k % w) as f32 / w as f32, (k / w) as f32 / h as f32);
            (!shade || face) && found.v[k][0] > 0.5 && a.v[k][0] < 0.5 && was > 14.0 && is < 9.0 && is < 0.35 * was
        };
        // (Not a pixel's width along the edge: that is where one cut-out or the other draws it.)
        let gone = opened(&Map { w, h, v: (0..w * h).into_par_iter().map(|k| [gone(k) as u8 as f32]).collect() }, 1);
        let (eaten, eaten_at) = largest_piece(w, h, |k| gone.v[k][0]);
        (eaten / (r * r), eaten_at)
    };
    let stained = || {
        // A step the photo has nothing of within a few pixels: a patch's rim, a hole, a line drawn round someone.
        let of = |p: P, b: P| [p[1] - b[1], p[2] - b[2]];
        let strong = |v: [f32; 2]| v[0].hypot(v[1]);
        let light = |k: usize| back.v[k][0] > 30.0;
        // (Plain backdrop all round it, that is: a pixel beside an edge has a little of the person in it.)
        let busy = Map { w, h, v: (0..w * h).map(|k| [(apart(soft_photo.v[k], back.v[k]) >= 3.5) as u8 as f32]).collect() }.most(1);
        let laid = |k: usize| light(k) && busy.v[k][0] == 0.0 && strong(of(soft.v[k], set.v[k])) > 8.0;
        // On grey and white only: against a coloured backdrop the same colour lies in another direction once that is lit.
        let turned = |k: usize| {
            let (is, was) = (of(soft.v[k], set.v[k]), of(soft_photo.v[k], back.v[k]));
            let along = (is[0] * was[0] + is[1] * was[1]) / (strong(is) * strong(was)).max(1e-6);
            band[k] && light(k) && polar(back.v[k]).0 < 12.0 && strong(is) > 10.0 && strong(was) > 10.0 && along < 0.883
        };
        let on = |f: &(dyn Fn(usize) -> bool + Sync)| Map { w, h, v: (0..w * h).into_par_iter().map(|k| [f(k) as u8 as f32]).collect() };
        // A pixel's width of it is a lens's fringe put right.
        let turned = on(&turned).each(|_, [v]| [-v]).most(1).each(|_, [v]| [-v]).most(1);
        let laid = on(&laid);
        let stains = laid.each(|k, [v]| [100.0 * (v + 2.0 * turned.v[k][0])]).blur(24.0 * r + 1.0);
        let stained = stains.v.iter().fold(0f32, |a, v| a.max(v[0]));
        (stains, stained)
    };
    let torn = || {
        let steps = |of: &Map<3>| {
            let q = of.blur(0.6);
            q.each(|k, p| {
                let (x, y) = (k % w, k / w);
                let to = |j: usize| (0..3).map(|c| (q.v[j][c] - p[c]).powi(2)).sum::<f32>();
                [(if x + 1 < w { to(k + 1) } else { 0.0 } + if y + 1 < h { to(k + w) } else { 0.0 }).sqrt()]
            })
        };
        let (now, before) = (steps(out), steps(photo).most(((3.0 * r).round() as usize).max(1)));
        let beside = |k: usize| deep.v[k][0] < 6.0 * r + 1.0 && inner.v[k][0] < 24.0 * r;
        let seen = photo.each(|_, p| [p[0]]).blur(1.2 * r.max(0.4));
        // Someone on a pale floor melts into their own shade there, and is told from a clean one by their outline: an edge on
        // it is where one belongs. (Colour has to be gone from the shade for that: a moved hand is as soft as it is.)
        let found = lit.found.sized(w, h);
        let (to, of) = rayon::join(|| found.away(|v| v > 0.5), || found.away(|v| v <= 0.5));
        let lightest = photo.each(|k, p| [if found.v[k][0] < 0.5 { p[0] } else { -1.0 }]).most(((7.0 * r).round() as usize).max(1));
        let melts = |k: usize| {
            let b = back.v[k];
            to.v[k][0].max(of.v[k][0]) <= 3.0 * r + 1.0
                && b[0] > 40.0
                && b[1].hypot(b[2]) < 15.0
                && (0.0..0.85 * b[0]).contains(&lightest.v[k][0])
        };
        let torn = |k: usize| {
            !melts(k) && beside(k) && before.v[k][0] < 4.0 && seen.v[k][0] > UNSEEN && now.v[k][0] > steeper * before.v[k][0] + 3.0
        };
        let (torn, torn_at) = largest_piece(w, h, |k| torn(k) as u8 as f32);
        (torn / r, torn_at)
    };
    let lines = || {
        let (now, before) = (light_lines(out, r), light_lines(photo, r).most(((3.0 * r).round() as usize).max(1)));
        let past = |k: usize| if band[k] { now.v[k][0] - steeper * before.v[k][0] - 2.0 } else { 0.0 };
        let (lines, lines_at) = largest_piece(w, h, |k| Some(past(k)).filter(|v| *v > 1.0).unwrap_or(0.0));
        (lines / r, lines_at.into_iter().map(|k| (k, past(k))).collect::<Vec<_>>())
    };
    let patchy = || {
        let patch = patches(out, photo);
        let patchy = {
            let r = patch.w.max(patch.h) as f32 / CHECK as f32;
            patch.v.iter().map(|v| v[0]).sum::<f32>() / (r * r)
        };
        (patch, patchy)
    };
    let (((halo, (beyond, fringe)), ((eaten, eaten_at), (stains, stained))), (((torn, torn_at), (lines, lines_at)), (patch, patchy))) =
        rayon::join(
            || rayon::join(|| rayon::join(halo, fringe), || rayon::join(eaten, stained)),
            || rayon::join(|| rayon::join(torn, lines), patchy),
        );
    // Where to look: at the gravest of them.
    let mut spots = vec![[0f32]; w * h];
    if eaten >= EATEN {
        eaten_at.iter().for_each(|k| spots[*k] = [1.0]);
    } else if torn >= TORN {
        torn_at.iter().for_each(|k| spots[*k] = [1.0]);
    } else if stained >= STAINED {
        spots = stains.v.clone();
    } else if patchy >= PATCHY {
        spots = patch.sized(w, h).v;
    } else if lines >= LINES {
        lines_at.iter().for_each(|(k, past)| spots[*k] = [*past]);
    } else {
        spots.iter_mut().zip(beyond.iter().zip(&band)).filter(|(_, (_, b))| **b).for_each(|(s, (v, _))| *s = [v.max(0.0)]);
    }
    let spots = Map { w, h, v: spots }.blur(4.0 * r + 0.5);
    let worst = (0..w * h).max_by(|i, j| spots.v[*i][0].total_cmp(&spots.v[*j][0])).unwrap_or(0);
    let at = [(worst % w) as f32 / w as f32, (worst / w) as f32 / h as f32];
    let mut edges = Edges { halo, fringe, eaten, smeared: 0.0, torn, lines, stained, patchy, at, ok: true };
    edges.ok = edges.faults().is_empty();
    edges
}
