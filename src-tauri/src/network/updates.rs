//! Asks GitHub whether a newer Porchlight is out, and installs it, with Tauri's updater plugin. The address is in
//! tauri.conf.json (plugins.updater): `latest.json` on the newest published GitHub release, a public file. The request
//! carries nothing about the home network. Every download is checked against the public key in tauri.conf.json before
//! it runs, so a file that wasn't signed by the release workflow (docs/RELEASING.md) is refused.
//! When to check and what to tell the user is `checks/updates.rs`.

use std::time::Duration;
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

/// How long one request may take before the check gives up.
const TIMEOUT: Duration = Duration::from_secs(30);

/// The newer version, if there is one.
pub async fn check(app: &AppHandle) -> Result<Option<Update>, String> {
    app.updater_builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())
}

/// Downloads the installer, checks its signature and runs it (quietly; Windows closes the app while it installs).
/// `progress` gets the bytes downloaded so far and the total, when the server says it.
pub async fn install(
    update: Update,
    mut progress: impl FnMut(u64, Option<u64>) + Send + 'static,
) -> Result<(), String> {
    let mut done: u64 = 0;
    update
        .download_and_install(
            move |chunk, total| {
                done += chunk as u64;
                progress(done, total);
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())
}
