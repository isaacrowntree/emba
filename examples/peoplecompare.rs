//! This machine's person masks beside another's, for the same pictures (ADR 0033): run on the pack a
//! Mac made (`<photo>-input.png`, the picture the models saw, and `<photo>-mask.png`, its answer).
//! Read only but for the masks, sheets and labels it writes to `<out dir>`.
//!
//! `cargo run --release --example peoplecompare -- <folder of pairs> <out dir>`
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a check run by hand: a panic is its error report")]

use emba::develop::people;
use emba::masks::{Concept, mask};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    let (dir, out) = (&args[0], &args[1]);
    std::fs::create_dir_all(out).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|f| f.unwrap().file_name().to_string_lossy().strip_suffix("-input.png").map(String::from))
        .collect();
    names.sort();
    let (mut all, mut lifts) = (vec![], vec![]);
    for n in names {
        let img = image::open(dir.join(format!("{n}-input.png"))).unwrap().to_rgb8();
        let want = image::open(dir.join(format!("{n}-mask.png"))).unwrap().to_luma8();
        let t = Instant::now();
        let found = mask(&img, Concept::Person, None);
        let ms = t.elapsed().as_millis();
        let source = found.as_ref().map_or("no one", |f| f.source);
        let got = found.as_ref().map_or_else(|| image::GrayImage::new(img.width(), img.height()), |f| f.mask.clone());
        assert_eq!(got.dimensions(), want.dimensions());
        let (mut both, mut either, mut extra, mut missing) = (0u32, 0u32, 0u32, 0u32);
        let sheet = image::RgbImage::from_fn(img.width(), img.height(), |x, y| {
            let (g, w) = (got.get_pixel(x, y)[0] > 127, want.get_pixel(x, y)[0] > 127);
            both += u32::from(g && w);
            either += u32::from(g || w);
            extra += u32::from(g && !w);
            missing += u32::from(w && !g);
            // Red: only here; blue: only there; plain: both; dimmed: neither.
            let p = img.get_pixel(x, y).0.map(u32::from);
            image::Rgb(
                match (g, w) {
                    (true, true) => p,
                    (true, false) => [(p[0] + 510) / 3, p[1] / 3, p[2] / 3],
                    (false, true) => [p[0] / 3, p[1] / 3, (p[2] + 510) / 3],
                    _ => p.map(|v| v / 3),
                }
                .map(|v| v as u8),
            )
        });
        let iou = both as f32 / either.max(1) as f32;
        let share = |v: u32| v as f32 / either.max(1) as f32;
        let lift = lifted(dir, out, &n, &img, &got);
        lifts.extend(lift);
        println!(
            "{iou:.3}  lift {:.3}  {n}  extra {:.3} missing {:.3}  {ms} ms  {source}",
            lift.unwrap_or(f32::NAN),
            share(extra),
            share(missing)
        );
        got.save(out.join(format!("{n}-mask.png"))).unwrap();
        sheet.save(out.join(format!("{n}-sheet.png"))).unwrap();
        all.push(iou);
    }
    for (what, mut v) in [("outlines", all), ("who is lifted", lifts)] {
        v.sort_by(f32::total_cmp);
        if v.is_empty() {
            continue;
        }
        let at = |q: f32| v[((v.len() - 1) as f32 * q) as usize];
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        println!(
            "{what}: {} pictures, overlap mean {mean:.3}, median {:.3}, tenth lowest {:.3}, lowest {:.3}",
            v.len(),
            at(0.5),
            at(0.1),
            v[0]
        );
    }
}

/// How much of the people the edit lifts there (`<photo>-people.json`, labels in
/// `<photo>-labels-raw.png`) is lifted here, by the same roles; None without them.
fn lifted(dir: &Path, out: &Path, n: &str, img: &image::RgbImage, mask: &image::GrayImage) -> Option<f32> {
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join(format!("{n}-people.json"))).ok()?).unwrap();
    let theirs = image::open(dir.join(format!("{n}-labels-raw.png"))).ok()?.to_luma8();
    let their: Vec<u8> = serde_json::from_value(j["lifted"].clone()).unwrap();
    let roles: Vec<people::PersonRole> = serde_json::from_value(j["roles"].clone()).unwrap();
    let bodies = emba::masks::onnx::bodies(img).ok()?;
    let seg = image::imageops::resize(mask, theirs.width(), theirs.height(), image::imageops::FilterType::Triangle);
    let l = people::layout_by(&seg, None, &people::bodies_of(&bodies, img), emba::masks::people(img).as_deref());
    let mine = l.lifted(&roles);
    // Each person's label and whether they are lifted (green), to look at beside the other's.
    let who = image::RgbImage::from_fn(l.w, l.h, |x, y| {
        let v = l.labels[(y * l.w + x) as usize];
        image::Rgb([v, if v != 0 && mine.contains(&v) { 255 } else { 0 }, 0])
    });
    who.save(out.join(format!("{n}-who.png"))).unwrap();
    let (mut both, mut either) = (0u32, 0u32);
    for (&m, t) in l.labels.iter().zip(theirs.pixels()) {
        let (m, t) = (m != 0 && mine.contains(&m), t[0] != 0 && their.contains(&t[0]));
        both += u32::from(m && t);
        either += u32::from(m || t);
    }
    Some(both as f32 / either.max(1) as f32)
}
