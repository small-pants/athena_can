//! Messages sent by DISP (status display).

use crate::{DecodeError, Frame, MessageDef, Mux, Period, Signal, ids};

// ---- 0x220 DISP_EVENTS (on change, DLC 7) ----------------------------------

pub mod disp_events {
    use super::*;

    pub const TRIP_RESET_COUNTER: Signal =
        Signal::uint("TripAResetCounter", 0, 4).note("Event counter");
    pub const ODO_SET_COUNTER: Signal =
        Signal::uint("OdometerOffsetSetCounter", 4, 4).note("Event counter");
    pub const FUEL_CAL_COUNTER: Signal = Signal::uint("FuelCalStepCounter", 8, 4)
        .note("Event counter; one step per recorded calibration point");
    pub const ODO_OFFSET: Signal = Signal::uint("OdometerOffset", 16, 32)
        .scaled(1.0, 0.0, "m")
        .note("The offset now stored");
    pub const CAL_INDEX: Signal = Signal::uint("CalibrationPointIndex", 48, 8)
        .note("0 = empty tank, 1-15 = steps recorded so far");

    pub const DEF: MessageDef = MessageDef {
        id: ids::DISP_EVENTS,
        name: "DISP_EVENTS",
        sender: "DISP",
        period: Period::OnChange,
        dlc: 7,
        signals: &[
            TRIP_RESET_COUNTER,
            ODO_SET_COUNTER,
            FUEL_CAL_COUNTER,
            ODO_OFFSET,
            CAL_INDEX,
        ],
        comment: "Byte 1 bits 4-7 reserved. Sent three times 20 ms apart on each change so a single \
                  lost frame doesn't drop an event (the counters make repeats harmless).",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispEvents {
    /// 4-bit event counters.
    pub trip_a_resets: u8,
    pub odometer_offset_sets: u8,
    pub fuel_cal_steps: u8,
    /// Metres.
    pub odometer_offset_m: u32,
    /// 0 = empty tank, 1-15 = steps recorded so far.
    pub calibration_point: u8,
}

impl DispEvents {
    pub fn encode(&self) -> Frame {
        use disp_events::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        TRIP_RESET_COUNTER.put_raw(d, (self.trip_a_resets & 0x0F) as u64);
        ODO_SET_COUNTER.put_raw(d, (self.odometer_offset_sets & 0x0F) as u64);
        FUEL_CAL_COUNTER.put_raw(d, (self.fuel_cal_steps & 0x0F) as u64);
        ODO_OFFSET.put_u(d, self.odometer_offset_m as u64);
        CAL_INDEX.put_u(d, self.calibration_point as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use disp_events::*;
        DEF.check_len(data)?;
        Ok(Self {
            trip_a_resets: TRIP_RESET_COUNTER.get_u(data) as u8,
            odometer_offset_sets: ODO_SET_COUNTER.get_u(data) as u8,
            fuel_cal_steps: FUEL_CAL_COUNTER.get_u(data) as u8,
            odometer_offset_m: ODO_OFFSET.get_u(data) as u32,
            calibration_point: CAL_INDEX.get_u(data) as u8,
        })
    }
}

// ---- 0x221 DISP_TRIP (1 s, DLC 8, multiplexed) -----------------------------

pub mod disp_trip {
    use super::*;

    pub const MUX: Signal = Signal::uint("Mux", 0, 8).muxed(Mux::Multiplexor);
    pub const TRIP_A_DISTANCE: Signal = Signal::uint("TripADistance", 8, 32)
        .scaled(1.0, 0.0, "m")
        .muxed(Mux::Muxed(0));
    pub const TRIP_A_ELAPSED: Signal = Signal::uint("TripAElapsed", 40, 24)
        .scaled(1.0, 0.0, "s")
        .muxed(Mux::Muxed(0));
    pub const ODOMETER: Signal = Signal::uint("Odometer", 8, 32)
        .scaled(1.0, 0.0, "m")
        .muxed(Mux::Muxed(1));
    pub const TANK_AVERAGE: Signal = Signal::uint("TankAverage", 40, 16)
        .scaled(0.01, 0.0, "L/100km")
        .with_invalid()
        .muxed(Mux::Muxed(1));
    pub const RANGE: Signal = Signal::uint("Range", 8, 16)
        .scaled(0.1, 0.0, "km")
        .with_invalid()
        .muxed(Mux::Muxed(2));

    pub const DEF: MessageDef = MessageDef {
        id: ids::DISP_TRIP,
        name: "DISP_TRIP",
        sender: "DISP",
        period: Period::Every(1000),
        dlc: 8,
        signals: &[
            MUX,
            TRIP_A_DISTANCE,
            TRIP_A_ELAPSED,
            ODOMETER,
            TANK_AVERAGE,
            RANGE,
        ],
        comment: "Byte 0 is the multiplexer; each second DISP sends mux 0, 1 and 2 back to back. \
                  Unused bytes reserved. Displays convert to miles, mpg and gallons.",
    };
}

/// One DISP_TRIP frame. DISP sends all three each second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispTrip {
    /// Mux 0.
    TripA { distance_m: u32, elapsed_s: u32 },
    /// Mux 1. Tank average in 0.01 L/100 km.
    Odometer {
        odometer_m: u32,
        tank_average_cl100km: Option<u16>,
    },
    /// Mux 2. Range in 0.1 km.
    Range { range_dkm: Option<u16> },
}

impl DispTrip {
    pub fn encode(&self) -> Frame {
        use disp_trip::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        match *self {
            Self::TripA {
                distance_m,
                elapsed_s,
            } => {
                MUX.put_u(d, 0);
                TRIP_A_DISTANCE.put_u(d, distance_m as u64);
                TRIP_A_ELAPSED.put_u(d, elapsed_s as u64);
            }
            Self::Odometer {
                odometer_m,
                tank_average_cl100km,
            } => {
                MUX.put_u(d, 1);
                ODOMETER.put_u(d, odometer_m as u64);
                TANK_AVERAGE.put_opt_u(d, tank_average_cl100km.map(u64::from));
            }
            Self::Range { range_dkm } => {
                MUX.put_u(d, 2);
                RANGE.put_opt_u(d, range_dkm.map(u64::from));
            }
        }
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use disp_trip::*;
        DEF.check_len(data)?;
        match MUX.get_u(data) as u8 {
            0 => Ok(Self::TripA {
                distance_m: TRIP_A_DISTANCE.get_u(data) as u32,
                elapsed_s: TRIP_A_ELAPSED.get_u(data) as u32,
            }),
            1 => Ok(Self::Odometer {
                odometer_m: ODOMETER.get_u(data) as u32,
                tank_average_cl100km: TANK_AVERAGE.get_opt_u(data).map(|v| v as u16),
            }),
            2 => Ok(Self::Range {
                range_dkm: RANGE.get_opt_u(data).map(|v| v as u16),
            }),
            m => Err(DecodeError::BadMux(m)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disp_events_round_trip_and_bits() {
        let m = DispEvents {
            trip_a_resets: 7,
            odometer_offset_sets: 1,
            fuel_cal_steps: 12,
            odometer_offset_m: 312_345_678,
            calibration_point: 4,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x220, 7));
        let [o0, o1, o2, o3] = 312_345_678u32.to_le_bytes();
        assert_eq!(f.bytes(), &[0x17, 0x0C, o0, o1, o2, o3, 4]);
        assert_eq!(DispEvents::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn disp_trip_each_mux() {
        let cases = [
            (
                DispTrip::TripA {
                    distance_m: 123_456,
                    elapsed_s: 0x01_0203,
                },
                [0, 0x40, 0xE2, 0x01, 0, 0x03, 0x02, 0x01],
            ),
            (
                DispTrip::Odometer {
                    odometer_m: 1,
                    tank_average_cl100km: Some(980),
                },
                [1, 1, 0, 0, 0, 0xD4, 0x03, 0],
            ),
            (
                DispTrip::Odometer {
                    odometer_m: 0,
                    tank_average_cl100km: None,
                },
                [1, 0, 0, 0, 0, 0xFF, 0xFF, 0],
            ),
            (
                DispTrip::Range {
                    range_dkm: Some(5432),
                },
                [2, 0x38, 0x15, 0, 0, 0, 0, 0],
            ),
            (
                DispTrip::Range { range_dkm: None },
                [2, 0xFF, 0xFF, 0, 0, 0, 0, 0],
            ),
        ];
        for (m, bytes) in cases {
            let f = m.encode();
            assert_eq!((f.id, f.len), (0x221, 8));
            assert_eq!(f.bytes(), &bytes, "{m:?}");
            assert_eq!(DispTrip::decode(f.bytes()), Ok(m));
        }
    }

    #[test]
    fn disp_trip_rejects_unknown_mux() {
        assert_eq!(
            DispTrip::decode(&[3, 0, 0, 0, 0, 0, 0, 0]),
            Err(DecodeError::BadMux(3))
        );
    }
}
