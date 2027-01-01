//! A second, closer look at a person's outline. The cut-out is made from the whole photo at 1024 pixels, where a hand
//! is forty of them: fingers run together, and a clear heel or a loose lace is lost. Looked at a third of the photo at a
//! time the same model sees them.

use super::*;
use image::{GrayImage, RgbImage};
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// How much of the photo's long edge one look takes in: near enough for fingers, and far enough to see whose they are.
const LOOK: f32 = 0.31;
/// The looks' middles lie this share of a look apart.
const STEP: f32 = 0.6;
/// How far from the first outline a closer look may move it, as a share of the long edge: a lace hangs so far.
const REACH: f32 = 0.032;
/// As far from the outline as cloth hangs that neither look saw.
const HANGS: f32 = 0.05;
/// A look that is wrong about more than this share of itself (what is surely the person, or surely not) saw something else.
const WRONG: f32 = 0.1;
/// Where it is wrong about less, a part of the person cut off by its border, it isn't asked this near to that.
const SHY: f32 = 0.06;

/// The picture of `px` (linear light) to look at closely.
pub(crate) fn closer(px: &[P], w: usize, h: usize, look: Look) -> RgbImage {
    let k = (CHECK as f32 / w.max(h) as f32).min(1.0);
    let (sw, sh) = ((w as f32 * k) as usize, (h as f32 * k) as usize);
    let area = (1.0 / k).round().max(1.0) as usize;
    let mut out = RgbImage::new(sw as u32, sh as u32);
    out.as_mut().as_chunks_mut::<3>().0.par_iter_mut().enumerate().for_each(|(i, o)| {
        let (x, y) = ((i % sw) * w / sw, (i / sw) * h / sh);
        let mut s = [0f32; 3];
        for j in 0..area * area {
            let p = px[(y + j / area).min(h - 1) * w + (x + j % area).min(w - 1)];
            (0..3).for_each(|c| s[c] += p[c]);
        }
        *o = look(s.map(|v| v / (area * area) as f32)).map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8);
    });
    out
}

/// The cut-out `mask` of `img` (upright, [`CHECK`] on its long edge is plenty) with its outline looked at closely, at
/// `img`'s size. Where `cut` can't look, or sees something else, the outline stays.
pub(crate) fn close_up(img: &RgbImage, mask: &GrayImage, cut: impl Fn(&RgbImage) -> anyhow::Result<GrayImage> + Sync) -> GrayImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let first = Map { w: mask.width() as usize, h: mask.height() as usize, v: mask.pixels().map(|p| [p[0] as f32 / 255.0]).collect() };
    let first = first.sized(w, h);
    // (How far off the outline a place is needs no fine grid.)
    let broad = first.long(CHECK / 4);
    let (out, inn) = rayon::join(|| broad.away(|v| v > 0.5), || broad.away(|v| v <= 0.5));
    let far = out.each(|k, [o]| [o.max(inn.v[k][0]) / broad.w.max(broad.h) as f32]);
    let (mut sum, mut weight) = (vec![0f32; w * h], vec![0f32; w * h]);
    // What one look saw, and how much each pixel of it counts; None: nothing to go by.
    let one = |&(x0, y0, side): &(usize, usize, usize)| -> anyhow::Result<Option<(GrayImage, Vec<f32>)>> {
        let part = image::imageops::crop_imm(img, x0 as u32, y0 as u32, side as u32, side as u32).to_image();
        let seen = cut(&part)?;
        let place = |k: usize| (x0 + k % side, y0 + k / side);
        // What it got wrong, on an eighth of the grid: that is for knowing where not to ask it.
        let (sw, n) = (side.div_ceil(8), side / 8 * 8);
        let wrong = Map::of(sw, sw, |i, j| {
            let (i, j) = ((i * 8 + 4).min(n), (j * 8 + 4).min(n));
            let (x, y) = (x0 + i, y0 + j);
            let sure = far.at((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32)[0] > REACH;
            [(sure && (seen.get_pixel(i as u32, j as u32)[0] > 127) != (first.v[y * w + x][0] > 0.5)) as u8 as f32]
        });
        let share = wrong.v.iter().map(|v| v[0]).sum::<f32>() / (sw * sw) as f32;
        // (Nor one that sees hardly anybody where someone is.)
        let (mut is, mut was) = (0usize, 0usize);
        for (k, s) in seen.pixels().enumerate().step_by(5) {
            let (x, y) = place(k);
            is += (s[0] > 127) as usize;
            was += (first.v[y * w + x][0] > 0.5) as usize;
        }
        if share > WRONG || is * 3 < was {
            tracing::debug!("closer look at {x0},{y0} not used: {:.0}% of it is wrong", 100.0 * share);
            return Ok(None);
        }
        let shy = SHY * w.max(h) as f32 / 8.0;
        let trust = wrong.away(|v| v > 0.0).each(|_, [d]| [ss(0.5 * shy, shy, d)]);
        // It counts less towards its own border, where it can't see what goes on; the photo's border is none.
        let side_f = side as f32;
        let ramp = |i: usize, from: usize, n: usize| {
            let (a, b) = (i as f32 + 0.5, side_f - i as f32 - 0.5);
            let a = if from == 0 { side_f } else { a };
            let b = if from + side >= n { side_f } else { b };
            ss(0.02, 0.2, a.min(b) / side_f)
        };
        let counts = (0..side * side).map(|k| {
            let (i, j) = (k % side, k / side);
            ramp(i, x0, w) * ramp(j, y0, h) * trust.at((i as f32 + 0.5) / side_f, (j as f32 + 0.5) / side_f)[0]
        });
        let counts = counts.collect();
        Ok(Some((seen, counts)))
    };
    let all = looks(&broad, w, h);
    let seen: anyhow::Result<Vec<_>> = two_by_two(&all, one).into_iter().collect();
    let seen = match seen {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("no closer look at the outline ({e:#})");
            return mask.clone();
        }
    };
    for ((x0, y0, side), (seen, counts)) in all.into_iter().zip(seen).filter_map(|(at, s)| Some((at, s?))) {
        for (k, (s, t)) in seen.pixels().zip(counts).enumerate() {
            let i = (y0 + k / side) * w + x0 + k % side;
            sum[i] += t * s[0] as f32 / 255.0;
            weight[i] += t;
        }
    }
    let done = first.each(|k, [m]| {
        let (u, v) = (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
        let t = (1.0 - ss(0.8 * REACH, REACH, far.at(u, v)[0])) * weight[k].min(1.0);
        [m + (sum[k] / weight[k].max(1e-6) - m) * t]
    });
    let done = missed(img, not_lost(img, &first, done, &out));
    GrayImage::from_fn(w as u32, h as u32, |x, y| image::Luma([(done.v[y as usize * w + x as usize][0] * 255.0).round() as u8]))
}

/// `f` of each, in order. One is got ready while the graphics card has the other, on threads of their own: rayon's would
/// wait for the card, several photos' looks at once would take all of them, and the picture work would stand still.
fn two_by_two<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let work = || {
        let at = || Some(next.fetch_add(1, Relaxed)).filter(|i| *i < all.len());
        std::iter::from_fn(at).map(|i| (i, f(&all[i]))).collect::<Vec<_>>()
    };
    let mut done = std::thread::scope(|s| {
        let other = s.spawn(work);
        let mut mine = work();
        mine.extend(other.join().unwrap_or_else(|p| std::panic::resume_unwind(p)));
        mine
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

/// `done` with what it gave up of `first` that isn't the backdrop: a black shoe's toe, close up, can pass for none of
/// anybody. `out` is how far off the person a place is, small.
fn not_lost(img: &RgbImage, first: &Map<1>, done: Map<1>, out: &Map<1>) -> Map<1> {
    let (w, h) = (first.w, first.h);
    // (Where the looks disagree, and that isn't the soft edge itself, the first one's word counts.)
    let agreed = done;
    let deep = agreed.away(|v| v <= 0.5);
    let done = agreed.each(|k, [d]| [if first.v[k][0] > 0.9 { d.max(ss(3.0, 7.0, deep.v[k][0]) * first.v[k][0]) } else { d }]);
    let torn = |k: usize| first.v[k][0] > 0.9 && (0.15..0.85).contains(&agreed.v[k][0]);
    let lost = opened(&first.each(|k, [f]| [(f > 0.9 && done.v[k][0] < 0.85) as u8 as f32]), 1);
    if lost.v.iter().all(|v| v[0] == 0.0) && !(0..w * h).any(torn) {
        return done;
    }
    let light = Map { w, h, v: img.as_raw().as_chunks::<3>().0.iter().map(|p| p.map(|v| (v as f32 / 255.0).powf(2.2))).collect() };
    let small = light.sized(out.w, out.h);
    let plain = out.each(|_, [d]| [(d > 0.02 * out.w.max(out.h) as f32) as u8 as f32]);
    let back = small.filled(&plain);
    let calm = light.blur(1.2);
    let isnt = |k: usize| {
        let b = back.at(((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
        off_shade(calm.v[k], b) > 0.05 || luma(calm.v[k]) < 0.22 * luma(b)
    };
    // A solid piece the looks disagree about (a sash one of them left out) is the first one's up to its edge: between the two
    // it would have a rim half there. On a pale set, and with a colour of its own: a sash has 0.6 and more for its light, shade
    // behind a heel 0.15. A dark set's gaps are as dark as what is round them, and a coloured one tells itself later.
    let pale = |b: P| luma(b) > 0.12 && b[0].min(b[1]).min(b[2]) > 0.55 * b[0].max(b[1]).max(b[2]);
    let set = back.v.iter().filter(|b| pale(**b)).count() * 2 > back.v.len();
    let own = calm.each(|k, p| {
        let b = back.at(((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
        [(set && off_shade(p, b) > 0.45 * luma(p).max(1e-4).sqrt()) as u8 as f32]
    });
    let split = opened(&own.each(|k, [o]| [(o > 0.0 && torn(k)) as u8 as f32]), 3);
    let (near, own) = (split.most(10).blur(1.5), own.most(2).blur(1.0));
    let done = done.each(|k, [d]| [d.max(first.v[k][0] * near.v[k][0] * own.v[k][0])]);
    let theirs = lost.each(|k, [l]| [(l > 0.0 && isnt(k)) as u8 as f32]);
    // (A sliver is the shade where a hand touches the floor.)
    let theirs = opened(&theirs, 5).blur(0.8);
    done.each(|k, [d]| [d.max(theirs.v[k][0] * first.v[k][0])])
}

/// `done` with what neither outline had: cloth of a strong colour before a pale set that hangs from the person, as a sash
/// does. Only solid pieces that touch them, near them, and not what goes on past the frame (a curtain, a light's stand).
fn missed(img: &RgbImage, done: Map<1>) -> Map<1> {
    let (w, h) = (done.w, done.h);
    let light = Map { w, h, v: img.as_raw().as_chunks::<3>().0.iter().map(|p| p.map(|v| (v as f32 / 255.0).powf(2.2))).collect() };
    let broad = done.long(CHECK / 4);
    let out = broad.away(|v| v > 0.5);
    let long = broad.w.max(broad.h) as f32;
    let back = light.sized(broad.w, broad.h).filled(&out.each(|_, [d]| [(d > 0.05 * long) as u8 as f32]));
    let pale = |b: P| luma(b) > 0.12 && b[0].min(b[1]).min(b[2]) > 0.55 * b[0].max(b[1]).max(b[2]);
    if back.v.iter().filter(|b| pale(**b)).count() * 2 <= back.v.len() {
        return done;
    }
    let calm = light.blur(1.2);
    let at = |k: usize| (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
    let own = calm.each(|k, p| {
        let (u, v) = at(k);
        [(off_shade(p, back.at(u, v)) > 0.45 * luma(p).max(1e-4).sqrt() && out.at(u, v)[0] < HANGS * long) as u8 as f32]
    });
    let solid = opened(&own.each(|k, [o]| [(o > 0.0 && done.v[k][0] < 0.5) as u8 as f32]), 3);
    if solid.v.iter().all(|v| v[0] == 0.0) {
        return done;
    }
    let is: Vec<bool> = solid.v.iter().map(|v| v[0] > 0.0).collect();
    let (of, n) = matte::joined(&is, w, h);
    let theirs = done.each(|_, [d]| [(d > 0.9) as u8 as f32]).most(6);
    // (How much of each there is, how much touches them, and whether it is cut off by the frame.)
    let mut seen = vec![(0usize, 0usize, false); n + 1];
    for (k, o) in of.iter().enumerate().filter(|(_, o)| **o > 0) {
        let s = &mut seen[*o as usize];
        s.0 += 1;
        s.1 += (theirs.v[k][0] > 0.0) as usize;
        s.2 |= k % w < 2 || k % w + 2 >= w || k / w < 2 || k / w + 2 >= h;
    }
    let least = (w.max(h) as f32 * 0.008).powi(2) as usize;
    let kept = solid.each(|k, _| {
        let (all, touch, cut) = seen[of[k] as usize];
        [(of[k] > 0 && all > least && touch > 0 && !cut) as u8 as f32]
    });
    if kept.v.iter().all(|v| v[0] == 0.0) {
        return done;
    }
    tracing::debug!("closer look: cloth that hangs from them was missed, and is theirs");
    let edge = own.blur(1.0);
    let near = kept.most(5);
    done.each(|k, [d]| [d.max(near.v[k][0] * ss(0.3, 0.7, edge.v[k][0]))])
}

/// Where to look: squares (left, top, side) that have some of the outline in their middle, the whole of it between them.
fn looks(mask: &Map<1>, w: usize, h: usize) -> Vec<(usize, usize, usize)> {
    let side = ((LOOK * w.max(h) as f32) as usize).min(w).min(h);
    let on = |k: usize| {
        let (x, y) = (k % mask.w, k / mask.w);
        let is = mask.v[k][0] > 0.5;
        x + 1 < mask.w && (mask.v[k + 1][0] > 0.5) != is || y + 1 < mask.h && (mask.v[k + mask.w][0] > 0.5) != is
    };
    let edge: Vec<[f32; 2]> = (0..mask.w * mask.h)
        .filter(|k| on(*k))
        .map(|k| [(k % mask.w) as f32 / mask.w as f32 * w as f32, (k / mask.w) as f32 / mask.h as f32 * h as f32])
        .collect();
    let starts = |n: usize| {
        let steps = ((n - side) as f32 / (STEP * side as f32)).ceil() as usize;
        (0..=steps).map(move |i| (n - side) * i / steps.max(1))
    };
    let middle = |a: f32, from: usize, n: usize| {
        let b = (1.0 - STEP) / 2.0 * side as f32;
        (from == 0 || a >= from as f32 + b) && (from + side >= n || a <= (from + side) as f32 - b)
    };
    starts(h)
        .flat_map(|y| starts(w).map(move |x| (x, y, side)))
        .filter(|(x, y, _)| edge.iter().any(|p| middle(p[0], *x, w) && middle(p[1], *y, h)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, Rgb, imageops};

    const W: u32 = 600;
    const H: u32 = 900;

    /// A body with a thin lace on it, which the first cut-out missed.
    fn scene() -> (RgbImage, GrayImage) {
        let body = |x: u32, y: u32| (200..400).contains(&x) && (100..800).contains(&y);
        let lace = |x: u32, y: u32| (400..418).contains(&x) && (600..603).contains(&y);
        let img = RgbImage::from_fn(W, H, |x, y| if body(x, y) || lace(x, y) { Rgb([250; 3]) } else { Rgb([5; 3]) });
        (img, GrayImage::from_fn(W, H, |x, y| Luma([if body(x, y) { 255 } else { 0 }])))
    }

    #[test]
    fn a_closer_look_finds_the_lace_and_leaves_the_rest() {
        let (img, mask) = scene();
        let done = close_up(&img, &mask, |p| Ok(imageops::grayscale(p)));
        assert!(done.get_pixel(408, 601)[0] > 200, "the lace: {}", done.get_pixel(408, 601)[0]);
        assert!(done.get_pixel(300, 400)[0] > 250 && done.get_pixel(50, 50)[0] < 5);
    }

    #[test]
    fn a_look_that_saw_something_else_changes_nothing() {
        let (img, mask) = scene();
        let done = close_up(&img, &mask, |p| Ok(GrayImage::new(p.width(), p.height())));
        for (x, y) in [(206, 106), (393, 106), (206, 793), (393, 793), (206, 450), (300, 450)] {
            assert!(done.get_pixel(x, y)[0] > 200, "{x},{y}: {}", done.get_pixel(x, y)[0]);
        }
        assert!(done.get_pixel(190, 450)[0] < 5 && done.get_pixel(300, 90)[0] < 5);
        assert!(close_up(&img, &mask, |_| anyhow::bail!("no model")) == mask);
    }

    /// A ribbon that one look sees and the next doesn't is whole, with no rim half there; shade they disagree about stays.
    #[test]
    fn what_the_looks_disagree_about_is_whole_to_its_edge() {
        let is = |x: u32, y: u32| (200..400).contains(&x) && (100..800).contains(&y) || (440..480).contains(&x) && (100..800).contains(&y);
        let gap = |x: u32, y: u32| (440..480).contains(&x) && (640..700).contains(&y);
        let img = RgbImage::from_fn(W, H, |x, y| {
            if gap(x, y) {
                Rgb([122, 116, 114])
            } else if is(x, y) {
                Rgb([150, 20, 40])
            } else {
                Rgb([200; 3])
            }
        });
        let mask = GrayImage::from_fn(W, H, |x, y| Luma([if is(x, y) { 255 } else { 0 }]));
        let first = Map { w: W as usize, h: H as usize, v: mask.pixels().map(|p| [p[0] as f32 / 255.0]).collect() };
        let done = first.each(|k, [f]| {
            let (x, y) = (k % W as usize, k / W as usize);
            [if (440..480).contains(&x) && ((300..600).contains(&y) || (640..700).contains(&y)) { 0.5 * f } else { f }]
        });
        let out = first.long(150).away(|v| v > 0.5);
        let done = not_lost(&img, &first, done, &out);
        for (x, y) in [(441, 450), (460, 450), (478, 450), (460, 300)] {
            assert!(done.v[y * W as usize + x][0] > 0.95, "{x},{y}: {}", done.v[y * W as usize + x][0]);
        }
        assert!(done.v[450 * W as usize + 484][0] < 0.05);
        assert!(done.v[670 * W as usize + 444][0] < 0.6, "{}", done.v[670 * W as usize + 444][0]);
    }

    /// A sash both outlines left out is found by its colour; a red curtain apart from them, and shade, are not theirs.
    #[test]
    fn a_sash_nobody_saw_is_theirs() {
        let body = |x: u32, y: u32| (200..400).contains(&x) && (100..800).contains(&y);
        let sash = |x: u32, y: u32| (176..200).contains(&x) && (300..520).contains(&y);
        let img = RgbImage::from_fn(W, H, |x, y| {
            if body(x, y) || sash(x, y) || x > 560 {
                Rgb([150, 20, 40])
            } else if (400..430).contains(&x) && y > 700 {
                Rgb([122, 112, 110])
            } else {
                Rgb([200; 3])
            }
        });
        let m = Map::of(W as usize, H as usize, |x, y| [body(x as u32, y as u32) as u8 as f32]);
        let done = missed(&img, m);
        let at = |x: usize, y: usize| done.v[y * W as usize + x][0];
        assert!(at(188, 400) > 0.95 && at(179, 310) > 0.9, "the sash: {} {}", at(188, 400), at(179, 310));
        assert!(at(170, 400) < 0.05 && at(415, 750) < 0.05 && at(580, 400) < 0.05);
    }

    /// Of what the close look gives up, a dark toe stays and the backdrop seen in a gap goes.
    #[test]
    fn what_is_surely_no_backdrop_is_not_given_up() {
        let (toe, gap) =
            (|x: u32, y: u32| (200..230).contains(&x) && y > 770, |x: u32, y: u32| (370..400).contains(&x) && (500..530).contains(&y));
        let body = |x: u32, y: u32| (200..400).contains(&x) && (100..800).contains(&y);
        let img = RgbImage::from_fn(W, H, |x, y| match (body(x, y), toe(x, y), gap(x, y)) {
            (true, _, true) | (false, ..) => Rgb([220, 60, 130]),
            (_, true, _) => Rgb([20, 20, 24]),
            _ => Rgb([190, 140, 110]),
        });
        let mask = GrayImage::from_fn(W, H, |x, y| Luma([if body(x, y) { 255 } else { 0 }]));
        let seen =
            |p: &RgbImage| Ok(GrayImage::from_fn(p.width(), p.height(), |x, y| Luma([if p.get_pixel(x, y)[1] > 100 { 255 } else { 0 }])));
        let done = close_up(&img, &mask, seen);
        assert!(done.get_pixel(214, 786)[0] > 200, "the toe: {}", done.get_pixel(214, 786)[0]);
        assert!(done.get_pixel(385, 515)[0] < 30, "the gap: {}", done.get_pixel(385, 515)[0]);
    }

    #[test]
    fn the_looks_cover_the_outline() {
        let (_, mask) = scene();
        let m = Map { w: W as usize, h: H as usize, v: mask.pixels().map(|p| [p[0] as f32 / 255.0]).collect() };
        let all = looks(&m, W as usize, H as usize);
        for (x, y) in [(200, 100), (399, 799), (200, 450), (300, 100), (399, 333)] {
            assert!(all.iter().any(|(a, b, s)| (*a + s / 10..a + s - s / 10).contains(&x) && (*b + s / 10..b + s - s / 10).contains(&y)));
        }
        assert!(all.len() < 16, "{}", all.len());
    }
}
