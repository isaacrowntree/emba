//! The backdrop as a clean set: creases, scuffs, rolls and cast shadows gone, the shade under the feet kept.

use super::*;
use rayon::prelude::*;

pub(crate) const SET_GRID: usize = 440;

/// How clean a set is wanted: a look's own choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clean {
    /// Share of the cast shadows taken out, 0…1.
    pub shadows: f32,
    /// Share of the light's fall towards the edges taken out, 0…1.
    pub falloff: f32,
    /// The shade under the feet, in natural-log light.
    pub ground: f32,
}

/// `other` with the scraps of backdrop it cuts off at the frame's edge (paper on the roll above): lit another way.
pub(crate) fn scraps(mut other: Map<1>) -> Map<1> {
    let (w, h) = (other.w, other.h);
    let mut seen: Vec<bool> = other.v.iter().map(|o| o[0] > 0.0).collect();
    for start in 0..w * h {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut part, mut at, mut edge) = (vec![start], 0, false);
        while at < part.len() {
            let (x, y) = (part[at] % w, part[at] / w);
            at += 1;
            edge |= x == 0 || y == 0 || x + 1 == w || y + 1 == h;
            let ways = [(x > 0, 1, 0), (x + 1 < w, 0, 1), (y > 0, w, 0), (y + 1 < h, 0, w)];
            for (_, less, more) in ways.into_iter().filter(|(ok, ..)| *ok) {
                let k = y * w + x + more - less;
                if !seen[k] {
                    seen[k] = true;
                    part.push(k);
                }
            }
        }
        if edge && part.len() * 33 < w * h {
            part.iter().for_each(|k| other.v[*k] = [1.0]);
        }
    }
    other
}

/// What is `known` carried on over the rest with no seam and no slope of its own (`or` if nothing is known): each
/// unknown place becomes the mean of those round it, first far apart and then near.
pub(crate) fn carried(of: &Map<3>, known: &[bool], or: &Map<3>) -> Map<3> {
    let (w, h) = (of.w, of.h);
    let n = known.iter().filter(|k| **k).count();
    if n == 0 {
        return or.clone();
    }
    let sum = of.v.iter().zip(known).filter(|(_, k)| **k).fold([0.0f64; 3], |a, (p, _)| std::array::from_fn(|c| a[c] + p[c] as f64));
    let mean: P = sum.map(|v| (v / n as f64) as f32);
    let mut now = of.each(|i, p| if known[i] { p } else { mean });
    let mut step = w.max(h) / 4;
    while step > 0 {
        for _ in 0..60 {
            now = Map::of(w, h, |x, y| {
                let k = y * w + x;
                if known[k] {
                    return now.v[k];
                }
                let round = [
                    now.v[y * w + x.saturating_sub(step)],
                    now.v[y * w + (x + step).min(w - 1)],
                    now.v[y.saturating_sub(step) * w + x],
                    now.v[(y + step).min(h - 1) * w + x],
                ];
                std::array::from_fn(|c| round.iter().map(|p| p[c]).sum::<f32>() / 4.0)
            });
        }
        step /= 2;
    }
    now
}

/// The backdrop as a clean set, small (it has nothing fine in it), and the shade laid under the feet (the light left).
pub(crate) fn clean_set(back: &Map<3>, near: &Map<1>, cut: &Cut, want: Clean) -> (Map<3>, Map<1>) {
    let b = back.long(SET_GRID);
    let (w, h) = (b.w, b.h);
    let long = w.max(h) as f32;
    let away = near.sized(w, h).each(|_, [n]| [(n < 0.01) as u8 as f32]);
    let light = b.each(|_, p| p.map(|v| v.max(1e-4).ln()));
    let mean = |p: P| (p[0] + p[1] + p[2]) / 3.0;
    let mid = percentiles(light.v.iter().zip(&away.v).filter(|(_, a)| a[0] > 0.0).map(|(p, _)| p), 0.5);
    // What isn't this backdrop at all: the roll above it, the studio beside it.
    let other = light.each(|_, p| {
        let d: P = std::array::from_fn(|c| p[c] - mid[c]);
        let off = d.iter().map(|v| (v - mean(d)).abs()).fold(0.0, f32::max);
        [(off >= 0.45 || !(-2.2..1.6).contains(&mean(d))) as u8 as f32]
    });
    let other = scraps(other.most(6));
    let kept = away.each(|i, [a]| [a * (1.0 - other.v[i][0])]);
    // The light on it as a smooth surface, found again and again with less weight on what lies below it (shadows).
    let terms: Vec<(usize, usize)> = (0..4).flat_map(|i| (0..12).map(move |j| (i, j))).filter(|(i, j)| *i == 0 || *j < 5).collect();
    let n = terms.len();
    let cheb = |k: usize, x: f32| (k as f32 * x.clamp(-1.0, 1.0).acos()).cos() as f64;
    let xs: Vec<[f64; 4]> = (0..w).map(|x| std::array::from_fn(|k| cheb(k, 2.0 * x as f32 / (w - 1) as f32 - 1.0))).collect();
    let ys: Vec<[f64; 12]> = (0..h).map(|y| std::array::from_fn(|k| cheb(k, 2.0 * y as f32 / (h - 1) as f32 - 1.0))).collect();
    let mut weight = kept.clone();
    let mut fit = light.clone();
    for _ in 0..12 {
        // A term is one of across times one of down, so a row is summed once for each pair of across, and its height counted in after.
        let (a, r) = (0..h)
            .into_par_iter()
            .map(|y| {
                let (mut pairs, mut lights) = ([[0f64; 4]; 4], [[0f64; 3]; 4]);
                for x in 0..w {
                    let k = weight.v[y * w + x][0] as f64;
                    if k < 1e-4 {
                        continue;
                    }
                    let (t, l) = (xs[x], light.v[y * w + x]);
                    for i in 0..4 {
                        let kt = k * t[i];
                        (0..4).for_each(|j| pairs[i][j] += kt * t[j]);
                        (0..3).for_each(|c| lights[i][c] += kt * l[c] as f64);
                    }
                }
                let down = &ys[y];
                let a: Vec<Vec<f64>> =
                    terms.iter().map(|(i, j)| terms.iter().map(|(p, q)| pairs[*i][*p] * down[*j] * down[*q]).collect()).collect();
                (a, terms.iter().map(|(i, j)| lights[*i].map(|v| v * down[*j])).collect::<Vec<[f64; 3]>>())
            })
            .reduce(
                || (vec![vec![0f64; n]; n], vec![[0f64; 3]; n]),
                |(mut a, mut r), (b, s)| {
                    a.iter_mut().flatten().zip(b.iter().flatten()).for_each(|(a, b)| *a += b);
                    r.iter_mut().flatten().zip(s.iter().flatten()).for_each(|(a, b)| *a += b);
                    (a, r)
                },
            );
        let mut a = a;
        for (i, (p, q)) in terms.iter().enumerate() {
            a[i][i] += 3.0 * (1 + 3 * p * p + q * q) as f64;
        }
        let x = solve(a, r);
        let rows: Vec<[[f64; 3]; 4]> = ys
            .iter()
            .map(|down| {
                let mut of = [[0f64; 3]; 4];
                terms.iter().zip(&x).for_each(|((i, j), x)| (0..3).for_each(|c| of[*i][c] += down[*j] * x[c]));
                of
            })
            .collect();
        fit = Map::of(w, h, |px, y| std::array::from_fn(|c| (0..4).map(|i| xs[px][i] * rows[y][i][c]).sum::<f64>() as f32));
        weight = kept.each(|i, [k]| {
            let d: P = std::array::from_fn(|c| light.v[i][c] - fit.v[i][c]);
            let l = mean(d);
            let bend = if l < 0.0 { 0.06 } else { 0.15 };
            let hue: f32 = d.iter().map(|v| (v - l).powi(2)).sum();
            [k / (1.0 + (l / bend).powi(2)).powi(2) / (1.0 + hue / 0.02)]
        });
    }
    // Without creases: broad, and less so where the feet stand.
    let smooth = |s: f32| {
        let n = kept.blur(s);
        b.blur_by(&kept, s).filled(&n.each(|_, [n]| [ss(0.0, 0.2, n)])).each(|_, p| p.map(|v| v.max(1e-4).ln()))
    };
    let (broad, close) = (smooth(0.022 * long), smooth(3.0));
    let m = cut.m.sized(w, h);
    let foot = cut.top + 0.87 * cut.tall;
    let soles = Map::of(w, h, |x, y| {
        let k = y * w + x;
        [(m.v[k][0] > 0.5 && y + 1 < h && m.v[k + w][0] <= 0.5 && y as f32 / h as f32 > foot) as u8 as f32]
    });
    let tall = cut.tall * h as f32;
    let peak = |m: &Map<1>| m.v.iter().fold(1e-6f32, |a, v| a.max(v[0]));
    let stand = soles.blur(0.035 * tall);
    let top = peak(&stand);
    let stand = stand.each(|_, [v]| [ss(0.05, 0.5, v / top)]);
    let shade = |sx: f32, sy: f32| {
        let q = soles.blur2(sx * tall, sy * tall);
        let full = percentile(q.v.iter().zip(&soles.v).filter(|(_, s)| s[0] > 0.0).map(|(q, _)| q[0]).collect(), 0.5).max(1e-6);
        q.each(|_, [v]| [(v / full).min(1.0)])
    };
    let (tight, wide) = (shade(0.012, 0.005), shade(0.07, 0.018));
    let plain: Map<3> = broad.each(|i, p| std::array::from_fn(|c| p[c] + (close.v[i][c] - p[c]) * stand.v[i][0]));
    let mix = plain
        .each(|i, p| {
            let d: P = std::array::from_fn(|c| p[c] - fit.v[i][c]);
            let l = mean(d);
            let odd = ss(0.35, 0.8, d.iter().map(|v| (v - l).abs()).fold(0.0, f32::max));
            // (Of a clear shadow on the paper even what is left would be seen: a pale patch beside it.)
            let clear = ss(0.25, 0.7, l.abs()) * (1.0 - stand.v[i][0]) + ss(0.5, 0.9, l.abs()) * stand.v[i][0];
            let odd = odd + clear;
            [(want.shadows * (1.0 - 0.6 * stand.v[i][0]) + odd).clamp(0.0, 1.0)]
        })
        .blur(4.0);
    let foreign = other.most((0.06 * long) as usize).blur(0.01 * long);
    // Nothing is known of the backdrop there, and a surface runs wild past its data: carry on from what is beside it.
    let known: Vec<bool> = foreign.v.iter().map(|f| f[0] < 0.02).collect();
    let set = plain.each(|i, p| std::array::from_fn(|c| p[c] + (fit.v[i][c] - p[c]) * mix.v[i][0]));
    let set = carried(&set, &known, &fit);
    // The join itself is spread wide, or the fall-off ends there in a line.
    let part = foreign.each(|i, _| [!known[i] as u8 as f32]).most((0.03 * long) as usize).blur(0.03 * long);
    let soft = set.blur(0.06 * long);
    let set = set.each(|i, p| std::array::from_fn(|c| p[c] + (soft.v[i][c] - p[c]) * part.v[i][0]));
    // A dark set keeps more of its fall-off, for depth.
    let open = want.falloff * ss(-4.5, -2.5, mean(mid)).max(0.4);
    let level = percentile(set.v.iter().zip(&away.v).filter(|(_, a)| a[0] > 0.0).map(|(p, _)| mean(*p)).collect(), 0.6);
    let ground = tight.each(|i, [t]| [(-want.ground * (0.55 * t + 0.45 * wide.v[i][0])).exp()]);
    let set = set.each(|i, p| {
        let up = (level - mean(p)).clamp(0.0, 2.0) * open;
        p.map(|v| (v + up).exp() * ground.v[i][0])
    });
    (set, ground)
}
