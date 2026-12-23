//! Taking this computer's setup along when a library moves to another one (`emba setup`).
//!
//! What belongs to photos is in the library's `.emba` and moves with its folder. What Emba keeps
//! beside its settings (which gallery photo each photo became, your watermarks, looks and lens
//! profiles, your preferences) doesn't, and some of it names files by this computer's paths. A
//! setup file carries it in a form another computer can use: photos by library id and path inside
//! the library, pictures by their bytes. By default it's written into the library itself
//! (`.emba/setup.json`), so copying the folder is enough.
//!
//! Sync sends the same setup, with each library's own collections, clocks and import history
//! ([`library`]), to the main library once its photos are there ([`fill_in`]).
//!
//! Never carried: passwords, sign-ins and pairings, folders and drives, and answers given for one
//! computer. [`MOVES`] and [`STAYS`] name every setting; a test fails on one in neither.

use crate::config::Settings;
use crate::develop::export::watermark::{self, SavedWatermark};
use crate::library::STATE_DIR;
use crate::publish::records::{self, Record};
use crate::relpath::RelPath;
use anyhow::{Context, Result, bail};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

pub mod library;

const FILE: &str = "setup.json";
const VERSION: u32 = 1;

/// Settings that are the person's, not the computer's.
pub const MOVES: &[&str] = &[
    "day_starts_at_hour",
    "confirm",
    "verify",
    "eject",
    "xmp",
    "single_key_shortcuts",
    "text_scale",
    "publish",
    "map",
    "develop_from_raw",
];

/// Settings that stay, and why (watermarks go on their own, with their pictures).
pub const STAYS: &[(&str, &str)] = &[
    ("photos", "a folder on this computer"),
    ("videos", "a folder on this computer"),
    ("exports", "a folder on this computer"),
    ("lightroom", "a catalog on this computer"),
    ("lightroom_none", "about this computer's Lightroom"),
    ("sync", "this computer's name, role and pairings"),
    ("tether", "holds a password; the camera is set to this computer's address"),
    ("thumb_cache_mb", "this computer's disk"),
    ("people", "consent to index faces is asked on each computer"),
    ("watermarks", "carried with their pictures, not as a setting"),
    ("mobile", "this computer's address and phones"),
];

/// Where a library keeps the setup file.
pub fn path_in(library: &Path) -> PathBuf {
    library.join(STATE_DIR).join(FILE)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Blob {
    /// The file's name (no folders).
    name: String,
    /// Its bytes, base64.
    data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Mark {
    watermark: SavedWatermark,
    picture: Option<Blob>,
}

/// A photo sent to a gallery, by the library it's in and its path there.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sent {
    library: String,
    rel: RelPath,
    /// The record as it is here (its `photo` is filled in where it arrives).
    record: Record,
}

/// Everything carried, as it's written to a setup file or sent by sync.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setup {
    version: u32,
    settings: Map<String, Value>,
    watermarks: Vec<Mark>,
    lens_profiles: Vec<Blob>,
    looks: Option<Value>,
    published: Vec<Sent>,
}

/// What a setup file holds, or what bringing it in did (or would do).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Counts {
    /// Preferences carried, or changed here.
    pub settings: Vec<String>,
    pub watermarks: usize,
    pub lens_profiles: usize,
    pub looks: bool,
    /// Which gallery photo each photo became.
    pub published: usize,
    /// Anything left out, in words.
    pub notes: Vec<String>,
}

/// Where this computer keeps the pieces (tests give their own).
pub struct Places {
    pub settings: PathBuf,
    pub watermarks: PathBuf,
    pub lens_profiles: PathBuf,
    pub looks: PathBuf,
    pub records: PathBuf,
}

impl Places {
    pub fn here() -> Places {
        Places {
            settings: Settings::path(),
            watermarks: watermark::watermarks_dir(),
            lens_profiles: crate::lens::lcp::profiles_dir(),
            looks: Settings::path().with_file_name("looks.json"),
            records: records::default_path(),
        }
    }

    /// The pieces of the computer whose settings are at `config`: this one's own, else all beside
    /// that file (tests run two computers in one process).
    pub fn of(config: &Path) -> Places {
        if config == Settings::path() {
            return Places::here();
        }
        let beside = |n: &str| config.with_file_name(n);
        Places {
            settings: config.into(),
            watermarks: beside("watermarks"),
            lens_profiles: beside("lens-profiles"),
            looks: beside("looks.json"),
            records: beside("publish-records.json"),
        }
    }
}

fn pack(path: &Path) -> Result<Blob> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Blob { name, data: base64::engine::general_purpose::STANDARD.encode(bytes) })
}

impl Blob {
    fn bytes(&self) -> Result<Vec<u8>> {
        base64::engine::general_purpose::STANDARD.decode(&self.data).with_context(|| format!("{} is damaged in the setup file", self.name))
    }
    /// A plain file name: never a path out of the folder it's written to.
    fn safe_name(&self) -> Result<&str> {
        RelPath::parse(&self.name)
            .ok()
            .filter(|r| r.name() == self.name)
            .map(|_| self.name.as_str())
            .with_context(|| format!("{:?} isn't a file name", self.name))
    }
}

/// The libraries this computer knows, by id: the ones given, then Settings' (those that are there).
fn libraries(s: &Settings, more: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = vec![];
    for root in more.iter().chain(s.photos.dest.iter()).chain(s.videos.dest.iter()) {
        // Read, never made: looking doesn't turn a folder into a library.
        let Ok(id) = std::fs::read_to_string(root.join(STATE_DIR).join("library-id")) else { continue };
        let id = id.trim().to_string();
        if !id.is_empty() && !out.iter().any(|(o, _)| *o == id) {
            out.push((id, root.clone()));
        }
    }
    out
}

/// Gather this computer's setup and write it to `to` (not in a dry run).
pub fn export(at: &Places, more: &[PathBuf], to: &Path, dry_run: bool) -> Result<Counts> {
    let s = Settings::load_from(&at.settings);
    let libs = libraries(&s, more);
    let (setup, c) = gather(at, &s, "aren't in a library that's here", |photo| {
        libs.iter().find_map(|(id, root)| Some((id.clone(), RelPath::from_abs(root, photo)?)))
    })?;
    if !dry_run {
        crate::photo_state::save(to, &serde_json::to_vec_pretty(&setup)?)?;
    }
    Ok(c)
}

/// This computer's setup. `find` names a published photo by its library and path where the setup
/// is going; the ones it doesn't know are left out, and `missing` says why in the notes.
pub fn gather(at: &Places, s: &Settings, missing: &str, find: impl Fn(&Path) -> Option<(String, RelPath)>) -> Result<(Setup, Counts)> {
    let mut c = Counts::default();
    let all = serde_json::to_value(s)?;
    let settings: Map<String, Value> = MOVES.iter().filter_map(|k| Some((k.to_string(), all.get(k)?.clone()))).collect();
    c.settings = settings.keys().cloned().collect();

    let mut watermarks = vec![];
    for w in &s.watermarks {
        let picture = if w.text.is_some() {
            None
        } else {
            match pack(Path::new(&w.image)) {
                Ok(b) => Some(b),
                Err(e) => {
                    c.notes.push(format!("The watermark “{}” is left out: {e:#}.", w.name));
                    continue;
                }
            }
        };
        watermarks.push(Mark { watermark: w.clone(), picture });
    }
    c.watermarks = watermarks.len();

    let lens_profiles = crate::lens::lcp::load_dir(&at.lens_profiles).iter().map(|p| pack(&p.file)).collect::<Result<Vec<_>>>()?;
    c.lens_profiles = lens_profiles.len();
    let looks: Option<Value> = std::fs::read(&at.looks).ok().and_then(|b| serde_json::from_slice(&b).ok());
    c.looks = looks.is_some();

    let (mut published, mut outside) = (vec![], 0usize);
    for r in records::load(&at.records) {
        match find(Path::new(&r.photo)) {
            Some((library, rel)) => published.push(Sent { library, rel, record: r }),
            None => outside += 1,
        }
    }
    c.published = published.len();
    if outside > 0 {
        c.notes.push(format!("{outside} published photos {missing}: left out."));
    }
    Ok((Setup { version: VERSION, settings, watermarks, lens_profiles, looks, published }, c))
}

/// What sync has already brought in from other computers (hashes, beside the settings): each thing
/// comes once, so what the owner then changed or deleted here isn't put back by the next sync.
pub struct Taken {
    path: PathBuf,
    seen: BTreeSet<String>,
}

impl Taken {
    pub fn load(at: &Places) -> Taken {
        let path = at.settings.with_file_name("sync-setup-taken.json");
        let seen = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Taken { path, seen }
    }

    /// Is this the first time `what` arrives? (It's remembered.)
    pub fn first(&mut self, kind: &str, what: &impl Serialize) -> bool {
        let body = serde_json::to_vec(what).unwrap_or_default();
        self.seen.insert(blake3::hash(&[kind.as_bytes(), b"\0", &body].concat()).to_hex().to_string())
    }

    pub fn save(&self) -> Result<()> {
        crate::records::write_atomic(&self.path, &serde_json::to_vec(&self.seen)?)
    }
}

/// Take `theirs` where this computer still has the default, setting by setting.
fn fill(mine: &mut Value, theirs: &Value, default: &Value, name: &str, taken: &mut Taken, changed: &mut Vec<String>) {
    if let (Value::Object(m), Value::Object(t)) = (&mut *mine, theirs) {
        for (k, v) in t {
            let slot = m.entry(k.clone()).or_insert(Value::Null);
            fill(slot, v, default.get(k).unwrap_or(&Value::Null), &format!("{name}.{k}"), taken, changed);
        }
    } else if taken.first(name, theirs) && mine == default && mine != theirs {
        *mine = theirs.clone();
        changed.push(name.to_string());
    }
}

/// Bring in a setup sent by sync. Unlike [`import`], this computer has a life of its own and syncs
/// again and again: only what it doesn't have is taken (a preference still at its default, a
/// watermark of a new name), and each thing only once ([`Taken`]). `libs`: the library names the
/// sender used, and where they are here.
pub fn fill_in(at: &Places, setup: Setup, libs: &HashMap<String, PathBuf>, taken: &mut Taken) -> Result<Counts> {
    if setup.version != VERSION {
        bail!("the two computers run different versions of Emba: update both, then send again");
    }
    let mut c = Counts::default();
    let mut all = serde_json::to_value(Settings::load_from(&at.settings))?;
    let default = serde_json::to_value(Settings::default())?;
    let map = all.as_object_mut().context("settings aren't an object")?;
    for (k, v) in setup.settings.iter().filter(|(k, _)| MOVES.contains(&k.as_str())) {
        let slot = map.entry(k.clone()).or_insert(Value::Null);
        fill(slot, v, default.get(k).unwrap_or(&Value::Null), k, taken, &mut c.settings);
    }
    let mut s: Settings = serde_json::from_value(all).context("the settings sent can't be read")?;
    // By name and picture: a path on the other computer says nothing.
    let marks = setup
        .watermarks
        .into_iter()
        .filter(|m| taken.first("watermark", &(&m.watermark.name, &m.watermark.text, m.picture.as_ref().map(|p| &p.data))))
        .filter(|m| !s.watermarks.iter().any(|o| o.name.eq_ignore_ascii_case(&m.watermark.name)))
        .collect();
    c.watermarks = with_tmp(|tmp| bring_marks(marks, &mut s.watermarks, tmp, &at.watermarks, false))?;
    let lenses: Vec<Blob> = setup.lens_profiles.into_iter().filter(|p| taken.first("lens", &(&p.name, &p.data))).collect();
    c.lens_profiles = bring_lenses(&lenses, &at.lens_profiles, false)?;
    if let Some(l) = setup.looks.filter(|l| taken.first("looks", l)) {
        bring_looks(&l, &at.looks, false, &mut c)?;
    }
    bring_records(setup.published, libs, &at.records, false, &mut c)?;
    s.save_to(&at.settings)?;
    Ok(c)
}

/// Run `f` with a folder of its own, removed after.
fn with_tmp<T>(f: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    let tmp = std::env::temp_dir().join(format!("emba-setup-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp)?;
    let r = f(&tmp);
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/// Lens profiles whose file isn't here yet. Returns how many.
fn bring_lenses(profiles: &[Blob], dir: &Path, dry_run: bool) -> Result<usize> {
    let mut n = 0;
    for p in profiles {
        let to = dir.join(p.safe_name()?);
        if to.exists() {
            continue;
        }
        n += 1;
        if !dry_run {
            std::fs::create_dir_all(dir)?;
            crate::records::write_atomic(&to, &p.bytes()?)?;
        }
    }
    Ok(n)
}

/// Looks, only where there are none yet.
fn bring_looks(l: &Value, to: &Path, dry_run: bool, c: &mut Counts) -> Result<()> {
    if !to.exists() {
        c.looks = true;
        if !dry_run {
            crate::records::write_atomic(to, &serde_json::to_vec_pretty(l)?)?;
        }
    } else if std::fs::read(to).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).as_ref() != Some(l) {
        c.notes.push("This computer has looks of its own: they're kept, the other computer's aren't brought in.".into());
    }
    Ok(())
}

/// Which gallery photo each photo became, for the photos of `libs`.
fn bring_records(published: Vec<Sent>, libs: &HashMap<String, PathBuf>, to: &Path, dry_run: bool, c: &mut Counts) -> Result<()> {
    let have = records::load(to);
    let (mut new, mut elsewhere) = (vec![], 0usize);
    for sent in published {
        let Some(root) = libs.get(&sent.library) else {
            elsewhere += 1;
            continue;
        };
        let r = Record { photo: sent.rel.to_abs(root).display().to_string(), ..sent.record };
        // What's here already and as new (or newer) stays.
        if !have.iter().any(|h| h.server == r.server && h.edition == r.edition && h.photo == r.photo && h.at >= r.at) {
            new.push(r);
        }
    }
    c.published = new.len();
    if elsewhere > 0 {
        c.notes.push(format!(
            "{elsewhere} published photos are in a library this computer doesn't have yet: set its folder in Settings (or name it), and do this again."
        ));
    }
    if dry_run { Ok(()) } else { records::remember(to, new) }
}

/// Add the setup file's watermarks to `list` (one of the same name replaced), their pictures copied
/// into `dir` through `tmp`. Returns how many were new or changed.
fn bring_marks(marks: Vec<Mark>, list: &mut Vec<SavedWatermark>, tmp: &Path, dir: &Path, dry_run: bool) -> Result<usize> {
    let mut n = 0;
    for m in marks {
        let mut w = m.watermark;
        if let Some(p) = &m.picture {
            let src = tmp.join(p.safe_name()?);
            std::fs::write(&src, p.bytes()?)?;
            let keep = if dry_run { watermark::planned_copy } else { watermark::store_picture };
            w.image = keep(&src, dir)?.display().to_string();
        } else if w.text.is_none() {
            continue;
        }
        match list.iter_mut().find(|o| o.name.eq_ignore_ascii_case(&w.name)) {
            Some(o) if *o == w => continue,
            Some(o) => *o = w,
            None => list.push(w),
        }
        n += 1;
    }
    Ok(n)
}

/// Bring a setup file in: preferences replace this computer's; watermarks, lens profiles and gallery
/// records are added to what's here (a watermark of the same name is replaced, a newer record
/// kept); looks only where there are none yet.
pub fn import(at: &Places, more: &[PathBuf], from: &Path, dry_run: bool) -> Result<Counts> {
    let bytes = std::fs::read(from).with_context(|| format!("reading {}", from.display()))?;
    let setup: Setup = serde_json::from_slice(&bytes).with_context(|| format!("{} isn't a setup file", from.display()))?;
    if setup.version != VERSION {
        bail!("{} was made by another version of Emba: export it again with this one", from.display());
    }
    let mut c = Counts::default();
    let old = Settings::load_from(&at.settings);
    let mut all = serde_json::to_value(&old)?;
    let map = all.as_object_mut().context("settings aren't an object")?;
    // Only what may move, whatever the file says.
    for (k, v) in setup.settings.iter().filter(|(k, _)| MOVES.contains(&k.as_str())) {
        if map.get(k) != Some(v) {
            map.insert(k.clone(), v.clone());
            c.settings.push(k.clone());
        }
    }
    let mut s: Settings = serde_json::from_value(all).context("the setup file's settings can't be read")?;

    // `store_picture` reads files: the pictures go through a folder of their own.
    c.watermarks = with_tmp(|tmp| bring_marks(setup.watermarks, &mut s.watermarks, tmp, &at.watermarks, dry_run))?;
    c.lens_profiles = bring_lenses(&setup.lens_profiles, &at.lens_profiles, dry_run)?;
    if let Some(l) = &setup.looks {
        bring_looks(l, &at.looks, dry_run, &mut c)?;
    }
    let libs: HashMap<String, PathBuf> = libraries(&s, more).into_iter().collect();
    bring_records(setup.published, &libs, &at.records, dry_run, &mut c)?;
    if !dry_run {
        s.save_to(&at.settings)?;
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test fails by panicking")]
    use super::*;

    fn places(d: &Path) -> Places {
        Places {
            settings: d.join("settings.json"),
            watermarks: d.join("marks"),
            lens_profiles: d.join("lenses"),
            looks: d.join("looks.json"),
            records: d.join("publish-records.json"),
        }
    }

    fn library(root: &Path, id: &str) {
        std::fs::create_dir_all(root.join(STATE_DIR)).unwrap();
        std::fs::write(root.join(STATE_DIR).join("library-id"), id).unwrap();
    }

    #[test]
    fn every_setting_moves_or_says_why_it_stays() {
        let all = serde_json::to_value(Settings::default()).unwrap();
        for k in all.as_object().unwrap().keys() {
            let (m, s) = (MOVES.contains(&k.as_str()), STAYS.iter().any(|(n, _)| n == k));
            assert!(m != s, "the setting {k:?} belongs in exactly one of setup::MOVES and setup::STAYS");
        }
    }

    /// A library copied to another computer at another path: its gallery records name its photos
    /// there, the watermark's picture is there, and nothing private or about the old computer came.
    #[test]
    fn a_setup_moves_to_another_computer() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("mac"), d.path().join("pc"));
        let (lib_a, lib_b) = (a.join("Pictures/Siftshot"), b.join("Photos"));
        library(&lib_a, "lib-1");
        library(&lib_b, "lib-1");
        let (pa, pb) = (places(&a), places(&b));
        let png = a.join("logo.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 128])).save(&png).unwrap();
        let mut s = Settings::default();
        s.photos.dest = Some(lib_a.clone());
        s.day_starts_at_hour = 7;
        s.tether.password = "secret-ftp".into();
        s.watermarks = vec![
            SavedWatermark { name: "Logo".into(), image: png.display().to_string(), on: false, ..Default::default() },
            SavedWatermark { name: "Me".into(), text: Some("© me".into()), ..Default::default() },
        ];
        s.save_to(&pa.settings).unwrap();
        let photo = lib_a.join("2026").join("2026-12-06").join("DSC01871.ARW");
        let sent = Record::new("https://x", "bali", &photo.display().to_string(), "ph-1", "blake3:aa", "DSC01871.jpg");
        let stray = Record::new("https://x", "bali", "/elsewhere/a.ARW", "ph-2", "blake3:bb", "a.jpg");
        records::remember(&pa.records, vec![sent, stray]).unwrap();

        let file = path_in(&lib_a);
        assert_eq!(export(&pa, &[], &file, true).unwrap().published, 1);
        assert!(!file.exists(), "a dry run writes nothing");
        let c = export(&pa, &[], &file, false).unwrap();
        assert_eq!((c.watermarks, c.published, c.notes.len()), (2, 1, 1));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("secret-ftp") && !text.contains("\"tether\""), "no password travels");

        let mut there = Settings::default();
        there.photos.dest = Some(lib_b.clone());
        there.save_to(&pb.settings).unwrap();
        std::fs::copy(&file, path_in(&lib_b)).unwrap();
        import(&pb, &[], &path_in(&lib_b), true).unwrap();
        assert!(
            Settings::load_from(&pb.settings).watermarks.is_empty() && records::load(&pb.records).is_empty(),
            "a dry run changes nothing"
        );
        let c = import(&pb, &[], &path_in(&lib_b), false).unwrap();
        assert_eq!((c.watermarks, c.published), (2, 1));
        let got = Settings::load_from(&pb.settings);
        assert_eq!((got.day_starts_at_hour, got.photos.dest.as_deref()), (7, Some(lib_b.as_path())));
        assert!(!got.watermarks[0].on, "off stays off");
        assert!(Path::new(&got.watermarks[0].image).starts_with(&pb.watermarks) && Path::new(&got.watermarks[0].image).is_file());
        let r = records::load(&pb.records);
        assert_eq!(r[0].photo, lib_b.join("2026").join("2026-12-06").join("DSC01871.ARW").display().to_string());
        assert_eq!((r.len(), r[0].remote_id.as_str()), (1, "ph-1"));

        // Again: nothing left to do.
        let again = import(&pb, &[], &path_in(&lib_b), false).unwrap();
        assert_eq!((again.settings.len(), again.watermarks, again.published), (0, 0, 0));
    }
}
