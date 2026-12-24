use super::{HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::{ChargingState, DriverCapabilities};

pub struct DemoIo;

impl HidIo for DemoIo {
    fn write(&self, data: &[u8]) -> Result<usize, String> {
        Ok(data.len())
    }
    fn read_timeout(&self, _buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        if timeout_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(timeout_ms.min(50) as u64));
        }
        Ok(0)
    }
}

pub struct DemoCloud3sDriver {
    pub mic_muted: bool,
    pub sidetone: bool,
    pub sidetone_level: i16,
    pub voice_prompts: bool,
    pub playback_muted: bool,
    pub auto_off_seconds: u32,
    pub eq_slot: u8,
}

impl Default for DemoCloud3sDriver {
    fn default() -> Self {
        Self {
            mic_muted: false,
            sidetone: true,
            sidetone_level: 0,
            voice_prompts: true,
            playback_muted: false,
            auto_off_seconds: 1200,
            eq_slot: 0,
        }
    }
}

impl HeadsetDriver for DemoCloud3sDriver {
    fn model_key(&self) -> &'static str {
        "cloud3s"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud III S Wireless (Demo)"
    }

    fn capabilities(&self) -> DriverCapabilities {
        super::cloud3s::Cloud3sDriver::new().capabilities()
    }

    fn refresh_all(
        &mut self,
        _io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult {
        log("in", "[DEMO] Simulated Cloud III S Wireless connected", &[]);
        RefreshResult {
            linked: true,
            telemetry_blocked: false,
            events: vec![
                HeadsetEvent::Link(true),
                HeadsetEvent::Battery(82),
                HeadsetEvent::Charging(ChargingState::NotCharging),
                HeadsetEvent::Color("Black / Red".to_string()),
                HeadsetEvent::MicMute(self.mic_muted),
                HeadsetEvent::Sidetone(self.sidetone),
                HeadsetEvent::SidetoneLevel(self.sidetone_level),
                HeadsetEvent::VoicePrompts(self.voice_prompts),
                HeadsetEvent::PlaybackMute(self.playback_muted),
                HeadsetEvent::AutoOffSeconds(self.auto_off_seconds),
                HeadsetEvent::EqSlot(self.eq_slot),
                HeadsetEvent::MicBoomRaw(1),
                HeadsetEvent::InfoHex("01 04 01".to_string()),
            ],
        }
    }

    fn poll_events(
        &mut self,
        io: &dyn HidIo,
        timeout_ms: i32,
        _log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<Vec<HeadsetEvent>, String> {
        let mut buf = [0u8; 8];
        let _ = io.read_timeout(&mut buf, timeout_ms);
        Ok(Vec::new())
    }

    fn set_mic_mute(
        &mut self,
        _io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.mic_muted = muted;
        log(
            "tx",
            "[DEMO] SET_MIC_MUTE",
            &super::cloud3s::build_packet(0, super::cloud3s::op::SET_MIC_MUTE, &[muted as u8]),
        );
        Ok(())
    }

    fn set_sidetone(
        &mut self,
        _io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.sidetone = enabled;
        log(
            "tx",
            "[DEMO] SET_SIDETONE",
            &super::cloud3s::build_packet(0, super::cloud3s::op::SET_SIDETONE, &[enabled as u8]),
        );
        Ok(())
    }

    fn set_sidetone_level(
        &mut self,
        _io: &dyn HidIo,
        level: i16,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.sidetone_level = level;
        log(
            "tx",
            "[DEMO] SET_SIDETONE_LEVEL",
            &super::cloud3s::build_packet(
                0,
                super::cloud3s::op::SET_SIDETONE_LEVEL,
                &[level as i8 as u8],
            ),
        );
        Ok(())
    }

    fn set_voice_prompts(
        &mut self,
        _io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.voice_prompts = enabled;
        log(
            "tx",
            "[DEMO] SET_VOICE_PROMPT",
            &super::cloud3s::build_packet(0, super::cloud3s::op::SET_VOICE_PROMPT, &[enabled as u8]),
        );
        Ok(())
    }

    fn set_playback_mute(
        &mut self,
        _io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.playback_muted = muted;
        log(
            "tx",
            "[DEMO] SET_PLAYBACK_MUTE",
            &super::cloud3s::build_packet(0, super::cloud3s::op::SET_PLAYBACK_MUTE, &[muted as u8]),
        );
        Ok(())
    }

    fn set_auto_off_seconds(
        &mut self,
        _io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.auto_off_seconds = seconds;
        log(
            "tx",
            "[DEMO] SET_AUTO_OFF",
            &super::cloud3s::auto_off_packet(seconds),
        );
        Ok(())
    }

    fn set_eq_slot(
        &mut self,
        _io: &dyn HidIo,
        slot: u8,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        self.eq_slot = slot;
        log(
            "tx",
            "[DEMO] SET_EQ_SLOT",
            &super::cloud3s::build_packet(0, super::cloud3s::op::SET_EQ_SLOT, &[slot]),
        );
        Ok(())
    }

    fn set_eq_band(
        &mut self,
        _io: &dyn HidIo,
        band: usize,
        gain_db: f32,
        depop: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        log(
            "tx",
            &format!("[DEMO] SET_EQ_BAND {band} -> {gain_db:.1} dB"),
            &super::cloud3s::eq_band_packet(band, gain_db, depop),
        );
        Ok(())
    }
}
