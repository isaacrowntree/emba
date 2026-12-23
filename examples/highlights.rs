//! How a raw develop renders the brightest lights against the camera's picture (the sun, its
//! glare): `cargo run --release --example highlights -- [--detail] <raw>…`.
//!
//! Per raw, at 1024 px with both pictures softened: how much of the frame Emba draws at white where
//! the camera doesn't (`burnt`), and how much of it has an edge the camera's picture doesn't
//! (`edges`, the brightest areas only). `--detail` also prints, per band of the camera match's
//! scene-linear value, the camera's colour and each step of the match (curve, cube, shoulder).

#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a check run by hand: a panic is its error report")]

use emba::rawdev::{self, Route, demosaic, fit, sensor};
use std::path::Path;

fn shrink(src: &[f32], w: usize, h: usize, nw: usize, nh: usize) -> Vec<f32> {
    rawdev::area_resize(src, w, h, nw, nh)
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let detail = args.first().is_some_and(|a| a == "--detail");
    if detail {
        args.remove(0);
    }
    let cache = tempfile::tempdir().unwrap();
    // SAFETY: set before any thread starts.
    unsafe { std::env::set_var("EMBA_RAWDEV_CACHE", cache.path()) };
    for f in &args {
        let p = Path::new(f);
        let name = p.file_stem().unwrap().to_string_lossy();
        let Some(d) = rawdev::develop_with(p, 2048, Some(Route::CraftRaw)) else {
            println!("{name}: not developed");
            continue;
        };
        let (cam, _) = emba::preview::decode_unoriented(p, 2048, 2048).unwrap();
        let (w, h) = (1024usize, (1024 * d.image.height() / d.image.width()) as usize);
        let to = |i: &image::RgbImage| {
            let v: Vec<f32> = i.as_raw().iter().map(|&v| v as f32 / 255.0).collect();
            shrink(&v, i.width() as usize, i.height() as usize, w, h)
        };
        let (a, b) = (to(&cam), to(&d.image));
        let luma = |v: &[f32]| v.as_chunks::<3>().0.iter().map(|p| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]).collect::<Vec<f32>>();
        let (la, lb) = (luma(&a), luma(&b));
        let (mut burnt, mut edges, mut worst) = (0usize, 0usize, 0f32);
        for y in 2..h - 2 {
            for x in 2..w - 2 {
                let i = y * w + x;
                burnt += usize::from(lb[i] >= 0.97 && la[i] < 0.955);
                let g = |l: &[f32]| (l[i + 2] - l[i - 2]).hypot(l[i + 2 * w] - l[i - 2 * w]);
                if la[i] > 0.8 && lb[i] > 0.8 {
                    let over = g(&lb) - g(&la);
                    edges += usize::from(over > 0.02);
                    worst = worst.max(over);
                }
            }
        }
        let n = (w * h) as f32;
        println!(
            "{name}: burnt {:.3}%  edges {:.3}%  worst {worst:.3}  knee {:.4} white {:.4} at-knee {:.3} dE {:.2}",
            burnt as f32 / n * 100.0,
            edges as f32 / n * 100.0,
            d.model.knee,
            d.model.white,
            d.model.curve(d.model.knee),
            d.model.fit_de
        );
        if !detail {
            continue;
        }
        let m = sensor::read(p).unwrap();
        let q = demosaic::Developer::new(&m, demosaic::Mode::Quads, 0);
        let lin = shrink(&q.rows(0, q.height), q.width as usize, q.height as usize, w, h);
        let mm = d.model.m;
        // (count, raw, camera, curve, out)
        let mut bins = vec![(0usize, [0f64; 3], [0f64; 3], [0f64; 3], [0f64; 3]); 40];
        for (i, s) in lin.as_chunks::<3>().0.iter().enumerate() {
            let x = [0, 1, 2].map(|c| mm[c][0] * s[0] + mm[c][1] * s[1] + mm[c][2] * s[2]);
            let mx = x[0].max(x[1]).max(x[2]);
            if mx < 0.2 {
                continue;
            }
            let k = (((mx / 0.2).log2() / 0.1) as usize).min(39);
            let out = d.model.apply_raw(*s, fit::raw_range(*s));
            let e = &mut bins[k];
            e.0 += 1;
            for c in 0..3 {
                e.1[c] += s[c] as f64;
                e.2[c] += a[i * 3 + c] as f64;
                e.3[c] += d.model.curve(x[c]) as f64;
                e.4[c] += out[c] as f64;
            }
        }
        for (k, e) in bins.iter().enumerate().filter(|e| e.1.0 > 20) {
            let v = |s: [f64; 3], u: f64| s.map(|v| format!("{:6.3}", v / e.0 as f64 * u)).join(" ");
            println!(
                "  x {:.3} n {:6}  raw {}  camera {}  curve {}  out {}",
                0.2 * 2f32.powf(k as f32 * 0.1),
                e.0,
                v(e.1, 1.0),
                v(e.2, 1.0),
                v(e.3, 1.0),
                v(e.4, 1.0)
            );
        }
    }
}
