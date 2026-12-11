//! "Check now" and "Update now" in Settings. The work is in `checks/updates.rs`.

use crate::model::UpdateInfo;
use tauri::AppHandle;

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
