//! "Check now" and "Update now" in Settings (the work is in `checks/updates.rs`), and the release notes window
//! (`release_notes.rs`).

use crate::model::{ReleaseNotes, UpdateInfo};
use crate::{release_notes, AppState};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, State};

/// Asks GitHub for a newer version now. None means up to date.
#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    crate::checks::updates::check_now(&app).await
}

/// Downloads, checks and installs the newer version, then restarts into it. The window hears "update-progress"
/// events ([bytes done, total bytes or null]) while it downloads.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    crate::checks::updates::install(&app).await
}

/// This version's release notes; None for a build without an entry in the changelog.
#[tauri::command]
pub async fn release_notes(app: AppHandle) -> Option<ReleaseNotes> {
    release_notes::of_version(&app.package_info().version.to_string())
}

/// The window has opened with the release notes: they don't open by themselves again until the next update.
#[tauri::command]
pub async fn release_notes_seen(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.notes_due.store(false, Ordering::Relaxed);
    release_notes::mark_seen(&state.store, &app.package_info().version.to_string()).await
}

/// Opens this version's release on GitHub in the web browser.
#[tauri::command]
pub async fn open_release_notes(app: AppHandle) -> Result<(), String> {
    crate::network::links::open_release(&app.package_info().version.to_string())
}
