//! Pictures and masks as grids of numbers, and the small sums done on them.

use rayon::prelude::*;

pub(crate) type P = [f32; 3];
/// How a profile draws linear light: to display sRGB.
pub type Look<'a> = &'a (dyn Fn(P) -> P + Sync);

/// Long edge of the grid the broad maps are made on, of the backdrop's, and of the picture the edges are measured on.
pub(crate) const GRID: usize = 1752;

pub(crate) const CHECK: usize = 3504;

/// A picture of `N` values a pixel.
#[derive(Clone)]
pub(crate) struct Map<const N: usize> {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) v: Vec<[f32; N]>,
}

impl<const N: usize> Map<N> {
    pub(crate) fn of(w: usize, h: usize, f: impl Fn(usize, usize) -> [f32; N] + Sync) -> Self {
        Map { w, h, v: (0..w * h).into_par_iter().map(|i| f(i % w, i / w)).collect() }
    }

    pub(crate) fn each<const M: usize>(&self, f: impl Fn(usize, [f32; N]) -> [f32; M] + Sync) -> Map<M> {
        Map { w: self.w, h: self.h, v: self.v.par_iter().enumerate().map(|(i, p)| f(i, *p)).collect() }
    }

    /// Bilinear, at fractions of the picture.
    #[inline]
    pub(crate) fn at(&self, u: f32, v: f32) -> [f32; N] {
        let x = (u * self.w as f32 - 0.5).clamp(0.0, self.w as f32 - 1.0);
        let y = (v * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.0);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let (a, b, c, d) = (&self.v[y0 * self.w + x0], &self.v[y0 * self.w + x1], &self.v[y1 * self.w + x0], &self.v[y1 * self.w + x1]);
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    }

    /// Averaged over areas (or bilinear when larger).
    pub(crate) fn sized(&self, w: usize, h: usize) -> Self {
        if w >= self.w || h >= self.h {
            return Map::of(w, h, |x, y| self.at((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32));
        }
        let (kx, ky) = (self.w as f32 / w as f32, self.h as f32 / h as f32);
        let span = |i: usize, k: f32, n: usize| {
            let (a, b) = (i as f32 * k, ((i + 1) as f32 * k).min(n as f32));
            (a as usize..(b.ceil() as usize).min(n)).map(move |j| (j, ((j + 1) as f32).min(b) - (j as f32).max(a)))
        };
        Map::of(w, h, |x, y| {
            let (mut s, mut n) = ([0f32; N], 0f32);
            for (j, wy) in span(y, ky, self.h) {
                for (i, wx) in span(x, kx, self.w) {
                    let p = &self.v[j * self.w + i];
                    s.iter_mut().zip(p).for_each(|(s, p)| *s += p * wx * wy);
                    n += wx * wy;
                }
            }
            s.map(|s| s / n.max(1e-9))
        })
    }

    pub(crate) fn long(&self, n: usize) -> Self {
        let k = (n as f32 / self.w.max(self.h) as f32).min(1.0);
        self.sized(((self.w as f32 * k).round() as usize).max(1), ((self.h as f32 * k).round() as usize).max(1))
    }

    /// Gaussian, the edges held, `sx` across and `sy` down.
    pub(crate) fn blur2(&self, sx: f32, sy: f32) -> Self {
        let kernel = |s: f32| {
            let r = (s.max(1e-3) * 3.0).ceil() as usize;
            let k: Vec<f32> = (0..=2 * r).map(|i| (-0.5 * ((i as f32 - r as f32) / s.max(1e-3)).powi(2)).exp()).collect();
            let sum: f32 = k.iter().sum();
            (r, k.into_iter().map(|v| v / sum).collect::<Vec<_>>())
        };
        let (w, h) = (self.w, self.h);
        // A whole row at a time for each weight, which the processor does eight numbers at once.
        let (r, k) = kernel(sx);
        let mut across = vec![[0f32; N]; w * h];
        across.par_chunks_mut(w).zip(self.v.par_chunks(w)).for_each_init(Vec::new, |wide, (out, row)| {
            wide.clear();
            wide.extend(std::iter::repeat_n(row[0], r));
            wide.extend_from_slice(row);
            wide.extend(std::iter::repeat_n(row[w - 1], r));
            k.iter().enumerate().for_each(|(i, k)| rows::add(out.as_flattened_mut(), wide[i..i + w].as_flattened(), *k));
        });
        let (r, k) = kernel(sy);
        let mut v = vec![[0f32; N]; w * h];
        v.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (i, k) in k.iter().enumerate() {
                let from = (y + i).saturating_sub(r).min(h - 1) * w;
                rows::add(row.as_flattened_mut(), across[from..from + w].as_flattened(), *k);
            }
        });
        Map { w, h, v }
    }

    pub(crate) fn blur(&self, s: f32) -> Self {
        self.blur2(s, s)
    }

    /// Blurred counting each pixel by its weight.
    pub(crate) fn blur_by(&self, weight: &Map<1>, s: f32) -> Self {
        let sum = self.each(|i, p| p.map(|v| v * weight.v[i][0])).blur(s);
        let n = weight.blur(s);
        sum.each(|i, p| p.map(|v| v / n.v[i][0].max(1e-5)))
    }

    /// Kept where `weight` is 1; elsewhere the average of what is nearest, from ever coarser pictures.
    pub(crate) fn filled(&self, weight: &Map<1>) -> Self {
        let (w, h) = (self.w, self.h);
        let total: f32 = weight.v.par_iter().map(|w| w[0]).sum();
        if w.min(h) < 3 {
            let mut s = [0f32; N];
            for (p, w) in self.v.iter().zip(&weight.v) {
                s.iter_mut().zip(p).for_each(|(s, p)| *s += p * w[0]);
            }
            return Map { w, h, v: vec![s.map(|s| s / total.max(1e-6)); w * h] };
        }
        let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
        let n = weight.sized(hw, hh);
        let half = self.each(|i, p| p.map(|v| v * weight.v[i][0])).sized(hw, hh).each(|i, p| p.map(|v| v / n.v[i][0].max(1e-6)));
        let low = half.filled(&n.each(|_, [n]| [(n * 2.0).min(1.0)]));
        Map::of(w, h, |x, y| {
            let (i, l) = (y * w + x, low.at((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32));
            let k = weight.v[i][0];
            std::array::from_fn(|c| self.v[i][c] * k + l[c] * (1.0 - k))
        })
    }
}

impl Map<1> {
    /// How far each pixel is from the nearest where `is` holds (chamfer, within 2%).
    pub(crate) fn away(&self, is: impl Fn(f32) -> bool) -> Self {
        let (w, h) = (self.w, self.h);
        let mut d: Vec<f32> = self.v.iter().map(|v| if is(v[0]) { 0.0 } else { 1e6 }).collect();
        let steps = [
            (-1isize, 0isize, 1.0f32),
            (0, -1, 1.0),
            (-1, -1, 1.4),
            (1, -1, 1.4),
            (-1, -2, 2.197),
            (1, -2, 2.197),
            (-2, -1, 2.197),
            (2, -1, 2.197),
        ];
        for back in [false, true] {
            // (Two pixels in from every side all eight are there, and needn't be looked for.)
            let to = steps.map(|(dx, dy, c)| (if back { -1 } else { 1 } * (dy * w as isize + dx), c));
            for i in 0..w * h {
                let i = if back { w * h - 1 - i } else { i };
                let (x, y) = (i % w, i / w);
                if x >= 2 && y >= 2 && x + 2 < w && y + 2 < h {
                    d[i] = to.iter().fold(d[i], |m, (j, c)| m.min(d[i.wrapping_add_signed(*j)] + c));
                    continue;
                }
                let (x, y) = (x as isize, y as isize);
                for (dx, dy, c) in steps {
                    let (x, y) = if back { (x - dx, y - dy) } else { (x + dx, y + dy) };
                    if x >= 0 && y >= 0 && x < w as isize && y < h as isize {
                        d[i] = d[i].min(d[y as usize * w + x as usize] + c);
                    }
                }
            }
        }
        Map { w, h, v: d.into_iter().map(|d| [d]).collect() }
    }

    /// The largest value within `r` pixels, across and down.
    pub(crate) fn most(&self, r: usize) -> Self {
        let (w, h) = (self.w, self.h);
        // Across: windows twice as long from two half as long, then two of those that overlap.
        let (len, mut a) = (2 * r + 1, vec![[0f32; 1]; w * h]);
        a.par_chunks_mut(w).zip(self.v.par_chunks(w)).for_each_init(Vec::new, |wide: &mut Vec<f32>, (out, row)| {
            wide.clear();
            wide.resize(r, f32::MIN);
            wide.extend_from_slice(row.as_flattened());
            wide.resize(w + 2 * r, f32::MIN);
            let mut have = 1;
            while 2 * have <= len {
                let n = wide.len() - have;
                (0..n).for_each(|i| wide[i] = wide[i].max(wide[i + have]));
                have *= 2;
            }
            out.iter_mut().enumerate().for_each(|(x, o)| o[0] = wide[x].max(wide[x + len - have]));
        });
        let mut v = vec![[f32::MIN; 1]; w * h];
        v.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            (y.saturating_sub(r)..=(y + r).min(h - 1))
                .for_each(|j| rows::most(row.as_flattened_mut(), a[j * w..(j + 1) * w].as_flattened()));
        });
        Map { w, h, v }
    }
}

/// Sums on whole rows, compiled for newer processors as well. (The same sums in the same order, so the same result to the
/// last digit on both.)
mod rows {
    macro_rules! wide {
        ($(#[$doc:meta])* $name:ident($out:ident, $row:ident $(, $k:ident)?) $body:block) => {
            $(#[$doc])*
            #[inline]
            pub(super) fn $name($out: &mut [f32], $row: &[f32] $(, $k: f32)?) {
                #[cfg(target_arch = "x86_64")]
                {
                    #[target_feature(enable = "avx2")]
                    fn wide($out: &mut [f32], $row: &[f32] $(, $k: f32)?) $body
                    if is_x86_feature_detected!("avx2") {
                        // SAFETY: this processor has AVX2, just asked.
                        return unsafe { wide($out, $row $(, $k)?) };
                    }
                }
                $body
            }
        };
    }
    wide! {
        /// `row` times `k` added to `out`.
        add(out, row, k) { out.iter_mut().zip(row).for_each(|(o, p)| *o += p * k); }
    }
    wide! {
        /// The larger of the two, for each.
        most(out, row) { out.iter_mut().zip(row).for_each(|(o, p)| *o = o.max(*p)); }
    }
}

/// 0 below `a`, 1 above `b`, smooth between.
#[inline]
pub(crate) fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn percentile(mut v: Vec<f32>, p: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let k = ((v.len() - 1) as f32 * p) as usize;
    *v.select_nth_unstable_by(k, f32::total_cmp).1
}

pub(crate) fn percentiles<'a>(v: impl Iterator<Item = &'a P>, p: f32) -> P {
    let v: Vec<P> = v.copied().collect();
    std::array::from_fn(|c| percentile(v.iter().map(|q| q[c]).collect(), p))
}

/// The outline round points.
pub(crate) fn hull(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut p = points.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let side = |it: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut out: Vec<[f32; 2]> = vec![];
        for q in it {
            while let [.., a, b] = out[..]
                && (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) <= 0.0
            {
                out.pop();
            }
            out.push(q);
        }
        out.pop();
        out
    };
    let mut out = side(&mut p.iter().copied());
    out.extend(side(&mut p.iter().rev().copied()));
    out
}

pub(crate) fn inside(poly: &[[f32; 2]], u: f32, v: f32) -> bool {
    let mut odd = false;
    for (i, a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        if (a[1] > v) != (b[1] > v) && u < (b[0] - a[0]) * (v - a[1]) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
    }
    odd
}

#[cfg(test)]
mod tests {
    use super::*;

    fn speckled<const N: usize>(w: usize, h: usize) -> Map<N> {
        Map::of(w, h, |x, y| std::array::from_fn(|c| ((x * 7919 + y * 104_729 + c * 31) % 1009) as f32 / 1009.0))
    }

    /// The quick ways against the plain ones they stand for, to the last bit.
    #[test]
    fn the_quick_sums_are_the_plain_ones() {
        for (w, h) in [(1, 1), (3, 40), (61, 47)] {
            let m = speckled::<3>(w, h);
            for s in [0.4f32, 2.3, 30.0] {
                let r = (s * 3.0).ceil() as usize;
                let k: Vec<f32> = (0..=2 * r).map(|i| (-0.5 * ((i as f32 - r as f32) / s).powi(2)).exp()).collect();
                let sum: f32 = k.iter().sum();
                let k: Vec<f32> = k.into_iter().map(|v| v / sum).collect();
                let along = |n: usize, at: &dyn Fn(usize) -> P, x: usize| -> P {
                    let add = |o: P, (i, k): (usize, &f32)| {
                        let p = at((x + i).saturating_sub(r).min(n - 1));
                        std::array::from_fn(|c| o[c] + p[c] * k)
                    };
                    k.iter().enumerate().fold([0.0; 3], add)
                };
                let across: Vec<P> = (0..w * h).map(|i| along(w, &|x| m.v[i / w * w + x], i % w)).collect();
                let plain: Vec<P> = (0..w * h).map(|i| along(h, &|y| across[y * w + i % w], i / w)).collect();
                assert!(m.blur(s).v == plain, "blur {s} of {w}×{h}");
            }
            let m = speckled::<1>(w, h);
            for r in [0usize, 1, 2, 5, 16, 70] {
                let plain = |i: usize| {
                    let (x, y) = (i % w, i / w);
                    let near = (y.saturating_sub(r)..=(y + r).min(h - 1))
                        .flat_map(|y| (x.saturating_sub(r)..=(x + r).min(w - 1)).map(move |x| (x, y)));
                    [near.fold(f32::MIN, |a, (x, y)| a.max(m.v[y * w + x][0]))]
                };
                assert!(m.most(r).v == (0..w * h).map(plain).collect::<Vec<_>>(), "most {r} of {w}×{h}");
            }
            // (A cross-shaped step reaches no further than two pixels, so the same picture with a border of nothing gives the same.)
            let wide =
                Map::of(w + 6, h + 6, |x, y| [if x >= 3 && y >= 3 && x < w + 3 && y < h + 3 { m.v[(y - 3) * w + x - 3][0] } else { 0.0 }]);
            let (near, far) = (m.away(|v| v > 0.98), wide.away(|v| v > 0.98));
            assert!((0..w * h).all(|i| (far.v[(i / w + 3) * (w + 6) + i % w + 3][0] - near.v[i][0]).abs() < 1e-3));
        }
    }
}
