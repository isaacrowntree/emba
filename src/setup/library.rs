//! What belongs to a library as a whole and no single photo, sent by sync to the main library with
//! every path translated to where its photo landed: collections and their hand-picked photos,
//! camera clocks, coverage lists, the culling profile, keyword settings, tool links, and the import
//! history (so an old card doesn't bring back photos that were imported, then deleted).

use super::Taken;
use crate::collections::{self, Collection};
use crate::keywords::LibrarySettings;
use crate::library::Library;
use crate::ml::Taste;
use crate::relpath::RelPath;
use crate::tools::outputs::{self, Link};
use crate::{coverage, keywords, timeline};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryState {
    pub collections: Vec<Collection>,
    /// Hand-picked collections' photos.
    pub lists: collections::Lists,
    pub clocks: timeline::Offsets,
    /// Day folder → who must appear.
    pub coverage: BTreeMap<String, Vec<String>>,
    pub taste: Option<Taste>,
    pub keywords: Option<LibrarySettings>,
    pub tools: Vec<Link>,
    /// Import key → where the file went.
    pub imported: BTreeMap<String, String>,
}

/// The library at `root`, for another library where its files are at `there` (path here → path
/// there). A photo that isn't there is left out, except from the import history.
pub fn gather(root: &Path, there: &HashMap<String, String>) -> LibraryState {
    let parent = |p: &str| p.rsplit_once('/').map(|(d, _)| d.to_string());
    let days: HashMap<String, String> = there.iter().filter_map(|(a, b)| Some((parent(a)?, parent(b)?))).collect();
    let lists = collections::load_lists(root)
        .into_iter()
        .map(|(id, photos)| (id, photos.iter().filter_map(|p| there.get(p).cloned()).collect::<Vec<_>>()))
        .filter(|(_, photos)| !photos.is_empty())
        .collect();
    let tools = outputs::load(root)
        .into_values()
        .filter_map(|l| {
            let at = |p: &String| there.get(p).cloned();
            Some(Link { output: at(&l.output)?, original: at(&l.original)?, also: l.also.iter().filter_map(at).collect(), ..l })
        })
        .collect();
    LibraryState {
        collections: collections::load(root),
        lists,
        clocks: timeline::load(root),
        coverage: coverage::load(root).into_iter().map(|(d, names)| (days.get(&d).cloned().unwrap_or(d), names)).collect(),
        taste: Taste::load_profile(root),
        keywords: keywords::settings_path(root).is_file().then(|| keywords::library_settings(root)),
        tools,
        imported: Library::ledger_of(root).into_iter().map(|(k, rel)| (k, there.get(&rel).cloned().unwrap_or(rel))).collect(),
    }
}

/// What came in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Got {
    pub collections: usize,
    /// Entries of the import history that weren't known here.
    pub imported: usize,
}

/// Add what this library doesn't have; what it has stays. A collection (or a photo in one) that was
/// brought in before and is gone was removed here: it isn't put back.
pub fn take_in(lib: &mut Library, s: LibraryState, taken: &mut Taken) -> Result<Got> {
    let root = lib.root.clone();
    let id = crate::library::library_id(&root)?;
    let ok = |p: &str| RelPath::parse(p).is_ok() && !p.contains(['\t', '\n', '\r']);
    let mut got = Got::default();

    let mut all = collections::load(&root);
    for c in s.collections {
        if taken.first("collection", &(&id, &c.id)) && !all.iter().any(|o| o.id == c.id) {
            all.push(c);
            got.collections += 1;
        }
    }
    if got.collections > 0 {
        collections::save(&root, &all)?;
    }
    let mut lists = collections::load_lists(&root);
    let mut more = false;
    for (list, photos) in s.lists {
        // Its collection was removed here.
        if !all.iter().any(|c| c.id == list || c.query.list.as_deref() == Some(list.as_str())) {
            continue;
        }
        for p in photos.into_iter().filter(|p| ok(p)) {
            if taken.first("listed", &(&id, &list, &p)) && !lists.get(&list).is_some_and(|l| l.contains(&p)) {
                lists.entry(list.clone()).or_default().push(p);
                more = true;
            }
        }
    }
    if more {
        collections::save_lists(&root, &lists)?;
    }

    let mut clocks = timeline::load(&root);
    let n = clocks.len();
    for (body, ms) in s.clocks {
        clocks.entry(body).or_insert(ms);
    }
    if clocks.len() > n {
        timeline::save(&root, &clocks)?;
    }
    let mut days = coverage::load(&root);
    let n = days.len();
    for (day, names) in s.coverage.into_iter().filter(|(d, _)| ok(d)) {
        days.entry(day).or_insert(names);
    }
    if days.len() > n {
        coverage::save(&root, &days)?;
    }
    if let Some(t) = s.taste
        && Taste::load_profile(&root).is_none()
    {
        t.save(&root)?;
    }
    if let Some(k) = s.keywords
        && !keywords::settings_path(&root).is_file()
    {
        keywords::set_library_settings(&root, &k)?;
    }
    let mut links = outputs::load(&root);
    let n = links.len();
    for l in s.tools {
        let text = [&l.tool, &l.version, &l.params, &l.at];
        if ok(&l.output) && l.originals().all(ok) && !text.iter().any(|t| t.contains(['\t', '\n', '\r'])) {
            links.entry(l.output.clone()).or_insert(l);
        }
    }
    if links.len() > n {
        outputs::save(&root, &links)?;
    }
    got.imported = lib.learn_imported(&s.imported.into_iter().filter(|(_, r)| r.is_empty() || ok(r)).collect())?;
    Ok(got)
}
