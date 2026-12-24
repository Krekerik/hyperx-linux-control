use super::{charging_from_u8, HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::DriverCapabilities;
use std::time::{Duration, Instant};

const B0: u8 = 33;
const B1: u8 = 187;

const GET_WIRELESS: u8 = 3;
const RESP_WIRELESS: u8 = 36;
const GET_SIDETONE: u8 = 5;
const RESP_SIDETONE: u8 = 34;
const SET_SIDETONE: u8 = 16;
const GET_AUTO_OFF: u8 = 7;
const SET_AUTO_OFF: u8 = 18;
const GET_VOICE: u8 = 9;
const SET_VOICE: u8 = 19;
const GET_MUTE: u8 = 10;
const RESP_MUTE: u8 = 35;
const SET_MUTE: u8 = 21;
const GET_BATTERY: u8 = 11;
const RESP_BATTERY: u8 = 37;
const GET_CHARGING: u8 = 12;
const RESP_CHARGING: u8 = 38;

fn pkt(cmd: u8, arg: u8) -> [u8; 64] {
    let mut p = [0u8; 64];
    p[0] = B0;
    p[1] = B1;
    p[2] = cmd;
    p[3] = arg;
    p
}

pub fn parse_response(resp: &[u8]) -> Vec<HeadsetEvent> {
    if resp.len() < 4 || resp[0] != B0 || resp[1] != B1 {
        return Vec::new();
    }
    match resp[2] {
        GET_CHARGING | RESP_CHARGING => vec![HeadsetEvent::Charging(charging_from_u8(resp[3]))],
        GET_BATTERY | RESP_BATTERY => vec![HeadsetEvent::Battery(resp[3].min(100))],
        GET_AUTO_OFF | SET_AUTO_OFF => vec![HeadsetEvent::AutoOffSeconds(resp[3] as u32 * 60)],
        GET_MUTE | RESP_MUTE | SET_MUTE => vec![HeadsetEvent::MicMute(resp[3] == 1)],
        GET_SIDETONE | RESP_SIDETONE | SET_SIDETONE => vec![HeadsetEvent::Sidetone(resp[3] == 1)],
        GET_VOICE | SET_VOICE => vec![HeadsetEvent::VoicePrompts(resp[3] == 1)],
        GET_WIRELESS | RESP_WIRELESS => vec![HeadsetEvent::Link(resp[3] == 2)],
        _ => Vec::new(),
    }
}

pub struct CloudAlphaDriver;

impl HeadsetDriver for CloudAlphaDriver {
    fn model_key(&self) -> &'static str {
        "cloud_alpha"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud Alpha Wireless"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_battery: true,
            has_charging: true,
            has_mic_mute: true,
            has_sidetone: true,
            has_voice_prompts: true,
            has_auto_off: true,
            rated_hours_24g: 300.0,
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
            GET_VOICE,
            GET_AUTO_OFF,
        ] {
            let p = pkt(cmd, 0);
            log("tx", &format!("Alpha GET {cmd}"), &p);
            if io.write(&p).is_err() {
                continue;
            }
            let deadline = Instant::now() + Duration::from_millis(350);
            let mut buf = [0u8; 64];
            while Instant::now() < deadline {
                match io.read_timeout(&mut buf, 100) {
                    Ok(n) => {
                        let evs = parse_response(&buf[..n]);
                        if !evs.is_empty() {
                            log("rx", &format!("Alpha resp {}", buf[2]), &buf[..n]);
                            for e in &evs {
                                if let HeadsetEvent::Link(l) = e {
                                    res.linked = *l;
                                }
                            }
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
                let evs = parse_response(&buf[..n]);
                if !evs.is_empty() {
                    log("ev", "Alpha event", &buf[..n]);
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
        let p = pkt(SET_MUTE, muted as u8);
        log("tx", "Alpha SET_MUTE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_SIDETONE, enabled as u8);
        log("tx", "Alpha SET_SIDETONE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_voice_prompts(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_VOICE, enabled as u8);
        log("tx", "Alpha SET_VOICE", &p);
        io.write(&p).map(|_| ())
    }

    fn set_auto_off_seconds(
        &mut self,
        io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let p = pkt(SET_AUTO_OFF, (seconds / 60).min(255) as u8);
        log("tx", "Alpha SET_AUTO_OFF", &p);
        io.write(&p).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_alpha_battery_and_voice() {
        assert!(matches!(
            parse_response(&[33, 187, 37, 92])[0],
            HeadsetEvent::Battery(92)
        ));
        assert!(matches!(
            parse_response(&[33, 187, 19, 0])[0],
            HeadsetEvent::VoicePrompts(false)
        ));
    }
}
