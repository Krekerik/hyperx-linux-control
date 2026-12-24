use super::{HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::{ChargingState, DriverCapabilities};
use std::time::{Duration, Instant};

const THRESHOLDS: [u16; 20] = [
    3328, 3584, 3674, 3704, 3732, 3744, 3754, 3764, 3774, 3784, 3794, 3804, 3824, 3840, 3860, 3890,
    3910, 3940, 3960, 3970,
];

const PERCENTAGES: [u8; 20] = [
    5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95, 100,
];

pub fn parse_response(resp: &[u8]) -> Vec<HeadsetEvent> {
    if resp.len() < 5 {
        return Vec::new();
    }
    match (resp[0], resp[1], resp[2]) {
        (0x64, 1, _) | (0x64, 3, _) => vec![HeadsetEvent::Link(true)],
        (0x65, mute, _) => vec![HeadsetEvent::MicMute(mute == 4)],
        (33, 255, 5) => {
            let upper = resp[3];
            let lower = resp[4];
            if (upper == 16 && lower >= 20) || upper >= 17 {
                vec![HeadsetEvent::Charging(ChargingState::Charging)]
            } else {
                let raw = ((upper as u16) << 8) | (lower as u16);
                let idx = match THRESHOLDS.binary_search(&raw) {
                    Ok(i) => i,
                    Err(0) => 0,
                    Err(i) => i - 1,
                };
                vec![
                    HeadsetEvent::Battery(PERCENTAGES[idx]),
                    HeadsetEvent::Charging(ChargingState::NotCharging),
                ]
            }
        }
        _ => Vec::new(),
    }
}

pub struct CloudFlightDriver;

impl HeadsetDriver for CloudFlightDriver {
    fn model_key(&self) -> &'static str {
        "cloud_flight"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud Flight Wireless"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_battery: true,
            has_charging: true,
            has_mic_mute: true,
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
        let mut req = [0u8; 64];
        req[0] = 33;
        req[1] = 255;
        req[2] = 5;
        log("tx", "Flight GET_BATTERY", &req);
        if io.write(&req).is_ok() {
            let deadline = Instant::now() + Duration::from_millis(500);
            let mut buf = [0u8; 64];
            while Instant::now() < deadline {
                match io.read_timeout(&mut buf, 120) {
                    Ok(n) => {
                        let evs = parse_response(&buf[..n]);
                        if !evs.is_empty() {
                            log("rx", "Flight battery", &buf[..n]);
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
                    log("ev", "Flight event", &buf[..n]);
                }
                Ok(evs)
            }
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_voltage_thresholds_and_charging() {
        let full = parse_response(&[33, 255, 5, (3970 >> 8) as u8, (3970 & 0xFF) as u8]);
        assert!(matches!(full[0], HeadsetEvent::Battery(100)));
        assert!(matches!(full[1], HeadsetEvent::Charging(ChargingState::NotCharging)));

        let mid = parse_response(&[33, 255, 5, (3784 >> 8) as u8, (3784 & 0xFF) as u8]);
        assert!(matches!(mid[0], HeadsetEvent::Battery(50)));

        let chg = parse_response(&[33, 255, 5, 16, 25]);
        assert!(matches!(chg[0], HeadsetEvent::Charging(ChargingState::Charging)));
    }
}
