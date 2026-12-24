use serde::{Deserialize, Serialize};

pub const EQ_BANDS_HZ: [u32; 10] = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
pub const EQ_OFFICIAL_RANGE_DB: f32 = 8.0;
pub const EQ_EXTENDED_RANGE_DB: f32 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EqCategory {
    All,
    Custom,
    Fps,
    Games,
    MoviesVoice,
    Music,
    Hyperx,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqPreset {
    pub id: String,
    pub name: String,
    pub category: EqCategory,
    pub gains: Vec<f32>,
    #[serde(default)]
    pub is_built_in: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Disconnected,
    PermissionDenied,
    Connecting,
    DongleOnly,
    Connected,
    Demo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargingState {
    NotCharging,
    Charging,
    Full,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EqSyncStatus {
    LocalSaved,
    Applied,
    Modified,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DriverCapabilities {
    pub has_eq_10band: bool,
    pub has_eq_slot: bool,
    pub eq_slot_range: Option<(u8, u8)>,
    pub has_battery: bool,
    pub has_charging: bool,
    pub has_mic_mute: bool,
    pub has_sidetone: bool,
    pub has_sidetone_level: bool,
    pub sidetone_level_range: Option<(i16, i16)>,
    pub has_voice_prompts: bool,
    pub has_auto_off: bool,
    pub has_playback_mute: bool,
    pub has_chatmix: bool,
    pub has_color: bool,
    pub has_mic_boom: bool,
    pub rated_hours_24g: f64,
    pub rated_hours_bt: Option<f64>,
    pub rated_charge_minutes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryEstimate {
    pub percent: u8,
    pub hours_24g: f64,
    pub hours_bt: Option<f64>,
    pub minutes_to_full: Option<u32>,
    pub charging_state: ChargingState,
}

impl BatteryEstimate {
    pub fn compute(percent: u8, charging: ChargingState, caps: &DriverCapabilities) -> Self {
        let clamped = percent.min(100);
        let frac = clamped as f64 / 100.0;
        let hours_24g = frac * caps.rated_hours_24g;
        let hours_bt = caps.rated_hours_bt.map(|r| frac * r);
        let minutes_to_full = if charging == ChargingState::Charging {
            Some((((100 - clamped) as f64 / 100.0) * caps.rated_charge_minutes).round() as u32)
        } else {
            None
        };
        Self {
            percent: clamped,
            hours_24g,
            hours_bt,
            minutes_to_full,
            charging_state: charging,
        }
    }

    pub fn format_hours(hours: f64) -> String {
        let safe = hours.max(0.0);
        if safe >= 10.0 {
            format!("{}h", safe.round() as u32)
        } else {
            let mins = (safe * 60.0).round() as u32;
            let h = mins / 60;
            let m = mins % 60;
            if h == 0 {
                format!("{m}m")
            } else if m == 0 {
                format!("{h}h")
            } else {
                format!("{h}h {m}m")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredDevice {
    pub id: String,
    pub model_key: String,
    pub name: String,
    pub vid: u16,
    pub pid: u16,
    pub path: String,
    pub is_demo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketLogEntry {
    pub timestamp_ms: u64,
    pub direction: String,
    pub summary: String,
    pub hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadsetState {
    pub connection_status: ConnectionStatus,
    pub telemetry_blocked: bool,
    pub active_device: Option<DiscoveredDevice>,
    pub capabilities: DriverCapabilities,
    pub discovered_devices: Vec<DiscoveredDevice>,
    pub battery_percent: Option<u8>,
    pub charging_state: ChargingState,
    pub battery_estimate: Option<BatteryEstimate>,
    pub battery_voltage_mv: Option<u16>,
    pub sku_color: Option<String>,
    pub mic_muted: Option<bool>,
    pub sidetone_enabled: Option<bool>,
    pub sidetone_level: Option<i16>,
    pub voice_prompts_enabled: Option<bool>,
    pub playback_muted: Option<bool>,
    pub auto_off_seconds: Option<u32>,
    pub eq_slot: Option<u8>,
    pub chatmix: Option<i8>,
    pub mic_boom_raw: Option<u8>,
    pub raw_info_hex: Option<String>,
    pub eq_gains: Vec<f32>,
    pub active_preset_id: Option<String>,
    pub eq_sync_status: EqSyncStatus,
    pub eq_live_apply: bool,
    pub eq_extended_range: bool,
    pub custom_presets: Vec<EqPreset>,
    pub language: String,
    pub minimize_to_tray: bool,
    pub auto_poll: bool,
    pub last_error: Option<String>,
}

impl Default for HeadsetState {
    fn default() -> Self {
        Self {
            connection_status: ConnectionStatus::Disconnected,
            telemetry_blocked: false,
            active_device: None,
            capabilities: DriverCapabilities::default(),
            discovered_devices: Vec::new(),
            battery_percent: None,
            charging_state: ChargingState::Unknown,
            battery_estimate: None,
            battery_voltage_mv: None,
            sku_color: None,
            mic_muted: None,
            sidetone_enabled: None,
            sidetone_level: None,
            voice_prompts_enabled: None,
            playback_muted: None,
            auto_off_seconds: None,
            eq_slot: None,
            chatmix: None,
            mic_boom_raw: None,
            raw_info_hex: None,
            eq_gains: vec![0.0; 10],
            active_preset_id: Some("music_flat".to_string()),
            eq_sync_status: EqSyncStatus::LocalSaved,
            eq_live_apply: true,
            eq_extended_range: false,
            custom_presets: Vec::new(),
            language: "en".to_string(),
            minimize_to_tray: true,
            auto_poll: true,
            last_error: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_estimate_computes_cloud3s_and_clamps() {
        let caps = DriverCapabilities {
            rated_hours_24g: 120.0,
            rated_hours_bt: Some(200.0),
            rated_charge_minutes: 300.0,
            ..Default::default()
        };
        let e = BatteryEstimate::compute(82, ChargingState::NotCharging, &caps);
        assert_eq!(e.percent, 82);
        assert!((e.hours_24g - 98.4).abs() < 0.01);
        assert!((e.hours_bt.unwrap() - 164.0).abs() < 0.01);
        assert!(e.minutes_to_full.is_none());

        let chg = BatteryEstimate::compute(50, ChargingState::Charging, &caps);
        assert_eq!(chg.minutes_to_full, Some(150));

        let clamped = BatteryEstimate::compute(150, ChargingState::Full, &caps);
        assert_eq!(clamped.percent, 100);
        assert_eq!(clamped.hours_24g, 120.0);
        assert!(clamped.minutes_to_full.is_none());
    }

    #[test]
    fn battery_estimate_supports_alpha_300h() {
        let caps = DriverCapabilities {
            rated_hours_24g: 300.0,
            rated_hours_bt: None,
            rated_charge_minutes: 270.0,
            ..Default::default()
        };
        let e = BatteryEstimate::compute(50, ChargingState::NotCharging, &caps);
        assert_eq!(e.hours_24g, 150.0);
        assert!(e.hours_bt.is_none());
        assert_eq!(BatteryEstimate::format_hours(0.5), "30m");
        assert_eq!(BatteryEstimate::format_hours(4.5), "4h 30m");
        assert_eq!(BatteryEstimate::format_hours(98.4), "98h");
    }
}
