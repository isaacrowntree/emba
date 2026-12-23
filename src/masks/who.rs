//! Who is who: each person in a picture as a mask of their own (ADR 0033). The outline comes from
//! elsewhere (BiRefNet); this says whose each part of it is, and which parts are nobody's (the
//! bottles on a bar). SAM 3 answers on the AI runtime ([`super::onnx::people`]); without it, or on
//! a Mac for now, people are told apart by their skeletons (`develop::people::layout`).

use image::{GrayImage, Luma};

/// Two masks sharing this much of what they cover are one person found twice.
const SAME: f32 = 0.7;

/// A mask this much inside a bigger one is a part of that person (a raised arm found on its own)...
const PART: f32 = 0.7;
/// ...unless two or more such parts make up this much of it: then the bigger one is the group.
const GROUP: f32 = 0.7;

/// One person: how sure the engine is, and their mask as raw values (above 0 is them).
#[derive(Debug, Clone, PartialEq)]
pub struct One {
    pub score: f32,
    pub mask: Vec<f32>,
}

/// The people in a picture, each mask `side`×`side`, stretched over the whole picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Who {
    pub side: usize,
    pub people: Vec<One>,
}

impl Who {
    /// The surest first, each person once and whole.
    pub fn new(side: usize, mut people: Vec<One>) -> Who {
        people.retain(|p| p.mask.len() == side * side && p.mask.iter().any(|v| *v > 0.0));
        people.sort_by(|a, b| b.score.total_cmp(&a.score));
        let mut kept: Vec<One> = vec![];
        for p in people {
            if kept.iter().all(|k| shared(&k.mask, &p.mask) < SAME) {
                kept.push(p);
            }
        }
        Who { side, people: whole(kept) }
    }

    /// Whose each pixel of a `w`×`h` picture is: 0 no one's, else the person's place in `people` + 1.
    /// Where two are claimed it is the smaller one's: the arm in front, not the body behind it.
    pub fn labels(&self, w: u32, h: u32) -> Vec<u8> {
        let mut out = vec![0u8; w as usize * h as usize];
        let mut order: Vec<(usize, usize)> =
            self.people.iter().enumerate().take(254).map(|(k, p)| (p.mask.iter().filter(|v| **v > 0.0).count(), k)).collect();
        order.sort_by(|a, b| b.cmp(a));
        for (_, k) in order {
            let mask = &self.people[k].mask;
            for (i, o) in out.iter_mut().enumerate() {
                let (x, y) = (i % w as usize, i / w as usize);
                if at(mask, self.side, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32) > 0.0 {
                    *o = (k + 1) as u8;
                }
            }
        }
        out
    }

    /// Where anyone is (255), at `w`×`h`.
    pub fn anyone(&self, w: u32, h: u32) -> GrayImage {
        let l = self.labels(w, h);
        GrayImage::from_fn(w, h, |x, y| Luma([if l[y as usize * w as usize + x as usize] != 0 { 255 } else { 0 }]))
    }
}

/// The people without the parts of them, and without the groups.
fn whole(people: Vec<One>) -> Vec<One> {
    let area = |m: &[f32]| m.iter().filter(|v| **v > 0.0).count();
    let areas: Vec<usize> = people.iter().map(|p| area(&p.mask)).collect();
    let mut order: Vec<usize> = (0..people.len()).collect();
    order.sort_by_key(|&k| std::cmp::Reverse(areas[k]));
    let mut gone = vec![false; people.len()];
    for (n, &big) in order.iter().enumerate() {
        if gone[big] {
            continue;
        }
        let inside = |k: usize| people[k].mask.iter().zip(&people[big].mask).filter(|(a, b)| **a > 0.0 && **b > 0.0).count();
        let parts: Vec<usize> =
            order[n + 1..].iter().copied().filter(|&k| !gone[k] && inside(k) as f32 >= PART * areas[k] as f32).collect();
        let covered =
            (0..people[big].mask.len()).filter(|&i| people[big].mask[i] > 0.0 && parts.iter().any(|&k| people[k].mask[i] > 0.0)).count();
        // One part nearly as big as the whole is the same person drawn smaller, not a group.
        if parts.len() > 1 && covered as f32 >= GROUP * areas[big] as f32 && (areas[parts[0]] as f32) < GROUP * areas[big] as f32 {
            gone[big] = true;
        } else {
            for k in parts {
                gone[k] = true;
            }
        }
    }
    people.into_iter().zip(gone).filter(|(_, g)| !g).map(|(p, _)| p).collect()
}

fn shared(a: &[f32], b: &[f32]) -> f32 {
    let (mut both, mut either) = (0usize, 0usize);
    for (a, b) in a.iter().zip(b) {
        both += usize::from(*a > 0.0 && *b > 0.0);
        either += usize::from(*a > 0.0 || *b > 0.0);
    }
    both as f32 / either.max(1) as f32
}

/// A square mask's value at a fraction of the picture, between its nearest four.
fn at(mask: &[f32], side: usize, u: f32, v: f32) -> f32 {
    let max = side as f32 - 1.0;
    let (x, y) = ((u * side as f32 - 0.5).clamp(0.0, max), (v * side as f32 - 0.5).clamp(0.0, max));
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(side - 1), (y0 + 1).min(side - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let g = |x: usize, y: usize| mask[y * side + x];
    (g(x0, y0) * (1.0 - fx) + g(x1, y0) * fx) * (1.0 - fy) + (g(x0, y1) * (1.0 - fx) + g(x1, y1) * fx) * fy
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A person over columns `x0..x1` of a 10×10 mask.
    fn one(score: f32, x0: usize, x1: usize) -> One {
        One { score, mask: (0..100).map(|i| if (x0..x1).contains(&(i % 10)) { 5.0 } else { -5.0 }).collect() }
    }

    #[test]
    fn a_person_found_twice_is_one() {
        let w = Who::new(10, vec![one(0.6, 0, 5), one(0.9, 0, 4), one(0.7, 6, 9)]);
        assert_eq!(w.people.iter().map(|p| p.score).collect::<Vec<_>>(), [0.9, 0.7]);
    }

    #[test]
    fn what_two_claim_is_the_smaller_ones() {
        let w = Who::new(10, vec![one(0.9, 0, 6), one(0.6, 4, 8)]);
        let l = w.labels(20, 10);
        assert_eq!((l[1], l[9], l[14], l[19]), (1, 2, 2, 0));
        assert_eq!(w.anyone(20, 10).get_pixel(6, 3)[0], 255);
        assert_eq!(w.anyone(20, 10).get_pixel(19, 3)[0], 0);
    }

    #[test]
    fn an_arm_is_part_of_its_person_and_a_couple_is_two() {
        let w = Who::new(10, vec![one(0.6, 0, 2), one(0.9, 0, 8)]);
        assert_eq!(w.people.iter().map(|p| p.score).collect::<Vec<_>>(), [0.9]);
        let w = Who::new(10, vec![one(0.9, 0, 8), one(0.8, 0, 4), one(0.7, 4, 8)]);
        assert_eq!(w.people.iter().map(|p| p.score).collect::<Vec<_>>(), [0.8, 0.7]);
    }

    #[test]
    fn empty_and_misshapen_masks_are_left_out() {
        assert!(Who::new(10, vec![one(0.9, 0, 0), One { score: 0.9, mask: vec![1.0; 7] }]).people.is_empty());
    }
}
