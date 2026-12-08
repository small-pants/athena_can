//! Messages sent by CNSL (console).

use crate::enums::SeatHeat;
use crate::{DecodeError, Frame, MessageDef, Period, Signal, ids};

// ---- 0x210 CNSL_INPUTS (50 ms and on change, DLC 5) ------------------------

pub mod cnsl_inputs {
    use super::*;

    pub const AT_ARM: Signal = Signal::flag("ATArm", 0).note("1 ARM");
    pub const REAR_LOCK: Signal = Signal::flag("RearLock", 1).note("Sensed. 1 LOCK");
    pub const BATTERY_KEY: Signal = Signal::flag("BatteryKey", 2).note("Sensed. 1 ON");
    pub const SEAT_HEAT_LEFT: Signal =
        Signal::uint("SeatHeatLeft", 4, 2).with_values(SeatHeat::VALUES);
    pub const SEAT_HEAT_RIGHT: Signal =
        Signal::uint("SeatHeatRight", 6, 2).with_values(SeatHeat::VALUES);
    pub const SET_COUNTER: Signal = Signal::uint("SetPressCounter", 8, 4).note("Event counter");
    pub const RES_COUNTER: Signal = Signal::uint("ResPressCounter", 12, 4).note("Event counter");
    pub const CNCL_COUNTER: Signal = Signal::uint("CnclPressCounter", 16, 4).note("Event counter");
    pub const LOCK_COUNTER: Signal =
        Signal::uint("DoorsLockPressCounter", 20, 4).note("Event counter");
    pub const UNLOCK_COUNTER: Signal =
        Signal::uint("DoorsUnlockPressCounter", 24, 4).note("Event counter");
    pub const SPEED_ADJUST: Signal = Signal::uint("SpeedAdjustTotal", 32, 8).note(
        "Wraps 255 -> 0. +1/-1 per slow detent, +5/-5 per fast (clockwise positive); ENG takes the \
         signed 8-bit wrapping difference from the last frame as the mph change",
    );

    pub const DEF: MessageDef = MessageDef {
        id: ids::CNSL_INPUTS,
        name: "CNSL_INPUTS",
        sender: "CNSL",
        period: Period::EveryAndOnChange(50),
        dlc: 5,
        signals: &[
            AT_ARM,
            REAR_LOCK,
            BATTERY_KEY,
            SEAT_HEAT_LEFT,
            SEAT_HEAT_RIGHT,
            SET_COUNTER,
            RES_COUNTER,
            CNCL_COUNTER,
            LOCK_COUNTER,
            UNLOCK_COUNTER,
            SPEED_ADJUST,
        ],
        comment: "Byte 0 bit 3 and byte 3 bits 4-7 reserved.",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CnslInputs {
    pub at_arm: bool,
    /// Sensed.
    pub rear_lock: bool,
    /// Sensed.
    pub battery_key: bool,
    pub seat_heat_left: SeatHeat,
    pub seat_heat_right: SeatHeat,
    /// 4-bit event counters.
    pub set_presses: u8,
    pub res_presses: u8,
    pub cncl_presses: u8,
    pub lock_presses: u8,
    pub unlock_presses: u8,
    /// Wrapping running total; see `events::WrappingTotal`.
    pub speed_adjust_total: u8,
}

impl CnslInputs {
    pub fn encode(&self) -> Frame {
        use cnsl_inputs::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        AT_ARM.put_flag(d, self.at_arm);
        REAR_LOCK.put_flag(d, self.rear_lock);
        BATTERY_KEY.put_flag(d, self.battery_key);
        SEAT_HEAT_LEFT.put_raw(d, self.seat_heat_left.raw());
        SEAT_HEAT_RIGHT.put_raw(d, self.seat_heat_right.raw());
        SET_COUNTER.put_raw(d, (self.set_presses & 0x0F) as u64);
        RES_COUNTER.put_raw(d, (self.res_presses & 0x0F) as u64);
        CNCL_COUNTER.put_raw(d, (self.cncl_presses & 0x0F) as u64);
        LOCK_COUNTER.put_raw(d, (self.lock_presses & 0x0F) as u64);
        UNLOCK_COUNTER.put_raw(d, (self.unlock_presses & 0x0F) as u64);
        SPEED_ADJUST.put_u(d, self.speed_adjust_total as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use cnsl_inputs::*;
        DEF.check_len(data)?;
        Ok(Self {
            at_arm: AT_ARM.get_flag(data),
            rear_lock: REAR_LOCK.get_flag(data),
            battery_key: BATTERY_KEY.get_flag(data),
            seat_heat_left: SeatHeat::from_raw(SEAT_HEAT_LEFT.get_u(data)),
            seat_heat_right: SeatHeat::from_raw(SEAT_HEAT_RIGHT.get_u(data)),
            set_presses: SET_COUNTER.get_u(data) as u8,
            res_presses: RES_COUNTER.get_u(data) as u8,
            cncl_presses: CNCL_COUNTER.get_u(data) as u8,
            lock_presses: LOCK_COUNTER.get_u(data) as u8,
            unlock_presses: UNLOCK_COUNTER.get_u(data) as u8,
            speed_adjust_total: SPEED_ADJUST.get_u(data) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cnsl_inputs_round_trip_and_bits() {
        let m = CnslInputs {
            at_arm: true,
            rear_lock: false,
            battery_key: true,
            seat_heat_left: SeatHeat::Hi,
            seat_heat_right: SeatHeat::Lo,
            set_presses: 1,
            res_presses: 2,
            cncl_presses: 3,
            lock_presses: 4,
            unlock_presses: 5,
            speed_adjust_total: 250,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x210, 5));
        assert_eq!(f.bytes(), &[0b0111_0101, 0x21, 0x43, 0x05, 250]);
        assert_eq!(CnslInputs::decode(f.bytes()), Ok(m));
    }
}
