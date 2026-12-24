use crate::drivers::{
    demo::{DemoCloud3sDriver, DemoIo},
    find_spec, format_hex, HeadsetDriver, HeadsetEvent, HidIo,
};
use crate::models::{
    BatteryEstimate, ChargingState, ConnectionStatus, DiscoveredDevice, DriverCapabilities,
    EqSyncStatus, HeadsetState, PacketLogEntry,
};
use crate::presets::find_builtin;
use crate::storage::{normalize_gains, AppPrefs, PresetStore};
use crate::tray::update_tray;
use hidapi::HidApi;
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

pub enum HidCommand {
    ConnectDevice { id: String },
    StartDemo,
    Disconnect,
    Rescan,
    RefreshAll,
    SetMicMute(bool),
    ToggleMicMute,
    SetSidetone(bool),
    SetSidetoneLevel(i16),
    SetVoicePrompts(bool),
    SetPlaybackMute(bool),
    SetAutoOffSeconds(u32),
    SetEqSlot(u8),
    SetEqBand { band: usize, gain_db: f32 },
    ApplyEqCurve { depop: bool },
    SelectPreset { id: String },
    SetLiveApply(bool),
    SetExtendedRange(bool),
    SetAutoPoll(bool),
    SetMinimizeToTray(bool),
    SetLanguage(String),
    SaveCustomPreset { name: String },
    RenameCustomPreset { id: String, new_name: String },
    OverwriteCustomPreset { id: String },
    DeleteCustomPreset { id: String },
    ImportPresetsJson { raw: String },
    ClearLogs,
}

pub struct HidManagerHandle {
    pub tx: Sender<HidCommand>,
    pub state: Arc<Mutex<HeadsetState>>,
    pub logs: Arc<Mutex<Vec<PacketLogEntry>>>,
    pub store: Arc<PresetStore>,
    pub prefs: Arc<Mutex<AppPrefs>>,
}

struct ActiveSession {
    driver: Box<dyn HeadsetDriver>,
    io: Box<dyn HidIo>,
    device: DiscoveredDevice,
    is_demo: bool,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn discover_devices(api: &HidApi) -> Vec<DiscoveredDevice> {
    // Pick the single best control interface per (vid, pid) to avoid duplicate entries.
    let mut best: HashMap<(u16, u16), (i32, DiscoveredDevice)> = HashMap::new();
    for info in api.device_list() {
        let vid = info.vendor_id();
        let pid = info.product_id();
        let Some(spec) = find_spec(vid, pid) else {
            continue;
        };
        let path_str = info.path().to_string_lossy().to_string();
        let mut score = 0i32;
        if let Some(pref_up) = spec.preferred_usage_page {
            if info.usage_page() == pref_up {
                score += 100;
            }
        }
        if let Some(pref_if) = spec.preferred_interface {
            if info.interface_number() == pref_if {
                score += 50;
            }
        }
        let candidate = DiscoveredDevice {
            id: format!("{vid:04x}:{pid:04x}:{path_str}"),
            model_key: spec.model_key.to_string(),
            name: spec.display_name.to_string(),
            vid,
            pid,
            path: path_str,
            is_demo: false,
        };
        let replace = best.get(&(vid, pid)).map(|(s, _)| score > *s).unwrap_or(true);
        if replace {
            best.insert((vid, pid), (score, candidate));
        }
    }
    let mut list: Vec<_> = best.into_values().map(|(_, d)| d).collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

fn apply_events(state: &mut HeadsetState, events: Vec<HeadsetEvent>, is_demo: bool) {
    let caps = state.capabilities.clone();
    for ev in events {
        match ev {
            HeadsetEvent::Link(linked) => {
                state.connection_status = if is_demo {
                    ConnectionStatus::Demo
                } else if linked {
                    ConnectionStatus::Connected
                } else {
                    ConnectionStatus::DongleOnly
                };
            }
            HeadsetEvent::Battery(pct) => {
                state.battery_percent = Some(pct);
                state.battery_estimate = Some(BatteryEstimate::compute(
                    pct,
                    state.charging_state,
                    &caps,
                ));
            }
            HeadsetEvent::BatteryVoltageMv(mv) => {
                state.battery_voltage_mv = Some(mv);
            }
            HeadsetEvent::Charging(chg) => {
                state.charging_state = chg;
                if let Some(pct) = state.battery_percent {
                    state.battery_estimate = Some(BatteryEstimate::compute(pct, chg, &caps));
                }
            }
            HeadsetEvent::Color(c) => state.sku_color = Some(c),
            HeadsetEvent::MicMute(m) => state.mic_muted = Some(m),
            HeadsetEvent::Sidetone(s) => state.sidetone_enabled = Some(s),
            HeadsetEvent::SidetoneLevel(l) => state.sidetone_level = Some(l),
            HeadsetEvent::VoicePrompts(v) => state.voice_prompts_enabled = Some(v),
            HeadsetEvent::PlaybackMute(m) => state.playback_muted = Some(m),
            HeadsetEvent::AutoOffSeconds(s) => state.auto_off_seconds = Some(s),
            HeadsetEvent::EqSlot(s) => state.eq_slot = Some(s),
            HeadsetEvent::ChatMix(c) => state.chatmix = Some(c),
            HeadsetEvent::MicBoomRaw(b) => state.mic_boom_raw = Some(b),
            HeadsetEvent::InfoHex(h) => state.raw_info_hex = Some(h),
        }
    }
}

pub fn start_hid_manager(app: AppHandle) -> HidManagerHandle {
    let store = Arc::new(PresetStore::new(PresetStore::default_path()));
    let loaded_prefs = store.load();
    let initial_state = HeadsetState {
        eq_gains: loaded_prefs.current_gains.clone(),
        active_preset_id: loaded_prefs.active_preset_id.clone(),
        custom_presets: loaded_prefs.custom_presets.clone(),
        eq_live_apply: loaded_prefs.live_apply,
        eq_extended_range: loaded_prefs.extended_range,
        auto_poll: loaded_prefs.auto_poll,
        minimize_to_tray: loaded_prefs.minimize_to_tray,
        language: loaded_prefs.language.clone(),
        ..Default::default()
    };

    let state = Arc::new(Mutex::new(initial_state));
    let logs = Arc::new(Mutex::new(Vec::<PacketLogEntry>::new()));
    let prefs = Arc::new(Mutex::new(loaded_prefs));
    let (tx, rx): (Sender<HidCommand>, Receiver<HidCommand>) = mpsc::channel();

    let state_clone = Arc::clone(&state);
    let logs_clone = Arc::clone(&logs);
    let store_clone = Arc::clone(&store);
    let prefs_clone = Arc::clone(&prefs);

    thread::spawn(move || {
        let mut api = HidApi::new().ok();
        let mut session: Option<ActiveSession> = None;
        let mut auto_reconnect = true;
        let mut failed_open: Option<(String, u8)> = None;
        let mut last_scan = Instant::now() - Duration::from_secs(10);
        let mut last_poll = Instant::now();

        let publish_state = |snap: &HeadsetState| {
            let _ = app.emit("headset-state", snap);
            update_tray(&app, snap);
        };

        let mut push_log = |dir: &str, summary: &str, bytes: &[u8]| {
            let entry = PacketLogEntry {
                timestamp_ms: now_ms(),
                direction: dir.to_string(),
                summary: summary.to_string(),
                hex: if bytes.is_empty() {
                    String::new()
                } else {
                    format_hex(bytes)
                },
            };
            if let Ok(mut guard) = logs_clone.lock() {
                if guard.len() >= 400 {
                    guard.remove(0);
                }
                guard.push(entry.clone());
            }
            let _ = app.emit("packet-log", &entry);
        };

        // Initial scan & auto-connect if a supported dongle is present
        if let Some(ref a) = api {
            let found = discover_devices(a);
            let snap = state_clone.lock().ok().map(|mut st| {
                st.discovered_devices = found.clone();
                st.clone()
            });
            if let Some(ref s) = snap {
                publish_state(s);
            }
            if let Some(first) = found.first() {
                if !open_real_device(
                    a,
                    first,
                    &mut session,
                    &state_clone,
                    &mut push_log,
                    &publish_state,
                ) {
                    failed_open = Some((first.id.clone(), 1));
                }
            }
        }

        loop {
            // Drain pending commands
            let mut had_cmd = false;
            while let Ok(cmd) = rx.try_recv() {
                had_cmd = true;
                match cmd {
                    HidCommand::StartDemo => {
                        let mut drv: Box<dyn HeadsetDriver> = Box::new(DemoCloud3sDriver::default());
                        let io: Box<dyn HidIo> = Box::new(DemoIo);
                        let dev = DiscoveredDevice {
                            id: "demo:cloud3s".to_string(),
                            model_key: "cloud3s".to_string(),
                            name: "HyperX Cloud III S Wireless (Demo)".to_string(),
                            vid: 0x03F0,
                            pid: 0x06BE,
                            path: "demo".to_string(),
                            is_demo: true,
                        };
                        let res = drv.refresh_all(io.as_ref(), &mut push_log);
                        let snap = state_clone.lock().ok().map(|mut st| {
                            clear_readings(&mut st);
                            st.capabilities = drv.capabilities();
                            st.active_device = Some(dev.clone());
                            st.connection_status = ConnectionStatus::Demo;
                            st.telemetry_blocked = false;
                            st.eq_sync_status = EqSyncStatus::LocalSaved;
                            st.last_error = None;
                            apply_events(&mut st, res.events, true);
                            st.clone()
                        });
                        if let Some(ref s) = snap {
                            publish_state(s);
                        }
                        session = Some(ActiveSession {
                            driver: drv,
                            io,
                            device: dev,
                            is_demo: true,
                        });
                    }
                    HidCommand::ConnectDevice { id } => {
                        auto_reconnect = true;
                        failed_open = None;
                        if let Some(ref mut a) = api {
                            let _ = a.refresh_devices();
                            let found = discover_devices(a);
                            if let Ok(mut st) = state_clone.lock() {
                                st.discovered_devices = found.clone();
                            }
                            if let Some(target) = found.into_iter().find(|d| d.id == id) {
                                if !open_real_device(
                                    a,
                                    &target,
                                    &mut session,
                                    &state_clone,
                                    &mut push_log,
                                    &publish_state,
                                ) {
                                    failed_open = Some((target.id.clone(), 1));
                                }
                            }
                        }
                    }
                    HidCommand::Disconnect => {
                        auto_reconnect = false;
                        failed_open = None;
                        session = None;
                        let snap = state_clone.lock().ok().map(|mut st| {
                            clear_readings(&mut st);
                            st.active_device = None;
                            st.capabilities = DriverCapabilities::default();
                            st.connection_status = ConnectionStatus::Disconnected;
                            st.last_error = None;
                            st.clone()
                        });
                        if let Some(ref s) = snap {
                            publish_state(s);
                        }
                    }
                    HidCommand::Rescan => {
                        auto_reconnect = true;
                        failed_open = None;
                        last_scan = Instant::now() - Duration::from_secs(10);
                    }
                    HidCommand::RefreshAll => {
                        if let Some(ref mut s) = session {
                            let res = s.driver.refresh_all(s.io.as_ref(), &mut push_log);
                            let snap = state_clone.lock().ok().map(|mut st| {
                                st.telemetry_blocked = res.telemetry_blocked;
                                apply_events(&mut st, res.events, s.is_demo);
                                st.clone()
                            });
                            if let Some(ref snap) = snap {
                                publish_state(snap);
                            }
                        }
                    }
                    HidCommand::SetMicMute(muted) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.mic_muted = Some(muted);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s.driver.set_mic_mute(s.io.as_ref(), muted, &mut push_log);
                        }
                    }
                    HidCommand::ToggleMicMute => {
                        let next = state_clone
                            .lock()
                            .ok()
                            .and_then(|st| st.mic_muted)
                            .map(|m| !m)
                            .unwrap_or(true);
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.mic_muted = Some(next);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s.driver.set_mic_mute(s.io.as_ref(), next, &mut push_log);
                        }
                    }
                    HidCommand::SetSidetone(en) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.sidetone_enabled = Some(en);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s.driver.set_sidetone(s.io.as_ref(), en, &mut push_log);
                        }
                    }
                    HidCommand::SetSidetoneLevel(lvl) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.sidetone_level = Some(lvl);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s
                                .driver
                                .set_sidetone_level(s.io.as_ref(), lvl, &mut push_log);
                        }
                    }
                    HidCommand::SetVoicePrompts(en) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.voice_prompts_enabled = Some(en);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s
                                .driver
                                .set_voice_prompts(s.io.as_ref(), en, &mut push_log);
                        }
                    }
                    HidCommand::SetPlaybackMute(m) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.playback_muted = Some(m);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s.driver.set_playback_mute(s.io.as_ref(), m, &mut push_log);
                        }
                    }
                    HidCommand::SetAutoOffSeconds(sec) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.auto_off_seconds = Some(sec);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s
                                .driver
                                .set_auto_off_seconds(s.io.as_ref(), sec, &mut push_log);
                        }
                    }
                    HidCommand::SetEqSlot(slot) => {
                        let snap = state_clone.lock().ok().map(|mut st| {
                            st.eq_slot = Some(slot);
                            st.clone()
                        });
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if let Some(ref mut s) = session {
                            let _ = s.driver.set_eq_slot(s.io.as_ref(), slot, &mut push_log);
                        }
                    }
                    HidCommand::SetEqBand { band, gain_db } => {
                        let (live, clamped, snap) = if let (Ok(mut st), Ok(mut pr)) =
                            (state_clone.lock(), prefs_clone.lock())
                        {
                            let range = if st.eq_extended_range { 12.0 } else { 8.0 };
                            let clamped = (gain_db.clamp(-range, range) * 10.0).round() / 10.0;
                            if band < st.eq_gains.len() {
                                st.eq_gains[band] = clamped;
                            }
                            st.active_preset_id = None;
                            st.eq_sync_status = EqSyncStatus::Modified;
                            pr.current_gains = st.eq_gains.clone();
                            pr.active_preset_id = None;
                            store_clone.save(&pr);
                            (st.eq_live_apply, clamped, Some(st.clone()))
                        } else {
                            (false, gain_db, None)
                        };
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if live {
                            if let Some(ref mut s) = session {
                                if s.driver.capabilities().has_eq_10band {
                                    let _ = s.driver.set_eq_band(
                                        s.io.as_ref(),
                                        band,
                                        clamped,
                                        false,
                                        &mut push_log,
                                    );
                                }
                            }
                        }
                    }
                    HidCommand::ApplyEqCurve { depop } => {
                        let gains = state_clone
                            .lock()
                            .map(|st| normalize_gains(&st.eq_gains))
                            .unwrap_or_else(|_| vec![0.0; 10]);
                        if let Some(ref mut s) = session {
                            if s.driver.capabilities().has_eq_10band
                                && s.driver
                                    .apply_eq_curve(s.io.as_ref(), &gains, depop, &mut push_log)
                                    .is_ok()
                            {
                                let snap = state_clone.lock().ok().map(|mut st| {
                                    st.eq_sync_status = EqSyncStatus::Applied;
                                    st.clone()
                                });
                                if let Some(ref snap) = snap {
                                    publish_state(snap);
                                }
                            }
                        }
                    }
                    HidCommand::SelectPreset { id } => {
                        let preset_gains = find_builtin(&id).map(|p| p.gains).or_else(|| {
                            prefs_clone.lock().ok().and_then(|pr| {
                                pr.custom_presets
                                    .iter()
                                    .find(|p| p.id == id)
                                    .map(|p| p.gains.clone())
                            })
                        });
                        if let Some(gains) = preset_gains {
                            let norm = normalize_gains(&gains);
                            let (live, snap) = if let (Ok(mut st), Ok(mut pr)) =
                                (state_clone.lock(), prefs_clone.lock())
                            {
                                st.eq_gains = norm.clone();
                                st.active_preset_id = Some(id.clone());
                                st.eq_sync_status = EqSyncStatus::Modified;
                                pr.current_gains = norm.clone();
                                pr.active_preset_id = Some(id);
                                store_clone.save(&pr);
                                (st.eq_live_apply, Some(st.clone()))
                            } else {
                                (false, None)
                            };
                            if let Some(ref snap) = snap {
                                publish_state(snap);
                            }
                            if live {
                                if let Some(ref mut s) = session {
                                    if s.driver.capabilities().has_eq_10band
                                        && s.driver
                                            .apply_eq_curve(s.io.as_ref(), &norm, true, &mut push_log)
                                            .is_ok()
                                    {
                                        let snap = state_clone.lock().ok().map(|mut st| {
                                            st.eq_sync_status = EqSyncStatus::Applied;
                                            st.clone()
                                        });
                                        if let Some(ref snap) = snap {
                                            publish_state(snap);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    HidCommand::SetLiveApply(en) => update_pref_bool(
                        &state_clone,
                        &prefs_clone,
                        &store_clone,
                        &publish_state,
                        |st, pr| {
                            st.eq_live_apply = en;
                            pr.live_apply = en;
                        },
                    ),
                    HidCommand::SetExtendedRange(en) => update_pref_bool(
                        &state_clone,
                        &prefs_clone,
                        &store_clone,
                        &publish_state,
                        |st, pr| {
                            st.eq_extended_range = en;
                            pr.extended_range = en;
                            if !en {
                                for g in &mut st.eq_gains {
                                    *g = g.clamp(-8.0, 8.0);
                                }
                                pr.current_gains = st.eq_gains.clone();
                            }
                        },
                    ),
                    HidCommand::SetAutoPoll(en) => update_pref_bool(
                        &state_clone,
                        &prefs_clone,
                        &store_clone,
                        &publish_state,
                        |st, pr| {
                            st.auto_poll = en;
                            pr.auto_poll = en;
                        },
                    ),
                    HidCommand::SetMinimizeToTray(en) => update_pref_bool(
                        &state_clone,
                        &prefs_clone,
                        &store_clone,
                        &publish_state,
                        |st, pr| {
                            st.minimize_to_tray = en;
                            pr.minimize_to_tray = en;
                        },
                    ),
                    HidCommand::SetLanguage(lang) => update_pref_bool(
                        &state_clone,
                        &prefs_clone,
                        &store_clone,
                        &publish_state,
                        |st, pr| {
                            st.language = lang.clone();
                            pr.language = lang;
                        },
                    ),
                    HidCommand::SaveCustomPreset { name } => {
                        let snap = if let (Ok(mut st), Ok(mut pr)) =
                            (state_clone.lock(), prefs_clone.lock())
                        {
                            let gains = st.eq_gains.clone();
                            let created = store_clone.save_custom_preset(&mut pr, &name, &gains);
                            st.custom_presets = pr.custom_presets.clone();
                            st.active_preset_id = Some(created.id);
                            Some(st.clone())
                        } else {
                            None
                        };
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                    }
                    HidCommand::RenameCustomPreset { id, new_name } => {
                        let snap = if let (Ok(mut st), Ok(mut pr)) =
                            (state_clone.lock(), prefs_clone.lock())
                        {
                            store_clone.rename_custom_preset(&mut pr, &id, &new_name);
                            st.custom_presets = pr.custom_presets.clone();
                            Some(st.clone())
                        } else {
                            None
                        };
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                    }
                    HidCommand::OverwriteCustomPreset { id } => {
                        let snap = if let (Ok(mut st), Ok(mut pr)) =
                            (state_clone.lock(), prefs_clone.lock())
                        {
                            let gains = st.eq_gains.clone();
                            store_clone.overwrite_custom_preset(&mut pr, &id, &gains);
                            st.custom_presets = pr.custom_presets.clone();
                            Some(st.clone())
                        } else {
                            None
                        };
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                    }
                    HidCommand::DeleteCustomPreset { id } => {
                        let snap = if let (Ok(mut st), Ok(mut pr)) =
                            (state_clone.lock(), prefs_clone.lock())
                        {
                            store_clone.delete_custom_preset(&mut pr, &id);
                            st.custom_presets = pr.custom_presets.clone();
                            st.active_preset_id = pr.active_preset_id.clone();
                            Some(st.clone())
                        } else {
                            None
                        };
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                    }
                    HidCommand::ImportPresetsJson { raw } => {
                        let snap = if let (Ok(mut st), Ok(mut pr)) =
                            (state_clone.lock(), prefs_clone.lock())
                        {
                            let res = store_clone.import_web_control_json(&mut pr, &raw);
                            if res.error.is_none() {
                                st.custom_presets = pr.custom_presets.clone();
                                if let Some(cur) = res.imported_current {
                                    st.eq_gains = cur;
                                    st.active_preset_id = None;
                                    st.eq_sync_status = EqSyncStatus::LocalSaved;
                                }
                            } else {
                                st.last_error = res.error;
                            }
                            Some(st.clone())
                        } else {
                            None
                        };
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                    }
                    HidCommand::ClearLogs => {
                        if let Ok(mut guard) = logs_clone.lock() {
                            guard.clear();
                        }
                    }
                }
            }

            // Poll active session for unsolicited events
            let mut drop_session = false;
            if let Some(ref mut s) = session {
                match s.driver.poll_events(s.io.as_ref(), 180, &mut push_log) {
                    Ok(evs) => {
                        if !evs.is_empty() {
                            let link_reconnected =
                                evs.iter().any(|e| matches!(e, HeadsetEvent::Link(true)));
                            let snap = state_clone.lock().ok().map(|mut st| {
                                apply_events(&mut st, evs, s.is_demo);
                                st.clone()
                            });
                            if let Some(ref snap) = snap {
                                publish_state(snap);
                            }
                            if link_reconnected && !s.is_demo {
                                let res = s.driver.refresh_all(s.io.as_ref(), &mut push_log);
                                let snap = state_clone.lock().ok().map(|mut st| {
                                    st.telemetry_blocked = res.telemetry_blocked;
                                    apply_events(&mut st, res.events, false);
                                    st.clone()
                                });
                                if let Some(ref snap) = snap {
                                    publish_state(snap);
                                }
                            }
                        }

                        // Periodic lightweight poll (5s while DongleOnly, 30s when Connected & telemetry not blocked)
                        let (auto_poll, is_dongle_only) = state_clone
                            .lock()
                            .map(|st| {
                                (
                                    st.auto_poll,
                                    st.connection_status == ConnectionStatus::DongleOnly,
                                )
                            })
                            .unwrap_or((false, false));
                        let should_poll = if !s.is_demo && is_dongle_only {
                            last_poll.elapsed() >= Duration::from_secs(5)
                        } else {
                            !s.is_demo
                                && auto_poll
                                && !s.driver.is_telemetry_blocked()
                                && last_poll.elapsed() >= Duration::from_secs(30)
                        };
                        if should_poll {
                            last_poll = Instant::now();
                            let res = s.driver.refresh_all(s.io.as_ref(), &mut push_log);
                            let snap = state_clone.lock().ok().map(|mut st| {
                                st.telemetry_blocked = res.telemetry_blocked;
                                apply_events(&mut st, res.events, false);
                                st.clone()
                            });
                            if let Some(ref snap) = snap {
                                publish_state(snap);
                            }
                        }
                    }
                    Err(err) => {
                        push_log(
                            "er",
                            &format!("Device disconnected ({}): {err}", s.device.name),
                            &[],
                        );
                        drop_session = true;
                    }
                }
            }
            if drop_session {
                session = None;
                let snap = state_clone.lock().ok().map(|mut st| {
                    clear_readings(&mut st);
                    st.active_device = None;
                    st.capabilities = DriverCapabilities::default();
                    st.connection_status = ConnectionStatus::Disconnected;
                    st.last_error = None;
                    st.clone()
                });
                if let Some(ref snap) = snap {
                    publish_state(snap);
                }
                last_scan = Instant::now() - Duration::from_secs(10);
                continue;
            }

            if session.is_none() {
                // Periodic hot-plug scan when disconnected
                if last_scan.elapsed() >= Duration::from_millis(1500) {
                    last_scan = Instant::now();
                    if api.is_none() {
                        api = HidApi::new().ok();
                    }
                    if let Some(ref mut a) = api {
                        let _ = a.refresh_devices();
                        let found = discover_devices(a);
                        let (changed, snap) = state_clone
                            .lock()
                            .ok()
                            .map(|mut st| {
                                if st.discovered_devices != found {
                                    st.discovered_devices = found.clone();
                                    (true, Some(st.clone()))
                                } else {
                                    (false, None)
                                }
                            })
                            .unwrap_or((false, None));
                        if changed {
                            failed_open = None;
                        }
                        if let Some(ref snap) = snap {
                            publish_state(snap);
                        }
                        if auto_reconnect {
                            if let Some(first) = found.first() {
                                let attempts = failed_open
                                    .as_ref()
                                    .filter(|(id, _)| id == &first.id)
                                    .map(|(_, n)| *n)
                                    .unwrap_or(0);
                                if attempts < 3 {
                                    if open_real_device(
                                        a,
                                        first,
                                        &mut session,
                                        &state_clone,
                                        &mut push_log,
                                        &publish_state,
                                    ) {
                                        failed_open = None;
                                    } else {
                                        failed_open = Some((first.id.clone(), attempts + 1));
                                    }
                                }
                            }
                        }
                    }
                }
                if !had_cmd {
                    thread::sleep(Duration::from_millis(120));
                }
            }
        }
    });

    HidManagerHandle {
        tx,
        state,
        logs,
        store,
        prefs,
    }
}

fn open_real_device(
    api: &HidApi,
    target: &DiscoveredDevice,
    session: &mut Option<ActiveSession>,
    state: &Arc<Mutex<HeadsetState>>,
    push_log: &mut dyn FnMut(&str, &str, &[u8]),
    publish_state: &dyn Fn(&HeadsetState),
) -> bool {
    let Some(spec) = find_spec(target.vid, target.pid) else {
        return false;
    };
    let Ok(cpath) = CString::new(target.path.as_str()) else {
        return false;
    };
    match api.open_path(&cpath) {
        Ok(device) => {
            let mut drv = (spec.factory)();
            let io: Box<dyn HidIo> = Box::new(device);
            push_log(
                "in",
                &format!("Opened {} ({:04x}:{:04x})", target.name, target.vid, target.pid),
                &[],
            );
            let res = drv.refresh_all(io.as_ref(), push_log);
            let snap = state.lock().ok().map(|mut st| {
                clear_readings(&mut st);
                st.capabilities = drv.capabilities();
                st.active_device = Some(target.clone());
                st.connection_status = if res.linked {
                    ConnectionStatus::Connected
                } else {
                    ConnectionStatus::DongleOnly
                };
                st.telemetry_blocked = res.telemetry_blocked;
                st.eq_sync_status = EqSyncStatus::LocalSaved;
                st.last_error = None;
                apply_events(&mut st, res.events, false);
                st.clone()
            });
            if let Some(ref snap) = snap {
                publish_state(snap);
            }
            *session = Some(ActiveSession {
                driver: drv,
                io,
                device: target.clone(),
                is_demo: false,
            });
            true
        }
        Err(err) => {
            let msg = err.to_string();
            let perm = msg.to_lowercase().contains("permission")
                || msg.to_lowercase().contains("access");
            push_log("er", &format!("Failed to open HID device: {msg}"), &[]);
            let snap = state.lock().ok().map(|mut st| {
                st.connection_status = if perm {
                    ConnectionStatus::PermissionDenied
                } else {
                    ConnectionStatus::Disconnected
                };
                st.last_error = Some(msg);
                st.clone()
            });
            if let Some(ref snap) = snap {
                publish_state(snap);
            }
            false
        }
    }
}

fn clear_readings(st: &mut HeadsetState) {
    st.battery_percent = None;
    st.charging_state = ChargingState::Unknown;
    st.battery_estimate = None;
    st.battery_voltage_mv = None;
    st.sku_color = None;
    st.mic_muted = None;
    st.sidetone_enabled = None;
    st.sidetone_level = None;
    st.voice_prompts_enabled = None;
    st.playback_muted = None;
    st.auto_off_seconds = None;
    st.eq_slot = None;
    st.chatmix = None;
    st.mic_boom_raw = None;
    st.raw_info_hex = None;
    st.telemetry_blocked = false;
}

fn update_pref_bool(
    state: &Arc<Mutex<HeadsetState>>,
    prefs: &Arc<Mutex<AppPrefs>>,
    store: &Arc<PresetStore>,
    publish_state: &dyn Fn(&HeadsetState),
    apply: impl FnOnce(&mut HeadsetState, &mut AppPrefs),
) {
    let snap = if let (Ok(mut st), Ok(mut pr)) = (state.lock(), prefs.lock()) {
        apply(&mut st, &mut pr);
        store.save(&pr);
        Some(st.clone())
    } else {
        None
    };
    if let Some(ref snap) = snap {
        publish_state(snap);
    }
}
