//! `emba export`: photos (or the picks under a folder) to JPEGs in a folder, exactly as the Export
//! sheet does: the effective edit (Emba's, else Lightroom's read back), a size, quality, and your
//! watermarks that are on (`emba watermark list`) unless `--no-watermark`. Never changes the
//! library's photos or edits; a file already in the folder is kept beside (`photo-2.jpg`) unless
//! `--replace`.

use crate::cli::out::{self, Code, fail, fail_hint, say};
use anyhow::Result;
use emba::develop::export::{self, Clash, Options, Outcome, Size};
use schemars::JsonSchema;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// One photo's result.
#[derive(Serialize, JsonSchema)]
pub struct ExportedOut {
    pub photo: PathBuf,
    /// The JPEG written (or, in a dry run, where it would go).
    pub out: Option<PathBuf>,
    /// Kept: a file of that name was there and `--skip-existing` left it.
    pub skipped: bool,
    pub error: Option<String>,
    /// What a Lightroom edit couldn't carry, when the edit was Lightroom's read back.
    pub note: Option<String>,
    /// What the studio finish did, and how its edges measure (--glossy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glossy: Option<emba::rawdev::glossy::Report>,
}

/// What came of one photo: what of its edit wasn't carried, and the export.
type Done = (Option<String>, Result<(Outcome, Option<emba::rawdev::glossy::Report>)>);

/// Photos under way together, and the memory (GB) each needs at full size with room to spare.
const AT_ONCE: usize = 3;
const EACH_GB: f64 = 7.0;

/// How many photos to work on at once: what the free memory (GB, None: not known) holds. One at a time when two would
/// be written under one name, as which comes first decides what each is called.
pub(crate) fn at_once(stems: &[String], free: Option<f64>) -> usize {
    let mut seen = std::collections::HashSet::new();
    if !stems.iter().all(|s| seen.insert(s.to_lowercase())) {
        return 1;
    }
    free.map_or(1, |gb| ((gb / EACH_GB) as usize).clamp(1, AT_ONCE))
}

/// Memory that can be had without swapping, in GB.
pub(crate) fn free_memory() -> Option<f64> {
    #[cfg(target_os = "linux")]
    {
        let all = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb = all.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?.trim().trim_end_matches("kB").trim().parse::<f64>().ok()?;
        Some(kb / 1024.0 / 1024.0)
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        // SAFETY: plain numbers, for which zero is a value; the call fills them in and is told their size.
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: `m` is valid for the call.
        (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then(|| m.ullAvailPhys as f64 / (1u64 << 30) as f64)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    None
}

/// `work` for 0…n, `at_once` at a time; `then` gets each result, in order.
pub(crate) fn in_order<T: Send>(n: usize, at_once: usize, work: impl Fn(usize) -> T + Sync, mut then: impl FnMut(usize, T)) {
    if at_once <= 1 {
        return (0..n).for_each(|i| then(i, work(i)));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        for _ in 0..at_once {
            let (tx, next, work) = (tx.clone(), &next, &work);
            s.spawn(move || {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= n || tx.send((i, work(i))).is_err() {
                        return;
                    }
                }
            });
        }
        drop(tx);
        let (mut waiting, mut due) = (std::collections::BTreeMap::new(), 0);
        for (i, r) in rx {
            waiting.insert(i, r);
            while let Some(r) = waiting.remove(&due) {
                then(due, r);
                due += 1;
            }
        }
    });
}

/// `export`.
#[derive(Serialize, JsonSchema)]
pub struct ExportOut {
    pub folder: PathBuf,
    pub written: usize,
    pub skipped: usize,
    pub failed: usize,
    /// The names of the watermarks laid (empty with `--no-watermark` or none on).
    pub watermarks: Vec<String>,
    pub results: Vec<ExportedOut>,
    pub dry_run: bool,
}

/// `--size`: `full`, `web` (2560 px), `sharing` (2048) or a long edge in pixels.
pub fn parse_size(s: &str) -> Result<Size> {
    Ok(match s.trim().to_ascii_lowercase().as_str() {
        "full" => Size::Full,
        "web" => Size::LongEdge { px: 2560 },
        "sharing" => Size::LongEdge { px: 2048 },
        n => Size::LongEdge {
            px: n
                .trim_end_matches("px")
                .parse::<u32>()
                .map_err(|_| fail_hint(Code::Usage, format!("--size {s}?"), "full, web, sharing or a long edge in pixels (4000)"))?
                .clamp(200, 16384),
        },
    })
}

#[allow(clippy::too_many_arguments)]
pub fn run(
    files: Vec<PathBuf>,
    picks: Option<PathBuf>,
    folder: PathBuf,
    size: String,
    quality: u8,
    sharpen: bool,
    no_watermark: bool,
    clash: Clash,
    how: Option<emba::rawdev::How>,
    dry_run: bool,
    yes: bool,
) -> Result<()> {
    let mut photos: Vec<PathBuf> = files.iter().map(|f| emba::develop::edit_key(f)).collect();
    if let Some(d) = &picks {
        photos.extend(crate::cli::publish::picks_in(&d.canonicalize().unwrap_or_else(|_| d.clone()))?);
    }
    photos.dedup();
    if photos.is_empty() {
        return Err(fail_hint(Code::Usage, "nothing to export", "Name photos, or --picks <day or library folder>."));
    }
    if let Some(missing) = photos.iter().find(|p| !p.is_file()) {
        return Err(fail(Code::NotFound, format!("{} isn't there", missing.display())));
    }
    let marks = if no_watermark { vec![] } else { export::watermark::active(&emba::config::Settings::load().watermarks)? };
    let names: Vec<String> =
        emba::config::Settings::load().watermarks.iter().filter(|w| w.on && !no_watermark).map(|w| w.name.clone()).collect();
    let opts =
        Options { size: parse_size(&size)?, quality: quality.clamp(30, 100), sharpen, watermarks: marks, clash, ..Options::default() };
    if !dry_run {
        out::confirm(&format!("Export {} photo(s) to {}?", photos.len(), folder.display()), yes)?;
        std::fs::create_dir_all(&folder).map_err(|e| fail(Code::Failed, format!("{}: {e}", folder.display())))?;
    }
    let mut rep = ExportOut { folder: folder.clone(), written: 0, skipped: 0, failed: 0, watermarks: names, results: vec![], dry_run };
    let one = |i: usize| -> Done {
        let p = &photos[i];
        let (edit, source, not_carried) = emba::develop::initial_edit(p);
        let note = emba::develop::approximate_note(source, &not_carried);
        if dry_run {
            let out = folder.join(format!("{}.jpg", export::stem_for(&opts.naming, p, i)));
            return (note, Ok((Outcome::Written(out), None)));
        }
        let done = match how {
            Some(how) => export::export_how(p, &edit, &folder, &opts, i, how),
            None => export::export(p, &edit, &folder, &opts, i).map(|o| (o, None)),
        };
        (note, done)
    };
    // The graphics card and the processor take turns on a photo: with more than one under way neither waits.
    let stems = photos.iter().enumerate().map(|(i, p)| export::stem_for(&opts.naming, p, i)).collect::<Vec<_>>();
    let at_once = if how.is_some() && !dry_run { at_once(&stems, free_memory()) } else { 1 };
    in_order(photos.len(), at_once, one, |i, (note, done)| {
        let p = &photos[i];
        let r = ExportedOut { photo: p.clone(), out: None, skipped: false, error: None, note, glossy: None };
        rep.results.push(match done {
            Ok((Outcome::Written(w), _)) if dry_run => ExportedOut { out: Some(w), ..r },
            Ok((Outcome::Written(w), glossy)) => {
                rep.written += 1;
                say!("{} → {}", name(p), w.display());
                if let Some(e) = glossy.map(|g| g.edges).filter(|e| !e.ok) {
                    say!("  look at {:.0}% across, {:.0}% down: {}", e.at[0] * 100.0, e.at[1] * 100.0, e.faults().join(", "));
                }
                if let Some(dull) = glossy.map(|g| g.dull()).filter(|d| !d.is_empty()) {
                    say!("  look at the skin: {}", dull.join(", "));
                }
                ExportedOut { out: Some(w), glossy, ..r }
            }
            Ok((Outcome::Skipped(w), _)) => {
                rep.skipped += 1;
                ExportedOut { out: Some(w), skipped: true, ..r }
            }
            Err(e) => {
                rep.failed += 1;
                say!("{}: {e:#}", name(p));
                ExportedOut { error: Some(format!("{e:#}")), ..r }
            }
        });
    });
    say!(
        "{}{} written, {} kept, {} failed → {}{}",
        if dry_run { "(dry run) " } else { "" },
        rep.written,
        rep.skipped,
        rep.failed,
        folder.display(),
        if rep.watermarks.is_empty() { String::new() } else { format!(" (watermarks: {})", rep.watermarks.join(", ")) }
    );
    let failed = rep.failed;
    if out::json() {
        out::emit("export", &rep)?;
    }
    if failed > 0 {
        return Err(fail(Code::Failed, format!("{failed} photo(s) couldn't be exported")));
    }
    Ok(())
}

fn name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_come_in_order_however_long_each_takes() {
        let mut got = vec![];
        in_order(9, 3, |i| std::thread::sleep(std::time::Duration::from_millis([12, 1, 5][i % 3])), |i, _| got.push(i));
        assert_eq!(got, (0..9).collect::<Vec<_>>());
    }

    #[test]
    fn photos_under_way_together_fit_the_memory_and_never_share_a_name() {
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(at_once(&names(&["a", "b"]), Some(30.0)), AT_ONCE);
        assert_eq!(at_once(&names(&["a", "b"]), Some(15.0)), 2);
        assert_eq!(at_once(&names(&["a", "b"]), Some(3.0)), 1);
        assert_eq!(at_once(&names(&["a", "b"]), None), 1);
        assert_eq!(at_once(&names(&["a", "A"]), Some(30.0)), 1);
    }
}
