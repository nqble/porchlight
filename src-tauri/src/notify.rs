//! Windows notifications, and the name the app uses for a device in them.

use crate::store::Change;
use crate::AppState;
use crate::{debug, model};
use model::Device;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

/// Security warnings (Settings: "Security warnings").
pub(crate) fn notify(app: &AppHandle, title: &str, body: &str) {
    if app.state::<AppState>().settings.lock().unwrap().notify_security {
        show_note(app, title, body);
    }
}

pub(crate) fn show_note(app: &AppHandle, title: &str, body: &str) {
    debug::log(app, &format!("notification: {title}"));
    let _ = app.notification().builder().title(title).body(body).show();
}

/// The name the dashboard shows for a device.
pub(crate) fn device_label(d: &Device) -> String {
    if let Some(n) = &d.nickname {
        return n.clone();
    }
    if d.mac == "THIS-PC" {
        return "This PC".into();
    }
    if let Some(n) = &d.name {
        return n.clone();
    }
    if let Some(v) = &d.vendor {
        return format!("{v} device");
    }
    "An unnamed device".into()
}

/// Saves the alert for a change and notifies. False when it couldn't be saved: the caller then keeps the old value, so
/// the change is reported next time.
pub(crate) async fn report_change(
    app: &AppHandle,
    t: i64,
    kind: &str,
    change: Change<'_>,
    title: &str,
    body: &str,
) -> bool {
    let store = &app.state::<AppState>().store;
    let saved = store.add_change_alert(t, kind, change, title, body).await;
    if saved == Ok(true) {
        notify(app, title, body);
    }
    saved.is_ok()
}
