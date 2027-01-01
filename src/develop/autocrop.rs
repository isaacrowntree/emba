//! Where to crop a photo of one person before a backdrop: closer when they're small in it, never into them.
//! The camera's shape is kept. The limits are the owner's own crops of thirty finished portraits, of which this
//! crops or leaves alone the same twenty-five.

use crate::backdrop::{hull, joined};
use crate::faces::Regions;
use image::GrayImage;

/// A cropped person's height and width in the crop, at the most.
const TALL: f32 = 0.82;
const WIDE: f32 = 0.89;
/// A crop that would keep more than this of each side isn't worth making, and none keeps less than this.
const LEAVE: f32 = 0.925;
const LEAST: f32 = 0.68;
/// Of the room over and under them, the share over the head.
const ABOVE: f32 = 0.64;
/// Room kept at either side, of the crop's width.
const ASIDE: f32 = 0.045;
/// Narrower than this in the crop they stand, and the face is centred; lying or kneeling wide, the body is.
const STANDS: f32 = 0.55;
/// This near the frame's edge they go on past it: the crop ends there too, or a strip of set would show.
const EDGE: f32 = 0.015;
/// This much wider than tall, they lie.
const LIES: f32 = 1.5;

/// Where the person and their face are, in fractions of the upright picture: left, top, right, bottom.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct Framed {
    pub person: [f32; 4],
    /// None when they're turned away.
    pub face: Option<[f32; 4]>,
}

fn around(points: impl Iterator<Item = [f32; 2]>) -> [f32; 4] {
    points.fold([1.0, 1.0, 0.0, 0.0], |b, [x, y]| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
}

impl Framed {
    /// From the person's cut-out and the faces' outlines. Specks the cut-out took for a person don't count.
    pub(crate) fn of(mask: &GrayImage, faces: &[Regions]) -> Option<Framed> {
        let (w, h) = (mask.width() as usize, mask.height() as usize);
        let is: Vec<bool> = mask.pixels().map(|p| p[0] > 127).collect();
        let (of, n) = joined(&is, w, h);
        let mut size = vec![0usize; n + 1];
        of.iter().filter(|k| **k > 0).for_each(|k| size[*k as usize] += 1);
        let least = size.iter().max()? / 100;
        let theirs = || of.iter().enumerate().filter(|(_, k)| **k > 0 && size[**k as usize] > least).map(|(i, _)| (i % w, i / w));
        theirs().next()?;
        let corner = |i: usize, by: usize| i as f32 / by as f32;
        let person = around(theirs().flat_map(|(x, y)| [[corner(x, w), corner(y, h)], [corner(x + 1, w), corner(y + 1, h)]]));
        let face = crate::backdrop::largest(faces).map(|f| around(hull(&f.contour).into_iter()));
        Some(Framed { person, face })
    }

    /// The crop (x, y, width, height), or None when the frame is good as it is. `shape`: the picture's width by its height.
    pub fn crop(&self, shape: f32) -> Option<[f32; 4]> {
        self.closer().or_else(|| self.turned(shape))
    }

    /// Lying across an upright frame, half of it is floor: the same shape on its side, as wide as the frame.
    fn turned(&self, shape: f32) -> Option<[f32; 4]> {
        let [left, top, right, bottom] = self.person;
        let (w, h, t) = (right - left, bottom - top, shape * shape);
        let inside = top > EDGE && bottom < 1.0 - EDGE && left > EDGE && right < 1.0 - EDGE;
        (shape < 1.0 && inside && w * shape > LIES * h && h <= TALL * t).then(|| [0.0, (top - (t - h) * ABOVE).clamp(0.0, 1.0 - t), 1.0, t])
    }

    fn closer(&self) -> Option<[f32; 4]> {
        let [left, top, right, bottom] = self.person;
        let (w, h) = (right - left, bottom - top);
        let s = (h / TALL).max(w / WIDE).max(LEAST);
        if s >= LEAVE {
            return None;
        }
        let centre = match self.face {
            Some(f) if w / s < STANDS => (f[0] + f[2]) / 2.0,
            _ => (left + right) / 2.0,
        };
        let x = (centre - s / 2.0).min(left - ASIDE * s).max(right + ASIDE * s - s);
        let y = top - (s - h) * ABOVE;
        let held = |at: f32, first: f32, last: f32| {
            let at = if last > 1.0 - EDGE { 1.0 - s } else { at };
            if first < EDGE { 0.0 } else { at.clamp(0.0, 1.0 - s) }
        };
        let (x, y) = (held(x, left, right), held(y, top, bottom));
        // (Cut off by opposite edges, or at a corner this can't keep: left alone.)
        let whole = |from: f32, a: f32, b: f32| a >= from - 1e-4 && b <= from + s + 1e-4;
        (whole(x, left, right) && whole(y, top, bottom)).then_some([x, y, s, s])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(person: [f32; 4], face: Option<[f32; 4]>) -> Option<[f32; 4]> {
        Framed { person, face }.crop(2.0 / 3.0)
    }

    /// Small and standing: closer, the face on the centre line, more room over the head than under the feet.
    #[test]
    fn a_small_standing_person_is_brought_closer_by_the_face() {
        let [x, y, w, h] = at([0.403, 0.195, 0.648, 0.851], Some([0.49, 0.22, 0.548, 0.29])).unwrap();
        assert_eq!(w, h, "the camera's shape");
        assert!((0.75..0.85).contains(&w), "{w}");
        assert!(((0.519 - x) / w - 0.5).abs() < 0.01, "face centred: {}", (0.519 - x) / w);
        assert!(0.195 - y > (y + h) - 0.851, "more room above");
    }

    #[test]
    fn a_person_who_fills_the_frame_is_left_alone() {
        assert_eq!(at([0.362, 0.07, 0.737, 0.97], Some([0.48, 0.11, 0.58, 0.21])), None);
        assert_eq!(at([0.0, 0.3, 1.0, 0.7], None), None, "cut off at both sides");
    }

    /// Whoever it is and wherever: never cut into, never outside the frame.
    #[test]
    fn a_crop_never_cuts_the_person_or_leaves_the_frame() {
        for i in 0..4000u32 {
            let r = |k: u32| (i.wrapping_mul(2654435761).rotate_left(k * 7) % 1000) as f32 / 1000.0;
            let (l, t) = (r(0) * 0.7, r(1) * 0.7);
            let p = [l, t, l + 0.05 + r(2) * (0.95 - l), t + 0.05 + r(3) * (0.95 - t)];
            let face = (i % 3 > 0).then_some([p[0], p[1], p[0] + 0.05, p[1] + 0.05]);
            let Some([x, y, w, h]) = at(p, face) else { continue };
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 1.0001 && y + h <= 1.0001, "{p:?} {x} {y} {w}");
            assert!(x <= p[0] + 1e-3 && y <= p[1] + 1e-3 && x + w >= p[2] - 1e-3 && y + h >= p[3] - 1e-3, "{p:?} {x} {y} {w}");
        }
    }

    /// Lying right across an upright frame: turned on its side, all of them in it, the floor below gone.
    #[test]
    fn a_person_lying_across_an_upright_frame_is_turned() {
        let lies = [0.06, 0.14, 0.95, 0.5];
        let [x, y, w, h] = at(lies, None).unwrap();
        assert_eq!((x, w), (0.0, 1.0));
        assert!((h * 1.5 - 2.0 / 3.0).abs() < 1e-4 && y < 0.14 && y + h > 0.5, "{y} {h}");
        assert!(Framed { person: lies, face: None }.crop(1.5).is_none(), "a wide frame is that shape already");
        assert!(at([0.06, 0.1, 0.95, 0.9], None).is_none(), "standing with the arms out");
    }

    #[test]
    fn specks_of_the_cut_out_are_not_the_person() {
        let mask = GrayImage::from_fn(100, 100, |x, y| {
            image::Luma([if (40..60).contains(&x) && (20..80).contains(&y) || (x, y) == (2, 2) { 255 } else { 0 }])
        });
        let f = Framed::of(&mask, &[]).unwrap();
        assert_eq!(f.person, [0.4, 0.2, 0.6, 0.8]);
        assert!(Framed::of(&GrayImage::new(10, 10), &[]).is_none());
    }
}
