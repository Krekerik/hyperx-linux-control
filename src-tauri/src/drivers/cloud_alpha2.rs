use super::{HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::{ChargingState, DriverCapabilities};
use std::time::{Duration, Instant};

const MSG_SIZE: usize = 64;
const CMD_BATTERY: u8 = 0x50;
const SUB_BATTERY: u8 = 0x02;
const CMD_CONNECTION: u8 = 0x52;
const SUB_CONNECTION: u8 = 0x01;
const CMD_AUDIO: u8 = 0x60;
const SUB_AUDIO_SET: u8 = 0x01;
const SUB_AUDIO_GET: u8 = 0x02;
const REPORT_RESPONSE: u8 = 0xFF;
const RESPONSE_ACK: u8 = 0x01;

const AUDIO_BLOCK_REPLY_OFFSET: usize = 4;
const AUDIO_BLOCK_REQUEST_OFFSET: usize = 2;
const AUDIO_BLOCK_SIZE: usize = 12;
const SIDETONE_ENABLED: usize = 4;
const SIDETONE_LEVEL: usize = 5;
const CHATMIX: usize = 8;
const CHATMIX_BALANCED: i16 = 0x80;
const EQUALIZER_PRESET: usize = 11;

pub struct CloudAlpha2Driver;

impl CloudAlpha2Driver {
    fn query(
        io: &dyn HidIo,
        request: &[u8; MSG_SIZE],
        expect_reply_cmd: Option<u8>,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Option<[u8; MSG_SIZE]> {
        let cmd = request[0];
        let sub = request[1];
        log("tx", &format!("Alpha2 0x{cmd:02X}:0x{sub:02X}"), request);
        io.write(request).ok()?;
        let deadline = Instant::now() + Duration::from_millis(800);
        let mut buf = [0u8; MSG_SIZE];
        while Instant::now() < deadline {
            match io.read_timeout(&mut buf, 120) {
                Ok(n) if n >= 16 => {
                    let about_req =
                        buf[0] == REPORT_RESPONSE && buf[14] == cmd && buf[15] == sub;
                    match expect_reply_cmd {
                        None if about_req && buf[1] == RESPONSE_ACK => {
                            log("rx", "Alpha2 ACK", &buf[..n]);
                            return Some(buf);
                        }
                        Some(rc) if buf[0] == rc && buf[1] == sub => {
                            log("rx", &format!("Alpha2 0x{rc:02X}:0x{sub:02X}"), &buf[..n]);
                            return Some(buf);
                        }
                        _ => {}
                    }
                }
                Ok(_) => {}
                Err(_) => return None,
            }
        }
        None
    }

    fn read_audio_block(
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Option<[u8; AUDIO_BLOCK_SIZE]> {
        let mut req = [0u8; MSG_SIZE];
        req[0] = CMD_AUDIO;
        req[1] = SUB_AUDIO_GET;
        let reply = Self::query(io, &req, Some(CMD_AUDIO + 1), log)?;
        let mut block = [0u8; AUDIO_BLOCK_SIZE];
        block.copy_from_slice(&reply[AUDIO_BLOCK_REPLY_OFFSET..AUDIO_BLOCK_REPLY_OFFSET + AUDIO_BLOCK_SIZE]);
        Some(block)
    }

    fn write_audio_block(
        io: &dyn HidIo,
        block: &[u8; AUDIO_BLOCK_SIZE],
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let mut req = [0u8; MSG_SIZE];
        req[0] = CMD_AUDIO;
        req[1] = SUB_AUDIO_SET;
        req[AUDIO_BLOCK_REQUEST_OFFSET..AUDIO_BLOCK_REQUEST_OFFSET + AUDIO_BLOCK_SIZE]
            .copy_from_slice(block);
        Self::query(io, &req, None, log)
            .map(|_| ())
            .ok_or_else(|| "Base station did not acknowledge audio settings".to_string())
    }
}

pub fn parse_battery_reply(r: &[u8]) -> Vec<HeadsetEvent> {
    if r.len() < 8 || r[0] != CMD_BATTERY + 1 || r[1] != SUB_BATTERY {
        return Vec::new();
    }
    let level = r[2];
    if level > 100 {
        return Vec::new();
    }
    let chg = if r[3] == 0x01 {
        ChargingState::Charging
    } else {
        ChargingState::NotCharging
    };
    let voltage_mv = (r[6] as u16) | ((r[7] as u16) << 8);
    vec![
        HeadsetEvent::Battery(level),
        HeadsetEvent::Charging(chg),
        HeadsetEvent::BatteryVoltageMv(voltage_mv),
    ]
}

pub fn parse_audio_block(block: &[u8; AUDIO_BLOCK_SIZE]) -> Vec<HeadsetEvent> {
    let mut evs = vec![
        HeadsetEvent::Sidetone(block[SIDETONE_ENABLED] != 0),
        HeadsetEvent::SidetoneLevel(block[SIDETONE_LEVEL] as i16),
    ];
    let step = block[CHATMIX] as i16 - CHATMIX_BALANCED;
    if (-5..=5).contains(&step) {
        evs.push(HeadsetEvent::ChatMix(step as i8));
    }
    if (1..=3).contains(&block[EQUALIZER_PRESET]) {
        evs.push(HeadsetEvent::EqSlot(block[EQUALIZER_PRESET]));
    }
    evs
}

impl HeadsetDriver for CloudAlpha2Driver {
    fn model_key(&self) -> &'static str {
        "cloud_alpha2"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud Alpha 2 Wireless"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_eq_slot: true,
            eq_slot_range: Some((1, 3)),
            has_battery: true,
            has_charging: true,
            has_sidetone: true,
            has_sidetone_level: true,
            sidetone_level_range: Some((0, 20)),
            has_chatmix: true,
            rated_hours_24g: 250.0,
            rated_hours_bt: Some(250.0),
            rated_charge_minutes: 270.0,
            ..Default::default()
        }
    }

    fn refresh_all(
        &mut self,
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult {
        let mut res = RefreshResult::default();
        let mut conn_req = [0u8; MSG_SIZE];
        conn_req[0] = CMD_CONNECTION;
        conn_req[1] = SUB_CONNECTION;
        if let Some(reply) = Self::query(io, &conn_req, Some(CMD_CONNECTION + 1), log) {
            let connected = reply[2] != 0;
            res.linked = connected;
            res.events.push(HeadsetEvent::Link(connected));
            if !connected {
                return res;
            }
        }
        let mut batt_req = [0u8; MSG_SIZE];
        batt_req[0] = CMD_BATTERY;
        batt_req[1] = SUB_BATTERY;
        if let Some(reply) = Self::query(io, &batt_req, Some(CMD_BATTERY + 1), log) {
            res.events.extend(parse_battery_reply(&reply));
        }
        if let Some(block) = Self::read_audio_block(io, log) {
            res.events.extend(parse_audio_block(&block));
        }
        res
    }

    fn poll_events(
        &mut self,
        io: &dyn HidIo,
        timeout_ms: i32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<Vec<HeadsetEvent>, String> {
        let mut buf = [0u8; MSG_SIZE];
        match io.read_timeout(&mut buf, timeout_ms) {
            Ok(n) if n >= 3 && buf[0] == 0xFB && buf[1] == 0x0A => {
                log("ev", "Alpha2 link notification", &buf[..n]);
                Ok(vec![HeadsetEvent::Link(buf[2] != 0)])
            }
            Ok(_) => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let mut block = Self::read_audio_block(io, log)
            .ok_or_else(|| "Failed to read audio settings block".to_string())?;
        block[SIDETONE_ENABLED] = if enabled { 1 } else { 0 };
        Self::write_audio_block(io, &block, log)
    }

    fn set_sidetone_level(
        &mut self,
        io: &dyn HidIo,
        level: i16,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let mut block = Self::read_audio_block(io, log)
            .ok_or_else(|| "Failed to read audio settings block".to_string())?;
        let clamped = level.clamp(0, 20) as u8;
        block[SIDETONE_ENABLED] = if clamped > 0 { 1 } else { 0 };
        block[SIDETONE_LEVEL] = clamped;
        Self::write_audio_block(io, &block, log)
    }

    fn set_eq_slot(
        &mut self,
        io: &dyn HidIo,
        slot: u8,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let mut block = Self::read_audio_block(io, log)
            .ok_or_else(|| "Failed to read audio settings block".to_string())?;
        block[EQUALIZER_PRESET] = slot.clamp(1, 3);
        Self::write_audio_block(io, &block, log)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_alpha2_battery_and_audio_block() {
        let r = [0x51, 0x02, 74, 0x01, 0, 0, 0xB8, 0x0F];
        let evs = parse_battery_reply(&r);
        assert!(matches!(evs[0], HeadsetEvent::Battery(74)));
        assert!(matches!(evs[1], HeadsetEvent::Charging(ChargingState::Charging)));
        assert!(matches!(evs[2], HeadsetEvent::BatteryVoltageMv(0x0FB8)));

        let mut block = [0u8; AUDIO_BLOCK_SIZE];
        block[SIDETONE_ENABLED] = 1;
        block[SIDETONE_LEVEL] = 12;
        block[CHATMIX] = 0x82; // +2 toward chat
        block[EQUALIZER_PRESET] = 2;
        let aevs = parse_audio_block(&block);
        assert!(matches!(aevs[0], HeadsetEvent::Sidetone(true)));
        assert!(matches!(aevs[1], HeadsetEvent::SidetoneLevel(12)));
        assert!(matches!(aevs[2], HeadsetEvent::ChatMix(2)));
        assert!(matches!(aevs[3], HeadsetEvent::EqSlot(2)));
    }
}
