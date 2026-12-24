pub mod cloud2;
pub mod cloud3;
pub mod cloud3s;
pub mod cloud_alpha;
pub mod cloud_alpha2;
pub mod cloud_flight;
pub mod demo;

use crate::models::{ChargingState, DriverCapabilities};

pub trait HidIo: Send {
    fn write(&self, data: &[u8]) -> Result<usize, String>;
    fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String>;
    fn get_input_report(&self, buf: &mut [u8]) -> Result<usize, String> {
        let _ = buf;
        Err("Not supported".to_string())
    }
}

impl HidIo for hidapi::HidDevice {
    fn write(&self, data: &[u8]) -> Result<usize, String> {
        self.write(data).map_err(|e| e.to_string())
    }

    fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        self.read_timeout(buf, timeout_ms).map_err(|e| e.to_string())
    }

    fn get_input_report(&self, buf: &mut [u8]) -> Result<usize, String> {
        self.get_input_report(buf).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone)]
pub enum HeadsetEvent {
    Link(bool),
    Battery(u8),
    BatteryVoltageMv(u16),
    Charging(ChargingState),
    Color(String),
    MicMute(bool),
    Sidetone(bool),
    SidetoneLevel(i16),
    VoicePrompts(bool),
    PlaybackMute(bool),
    AutoOffSeconds(u32),
    EqSlot(u8),
    ChatMix(i8),
    MicBoomRaw(u8),
    InfoHex(String),
}

#[derive(Debug, Default)]
pub struct RefreshResult {
    pub events: Vec<HeadsetEvent>,
    pub telemetry_blocked: bool,
    pub linked: bool,
}

pub trait HeadsetDriver: Send {
    fn model_key(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn capabilities(&self) -> DriverCapabilities;
    fn is_telemetry_blocked(&self) -> bool {
        false
    }

    fn refresh_all(
        &mut self,
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult;

    fn poll_events(
        &mut self,
        io: &dyn HidIo,
        timeout_ms: i32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<Vec<HeadsetEvent>, String>;

    fn set_mic_mute(
        &mut self,
        _io: &dyn HidIo,
        _muted: bool,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_sidetone(
        &mut self,
        _io: &dyn HidIo,
        _enabled: bool,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_sidetone_level(
        &mut self,
        _io: &dyn HidIo,
        _level: i16,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_voice_prompts(
        &mut self,
        _io: &dyn HidIo,
        _enabled: bool,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_playback_mute(
        &mut self,
        _io: &dyn HidIo,
        _muted: bool,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_auto_off_seconds(
        &mut self,
        _io: &dyn HidIo,
        _seconds: u32,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_eq_slot(
        &mut self,
        _io: &dyn HidIo,
        _slot: u8,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn set_eq_band(
        &mut self,
        _io: &dyn HidIo,
        _band: usize,
        _gain_db: f32,
        _depop: bool,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        Err("Not supported by this headset model".to_string())
    }

    fn apply_eq_curve(
        &mut self,
        io: &dyn HidIo,
        gains: &[f32],
        depop_on_last: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        for band in 0..10 {
            let gain = *gains.get(band).unwrap_or(&0.0);
            self.set_eq_band(io, band, gain, depop_on_last && band == 9, log)?;
        }
        Ok(())
    }
}

pub struct DeviceSpec {
    pub model_key: &'static str,
    pub display_name: &'static str,
    pub vid: u16,
    pub pid: u16,
    pub preferred_usage_page: Option<u16>,
    pub preferred_interface: Option<i32>,
    pub factory: fn() -> Box<dyn HeadsetDriver>,
}

pub fn device_registry() -> Vec<DeviceSpec> {
    vec![
        // Cloud III S Wireless
        DeviceSpec {
            model_key: "cloud3s",
            display_name: "HyperX Cloud III S Wireless",
            vid: 0x03F0,
            pid: 0x06BE,
            preferred_usage_page: Some(0x01C0),
            preferred_interface: Some(3),
            factory: || Box::new(cloud3s::Cloud3sDriver::new()),
        },
        DeviceSpec {
            model_key: "cloud3s",
            display_name: "HyperX Cloud III S Wireless",
            vid: 0x03F0,
            pid: 0x02CC,
            preferred_usage_page: Some(0x01C0),
            preferred_interface: Some(3),
            factory: || Box::new(cloud3s::Cloud3sDriver::new()),
        },
        // Cloud III Wireless
        DeviceSpec {
            model_key: "cloud3",
            display_name: "HyperX Cloud III Wireless",
            vid: 0x03F0,
            pid: 0x05B7,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud3::Cloud3Driver),
        },
        DeviceSpec {
            model_key: "cloud3",
            display_name: "HyperX Cloud III Wireless",
            vid: 0x03F0,
            pid: 0x0C9D,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud3::Cloud3Driver),
        },
        // Cloud Alpha Wireless
        DeviceSpec {
            model_key: "cloud_alpha",
            display_name: "HyperX Cloud Alpha Wireless",
            vid: 0x03F0,
            pid: 0x098D,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_alpha::CloudAlphaDriver),
        },
        DeviceSpec {
            model_key: "cloud_alpha",
            display_name: "HyperX Cloud Alpha Wireless",
            vid: 0x03F0,
            pid: 0x1743,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_alpha::CloudAlphaDriver),
        },
        DeviceSpec {
            model_key: "cloud_alpha",
            display_name: "HyperX Cloud Alpha Wireless",
            vid: 0x03F0,
            pid: 0x1765,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_alpha::CloudAlphaDriver),
        },
        // Cloud Alpha 2 Wireless
        DeviceSpec {
            model_key: "cloud_alpha2",
            display_name: "HyperX Cloud Alpha 2 Wireless",
            vid: 0x03F0,
            pid: 0x08BE,
            preferred_usage_page: Some(0xFF13),
            preferred_interface: Some(2),
            factory: || Box::new(cloud_alpha2::CloudAlpha2Driver),
        },
        // Cloud II Wireless (HP & DTS)
        DeviceSpec {
            model_key: "cloud2_hp",
            display_name: "HyperX Cloud II Wireless (HP)",
            vid: 0x03F0,
            pid: 0x018B,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud2::Cloud2HpDriver),
        },
        DeviceSpec {
            model_key: "cloud2_hp",
            display_name: "HyperX Cloud II Wireless (HP DTS)",
            vid: 0x03F0,
            pid: 0x0696,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud2::Cloud2HpDriver),
        },
        DeviceSpec {
            model_key: "cloud2_hp",
            display_name: "HyperX Cloud II Wireless (HP)",
            vid: 0x03F0,
            pid: 0x0D93,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud2::Cloud2HpDriver),
        },
        // Cloud II Wireless (Kingston)
        DeviceSpec {
            model_key: "cloud2_kingston",
            display_name: "HyperX Cloud II Wireless (Kingston)",
            vid: 0x0951,
            pid: 0x1718,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud2::Cloud2KingstonDriver),
        },
        // Cloud II Core Wireless
        DeviceSpec {
            model_key: "cloud2_core",
            display_name: "HyperX Cloud II Core Wireless",
            vid: 0x03F0,
            pid: 0x069F,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud2::Cloud2CoreDriver),
        },
        DeviceSpec {
            model_key: "cloud2_core",
            display_name: "HyperX Cloud II Core Wireless",
            vid: 0x03F0,
            pid: 0x0995,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud2::Cloud2CoreDriver),
        },
        // Cloud Flight Wireless
        DeviceSpec {
            model_key: "cloud_flight",
            display_name: "HyperX Cloud Flight Wireless",
            vid: 0x0951,
            pid: 0x16C4,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_flight::CloudFlightDriver),
        },
        DeviceSpec {
            model_key: "cloud_flight",
            display_name: "HyperX Cloud Flight Wireless",
            vid: 0x0951,
            pid: 0x1723,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_flight::CloudFlightDriver),
        },
        DeviceSpec {
            model_key: "cloud_flight",
            display_name: "HyperX Cloud Flight Wireless",
            vid: 0x0951,
            pid: 0x1749,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_flight::CloudFlightDriver),
        },
        DeviceSpec {
            model_key: "cloud_flight",
            display_name: "HyperX Cloud Flight Wireless",
            vid: 0x03F0,
            pid: 0x0E90,
            preferred_usage_page: None,
            preferred_interface: None,
            factory: || Box::new(cloud_flight::CloudFlightDriver),
        },
    ]
}

pub fn find_spec(vid: u16, pid: u16) -> Option<DeviceSpec> {
    device_registry()
        .into_iter()
        .find(|s| s.vid == vid && s.pid == pid)
}

pub fn format_hex(bytes: &[u8]) -> String {
    let mut end = bytes.len();
    while end > 1 && bytes[end - 1] == 0 {
        end -= 1;
    }
    bytes[..end]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn charging_from_u8(v: u8) -> ChargingState {
    match v {
        0 => ChargingState::NotCharging,
        1 => ChargingState::Charging,
        2 => ChargingState::Full,
        _ => ChargingState::Unknown,
    }
}
