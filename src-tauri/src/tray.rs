use crate::hid_manager::HidCommand;
use crate::models::{BatteryEstimate, ConnectionStatus, HeadsetState};
use crate::presets::builtin_presets;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub const TRAY_ID: &str = "main-tray";

static LAST_TRAY_SIG: OnceLock<Mutex<String>> = OnceLock::new();

pub fn init_tray(app: &AppHandle, tx: Sender<HidCommand>) -> tauri::Result<()> {
    let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    let menu = build_menu(app, &HeadsetState::default())?;

    let tx_menu = tx.clone();
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("HyperX Control — Disconnected")
        .menu(&menu)
        .on_menu_event(move |app, event| {
            let id = event.id.as_ref();
            match id {
                "show_hide" => toggle_window(app),
                "quit" => {
                    app.exit(0);
                }
                "mic_mute" => {
                    let _ = tx_menu.send(HidCommand::ToggleMicMute);
                }
                other if other.starts_with("preset:") => {
                    let preset_id = other.trim_start_matches("preset:").to_string();
                    let _ = tx_menu.send(HidCommand::SelectPreset { id: preset_id });
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn update_tray(app: &AppHandle, state: &HeadsetState) {
    let tooltip = build_tooltip(state);
    let custom_sig = state
        .custom_presets
        .iter()
        .take(6)
        .map(|p| format!("{}:{}", p.id, p.name))
        .collect::<Vec<_>>()
        .join(",");
    let sig = format!(
        "{tooltip}|{}|{:?}|{}|{:?}|{}|{custom_sig}",
        state.language,
        state.connection_status,
        state.capabilities.has_mic_mute,
        state.mic_muted,
        state.capabilities.has_eq_10band,
    );
    let cache = LAST_TRAY_SIG.get_or_init(|| Mutex::new(String::new()));
    if let Ok(mut last) = cache.lock() {
        if *last == sig {
            return;
        }
        *last = sig;
    }

    let app_handle = app.clone();
    let state_clone = state.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = app_handle.tray_by_id(TRAY_ID) else {
            return;
        };
        let _ = tray.set_tooltip(Some(&tooltip));
        if let Ok(menu) = build_menu(&app_handle, &state_clone) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

fn build_tooltip(state: &HeadsetState) -> String {
    let dev_name = state
        .active_device
        .as_ref()
        .map(|d| d.name.as_str())
        .unwrap_or("HyperX Control");

    match state.connection_status {
        ConnectionStatus::Connected | ConnectionStatus::Demo => {
            let mut parts = vec![dev_name.to_string()];
            if let Some(pct) = state.battery_percent {
                if let Some(ref est) = state.battery_estimate {
                    parts.push(format!("{pct}% (~{})", BatteryEstimate::format_hours(est.hours_24g)));
                } else {
                    parts.push(format!("{pct}%"));
                }
            } else if state.telemetry_blocked {
                parts.push("Write-only".to_string());
            }
            if let Some(muted) = state.mic_muted {
                parts.push(if muted { "Mic Muted" } else { "Mic Live" }.to_string());
            }
            parts.join(" · ")
        }
        ConnectionStatus::DongleOnly => format!("{dev_name} · Headset off"),
        ConnectionStatus::PermissionDenied => "HyperX Control · USB permission needed (udev)".to_string(),
        ConnectionStatus::Connecting => "HyperX Control · Connecting…".to_string(),
        ConnectionStatus::Disconnected => "HyperX Control · Disconnected".to_string(),
    }
}

fn build_menu(app: &AppHandle, state: &HeadsetState) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let status = MenuItem::with_id(app, "status", build_tooltip(state), false, None::<&str>)?;
    menu.append(&status)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    let is_live = matches!(
        state.connection_status,
        ConnectionStatus::Connected | ConnectionStatus::Demo
    );

    if is_live && state.capabilities.has_mic_mute {
        let mute_item = CheckMenuItem::with_id(
            app,
            "mic_mute",
            if state.language == "cs" { "Ztlumit mikrofon" } else { "Mic Mute" },
            true,
            state.mic_muted.unwrap_or(false),
            None::<&str>,
        )?;
        menu.append(&mute_item)?;
    }

    if state.capabilities.has_eq_10band || !is_live {
        let eq_sub = Submenu::new(
            app,
            if state.language == "cs" { "Rychlý EQ preset" } else { "Quick EQ Preset" },
            true,
        )?;
        let quick_ids = [
            "fps_footsteps",
            "fps_cs2_val",
            "movie_cinema",
            "music_flat",
            "music_bass",
            "music_vshape",
        ];
        for p in builtin_presets().into_iter().filter(|p| quick_ids.contains(&p.id.as_str())) {
            let item = MenuItem::with_id(app, format!("preset:{}", p.id), p.name, true, None::<&str>)?;
            eq_sub.append(&item)?;
        }
        if !state.custom_presets.is_empty() {
            eq_sub.append(&PredefinedMenuItem::separator(app)?)?;
            for p in state.custom_presets.iter().take(6) {
                let item = MenuItem::with_id(app, format!("preset:{}", p.id), &p.name, true, None::<&str>)?;
                eq_sub.append(&item)?;
            }
        }
        menu.append(&eq_sub)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let toggle = MenuItem::with_id(
        app,
        "show_hide",
        if state.language == "cs" { "Zobrazit / skrýt okno" } else { "Show / Hide Window" },
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        if state.language == "cs" { "Ukončit" } else { "Quit" },
        true,
        None::<&str>,
    )?;
    menu.append(&toggle)?;
    menu.append(&quit)?;
    Ok(menu)
}

pub fn toggle_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}
