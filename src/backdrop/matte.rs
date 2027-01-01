//! Who is where, to the pixel: the cut-out put right by colour, and each pixel's share of the person and of the
//! backdrop behind them.

use super::*;
use crate::compute;

/// The share of the person in every pixel, with the plain backdrop and the person's colour beside the edge.
pub(crate) struct Matte {
    pub(crate) a: Map<1>,
    pub(crate) back: Map<3>,
    pub(crate) own: Map<3>,
    /// The colour of what is dark on the person nearby (hair).
    pub(crate) hair: Map<3>,
    /// 1 on the edge's band, where only the cut-out knew which side was which.
    pub(crate) near: Map<1>,
    /// The share of the light left on the floor round the feet.
    pub(crate) shade: Map<1>,
    /// A hand that moved was found, and its edge made soft.
    pub(crate) soft: bool,
}

/// The cut-out, and where the person stands in it: the top and the height, fractions.
pub(crate) struct Cut {
    pub(crate) m: Map<1>,
    pub(crate) top: f32,
    pub(crate) tall: f32,
    /// Its outline was looked at closely ([`close_up`]).
    pub(crate) close: bool,
}

pub(crate) fn backdrop_likeness(b: P, f: P) -> (P, f32) {
    // Noise grows as the square root of light.
    let s: P = std::array::from_fn(|c| 1.0 / (b[c].max(f[c]).max(0.0).sqrt() * 0.5 + 0.02));
    (s, (0..3).map(|c| ((f[c] - b[c]) * s[c]).powi(2)).sum())
}

/// How far a pixel is from a coloured backdrop's colour, darker or lighter (square-root light); 1 for a grey one,
/// whose shades aren't its own.
pub(crate) fn from_shade(p: P, b: P) -> f32 {
    let (hi, lo) = (b[0].max(b[1]).max(b[2]), b[0].min(b[1]).min(b[2]));
    if lo >= 0.6 * hi {
        return 1.0;
    }
    let k = ((0..3).map(|c| p[c] * b[c]).sum::<f32>() / (0..3).map(|c| b[c] * b[c]).sum::<f32>().max(1e-9)).clamp(0.45, 1.7);
    (0..3).map(|c| (p[c].max(0.0).sqrt() - (b[c] * k).max(0.0).sqrt()).abs()).fold(0.0, f32::max)
}

/// How surely a pixel is the backdrop in shade, grey backdrops too, 0…1.
pub(crate) fn shaded(p: P, b: P) -> f32 {
    let k = luma(p) / luma(b).max(1e-5);
    // Darker than shade gets, it is black cloth or a sole.
    (1.0 - ss(0.02, 0.05, off_shade(p, b))) * (1.0 - ss(0.85, 0.97, k)) * ss(0.12, 0.25, k)
}

/// How far a pixel's colour is from the backdrop's at the pixel's own brightness (square-root light).
pub(crate) fn off_shade(p: P, b: P) -> f32 {
    let k = luma(p) / luma(b).max(1e-5);
    (0..3).map(|c| (p[c].max(0.0).sqrt() - (b[c] * k).max(0.0).sqrt()).abs()).fold(0.0, f32::max)
}

/// How far a pixel is from every mix of the backdrop `b` and the person's colour `f` (square-root light).
pub(crate) fn from_mix(p: P, b: P, f: P) -> f32 {
    let (s, n2) = backdrop_likeness(b, f);
    let t = ((0..3).map(|c| (p[c] - b[c]) * (f[c] - b[c]) * s[c] * s[c]).sum::<f32>() / n2.max(1e-6)).clamp(0.0, 1.0);
    (0..3).map(|c| (p[c].max(0.0).sqrt() - (b[c] + (f[c] - b[c]) * t).max(0.0).sqrt()).abs()).fold(0.0, f32::max)
}

/// Which of the person's colours nearby a pixel is mixed from: the nearest one's, unless hair explains it better.
pub(crate) fn side_of(p: P, b: P, near: P, hair: P) -> P {
    // Darker than either side, which no mix of the two is.
    let darker = luma(p) < 0.85 * luma(b).min(luma(near));
    if darker && from_mix(p, b, hair) + 0.02 < from_mix(p, b, near) { hair } else { near }
}

/// How surely a pixel is no mix of the backdrop `b` and the person's colour `f`, 0…1.
pub(crate) fn alone(p: P, b: P, f: P) -> f32 {
    ss(0.02, 0.05, from_mix(p, b, f).min(from_shade(p, b)))
}

/// [`matte`]'s longest sum, for the graphics card.
static ON_CARD: compute::Program = compute::Program::new("edges", include_str!("matte.wgsl"), &["by_colour", "across", "down", "main"]);

/// Where the face is, in numbers: its outline, or how far down the head reaches where none was found. (As `on_face` says
/// it, for the graphics card.)
pub(crate) struct Face<'a> {
    pub(crate) outline: Option<&'a [[f32; 2]]>,
    pub(crate) head: f32,
}

/// `face`: the same as `on_face`, to make the longest part on the graphics card when there is one.
/// `again`: a place to do otherwise than by the rule.
pub(crate) fn matte(i: &Map<3>, cut: &Cut, on_face: Where, face: Option<Face>, again: Option<&Again>) -> Matte {
    let small = i.long(GRID);
    let (gw, gh) = (small.w, small.h);
    let g = gw.max(gh) as f32 / CHECK as f32;
    let m = Map::of(gw, gh, |x, y| cut.m.at((x as f32 + 0.5) / gw as f32, (y as f32 + 0.5) / gh as f32));
    let (from_in, to_out) = rayon::join(|| m.away(|v| v > 0.03), || m.away(|v| v <= 0.97));
    let near = from_in.each(|_, [d]| [(d <= 12.0 * g) as u8 as f32]);
    // Strands of hair past the band aren't backdrop: leave out what is off its surroundings.
    let plain = near.each(|_, [n]| [1.0 - n]);
    let around = small.blur_by(&plain, 10.0 * g);
    let root = |v: f32| v.max(0.0).sqrt();
    let plain = plain.each(|k, [p]| {
        let off = (0..3).map(|c| (root(small.v[k][c]) - root(around.v[k][c])).abs()).fold(0.0, f32::max);
        [if from_in.v[k][0] > 72.0 * g || off < 0.03 { p } else { 0.0 }]
    });
    let back = small.blur(1.2 * g).filled(&plain).blur(6.0 * g);
    // Backdrop seen between fingers, that the cut-out took for the hand: its colour, close to the outline.
    let calm = small.blur(1.0 * g);
    // As bright as the backdrop, near enough, and off the floor, whose colour shines on shoes and hems.
    let gap = to_out.each(|k, [d]| {
        let bright = luma(calm.v[k]) / luma(back.v[k]).max(1e-5);
        let (u, v) = (((k % gw) as f32 + 0.5) / gw as f32, ((k / gw) as f32 + 0.5) / gh as f32);
        // Nor on a face, whose underside the backdrop lights in its own colour.
        let vivid = back.v[k].iter().fold(f32::MAX, |a, c| a.min(*c)) < 0.55 * back.v[k].iter().fold(0.0, |a: f32, c| a.max(*c));
        // (Before a coloured set the cut-out was put right already.)
        let up = !vivid && v < cut.top + 0.75 * cut.tall && !on_face(u, v);
        [(up && d < 90.0 * g && (0.65..1.6).contains(&bright) && from_shade(calm.v[k], back.v[k]) < 0.018) as u8 as f32]
    });
    // A patch, not a spot of pink on a finger.
    let patch = gap.blur(8.0 * g).each(|_, [v]| [(v > 0.55) as u8 as f32]).most(((8.0 * g) as usize).max(1));
    let gap = gap.each(|k, [v]| [v * patch.v[k][0]]);
    // A crease on a dark set, or the glint on a nail, runs through the backdrop's colour: a sliver, not a gap.
    let gap = {
        let n = ((5.0 * g) as usize).max(1);
        let open = gap.each(|_, [v]| [1.0 - v]).most(n).each(|_, [v]| [1.0 - v]).most(n);
        gap.each(|k, [v]| [v * open.v[k][0]])
    };
    // Low down the floor's colour shines on the outline itself: a gap there reaches well inside it, as between fingers.
    let core = gap.each(|k, [v]| [v * (to_out.v[k][0] > (6.0 * g).max(4.0)) as u8 as f32]).most((10.0 * g).ceil() as usize);
    let gap = gap.each(|k, [v]| {
        let low = ((k / gw) as f32 + 0.5) / gh as f32 >= cut.top + 0.75 * cut.tall;
        [if low { v * core.v[k][0] } else { v }]
    });
    let gap = gap.blur(1.5 * g).each(|_, [v]| [ss(0.35, 0.65, v)]);
    let touched = gap.each(|_, [v]| [(v > 0.02) as u8 as f32]).most(1);
    let sure = to_out.each(|k, [d]| [(d > 3.0 * g && touched.v[k][0] == 0.0) as u8 as f32]);
    let own = small.blur(1.0 * g).filled(&sure).blur(1.5 * g);
    let deep = sure.each(|k, [s]| [if luma(calm.v[k]) < 0.25 * luma(back.v[k]).min(0.12) { s } else { 0.0 }]);
    let hair = small.filled(&deep).blur(1.5 * g);
    let by = deep.away(|v| v > 0.0);
    // Past the body's own outline there are only strands: theirs is the colour, not that of the shoulder under them.
    let past = m.away(|v| v > 0.6);
    let own = own.each(|k, p| {
        let high = ((k / gw) as f32 / gh as f32 - cut.top) / cut.tall < 0.45;
        let t = if high { ss(3.0 * g, 7.0 * g, past.v[k][0]) * (1.0 - ss(50.0 * g, 80.0 * g, by.v[k][0])) } else { 0.0 };
        std::array::from_fn(|c| p[c] + (hair.v[k][c] - p[c]) * t)
    });
    // Away from any, the nearest colour is the only one.
    let hair =
        hair.each(|k, p| if by.v[k][0] < 36.0 * g && ((k / gw) as f32 / gh as f32 - cut.top) / cut.tall < 0.45 { p } else { own.v[k] });
    drop((small, around, plain, deep));

    let (w, h) = (i.w, i.h);
    let r = w.max(h) as f32 / CHECK as f32;
    let uv = |x: usize, y: usize| ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
    let body = |v: f32| (v - cut.top) / cut.tall.max(1e-3);
    let (line_blur, soft_blur) = (1.6 * r + 0.4, 0.7 * r + 0.2);
    let on_card = |face: Face| -> anyhow::Result<Map<1>> {
        let mut maps = compute::Maps(vec![]);
        maps.add(gw, gh, &from_in.v);
        maps.add(gw, gh, &sure.v);
        [&back, &own, &hair].into_iter().for_each(|m| maps.add(gw, gh, &m.v));
        maps.add(cut.m.w, cut.m.h, &cut.m.v);
        maps.add(gw, gh, &gap.v);
        let points = face.outline.unwrap_or(&[[0.0; 2]]);
        maps.add(points.len(), 1, points);
        let numbers = [
            ("g", g),
            ("cut_top", cut.top),
            ("cut_tall", cut.tall),
            ("line_blur", line_blur),
            ("soft_blur", soft_blur),
            ("head", face.head),
            ("corners", face.outline.map_or(0, |o| o.len()) as f32),
        ];
        let margin = (3.0 * line_blur.max(soft_blur)).ceil() as usize + 1;
        let job = compute::Job { w, h, per: 3, between: 7, gives: 1, margin, numbers: &numbers, maps: &maps, profile: None };
        let mut made = vec![[0f32; 1]; w * h];
        let src = |from: usize, to: &mut [f32]| to.copy_from_slice(&i.v.as_flattened()[3 * from..3 * from + to.len()]);
        let dst = |from: usize, is: &[f32]| made.as_flattened_mut()[from..from + is.len()].copy_from_slice(is);
        ON_CARD.run(&job, src, dst)?;
        Ok(Map { w, h, v: made })
    };
    let by_hand = || {
        // By colour alone, first.
        let raw: Map<1> = Map::of(w, h, |x, y| {
            let (u, v) = uv(x, y);
            let [d] = from_in.at(u, v);
            if sure.at(u, v)[0] >= 1.0 {
                return [1.0];
            }
            if d > 72.0 * g || (d > 13.0 * g && body(v) > 0.4) {
                return [0.0];
            }
            let (p, b) = (i.v[y * w + x], back.at(u, v));
            let f = side_of(p, b, own.at(u, v), hair.at(u, v));
            let m = cut.m.at(u, v)[0] * (1.0 - gap.at(u, v)[0]);
            let (s, n2) = backdrop_likeness(b, f);
            let a = (0..3).map(|c| (p[c] - b[c]) * (f[c] - b[c]) * s[c] * s[c]).sum::<f32>() / n2.max(1e-6);
            let a = a.clamp(0.0, 1.0);
            let known = ss(0.004, 0.03, n2);
            let a = (0.3 * ss(0.0, 1.0, a) + 0.7 * a) * known + m * (1.0 - known);
            [if m > 0.9 { a.max(m) } else { a }]
        });
        // A strand is a line of pixels, noise is single ones.
        let line = Map::of(w, h, |x, y| {
            let (u, v) = uv(x, y);
            [if cut.m.at(u, v)[0] < 0.9 { raw.v[y * w + x][0] } else { 0.0 }]
        })
        .blur(line_blur)
        .most(1);
        let soft = i.blur(soft_blur);
        raw.each(|k, [a]| {
            let (u, v) = uv(k % w, k / w);
            // Shade on a white or grey floor is darker than skin, and by that alone would be all skin: someone lies on it.
            let m = cut.m.at(u, v)[0] * (1.0 - gap.at(u, v)[0]);
            let b = back.at(u, v);
            let f = own.at(u, v);
            let lying = ss(0.45, 0.5, body(v)) * ss(0.12, 0.2, off_shade(f, b) / luma(f).max(1e-5).sqrt()) * (1.0 - ss(0.9, 1.0, m));
            // (Under an arm on the floor it is nearly black.)
            let dim = |p: P| (1.0 - ss(0.02, 0.05, off_shade(p, b))) * (1.0 - ss(0.85, 0.97, luma(p) / luma(b).max(1e-5)));
            let lying = if lying > 0.0 { lying * dim(soft.v[k]) } else { 0.0 };
            let whole = a >= 1.0 && lying < 0.02;
            if whole && (body(v) < 0.82 || sure.at(u, v)[0] >= 1.0) {
                return [1.0];
            }
            let [d] = from_in.at(u, v);
            let out = ss(4.0 * g, 14.0 * g, d);
            let strand = a * ss(0.06, 0.16, line.v[k][0]) * ss(0.07, 0.2, a) * (1.0 - ss(0.3, 0.4, body(v)));
            let a = ss(0.03, 0.12, a) * a * (1.0 - out) + strand * out;
            // Inside the cut-out, what no mix of the two sides explains is the person's own, whole (a nail, a ring, hair
            // beside a forehead).
            let a = a.max(ss(0.4, 0.65, m) * alone(soft.v[k], b, side_of(soft.v[k], b, own.at(u, v), hair.at(u, v))));
            // On a dark set, skin turning into shade passes for a mix with it: there the cut-out's side counts.
            let dark = 1.0 - ss(0.16, 0.26, b[0].max(b[1]).max(b[2]));
            let off = (0..3).map(|c| (root(soft.v[k][c]) - root(b[c])).abs()).fold(0.0, f32::max);
            // So it does on a face, whose shaded side takes the backdrop's colour; hair before it is told by its own.
            let fair = ss(0.25, 0.5, luma(own.at(u, v)) / luma(b).max(1e-5));
            let face = if on_face(u, v) { fair * ss(0.1, 0.45, m) * ss(0.04, 0.12, off) } else { 0.0 };
            let a = a.max(dark * (ss(0.35, 0.65, m) * ss(0.02, 0.05, off)).max(ss(0.5, 0.8, m))).max(face);
            // Past the cut-out's side of a face there is no skin, only light spilt round it.
            let a = if on_face(u, v) { a.min(1.0 - fair * (1.0 - ss(0.04, 0.3, m))) } else { a };
            let a = if whole { 1.0 } else { a };
            // Shade on the floor isn't shoe, however alike: past the cut-out it stays the floor's.
            let side = ((m - 0.08) / 0.84).clamp(0.0, 1.0);
            let floor = lying.max(ss(0.82, 0.88, body(v)) * shaded(soft.v[k], b));
            let a = a + (a.min(side) - a) * floor;
            // A coloured backdrop tells itself by its colour in any light: there that decides, not the cut-out's softer side.
            let own_off = off_shade(own.at(u, v), b);
            let here = off_shade(soft.v[k], b);
            let vivid =
                (1.0 - ss(0.5, 0.6, b[0].min(b[1]).min(b[2]) / b[0].max(b[1]).max(b[2]).max(1e-5))) * (1.0 - on_face(u, v) as u8 as f32);
            let bright = luma(own.at(u, v)) / luma(b).max(1e-5);
            let fair = vivid * ss(0.022, 0.032, own_off) * ss(0.25, 0.4, bright);
            // (Shade under a hand carries a little of the hand's colour.)
            let dim = 0.01 * (1.0 - ss(0.62, 0.85, luma(soft.v[k]) / luma(b).max(1e-5)));
            let told_by = ((here - 0.012 - dim) / (own_off.min(0.05) - 0.016).max(0.01)).clamp(0.0, 1.0);
            // Well inside the outline, already put right by colour, skin in deep shade is still skin.
            let told_by = (told_by * ss(0.0, 0.1, m)).max(ss(0.75, 0.98, m));
            let side = side + (told_by - side) * fair;
            // At the feet themselves the cut-out decides, but for what has a colour the floor hasn't.
            let told = ss(0.4, 0.85, m) * alone(soft.v[k], b, own.at(u, v)).max(ss(0.03, 0.06, off_shade(soft.v[k], b)));
            let a = a + (side - a) * ss(0.84, 0.9, body(v)) * (1.0 - told * (1.0 - fair));
            // The cut-out was put right there: below the hair nothing past it is the person's.
            let most = ss(0.02, 0.5, cut.m.at(u, v)[0]);
            let a = a + (a.min(most) - a) * vivid * ss(0.4, 0.5, body(v));
            // And what has a strong colour of its own is whole up to its edge.
            [a.max(vivid * most * ss(0.045, 0.065, here))]
        })
    };
    let made = face
        .filter(|_| compute::available())
        .and_then(|f| on_card(f).inspect_err(|e| tracing::warn!("the edges are made on the processor: {e:#}")).ok());
    let a = made.unwrap_or_else(by_hand);
    // A hand that moved is as soft as the photo has it.
    let a = match again {
        Some(Again::Held(places)) => {
            // (What is narrow, or beside hair, is hair: it goes on past any outline.)
            let small = a.sized(gw, gh);
            let past = small.each(|k, [a]| [(a > ss(0.02, 0.9, m.v[k][0]) + 0.1) as u8 as f32]);
            let broad = opened(&past, (4.0 * g).round().max(1.0) as usize).most((12.0 * g).round() as usize).blur(2.0 * g);
            let long = w.max(h) as f32;
            a.each(|k, [a]| {
                let (u, v) = uv(k % w, k / w);
                let far = |at: &[f32; 2]| ((u - at[0]) * w as f32).hypot((v - at[1]) * h as f32) / long;
                let t = 1.0 - ss(0.08, 0.11, places.iter().map(far).fold(1.0, f32::min));
                let skin = ss(0.08, 0.15, luma(own.at(u, v)) / luma(back.at(u, v)).max(1e-5));
                let t = if t > 0.0 && !on_face(u, v) { t * broad.at(u, v)[0] * skin } else { 0.0 };
                [if t > 0.0 { a + (a.min(ss(0.02, 0.9, cut.m.at(u, v)[0])) - a) * t } else { a }]
            })
        }
        _ => a,
    };
    let moving = match again {
        Some(Again::Moved(at)) => moving(&calm, &back, &m, cut, on_face, *at),
        _ => None,
    };
    let soft = moving.is_some();
    let (a, own) = match &moving {
        None => (a, own),
        Some(Moving { t, own: past, whole }) => {
            tracing::debug!(
                "the edge: some of it moved ({:.2}% of the photo)",
                100.0 * t.v.iter().map(|v| v[0]).sum::<f32>() / t.v.len() as f32
            );
            let soft = i.blur(soft_blur);
            let a = a.each(|k, [a]| {
                let (u, v) = uv(k % w, k / w);
                let [t] = t.at(u, v);
                if t <= 0.0 {
                    return [a];
                }
                // (A nail or a ring, which no mix of skin and backdrop explains, is their own.)
                let (b, f) = (back.at(u, v), past.at(u, v));
                let is = share(soft.v[k], b, f).max(whole.at(u, v)[0]).max(alone(soft.v[k], b, f));
                [a + (is - a) * t]
            });
            let own = own.each(|k, p| std::array::from_fn(|c| p[c] + (past.v[k][c] - p[c]) * t.v[k][0]));
            (a, own)
        }
    };
    // A strand hangs on the person; a piece of one adrift is left from a trimmed one.
    let thin = a.sized(gw, gh);
    let mut held: Vec<bool> = m.v.iter().map(|v| v[0] > 0.5).collect();
    let mut next: Vec<usize> = (0..gw * gh).filter(|k| held[*k]).collect();
    while let Some(k) = next.pop() {
        let (x, y) = (k % gw, k / gw);
        for (i, j) in (y.saturating_sub(1)..(y + 2).min(gh)).flat_map(|j| (x.saturating_sub(1)..(x + 2).min(gw)).map(move |i| (i, j))) {
            let n = j * gw + i;
            if !held[n] && thin.v[n][0] > 0.06 {
                held[n] = true;
                next.push(n);
            }
        }
    }
    let held = Map { w: gw, h: gh, v: held.into_iter().map(|h| [h as u8 as f32]).collect() }.most(1);
    let a = a.each(|k, [v]| {
        let (x, y) = uv(k % w, k / w);
        [v * held.at(x, y)[0]]
    });
    // The shade the photo has round the feet: how much of the backdrop's light is left there.
    let shade = Map::of(gw, gh, |x, y| {
        let v = (y as f32 + 0.5) / gh as f32;
        let k = y * gw + x;
        let near = (1.0 - ss(6.0 * g, 45.0 * g, from_in.v[k][0])) * ss(0.82, 0.9, body(v));
        [1.0 + ((luma(calm.v[k]) / luma(back.v[k]).max(1e-5)).clamp(0.15, 1.0) - 1.0) * near]
    });
    // Under the shoe itself as beside it; soft, as shade is and marks on the floor aren't.
    let floor = |k: usize| from_in.v[k][0] > 4.0 * g && off_shade(calm.v[k], back.v[k]) < 0.04;
    let open = from_in.each(|k, _| [floor(k) as u8 as f32]);
    let shade = shade.blur_by(&open.each(|_, [o]| [o + 1e-4]), 5.0 * g);
    let own = with_its_own(&calm, &a.sized(gw, gh), &back, own, &sure, g);
    Matte { a, back, own, hair, near, shade, soft }
}

/// A second try at an edge the check found wrong, at a place (fractions).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Again {
    /// A hand moved there: its edge is soft.
    Moved([f32; 2]),
    /// The edge is the cut-out's at these, whatever the colours say: shade on the floor can be as brown as the skin above it.
    Held(Vec<[f32; 2]>),
}

/// How far a patch's colour is from the person's beside it, for its light, to be another: the shades of one skin are
/// within 0.08, a yellow nail is 0.2 from its finger.
const ANOTHER: (f32, f32) = (0.09, 0.13);

/// The person's colour beside the edge, `own`, with what is too thin to have any of it surely inside the outline: a nail's
/// tip takes the nail's colour and not the finger's, a strip of skin beside a dress not the dress's. A lens's fringe is
/// thinner than either.
fn with_its_own(calm: &Map<3>, a: &Map<1>, back: &Map<3>, own: Map<3>, sure: &Map<1>, g: f32) -> Map<3> {
    let grey = |b: P| ss(0.5, 0.6, b[0].min(b[1]).min(b[2]) / b[0].max(b[1]).max(b[2]).max(1e-5)) > 0.5;
    let theirs = calm.each(|k, p| {
        let [a] = a.v[k];
        std::array::from_fn(|c| ((p[c] - (1.0 - a) * back.v[k][c]) / a.max(0.05)).max(0.0))
    });
    let another = theirs.each(|k, p| {
        if a.v[k][0] < 0.6 || sure.v[k][0] > 0.0 || !grey(back.v[k]) || luma(p) < 0.004 {
            return [0.0];
        }
        // (Before white paper a strong one is told already, and kept as it is: `persons_part`.)
        if luma(back.v[k]) > 0.08 && from_mix(calm.v[k], back.v[k], own.v[k]) > 0.05 {
            return [0.0];
        }
        // (A glint, or light spilt from the backdrop, has no colour of its own to give.)
        let off = off_shade(p, own.v[k]).min(off_shade(p, back.v[k])) / luma(p).sqrt();
        [ss(ANOTHER.0, ANOTHER.1, off)]
    });
    let patch = opened(&another.each(|_, [v]| [(v > 0.5) as u8 as f32]), 1);
    if patch.v.iter().all(|p| p[0] == 0.0) {
        return own;
    }
    // Its edge is nearer to it than to anything surely inside.
    let (to_it, inside) = rayon::join(|| patch.away(|v| v > 0.0), || sure.away(|v| v > 0.0));
    let close = to_it.each(|k, [d]| [(d < 7.0 * g && d <= inside.v[k][0]) as u8 as f32]).blur(0.6);
    let colour = theirs.filled(&patch).blur(1.0 * g);
    own.each(|k, p| {
        let [t] = close.v[k];
        std::array::from_fn(|c| p[c] + (colour.v[k][c] - p[c]) * t)
    })
}

/// Solves `a·x = b` for three right-hand sides (`a` symmetric, positive).
pub(crate) fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    let n = b.len();
    for i in 0..n {
        for j in i + 1..n {
            let k = a[j][i] / a[i][i];
            let (top, bottom) = a.split_at_mut(j);
            bottom[0][i..].iter_mut().zip(&top[i][i..]).for_each(|(v, t)| *v -= k * t);
            for c in 0..3 {
                b[j][c] -= k * b[i][c];
            }
        }
    }
    for i in (0..n).rev() {
        for c in 0..3 {
            let s: f64 = (i + 1..n).map(|j| a[i][j] * b[j][c]).sum();
            b[i][c] = (b[i][c] - s) / a[i][i];
        }
    }
    b
}

/// Places joined to each other (corners count) where `is` holds: each one's number, 0 for none, and how many there are.
pub(crate) fn joined(is: &[bool], w: usize, h: usize) -> (Vec<u32>, usize) {
    let (mut of, mut n) = (vec![0u32; w * h], 0);
    let mut next = Vec::new();
    for start in 0..w * h {
        if !is[start] || of[start] > 0 {
            continue;
        }
        n += 1;
        of[start] = n;
        next.push(start);
        while let Some(k) = next.pop() {
            let (x, y) = (k % w, k / w);
            for j in y.saturating_sub(1)..(y + 2).min(h) {
                for i in x.saturating_sub(1)..(x + 2).min(w) {
                    let k = j * w + i;
                    if is[k] && of[k] == 0 {
                        of[k] = n;
                        next.push(k);
                    }
                }
            }
        }
    }
    (of, n as usize)
}

/// Without what is thinner than `2n + 1` pixels.
pub(crate) fn opened(of: &Map<1>, n: usize) -> Map<1> {
    of.each(|_, [v]| [1.0 - v]).most(n).each(|_, [v]| [1.0 - v]).most(n)
}

/// How strong the step at a pixel is in the direction `to`, from `d` pixels before it to `d` behind, as a share of the
/// backdrop's own light.
fn step_across(calm: &Map<3>, back: &Map<3>, k: usize, to: (isize, isize), d: isize) -> f32 {
    let (w, h) = (calm.w, calm.h);
    let root = |v: f32| v.max(0.0).sqrt();
    let at = |t: isize| {
        let (x, y) = ((k % w) as isize + to.0 * t, (k / w) as isize + to.1 * t);
        (y.clamp(0, h as isize - 1) as usize) * w + x.clamp(0, w as isize - 1) as usize
    };
    let (p, q) = (calm.v[at(d)], calm.v[at(-d)]);
    (0..3).map(|c| (root(p[c]) - root(q[c])).abs() / root(back.v[k][c]).max(0.05)).fold(0.0, f32::max)
}

/// Of what was `taken` from the person, what is theirs after all: backdrop seen past someone has an edge round it in
/// the photo too. Skin lit by a coloured backdrop takes its colour and passes for it, but there the photo runs on
/// without a step. 1 there, as far as the photo's next edge. `d`: how many pixels wide an edge is, to either side;
/// `share`: how much of a piece's outline has to be without one.
fn without_an_edge(calm: &Map<3>, back: &Map<3>, taken: &[bool], kept: impl Fn(usize) -> bool, d: usize, share: f32) -> Map<1> {
    let (w, h, d) = (calm.w, calm.h, d as isize);
    let across = |k: usize, to: (isize, isize), d: isize| step_across(calm, back, k, to, d);
    let sides = [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)];
    let (of, n) = joined(taken, w, h);
    let mut rims: Vec<Vec<(f32, usize)>> = vec![vec![]; n + 1];
    for k in (0..w * h).filter(|k| taken[*k]) {
        let (x, y) = ((k % w) as isize, (k / w) as isize);
        for (i, j) in sides {
            let (a, b) = (x + i, y + j);
            if a >= 0 && b >= 0 && a < w as isize && b < h as isize {
                let next = b as usize * w + a as usize;
                if !taken[next] && kept(next) {
                    rims[of[k] as usize].push((across(k, (i, j), d), k));
                }
            }
        }
    }
    // From where a piece borders on the person without a step, on to the photo's own edge.
    let mut theirs = vec![false; w * h];
    let mut next = Vec::new();
    for rim in &mut rims {
        rim.sort_by(|a, b| a.0.total_cmp(&b.0));
        if rim.get((rim.len() as f32 * share) as usize).is_some_and(|r| r.0 < NO_EDGE) {
            next.extend(rim.iter().filter(|r| r.0 < NO_EDGE).map(|r| r.1));
        }
    }
    next.iter().for_each(|k| theirs[*k] = true);
    while let Some(k) = next.pop() {
        let (x, y) = ((k % w) as isize, (k / w) as isize);
        for (i, j) in sides {
            let (a, b) = (x + i, y + j);
            if a >= 0 && b >= 0 && a < w as isize && b < h as isize {
                let n = b as usize * w + a as usize;
                if taken[n] && !theirs[n] && sides[..].iter().step_by(2).all(|s| across(n, *s, d) < NO_EDGE) {
                    theirs[n] = true;
                    next.push(n);
                }
            }
        }
    }
    // (It stopped where the edge begins: the middle of it is the person's outline.)
    Map { w, h, v: theirs.into_iter().map(|t| [t as u8 as f32]).collect() }.most(d as usize).each(|k, [v]| [v * taken[k] as u8 as f32])
}

/// Of what was `taken` from the person, what the cut-out had right: its outline there lies on an edge of the photo, and
/// about as clear a one as the outline would be moved to. 1 there. `m` is the cut-out, `d` as in [`without_an_edge`], `s` how
/// far along the outline is looked at together.
fn on_an_edge(calm: &Map<3>, back: &Map<3>, taken: &[bool], m: &Map<1>, d: usize, s: f32) -> Map<1> {
    let (w, h) = (calm.w, calm.h);
    let (of, n) = joined(taken, w, h);
    // Where a piece ends towards the backdrop and where towards the person; the edge itself is a pixel or two off.
    let ends = |out: bool| {
        Map::of(w, h, |x, y| {
            let k = y * w + x;
            let on = taken[k]
                && [(x > 0, k.wrapping_sub(1)), (x + 1 < w, k + 1), (y > 0, k.wrapping_sub(w)), (y + 1 < h, k + w)]
                    .iter()
                    .any(|(is, n)| *is && !taken[*n] && (m.v[*n][0] <= 0.5) == out);
            [on as u8 as f32]
        })
    };
    let (outer, inner) = (ends(true), ends(false));
    let near = outer.each(|k, [o]| [o.max(inner.v[k][0])]).most(d);
    let step = near.each(|k, [n]| {
        let across = |to| step_across(calm, back, k, to, d as isize);
        [if n > 0.0 { across((1, 0)).max(across((0, 1))) } else { 0.0 }]
    });
    let step = step.most(d);
    let (far_out, far_in) = (outer.blur(s), inner.blur(s));
    let (there, here) = (step.blur_by(&outer.each(|_, [v]| [v + 1e-6]), s), step.blur_by(&inner.each(|_, [v]| [v + 1e-6]), s));
    // A gap the cut-out closed over ends at the person all round, or nearly.
    let (mut open, mut round) = (vec![0usize; n + 1], vec![0usize; n + 1]);
    for k in 0..w * h {
        open[of[k] as usize] += (outer.v[k][0] > 0.0) as usize;
        round[of[k] as usize] += (outer.v[k][0].max(inner.v[k][0]) > 0.0) as usize;
    }
    outer.each(|k, _| {
        let p = of[k] as usize;
        let theirs = p > 0
            && open[p] * 4 > round[p]
            && far_out.v[k][0] > 1e-3
            && there.v[k][0] > 2.0 * NO_EDGE
            && (far_in.v[k][0] < 1e-3 || there.v[k][0] > 0.75 * here.v[k][0]);
        [theirs as u8 as f32]
    })
}

/// The step round a black lace, as a share of the backdrop; shade has less.
const CRISP: f32 = 0.35;

/// A smaller step than this, as a share of the backdrop, is no edge.
const NO_EDGE: f32 = 0.11;

/// How far a painted nail's colour is from the backdrop's: 0.08 in one in deep shade, where gaps have up to 0.03.
const NAIL: f32 = 0.05;

/// Small holes in the cut-out of a strong colour the backdrop hasn't: a painted nail before a palm, a stone in a ring.
/// 1 there.
fn nails(small: &Map<3>, m: &Map<1>, g: f32) -> Map<1> {
    let (w, h) = (m.w, m.h);
    let (of, n) = joined(&m.v.iter().map(|v| v[0] <= 0.5).collect::<Vec<_>>(), w, h);
    let mut size = vec![0usize; n + 1];
    of.iter().for_each(|p| size[*p as usize] += 1);
    let open = (1..=n).max_by_key(|p| size[*p]).unwrap_or(0);
    let mut backdrop = [0.0f32; 3];
    (0..w * h).filter(|k| open > 0 && of[*k] as usize == open).for_each(|k| (0..3).for_each(|c| backdrop[c] += small.v[k][c]));
    let mut at_edge = vec![false; n + 1];
    let mut coloured = vec![0usize; n + 1];
    for k in 0..w * h {
        let (p, x, y) = (of[k] as usize, k % w, k / w);
        at_edge[p] |= x == 0 || y == 0 || x + 1 == w || y + 1 == h;
        coloured[p] += (off_shade(small.v[k], backdrop) > NAIL) as usize;
    }
    m.each(|k, _| {
        let p = of[k] as usize;
        let is = p > 0 && p != open && !at_edge[p] && (size[p] as f32) < 6_000.0 * g * g && coloured[p] * 2 > size[p];
        [is as u8 as f32]
    })
}

/// The cut-out put right by colour, before a coloured backdrop: with the fingertips, nails and ribbons it missed, and
/// without the backdrop it closed over (between fingers, under a hand on the floor). The backdrop keeps within 0.01 of
/// its own colour in any light, and skin is 0.03 and more off it: so colour tells who is there, and the cut-out only
/// what is nearly black, and the face, which the backdrop lights.
pub(crate) fn put_right(i: &Map<3>, mut cut: Cut, on_face: Where) -> Cut {
    let small = i.long(GRID);
    let (w, h) = (small.w, small.h);
    let g = w.max(h) as f32 / CHECK as f32;
    let px = |v: f32, least: usize| ((v * g).round() as usize).max(least);
    let mut m = cut.m.sized(w, h);
    let holes = nails(&small, &m, g);
    if holes.v.iter().any(|v| v[0] > 0.0) {
        let holes = holes.most(1).blur(0.6);
        let (mw, mh) = (cut.m.w, cut.m.h);
        cut.m = Map::of(mw, mh, |x, y| {
            let hole = holes.at((x as f32 + 0.5) / mw as f32, (y as f32 + 0.5) / mh as f32)[0];
            [cut.m.v[y * mw + x][0].max(ss(0.1, 0.5, hole))]
        });
        m = cut.m.sized(w, h);
    }
    let (from_in, to_out) = rayon::join(|| m.away(|v| v > 0.03), || m.away(|v| v <= 0.5));
    let plain = from_in.each(|_, [d]| [(d > 110.0 * g) as u8 as f32]);
    if plain.v.iter().filter(|p| p[0] > 0.0).count() * 10 < w * h {
        return cut;
    }
    let back = small.blur(1.2 * g).filled(&plain).blur(8.0 * g);
    let vivid = |k: usize| {
        let b = back.v[k];
        b[0].min(b[1]).min(b[2]) < 0.55 * b[0].max(b[1]).max(b[2])
    };
    if (0..w * h).filter(|k| m.v[*k][0] > 0.5 && vivid(*k)).count() * 2 < m.v.iter().filter(|v| v[0] > 0.5).count() {
        return cut;
    }
    let calm = small.blur(1.2 * g);
    let from_body = opened(&m.each(|_, [v]| [(v > 0.9) as u8 as f32]), px(10.0, 4)).away(|v| v > 0.0);
    let light = calm.each(|k, p| [luma(p) / luma(back.v[k]).max(1e-5)]);
    let off = calm.each(|k, p| [off_shade(p, back.v[k])]);
    let at = |k: usize| (((k % w) as f32 + 0.5) / w as f32, ((k / w) as f32 + 0.5) / h as f32);
    let floor = |k: usize| ss(0.6, 0.75, (at(k).1 - cut.top) / cut.tall);
    // Half way to the person's own colour there is half the person; strong colours are half way later.
    let inside = to_out.each(|k, [d]| [(d > 6.0 * g && light.v[k][0] > 0.3) as u8 as f32]);
    let own = off.filled(&inside).blur(3.0 * g).each(|_, [v]| [v.clamp(0.035, 0.25) / 0.035]);
    let who = off.each(|k, [v]| {
        // Shade on the floor carries a little colour of what throws it.
        let shade = if m.v[k][0] < 0.5 { floor(k) * (1.0 - ss(0.62, 0.85, light.v[k][0])) } else { 0.0 };
        let v = v / own.v[k][0];
        [ss(0.012, 0.024, v) * (1.0 - shade) + ss(0.022, 0.032, v) * shade]
    });
    let seen = |k: usize| who.v[k][0] > 0.5 && light.v[k][0] > 0.25;
    // A wisp of it is thin and faint; a finger is neither.
    let wide = opened(&who.each(|k, _| [seen(k) as u8 as f32]), px(4.0, 1));
    let loose: Vec<bool> =
        (0..w * h).map(|k| seen(k) && (wide.v[k][0] > 0.0 || off.v[k][0] >= 0.034 || m.v[k][0] >= 0.5 || floor(k) == 0.0)).collect();
    // Of the person: what hangs together with the body, or holds something surely no backdrop, close by.
    let near = |k: usize| from_in.v[k][0] < 130.0 * g;
    let dark = |k: usize| light.v[k][0] < 0.3;
    let (part, n) = joined(&(0..w * h).map(|k| loose[k] || (m.v[k][0] > 0.5 && dark(k))).collect::<Vec<_>>(), w, h);
    let sure = opened(&off.each(|k, [v]| [(v > 0.03 && light.v[k][0] > 0.25) as u8 as f32]), px(2.0, 1));
    let (mut size, mut holds, mut edge) = (vec![0usize; n + 1], vec![false; n + 1], vec![false; n + 1]);
    for k in 0..w * h {
        let (p, x, y) = (part[k] as usize, k % w, k / w);
        size[p] += 1;
        holds[p] |= to_out.v[k][0] > 6.0 * g || (sure.v[k][0] > 0.0 && near(k));
        edge[p] |= (x == 0 || y == 0 || x + 1 == w || y + 1 == h) && m.v[k][0] <= 0.5;
    }
    // One that starts at the frame's edge, apart from the body, is the next roll or a stand.
    let mut body = vec![false; n + 1];
    (0..w * h).filter(|k| m.v[*k][0] > 0.5).for_each(|k| body[part[k] as usize] = true);
    let kept = |k: usize| {
        let p = part[k] as usize;
        p > 0 && holds[p] && near(k) && size[p] as f32 > 60.0 * g * g && (body[p] || !edge[p])
    };
    let told = who.each(|k, [v]| [if kept(k) { v.max(if dark(k) { m.v[k][0] } else { 0.0 }) } else { 0.0 }]);
    // Holes and slivers in the person (a nail's glint, a crease) are theirs: only a patch of backdrop is open.
    let bare = told.each(|k, [t]| {
        let is = t < 0.5 && light.v[k][0] > 0.33 && off.v[k][0] < if m.v[k][0] > 0.03 && light.v[k][0] < 0.85 { 0.022 } else { 0.016 };
        let (u, v) = at(k);
        [(is && !on_face(u, v)) as u8 as f32]
    });
    let patch = opened(&bare, px(4.0, 2));
    let (of, n) = joined(&(0..w * h).map(|k| patch.v[k][0] > 0.0 && bare.v[k][0] > 0.0).collect::<Vec<_>>(), w, h);
    let mut size = vec![0usize; n + 1];
    of.iter().for_each(|p| size[*p as usize] += 1);
    let new = told.each(|k, [t]| {
        let open = of[k] > 0 && size[of[k] as usize] as f32 > 160.0 * g * g && to_out.v[k][0] < 90.0 * g;
        [if open { t } else { t.max(if m.v[k][0] > 0.5 { m.v[k][0] } else { 0.0 }) }]
    });
    // A clear heel has the floor's colour, seen through it; looked at closely, it was told from the floor by its shape.
    let new = new.each(|k, [v]| [if cut.close && floor(k) > 0.5 && m.v[k][0] > 0.9 { v.max(m.v[k][0]) } else { v }]);
    // A soft edge is the matting's to tell, and finer: only changes with some thickness are made.
    let change = new.each(|k, [v]| [((v - m.v[k][0]).abs() > 0.25) as u8 as f32]);
    // (All of such a piece, its thin tip too.)
    let core = opened(&change, px(6.0, 3));
    let (of, n) = joined(&change.v.iter().map(|v| v[0] > 0.0).collect::<Vec<_>>(), w, h);
    let mut real = vec![false; n + 1];
    (0..w * h).filter(|k| core.v[*k][0] > 0.0).for_each(|k| real[of[k] as usize] = true);
    let close = core.most(px(60.0, 8));
    let change = change.each(|k, _| [(of[k] > 0 && real[of[k] as usize] && close.v[k][0] > 0.0) as u8 as f32]);
    let mut change = change.most(px(3.0, 1));
    // (On the floor thinner bits go too, further down.)
    let taken: Vec<bool> = (0..w * h).map(|k| (change.v[k][0] > 0.0 || floor(k) > 0.0) && m.v[k][0] > 0.5 && new.v[k][0] < 0.5).collect();
    let right = on_an_edge(&small.blur(1.0 * g), &back, &taken, &m, px(3.0, 2), 12.0 * g);
    let theirs = without_an_edge(&small.blur(1.0 * g), &back, &taken, |k| new.v[k][0] >= 0.5, px(3.0, 2), 0.25);
    let theirs = theirs.each(|k, [t]| [t.max(right.v[k][0])]);
    change.v.iter_mut().zip(&theirs.v).for_each(|(c, t)| c[0] *= 1.0 - t[0]);
    let new = new.each(|k, [v]| [if theirs.v[k][0] > 0.0 { v.max(m.v[k][0]) } else { v }]);
    // Nor is anything given to them that has none towards the backdrop: that is the backdrop, lit another way.
    let given: Vec<bool> = (0..w * h).map(|k| change.v[k][0] > 0.0 && m.v[k][0] <= 0.5 && new.v[k][0] > 0.5).collect();
    let nobody = without_an_edge(&small.blur(1.0 * g), &back, &given, |k| new.v[k][0] <= 0.5, px(3.0, 2), 0.5);
    change.v.iter_mut().zip(&nobody.v).for_each(|(c, t)| c[0] *= 1.0 - t[0]);
    let new = new.each(|k, [v]| [if nobody.v[k][0] > 0.0 { v.min(m.v[k][0]) } else { v }]);
    // A loose lace is black, and has no colour to be told from shade by; but it is thin, and stands clear of the shoe.
    let black = calm.each(|k, _| [(light.v[k][0] < 0.35 && near(k)) as u8 as f32]);
    let broad = opened(&black, px(4.0, 1)).most(1);
    let lace: Vec<bool> = (0..w * h).map(|k| black.v[k][0] > 0.0 && broad.v[k][0] == 0.0).collect();
    let (of, n) = joined(&lace, w, h);
    // Crisp, too, where shade on the floor fades: the steps round it.
    let fine = small.blur(0.6 * g);
    let mut steps: Vec<Vec<f32>> = vec![vec![]; n + 1];
    for k in (0..w * h).filter(|k| lace[*k] && from_body.v[*k][0] > 8.0 * g) {
        let step = |to| step_across(&fine, &back, k, to, px(3.0, 1) as isize);
        let rim = [k.wrapping_sub(1), k + 1, k.wrapping_sub(w), k + w].iter().any(|n| black.v.get(*n).is_some_and(|b| b[0] == 0.0));
        if rim {
            steps[of[k] as usize].push(step((1, 0)).max(step((0, 1))));
        }
    }
    let crisp: Vec<f32> = steps.into_iter().map(|v| if v.is_empty() { 0.0 } else { percentile(v, 0.5) }).collect();
    let mut clear = vec![0usize; n + 1];
    (0..w * h).filter(|k| m.v[*k][0] < 0.9 && from_body.v[*k][0] > 8.0 * g).for_each(|k| clear[of[k] as usize] += 1);
    clear[0] = 0;
    let lace = Map {
        w,
        h,
        v: of.iter().map(|p| [(clear[*p as usize] as f32 > 80.0 * g * g && crisp[*p as usize] > CRISP) as u8 as f32]).collect(),
    };
    let change = change.blur(0.6 * g);
    let delta = new.each(|k, [v]| [(v - m.v[k][0]) * change.v[k][0]]).blur(0.8 * g);
    // On the floor even a thin line of shade under a hand is the floor's.
    let most = new.most(1).blur(0.6).each(|k, [v]| [1.0 - floor(k) * (1.0 - ss(0.1, 0.6, v))]);
    // Well inside there is nothing to be unsure of: a dip of the cut-out there would be looked at as an edge.
    let deep = Map { w, h, v: (0..w * h).map(|k| [m.v[k][0] + (new.v[k][0] - m.v[k][0]) * change.v[k][0]]).collect() }
        .away(|v| v <= 0.5)
        .each(|_, [d]| [ss(10.0 * g, 14.0 * g, d)]);
    let (mw, mh) = (cut.m.w, cut.m.h);
    cut.m = Map::of(mw, mh, |x, y| {
        let (u, v) = ((x as f32 + 0.5) / mw as f32, (y as f32 + 0.5) / mh as f32);
        let v0 = (cut.m.v[y * mw + x][0] + delta.at(u, v)[0]).clamp(0.0, 1.0).min(most.at(u, v)[0]);
        [v0.max(lace.at(u, v)[0]).max(deep.at(u, v)[0])]
    });
    cut
}

/// Whether a place (fractions) is of some kind.
pub(crate) type Where<'a> = &'a (dyn Fn(f32, f32) -> bool + Sync);

/// What lies round a pixel on the person's edge.
pub(crate) struct Rim {
    /// The share of the person just round it.
    pub(crate) edge: f32,
    /// The person's colour beside it, and their hair's.
    pub(crate) own: P,
    pub(crate) hair: P,
    /// How surely it is down where the person stands or lies on the floor, 0…1.
    pub(crate) low: f32,
    /// The backdrop is white paper.
    pub(crate) white: bool,
}

/// The light in a pixel `was` that is the person's, with what the backdrop `b` and the lens left on their edge gone,
/// and the share of the pixel that is theirs (`a`, put right where the colours say otherwise).
pub(crate) fn persons_part(was: P, b: P, mut a: f32, at: &Rim, look: Look) -> (P, f32) {
    let mut mine: P = std::array::from_fn(|c| was[c] - (1.0 - a) * b[c]);
    let rim = 1.0 - ss(0.9, 0.99, a.max(at.edge));
    if rim > 0.0 && a > 0.0 {
        // On the edge itself the person's part takes the colour just inside, so lens fringes and leftover
        // backdrop go; where the two sides are alike there is neither.
        let f = side_of(was, b, at.own, at.hair);
        let rim = rim * ss(0.004, 0.03, backdrop_likeness(b, f).1);
        // What is plainly the backdrop, in a gap between fingers, takes no one's colour.
        let from_b = (0..3).map(|c| (was[c].max(0.0).sqrt() - b[c].max(0.0).sqrt()).abs()).fold(0.0, f32::max);
        let rim = rim * ss(0.012, 0.03, from_b);
        // Of a colour neither side has (a nail beside its finger) it is the person's own as it is.
        let coloured = 1.0 - ss(0.5, 0.6, b[0].min(b[1]).min(b[2]) / b[0].max(b[1]).max(b[2]).max(1e-5));
        let told = if at.white { 1.0 } else { coloured };
        let (mix, tinted) = (from_mix(was, b, f), off_shade(was, b));
        let other = told * ss(0.04, 0.07, mix) * ss(0.045, 0.07, tinted);
        // (Its thin tip is mostly backdrop, so there the difference counts against how much of it there is.)
        let part = from_b.max(1e-4);
        let tip = if at.white { ss(0.007, 0.013, mix) * ss(0.1, 0.16, mix / part) * ss(0.25, 0.38, tinted / part) } else { 0.0 };
        let rim = rim * (1.0 - other.max(tip));
        // No light is less than none: with more of the backdrop taken off than was there, a yellow tip goes red.
        let least = 1.0 - (0..3).map(|c| was[c].max(0.0) / b[c].max(1e-5)).fold(1.0, f32::min);
        if at.white && least > a {
            a += (least - a) * other.max(tip);
            mine = std::array::from_fn(|c| was[c] - (1.0 - a) * b[c]);
        }
        let k = luma(mine.map(|v| v.max(0.0))) / luma(f.map(|v| v * a)).max(1e-5);
        // Skin is smooth: a step on its very edge is a share guessed a little off, and shows as a line.
        let smooth = skin_like(lab(look(f)));
        // (A black spot or a crease on the edge stays black.)
        // (Nor is a black shoe light on its rim: that is the floor's colour on it.)
        let low = at.low * (1.0 - ss(0.2, 0.4, luma(f) / luma(b).max(1e-5)));
        // (Skin on a floor has none either: there the cut-out decides the share, a little off the colour's.)
        // (Not on a dark floor: skin falls away into the dark there, and held up it ends in a pale line.)
        let floor = at.low * ss(0.25, 0.7, luma(b) / luma(f).max(1e-5));
        // (Skin in a coloured floor's light isn't skin by its hue: whatever isn't dark, then.)
        let fair = smooth.max(coloured * ss(0.25, 0.4, luma(f) / luma(b).max(1e-5)));
        let all = k;
        // (Darker than both sides, no share explains it: that is the shade where they touch the floor, and it stays.)
        let touching = 1.0 - ss(0.6, 0.85, luma(was) / luma(b).min(luma(f)).max(1e-5));
        let k = k.clamp(0.02 + 0.75 * fair * floor * (1.0 - touching), 3.0 - 1.85 * smooth.max(0.9 * low));
        // Light a blurred edge has beyond its own is the white paper's, so that share is the paper's too.
        if at.white && all > k && luma(b) > 1.3 * luma(f) {
            a = (a - rim * (all - k) * luma(f) * a / (luma(b) - luma(f))).max(0.0);
        }
        // The person's part is never brighter than what the camera saw there: that would be a light line.
        let k = if coloured > 0.5 { k.min(luma(was) / (luma(f) * a).max(1e-5)) } else { k };
        mine = std::array::from_fn(|c| mine[c] + (a * f[c] * k - mine[c]) * rim);
    }
    (mine, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Skin before a pink backdrop, with a gap in it the backdrop is seen through and, elsewhere, a patch the backdrop
    /// lights in its own colour. The cut-out took all of it for the person.
    #[test]
    fn a_gap_is_opened_and_skin_lit_pink_stays_whole() {
        const W: usize = 1168;
        const H: usize = 1752;
        let (skin, pink) = ([0.16, 0.09, 0.07], [0.40, 0.06, 0.16]);
        let body = |x: usize, y: usize| (400..768).contains(&x) && (300..1500).contains(&y);
        let gap = |x: usize, y: usize| (412..440).contains(&x) && (700..745).contains(&y);
        let i = Map::of(W, H, |x, y| {
            // One such patch half way up, one down where the floor's own rules hold.
            let near = |cy: f32| (-((x as f32 - 738.0).powi(2) + (y as f32 - cy).powi(2)) / (2.0 * 22.0 * 22.0)).exp();
            let lit = near(1000.0) + near(1350.0);
            match body(x, y) && !gap(x, y) {
                true => std::array::from_fn(|c| skin[c] + (0.8 * pink[c] - skin[c]) * lit),
                false => pink,
            }
        });
        let m = Map::of(W, H, |x, y| [body(x, y) as u8 as f32]);
        let cut = Cut { m, top: 300.0 / H as f32, tall: 1200.0 / H as f32, close: false };
        let right = put_right(&i, cut, &|_, _| false);
        let at = |x: usize, y: usize| right.m.v[y * W + x][0];
        assert!(at(426, 722) < 0.1, "the gap is open: {}", at(426, 722));
        for (x, y) in [(738, 1000), (725, 1000), (745, 1010), (738, 985), (738, 1350), (725, 1350)] {
            assert!(at(x, y) > 0.9, "her skin is whole at {x},{y}: {}", at(x, y));
        }
    }

    /// A hand's side falls away into a black floor; held up there, as on paper, it ended in a pale line.
    #[test]
    fn skin_falls_away_into_a_dark_floor() {
        let (own, floor) = ([0.20, 0.10, 0.06], [0.003, 0.003, 0.003]);
        let at = Rim { edge: 0.6, own, hair: [0.02; 3], low: 1.0, white: false };
        let light = |k: f32| luma(persons_part(own.map(|v| v * k), floor, 0.9, &at, &|p| p.map(|v| v.max(0.0).powf(1.0 / 2.2))).0);
        assert!(light(0.15) < 0.35 * luma(own), "{} of {}", light(0.15), luma(own));
        assert!(light(0.15) < light(0.4) && light(0.4) < light(0.8));
    }

    /// Black laces hang off a black boot; beside it the floor is in shade as dark, and further on lit more brightly.
    #[test]
    fn a_loose_lace_is_kept_and_neither_shade_nor_a_bright_patch_of_the_backdrop_is_given_to_them() {
        const W: usize = 1168;
        const H: usize = 1752;
        let pink = [0.40, 0.06, 0.16];
        let boot = |x: usize, y: usize| (500..700).contains(&x) && (300..1500).contains(&y);
        let lace = |x: usize, y: usize| {
            (460..463).contains(&x) && (1000..1080).contains(&y) || (460..500).contains(&x) && (998..1001).contains(&y)
        };
        let i = Map::of(W, H, |x, y| {
            let shade = 1.0 - 0.75 * (-((x as f32 - 740.0).powi(2) + (y as f32 - 1440.0).powi(2)) / (2.0 * 18.0 * 18.0)).exp();
            let bright = 1.0 + 0.6 * ss(100.0, 60.0, 0.0f32.max((x as f32 - 780.0).hypot(y as f32 - 700.0)));
            if boot(x, y) || lace(x, y) { [0.012, 0.011, 0.012] } else { pink.map(|v| v * shade * bright) }
        });
        let m = Map::of(W, H, |x, y| [boot(x, y) as u8 as f32]);
        let right = put_right(&i, Cut { m, top: 300.0 / H as f32, tall: 1200.0 / H as f32, close: false }, &|_, _| false);
        let at = |x: usize, y: usize| right.m.v[y * W + x][0];
        for y in [1010, 1040, 1070] {
            assert!(at(461, y) > 0.8, "the lace at {y}: {}", at(461, y));
        }
        assert!(at(740, 1440) < 0.2, "shade: {}", at(740, 1440));
        assert!(at(780, 700) < 0.2, "a bright patch: {}", at(780, 700));
    }

    /// The cut-out left a yellow nail out of the hand it lies before, and a real gap beside it.
    #[test]
    fn a_painted_nail_is_given_back_and_a_gap_stays_open() {
        const W: usize = 1168;
        const H: usize = 1752;
        let nail = |x: usize, y: usize| (560..590).contains(&x) && (800..840).contains(&y);
        let gap = |x: usize, y: usize| (640..670).contains(&x) && (800..840).contains(&y);
        let body = |x: usize, y: usize| (400..768).contains(&x) && (300..1500).contains(&y);
        let i = Map::of(W, H, |x, y| match (nail(x, y), body(x, y) && !gap(x, y)) {
            (true, _) => [0.03, 0.021, 0.004],
            (_, true) => [0.16, 0.09, 0.07],
            _ => [0.4, 0.4, 0.4],
        });
        let m = Map::of(W, H, |x, y| [(body(x, y) && !gap(x, y) && !nail(x, y)) as u8 as f32]);
        let right = put_right(&i, Cut { m, top: 300.0 / H as f32, tall: 1200.0 / H as f32, close: false }, &|_, _| false);
        assert!(right.m.v[820 * W + 575][0] > 0.9 && right.m.v[820 * W + 655][0] < 0.1);
    }

    /// A finger before white paper, a yellow nail on its tip that is nowhere surely inside the outline, and a glint on
    /// its side.
    #[test]
    fn a_thin_nail_tip_has_its_own_colour_and_a_glint_gives_none() {
        const W: usize = 400;
        const H: usize = 400;
        let (paper, skin, nail) = ([0.17; 3], [0.030, 0.020, 0.016], [0.053, 0.034, 0.013]);
        let tip = |x: usize, y: usize| (180..220).contains(&x) && (200..206).contains(&y);
        let glint = |x: usize, y: usize| (180..184).contains(&x) && (100..110).contains(&y);
        let finger = |x: usize, y: usize| (180..220).contains(&x) && y < 200;
        let calm = Map::of(W, H, |x, y| match (tip(x, y), glint(x, y), finger(x, y)) {
            (true, _, _) => std::array::from_fn(|c| 0.9 * nail[c] + 0.1 * paper[c]),
            (_, true, _) => [0.5; 3],
            (_, _, true) => skin,
            _ => paper,
        });
        let a = Map::of(W, H, |x, y| [if tip(x, y) { 0.9 } else { finger(x, y) as u8 as f32 }]);
        let sure = Map::of(W, H, |x, y| [((186..214).contains(&x) && y < 194) as u8 as f32]);
        let own = with_its_own(&calm, &a, &calm.each(|_, _| paper), calm.each(|_, _| skin), &sure, 0.5);
        let near = |p: P, q: P| off_shade(p, q) / luma(p).sqrt() < 0.05;
        assert!(near(own.v[204 * W + 200], nail), "{:?}", own.v[204 * W + 200]);
        assert!(near(own.v[105 * W + 181], skin) && near(own.v[150 * W + 200], skin), "{:?}", own.v[105 * W + 181]);
    }
}
