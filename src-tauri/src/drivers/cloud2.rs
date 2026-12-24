use super::{charging_from_u8, HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::DriverCapabilities;
use std::time::{Duration, Instant};

// --- Cloud II Wireless (HP & DTS) ---
pub struct Cloud2HpDriver;

impl Cloud2HpDriver {
    fn pkt(cmd: u8, arg: u8) -> [u8; 20] {
        let mut p = [0u8; 20];
        p[0] = 0x06;
        p[1] = 0xFF;
        p[2] = 0xBB;
        p[3] = cmd;
        p[4] = arg;
        p
    }

    pub fn parse_response(resp: &[u8]) -> Vec<HeadsetEvent> {
        if resp.len() < 8 || resp[0] != 0x06 || resp[1] != 0xFF || resp[2] != 0xBB {
            return Vec::new();
        }
        match resp[3] {
            2 => vec![HeadsetEvent::Battery(resp[7].min(100))],
            3 => vec![HeadsetEvent::Charging(charging_from_u8(resp[4]))],
            5 | 32 => vec![HeadsetEvent::MicMute(resp[4] == 1)],
            6 | 33 => vec![HeadsetEvent::Sidetone(resp[4] == 1)],
            7 => vec![HeadsetEvent::AutoOffSeconds(resp[4] as u32 * 60)],
            11 => vec![HeadsetEvent::SidetoneLevel(resp[4] as i16)],
            _ => Vec::new(),
        }
    }
}

impl HeadsetDriver for Cloud2HpDriver {
    fn model_key(&self) -> &'static str {
        "cloud2_hp"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud II Wireless (HP)"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_battery: true,
            has_charging: true,
            has_mic_mute: true,
            has_sidetone: true,
            has_auto_off: true,
            rated_hours_24g: 30.0,
            rated_hours_bt: None,
            rated_charge_minutes: 180.0,
            ..Default::default()
        }
    }

    fn refresh_all(
        &mut self,
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult {
        let mut res = RefreshResult {
            linked: true,
            ..Default::default()
        };
        for cmd in [2u8, 3, 5, 6, 7] {
            let p = Self::pkt(cmd, 0);
            log("tx", &format!("Cloud2HP GET {cmd}"), &p);
            if io.write(&p).is_err() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_millis(350);
            let mut buf = [0u8; 64];
            while Instant::now() < deadline {
                match io.read_timeout(&mut buf, 100) {
                    Ok(n) => {
                        let evs = Self::parse_response(&buf[..n]);
                        if !evs.is_empty() {
                            log("rx", &format!("Cloud2HP resp {}", buf[3]), &buf[..n]);
                            res.events.extend(evs);
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        res
    }

    fn poll_events(
        &mut self,
        io: &dyn HidIo,
        timeout_ms: i32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<Vec<HeadsetEvent>, String> {
        let mut buf = [0u8; 64];
        match io.read_timeout(&mut buf, timeout_ms) {
            Ok(n) => {
                let evs = Self::parse_response(&buf[..n]);
                if !evs.is_empty() {
                    log("ev", "Cloud2HP event", &buf[..n]);
                }
                Ok(evs)
            }
            Err(e) => Err(e),
        }
    }

    fn set_mic_mute(
        &mut self,
        io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(32, muted as u8);
        log("tx", "Cloud2HP SET_MUTE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(33, enabled as u8);
        log("tx", "Cloud2HP SET_SIDETONE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_auto_off_seconds(
        &mut self,
        io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(34, (seconds / 60).min(255) as u8);
        log("tx", "Cloud2HP SET_AUTO_OFF", &p);
        io.write(&p).map(|_| ())
    }
}

// --- Cloud II Wireless (Kingston 0951:1718) ---
pub struct Cloud2KingstonDriver;

impl Cloud2KingstonDriver {
    fn pkt(cmd: u8, payload: u8) -> [u8; 62] {
        let mut r = [0u8; 62];
        r[0] = 0x06;
        r[2] = 0x02;
        r[4] = 0x9A;
        r[7] = 0x68;
        r[8] = 0x4A;
        r[9] = 0x8E;
        r[10] = 0x0A;
        r[14] = 0xBB;
        r[15] = cmd;
        r[16] = payload;
        r
    }

    pub fn parse_response(resp: &[u8]) -> Vec<HeadsetEvent> {
        if resp.len() < 8 || resp[0] != 0x0B || resp[2] != 0xBB {
            return Vec::new();
        }
        match resp[3] {
            0x02 => vec![HeadsetEvent::Battery(resp[7].min(100))],
            0x03 => vec![HeadsetEvent::Charging(charging_from_u8(resp[4]))],
            _ => Vec::new(),
        }
    }
}

impl HeadsetDriver for Cloud2KingstonDriver {
    fn model_key(&self) -> &'static str {
        "cloud2_kingston"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud II Wireless (Kingston)"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_battery: true,
            has_charging: true,
            has_sidetone: true,
            has_auto_off: true,
            rated_hours_24g: 30.0,
            rated_hours_bt: None,
            rated_charge_minutes: 180.0,
            ..Default::default()
        }
    }

    fn refresh_all(
        &mut self,
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult {
        let mut res = RefreshResult {
            linked: true,
            ..Default::default()
        };
        for cmd in [0x02u8, 0x03] {
            let mut in_buf = [0u8; 64];
            in_buf[0] = 0x06;
            let _ = io.get_input_report(&mut in_buf);
            let p = Self::pkt(cmd, 0);
            log("tx", &format!("Cloud2K GET 0x{cmd:02X}"), &p);
            if io.write(&p).is_err() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_millis(500);
            let mut buf = [0u8; 64];
            while Instant::now() < deadline {
                match io.read_timeout(&mut buf, 120) {
                    Ok(n) => {
                        let evs = Self::parse_response(&buf[..n]);
                        if !evs.is_empty() {
                            log("rx", &format!("Cloud2K resp 0x{:02X}", buf[3]), &buf[..n]);
                            res.events.extend(evs);
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        res
    }

    fn poll_events(
        &mut self,
        io: &dyn HidIo,
        timeout_ms: i32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<Vec<HeadsetEvent>, String> {
        let mut buf = [0u8; 64];
        match io.read_timeout(&mut buf, timeout_ms) {
            Ok(n) => {
                let evs = Self::parse_response(&buf[..n]);
                if !evs.is_empty() {
                    log("ev", "Cloud2K event", &buf[..n]);
                }
                Ok(evs)
            }
            Err(e) => Err(e),
        }
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(0x19, enabled as u8);
        log("tx", "Cloud2K SET_SIDETONE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_auto_off_seconds(
        &mut self,
        io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(0x18, (seconds / 60).min(255) as u8);
        log("tx", "Cloud2K SET_AUTO_OFF", &p);
        io.write(&p).map(|_| ())
    }
}

// --- Cloud II Core Wireless (03f0:069f, 03f0:0995) ---
pub struct Cloud2CoreDriver;

impl Cloud2CoreDriver {
    fn pkt(cmd: u8, arg: u8) -> [u8; 64] {
        let mut p = [0u8; 64];
        p[0] = 102;
        p[1] = cmd;
        p[2] = arg;
        p
    }
}

impl HeadsetDriver for Cloud2CoreDriver {
    fn model_key(&self) -> &'static str {
        "cloud2_core"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud II Core Wireless"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_battery: true,
            has_charging: true,
            has_mic_mute: true,
            has_sidetone: true,
            has_sidetone_level: true,
            sidetone_level_range: Some((-5, 5)),
            has_auto_off: true,
            has_playback_mute: true,
            rated_hours_24g: 80.0,
            rated_hours_bt: None,
            rated_charge_minutes: 240.0,
            ..Default::default()
        }
    }

    fn refresh_all(
        &mut self,
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult {
        let mut res = RefreshResult {
            linked: true,
            ..Default::default()
        };
        for cmd in [130u8, 137, 138, 134, 132, 133, 135] {
            let p = Self::pkt(cmd, 0);
            log("tx", &format!("Cloud2Core GET {cmd}"), &p);
            if io.write(&p).is_err() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_millis(350);
            let mut buf = [0u8; 64];
            while Instant::now() < deadline {
                match io.read_timeout(&mut buf, 100) {
                    Ok(n) => {
                        let evs = super::cloud3::parse_response(&buf[..n]);
                        if !evs.is_empty() {
                            log("rx", &format!("Cloud2Core resp {}", buf[1]), &buf[..n]);
                            res.events.extend(evs);
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        res
    }

    fn poll_events(
        &mut self,
        io: &dyn HidIo,
        timeout_ms: i32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<Vec<HeadsetEvent>, String> {
        let mut buf = [0u8; 64];
        match io.read_timeout(&mut buf, timeout_ms) {
            Ok(n) => {
                let evs = super::cloud3::parse_response(&buf[..n]);
                if !evs.is_empty() {
                    log("ev", "Cloud2Core event", &buf[..n]);
                }
                Ok(evs)
            }
            Err(e) => Err(e),
        }
    }

    fn set_mic_mute(
        &mut self,
        io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(3, muted as u8);
        log("tx", "Cloud2Core SET_MUTE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(1, enabled as u8);
        log("tx", "Cloud2Core SET_SIDETONE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_sidetone_level(
        &mut self,
        io: &dyn HidIo,
        level: i16,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(5, level.clamp(-5, 5) as i8 as u8);
        log("tx", "Cloud2Core SET_SIDETONE_VOL", &p);
        io.write(&p).map(|_| ())
    }

    fn set_playback_mute(
        &mut self,
        io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(4, muted as u8);
        log("tx", "Cloud2Core SET_PLAYBACK_MUTE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_auto_off_seconds(
        &mut self,
        io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = Self::pkt(2, (seconds / 60).min(255) as u8);
        log("tx", "Cloud2Core SET_AUTO_OFF", &p);
        io.write(&p).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cloud2_hp_and_kingston_battery() {
        assert!(matches!(
            Cloud2HpDriver::parse_response(&[0x06, 0xFF, 0xBB, 2, 0, 0, 0, 67])[0],
            HeadsetEvent::Battery(67)
        ));
        assert!(matches!(
            Cloud2KingstonDriver::parse_response(&[0x0B, 0x00, 0xBB, 0x02, 0, 0, 0, 81])[0],
            HeadsetEvent::Battery(81)
        ));
    }
}
