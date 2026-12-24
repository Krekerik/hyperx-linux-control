use super::{charging_from_u8, format_hex, HeadsetDriver, HeadsetEvent, HidIo, RefreshResult};
use crate::models::DriverCapabilities;
use std::thread;
use std::time::{Duration, Instant};

pub const PACKET_LEN: usize = 64;
pub const REPORT_CMD: u8 = 0x0C;
pub const REPORT_NOTIFY: u8 = 0x0D;
pub const RW_SET: u8 = 0x00;
pub const RW_GET: u8 = 0x01;

pub mod op {
    pub const SET_MIC_MUTE: u8 = 0x01;
    pub const GET_LINK: u8 = 0x02;
    pub const GET_MIC_MUTE: u8 = 0x04;
    pub const GET_BATTERY: u8 = 0x06;
    pub const SET_VOICE_PROMPT: u8 = 0x0B;
    pub const SET_SIDETONE: u8 = 0x0D;
    pub const SET_EQ_SLOT: u8 = 0x0F;
    pub const GET_VOICE_PROMPT: u8 = 0x14;
    pub const GET_SIDETONE: u8 = 0x16;
    pub const GET_EQ_SLOT: u8 = 0x1C;
    pub const GET_MIC_BOOM: u8 = 0x43;
    pub const SET_SIDETONE_LEVEL: u8 = 0x44;
    pub const GET_SIDETONE_LEVEL: u8 = 0x45;
    pub const SET_PLAYBACK_MUTE: u8 = 0x46;
    pub const GET_PLAYBACK_MUTE: u8 = 0x47;
    pub const GET_CHARGING: u8 = 0x48;
    pub const GET_INFO: u8 = 0x49;
    pub const SET_AUTO_OFF: u8 = 0x4A;
    pub const GET_AUTO_OFF: u8 = 0x4B;
    pub const GET_COLOR: u8 = 0x4D;
    pub const SET_EQ_BAND: u8 = 0x5F;
}

pub fn sku_color_name(code: u8) -> String {
    match code {
        0 => "Black",
        1 => "White",
        2 => "Black / Red",
        3 => "Black / Blue",
        4 => "Black / Green",
        5 => "White / Pink",
        6 => "White / Blue",
        7 => "White / Green",
        8 => "Gray / Green",
        9 => "Black / White",
        10 => "Silver / Black",
        11 => "Blue / Black",
        12 => "White / Purple",
        13 => "White / Black",
        14 => "Black / Purple",
        15 => "Gray / Red",
        16 => "Purple",
        22 => "White / Silver",
        _ => return format!("Unknown ({code})"),
    }
    .to_string()
}

pub fn build_packet(rw: u8, opcode: u8, args: &[u8]) -> [u8; PACKET_LEN] {
    let mut pkt = [0u8; PACKET_LEN];
    pkt[0] = REPORT_CMD;
    pkt[1] = 0x02;
    pkt[2] = 0x03;
    pkt[3] = rw;
    pkt[4] = 0x00;
    pkt[5] = opcode;
    for (i, b) in args.iter().enumerate() {
        if 6 + i < PACKET_LEN {
            pkt[6 + i] = *b;
        }
    }
    pkt
}

pub fn eq_band_packet(band: usize, gain_db: f32, depop: bool) -> [u8; PACKET_LEN] {
    let b = band.min(9) as u8;
    let centi = (gain_db * 100.0).round().clamp(-32768.0, 32767.0) as i16;
    let u16_val = centi as u16;
    build_packet(
        RW_SET,
        op::SET_EQ_BAND,
        &[b, (u16_val >> 8) as u8, (u16_val & 0xFF) as u8, if depop { 1 } else { 0 }],
    )
}

pub fn auto_off_packet(seconds: u32) -> [u8; PACKET_LEN] {
    let s = seconds.min(0xFFFF) as u16;
    build_packet(RW_SET, op::SET_AUTO_OFF, &[(s >> 8) as u8, (s & 0xFF) as u8])
}

pub fn parse_packet(pkt: &[u8]) -> Vec<HeadsetEvent> {
    if pkt.is_empty() {
        return Vec::new();
    }
    match pkt[0] {
        REPORT_CMD if pkt.len() >= 7 => {
            let rw = pkt[3];
            let opcode = pkt[5];
            let v = pkt[6];
            if rw == RW_SET {
                return Vec::new();
            }
            if v == 0xFF && opcode != op::GET_SIDETONE_LEVEL && opcode != op::GET_AUTO_OFF {
                return Vec::new();
            }
            match opcode {
                op::GET_LINK => vec![HeadsetEvent::Link(v == 2)],
                op::GET_MIC_MUTE => vec![HeadsetEvent::MicMute(v == 1)],
                op::GET_BATTERY => vec![HeadsetEvent::Battery(v.min(100))],
                op::GET_VOICE_PROMPT => vec![HeadsetEvent::VoicePrompts(v == 1)],
                op::GET_SIDETONE => vec![HeadsetEvent::Sidetone(v == 1)],
                op::GET_SIDETONE_LEVEL => vec![HeadsetEvent::SidetoneLevel(v as i8 as i16)],
                op::GET_PLAYBACK_MUTE => vec![HeadsetEvent::PlaybackMute(v == 1)],
                op::GET_CHARGING => vec![HeadsetEvent::Charging(charging_from_u8(v))],
                op::GET_EQ_SLOT => vec![HeadsetEvent::EqSlot(v)],
                op::GET_MIC_BOOM => vec![HeadsetEvent::MicBoomRaw(v)],
                op::GET_COLOR => vec![HeadsetEvent::Color(sku_color_name(v))],
                op::GET_AUTO_OFF => {
                    let lo = *pkt.get(7).unwrap_or(&0) as u16;
                    let s = ((v as u16) << 8) | lo;
                    if s == 0xFFFF {
                        Vec::new()
                    } else {
                        vec![HeadsetEvent::AutoOffSeconds(s as u32)]
                    }
                }
                op::GET_INFO => {
                    let end = pkt.len().min(38);
                    vec![HeadsetEvent::InfoHex(format_hex(&pkt[6..end]))]
                }
                _ => Vec::new(),
            }
        }
        REPORT_NOTIFY if pkt.len() >= 6 => {
            let ntype = pkt[4];
            let v = pkt[5];
            match ntype {
                1 => vec![HeadsetEvent::Battery(v.min(100))],
                3 => vec![HeadsetEvent::MicMute(v == 1)],
                5 => vec![HeadsetEvent::Sidetone(v == 1)],
                10 => vec![HeadsetEvent::Charging(charging_from_u8(v))],
                12 => vec![HeadsetEvent::Link(v == 1)],
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    }
}

pub struct Cloud3sDriver {
    telemetry_blocked: bool,
}

impl Cloud3sDriver {
    pub fn new() -> Self {
        Self {
            telemetry_blocked: false,
        }
    }

    fn query(
        &self,
        io: &dyn HidIo,
        opcode: u8,
        timeout_ms: u64,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Option<Vec<u8>> {
        let req = build_packet(RW_GET, opcode, &[]);
        log("tx", &format!("GET 0x{opcode:02X}"), &req);
        if io.write(&req).is_err() {
            return None;
        }
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let mut buf = [0u8; 64];
        while Instant::now() < deadline {
            let left = deadline
                .saturating_duration_since(Instant::now())
                .as_millis() as i32;
            match io.read_timeout(&mut buf, left.clamp(20, 200)) {
                Ok(n) if n >= 7 => {
                    let slice = &buf[..n];
                    if slice[0] == REPORT_CMD && slice[3] == RW_GET && slice[5] == opcode {
                        log("rx", &format!("GET 0x{opcode:02X}"), slice);
                        return Some(slice.to_vec());
                    }
                    log("ev", "Async report", slice);
                }
                Ok(_) => {}
                Err(_) => return None,
            }
        }
        None
    }

    fn send_set(
        &self,
        io: &dyn HidIo,
        pkt: &[u8; PACKET_LEN],
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        log("tx", &format!("SET 0x{:02X}", pkt[5]), pkt);
        io.write(pkt)?;
        thread::sleep(Duration::from_millis(12));
        Ok(())
    }
}

impl HeadsetDriver for Cloud3sDriver {
    fn model_key(&self) -> &'static str {
        "cloud3s"
    }

    fn display_name(&self) -> &'static str {
        "HyperX Cloud III S Wireless"
    }

    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            has_eq_10band: true,
            has_eq_slot: true,
            eq_slot_range: Some((0, 5)),
            has_battery: true,
            has_charging: true,
            has_mic_mute: true,
            has_sidetone: true,
            has_sidetone_level: true,
            sidetone_level_range: Some((-6, 6)),
            has_voice_prompts: true,
            has_auto_off: true,
            has_playback_mute: true,
            has_chatmix: false,
            has_color: true,
            has_mic_boom: true,
            rated_hours_24g: 120.0,
            rated_hours_bt: Some(200.0),
            rated_charge_minutes: 300.0,
        }
    }

    fn is_telemetry_blocked(&self) -> bool {
        self.telemetry_blocked
    }

    fn refresh_all(
        &mut self,
        io: &dyn HidIo,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> RefreshResult {
        let mut res = RefreshResult::default();
        let Some(link_pkt) = self.query(io, op::GET_LINK, 800, log) else {
            return res;
        };
        let link_events = parse_packet(&link_pkt);
        let is_linked = link_events
            .iter()
            .any(|e| matches!(e, HeadsetEvent::Link(true)));
        res.linked = is_linked;
        res.events.extend(link_events);
        if !is_linked {
            return res;
        }

        // Probe battery first to detect Linux 9-byte USB quirk immediately without stalling 12s.
        let Some(batt_pkt) = self.query(io, op::GET_BATTERY, 800, log) else {
            self.telemetry_blocked = true;
            res.telemetry_blocked = true;
            log(
                "in",
                "Dongle is not forwarding headset replies (missing usbcore.quirks=03f0:xxxx:r?). Switching to fast write-only mode.",
                &[],
            );
            return res;
        };
        self.telemetry_blocked = false;
        res.events.extend(parse_packet(&batt_pkt));

        for opcode in [
            op::GET_CHARGING,
            op::GET_COLOR,
            op::GET_MIC_MUTE,
            op::GET_SIDETONE,
            op::GET_SIDETONE_LEVEL,
            op::GET_VOICE_PROMPT,
            op::GET_AUTO_OFF,
            op::GET_PLAYBACK_MUTE,
            op::GET_EQ_SLOT,
            op::GET_MIC_BOOM,
            op::GET_INFO,
        ] {
            if let Some(pkt) = self.query(io, opcode, 600, log) {
                res.events.extend(parse_packet(&pkt));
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
            Ok(n) if n > 0 => {
                let slice = &buf[..n];
                let evs = parse_packet(slice);
                if !evs.is_empty() {
                    log("ev", "HID event", slice);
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
        let pkt = build_packet(RW_SET, op::SET_MIC_MUTE, &[if muted { 1 } else { 0 }]);
        self.send_set(io, &pkt, log)
    }

    fn set_sidetone(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let pkt = build_packet(RW_SET, op::SET_SIDETONE, &[if enabled { 1 } else { 0 }]);
        self.send_set(io, &pkt, log)
    }

    fn set_sidetone_level(
        &mut self,
        io: &dyn HidIo,
        level: i16,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let b = level.clamp(-128, 127) as i8 as u8;
        let pkt = build_packet(RW_SET, op::SET_SIDETONE_LEVEL, &[b]);
        self.send_set(io, &pkt, log)
    }

    fn set_voice_prompts(
        &mut self,
        io: &dyn HidIo,
        enabled: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let pkt = build_packet(RW_SET, op::SET_VOICE_PROMPT, &[if enabled { 1 } else { 0 }]);
        self.send_set(io, &pkt, log)
    }

    fn set_playback_mute(
        &mut self,
        io: &dyn HidIo,
        muted: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let pkt = build_packet(RW_SET, op::SET_PLAYBACK_MUTE, &[if muted { 1 } else { 0 }]);
        self.send_set(io, &pkt, log)
    }

    fn set_auto_off_seconds(
        &mut self,
        io: &dyn HidIo,
        seconds: u32,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let pkt = auto_off_packet(seconds);
        self.send_set(io, &pkt, log)
    }

    fn set_eq_slot(
        &mut self,
        io: &dyn HidIo,
        slot: u8,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let pkt = build_packet(RW_SET, op::SET_EQ_SLOT, &[slot.min(5)]);
        self.send_set(io, &pkt, log)
    }

    fn set_eq_band(
        &mut self,
        io: &dyn HidIo,
        band: usize,
        gain_db: f32,
        depop: bool,
        log: &mut dyn FnMut(&str, &str, &[u8]),
    ) -> Result<(), String> {
        let pkt = eq_band_packet(band, gain_db, depop);
        self.send_set(io, &pkt, log)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn encodes_eq_positive_negative_and_depop() {
        let pos = eq_band_packet(0, 6.0, false);
        assert_eq!(&pos[5..10], &[0x5F, 0x00, 0x02, 0x58, 0x00]);
        let neg = eq_band_packet(9, -2.5, true);
        assert_eq!(&neg[5..10], &[0x5F, 0x09, 0xFF, 0x06, 0x01]);
    }

    #[test]
    fn encodes_auto_off_big_endian() {
        let p = auto_off_packet(1200);
        assert_eq!(&p[5..8], &[0x4A, 0x04, 0xB0]);
        let never = auto_off_packet(0);
        assert_eq!(&never[5..8], &[0x4A, 0x00, 0x00]);
    }

    #[test]
    fn parses_sentinels_and_notifications() {
        assert!(parse_packet(&[0x0C, 0x02, 0x03, 0x01, 0x00, 0x06, 0xFF]).is_empty());
        assert!(parse_packet(&[0x0C, 0x02, 0x03, 0x01, 0x00, 0x4B, 0xFF, 0xFF]).is_empty());
        assert!(matches!(
            parse_packet(&[0x0C, 0x02, 0x03, 0x01, 0x00, 0x4B, 0x00, 0xFF])[0],
            HeadsetEvent::AutoOffSeconds(255)
        ));
        assert!(matches!(
            parse_packet(&[0x0C, 0x02, 0x03, 0x01, 0x00, 0x45, 0xFF])[0],
            HeadsetEvent::SidetoneLevel(-1)
        ));
        assert!(matches!(
            parse_packet(&[0x0D, 0x02, 0x03, 0x00, 1, 77])[0],
            HeadsetEvent::Battery(77)
        ));
    }

    struct MockBlockedIo {
        written: RefCell<Vec<u8>>,
    }

    impl HidIo for MockBlockedIo {
        fn write(&self, data: &[u8]) -> Result<usize, String> {
            self.written.borrow_mut().push(data[5]);
            Ok(data.len())
        }
        fn read_timeout(&self, buf: &mut [u8], _timeout_ms: i32) -> Result<usize, String> {
            if self.written.borrow().last() == Some(&op::GET_LINK) {
                buf[0..7].copy_from_slice(&[0x0C, 0x02, 0x03, 0x01, 0x00, 0x02, 0x02]);
                return Ok(7);
            }
            Ok(0)
        }
    }

    #[test]
    fn detects_telemetry_blocked_fast() {
        let mut drv = Cloud3sDriver::new();
        let io = MockBlockedIo {
            written: RefCell::new(Vec::new()),
        };
        let res = drv.refresh_all(&io, &mut |_, _, _| {});
        assert!(res.linked);
        assert!(res.telemetry_blocked);
        assert!(drv.is_telemetry_blocked());
        assert_eq!(*io.written.borrow(), vec![op::GET_LINK, op::GET_BATTERY]);
    }

    struct MockUnpluggedIo;

    impl HidIo for MockUnpluggedIo {
        fn write(&self, _data: &[u8]) -> Result<usize, String> {
            Err("No such device".to_string())
        }
        fn read_timeout(&self, _buf: &mut [u8], _timeout_ms: i32) -> Result<usize, String> {
            Err("No such device".to_string())
        }
    }

    #[test]
    fn poll_events_propagates_io_error_on_unplug() {
        let mut drv = Cloud3sDriver::new();
        let io = MockUnpluggedIo;
        let res = drv.poll_events(&io, 50, &mut |_, _, _| {});
        assert!(res.is_err());
    }
}
