//! Everything the window can ask the Rust side to do. Each command is typed for the interface by tauri-specta,
//! which writes `ui/src/data/bindings.ts` (run `cargo test export_bindings` after changing one).
//! The commands are grouped by what they act on; the work itself lives in `checks/` and `store.rs`.

mod checks;
mod dashboard;
mod developer;
mod devices;
mod export;
mod settings;
mod updates;

pub(crate) fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new().commands(tauri_specta::collect_commands![
        dashboard::get_dashboard,
        checks::scan_now,
        devices::set_nickname,
        devices::mark_known,
        settings::set_autostart,
        settings::set_theme,
        devices::set_watch,
        devices::dismiss_alert,
        devices::check_ports,
        devices::ip_history,
        devices::forget_device,
        settings::set_home_wifi,
        settings::set_settings,
        checks::run_online_checks,
        checks::run_speed_test,
        checks::check_router_network,
        checks::accept_dhcp_server,
        checks::prepare_browser,
        checks::open_help,
        checks::open_repository,
        export::export_data,
        developer::debug_info,
        developer::debug_action,
        developer::open_data_folder,
        updates::check_for_update,
        updates::install_update,
        updates::release_notes,
        updates::release_notes_seen,
        updates::open_release_notes,
    ])
}
