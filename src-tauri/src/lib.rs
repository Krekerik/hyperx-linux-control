pub mod commands;
pub mod drivers;
pub mod hid_manager;
pub mod linux_setup;
pub mod models;
pub mod presets;
pub mod storage;
pub mod tray;

use hid_manager::HidManagerHandle;
use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .setup(|app| {
            let mgr = hid_manager::start_hid_manager(app.handle().clone());
            let _ = tray::init_tray(app.handle(), mgr.tx.clone());
            app.manage(mgr);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let minimize = window
                    .app_handle()
                    .state::<HidManagerHandle>()
                    .state
                    .lock()
                    .map(|s| s.minimize_to_tray)
                    .unwrap_or(true);
                if minimize {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::get_builtin_presets,
            commands::get_logs,
            commands::clear_logs,
            commands::connect_device,
            commands::start_demo,
            commands::disconnect,
            commands::refresh_state,
            commands::set_mic_mute,
            commands::set_sidetone,
            commands::set_sidetone_level,
            commands::set_voice_prompts,
            commands::set_playback_mute,
            commands::set_auto_off,
            commands::set_eq_slot,
            commands::set_eq_band,
            commands::apply_eq_curve,
            commands::select_preset,
            commands::save_custom_preset,
            commands::rename_custom_preset,
            commands::overwrite_custom_preset,
            commands::delete_custom_preset,
            commands::export_presets_json,
            commands::import_presets_json,
            commands::set_live_apply,
            commands::set_extended_range,
            commands::set_auto_poll,
            commands::set_minimize_to_tray,
            commands::set_language,
            commands::get_linux_diagnostics,
            commands::install_udev_rules,
            commands::apply_runtime_quirk,
            commands::read_text_file,
            commands::write_text_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running HyperX Control");
}
