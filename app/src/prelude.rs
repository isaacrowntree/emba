//! What every module of the app sees: the common imports, the app state, and each module's
//! items (the app is one namespace split into files by feature).
#![allow(unused_imports)]

pub(crate) use emba::card;
pub(crate) use emba::config::Settings;
pub(crate) use emba::media::{Item, Kind};
pub(crate) use emba::plan::{self, Mode, Plan, PlanOptions, Progress, Skip, Stream};
pub(crate) use serde::Serialize;
pub(crate) use std::collections::{BTreeMap, HashMap};
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use std::sync::atomic::Ordering;
pub(crate) use std::sync::{Arc, Mutex};
pub(crate) use std::time::Duration;
pub(crate) use tauri::menu::Menu;
pub(crate) use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
pub(crate) use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
pub(crate) use tauri_plugin_dialog::DialogExt;
pub(crate) use tauri_plugin_opener::OpenerExt;
pub(crate) use tauri_specta::Event as _;

pub(crate) use crate::paths::local_path;
pub(crate) use crate::{AppState, Problem, ProblemKind, Res, err, mdns_sd_handle, thumbs, update};
pub(crate) use crate::{
    ai::*, cull::*, develop::*, events::*, import::*, lens::*, library::*, open::*, platform::*, settings::*, sync::*, tidy::*, tray::*,
    updates::*,
};
pub(crate) use emba::api::*;
pub(crate) use emba::browse::*;
