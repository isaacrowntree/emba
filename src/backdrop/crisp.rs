//! Soft eyes, brows and lips made crisp: a face a little out of focus or moving, as far as it is soft. Only the
//! features' own lines are drawn harder, never past the light beside them, so no skin is sharpened and no halo drawn
//! (ADR 0023: never crunchy).

use super::map::{Map, inside, ss};
use super::skin::{lab, unlab};
use crate::faces::Regions;
use rayon::prelude::*;

/// Share of a feature's fine light and shade added again at the most, by how wide a blur tells it (px of a 7008 px frame).
const MOST: f32 = 0.9;
const WIDE: f32 = 1.7;
/// The steepest step at the eyes, % of their light and dark a pixel: soft below the first, left alone above the second.
/// (Of 137 finished portraits half are above 18, a tenth below 12.)
const SOFT: [f32; 2] = [11.0, 19.0];

/// What the features are drawn harder by (0: crisp already, or no eyes to be seen).
pub(crate) fn features(out: &mut Map<3>, face: &Regions) -> f32 {
    let (w, h) = (out.w as f32, out.h as f32);
    let px = |p: &[f32; 2]| [p[0] * w, p[1] * h];
    let of = |ps: &[[f32; 2]]| ps.iter().map(px).collect::<Vec<_>>();
    let (eyes, brows, lips) = (face.eyes.each_ref().map(|e| of(e)), face.brows.each_ref().map(|b| of(b)), of(&face.lips));
    let all = || eyes.iter().chain(&brows).flatten().chain(&lips);
    if eyes.iter().all(|e| e.len() < 3) {
        return 0.0;
    }
    let around = |ps: &mut dyn Iterator<Item = &[f32; 2]>| {
        ps.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])
    };
    let eye =
        eyes.iter().filter(|e| e.len() > 2).map(|e| around(&mut e.iter())).map(|b| (b[2] - b[0]).hypot(b[3] - b[1])).fold(0.0, f32::max);
    if eye < 12.0 {
        return 0.0;
    }
    let b = around(&mut all());
    let (x0, y0) = ((b[0] - eye).max(0.0) as usize, (b[1] - eye).max(0.0) as usize);
    let (x1, y1) = (((b[2] + eye).max(0.0) as usize).min(out.w), ((b[3] + eye).max(0.0) as usize).min(out.h));
    if x1 <= x0 + 8 || y1 <= y0 + 8 {
        return 0.0;
    }
    let (cw, ch) = (x1 - x0, y1 - y0);
    let light = Map::of(cw, ch, |x, y| [lab(out.v[(y + y0) * out.w + x + x0])[0]]);
    // The crisper of the two eyes tells: the other may be turned away.
    let step =
        eyes.iter().filter(|e| e.len() > 2).map(|e| crispness(&light, around(&mut e.iter()), [x0 as f32, y0 as f32])).fold(0.0, f32::max);
    let much = MOST * (1.0 - ss(SOFT[0], SOFT[1], step));
    if step == 0.0 || much < 0.02 {
        return 0.0;
    }
    // Where: each eye with its lashes, the brows, the lips; on a small grid, its edge soft.
    let cell = (eye / 24.0).max(1.0);
    let grown = |ps: &[[f32; 2]], k: f32| {
        let n = ps.len().max(1) as f32;
        let c = ps.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
        // (Never thinner than a lash is long, a shut eye too.)
        ps.iter()
            .map(|p| {
                let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
                let r = dx.hypot(dy).max(1e-3);
                [c[0] + dx * (k + 0.16 * eye / r), c[1] + dy * (k + 0.16 * eye / r)]
            })
            .collect::<Vec<_>>()
    };
    let parts: Vec<_> = eyes.iter().map(|e| grown(e, 1.15)).chain([grown(&lips, 1.02)]).filter(|p| p.len() > 2).collect();
    let near = |x: f32, y: f32| brows.iter().flat_map(|b| b.windows(2)).any(|s| along(s[0], s[1], [x, y]) < 0.13 * eye);
    let place = Map::of(((cw as f32 / cell).ceil() as usize).max(1), ((ch as f32 / cell).ceil() as usize).max(1), |x, y| {
        let (x, y) = ((x as f32 + 0.5) * cell + x0 as f32, (y as f32 + 0.5) * cell + y0 as f32);
        [(parts.iter().any(|p| inside(p, x, y)) || near(x, y)) as u8 as f32]
    })
    .blur(1.5);
    let base = light.blur(WIDE * (w.max(h) / 7008.0).clamp(0.4, 1.5));
    let wide = out.w;
    out.v.par_chunks_mut(wide).enumerate().skip(y0).take(ch).for_each(|(y, row)| {
        let cy = y - y0;
        for cx in 0..cw {
            let [on] = place.at((cx as f32 + 0.5) / (cw as f32), (cy as f32 + 0.5) / (ch as f32));
            if on < 0.01 {
                continue;
            }
            let k = cy * cw + cx;
            let (l, d) = (light.v[k][0], light.v[k][0] - base.v[k][0]);
            // What is hardly there is grain or skin.
            let add = much * on * d.signum() * (d.abs() - 0.4).max(0.0);
            if add == 0.0 {
                continue;
            }
            let (mut lo, mut hi) = (l, l);
            for r in light.v[..].chunks(cw).skip(cy.saturating_sub(2)).take(cy.min(2) + 3) {
                for v in &r[cx.saturating_sub(2)..(cx + 3).min(cw)] {
                    (lo, hi) = (lo.min(v[0]), hi.max(v[0]));
                }
            }
            let q = lab(row[cx + x0]);
            row[cx + x0] = unlab([(l + add).clamp(lo - 1.0, hi + 1.0), q[1], q[2]]);
        }
    });
    much
}

/// The steepest step in a box, % of the box's light and dark a pixel.
fn crispness(light: &Map<1>, b: [f32; 4], from: [f32; 2]) -> f32 {
    let (w, h) = (light.w, light.h);
    let grow = 0.25 * (b[2] - b[0]).max(b[3] - b[1]);
    let at = |v: f32, n: usize| (v.max(1.0) as usize).min(n.saturating_sub(1));
    let (x0, x1) = (at(b[0] - from[0] - grow, w), at(b[2] - from[0] + grow, w));
    let (y0, y1) = (at(b[1] - from[1] - grow, h), at(b[3] - from[1] + grow, h));
    let l = |x: usize, y: usize| light.v[y * w + x][0];
    let (mut all, mut steps) = (vec![], vec![]);
    for y in y0..y1 {
        for x in x0..x1 {
            let gx = (l(x + 1, y - 1) + 2.0 * l(x + 1, y) + l(x + 1, y + 1) - l(x - 1, y - 1) - 2.0 * l(x - 1, y) - l(x - 1, y + 1)) / 8.0;
            let gy = (l(x - 1, y + 1) + 2.0 * l(x, y + 1) + l(x + 1, y + 1) - l(x - 1, y - 1) - 2.0 * l(x, y - 1) - l(x + 1, y - 1)) / 8.0;
            steps.push(gx.hypot(gy));
            all.push(l(x, y));
        }
    }
    if all.len() < 100 {
        return 0.0;
    }
    let share = |v: &mut Vec<f32>, q: f32| {
        let k = ((v.len() - 1) as f32 * q) as usize;
        *v.select_nth_unstable_by(k, f32::total_cmp).1
    };
    let range = share(&mut all, 0.98) - share(&mut all, 0.02);
    100.0 * share(&mut steps, 0.98) / range.max(8.0)
}

fn along(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A light face with two dark eyes, their edges `soft` px wide, and fine skin texture.
    fn face(soft: f32) -> (Map<3>, Regions) {
        let (w, h) = (600usize, 600usize);
        let eye = |cx: f32| {
            (0..16)
                .map(|i| (i as f32 / 16.0 * std::f32::consts::TAU).sin_cos())
                .map(|(s, c)| [(cx + 40.0 * c) / 600.0, (250.0 + 16.0 * s) / 600.0])
                .collect::<Vec<_>>()
        };
        let at = |x: f32, y: f32, cx: f32| (((x - cx) / 40.0).hypot((y - 250.0) / 16.0) - 1.0) * 16.0;
        let m = Map::of(w, h, |x, y| {
            let (fx, fy) = (x as f32, y as f32);
            let d = at(fx, fy, 200.0).min(at(fx, fy, 400.0));
            let skin = 70.0 + ((x * 7 + y * 13) % 5) as f32 * 0.15;
            unlab([20.0 + (skin - 20.0) * (0.5 + d / soft).clamp(0.0, 1.0), 12.0, 18.0])
        });
        (m, Regions { eyes: [eye(200.0), eye(400.0)], ..Default::default() })
    }

    #[test]
    fn soft_eyes_get_crisper_and_crisp_eyes_and_skin_stay() {
        let (was, f) = face(12.0);
        let mut now = was.clone();
        assert!(features(&mut now, &f) > 0.3, "soft eyes are sharpened");
        let l = |m: &Map<3>, x: usize, y: usize| lab(m.v[y * 600 + x])[0];
        let steepest = |m: &Map<3>| (225..262).map(|y| (l(m, 200, y + 1) - l(m, 200, y)).abs()).fold(0.0, f32::max);
        assert!(steepest(&now) > 1.03 * steepest(&was), "{} then {}", steepest(&was), steepest(&now));
        // The cheek is not touched, and no light line is drawn round an eye.
        assert_eq!(was.v[450 * 600 + 300], now.v[450 * 600 + 300]);
        let most = |m: &Map<3>| (150..350).map(|y| l(m, 200, y)).fold(0.0, f32::max);
        assert!(most(&now) < most(&was) + 1.1);

        let (was, f) = face(2.0);
        let mut now = was.clone();
        assert_eq!(features(&mut now, &f), 0.0);
        assert!(now.v == was.v, "crisp eyes stay as they are");
    }

    #[test]
    fn a_face_without_eyes_is_left() {
        let (mut m, _) = face(12.0);
        assert_eq!(features(&mut m, &Regions::default()), 0.0);
    }
}
