//! Updates: a check once a day while "Check for updates" is on (Settings), one Windows notification per new version,
//! and installing when the user clicks "Update now" (never by itself). The request is `network/updates.rs`; how a
//! release gets there is docs/RELEASING.md.

use crate::model::UpdateInfo;
use crate::store::Store;
use crate::{debug, notify, now_ms, release_notes, AppState};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

/// Time between automatic checks. Counted from the last check saved in the database, so it holds across restarts
/// and sleep.
const CHECK_EVERY_MS: i64 = 24 * 3600 * 1000;

/// Called after each scan: checks when the setting is on and the last check is a day old.
pub(crate) async fn maybe_check(app: &AppHandle) {
    let state = app.state::<AppState>();
    if !state.settings.lock().unwrap().update_check {
        return;
    }
    let last = state
        .store
        .get("update-checked")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    if now_ms() - last >= CHECK_EVERY_MS {
        let _ = check_now(app).await;
    }
}

/// Asks for a newer version now (the daily check, "Check now" in Settings, `--run update-check`).
pub(crate) async fn check_now(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let state = app.state::<AppState>();
    let result = crate::network::updates::check(app).await;
    // a failed check still counts, so an offline PC doesn't retry after every scan
    let _ = state.store.set("update-checked", &now_ms().to_string()).await;
    let found = match result {
        Ok(found) => found,
        Err(e) => {
            debug::log(app, &format!("update check failed: {e}"));
            return Err(friendly_error(&e));
        }
    };
    let info = found.map(|u| UpdateInfo {
        version: u.version.clone(),
        notes: release_notes::parse(u.body.as_deref().unwrap_or_default()),
    });
    debug::log(
        app,
        &match &info {
            Some(i) => format!("update check: version {} is available", i.version),
            None => "update check: up to date".into(),
        },
    );
    *state.update.lock().unwrap() = info.clone();
    remember(&state.store, &app.package_info().version.to_string(), info.as_ref()).await;
    if let Some(i) = &info {
        tell_once(app, i).await;
    }
    let _ = app.emit("dashboard-updated", ());
    Ok(info)
}

/// Where the update that was found is kept, so "Update ready" is still there after a restart (the next check may be a day
/// away).
const FOUND_KEY: &str = "update-found";

/// Saves what the last check found, with the version it was found from.
async fn remember(store: &Store, running: &str, found: Option<&UpdateInfo>) {
    let _ = match found.and_then(|info| serde_json::to_string(&(running, info)).ok()) {
        Some(json) => store.set(FOUND_KEY, &json).await,
        None => store.remove(FOUND_KEY).await,
    };
}

/// The update found before the app was last closed; None once a different version runs (it was installed).
pub(crate) async fn recall(store: &Store, running: &str) -> Option<UpdateInfo> {
    let json = store.get(FOUND_KEY).await.ok()??;
    let (found_from, info): (String, UpdateInfo) = serde_json::from_str(&json).ok()?;
    (found_from == running).then_some(info)
}

/// One notification per version, so a daily check doesn't repeat it.
async fn tell_once(app: &AppHandle, info: &UpdateInfo) {
    let store = &app.state::<AppState>().store;
    if store.get("update-notified").await.ok().flatten().as_deref() == Some(info.version.as_str()) {
        return;
    }
    notify::show_note(
        app,
        &format!("Porchlight {} is available", info.version),
        "Open Porchlight's Settings to update. It takes a few seconds.",
    );
    let _ = store.set("update-notified", &info.version).await;
}

/// Downloads, checks and installs the newer version, then starts it. Only from "Update now".
pub(crate) async fn install(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    if state.updating.swap(true, Ordering::SeqCst) {
        return Err("The update is already being installed.".into());
    }
    let result = download_and_install(app).await;
    state.updating.store(false, Ordering::SeqCst);
    result?;
    app.restart();
}

async fn download_and_install(app: &AppHandle) -> Result<(), String> {
    let update = crate::network::updates::check(app)
        .await
        .map_err(|e| friendly_error(&e))?
        .ok_or("Porchlight is already up to date.")?;
    debug::log(app, &format!("installing version {}", update.version));
    let progress_app = app.clone();
    crate::network::updates::install(update, move |done, total| {
        let _ = progress_app.emit("update-progress", (done, total));
    })
    .await
    .map_err(|e| {
        debug::log(app, &format!("update failed: {e}"));
        format!("The update couldn't be installed ({e}). Nothing was changed; try again later.")
    })
}

/// Words for the window. The updater's own errors are technical; the common cases get a plain sentence.
fn friendly_error(error: &str) -> String {
    let e = error.to_lowercase();
    if e.contains("404") || e.contains("valid release json") {
        return "No published version was found. Try again later.".into();
    }
    if e.contains("signature") {
        return "The update was refused: its signature doesn't match, so it may not be genuine.".into();
    }
    if e.contains("dns") || e.contains("connect") || e.contains("timed out") || e.contains("timeout") {
        return "Couldn't reach GitHub. Check your internet connection and try again.".into();
    }
    format!("Couldn't check for updates ({error}).")
}

#[cfg(test)]
mod tests {
    use super::{friendly_error, recall, remember, UpdateInfo};
    use crate::store::Store;

    #[test]
    fn a_found_update_survives_a_restart() {
        tauri::async_runtime::block_on(async {
            let file = std::env::temp_dir().join(format!("porchlight-update-{}.db", std::process::id()));
            let _ = std::fs::remove_file(&file);
            let store = Store::open(&file).await.unwrap();
            assert!(recall(&store, "1.0.0").await.is_none());
            let info = UpdateInfo {
                version: "1.1.0".into(),
                notes: Default::default(),
            };
            remember(&store, "1.0.0", Some(&info)).await;
            assert_eq!(recall(&store, "1.0.0").await.unwrap().version, "1.1.0");
            assert!(recall(&store, "1.1.0").await.is_none(), "installed since");
            remember(&store, "1.0.0", None).await;
            assert!(recall(&store, "1.0.0").await.is_none(), "withdrawn");
        });
    }

    #[test]
    fn errors_are_said_plainly() {
        assert!(friendly_error("Could not fetch a valid release JSON from the remote").contains("No published version"));
        assert!(friendly_error("status 404 Not Found").contains("No published version"));
        assert!(friendly_error("signature verification failed").contains("not be genuine"));
        assert!(friendly_error("error sending request: dns error").contains("internet connection"));
        assert!(friendly_error("something new").contains("something new"));
    }

    fn json(text: &str) -> serde_json::Value {
        serde_json::from_str(text).unwrap()
    }

    /// The updater settings that keep updates safe and quiet (docs/RELEASING.md).
    #[test]
    fn updates_come_signed_from_this_repository_and_install_quietly() {
        let config = json(include_str!("../../tauri.conf.json"));
        let updater = &config["plugins"]["updater"];
        assert_eq!(
            updater["endpoints"][0],
            "https://github.com/nqble/porchlight/releases/latest/download/latest.json"
        );
        // "quiet" needs no admin rights only because the app installs per user
        assert_eq!(updater["windows"]["installMode"], "quiet");
        assert_eq!(config["bundle"]["windows"]["nsis"]["installMode"], "currentUser");
        // the public key must be a real minisign key, or every update would be refused
        public_key();
    }

    /// Normal builds don't sign anything (contributors have no key); only the release workflow adds
    /// tauri.release.conf.json, which makes the signed update files.
    #[test]
    fn only_release_builds_make_update_files() {
        let config = json(include_str!("../../tauri.conf.json"));
        assert!(config["bundle"]["createUpdaterArtifacts"].is_null());
        let release = json(include_str!("../../tauri.release.conf.json"));
        assert_eq!(release["bundle"]["createUpdaterArtifacts"], true);
    }

    fn public_key() -> minisign_verify::PublicKey {
        use base64::Engine as _;
        let config = json(include_str!("../../tauri.conf.json"));
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(config["plugins"]["updater"]["pubkey"].as_str().unwrap())
            .unwrap();
        let text = String::from_utf8(decoded).unwrap();
        minisign_verify::PublicKey::from_base64(text.lines().nth(1).unwrap()).unwrap()
    }

    /// Run by the release workflow after signing (PORCHLIGHT_INSTALLER = the installer's path): the signature the app will
    /// check must match the public key built into it, or every user's update would be refused.
    #[test]
    #[ignore = "needs a signed installer: PORCHLIGHT_INSTALLER=<path> cargo test -- --ignored"]
    fn the_signed_installer_matches_the_built_in_key() {
        use base64::Engine as _;
        let installer = std::env::var("PORCHLIGHT_INSTALLER").expect("set PORCHLIGHT_INSTALLER");
        let sig_file = std::fs::read_to_string(format!("{installer}.sig")).unwrap();
        let sig_text = String::from_utf8(
            base64::engine::general_purpose::STANDARD
                .decode(sig_file.trim())
                .unwrap(),
        )
        .unwrap();
        let signature = minisign_verify::Signature::decode(&sig_text).unwrap();
        let bytes = std::fs::read(&installer).unwrap();
        public_key()
            .verify(&bytes, &signature, false)
            .expect("signature does not match the public key");
    }

    /// An update is offered when the release's version is higher than the app's, so all three places must agree
    /// (tools/set-version.mjs changes them together).
    #[test]
    fn the_version_is_the_same_everywhere() {
        let version = env!("CARGO_PKG_VERSION");
        assert_eq!(json(include_str!("../../tauri.conf.json"))["version"], version);
        assert_eq!(json(include_str!("../../../package.json"))["version"], version);
    }
}
