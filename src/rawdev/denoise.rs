//! AI denoise on the sensor data: the Bayer mosaic goes in noisy and comes out as clean linear RGB,
//! demosaiced in the same step, which the raw develop then takes like any demosaiced raw
//! ([`Mosaic::rgb`]). The camera match is still fitted on the photo as shot, so colour and tone don't
//! move when noise goes.
//!
//! Two methods behind one seam:
//! - [`Method::RawNind`]: RawNIND's UtNet2 (Benoit Brummer, CC BY 4.0), a network trained on real
//!   photographs taken noisy and clean, on the AI runtime search already uses (component
//!   [`COMPONENT`]).
//! - [`Method::Builtin`]: LightCraft's block matching (BM3D, `lightcraft-denoise-core`), which measures
//!   the photo's own noise; no download, on the processor.
//!
//! LightCraft's tiling, scale matching and protection of clipped highlights serve both.

use super::demosaic::{Developer, Mode};
use super::sensor::Mosaic;
use anyhow::{Context, Result, anyhow, bail};
use lightcraft_denoise_core::{bayer::Layout, builtin, manifest::Gain, run};
use ort::session::Session;
use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::Mutex;

/// The component RawNIND's weights are kept as.
pub const COMPONENT: &str = "raw-denoise";
/// RAWmakase's ONNX conversion of the author's checkpoint, weights unchanged, at a pinned revision.
pub const URL: &str =
    "https://huggingface.co/pch/rawmakase-models/resolve/ce76dbfa066e6eafb1162048613534ae204346b3/rawnind-utnet2-bayer/model_bayer.onnx";
pub const FILE: &str = "rawnind-utnet2-bayer.onnx";
pub const SHA256: &str = "5111f19a66a9377002e2ff4ca87de8e3303085b33e6dc11746e42ce811bf6cc1";
pub const BYTES: u64 = 31_057_086;
pub const VERSION: &str = "4350000-ce76dbf";

/// RawNIND's square, in 2×2 cells, what neighbours share, and the scale its answer comes in (its
/// published contract; each tile's real scale is measured against its input).
const TILE: usize = 512;
const OVERLAP: usize = 64;
const GAIN: Gain = Gain::MatchMean { nominal: 1.0e6, max_deviation: 0.05 };

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, serde::Serialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    /// RawNIND's network (needs the raw-denoise and ai-runtime components).
    #[value(name = "rawnind")]
    RawNind,
    /// LightCraft's block matching: no download, on the processor.
    Builtin,
}

/// How a develop is denoised.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Denoise {
    pub method: Method,
    /// 0…1: how much of the clean picture is mixed into the photo as shot.
    pub amount: f32,
    /// 0…1: how far fine detail (hair, lashes, cloth) is strengthened once the noise is out ([`detail`]).
    pub detail: f32,
}

/// RawNIND and the AI runtime are installed.
pub fn available() -> bool {
    crate::components::installed(COMPONENT).is_some() && model().is_file() && crate::ml::runtime_path().is_file()
}

fn model() -> PathBuf {
    crate::components::dir(COMPONENT).join(FILE)
}

/// `m` denoised: linear RGB the size of its crop, white balanced. Only a Bayer mosaic can be.
pub fn clean(m: &Mosaic, d: Denoise) -> Result<Mosaic> {
    if m.rgb {
        bail!("this raw is stored demosaiced (Sony's M and S sizes), so there is no sensor pattern to denoise");
    }
    let cell = [m.cfa[0][0], m.cfa[0][1], m.cfa[1][0], m.cfa[1][1]];
    let layout = Layout::from_cell(cell).ok_or_else(|| anyhow!("only Bayer sensors can be denoised"))?;
    let (w, h) = (m.w, m.h);
    let mut mosaic = vec![0f32; w * h];
    mosaic.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        for (x, v) in row.iter_mut().enumerate() {
            let black = m.black[y & 1][x & 1];
            *v = (m.data[(m.oy + y) * m.stride + m.ox + x] as f32 - black) / (m.white - black).max(1.0);
        }
    });
    let params = |tile, overlap, gain, protect_saturated, parallel| run::Params {
        tile,
        overlap,
        gain,
        clip: Some(1.0),
        protect_saturated,
        parallel,
    };
    let go = |runner: &dyn run::TileRunner, p: run::Params| {
        run::denoise_bayer(&mosaic, w, h, layout, runner, &p, &run::Control::default()).map_err(|e| anyhow!("{e}"))
    };
    let clean = match d.method {
        Method::Builtin => {
            let runner = builtin::Builtin::with_noise(builtin::estimate_noise(&mosaic, w, h));
            let c = builtin::manifest();
            go(&runner, params(c.tile as usize, c.overlap as usize, c.gain, false, 4))?
        }
        Method::RawNind => {
            if !available() {
                bail!("RawNIND isn't installed: emba components --install --only {COMPONENT}");
            }
            // One photo at a time: two of these on the graphics card together don't fit it.
            static ONE: Mutex<()> = Mutex::new(());
            let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
            let net = |gpu: bool| -> Result<_> {
                let t = std::time::Instant::now();
                let s = load(gpu)?;
                tracing::debug!("RawNIND loaded in {} ms", t.elapsed().as_millis());
                go(&Net(Mutex::new(s)), params(TILE, OVERLAP, GAIN, true, 1))
            };
            match net(true) {
                Ok(c) => c,
                Err(why) => {
                    tracing::warn!("RawNIND failed on the GPU, using the CPU ({why:#})");
                    net(false)?
                }
            }
        }
    };
    let mut out = blend(m, &clean.data, d.amount.clamp(0.0, 1.0));
    if d.detail > 0.0 {
        detail(&mut out, d.detail.min(1.0));
    }
    Ok(out)
}

/// The clean picture (camera RGB before white balance) with some of the photo's own grain left in,
/// brightness only (its colour is noise, not detail), as a demosaiced, white-balanced [`Mosaic`].
fn blend(m: &Mosaic, clean: &[[f32; 3]], amount: f32) -> Mosaic {
    let (w, h) = (m.w, m.h);
    let plain = (amount < 1.0).then(|| Developer::new(m, Mode::Full, 0).rows(0, h as u32));
    let mut data = vec![0u16; w * h * 3];
    data.par_chunks_mut(3).enumerate().for_each(|(i, out)| {
        let v = [0, 1, 2].map(|c| (clean[i][c] * m.wb[c]).clamp(0.0, 1.0));
        // One factor for the three colours: grain added to each alike would wash out a deep red or blue.
        let k = plain.as_ref().map_or(1.0, |p| {
            let y = luma(&v).max(1e-4);
            (1.0 + (luma(&p[i * 3..i * 3 + 3]) - y) * (1.0 - amount) / y).clamp(0.5, 2.0)
        });
        for (o, v) in out.iter_mut().zip(v) {
            *o = ((v * k).clamp(0.0, 1.0) * 65535.0).round() as u16;
        }
    });
    Mosaic { data, stride: w, ox: 0, oy: 0, w, h, black: [[0.0; 2]; 2], white: 65535.0, cfa: m.cfa, wb: [1.0; 3], rgb: true }
}

fn luma(p: &[f32]) -> f32 {
    0.25 * p[0] + 0.5 * p[1] + 0.25 * p[2]
}

/// Gaussians the picture is split between into bands of detail, px, and how far each band (finest
/// first) is strengthened at full: measured beside Lightroom's detail on the same raws, whose
/// strength is about 1.2, 1.8 and 2.4 times a clean develop's at 0.07, 0.12 and 0.17 cycles a pixel.
const BANDS: [f32; 3] = [0.7, 1.5, 3.0];
const LIFT: [f32; 3] = [3.5, 1.1, 0.2];
/// Contrast around a pixel (of the square root of its light) under which it's smooth skin or
/// backdrop and is left alone, and from which it's detail.
const SMOOTH: f32 = 0.004;
const EDGE: f32 = 0.016;
/// The most a pixel's square-rooted light moves: keeps hard edges from growing halos.
const MOST: f32 = 0.05;

/// Fine detail strengthened where there is some: one factor on all three colours, so hue stays, and
/// nothing on smooth skin (an owner's rule since ADR 0023: no "crunchy" skin).
fn detail(m: &mut Mosaic, amount: f32) {
    let (w, h) = (m.w, m.h);
    let l: Vec<f32> = m.data.par_chunks(3).map(|p| luma(&[p[0] as f32, p[1] as f32, p[2] as f32]).max(0.0).sqrt() / 256.0).collect();
    let mut bands: Vec<Vec<f32>> = Vec::with_capacity(3);
    let mut above = l.clone();
    for s in BANDS {
        let g = gaussian(&above, w, h, s);
        bands.push(above.par_iter().zip(&g).map(|(a, b)| a - b).collect());
        above = g;
    }
    let busy: Vec<f32> = bands[1].par_iter().zip(&bands[2]).map(|(a, b)| a.abs() + b.abs()).collect();
    let busy = gaussian(&busy, w, h, 2.0);
    m.data.par_chunks_mut(3).enumerate().for_each(|(i, p)| {
        let t = ((busy[i] - SMOOTH) / (EDGE - SMOOTH)).clamp(0.0, 1.0);
        let more = amount * t * t * (3.0 - 2.0 * t) * (0..3).map(|b| LIFT[b] * bands[b][i]).sum::<f32>();
        if more == 0.0 || l[i] < 1e-3 {
            return;
        }
        let k = ((l[i] + MOST * (more / MOST).tanh()).max(0.0) / l[i]).powi(2).clamp(0.25, 4.0);
        // The brightest colour isn't pushed past white, or it would change hue.
        let top = p.iter().copied().max().unwrap_or(0).max(1) as f32;
        let k = k.min((65535.0 / top).max(1.0));
        p.iter_mut().for_each(|v| *v = (*v as f32 * k).round().min(65535.0) as u16);
    });
}

/// A Gaussian blur of a plane, edges held.
fn gaussian(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    let r = (sigma * 3.0).ceil() as usize;
    let k: Vec<f32> = (0..=2 * r).map(|i| (-0.5 * ((i as f32 - r as f32) / sigma).powi(2)).exp()).collect();
    let sum: f32 = k.iter().sum();
    let mut across = vec![0f32; w * h];
    across.par_chunks_mut(w).zip(src.par_chunks(w)).for_each(|(out, row)| {
        for (x, o) in out.iter_mut().enumerate() {
            *o = k.iter().enumerate().map(|(i, k)| k * row[(x + i).saturating_sub(r).min(w - 1)]).sum::<f32>() / sum;
        }
    });
    let mut out = vec![0f32; w * h];
    out.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        for (i, k) in k.iter().enumerate() {
            let from = (y + i).saturating_sub(r).min(h - 1) * w;
            row.iter_mut().zip(&across[from..from + w]).for_each(|(o, v)| *o += v * k / sum);
        }
    });
    out
}

struct Net(Mutex<Session>);

impl run::TileRunner for Net {
    fn run(&self, input: &[f32]) -> Result<Vec<f32>, run::Error> {
        let bad = |e: String| run::Error::Runtime(e);
        let mut s = self.0.lock().unwrap_or_else(|p| p.into_inner());
        let t = ort::value::TensorRef::from_array_view(([1usize, 4, TILE, TILE], input)).map_err(|e| bad(e.to_string()))?;
        let out = s.run(ort::inputs![t]).map_err(|e| bad(e.to_string()))?;
        let v = out[0].try_extract_tensor::<f32>().map_err(|e| bad(e.to_string()))?.1;
        Ok(v.to_vec())
    }
}

fn load(gpu: bool) -> Result<Session> {
    let e = |x: &dyn std::fmt::Display| anyhow!("{x}");
    let eps = if gpu && std::env::var("EMBA_EP").as_deref() != Ok("cpu") { crate::ml::gpu_providers_lean().1 } else { vec![] };
    // (On the graphics card they'd only wait, and keep a core busy each.)
    let on_card = !eps.is_empty();
    let threads = if on_card { 1 } else { std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1)) };
    let p = model();
    Session::builder(crate::ml::init_runtime()?)
        .map_err(|x| e(&x))?
        .with_execution_providers(eps)
        .map_err(|x| e(&x))?
        .with_intra_threads(threads)
        .map_err(|x| e(&x))?
        .with_intra_op_spinning(!on_card)
        .map_err(|x| e(&x))?
        .commit_from_file(&p)
        .map_err(|x| e(&x))
        .with_context(|| format!("loading {}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat grey RGGB frame with a brighter right half and known noise, white balance 2, 1, 1.5.
    fn noisy(cfa: [[u8; 2]; 2]) -> Mosaic {
        let (w, h) = (320, 256);
        let wb = [2.0, 1.0, 1.5];
        let mut seed = 7u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as f32 / 65535.0 - 0.5
        };
        let data = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let level = if x < w / 2 { 0.2 } else { 0.4 };
                let noise: f32 = (0..6).map(|_| rnd()).sum::<f32>() * 0.03;
                (512.0 + 15360.0 * (level / wb[cfa[y & 1][x & 1] as usize] + noise)).clamp(0.0, 16383.0) as u16
            })
            .collect();
        Mosaic { data, stride: w, ox: 0, oy: 0, w, h, black: [[512.0; 2]; 2], white: 15872.0, cfa, wb, rgb: false }
    }

    /// Mean and deviation of a channel over a flat patch, 0…1.
    fn patch(m: &Mosaic, x0: usize, c: usize) -> (f32, f32) {
        let v: Vec<f32> = (60..200)
            .flat_map(|y| (x0..x0 + 80).map(move |x| (y, x)))
            .map(|(y, x)| m.data[(y * m.stride + x) * 3 + c] as f32 / 65535.0)
            .collect();
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        (mean, (v.iter().map(|a| (a - mean).powi(2)).sum::<f32>() / v.len() as f32).sqrt())
    }

    #[test]
    fn noise_goes_and_level_and_colour_stay_for_every_bayer_pattern() {
        for cfa in [[[0, 1], [1, 2]], [[1, 0], [2, 1]], [[1, 2], [0, 1]], [[2, 1], [1, 0]]] {
            let m = noisy(cfa);
            let shot = Developer::new(&m, Mode::Full, 0).rows(0, m.h as u32);
            let data = shot.iter().map(|v| (v * 65535.0) as u16).collect();
            let before = Mosaic { data, stride: m.w, rgb: true, ..noisy(cfa) };
            let after = clean(&m, Denoise { method: Method::Builtin, amount: 1.0, detail: 0.0 }).expect("denoised");
            assert!(after.rgb && (after.w, after.h) == (m.w, m.h));
            for c in 0..3 {
                for (x0, level) in [(30, 0.2), (210, 0.4)] {
                    let ((_, was), (mean, now)) = (patch(&before, x0, c), patch(&after, x0, c));
                    assert!((mean - level).abs() < 0.01, "{cfa:?} channel {c}: {mean} for {level}");
                    assert!(now < was * 0.4, "{cfa:?} channel {c}: noise {was} → {now}");
                }
            }
        }
    }

    #[test]
    fn half_the_amount_is_half_way() {
        let m = noisy([[0, 1], [1, 2]]);
        // A clean picture of neutral grey at 0.3, where the photo is about 0.2.
        let grey: Vec<[f32; 3]> = vec![m.wb.map(|w| 0.3 / w); m.w * m.h];
        let (none, half) = (blend(&m, &grey, 0.0), blend(&m, &grey, 0.5));
        let level = |m: &Mosaic| {
            let p: Vec<f32> = m.data[30_000..30_003].iter().map(|v| *v as f32).collect();
            luma(&p)
        };
        assert!((level(&half) - (level(&none) + 0.3 * 65535.0) / 2.0).abs() < 2.0);
        let (a, b) = (&half.data[30_000], &half.data[30_001]);
        assert_eq!(a, b, "the grain left in has no colour");
        // On a deep red the grain changes how light it is, not how red.
        let red = blend(&m, &vec![[0.2, 0.01, 0.01]; m.w * m.h], 0.7);
        assert!(red.data.as_chunks::<3>().0.iter().all(|p| (p[1] as f32 / p[0] as f32 - 0.025).abs() < 0.001));
    }

    #[test]
    fn detail_strengthens_edges_and_leaves_smooth_skin_and_hue_alone() {
        let (w, h) = (128, 64);
        // Left: a slope with faint texture, as skin. Right: fine lines, as hair.
        let light = |x: usize, y: usize| match x < w / 2 {
            true => 0.30 + 0.0005 * y as f32 + if (x + y).is_multiple_of(5) { 0.002 } else { 0.0 },
            false => {
                if x % 6 < 3 {
                    0.12
                } else {
                    0.25
                }
            }
        };
        let data: Vec<u16> = (0..w * h).flat_map(|i| [1.0, 0.7, 0.5].map(|c| (light(i % w, i / w) * c * 65535.0) as u16)).collect();
        let was =
            Mosaic { data, stride: w, w, h, rgb: true, wb: [1.0; 3], black: [[0.0; 2]; 2], white: 65535.0, ..noisy([[0, 1], [1, 2]]) };
        let mut now = Mosaic { data: was.data.clone(), ..noisy([[0, 1], [1, 2]]) };
        (now.stride, now.w, now.h, now.rgb) = (w, w, h, true);
        detail(&mut now, 1.0);
        let at = |m: &Mosaic, x: usize, c: usize| m.data[(32 * w + x) * 3 + c] as f32;
        assert!((10..50).all(|x| at(&was, x, 0) == at(&now, x, 0)), "skin moved");
        let span = |m: &Mosaic| (90..114).map(|x| at(m, x, 0)).fold((f32::MAX, 0f32), |(a, b), v| (a.min(v), b.max(v)));
        let ((a, b), (c, d)) = (span(&was), span(&now));
        assert!(d - c > (b - a) * 1.2, "lines weren't strengthened: {} → {}", b - a, d - c);
        assert!((90..114).all(|x| (at(&now, x, 2) / at(&now, x, 0) - 0.5).abs() < 0.001), "hue moved");
    }

    #[test]
    fn a_demosaiced_raw_is_refused() {
        let m = Mosaic { rgb: true, ..noisy([[0, 1], [1, 2]]) };
        assert!(clean(&m, Denoise { method: Method::Builtin, amount: 1.0, detail: 0.0 }).is_err());
    }
}
