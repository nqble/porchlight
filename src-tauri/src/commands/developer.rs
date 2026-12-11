//! Developer tools in the window: the debug report, debug actions (see `debug.rs`) and the data folder.

use crate::debug;
use crate::AppState;
use tauri::{AppHandle, Manager};

/// Developer tools: what the Developer section in Settings shows.
#[tauri::command]
pub async fn debug_info(app: AppHandle) -> Result<debug::DebugInfo, String> {
    debug::info(&app).await
}

/// Developer tools: run one action (the same as `porchlight.exe --run <action>`).
#[tauri::command]
pub async fn debug_action(app: AppHandle, action: String) -> Result<String, String> {
    debug::run(&app, &action).await
}

/// Opens the data folder (or selects a file in it) in File Explorer.
#[tauri::command]
pub fn open_data_folder(app: AppHandle, file: Option<String>) -> Result<(), String> {
    let dir = app.state::<AppState>().data_dir.clone();
    let mut cmd = std::process::Command::new("explorer");
    match file {
        Some(f) => {
            cmd.arg(format!("/select,{}", dir.join(f).display()));
        }
        None => {
            cmd.arg(&dir);
        }
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}
