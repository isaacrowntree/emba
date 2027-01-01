//! `emba suggest-studio`: the studio finish and a crop for photos of a person before a backdrop, made now and left for
//! the owner to look through in the library. Writes only suggestions and the cache.

use super::export::{at_once, free_memory, in_order};
use crate::cli::out::{self, Code, fail, say};
use anyhow::Result;
use emba::develop::suggest::{self, Suggestion};
use emba::rawdev::studio::{self, Studio};
use schemars::JsonSchema;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize, JsonSchema)]
pub struct StudioRow {
    pub file: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<Suggestion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// `suggest-studio --json`.
#[derive(Serialize, JsonSchema)]
pub struct SuggestStudioOut {
    pub photos: Vec<StudioRow>,
    pub suggested: usize,
    /// Of those, how many with a crop.
    pub cropped: usize,
    pub failed: usize,
    pub dry_run: bool,
}

pub fn suggest(files: Vec<PathBuf>, with: Studio, crop: bool, dry_run: bool, yes: bool) -> Result<()> {
    let mut files: Vec<PathBuf> = files.iter().map(|f| emba::develop::edit_key(f)).collect();
    files.dedup();
    if let Some(f) = files.iter().find(|f| !f.is_file()) {
        return Err(fail(Code::NotFound, format!("{} isn't there", f.display())));
    }
    if let Some(f) = files.iter().find(|f| emba::library::root_of(f).is_none()) {
        return Err(fail(Code::NotALibrary, format!("{} isn't in an Emba library, which keeps its suggestions", f.display())));
    }
    if !dry_run {
        out::confirm(&format!("Suggest the studio finish for {} photo(s)?", files.len()), yes)?;
    }
    let with = with.sanitize();
    let one = |i: usize| -> Result<Suggestion> {
        let f = &files[i];
        let made = match studio::report(f, with) {
            Some(made) => made,
            None => studio::make(f, with)?.1,
        };
        Ok(suggest::studio(f, with, &made, crop))
    };
    // (They share no file name here: each is kept by its content.)
    let together = at_once(&[], free_memory());
    let mut rep = SuggestStudioOut { photos: vec![], suggested: 0, cropped: 0, failed: 0, dry_run };
    let mut ready = vec![];
    in_order(files.len(), together, one, |i, r| {
        let file = files[i].clone();
        out::progress(&format!("{}/{}: {}", i + 1, files.len(), file.display()));
        rep.photos.push(match r {
            Ok(s) => {
                rep.suggested += 1;
                rep.cropped += s.crop.is_some() as usize;
                say!("{}: {}", file.display(), s.reason);
                ready.push((file.clone(), s.clone()));
                StudioRow { file, suggestion: Some(s), error: None }
            }
            Err(e) => {
                rep.failed += 1;
                say!("{}: {e:#}", file.display());
                StudioRow { file, suggestion: None, error: Some(format!("{e:#}")) }
            }
        });
    });
    out::end_progress();
    if !dry_run {
        suggest::store(&ready)?;
    }
    say!("{}{} suggested, {} with a crop, {} failed", if dry_run { "(dry run) " } else { "" }, rep.suggested, rep.cropped, rep.failed);
    let failed = rep.failed;
    if out::json() {
        out::emit("suggest-studio", &rep)?;
    }
    if failed > 0 {
        return Err(fail(Code::Failed, format!("{failed} photo(s) couldn't be finished")));
    }
    Ok(())
}
