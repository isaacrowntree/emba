//! Colour as the eye has it (L*a*b*), and a person's own skin measured in it.

use super::*;
use crate::faces::Regions;

/// A person's own skin, as their camera drew it on a well lit face: lightness, colour strength and hue (L*C*h°).
/// What the finish keeps to. There is no skin tone it aims at by itself: brown skin made light, or every
/// undertone turned to one, is the commonest fault of retouching.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, specta::Type, schemars::JsonSchema)]
pub struct Skin {
    pub light: f32,
    pub strength: f32,
    pub hue: f32,
}

impl Skin {
    /// Of the largest face in a picture (display sRGB; the outlines in fractions of it).
    pub fn of(img: &image::RgbImage, faces: &[Regions]) -> Option<Skin> {
        let outline = hull(&largest(faces)?.contour);
        let (w, h) = (img.width() as f32, img.height() as f32);
        let on: Vec<P> = img
            .enumerate_pixels()
            .filter(|(x, y, _)| inside(&outline, (*x as f32 + 0.5) / w, (*y as f32 + 0.5) / h))
            .map(|(_, _, p)| lab(p.0.map(|v| v as f32 / 255.0)))
            .filter(|p| skin_like(*p) > 0.5)
            .collect();
        (on.len() > 200).then(|| {
            let mid = |f: &dyn Fn(P) -> f32| percentile(on.iter().map(|p| f(*p)).collect(), 0.5);
            Skin { light: mid(&|p| p[0]), strength: mid(&|p| polar(p).0), hue: mid(&|p| polar(p).1) }
        })
    }

    /// The middle of several: one person's, over the frames of a set.
    pub fn middle(all: &[Skin]) -> Option<Skin> {
        let mid = |f: &dyn Fn(&Skin) -> f32| percentile(all.iter().map(f).collect(), 0.5);
        (!all.is_empty()).then(|| Skin { light: mid(&|s| s.light), strength: mid(&|s| s.strength), hue: mid(&|s| s.hue) })
    }
}

/// How alive lit skin looks in a finished picture, measured on the body (L*a*b*). Lit skin has shade and shine, and its
/// colour turns with them, deep in the one and pale in the other; evened out it is matte.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct Shape {
    /// How far the shade goes below the middle of it (5th percentile), and the shine above (95th).
    pub shade: f32,
    pub shine: f32,
    /// How much stronger the colour is in the shade than in the shine.
    pub turn: f32,
    /// How much lighter the face is than the body. None where no face is seen.
    pub lead: Option<f32>,
}

impl Shape {
    /// Of a picture in L*a*b*, by where its skin is and which of it is the face's. None with too little of the body bare.
    pub(crate) fn of(seen: &Map<3>, skin: &Map<1>, face: &Map<1>) -> Option<Shape> {
        let (w, h) = (seen.w, seen.h);
        let picked = |on_face: bool| -> Vec<P> {
            let of = |k: usize| {
                let (u, v) = (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
                (skin.at(u, v)[0] > 0.8 && (face.at(u, v)[0] > 0.5) == on_face).then_some(seen.v[k])
            };
            (0..w * h).filter_map(of).collect()
        };
        let (body, face) = (picked(false), picked(true));
        let few = w * h / 4_000;
        if body.len() < 4 * few {
            return None;
        }
        let light = |of: &[P], p: f32| percentile(of.iter().map(|v| v[0]).collect(), p);
        let (low, mid, high) = (light(&body, 0.05), light(&body, 0.5), light(&body, 0.95));
        let colour = |from: f32, to: f32| {
            let (from, to) = (light(&body, from), light(&body, to));
            percentile(body.iter().filter(|p| (from..=to).contains(&p[0])).map(|p| polar(*p).0).collect(), 0.5)
        };
        let lead = (face.len() >= few).then(|| light(&face, 0.5) - mid);
        Some(Shape { shade: mid - low, shine: high - mid, turn: colour(0.15, 0.4) - colour(0.9, 1.0), lead })
    }
}

/// Skin lit in the backdrop's own colour (a thigh low over a pink floor), 0…1: redder and stronger than the person's skin,
/// and fading into it. Red cloth and nails are as red, but end at a hard edge. `seen` is L*a*b*.
pub(crate) fn lit_by_floor(seen: &Map<3>, who: &Map<1>, skin: &Map<1>, own: Skin, g: f32) -> Map<1> {
    let (w, h) = (seen.w, seen.h);
    let calm = seen.blur_by(&who.each(|_, [a]| [ss(0.9, 1.0, a) + 1e-4]), 5.0 * g);
    let redder = |p: P| {
        let (c, hue) = polar(p);
        let off = (own.hue - hue + 540.0).rem_euclid(360.0) - 180.0;
        ss(8.0, 20.0, off)
            * (1.0 - ss(75.0, 95.0, off))
            * ss(0.9, 1.15, c / (own.strength * (p[0] / own.light.max(1.0)).clamp(0.3, 1.0)).max(4.0))
    };
    let red = calm.each(|k, p| [redder(p) * ss(0.8, 1.0, who.v[k][0])]);
    let (of, n) = joined(&red.v.iter().map(|v| v[0] > 0.3).collect::<Vec<_>>(), w, h);
    // The step from it to what is beside it.
    let reach = ((5.0 * g).round() as usize).max(2);
    let mut steps: Vec<Vec<f32>> = vec![vec![]; n + 1];
    for k in (0..w * h).filter(|k| of[*k] > 0) {
        let (x, y) = (k % w, k / w);
        let beside = [
            (x >= reach).then(|| k - reach),
            (x + reach < w).then(|| k + reach),
            (y >= reach).then(|| k - reach * w),
            (y + reach < h).then(|| k + reach * w),
        ];
        for to in beside.into_iter().flatten().filter(|to| of[*to] == 0 && who.v[*to][0] > 0.95) {
            let (a, b) = (calm.v[k], calm.v[to]);
            steps[of[k] as usize].push((a[1] - b[1]).hypot(a[2] - b[2]));
        }
    }
    let near = skin.blur(14.0 * g);
    let mut by = vec![0.0f32; n + 1];
    (0..w * h).for_each(|k| by[of[k] as usize] = by[of[k] as usize].max(near.v[k][0]));
    let soft: Vec<f32> = steps
        .into_iter()
        .enumerate()
        .map(|(p, s)| {
            if p == 0 || s.len() < 8 || by[p] < 0.15 {
                return 0.0;
            }
            let step = percentile(s, 0.5);
            1.0 - ss(FADES.0, FADES.1, step)
        })
        .collect();
    red.each(|k, [r]| [r * soft[of[k] as usize]]).blur(3.0 * g)
}

/// The step in colour, over a few pixels, where floor-lit skin turns into the rest of it; at red cloth's edge it is more.
const FADES: (f32, f32) = (7.0, 12.0);

pub(crate) fn largest(faces: &[Regions]) -> Option<&Regions> {
    let tall = |f: &Regions| {
        let s = f.contour.iter().fold([1f32, 0f32], |s, p| [s[0].min(p[1]), s[1].max(p[1])]);
        s[1] - s[0]
    };
    faces.iter().max_by(|a, b| tall(a).total_cmp(&tall(b)))
}

#[inline]
pub(crate) fn luma(p: P) -> f32 {
    0.3 * p[0] + 0.6 * p[1] + 0.1 * p[2]
}

/// L*a*b* (D65) of display sRGB, and back.
#[inline]
pub(crate) fn lab(p: P) -> P {
    let l = p.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let x = f((0.412453 * l[0] + 0.35758 * l[1] + 0.180423 * l[2]) / 0.950456);
    let y = f(0.212671 * l[0] + 0.71516 * l[1] + 0.072169 * l[2]);
    let z = f((0.019334 * l[0] + 0.119193 * l[1] + 0.950227 * l[2]) / 1.088754);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

#[inline]
pub(crate) fn unlab(p: P) -> P {
    let fy = (p[0] + 16.0) / 116.0;
    let g = |t: f32| if t > 0.206893 { t * t * t } else { (t - 16.0 / 116.0) / 7.787 };
    let (x, y, z) = (g(fy + p[1] / 500.0) * 0.950456, g(fy), g(fy - p[2] / 200.0) * 1.088754);
    [3.240479 * x - 1.53715 * y - 0.498535 * z, -0.969256 * x + 1.875991 * y + 0.041556 * z, 0.055648 * x - 0.204043 * y + 1.057311 * z]
        .map(|v| {
            let v = v.clamp(0.0, 1.0);
            if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
        })
}

/// (chroma, hue in degrees −180…180).
#[inline]
pub(crate) fn polar(p: P) -> (f32, f32) {
    (p[1].hypot(p[2]), p[2].atan2(p[1]).to_degrees())
}

/// How much a pixel (L*a*b*) is skin by its colour.
pub(crate) fn skin_like(p: P) -> f32 {
    let (c, h) = polar(p);
    ss(25.0, 40.0, h) * (1.0 - ss(78.0, 90.0, h)) * ss(8.0, 16.0, c) * (1.0 - ss(52.0, 66.0, c)) * ss(8.0, 18.0, p[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thigh whose underside a pink floor lights, fading in; beside it red cloth, and a red nail, with hard edges.
    #[test]
    fn floor_light_on_skin_is_told_from_red_cloth_and_nails() {
        const W: usize = 600;
        const H: usize = 400;
        let (skin, red) = ([55.0, 16.0, 24.0], [45.0, 55.0, 18.0]);
        let seen = Map::of(W, H, |x, y| match x {
            0..300 => {
                let t = ss(230.0, 330.0, y as f32);
                std::array::from_fn(|c| skin[c] + (red[c] - skin[c]) * t)
            }
            300..320 => skin,
            320..500 => red,
            _ if (540..565).contains(&x) && (180..220).contains(&y) => red,
            _ => skin,
        });
        let who = seen.each(|_, _| [1.0]);
        let of_skin = seen.each(|_, p| [skin_like(p)]);
        let own = Skin { light: 55.0, strength: 29.0, hue: 56.0 };
        let lit = lit_by_floor(&seen, &who, &of_skin, own, 0.5);
        let at = |x: usize, y: usize| lit.v[y * W + x][0];
        assert!(at(150, 370) > 0.7 && at(150, 100) < 0.1, "{} {}", at(150, 370), at(150, 100));
        assert!(at(410, 200) < 0.05 && at(552, 200) < 0.05, "{} {}", at(410, 200), at(552, 200));
    }
}
