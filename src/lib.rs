//! Athena CAN bus message definitions.
//!
//! The single source of truth for every frame on the Athena bus: IDs, node
//! ids, and encode/decode for each message, following the "CAN message byte
//! layouts" appendix of the Athena Custom Controller Firmware Spec.
//!
//! Conventions (from the spec):
//! - Classic CAN 2.0B, 11-bit IDs, 500 kbit/s.
//! - Senders send the DLC shown. Receivers accept a longer frame and ignore
//!   the extra bytes, and reject a shorter one.
//! - Little-endian (Intel); bit 0 is the least significant bit of byte 0.
//! - Physical values are SI integer fixed-point. Field names carry their
//!   unit, e.g. `coolant_temp_dc` is in tenths of °C.
//! - A field's all-ones raw value means invalid (sensor fault or not
//!   available). Those fields are `Option`s here; `None` is invalid.
//! - Reserved bits are sent as 0 and ignored on receipt.
//!
//! Every field is described once as a [`Signal`]; the codecs, the generated
//! Markdown tables (`docs/messages.md`) and the DBC (`athena.dbc`) all come
//! from those descriptions. Regenerate the files with
//! `UPDATE_GENERATED=1 cargo test`.
//!
//! `no_std`, so firmware can use it; tests run on the host with `cargo test`.

#![cfg_attr(not(test), no_std)]
// Tests use tables of `fn(&mut T)` setters, which clippy finds complex.
#![cfg_attr(test, allow(clippy::type_complexity))]

pub mod catalog;
pub mod clus;
pub mod cnsl;
pub mod disp;
pub mod eng;
pub mod enums;
pub mod events;
pub mod heartbeat;
pub mod hvac;
pub mod ovhd;
pub mod pwr;
pub mod signal;

#[cfg(test)]
mod generate;

pub use catalog::{AnyMessage, MESSAGES, decode};
pub use enums::*;
pub use signal::{Mux, Signal};

/// Message IDs.
pub mod ids {
    pub const ENG_FAST: u16 = 0x100;
    pub const ENG_SLOW: u16 = 0x101;
    pub const SPEED: u16 = 0x102;
    pub const BATTERY: u16 = 0x110;
    pub const CRUISE_STATUS: u16 = 0x120;
    pub const OVHD_SWITCHES: u16 = 0x200;
    pub const OVHD_ANALOG: u16 = 0x201;
    pub const CNSL_INPUTS: u16 = 0x210;
    pub const DISP_EVENTS: u16 = 0x220;
    pub const DISP_TRIP: u16 = 0x221;
    pub const PWR_STATUS: u16 = 0x300;
    pub const PWR_CURRENTS: u16 = 0x301;
    pub const HVAC_CMD: u16 = 0x400;
    pub const HVAC_STATUS: u16 = 0x401;
    pub const CLUS_STATUS: u16 = 0x500;
    pub const CLUS_ATTITUDE: u16 = 0x501;
    /// HEARTBEAT ID = `HEARTBEAT_BASE` + node id.
    pub const HEARTBEAT_BASE: u16 = 0x700;
}

/// A frame ready to send: 11-bit ID and up to 8 data bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub id: u16,
    pub len: usize,
    pub data: [u8; 8],
}

impl Frame {
    /// An all-zero frame of the message's DLC (reserved bits stay 0).
    pub const fn new(id: u16, dlc: usize) -> Self {
        Self {
            id,
            len: dlc,
            data: [0; 8],
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Fewer data bytes than the message's DLC.
    TooShort { expected: usize, got: usize },
    /// A multiplexed message with a multiplexer value it doesn't define.
    BadMux(u8),
    /// No message is defined for this ID.
    UnknownId(u16),
}

/// How often a message is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    /// Every this many milliseconds.
    Every(u16),
    /// Every this many milliseconds, and immediately on change.
    EveryAndOnChange(u16),
    /// Only on change.
    OnChange,
}

/// Everything the generators need to know about one message.
#[derive(Clone, Copy, Debug)]
pub struct MessageDef {
    pub id: u16,
    pub name: &'static str,
    pub sender: &'static str,
    pub period: Period,
    pub dlc: usize,
    pub signals: &'static [Signal],
    pub comment: &'static str,
}

impl MessageDef {
    /// Reject frames shorter than the DLC; longer ones are fine.
    pub fn check_len(&self, data: &[u8]) -> Result<(), DecodeError> {
        if data.len() < self.dlc {
            Err(DecodeError::TooShort {
                expected: self.dlc,
                got: data.len(),
            })
        } else {
            Ok(())
        }
    }

    pub const fn frame(&self) -> Frame {
        Frame::new(self.id, self.dlc)
    }
}

#[cfg(test)]
pub(crate) mod test_util {
    /// Assert that `bytes` has exactly these (start bit, length, value)
    /// fields set, and every other bit 0.
    pub fn assert_only(bytes: &[u8], expect: &[(u16, u8, u64)]) {
        let mut want = [0u8; 8];
        for &(start, len, value) in expect {
            crate::Signal::uint("T", start, len).put_raw(&mut want, value);
        }
        assert_eq!(bytes, &want[..bytes.len()], "frame bytes");
    }
}
