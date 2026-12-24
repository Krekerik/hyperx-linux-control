use super::{charging_from_u8, HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::DriverCapabilities;
use std::time::{Duration, Instant};

const REPORT_ID: u8 = 102; // 0x66
const GET_WIRELESS: u8 = 130;
const RESP_WIRELESS: u8 = 11;
const GET_AUTO_OFF: u8 = 133;
const SET_AUTO_OFF: u8 = 2;
const GET_MUTE: u8 = 134;
const RESP_MUTE: u8 = 10;
const SET_MUTE: u8 = 3;
const GET_SILENT: u8 = 135;
const SET_SILENT: u8 = 4;
const GET_SIDETONE: u8 = 132;
const SET_SIDETONE: u8 = 1;
const GET_SIDETONE_VOL: u8 = 136;
const SET_SIDETONE_VOL: u8 = 5;
const GET_BATTERY: u8 = 137;
const RESP_BATTERY: u8 = 13;
const GET_CHARGING: u8 = 138;
const RESP_CHARGING: u8 = 12;

fn pkt(cmd: u8, arg: u8) -> [u8; 62] {
    let mut p = [0u8; 62];
    p[0] = REPORT_ID;
    p[1] = cmd;
    p[2] = arg;
    p
}

pub fn parse_response(resp: &[u8]) -> Vec<HeadsetEvent> {
    if resp.len() < 5 || resp[0] != REPORT_ID {
        return Vec::new();
    }
    match (resp[1], resp[2], resp[3], resp[4]) {
        (GET_MUTE, m, ..) | (RESP_MUTE, m, ..) => vec![HeadsetEvent::MicMute(m == 1)],
        (GET_WIRELESS, c, ..) | (RESP_WIRELESS, c, ..) => vec![HeadsetEvent::Link(c == 1)],
        (GET_CHARGING, c, ..) | (RESP_CHARGING, c, ..) => {
            vec![HeadsetEvent::Charging(charging_from_u8(c))]
        }
        (GET_BATTERY, s1, s2, level) | (RESP_BATTERY, s1, s2, level) => {
            if s1 != 0 || s2 != 0 {
                vec![HeadsetEvent::Battery(level.min(100))]
            } else {
                Vec::new()
            }
        }
        (GET_AUTO_OFF, mins, ..) => vec![HeadsetEvent::AutoOffSeconds(mins as u32 * 60)],
        (GET_SILENT, s, ..) => vec![HeadsetEvent::PlaybackMute(s == 1)],
        (GET_SIDETONE, s, ..) => vec![HeadsetEvent::Sidetone(s == 1)],
        (GET_SIDETONE_VOL, v, ..) => vec![HeadsetEvent::SidetoneLevel(v as i8 as i16)],
        _ => Vec::new(),
    }
}

pub struct Cloud3Driver;

impl HeadsetDriver for Cloud3Driver {
    fn model_key(&self) -> &'static str {
        "cloud3"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud III Wireless"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_battery: true,
            has_charging: true,
            has_mic_mute: true,
            has_sidetone: true,
            has_sidetone_level: true,
            sidetone_level_range: Some((0, 5)),
            has_auto_off: true,
            has_playback_mute: true,
            rated_hours_24g: 120.0,
            rated_hours_bt: None,
            rated_charge_minutes: 270.0,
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
        for cmd in [
            GET_WIRELESS,
            GET_BATTERY,
            GET_CHARGING,
            GET_MUTE,
            GET_SIDETONE,
            GET_SIDETONE_VOL,
            GET_AUTO_OFF,
            GET_SILENT,
        ] {
            let p = pkt(cmd, 0);
            log("tx", &format!("Cloud3 GET {cmd}"), &p);
            if io.write(&p).is_err() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_millis(350);
            let mut buf = [0u8; 64];
            while Instant::now() < deadline {
                match io.read_timeout(&mut buf, 100) {
                    Ok(n) if n >= 5 && buf[0] == REPORT_ID => {
                        let evs = parse_response(&buf[..n]);
                        if !evs.is_empty() {
                            log("rx", &format!("Cloud3 resp {}", buf[1]), &buf[..n]);
                            for e in &evs {
                                if let HeadsetEvent::Link(l) = e {
                                    res.linked = *l;
                                }
                            }
                            res.events.extend(evs);
                            break;
                        }
                    }
                    Ok(_) => {}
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
            Ok(n) if n >= 5 => {
                let evs = parse_response(&buf[..n]);
                if !evs.is_empty() {
                    log("ev", "Cloud3 event", &buf[..n]);
                }
                Ok(evs)
            }
            Ok(_) => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }

    fn set_mic_mute(
        &mut self,
        io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_MUTE, muted as u8);
        log("tx", "Cloud3 SET_MUTE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_SIDETONE, enabled as u8);
        log("tx", "Cloud3 SET_SIDETONE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_sidetone_level(
        &mut self,
        io: &dyn HidIo,
        level: i16,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_SIDETONE_VOL, level.clamp(0, 5) as u8);
        log("tx", "Cloud3 SET_SIDETONE_VOL", &p);
        io.write(&p).map(|_| ())
    }

    fn set_playback_mute(
        &mut self,
        io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_SILENT, muted as u8);
        log("tx", "Cloud3 SET_SILENT", &p);
        io.write(&p).map(|_| ())
    }

    fn set_auto_off_seconds(
        &mut self,
        io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_AUTO_OFF, (seconds / 60).min(255) as u8);
        log("tx", "Cloud3 SET_AUTO_OFF", &p);
        io.write(&p).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cloud3_battery_and_mute() {
        assert!(matches!(
            parse_response(&[102, 13, 1, 0, 88])[0],
            HeadsetEvent::Battery(88)
        ));
        assert!(parse_response(&[102, 13, 0, 0, 88]).is_empty());
        assert!(matches!(
            parse_response(&[102, 10, 1, 0, 0])[0],
            HeadsetEvent::MicMute(true)
        ));
    }
}
