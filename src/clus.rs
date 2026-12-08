//! Messages sent by CLUS (instrument cluster). IDs 0x500-0x5FF belong to CLUS.

use crate::enums::RendererHealth;
use crate::{DecodeError, Frame, MessageDef, Period, Signal, ids};

// ---- 0x500 CLUS_STATUS (200 ms, DLC 3) -------------------------------------

pub mod clus_status {
    use super::*;

    pub const SHUTDOWN_REQUESTED: Signal =
        Signal::flag("ShutdownRequested", 0).note("CLUS has started its shutdown");
    pub const SHUTDOWN_DONE: Signal =
        Signal::flag("ShutdownDone", 1).note("Safe for PWR to cut channel 27");
    pub const NIGHT_PALETTE: Signal = Signal::flag("NightPaletteActive", 2);
    pub const RENDERER_HEALTH: Signal =
        Signal::uint("RendererHealth", 8, 8).with_values(RendererHealth::VALUES);
    pub const FRAME_RATE: Signal = Signal::uint("FrameRate", 16, 8)
        .scaled(1.0, 0.0, "fps")
        .note("Over the last second");

    pub const DEF: MessageDef = MessageDef {
        id: ids::CLUS_STATUS,
        name: "CLUS_STATUS",
        sender: "CLUS",
        period: Period::Every(200),
        dlc: 3,
        signals: &[
            SHUTDOWN_REQUESTED,
            SHUTDOWN_DONE,
            NIGHT_PALETTE,
            RENDERER_HEALTH,
            FRAME_RATE,
        ],
        comment: "Byte 0 bits 3-7 reserved.",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClusStatus {
    pub shutdown_requested: bool,
    pub shutdown_done: bool,
    pub night_palette: bool,
    pub renderer_health: RendererHealth,
    pub frame_rate_fps: u8,
}

impl ClusStatus {
    pub fn encode(&self) -> Frame {
        use clus_status::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        SHUTDOWN_REQUESTED.put_flag(d, self.shutdown_requested);
        SHUTDOWN_DONE.put_flag(d, self.shutdown_done);
        NIGHT_PALETTE.put_flag(d, self.night_palette);
        RENDERER_HEALTH.put_u(d, self.renderer_health.raw());
        FRAME_RATE.put_u(d, self.frame_rate_fps as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use clus_status::*;
        DEF.check_len(data)?;
        Ok(Self {
            shutdown_requested: SHUTDOWN_REQUESTED.get_flag(data),
            shutdown_done: SHUTDOWN_DONE.get_flag(data),
            night_palette: NIGHT_PALETTE.get_flag(data),
            renderer_health: RendererHealth::from_raw(RENDERER_HEALTH.get_u(data)),
            frame_rate_fps: FRAME_RATE.get_u(data) as u8,
        })
    }
}

// ---- 0x501 CLUS_ATTITUDE (50 ms, DLC 6) ------------------------------------

pub mod clus_attitude {
    use super::*;

    pub const ROAD_GRADE: Signal = Signal::int("RoadGrade", 0, 16)
        .scaled(0.01, 0.0, "%")
        .with_invalid()
        .note("Positive = uphill");
    pub const BODY_ROLL: Signal = Signal::int("BodyRoll", 16, 16)
        .scaled(0.01, 0.0, "deg")
        .with_invalid()
        .note("Positive = right side down");
    pub const HEADING: Signal = Signal::uint("Heading", 32, 16)
        .scaled(0.01, 0.0, "deg")
        .with_invalid()
        .note("0-35999, magnetic, 0 = north");

    pub const DEF: MessageDef = MessageDef {
        id: ids::CLUS_ATTITUDE,
        name: "CLUS_ATTITUDE",
        sender: "CLUS",
        period: Period::Every(50),
        dlc: 6,
        signals: &[ROAD_GRADE, BODY_ROLL, HEADING],
        comment: "",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClusAttitude {
    /// 0.01 %, positive = uphill.
    pub road_grade_cpct: Option<i16>,
    /// 0.01 °, positive = right side down.
    pub body_roll_cdeg: Option<i16>,
    /// 0.01 °, 0-35999, magnetic, 0 = north.
    pub heading_cdeg: Option<u16>,
}

impl ClusAttitude {
    pub fn encode(&self) -> Frame {
        use clus_attitude::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        ROAD_GRADE.put_opt_i(d, self.road_grade_cpct.map(i64::from));
        BODY_ROLL.put_opt_i(d, self.body_roll_cdeg.map(i64::from));
        HEADING.put_opt_u(d, self.heading_cdeg.map(u64::from));
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use clus_attitude::*;
        DEF.check_len(data)?;
        Ok(Self {
            road_grade_cpct: ROAD_GRADE.get_opt_i(data).map(|v| v as i16),
            body_roll_cdeg: BODY_ROLL.get_opt_i(data).map(|v| v as i16),
            heading_cdeg: HEADING.get_opt_u(data).map(|v| v as u16),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clus_status_round_trip_and_bits() {
        let m = ClusStatus {
            shutdown_requested: true,
            shutdown_done: false,
            night_palette: true,
            renderer_health: RendererHealth::Degraded,
            frame_rate_fps: 58,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x500, 3));
        assert_eq!(f.bytes(), &[0b101, 2, 58]);
        assert_eq!(ClusStatus::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn clus_attitude_round_trip_and_bits() {
        let m = ClusAttitude {
            road_grade_cpct: Some(-350),
            body_roll_cdeg: Some(125),
            heading_cdeg: Some(27_000),
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x501, 6));
        let [g0, g1] = (-350i16).to_le_bytes();
        assert_eq!(f.bytes(), &[g0, g1, 125, 0, 0x78, 0x69]);
        assert_eq!(ClusAttitude::decode(f.bytes()), Ok(m));

        let m = ClusAttitude {
            road_grade_cpct: None,
            body_roll_cdeg: None,
            heading_cdeg: None,
        };
        assert_eq!(m.encode().bytes(), &[0xFF, 0x7F, 0xFF, 0x7F, 0xFF, 0xFF]);
    }
}
