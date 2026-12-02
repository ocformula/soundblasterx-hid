// SPDX-License-Identifier: MPL-2.0

//! Cross-platform USB HID transport abstraction built on `hidapi`.
//! Full device enumeration, reader loop, and ACK matching are planned.

use core::fmt;
use sbx_proto::{DeviceModel, Frame, ProtoError};

/// Discovered Sound BlasterX USB HID device metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub model: DeviceModel,
    pub path: String,
    pub interface_number: i32,
    pub usage_page: u16,
    pub usage: u16,
    pub firmware: Option<String>,
}

/// Errors returned by the HID transport layer.
#[derive(Debug)]
pub enum HidError {
    Proto(ProtoError),
    HidApi(hidapi::HidError),
    NotImplemented(&'static str),
}

impl fmt::Display for HidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Proto(err) => write!(f, "protocol error: {err}"),
            Self::HidApi(err) => write!(f, "hidapi error: {err}"),
            Self::NotImplemented(msg) => write!(f, "not yet implemented: {msg}"),
        }
    }
}

impl std::error::Error for HidError {}

impl From<ProtoError> for HidError {
    fn from(value: ProtoError) -> Self {
        Self::Proto(value)
    }
}

impl From<hidapi::HidError> for HidError {
    fn from(value: hidapi::HidError) -> Self {
        Self::HidApi(value)
    }
}

/// Abstract transport interface for exchanging `0x5A` frames with a device.
pub trait Transport {
    fn send_frame(&mut self, frame: &Frame) -> Result<(), HidError>;
    fn read_frame(&mut self, timeout_ms: i32) -> Result<Option<Frame>, HidError>;
}

/// Enumerate the lighting/control HID interfaces of connected supported devices.
///
/// For models whose lighting interface is known
/// ([`DeviceModel::lighting_hid_usage`]), other HID interfaces of the same
/// device (such as consumer controls) are skipped. For models where it is not
/// verified yet, every HID interface is listed.
pub fn enumerate_devices() -> Result<Vec<DeviceInfo>, HidError> {
    let api = hidapi::HidApi::new()?;
    let mut devices = Vec::new();
    for info in api.device_list() {
        let Some(model) = DeviceModel::from_vid_pid(info.vendor_id(), info.product_id()) else {
            continue;
        };
        if model
            .lighting_hid_usage()
            .is_some_and(|expected| (info.usage_page(), info.usage()) != expected)
        {
            continue;
        }
        devices.push(DeviceInfo {
            model,
            path: info.path().to_string_lossy().into_owned(),
            interface_number: info.interface_number(),
            usage_page: info.usage_page(),
            usage: info.usage(),
            firmware: None,
        });
    }
    Ok(devices)
}
