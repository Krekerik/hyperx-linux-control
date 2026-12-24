use crate::hid_manager::{HidCommand, HidManagerHandle};
use crate::linux_setup::{self, LinuxDiagnostics};
use crate::models::{EqPreset, HeadsetState, PacketLogEntry};
use crate::presets::builtin_presets;
use crate::storage::PresetStore;
use tauri::State;

#[tauri::command]
pub fn get_state(mgr: State<'_, HidManagerHandle>) -> HeadsetState {
    mgr.state.lock().map(|s| s.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn get_builtin_presets() -> Vec<EqPreset> {
    builtin_presets()
}

#[tauri::command]
pub fn get_logs(mgr: State<'_, HidManagerHandle>) -> Vec<PacketLogEntry> {
    mgr.logs.lock().map(|l| l.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn clear_logs(mgr: State<'_, HidManagerHandle>) {
    let _ = mgr.tx.send(HidCommand::ClearLogs);
}

#[tauri::command]
pub fn connect_device(mgr: State<'_, HidManagerHandle>, id: String) {
    let _ = mgr.tx.send(HidCommand::ConnectDevice { id });
}

#[tauri::command]
pub fn start_demo(mgr: State<'_, HidManagerHandle>) {
    let _ = mgr.tx.send(HidCommand::StartDemo);
}

#[tauri::command]
pub fn disconnect(mgr: State<'_, HidManagerHandle>) {
    let _ = mgr.tx.send(HidCommand::Disconnect);
}

#[tauri::command]
pub fn refresh_state(mgr: State<'_, HidManagerHandle>) {
    let _ = mgr.tx.send(HidCommand::RefreshAll);
}

#[tauri::command]
pub fn set_mic_mute(mgr: State<'_, HidManagerHandle>, muted: bool) {
    let _ = mgr.tx.send(HidCommand::SetMicMute(muted));
}

#[tauri::command]
pub fn set_sidetone(mgr: State<'_, HidManagerHandle>, enabled: bool) {
    let _ = mgr.tx.send(HidCommand::SetSidetone(enabled));
}

#[tauri::command]
pub fn set_sidetone_level(mgr: State<'_, HidManagerHandle>, level: i16) {
    let _ = mgr.tx.send(HidCommand::SetSidetoneLevel(level));
}

#[tauri::command]
pub fn set_voice_prompts(mgr: State<'_, HidManagerHandle>, enabled: bool) {
    let _ = mgr.tx.send(HidCommand::SetVoicePrompts(enabled));
}

#[tauri::command]
pub fn set_playback_mute(mgr: State<'_, HidManagerHandle>, muted: bool) {
    let _ = mgr.tx.send(HidCommand::SetPlaybackMute(muted));
}

#[tauri::command]
pub fn set_auto_off(mgr: State<'_, HidManagerHandle>, seconds: u32) {
    let _ = mgr.tx.send(HidCommand::SetAutoOffSeconds(seconds));
}

#[tauri::command]
pub fn set_eq_slot(mgr: State<'_, HidManagerHandle>, slot: u8) {
    let _ = mgr.tx.send(HidCommand::SetEqSlot(slot));
}

#[tauri::command]
pub fn set_eq_band(mgr: State<'_, HidManagerHandle>, band: usize, gain_db: f32) {
    let _ = mgr.tx.send(HidCommand::SetEqBand { band, gain_db });
}

#[tauri::command]
pub fn apply_eq_curve(mgr: State<'_, HidManagerHandle>, depop: bool) {
    let _ = mgr.tx.send(HidCommand::ApplyEqCurve { depop });
}

#[tauri::command]
pub fn select_preset(mgr: State<'_, HidManagerHandle>, id: String) {
    let _ = mgr.tx.send(HidCommand::SelectPreset { id });
}

#[tauri::command]
pub fn save_custom_preset(mgr: State<'_, HidManagerHandle>, name: String) {
    let _ = mgr.tx.send(HidCommand::SaveCustomPreset { name });
}

#[tauri::command]
pub fn rename_custom_preset(mgr: State<'_, HidManagerHandle>, id: String, new_name: String) {
    let _ = mgr.tx.send(HidCommand::RenameCustomPreset { id, new_name });
}

#[tauri::command]
pub fn overwrite_custom_preset(mgr: State<'_, HidManagerHandle>, id: String) {
    let _ = mgr.tx.send(HidCommand::OverwriteCustomPreset { id });
}

#[tauri::command]
pub fn delete_custom_preset(mgr: State<'_, HidManagerHandle>, id: String) {
    let _ = mgr.tx.send(HidCommand::DeleteCustomPreset { id });
}

#[tauri::command]
pub fn export_presets_json(mgr: State<'_, HidManagerHandle>) -> String {
    mgr.prefs
        .lock()
        .map(|p| PresetStore::export_web_control_json(&p))
        .unwrap_or_else(|_| "{}".to_string())
}

#[tauri::command]
pub fn import_presets_json(mgr: State<'_, HidManagerHandle>, raw: String) {
    let _ = mgr.tx.send(HidCommand::ImportPresetsJson { raw });
}

#[tauri::command]
pub fn set_live_apply(mgr: State<'_, HidManagerHandle>, enabled: bool) {
    let _ = mgr.tx.send(HidCommand::SetLiveApply(enabled));
}

#[tauri::command]
pub fn set_extended_range(mgr: State<'_, HidManagerHandle>, enabled: bool) {
    let _ = mgr.tx.send(HidCommand::SetExtendedRange(enabled));
}

#[tauri::command]
pub fn set_auto_poll(mgr: State<'_, HidManagerHandle>, enabled: bool) {
    let _ = mgr.tx.send(HidCommand::SetAutoPoll(enabled));
}

#[tauri::command]
pub fn set_minimize_to_tray(mgr: State<'_, HidManagerHandle>, enabled: bool) {
    let _ = mgr.tx.send(HidCommand::SetMinimizeToTray(enabled));
}

#[tauri::command]
pub fn set_language(mgr: State<'_, HidManagerHandle>, language: String) {
    let _ = mgr.tx.send(HidCommand::SetLanguage(language));
}

#[tauri::command]
pub fn get_linux_diagnostics(mgr: State<'_, HidManagerHandle>) -> LinuxDiagnostics {
    let active_pid = mgr
        .state
        .lock()
        .ok()
        .and_then(|s| s.active_device.as_ref().map(|d| d.pid));
    linux_setup::get_diagnostics(active_pid)
}

#[tauri::command]
pub async fn install_udev_rules(mgr: State<'_, HidManagerHandle>) -> Result<String, String> {
    let res = tauri::async_runtime::spawn_blocking(linux_setup::run_pkexec_install_udev)
        .await
        .map_err(|e| format!("Task join error: {e}"))?;
    if res.is_ok() {
        let _ = mgr.tx.send(HidCommand::Rescan);
    }
    res
}

#[tauri::command]
pub async fn apply_runtime_quirk(mgr: State<'_, HidManagerHandle>) -> Result<String, String> {
    let active_pid = mgr
        .state
        .lock()
        .ok()
        .and_then(|s| s.active_device.as_ref().map(|d| d.pid));
    let res = tauri::async_runtime::spawn_blocking(move || {
        linux_setup::run_pkexec_apply_runtime_quirk(active_pid)
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?;
    if res.is_ok() {
        let _ = mgr.tx.send(HidCommand::Rescan);
    }
    res
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_text_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| e.to_string())
}
