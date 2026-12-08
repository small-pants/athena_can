//! Messages sent by ENG (engine and sensors).

use crate::enums::{CruiseFault, CruiseState, ShuntLink};
use crate::{DecodeError, Frame, MessageDef, Period, Signal, ids};

/// Raw offset of the 12-bit temperature fields: −50.0 °C in tenths.
const TEMP_OFFSET_DC: i64 = -500;

// ---- 0x100 ENG_FAST (50 ms, DLC 8) -----------------------------------------

pub mod eng_fast {
    use super::*;

    pub const BOOST: Signal = Signal::int("Boost", 0, 16)
        .scaled(0.1, 0.0, "kPa")
        .with_invalid()
        .note("Gauge pressure; negative = vacuum");
    pub const INTAKE_AIR_TEMP: Signal = Signal::uint("IntakeAirTemp", 16, 12)
        .scaled(0.1, -50.0, "degC")
        .with_invalid();
    pub const COOLANT_TEMP: Signal = Signal::uint("CoolantTemp", 28, 12)
        .scaled(0.1, -50.0, "degC")
        .with_invalid();
    pub const EGT: Signal = Signal::uint("EGT", 40, 11)
        .scaled(1.0, 0.0, "degC")
        .with_invalid();
    pub const ENGINE_SPEED: Signal = Signal::uint("EngineSpeed", 51, 13)
        .scaled(1.0, 0.0, "rpm")
        .with_invalid();

    pub const DEF: MessageDef = MessageDef {
        id: ids::ENG_FAST,
        name: "ENG_FAST",
        sender: "ENG",
        period: Period::Every(50),
        dlc: 8,
        signals: &[BOOST, INTAKE_AIR_TEMP, COOLANT_TEMP, EGT, ENGINE_SPEED],
        comment: "",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngFast {
    /// Gauge pressure, 0.1 kPa; negative = vacuum.
    pub boost_dkpa: Option<i16>,
    /// 0.1 °C.
    pub intake_air_temp_dc: Option<i16>,
    /// 0.1 °C.
    pub coolant_temp_dc: Option<i16>,
    /// 1 °C.
    pub egt_c: Option<u16>,
    pub engine_rpm: Option<u16>,
}

impl EngFast {
    pub fn encode(&self) -> Frame {
        use eng_fast::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        BOOST.put_opt_i(d, self.boost_dkpa.map(i64::from));
        INTAKE_AIR_TEMP.put_opt_offset(d, self.intake_air_temp_dc.map(i64::from), TEMP_OFFSET_DC);
        COOLANT_TEMP.put_opt_offset(d, self.coolant_temp_dc.map(i64::from), TEMP_OFFSET_DC);
        EGT.put_opt_u(d, self.egt_c.map(u64::from));
        ENGINE_SPEED.put_opt_u(d, self.engine_rpm.map(u64::from));
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use eng_fast::*;
        DEF.check_len(data)?;
        Ok(Self {
            boost_dkpa: BOOST.get_opt_i(data).map(|v| v as i16),
            intake_air_temp_dc: INTAKE_AIR_TEMP
                .get_opt_offset(data, TEMP_OFFSET_DC)
                .map(|v| v as i16),
            coolant_temp_dc: COOLANT_TEMP
                .get_opt_offset(data, TEMP_OFFSET_DC)
                .map(|v| v as i16),
            egt_c: EGT.get_opt_u(data).map(|v| v as u16),
            engine_rpm: ENGINE_SPEED.get_opt_u(data).map(|v| v as u16),
        })
    }
}

// ---- 0x101 ENG_SLOW (200 ms, DLC 8) ----------------------------------------

pub mod eng_slow {
    use super::*;

    pub const IC_WATER_TEMP: Signal = Signal::uint("IntercoolerWaterTemp", 0, 12)
        .scaled(0.1, -50.0, "degC")
        .with_invalid();
    pub const OUTSIDE_AIR_TEMP: Signal = Signal::uint("OutsideAirTemp", 12, 12)
        .scaled(0.1, -50.0, "degC")
        .with_invalid();
    pub const FUEL_LEVEL: Signal = Signal::uint("FuelLevel", 24, 10)
        .scaled(0.1, 0.0, "%")
        .with_invalid()
        .note("0-1000. Calibrated percentage; the 60 s average applies on DISP");
    pub const FUEL_SENDER_RAW: Signal = Signal::uint("FuelSenderRaw", 34, 12)
        .scaled(1.0, 0.0, "counts")
        .with_invalid()
        .note("ADC counts 0-4094; DISP applies the calibration table");
    pub const AUX_FUEL_LOW_PRESSURE: Signal =
        Signal::flag("AuxFuelLowPressure", 46).note("1 = pressure switch reads low");
    pub const FAULT_BOOST: Signal = Signal::flag("FaultBoostSensor", 47);
    pub const FAULT_INTAKE_AIR_TEMP: Signal = Signal::flag("FaultIntakeAirTemp", 48);
    pub const FAULT_EGT: Signal = Signal::flag("FaultEGT", 49).note("Thermocouple open or shorted");
    pub const FAULT_COOLANT_TEMP: Signal = Signal::flag("FaultCoolantTemp", 50);
    pub const FAULT_IC_WATER_TEMP: Signal = Signal::flag("FaultIntercoolerWaterTemp", 51);
    pub const FAULT_OUTSIDE_AIR_TEMP: Signal = Signal::flag("FaultOutsideAirTemp", 52);
    pub const FAULT_FUEL_SENDER: Signal = Signal::flag("FaultFuelSender", 53).note("Out of range");
    pub const FAULT_VEHICLE_SPEED: Signal = Signal::flag("FaultVehicleSpeed", 54);
    pub const FAULT_ENGINE_SPEED: Signal = Signal::flag("FaultEngineSpeed", 55);

    pub const DEF: MessageDef = MessageDef {
        id: ids::ENG_SLOW,
        name: "ENG_SLOW",
        sender: "ENG",
        period: Period::Every(200),
        dlc: 8,
        signals: &[
            IC_WATER_TEMP,
            OUTSIDE_AIR_TEMP,
            FUEL_LEVEL,
            FUEL_SENDER_RAW,
            AUX_FUEL_LOW_PRESSURE,
            FAULT_BOOST,
            FAULT_INTAKE_AIR_TEMP,
            FAULT_EGT,
            FAULT_COOLANT_TEMP,
            FAULT_IC_WATER_TEMP,
            FAULT_OUTSIDE_AIR_TEMP,
            FAULT_FUEL_SENDER,
            FAULT_VEHICLE_SPEED,
            FAULT_ENGINE_SPEED,
        ],
        comment: "Bits 56-63 reserved.",
    };
}

/// Per-sensor fault flags in ENG_SLOW.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngFaults {
    pub boost_sensor: bool,
    pub intake_air_temp: bool,
    pub egt: bool,
    pub coolant_temp: bool,
    pub intercooler_water_temp: bool,
    pub outside_air_temp: bool,
    pub fuel_sender: bool,
    pub vehicle_speed: bool,
    pub engine_speed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngSlow {
    /// 0.1 °C.
    pub intercooler_water_temp_dc: Option<i16>,
    /// 0.1 °C.
    pub outside_air_temp_dc: Option<i16>,
    /// 0.1 %, 0-1000.
    pub fuel_level_dpct: Option<u16>,
    /// ADC counts, 0-4094.
    pub fuel_sender_raw: Option<u16>,
    pub aux_fuel_low_pressure: bool,
    pub faults: EngFaults,
}

impl EngSlow {
    pub fn encode(&self) -> Frame {
        use eng_slow::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        IC_WATER_TEMP.put_opt_offset(
            d,
            self.intercooler_water_temp_dc.map(i64::from),
            TEMP_OFFSET_DC,
        );
        OUTSIDE_AIR_TEMP.put_opt_offset(d, self.outside_air_temp_dc.map(i64::from), TEMP_OFFSET_DC);
        FUEL_LEVEL.put_opt_u(d, self.fuel_level_dpct.map(u64::from));
        FUEL_SENDER_RAW.put_opt_u(d, self.fuel_sender_raw.map(u64::from));
        AUX_FUEL_LOW_PRESSURE.put_flag(d, self.aux_fuel_low_pressure);
        let x = &self.faults;
        FAULT_BOOST.put_flag(d, x.boost_sensor);
        FAULT_INTAKE_AIR_TEMP.put_flag(d, x.intake_air_temp);
        FAULT_EGT.put_flag(d, x.egt);
        FAULT_COOLANT_TEMP.put_flag(d, x.coolant_temp);
        FAULT_IC_WATER_TEMP.put_flag(d, x.intercooler_water_temp);
        FAULT_OUTSIDE_AIR_TEMP.put_flag(d, x.outside_air_temp);
        FAULT_FUEL_SENDER.put_flag(d, x.fuel_sender);
        FAULT_VEHICLE_SPEED.put_flag(d, x.vehicle_speed);
        FAULT_ENGINE_SPEED.put_flag(d, x.engine_speed);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use eng_slow::*;
        DEF.check_len(data)?;
        Ok(Self {
            intercooler_water_temp_dc: IC_WATER_TEMP
                .get_opt_offset(data, TEMP_OFFSET_DC)
                .map(|v| v as i16),
            outside_air_temp_dc: OUTSIDE_AIR_TEMP
                .get_opt_offset(data, TEMP_OFFSET_DC)
                .map(|v| v as i16),
            fuel_level_dpct: FUEL_LEVEL.get_opt_u(data).map(|v| v as u16),
            fuel_sender_raw: FUEL_SENDER_RAW.get_opt_u(data).map(|v| v as u16),
            aux_fuel_low_pressure: AUX_FUEL_LOW_PRESSURE.get_flag(data),
            faults: EngFaults {
                boost_sensor: FAULT_BOOST.get_flag(data),
                intake_air_temp: FAULT_INTAKE_AIR_TEMP.get_flag(data),
                egt: FAULT_EGT.get_flag(data),
                coolant_temp: FAULT_COOLANT_TEMP.get_flag(data),
                intercooler_water_temp: FAULT_IC_WATER_TEMP.get_flag(data),
                outside_air_temp: FAULT_OUTSIDE_AIR_TEMP.get_flag(data),
                fuel_sender: FAULT_FUEL_SENDER.get_flag(data),
                vehicle_speed: FAULT_VEHICLE_SPEED.get_flag(data),
                engine_speed: FAULT_ENGINE_SPEED.get_flag(data),
            },
        })
    }
}

// ---- 0x102 SPEED (20 ms, DLC 6) --------------------------------------------

pub mod speed {
    use super::*;

    pub const VEHICLE_SPEED: Signal = Signal::uint("VehicleSpeed", 0, 16)
        .scaled(0.01, 0.0, "km/h")
        .with_invalid()
        .note("0-655.34 km/h");
    pub const PULSE_TOTAL: Signal = Signal::uint("SpeedPulseTotal", 16, 32)
        .scaled(1.0, 0.0, "pulses")
        .note("Counts since ENG boot, wraps at 2^32; consumers use the wrapping difference between frames");

    pub const DEF: MessageDef = MessageDef {
        id: ids::SPEED,
        name: "SPEED",
        sender: "ENG",
        period: Period::Every(20),
        dlc: 6,
        signals: &[VEHICLE_SPEED, PULSE_TOTAL],
        comment: "",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speed {
    /// 0.01 km/h.
    pub vehicle_speed_ckmh: Option<u16>,
    /// Pulses since ENG boot, wrapping.
    pub pulse_total: u32,
}

impl Speed {
    pub fn encode(&self) -> Frame {
        use speed::*;
        let mut f = DEF.frame();
        VEHICLE_SPEED.put_opt_u(&mut f.data, self.vehicle_speed_ckmh.map(u64::from));
        PULSE_TOTAL.put_u(&mut f.data, self.pulse_total as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use speed::*;
        DEF.check_len(data)?;
        Ok(Self {
            vehicle_speed_ckmh: VEHICLE_SPEED.get_opt_u(data).map(|v| v as u16),
            pulse_total: PULSE_TOTAL.get_u(data) as u32,
        })
    }
}

// ---- 0x110 BATTERY (100 ms, DLC 7) -----------------------------------------

pub mod battery {
    use super::*;

    pub const VOLTAGE: Signal = Signal::uint("BatteryVoltage", 0, 16)
        .scaled(0.001, 0.0, "V")
        .with_invalid();
    pub const CURRENT: Signal = Signal::int("BatteryCurrent", 16, 16)
        .scaled(0.1, 0.0, "A")
        .with_invalid()
        .note("Positive = charging");
    pub const STATE_OF_CHARGE: Signal = Signal::uint("StateOfCharge", 32, 16)
        .scaled(0.1, 0.0, "%")
        .with_invalid()
        .note("0-1000");
    pub const SHUNT_LINK: Signal =
        Signal::uint("ShuntLinkStatus", 48, 8).with_values(ShuntLink::VALUES);

    pub const DEF: MessageDef = MessageDef {
        id: ids::BATTERY,
        name: "BATTERY",
        sender: "ENG",
        period: Period::Every(100),
        dlc: 7,
        signals: &[VOLTAGE, CURRENT, STATE_OF_CHARGE, SHUNT_LINK],
        comment: "",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    /// mV.
    pub voltage_mv: Option<u16>,
    /// 0.1 A, positive = charging.
    pub current_da: Option<i16>,
    /// 0.1 %, 0-1000.
    pub state_of_charge_dpct: Option<u16>,
    pub shunt_link: ShuntLink,
}

impl Battery {
    pub fn encode(&self) -> Frame {
        use battery::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        VOLTAGE.put_opt_u(d, self.voltage_mv.map(u64::from));
        CURRENT.put_opt_i(d, self.current_da.map(i64::from));
        STATE_OF_CHARGE.put_opt_u(d, self.state_of_charge_dpct.map(u64::from));
        SHUNT_LINK.put_u(d, self.shunt_link.raw());
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use battery::*;
        DEF.check_len(data)?;
        Ok(Self {
            voltage_mv: VOLTAGE.get_opt_u(data).map(|v| v as u16),
            current_da: CURRENT.get_opt_i(data).map(|v| v as i16),
            state_of_charge_dpct: STATE_OF_CHARGE.get_opt_u(data).map(|v| v as u16),
            shunt_link: ShuntLink::from_raw(SHUNT_LINK.get_u(data)),
        })
    }
}

// ---- 0x120 CRUISE_STATUS (100 ms and on change, DLC 4) ---------------------

pub mod cruise_status {
    use super::*;

    pub const STATE: Signal = Signal::uint("CruiseState", 0, 8).with_values(CruiseState::VALUES);
    pub const SET_SPEED: Signal = Signal::uint("SetSpeed", 8, 8)
        .scaled(1.0, 0.0, "mph")
        .note("0 = none stored; shown on SPD");
    pub const RESUMABLE: Signal =
        Signal::flag("ResumableSpeedStored", 16).note("Drives the RES lamp");
    pub const CANCEL_COUNTER: Signal = Signal::uint("CancelCounter", 20, 4).note(
        "Event counter: +1 on every cancel, including brake; CNSL flashes CNCL once per step",
    );
    pub const FAULT_CODE: Signal = Signal::uint("FaultCode", 24, 8)
        .with_values(CruiseFault::VALUES)
        .note("Holds the last fault until ARM is cycled");

    pub const DEF: MessageDef = MessageDef {
        id: ids::CRUISE_STATUS,
        name: "CRUISE_STATUS",
        sender: "ENG",
        period: Period::EveryAndOnChange(100),
        dlc: 4,
        signals: &[STATE, SET_SPEED, RESUMABLE, CANCEL_COUNTER, FAULT_CODE],
        comment: "",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CruiseStatus {
    pub state: CruiseState,
    /// Whole mph; 0 = none stored.
    pub set_speed_mph: u8,
    pub resumable: bool,
    /// 4-bit event counter.
    pub cancel_counter: u8,
    pub fault: CruiseFault,
}

impl CruiseStatus {
    pub fn encode(&self) -> Frame {
        use cruise_status::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        STATE.put_u(d, self.state.raw());
        SET_SPEED.put_u(d, self.set_speed_mph as u64);
        RESUMABLE.put_flag(d, self.resumable);
        CANCEL_COUNTER.put_raw(d, (self.cancel_counter & 0x0F) as u64);
        FAULT_CODE.put_u(d, self.fault.raw());
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use cruise_status::*;
        DEF.check_len(data)?;
        Ok(Self {
            state: CruiseState::from_raw(STATE.get_u(data)),
            set_speed_mph: SET_SPEED.get_u(data) as u8,
            resumable: RESUMABLE.get_flag(data),
            cancel_counter: CANCEL_COUNTER.get_u(data) as u8,
            fault: CruiseFault::from_raw(FAULT_CODE.get_u(data)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::assert_only;

    #[test]
    fn eng_fast_round_trip_and_bits() {
        let m = EngFast {
            boost_dkpa: Some(-123),
            intake_air_temp_dc: Some(355), // 35.5 °C -> raw 855
            coolant_temp_dc: Some(-500),   // -50.0 °C -> raw 0
            egt_c: Some(650),
            engine_rpm: Some(4200),
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x100, 8));
        assert_only(
            f.bytes(),
            &[
                (0, 16, (-123i16) as u16 as u64),
                (16, 12, 855),
                (28, 12, 0),
                (40, 11, 650),
                (51, 13, 4200),
            ],
        );
        assert_eq!(EngFast::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn eng_fast_invalid_fields() {
        let m = EngFast {
            boost_dkpa: None,
            intake_air_temp_dc: None,
            coolant_temp_dc: None,
            egt_c: None,
            engine_rpm: None,
        };
        let f = m.encode();
        assert_only(
            f.bytes(),
            &[
                (0, 16, 0x7FFF),
                (16, 12, 0xFFF),
                (28, 12, 0xFFF),
                (40, 11, 0x7FF),
                (51, 13, 0x1FFF),
            ],
        );
        assert_eq!(EngFast::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn eng_fast_temperature_range_ends() {
        // Top of range is 359.4 °C (raw 0xFFE); anything above saturates there.
        let m = EngFast {
            coolant_temp_dc: Some(5000),
            ..EngFast::decode(&[0; 8]).unwrap()
        };
        assert_eq!(
            EngFast::decode(m.encode().bytes()).unwrap().coolant_temp_dc,
            Some(3594)
        );
        // Below -50 °C saturates at -50 °C.
        let m = EngFast {
            coolant_temp_dc: Some(-900),
            ..m
        };
        assert_eq!(
            EngFast::decode(m.encode().bytes()).unwrap().coolant_temp_dc,
            Some(-500)
        );
    }

    #[test]
    fn eng_slow_round_trip_and_bits() {
        let m = EngSlow {
            intercooler_water_temp_dc: Some(250),
            outside_air_temp_dc: Some(-120),
            fuel_level_dpct: Some(625),
            fuel_sender_raw: Some(2048),
            aux_fuel_low_pressure: true,
            faults: EngFaults {
                egt: true,
                engine_speed: true,
                ..EngFaults::default()
            },
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x101, 8));
        assert_only(
            f.bytes(),
            &[
                (0, 12, 750),
                (12, 12, 380),
                (24, 10, 625),
                (34, 12, 2048),
                (46, 1, 1),
                (49, 1, 1),
                (55, 1, 1),
            ],
        );
        assert_eq!(EngSlow::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn eng_slow_each_fault_bit() {
        let base = EngSlow::decode(&[0; 8]).unwrap();
        let cases: [(fn(&mut EngFaults), u16); 9] = [
            (|f| f.boost_sensor = true, 47),
            (|f| f.intake_air_temp = true, 48),
            (|f| f.egt = true, 49),
            (|f| f.coolant_temp = true, 50),
            (|f| f.intercooler_water_temp = true, 51),
            (|f| f.outside_air_temp = true, 52),
            (|f| f.fuel_sender = true, 53),
            (|f| f.vehicle_speed = true, 54),
            (|f| f.engine_speed = true, 55),
        ];
        for (set, bit) in cases {
            let mut m = base;
            set(&mut m.faults);
            assert_only(m.encode().bytes(), &[(bit, 1, 1)]);
        }
    }

    #[test]
    fn speed_round_trip_and_bits() {
        let m = Speed {
            vehicle_speed_ckmh: Some(10_000),
            pulse_total: 0xDEAD_BEEF,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x102, 6));
        assert_eq!(f.bytes(), &[0x10, 0x27, 0xEF, 0xBE, 0xAD, 0xDE]);
        assert_eq!(Speed::decode(f.bytes()), Ok(m));
        let m = Speed {
            vehicle_speed_ckmh: None,
            pulse_total: 0,
        };
        assert_eq!(&m.encode().bytes()[0..2], &[0xFF, 0xFF]);
    }

    #[test]
    fn battery_round_trip_and_bits() {
        let m = Battery {
            voltage_mv: Some(13_800),
            current_da: Some(-305),
            state_of_charge_dpct: Some(875),
            shunt_link: ShuntLink::NoData,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x110, 7));
        let [c0, c1] = (-305i16).to_le_bytes();
        assert_eq!(f.bytes(), &[0xE8, 0x35, c0, c1, 0x6B, 0x03, 1]);
        assert_eq!(Battery::decode(f.bytes()), Ok(m));
        let m = Battery {
            voltage_mv: None,
            current_da: None,
            state_of_charge_dpct: None,
            shunt_link: ShuntLink::Ok,
        };
        assert_eq!(m.encode().bytes(), &[0xFF, 0xFF, 0xFF, 0x7F, 0xFF, 0xFF, 0]);
    }

    #[test]
    fn cruise_status_round_trip_and_bits() {
        let m = CruiseStatus {
            state: CruiseState::Active,
            set_speed_mph: 65,
            resumable: true,
            cancel_counter: 11,
            fault: CruiseFault::ActuatorNotFollowing,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x120, 4));
        assert_eq!(f.bytes(), &[2, 65, 0b1011_0001, 3]);
        assert_eq!(CruiseStatus::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn short_frames_are_rejected() {
        assert_eq!(
            Battery::decode(&[0; 6]),
            Err(DecodeError::TooShort {
                expected: 7,
                got: 6
            })
        );
        assert!(EngFast::decode(&[0; 7]).is_err());
    }
}
