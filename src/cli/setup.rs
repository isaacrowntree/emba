//! `emba setup export|import`: this computer's setup (gallery records, watermarks, lens profiles,
//! looks, preferences) taken along when a library moves to another computer (`emba::setup`).

use crate::cli::out::{self, Code, fail, fail_hint, say};
use anyhow::Result;
use emba::setup::{self, Counts, Places};
use schemars::JsonSchema;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// `setup export`, `setup import`.
#[derive(Serialize, JsonSchema)]
pub struct SetupOut {
    /// The setup file.
    pub file: PathBuf,
    #[serde(flatten)]
    pub counts: Counts,
    pub dry_run: bool,
}

/// The library named, else the photo library in Settings; it must be one already.
fn library(given: Option<PathBuf>) -> Result<PathBuf> {
    let root = given
        .or_else(|| emba::config::Settings::load().photos.dest)
        .ok_or_else(|| fail_hint(Code::Usage, "Which library? None is set up here.", "Name its folder: `emba setup import D:\\Photos`."))?;
    if !root.join(emba::library::STATE_DIR).join("library-id").is_file() {
        return Err(fail(Code::NotFound, format!("{} isn't an Emba library", root.display())));
    }
    // The gallery records name photos by full path.
    Ok(std::path::absolute(root)?)
}

fn tell(what: &str, file: &Path, c: &Counts, dry_run: bool) {
    say!(
        "{what}: {} published photos' records, {} watermarks, {} lens profiles, {}{} preferences ({}).{}",
        c.published,
        c.watermarks,
        c.lens_profiles,
        if c.looks { "your looks, " } else { "" },
        c.settings.len(),
        file.display(),
        if dry_run { " Nothing changed." } else { "" }
    );
    for n in &c.notes {
        say!("  {n}");
    }
}

pub fn export(lib: Option<PathBuf>, out_file: Option<PathBuf>, dry_run: bool) -> Result<()> {
    let root = library(lib)?;
    let file = out_file.unwrap_or_else(|| setup::path_in(&root));
    let c = setup::export(&Places::here(), &[root], &file, dry_run)?;
    tell(if dry_run { "Would write" } else { "Written" }, &file, &c, dry_run);
    if out::json() {
        out::emit("setup export", &SetupOut { file, counts: c, dry_run })?;
    }
    Ok(())
}

pub fn import(lib: Option<PathBuf>, from: Option<PathBuf>, dry_run: bool, yes: bool) -> Result<()> {
    let root = library(lib)?;
    let file = from.unwrap_or_else(|| setup::path_in(&root));
    if !file.is_file() {
        return Err(fail_hint(
            Code::NotFound,
            format!("{} isn't there", file.display()),
            "Run `emba setup export` on the computer the library came from, before copying it.",
        ));
    }
    if !dry_run {
        out::confirm("Bring this setup in? Its preferences replace this computer's. Quit Emba first if it's open.", yes)?;
    }
    let c = setup::import(&Places::here(), &[root], &file, dry_run)?;
    tell(if dry_run { "Would bring in" } else { "Brought in" }, &file, &c, dry_run);
    if out::json() {
        out::emit("setup import", &SetupOut { file, counts: c, dry_run })?;
    }
    Ok(())
}
