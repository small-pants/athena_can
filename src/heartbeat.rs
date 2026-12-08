//! HEARTBEAT (0x700 + node id), sent by every node every 100 ms.

use crate::enums::{Node, PowerState, ResetReason};
use crate::{DecodeError, Frame, MessageDef, Period, Signal, ids};

pub const NODE_ID: Signal = Signal::uint("NodeId", 0, 8).note("Matches the ID's low byte");
pub const POWER_STATE: Signal = Signal::uint("PowerState", 8, 2)
    .with_values(PowerState::VALUES)
    .note("PWR's value is authoritative; other nodes send the state they are acting on");
pub const RESET_REASON: Signal =
    Signal::uint("ResetReason", 10, 4).with_values(ResetReason::VALUES);
pub const UPTIME: Signal = Signal::uint("Uptime", 16, 24)
    .scaled(1.0, 0.0, "s")
    .note("Since boot; saturates at 0xFFFFFF");
pub const FW_MAJOR: Signal = Signal::uint("FirmwareMajor", 40, 8);
pub const FW_MINOR: Signal = Signal::uint("FirmwareMinor", 48, 8);
pub const FAULT_COUNT: Signal = Signal::uint("ActiveFaultCount", 56, 8).note("Saturates at 255");

pub const SIGNALS: &[Signal] = &[
    NODE_ID,
    POWER_STATE,
    RESET_REASON,
    UPTIME,
    FW_MAJOR,
    FW_MINOR,
    FAULT_COUNT,
];

/// The HEARTBEAT definition for one node (each node has its own ID).
pub const fn def(node: Node) -> MessageDef {
    MessageDef {
        id: node.heartbeat_id(),
        name: match node {
            Node::Eng => "HEARTBEAT_ENG",
            Node::Pwr => "HEARTBEAT_PWR",
            Node::Ovhd => "HEARTBEAT_OVHD",
            Node::Cnsl => "HEARTBEAT_CNSL",
            Node::Disp => "HEARTBEAT_DISP",
            Node::Hvac => "HEARTBEAT_HVAC",
            Node::Clus => "HEARTBEAT_CLUS",
            Node::Unknown => "HEARTBEAT",
        },
        sender: node.name(),
        period: Period::Every(100),
        dlc: 8,
        signals: SIGNALS,
        comment: "Byte 1 bits 6-7 reserved.",
    }
}

/// True for 0x701-0x707.
pub fn is_heartbeat_id(id: u16) -> bool {
    Node::ALL.iter().any(|n| n.heartbeat_id() == id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heartbeat {
    pub node: Node,
    pub power_state: PowerState,
    pub reset_reason: ResetReason,
    /// Seconds since boot; saturates at 0xFFFFFF when sent.
    pub uptime_s: u32,
    pub fw_major: u8,
    pub fw_minor: u8,
    /// Saturates at 255.
    pub fault_count: u8,
}

impl Heartbeat {
    pub fn encode(&self) -> Frame {
        let mut f = Frame::new(ids::HEARTBEAT_BASE + self.node.raw() as u16, 8);
        let d = &mut f.data;
        NODE_ID.put_u(d, self.node.raw());
        POWER_STATE.put_raw(d, self.power_state.raw());
        RESET_REASON.put_raw(d, self.reset_reason.raw());
        UPTIME.put_u(d, self.uptime_s as u64);
        FW_MAJOR.put_u(d, self.fw_major as u64);
        FW_MINOR.put_u(d, self.fw_minor as u64);
        FAULT_COUNT.put_u(d, self.fault_count as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        def(Node::Hvac).check_len(data)?;
        Ok(Self {
            node: Node::from_raw(NODE_ID.get_u(data)),
            power_state: PowerState::from_raw(POWER_STATE.get_u(data)),
            reset_reason: ResetReason::from_raw(RESET_REASON.get_u(data)),
            uptime_s: UPTIME.get_u(data) as u32,
            fw_major: FW_MAJOR.get_u(data) as u8,
            fw_minor: FW_MINOR.get_u(data) as u8,
            fault_count: FAULT_COUNT.get_u(data) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heartbeat_round_trip_and_bits() {
        let m = Heartbeat {
            node: Node::Hvac,
            power_state: PowerState::Ignition,
            reset_reason: ResetReason::Panic,
            uptime_s: 0x01_2345,
            fw_major: 1,
            fw_minor: 20,
            fault_count: 3,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x706, 8));
        assert_eq!(f.bytes(), &[6, 1 | (3 << 2), 0x45, 0x23, 0x01, 1, 20, 3]);
        assert_eq!(Heartbeat::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn heartbeat_uptime_saturates() {
        let m = Heartbeat {
            node: Node::Clus,
            power_state: PowerState::Cranking,
            reset_reason: ResetReason::Unknown,
            uptime_s: u32::MAX,
            fw_major: 0,
            fw_minor: 0,
            fault_count: 255,
        };
        let f = m.encode();
        assert_eq!(f.id, 0x707);
        assert_eq!(f.bytes(), &[7, 3 | (15 << 2), 0xFF, 0xFF, 0xFF, 0, 0, 255]);
    }

    #[test]
    fn heartbeat_ids_cover_every_node() {
        for node in Node::ALL {
            assert!(is_heartbeat_id(node.heartbeat_id()));
            assert_eq!(def(node).id, 0x700 + node.id() as u16);
        }
        assert!(!is_heartbeat_id(0x700));
        assert!(!is_heartbeat_id(0x708));
    }
}
