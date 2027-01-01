//! The studio finish ([`super::glossy`]) as part of a photo's edit, and its pictures kept on disk: one takes
//! some seconds on the graphics card, too long to wait for at every look at a photo.
//!
//! Kept at `<cache>/emba/rawdev/studio`, by the photo's content, the finish's version and the skin it was given:
//! a picture [`LONG`] on its long side (PNG: it's edited further), upright, and what was measured beside it. An
//! export always develops anew, at full size.

use super::{How, glossy};
use anyhow::{Context, Result};
use image::RgbImage;
use std::path::{Path, PathBuf};

/// Bump when the finish comes out different, so kept pictures are made again.
pub const VERSION: u32 = 3;
/// Long edge of a kept picture: a 2560 px view of a crop that keeps three quarters is still sharp.
pub const LONG: u32 = 3504;
/// The folder's size, past which the pictures longest unused go (`EMBA_STUDIO_MB` overrides; 0 keeps none).
const CAP_MB: u64 = 6144;

/// An edit's studio finish.
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Serialize, serde::Deserialize, specta::Type, schemars::JsonSchema)]
#[serde(default)]
pub struct Studio {
    /// The person's own skin, measured on well lit photos of them; None: as this photo has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub skin: Option<glossy::Skin>,
}

impl Studio {
    pub fn how(self) -> How {
        How::studio(self.skin)
    }

    /// With numbers a skin can have (an edit may come from anywhere).
    pub fn sanitize(self) -> Studio {
        let fine = |s: &glossy::Skin| s.light.is_finite() && s.strength.is_finite() && s.hue.is_finite();
        let held = |s: glossy::Skin| glossy::Skin {
            light: s.light.clamp(10.0, 95.0),
            strength: s.strength.clamp(2.0, 80.0),
            hue: s.hue.clamp(0.0, 110.0),
        };
        Studio { skin: self.skin.filter(fine).map(held) }
    }

    /// In an address (`&st=`): `own`, or the skin's three numbers.
    pub fn query(self) -> String {
        self.skin.map_or("own".into(), |s| format!("{},{},{}", s.light, s.strength, s.hue))
    }

    pub fn parse(s: &str) -> Option<Studio> {
        if s == "own" {
            return Some(Studio::default());
        }
        let v: Vec<f32> = s.split(',').map(|v| v.parse().ok()).collect::<Option<_>>()?;
        let [light, strength, hue] = v[..] else { return None };
        Some(Studio { skin: Some(glossy::Skin { light, strength, hue }) }.sanitize())
    }
}

fn dir() -> PathBuf {
    super::cache_root().join("studio")
}

fn file(path: &Path, studio: Studio) -> Option<PathBuf> {
    let photo = crate::thumbs::content_key(path, std::fs::metadata(path).ok()?.len())?;
    let of = format!("{VERSION}|{}|{photo}|{}", super::VERSION, studio.query());
    Some(dir().join(format!("{}.png", &blake3::hash(of.as_bytes()).to_hex()[..32])))
}

/// The kept picture, upright, when there is one.
pub fn kept(path: &Path, studio: Studio) -> Option<RgbImage> {
    let f = file(path, studio)?;
    let img = image::load_from_memory(&std::fs::read(&f).ok()?).ok()?.into_rgb8();
    if let Ok(h) = std::fs::File::options().append(true).open(&f) {
        let _ = h.set_modified(std::time::SystemTime::now()); // used: kept longest
    }
    Some(img)
}

/// Whether [`kept`] has it, without reading it.
pub fn is_kept(path: &Path, studio: Studio) -> bool {
    file(path, studio).is_some_and(|f| f.is_file())
}

/// What the finish measured, from when the picture was made.
pub fn report(path: &Path, studio: Studio) -> Option<glossy::Report> {
    let f = file(path, studio)?;
    f.is_file().then(|| std::fs::read(f.with_extension("json")).ok()).flatten().and_then(|b| serde_json::from_slice(&b).ok())
}

/// The picture to look at, upright and [`LONG`] at the most: the kept one, or made now and kept.
pub fn picture(path: &Path, studio: Studio) -> Result<RgbImage> {
    if let Some(img) = kept(path, studio) {
        return Ok(img);
    }
    // One at a time here (the window asks for the next photos too): two fill the graphics card.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(img) = kept(path, studio) {
        return Ok(img);
    }
    Ok(make(path, studio)?.0)
}

/// The picture made now, and kept; with what was measured.
pub fn make(path: &Path, studio: Studio) -> Result<(RgbImage, glossy::Report)> {
    // At full size first, as an export is, so what is looked at is what is exported.
    let (img, report) = super::develop_as(path, crate::develop::FULL, studio.how())?;
    let report = report.context("no finish was made")?;
    let orientation = crate::media::read_meta(path).map(|m| m.orientation).unwrap_or(1);
    Ok((crate::preview::orient(crate::preview::fit(img, LONG), orientation), report))
}

/// Keeps the picture to look at from a finish made at full size (`img` as the camera stores it, unturned).
pub(super) fn keep_made(path: &Path, studio: Studio, img: &RgbImage, report: &glossy::Report) {
    let Some(f) = file(path, studio.sanitize()) else { return };
    if f.is_file() && f.with_extension("json").is_file() {
        return;
    }
    let orientation = crate::media::read_meta(path).map(|m| m.orientation).unwrap_or(1);
    keep(&f, &crate::preview::orient(crate::preview::fit(img.clone(), LONG), orientation), report);
}

fn keep(f: &Path, img: &RgbImage, report: &glossy::Report) {
    let cap = std::env::var("EMBA_STUDIO_MB").ok().and_then(|v| v.parse().ok()).unwrap_or(CAP_MB) << 20;
    if cap == 0 {
        return;
    }
    let write = |to: &Path, bytes: &[u8]| {
        let part = to.with_extension(format!("part{}", std::process::id()));
        let done = std::fs::create_dir_all(dir()).and_then(|_| std::fs::write(&part, bytes)).and_then(|_| std::fs::rename(&part, to));
        if let Err(e) = done {
            let _ = std::fs::remove_file(&part);
            tracing::warn!("studio finish not kept: {e}");
        }
    };
    if let (Some(png), Ok(json)) = (crate::preview::encode_png(img), serde_json::to_vec(report)) {
        write(&f.with_extension("json"), &json);
        write(f, &png);
        trim(&dir(), cap);
    }
}

/// The pictures longest unused go until the folder holds `cap` bytes.
fn trim(dir: &Path, cap: u64) {
    let Ok(all) = std::fs::read_dir(dir) else { return };
    let mut all: Vec<_> = all
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
        .filter_map(|e| e.metadata().ok().map(|m| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), e.path())))
        .collect();
    let mut total: u64 = all.iter().map(|f| f.1).sum();
    all.sort();
    for (_, len, f) in all {
        if total <= cap {
            break;
        }
        if std::fs::remove_file(&f).is_ok() {
            let _ = std::fs::remove_file(f.with_extension("json"));
            total -= len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skin_goes_through_an_address_and_back() {
        let s = Studio { skin: Some(glossy::Skin { light: 61.37, strength: 30.25, hue: 52.125 }) };
        assert_eq!(Studio::parse(&s.query()), Some(s));
        assert_eq!(Studio::parse("own"), Some(Studio::default()));
        assert_eq!(Studio::parse("1,2"), None);
        assert_eq!(Studio::parse("NaN,2,3"), Some(Studio::default()));
    }

    #[test]
    fn the_longest_unused_go_first() {
        let t = tempfile::tempdir().unwrap();
        for (i, n) in ["a", "b", "c"].iter().enumerate() {
            let p = t.path().join(format!("{n}.png"));
            std::fs::write(&p, [0u8; 100]).unwrap();
            std::fs::write(p.with_extension("json"), "{}").unwrap();
            let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000 * (3 - i as u64));
            std::fs::File::options().append(true).open(&p).unwrap().set_modified(when).unwrap();
        }
        trim(t.path(), 200);
        assert!(!t.path().join("c.png").exists() && !t.path().join("c.json").exists());
        assert!(t.path().join("a.png").exists() && t.path().join("b.png").exists());
    }
}
