//! The handoff to Lightroom Classic and LightCraft (ADR 0019): `emba edit` (the develop settings a
//! photo starts from, Lightroom's read back when Emba has none), `emba editors`, `emba open-in`.

use crate::cli::out::{self, Code, fail, fail_hint, say};
use anyhow::Result;
use emba::develop::EditSource;
use emba::editors::Editor;
use schemars::JsonSchema;
use serde::Serialize;
use std::path::PathBuf;

/// `edit --json`: each photo's starting develop settings.
#[derive(Serialize, JsonSchema)]
pub struct EditOut {
    pub photos: Vec<EditRow>,
}

#[derive(Serialize, JsonSchema)]
pub struct EditRow {
    pub file: PathBuf,
    /// Where the settings come from: "emba" (its saved edit), "lightroom" (read back from the
    /// sidecar, not saved) or "none".
    pub source: EditSource,
    /// The develop settings (Emba's edit, as the app's develop panel holds it).
    #[schemars(with = "serde_json::Value")]
    pub edit: emba::develop::Edit,
    /// What Lightroom set that couldn't be carried, in words.
    pub not_carried: Vec<String>,
}

/// `editors --json`: the editors installed here.
#[derive(Serialize, JsonSchema)]
pub struct EditorsOut {
    pub editors: Vec<emba::editors::Installed>,
}

/// `open-in --json`.
#[derive(Serialize, JsonSchema)]
pub struct OpenOut {
    pub editor: Editor,
    pub opened: Vec<PathBuf>,
}

/// The editors `open-in` takes.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum EditorArg {
    /// Lightroom Classic.
    Lightroom,
    /// LightCraft.
    Lightcraft,
}

impl From<EditorArg> for Editor {
    fn from(e: EditorArg) -> Editor {
        match e {
            EditorArg::Lightroom => Editor::Lightroom,
            EditorArg::Lightcraft => Editor::LightCraft,
        }
    }
}

fn files_there(files: &[PathBuf]) -> Result<()> {
    match files.iter().find(|f| !f.is_file()) {
        Some(f) => Err(fail(Code::NotFound, format!("{} isn't there", f.display()))),
        None => Ok(()),
    }
}

/// `emba edit PHOTO…`: reads only.
pub fn edit(files: &[PathBuf]) -> Result<()> {
    files_there(files)?;
    let mut rows = vec![];
    for f in files {
        let (edit, source, not_carried) = emba::develop::initial_edit(f);
        let from = match source {
            EditSource::Emba => "Emba's edit",
            EditSource::Lightroom => "Lightroom's settings, read back from the sidecar (not saved)",
            EditSource::None => "no edit",
        };
        say!("{}: {from}", f.display());
        if source != EditSource::None {
            let mut parts: Vec<String> = emba::develop::SLIDERS
                .iter()
                .filter_map(|s| edit.value(s.id).filter(|v| *v != 0.0).map(|v| format!("{} {v:+}", s.label)))
                .collect();
            if let Some([x, y, w, h]) = edit.crop {
                parts.push(format!("crop {x:.3} {y:.3} {w:.3}×{h:.3}"));
            }
            say!("  {}", if parts.is_empty() { "nothing changed".to_string() } else { parts.join(", ") });
        }
        for n in &not_carried {
            say!("  not carried: {n}");
        }
        rows.push(EditRow { file: f.clone(), source, edit, not_carried });
    }
    if out::json() {
        out::emit("edit", &EditOut { photos: rows })?;
    }
    Ok(())
}

/// `emba editors`.
pub fn editors() -> Result<()> {
    let found = emba::editors::installed();
    for e in Editor::ALL {
        match found.iter().find(|i| i.editor == e) {
            Some(i) => say!("{:<18} {}", e.name(), i.path),
            None => say!("{:<18} not installed", e.name()),
        }
    }
    if out::json() {
        out::emit("editors", &EditorsOut { editors: found })?;
    }
    Ok(())
}

/// `emba open-in lightroom|lightcraft FILE…`.
pub fn open_in(editor: EditorArg, files: &[PathBuf]) -> Result<()> {
    let e = Editor::from(editor);
    files_there(files)?;
    if !emba::editors::installed().iter().any(|i| i.editor == e) {
        return Err(fail_hint(
            Code::NotInstalled,
            format!("{} isn't installed on this computer.", e.name()),
            "emba editors lists the editors found.",
        ));
    }
    emba::editors::open(e, files)?;
    say!("Opened {} photo{} in {}.", files.len(), if files.len() == 1 { "" } else { "s" }, e.name());
    if out::json() {
        out::emit("open-in", &OpenOut { editor: e, opened: files.to_vec() })?;
    }
    Ok(())
}
