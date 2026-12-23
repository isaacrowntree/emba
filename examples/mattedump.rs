//! Stream MATTEEDGE: a photo's person matte, its people's labels and the matte an edit lifts, as
//! pictures in the upright photo (debugging the lift; read only), with what they were made from: the
//! picture the models saw (`-input`), the people mask they gave (`-mask`), the labels as numbers
//! (`-labels-raw`) and the people and roles (`-people.json`), to compare another platform's with.
//!
//! `cargo run --release --example mattedump -- <out dir> <photo>…`
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a check run by hand: a panic is its error report")]

use emba::develop::grade::SubjectShape;
use emba::develop::{matte, people};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&out).unwrap();
    for f in &args[2..] {
        let f = emba::develop::edit_key(Path::new(f));
        let name = f.file_stem().unwrap().to_string_lossy().to_string();
        let Some(m) = matte::for_photo(&f) else { continue };
        let edit = emba::develop::history_of(&f)
            .into_iter()
            .rev()
            .find(|s| s.edit.mask.as_ref().is_some_and(|m| m.subject == SubjectShape::People))
            .map(|s| s.edit)
            .unwrap_or_else(|| emba::develop::effective_edit(&f));
        let roles = edit.mask.as_ref().map(|m| m.people.clone()).unwrap_or_default();
        let sel = matte::for_edit(&f, &roles).unwrap();
        let pic = |data: &[u8], dark: &[u8]| {
            image::RgbImage::from_fn(m.w, m.h, |x, y| {
                let i = (y * m.w + x) as usize;
                image::Rgb([data[i], dark[i] / 3, sel.bright.get(i).copied().unwrap_or(0)])
            })
        };
        if let Some(d) = emba::develop::decode_base(&f, 1024, emba::develop::Base::Camera) {
            let img = emba::develop::autoface::lift(&emba::preview::orient(d.image, d.orientation));
            img.save(out.join(format!("{name}-input.png"))).unwrap();
            if let Some(g) = emba::masks::mask(&img, emba::masks::Concept::Person, Some(&f)) {
                assert!(!g.provisional, "{name}: a stand-in mask");
                g.mask.save(out.join(format!("{name}-mask.png"))).unwrap();
            }
        }
        pic(&m.data, &m.dark).save(out.join(format!("{name}-matte.png"))).unwrap();
        if let Some(g) = &m.guide {
            g.save(out.join(format!("{name}-guide.png"))).unwrap();
        }
        pic(&sel.data, &sel.dark).save(out.join(format!("{name}-selected.png"))).unwrap();
        if let Some(l) = people::for_photo(&f) {
            image::GrayImage::from_raw(l.w, l.h, l.labels.clone()).unwrap().save(out.join(format!("{name}-labels-raw.png"))).unwrap();
            let facts = serde_json::json!({ "photo": f.file_name().unwrap().to_string_lossy(), "people": l.people, "roles": roles, "lifted": l.lifted(&roles) });
            std::fs::write(out.join(format!("{name}-people.json")), serde_json::to_vec_pretty(&facts).unwrap()).unwrap();
            let pal = [
                [0u8, 0, 0],
                [230, 25, 75],
                [60, 180, 75],
                [255, 225, 25],
                [0, 130, 200],
                [245, 130, 48],
                [145, 30, 180],
                [70, 240, 240],
                [240, 50, 230],
                [210, 245, 60],
            ];
            let lab = image::RgbImage::from_fn(l.w, l.h, |x, y| image::Rgb(pal[l.labels[(y * l.w + x) as usize] as usize % pal.len()]));
            lab.save(out.join(format!("{name}-labels.png"))).unwrap();
            let lifted = l.lifted(&roles);
            for p in &l.people {
                let code = sel.bright(p.at[0], p.at[1]);
                let p95 = if code > 0.0 { (code * 8.0 - 8.0).exp2() } else { 0.0 };
                let ev = edit.mask.as_ref().map_or(0.0, |m| m.ev);
                let fall = ev * matte::ease(sel.dark(p.at[0], p.at[1]));
                let dim = matte::tame(code, ev, edit.exposure, emba::develop::process(edit.process).knee);
                println!(
                    "{name}: label {} at ({:.2},{:.2}) head {:.3} area {:.3} lifted {} p95 {:.3} lift {:.2} EV over the falloff ({:.2} EV there), darkened {:.2} EV for brightness limbs {:?} hands {:?}",
                    p.label,
                    p.at[0],
                    p.at[1],
                    p.head,
                    p.area,
                    lifted.contains(&p.label),
                    p95,
                    fall - dim,
                    fall,
                    dim,
                    p.limbs
                        .iter()
                        .map(|(a, b, r)| format!("({:.2},{:.2})-({:.2},{:.2}) r{:.3}", a[0], a[1], b[0], b[1], r))
                        .collect::<Vec<_>>(),
                    p.hands.iter().map(|h| format!("({:.2},{:.2})", h[0], h[1])).collect::<Vec<_>>()
                );
            }
        }
        println!("{name}: roles {roles:?}");
    }
}
