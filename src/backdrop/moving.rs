//! A hand that moved while the shutter was open. Its edge is wide, and partly backdrop all the way: told who is there
//! pixel by pixel it turns hard and bumpy, with specks where two fingers' blurs meet. Before a coloured backdrop the
//! colour says how much of a pixel is theirs, and the edge stays as soft as the photo has it.

use super::*;
use rayon::prelude::*;

/// How much of the change from the backdrop to the person comes within four pixels of [`GRID`]: on an edge that moved, and
/// on a sharp one.
const SHARP: (f32, f32) = (0.56, 0.76);

/// How far round the place a hand is looked for, as a share of the long edge.
const HAND: f32 = 0.11;

/// Where the person's edge is blurred by more than the lens, and their colour there.
pub(crate) struct Moving {
    /// How surely, 0…1.
    pub(crate) t: Map<1>,
    /// Their colour past the blur.
    pub(crate) own: Map<3>,
    /// Where it can't be seen through, 0…1.
    pub(crate) whole: Map<1>,
}

/// How much of a pixel is the person's: what is left when the backdrop's light in it is taken away, in whatever light
/// either is.
pub(crate) fn share(p: P, b: P, f: P) -> f32 {
    let s: P = std::array::from_fn(|c| 1.0 / (b[c].max(f[c]).max(0.0).sqrt() * 0.5 + 0.02));
    let dot = |x: P, y: P| (0..3).map(|c| x[c] * y[c] * s[c] * s[c]).sum::<f32>();
    let (ff, bb, fb, pf, pb) = (dot(f, f), dot(b, b), dot(f, b), dot(p, f), dot(p, b));
    let det = ff * bb - fb * fb;
    if det < 1e-3 * ff * bb {
        return 1.0;
    }
    let backdrops = (pb * ff - pf * fb) / det;
    // (Skin's own colour varies, and so does the backdrop's: a little is nothing. What is left of a gap in shade is dark.)
    1.0 - ((backdrops - 0.05) / 0.9).clamp(0.0, 1.0)
}

/// Looks for it on `calm`, the photo at [`GRID`], before the clean `back`. `m` is the cut-out, `cut` where the person is, and `near`
/// the place to look at (fractions).
pub(crate) fn moving(calm: &Map<3>, back: &Map<3>, m: &Map<1>, cut: &Cut, on_face: Where, near: [f32; 2]) -> Option<Moving> {
    let (w, h) = (m.w, m.h);
    let g = w.max(h) as f32 / CHECK as f32;
    let at = |k: usize| (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
    // Only round there: what hangs on it is no longer than a hand.
    let by = |u: f32, v: f32| ((u - near[0]) * w as f32).hypot((v - near[1]) * h as f32) / w.max(h) as f32;
    // Not down where the floor shines on them, nor on a face.
    let here = |k: usize| {
        let (b, (u, v)) = (back.v[k], at(k));
        b[0].min(b[1]).min(b[2]) < 0.55 * b[0].max(b[1]).max(b[2])
            && (v - cut.top) / cut.tall.max(1e-3) < 0.75
            && !on_face(u, v)
            && by(u, v) < HAND
    };
    let (from_in, to_out) = rayon::join(|| m.away(|v| v > 0.5), || m.away(|v| v <= 0.5));
    let off = calm.each(|k, p| [off_shade(p, back.v[k]).min(0.12)]);
    let n = ((22.0 * g).round() as usize).max(2);
    // A painted nail's colour isn't the finger's: what is far from the colour of most of them round it is left out.
    let fair = |k: usize| ss(0.2, 0.35, luma(calm.v[k]) / luma(back.v[k]).max(1e-5));
    let skin = off.each(|k, [v]| [(to_out.v[k][0] > 6.0 * g && v > 0.03 && fair(k) > 0.5) as u8 as f32]);
    let around = calm.blur_by(&skin, 40.0 * g);
    let other = off.each(|k, _| [(off_shade(calm.v[k], around.v[k]) > 0.05) as u8 as f32]).most(((7.0 * g).round() as usize).max(2));
    let off = off.each(|k, [v]| [if other.v[k][0] == 0.0 { v } else { 0.0 }]);
    let most = off.each(|k, [v]| [if to_out.v[k][0] > 0.0 { v } else { 0.0 }]).most(n);
    let deep = off.each(|k, [v]| [(to_out.v[k][0] > 12.0 * g && v > 0.96 * most.v[k][0] && v > 0.03 && fair(k) > 0.5) as u8 as f32]);
    if deep.v.iter().all(|v| v[0] == 0.0) {
        return None;
    }
    let own = calm.filled(&deep).blur(3.0 * g);
    // Of the outline, how much is wide: nowhere near it is there an abrupt change, in any colour, as a share of the whole
    // change there. (Pink light on a shoulder comes on slowly too, but the shoulder ends at once.)
    let d = ((4.0 * g).round() as usize).max(1);
    let px = |v: f32| ((v * g).round() as usize).max(2);
    let edge = m.each(|k, _| {
        let (x, y) = (k % w, k / w);
        let is = from_in.v[k][0].max(to_out.v[k][0]) < 2.5 && here(k) && x >= d && y >= d && x + d < w && y + d < h;
        [is as u8 as f32]
    });
    let steep: Vec<(Map<1>, Map<1>)> = (0..3)
        .into_par_iter()
        .map(|c| {
            let light = calm.each(|_, p| [p[c].max(0.0).sqrt()]);
            let slant = (d as f32 * 0.707).round().max(1.0) as usize;
            let step = light.each(|k, _| {
                let (x, y) = (k % w, k / w);
                if x < d || y < d || x + d >= w || y + d >= h {
                    return [0.0];
                }
                let step = |n: usize| (light.v[k + n][0] - light.v[k - n][0]).abs();
                [step(d).max(step(d * w)).max(step(slant * w + slant)).max(step(slant * w - slant))]
            });
            let (hi, lo) = rayon::join(|| light.most(px(14.0)), || light.each(|_, [v]| [1e3 - v]).most(px(14.0)));
            (step.most(px(7.0)), hi.each(|k, [v]| [v - (1e3 - lo.v[k][0])]))
        })
        .collect();
    let wide = edge.each(|k, [e]| {
        let (step, all) = (0..3).map(|c| (steep[c].0.v[k][0], steep[c].1.v[k][0])).fold((1.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        [e * (1.0 - ss(SHARP.0, SHARP.1, step / f32::max(all, 0.02)))]
    });
    let s = 12.0 * g;
    let (wide, edge) = rayon::join(|| wide.blur(s), || edge.blur(s));
    let t = wide.each(|k, [v]| {
        let [e] = edge.v[k];
        [ss(0.55, 0.8, v / e.max(1e-4)) * ss(0.03, 0.08, e)]
    });
    // All of such a hand, not a stretch of an arm: and not a spot.
    let core = opened(&t.each(|_, [v]| [(v > 0.5) as u8 as f32]), ((12.0 * g).round() as usize).max(2));
    if core.v.iter().all(|v| v[0] == 0.0) {
        return None;
    }
    let close = core.most(((16.0 * g).round() as usize).max(2)).blur(5.0 * g);
    let t = close.each(|k, [v]| [ss(0.1, 0.9, v) * here(k) as u8 as f32 * (1.0 - ss(40.0 * g, 60.0 * g, from_in.v[k][0]))]).blur(2.0 * g);
    // The middle of a finger is whole, however pink its knuckle.
    let whole = to_out.each(|_, [d]| [ss(9.0 * g, 22.0 * g, d)]).blur(2.0 * g);
    Some(Moving { t, own, whole })
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 1168;
    const H: usize = 1752;
    const SKIN: P = [0.30, 0.17, 0.12];
    const PINK: P = [0.40, 0.06, 0.16];

    /// Two fingers of a body before pink, the picture blurred by `s`, and the cut-out a model makes of it: hard.
    fn hand(s: f32) -> (Map<3>, Map<1>, Map<1>) {
        let on = |x: usize, y: usize| {
            (400..700).contains(&x) && (300..1500).contains(&y)
                || (700..820).contains(&x) && ((600..640).contains(&y) || (652..692).contains(&y))
        };
        let is = Map::of(W, H, |x, y| [on(x, y) as u8 as f32]).blur(s);
        let i = is.each(|_, [a]| std::array::from_fn(|c| PINK[c] + (SKIN[c] - PINK[c]) * a));
        let m = is.each(|_, [a]| [(a > 0.4) as u8 as f32]);
        (i, is, m)
    }

    fn found(s: f32) -> (Option<Moving>, Map<3>, Map<1>) {
        let (i, is, m) = hand(s);
        let back = i.each(|_, _| PINK);
        let cut = Cut { m: m.clone(), top: 300.0 / H as f32, tall: 1200.0 / H as f32, close: false };
        (moving(&i.blur(0.5), &back, &m, &cut, &|_, _| false, [760.0 / W as f32, 645.0 / H as f32]), i, is)
    }

    #[test]
    fn a_blurred_hand_is_found_and_its_edge_is_as_soft_as_the_photos() {
        let (found, i, is) = found(5.0);
        let found = found.expect("it moved");
        for y in 592..700 {
            let k = y * W + 760;
            assert!(found.t.v[k][0] > 0.8 || is.v[k][0] > 0.97, "{y}: {}", found.t.v[k][0]);
            let a = share(i.v[k], PINK, found.own.v[k]);
            assert!((a - is.v[k][0]).abs() < 0.18, "{y}: {a} for {}", is.v[k][0]);
        }
    }

    #[test]
    fn a_sharp_edge_is_left_alone() {
        assert!(found(0.9).0.is_none());
    }

    #[test]
    fn a_share_is_told_in_any_light() {
        for (k, a) in [(1.0, 0.0), (0.6, 0.0), (1.0, 1.0), (0.5, 1.0), (1.4, 1.0)] {
            let p: P = std::array::from_fn(|c| k * (PINK[c] + (SKIN[c] - PINK[c]) * a));
            // (A backdrop in shade keeps its share of what light is left.)
            assert!((share(p, PINK.map(|v| v * if a == 0.0 { k } else { 1.0 }), SKIN) - a).abs() < 0.02, "{k} {a}");
        }
    }
}
