//! Every message on the bus, and decoding by ID.

use crate::clus::{ClusAttitude, ClusStatus, clus_attitude, clus_status};
use crate::cnsl::{CnslInputs, cnsl_inputs};
use crate::disp::{DispEvents, DispTrip, disp_events, disp_trip};
use crate::eng::{
    Battery, CruiseStatus, EngFast, EngSlow, Speed, battery, cruise_status, eng_fast, eng_slow,
    speed,
};
use crate::enums::Node;
use crate::heartbeat::{self, Heartbeat};
use crate::hvac::{HvacCmd, HvacStatus, hvac_cmd, hvac_status};
use crate::ovhd::{OvhdAnalog, OvhdSwitches, ovhd_analog, ovhd_switches};
use crate::pwr::{PwrCurrents, PwrStatus, pwr_currents, pwr_status};
use crate::{DecodeError, MessageDef, ids};

/// Every message definition, in ID order, including one HEARTBEAT per node.
pub const MESSAGES: &[MessageDef] = &[
    eng_fast::DEF,
    eng_slow::DEF,
    speed::DEF,
    battery::DEF,
    cruise_status::DEF,
    ovhd_switches::DEF,
    ovhd_analog::DEF,
    cnsl_inputs::DEF,
    disp_events::DEF,
    disp_trip::DEF,
    pwr_status::DEF,
    pwr_currents::DEF,
    hvac_cmd::DEF,
    hvac_status::DEF,
    clus_status::DEF,
    clus_attitude::DEF,
    heartbeat::def(Node::Eng),
    heartbeat::def(Node::Pwr),
    heartbeat::def(Node::Ovhd),
    heartbeat::def(Node::Cnsl),
    heartbeat::def(Node::Disp),
    heartbeat::def(Node::Hvac),
    heartbeat::def(Node::Clus),
];

/// Any decoded message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnyMessage {
    EngFast(EngFast),
    EngSlow(EngSlow),
    Speed(Speed),
    Battery(Battery),
    CruiseStatus(CruiseStatus),
    OvhdSwitches(OvhdSwitches),
    OvhdAnalog(OvhdAnalog),
    CnslInputs(CnslInputs),
    DispEvents(DispEvents),
    DispTrip(DispTrip),
    PwrStatus(PwrStatus),
    PwrCurrents(PwrCurrents),
    HvacCmd(HvacCmd),
    HvacStatus(HvacStatus),
    ClusStatus(ClusStatus),
    ClusAttitude(ClusAttitude),
    Heartbeat(Heartbeat),
}

/// Decode a received frame by its 11-bit ID.
/// The definition of the message with this ID, if there is one.
pub fn message_def(id: u16) -> Option<&'static MessageDef> {
    MESSAGES.iter().find(|m| m.id == id)
}

pub fn decode(id: u16, data: &[u8]) -> Result<AnyMessage, DecodeError> {
    use AnyMessage as M;
    Ok(match id {
        ids::ENG_FAST => M::EngFast(EngFast::decode(data)?),
        ids::ENG_SLOW => M::EngSlow(EngSlow::decode(data)?),
        ids::SPEED => M::Speed(Speed::decode(data)?),
        ids::BATTERY => M::Battery(Battery::decode(data)?),
        ids::CRUISE_STATUS => M::CruiseStatus(CruiseStatus::decode(data)?),
        ids::OVHD_SWITCHES => M::OvhdSwitches(OvhdSwitches::decode(data)?),
        ids::OVHD_ANALOG => M::OvhdAnalog(OvhdAnalog::decode(data)?),
        ids::CNSL_INPUTS => M::CnslInputs(CnslInputs::decode(data)?),
        ids::DISP_EVENTS => M::DispEvents(DispEvents::decode(data)?),
        ids::DISP_TRIP => M::DispTrip(DispTrip::decode(data)?),
        ids::PWR_STATUS => M::PwrStatus(PwrStatus::decode(data)?),
        ids::PWR_CURRENTS => M::PwrCurrents(PwrCurrents::decode(data)?),
        ids::HVAC_CMD => M::HvacCmd(HvacCmd::decode(data)?),
        ids::HVAC_STATUS => M::HvacStatus(HvacStatus::decode(data)?),
        ids::CLUS_STATUS => M::ClusStatus(ClusStatus::decode(data)?),
        ids::CLUS_ATTITUDE => M::ClusAttitude(ClusAttitude::decode(data)?),
        id if heartbeat::is_heartbeat_id(id) => M::Heartbeat(Heartbeat::decode(data)?),
        id => return Err(DecodeError::UnknownId(id)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mux;

    #[test]
    fn no_two_messages_share_an_id() {
        let mut ids: Vec<u16> = MESSAGES.iter().map(|m| m.id).collect();
        ids.sort_unstable();
        for pair in ids.windows(2) {
            assert_ne!(pair[0], pair[1], "ID 0x{:03X} is used twice", pair[0]);
        }
    }

    #[test]
    fn every_id_is_11_bit() {
        for m in MESSAGES {
            assert!(m.id <= 0x7FF, "{} 0x{:X}", m.name, m.id);
        }
    }

    #[test]
    fn every_signal_fits_its_dlc() {
        for m in MESSAGES {
            for s in m.signals {
                let end = s.start as usize + s.len as usize;
                assert!(
                    end <= m.dlc * 8,
                    "{}.{} ends at bit {end}, DLC {}",
                    m.name,
                    s.name,
                    m.dlc
                );
            }
        }
    }

    #[test]
    fn no_two_signals_overlap() {
        // Signals overlap only if both are present in the same frame: plain
        // signals and the multiplexer are always present, muxed ones only
        // with their mux value.
        for m in MESSAGES {
            let mut used: Vec<(Option<u8>, u16, &str)> = Vec::new();
            for s in m.signals {
                for bit in s.start..s.start + s.len as u16 {
                    let group = match s.mux {
                        Mux::Muxed(v) => Some(v),
                        _ => None,
                    };
                    if let Some(other) = used.iter().find(|(g, b, _)| {
                        *b == bit && (g.is_none() || group.is_none() || *g == group)
                    }) {
                        panic!("{}: {} overlaps {} at bit {bit}", m.name, s.name, other.2);
                    }
                    used.push((group, bit, s.name));
                }
            }
        }
    }

    #[test]
    fn signal_names_are_unique_within_a_message() {
        for m in MESSAGES {
            let mut names: Vec<&str> = m.signals.iter().map(|s| s.name).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(
                names.len(),
                m.signals.len(),
                "{} has a duplicate signal name",
                m.name
            );
        }
    }

    #[test]
    fn decode_dispatches_by_id() {
        assert!(matches!(decode(0x400, &[0; 4]), Ok(AnyMessage::HvacCmd(_))));
        assert!(matches!(
            decode(0x706, &[6, 0, 0, 0, 0, 0, 0, 0]),
            Ok(AnyMessage::Heartbeat(_))
        ));
        assert_eq!(decode(0x123, &[0; 8]), Err(DecodeError::UnknownId(0x123)));
        assert!(matches!(
            decode(0x110, &[0; 3]),
            Err(DecodeError::TooShort { .. })
        ));
    }

    #[test]
    fn every_message_decodes_an_all_zero_frame_and_reencodes_it() {
        // Zero bytes are a valid frame for every message (mux 0 for the
        // multiplexed ones), and must encode back to the same bytes.
        for m in MESSAGES {
            let zeros = [0u8; 8];
            let decoded =
                decode(m.id, &zeros[..m.dlc]).unwrap_or_else(|e| panic!("{}: {e:?}", m.name));
            let frame = match decoded {
                AnyMessage::EngFast(x) => x.encode(),
                AnyMessage::EngSlow(x) => x.encode(),
                AnyMessage::Speed(x) => x.encode(),
                AnyMessage::Battery(x) => x.encode(),
                AnyMessage::CruiseStatus(x) => x.encode(),
                AnyMessage::OvhdSwitches(x) => x.encode(),
                AnyMessage::OvhdAnalog(x) => x.encode(),
                AnyMessage::CnslInputs(x) => x.encode(),
                AnyMessage::DispEvents(x) => x.encode(),
                AnyMessage::DispTrip(x) => x.encode(),
                AnyMessage::PwrStatus(x) => x.encode(),
                AnyMessage::PwrCurrents(x) => x.encode(),
                AnyMessage::HvacCmd(x) => x.encode(),
                AnyMessage::HvacStatus(x) => x.encode(),
                AnyMessage::ClusStatus(x) => x.encode(),
                AnyMessage::ClusAttitude(x) => x.encode(),
                AnyMessage::Heartbeat(_) => continue, // node id 0 isn't a node
            };
            assert_eq!(frame.id, m.id, "{}", m.name);
            assert_eq!(frame.len, m.dlc, "{}", m.name);
            assert_eq!(frame.bytes(), &zeros[..m.dlc], "{}", m.name);
        }
    }
}
