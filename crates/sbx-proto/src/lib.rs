// SPDX-License-Identifier: MPL-2.0

//! Pure-Rust protocol definitions and frame encoder/decoder for
//! Creative Sound BlasterX USB HID devices (`0x5A` / `CTSPP` framing, `0x3A` lighting).

#![forbid(unsafe_code)]

use core::fmt;

/// Leading magic byte for every Creative `CTSPP` HID report.
pub const MAGIC: u8 = 0x5A;

/// Wire payload length of a single HID report (excluding OS-prepended report ID `0x00`).
pub const REPORT_LEN: usize = 64;

/// Maximum payload length inside a 64-byte frame (`64 - 3` header bytes).
pub const MAX_PAYLOAD_LEN: usize = REPORT_LEN - 3;

/// USB Vendor ID for Creative Technology Ltd.
pub const VID_CREATIVE: u16 = 0x041E;

/// Supported Sound BlasterX USB HID models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceModel {
    Katana,
    KratosS5,
}

impl DeviceModel {
    pub const fn pid(self) -> u16 {
        match self {
            Self::Katana => 0x3247,
            Self::KratosS5 => 0x30CA,
        }
    }

    pub const fn led_count(self) -> usize {
        match self {
            Self::Katana => 49,
            Self::KratosS5 => 8,
        }
    }

    pub const fn from_vid_pid(vid: u16, pid: u16) -> Option<Self> {
        if vid != VID_CREATIVE {
            return None;
        }
        match pid {
            0x3247 => Some(Self::Katana),
            0x30CA => Some(Self::KratosS5),
            _ => None,
        }
    }

    /// HID `(usage_page, usage)` of the vendor lighting/control interface, or
    /// `None` while it has not been verified for this model.
    pub const fn lighting_hid_usage(self) -> Option<(u16, u16)> {
        match self {
            Self::Katana => Some((0xFF00, 0x0001)),
            Self::KratosS5 => Some((0xFF00, 0x0001)),
        }
    }
}

/// Top-level `0x5A` command IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Command {
    Ack = 0x02,
    SystemInfo = 0x07,
    Lighting = 0x3A,
}

/// Acknowledgment status byte in `5A 02 0A <cmd> <status> ...`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AckStatus {
    Ok,
    Rejected,
    Other(u8),
}

impl From<u8> for AckStatus {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Ok,
            0x81 => Self::Rejected,
            other => Self::Other(other),
        }
    }
}

/// Subcommands under `Command::Lighting` (`0x3A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LightingSubcommand {
    GetPeriodRange = 0x03,
    SetLedGrouping = 0x04,
    GetLedGrouping = 0x05,
    SetMasterLed = 0x06,
    GetMasterLed = 0x07,
    SetSlotPattern = 0x08,
    GetSlotPattern = 0x09,
    SetCustomization = 0x0A,
    GetCustomization = 0x0B,
    CapQuery0E = 0x0E,
    SetActiveSlot = 0x0F,
    GetActiveSlot = 0x10,
    CapQuery14 = 0x14,
    SetProfileName = 0x15,
    GetProfileName = 0x16,
    CapQuery1A = 0x1A,
}

/// Hardware LED pattern identifiers (`CTLED_Pattern`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LedPattern {
    None = 0x00,
    ColourCycle = 0x01,
    Static = 0x03,
    Wave = 0x04,
    Pulsate = 0x05,
    Aurora = 0x08,
}

/// Wave pattern flow direction (`CTLED_PatternDirection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WaveDirection {
    LeftToRight = 0x01,
    RightToLeft = 0x02,
}

/// RGBA color encoded on the wire as `A, B, G, R`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 0xFF)
    }

    pub const fn to_abgr(self) -> [u8; 4] {
        [self.a, self.b, self.g, self.r]
    }

    pub const fn from_abgr(bytes: [u8; 4]) -> Self {
        Self {
            a: bytes[0],
            b: bytes[1],
            g: bytes[2],
            r: bytes[3],
        }
    }
}

/// Errors produced when encoding or decoding `0x5A` frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtoError {
    InvalidMagic(u8),
    ReportTooShort(usize),
    PayloadTooLong(usize),
    /// The length byte declares more payload than the report contains.
    Truncated {
        declared: usize,
        available: usize,
    },
    TooManyColors(usize),
}

impl fmt::Display for ProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic(b) => write!(f, "invalid frame magic 0x{b:02x} (expected 0x5a)"),
            Self::ReportTooShort(len) => write!(f, "report length {len} is shorter than 3 bytes"),
            Self::PayloadTooLong(len) => {
                write!(f, "payload length {len} exceeds max {MAX_PAYLOAD_LEN}")
            }
            Self::Truncated {
                declared,
                available,
            } => write!(
                f,
                "length byte declares {declared} payload bytes but only {available} are present"
            ),
            Self::TooManyColors(n) => write!(f, "color count {n} exceeds single-frame capacity"),
        }
    }
}

/// Decoded `0x5A` protocol frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub command: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(command: u8, payload: Vec<u8>) -> Result<Self, ProtoError> {
        if payload.len() > MAX_PAYLOAD_LEN {
            return Err(ProtoError::PayloadTooLong(payload.len()));
        }
        Ok(Self { command, payload })
    }

    /// Encode this frame into a zero-padded 64-byte HID payload.
    pub fn encode_report(&self) -> Result<[u8; REPORT_LEN], ProtoError> {
        if self.payload.len() > MAX_PAYLOAD_LEN {
            return Err(ProtoError::PayloadTooLong(self.payload.len()));
        }
        let mut buf = [0u8; REPORT_LEN];
        buf[0] = MAGIC;
        buf[1] = self.command;
        buf[2] = self.payload.len() as u8;
        buf[3..3 + self.payload.len()].copy_from_slice(&self.payload);
        Ok(buf)
    }

    /// Decode a 64-byte (or shorter unpadded) HID payload.
    pub fn decode_report(report: &[u8]) -> Result<Self, ProtoError> {
        if report.len() < 3 {
            return Err(ProtoError::ReportTooShort(report.len()));
        }
        if report[0] != MAGIC {
            return Err(ProtoError::InvalidMagic(report[0]));
        }
        let command = report[1];
        let len = report[2] as usize;
        if len > MAX_PAYLOAD_LEN {
            return Err(ProtoError::PayloadTooLong(len));
        }
        if report.len() < 3 + len {
            return Err(ProtoError::Truncated {
                declared: len,
                available: report.len() - 3,
            });
        }
        Ok(Self {
            command,
            payload: report[3..3 + len].to_vec(),
        })
    }
}

/// Builders for common `0x3A` lighting frames.
pub struct LightingCommand;

impl LightingCommand {
    pub fn set_master_led(enabled: bool) -> Frame {
        Frame {
            command: Command::Lighting as u8,
            payload: vec![LightingSubcommand::SetMasterLed as u8, u8::from(enabled)],
        }
    }

    pub fn set_active_slot(slot: u8) -> Frame {
        Frame {
            command: Command::Lighting as u8,
            payload: vec![LightingSubcommand::SetActiveSlot as u8, slot],
        }
    }

    pub fn set_slot_pattern(slot: u8, pattern: LedPattern) -> Frame {
        Frame {
            command: Command::Lighting as u8,
            payload: vec![
                LightingSubcommand::SetSlotPattern as u8,
                slot,
                pattern as u8,
            ],
        }
    }

    pub fn set_led_grouping(
        pattern: LedPattern,
        group_count: u16,
        led_groups: &[u8],
    ) -> Result<Frame, ProtoError> {
        let mut payload = Vec::with_capacity(5 + led_groups.len());
        payload.push(LightingSubcommand::SetLedGrouping as u8);
        payload.push(0x00);
        payload.push(pattern as u8);
        payload.extend_from_slice(&group_count.to_le_bytes());
        payload.extend_from_slice(led_groups);
        Frame::new(Command::Lighting as u8, payload)
    }

    pub fn set_group_colors(
        pattern: LedPattern,
        first_group: u8,
        colors: &[Color],
    ) -> Result<Frame, ProtoError> {
        if colors.len() > 14 {
            return Err(ProtoError::TooManyColors(colors.len()));
        }
        let mut payload = Vec::with_capacity(5 + colors.len() * 4);
        payload.push(LightingSubcommand::SetCustomization as u8);
        payload.push(0x00);
        payload.push(pattern as u8);
        payload.push(0x01);
        payload.push(first_group);
        for c in colors {
            payload.extend_from_slice(&c.to_abgr());
        }
        Frame::new(Command::Lighting as u8, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_kratos_master_on_and_off() {
        let on = LightingCommand::set_master_led(true)
            .encode_report()
            .unwrap();
        assert_eq!(&on[..5], &[0x5A, 0x3A, 0x02, 0x06, 0x01]);
        assert!(on[5..].iter().all(|&b| b == 0));

        let off = LightingCommand::set_master_led(false)
            .encode_report()
            .unwrap();
        assert_eq!(&off[..5], &[0x5A, 0x3A, 0x02, 0x06, 0x00]);
    }

    #[test]
    fn encodes_kratos_slot_5_and_grouping() {
        let slot5 = LightingCommand::set_active_slot(5).encode_report().unwrap();
        assert_eq!(&slot5[..5], &[0x5A, 0x3A, 0x02, 0x0F, 0x05]);

        let pat = LightingCommand::set_slot_pattern(5, LedPattern::Static)
            .encode_report()
            .unwrap();
        assert_eq!(&pat[..6], &[0x5A, 0x3A, 0x03, 0x08, 0x05, 0x03]);

        let groups = [2, 3, 4, 5, 6, 7, 8, 9];
        let grp = LightingCommand::set_led_grouping(LedPattern::Static, 8, &groups)
            .unwrap()
            .encode_report()
            .unwrap();
        assert_eq!(
            &grp[..16],
            &[
                0x5A, 0x3A, 0x0D, 0x04, 0x00, 0x03, 0x08, 0x00, 2, 3, 4, 5, 6, 7, 8, 9
            ]
        );
    }

    #[test]
    fn encodes_single_group_for_all_leds() {
        let groups = [1; 8];
        let grp = LightingCommand::set_led_grouping(LedPattern::Static, 1, &groups)
            .unwrap()
            .encode_report()
            .unwrap();
        assert_eq!(
            &grp[..16],
            &[
                0x5A, 0x3A, 0x0D, 0x04, 0x00, 0x03, 0x01, 0x00, 1, 1, 1, 1, 1, 1, 1, 1
            ]
        );
    }

    #[test]
    fn encodes_abgr_color_frame() {
        let colors = [Color::rgb(0x11, 0x22, 0x33); 8];
        let report = LightingCommand::set_group_colors(LedPattern::Static, 2, &colors)
            .unwrap()
            .encode_report()
            .unwrap();
        assert_eq!(
            &report[..8],
            &[0x5A, 0x3A, 0x25, 0x0A, 0x00, 0x03, 0x01, 0x02]
        );
        assert_eq!(&report[8..12], &[0xFF, 0x33, 0x22, 0x11]);
        assert_eq!(&report[36..40], &[0xFF, 0x33, 0x22, 0x11]);
        assert!(report[40..].iter().all(|&b| b == 0));
    }

    #[test]
    fn roundtrips_firmware_query_and_ack() {
        let raw = [0x5A, 0x07, 0x01, 0x02];
        let decoded = Frame::decode_report(&raw).unwrap();
        assert_eq!(decoded.command, 0x07);
        assert_eq!(decoded.payload, vec![0x02]);

        let ack = [
            0x5A, 0x02, 0x0A, 0x3A, 0x00, 0x06, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        let ack_frame = Frame::decode_report(&ack).unwrap();
        assert_eq!(ack_frame.command, Command::Ack as u8);
        assert_eq!(AckStatus::from(ack_frame.payload[1]), AckStatus::Ok);
    }

    #[test]
    fn rejects_truncated_and_oversized_reports() {
        assert_eq!(
            Frame::decode_report(&[0x5A, 0x3A, 0x05, 0x06]),
            Err(ProtoError::Truncated {
                declared: 5,
                available: 1
            })
        );
        assert_eq!(
            Frame::decode_report(&[0x5A, 0x3A, 0x3E]),
            Err(ProtoError::PayloadTooLong(0x3E))
        );
        assert_eq!(
            Frame::decode_report(&[0x00, 0x3A, 0x00]),
            Err(ProtoError::InvalidMagic(0x00))
        );
    }
}
