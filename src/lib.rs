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

pub use catalog::{AnyMessage, MESSAGES, decode, message_def};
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

    /// How long after its last frame this message counts as stale, or
    /// `None` for an on-change-only message, which has no rate to miss.
    /// See [`freshness`].
    pub const fn stale_after_ms(&self) -> Option<u32> {
        freshness::stale_after_ms(self.id, self.period)
    }
}

/// When a message is stale (spec, CAN message set, "Timeouts"): not seen for
/// [`STALE_PERIODS`](freshness::STALE_PERIODS) of its periods, and never
/// sooner than [`STALE_MIN_MS`](freshness::STALE_MIN_MS). HVAC_CMD is the
/// exception at [`HVAC_CMD_STALE_MS`](freshness::HVAC_CMD_STALE_MS), per the
/// HVAC brief. Consumers then use the safe state from the spec's Safety
/// section.
pub mod freshness {
    use crate::{Period, ids};

    pub const STALE_PERIODS: u32 = 5;
    pub const STALE_MIN_MS: u32 = 500;
    pub const HVAC_CMD_STALE_MS: u32 = 1_000;

    /// The stale timeout for a message with this ID and period.
    pub const fn stale_after_ms(id: u16, period: Period) -> Option<u32> {
        let period_ms = match period {
            Period::Every(ms) | Period::EveryAndOnChange(ms) => ms as u32,
            Period::OnChange => return None,
        };
        if id == ids::HVAC_CMD {
            return Some(HVAC_CMD_STALE_MS);
        }
        let t = STALE_PERIODS * period_ms;
        Some(if t < STALE_MIN_MS { STALE_MIN_MS } else { t })
    }

    #[cfg(test)]
    mod tests {
        use crate::{MESSAGES, ids, message_def};

        fn stale(id: u16) -> Option<u32> {
            message_def(id).and_then(|m| m.stale_after_ms())
        }

        #[test]
        fn stale_after_five_periods() {
            assert_eq!(stale(ids::ENG_SLOW), Some(1_000)); // 200 ms
            assert_eq!(stale(ids::PWR_CURRENTS), Some(2_500)); // 500 ms
            assert_eq!(stale(ids::DISP_TRIP), Some(5_000)); // 1 s
        }

        #[test]
        fn stale_minimum_500_ms() {
            assert_eq!(stale(ids::SPEED), Some(500)); // 20 ms
            assert_eq!(stale(ids::ENG_FAST), Some(500)); // 50 ms
            assert_eq!(stale(ids::BATTERY), Some(500)); // 100 ms
            assert_eq!(stale(ids::HEARTBEAT_BASE + 2), Some(500));
        }

        #[test]
        fn hvac_cmd_stale_after_1_s() {
            assert_eq!(stale(ids::HVAC_CMD), Some(1_000));
        }

        #[test]
        fn on_change_only_never_stale() {
            assert_eq!(stale(ids::DISP_EVENTS), None);
        }

        #[test]
        fn every_periodic_message_has_a_timeout() {
            for m in MESSAGES {
                assert_eq!(
                    m.stale_after_ms().is_none(),
                    m.id == ids::DISP_EVENTS,
                    "{}",
                    m.name
                );
            }
        }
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
