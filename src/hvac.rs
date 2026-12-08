//! HVAC_CMD (from OVHD) and HVAC_STATUS (from HVAC).

use crate::enums::{Fan, HvacMode};
use crate::{DecodeError, Frame, MessageDef, Period, Signal, ids};

// ---- 0x400 HVAC_CMD (OVHD, 100 ms and on change, DLC 4) --------------------

pub mod hvac_cmd {
    use super::*;

    pub const SET_TEMP: Signal = Signal::int("SetTemperature", 0, 16)
        .scaled(0.01, 0.0, "degC")
        .note("OVHD sends 1556-2944 (60-85 degF); HVAC clamps to 1550-2950");
    pub const OFF: Signal = Signal::flag("Off", 16).note("1 = whole system off");
    pub const AUTO: Signal = Signal::flag("Auto", 17);
    pub const AC: Signal = Signal::flag("AC", 18);
    pub const RECIRC: Signal = Signal::flag("Recirc", 19);
    pub const DEFROST: Signal = Signal::flag("Defrost", 20);
    pub const UPPER: Signal = Signal::flag("Upper", 21);
    pub const LOWER: Signal = Signal::flag("Lower", 22);
    pub const FAN: Signal = Signal::uint("Fan", 24, 2).with_values(Fan::VALUES);
    pub const SEQUENCE: Signal = Signal::uint("Sequence", 28, 4)
        .note("+1 every frame sent; staleness is judged on frame arrival, not on this");

    pub const DEF: MessageDef = MessageDef {
        id: ids::HVAC_CMD,
        name: "HVAC_CMD",
        sender: "OVHD",
        period: Period::EveryAndOnChange(100),
        dlc: 4,
        signals: &[
            SET_TEMP, OFF, AUTO, AC, RECIRC, DEFROST, UPPER, LOWER, FAN, SEQUENCE,
        ],
        comment: "All flags are the driver's selected states, not presses: OVHD toggles them and \
                  sends the result. Byte 2 bit 7 and byte 3 bits 2-3 reserved.",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HvacCmd {
    /// Set temperature, 0.01 °C.
    pub set_temp_cc: i16,
    pub off: bool,
    pub auto: bool,
    pub ac: bool,
    pub recirc: bool,
    pub defrost: bool,
    pub upper: bool,
    pub lower: bool,
    pub fan: Fan,
    /// 4-bit, +1 every frame.
    pub sequence: u8,
}

impl HvacCmd {
    pub fn encode(&self) -> Frame {
        use hvac_cmd::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        SET_TEMP.put_i(d, self.set_temp_cc as i64);
        OFF.put_flag(d, self.off);
        AUTO.put_flag(d, self.auto);
        AC.put_flag(d, self.ac);
        RECIRC.put_flag(d, self.recirc);
        DEFROST.put_flag(d, self.defrost);
        UPPER.put_flag(d, self.upper);
        LOWER.put_flag(d, self.lower);
        FAN.put_raw(d, self.fan.raw());
        SEQUENCE.put_raw(d, (self.sequence & 0x0F) as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use hvac_cmd::*;
        DEF.check_len(data)?;
        Ok(Self {
            set_temp_cc: SET_TEMP.get_i(data) as i16,
            off: OFF.get_flag(data),
            auto: AUTO.get_flag(data),
            ac: AC.get_flag(data),
            recirc: RECIRC.get_flag(data),
            defrost: DEFROST.get_flag(data),
            upper: UPPER.get_flag(data),
            lower: LOWER.get_flag(data),
            fan: Fan::from_raw(FAN.get_u(data)),
            sequence: SEQUENCE.get_u(data) as u8,
        })
    }
}

// ---- 0x401 HVAC_STATUS (HVAC, 200 ms, DLC 8) -------------------------------

pub mod hvac_status {
    use super::*;

    pub const CABIN_TEMP: Signal = Signal::int("CabinTemperature", 0, 16)
        .scaled(0.01, 0.0, "degC")
        .with_invalid();
    pub const OFF: Signal = Signal::flag("OffApplied", 16);
    pub const AUTO: Signal = Signal::flag("AutoApplied", 17);
    pub const AC: Signal = Signal::flag("ACApplied", 18);
    pub const RECIRC: Signal = Signal::flag("RecircApplied", 19);
    pub const DEFROST: Signal = Signal::flag("DefrostApplied", 20);
    pub const UPPER: Signal = Signal::flag("UpperApplied", 21);
    pub const LOWER: Signal = Signal::flag("LowerApplied", 22);
    pub const COMPRESSOR: Signal =
        Signal::flag("CompressorRunning", 23).note("Drives the A/C COMP annunciator");
    pub const BLOWER_DUTY: Signal =
        Signal::uint("BlowerDuty", 24, 8).note("0-255 as actually applied");
    pub const AUX_FAN_REQUEST: Signal = Signal::flag("AuxFanRequest", 32)
        .note("1 while the compressor is on; PWR runs the fan in AUTO");
    pub const CMD_STALE: Signal =
        Signal::flag("CommandStaleHolding", 33).note("HVAC_CMD stale, last settings held");
    pub const SAFE_DEFAULT: Signal = Signal::flag("SafeDefaultActive", 34)
        .note("Hold time expired, or booted without a command");
    pub const MODE: Signal = Signal::uint("InternalMode", 36, 3).with_values(HvacMode::VALUES);
    pub const FAULT_PRESSURE: Signal =
        Signal::flag("FaultPressureSwitchOpen", 40).note("Compressor locked out");
    pub const FAULT_EVAP_FREEZE: Signal = Signal::flag("FaultEvaporatorFreeze", 41);
    pub const COLD_LOCKOUT: Signal = Signal::flag("ColdEngineLockout", 42)
        .note("Not a fault; reported so DISP can say why there is no heat");
    pub const FAULT_CABIN_SENSOR: Signal = Signal::flag("FaultCabinTempSensor", 43);
    pub const FAULT_EVAP_SENSOR: Signal = Signal::flag("FaultEvaporatorTempSensor", 44);
    pub const FAULT_SERVO_DRIVER: Signal = Signal::flag("FaultServoDriver", 45).note("PCA9685");
    pub const FAULT_ADC: Signal = Signal::flag("FaultADC", 46).note("ADS1115");
    pub const EVAP_TEMP: Signal = Signal::int("EvaporatorTemperature", 48, 16)
        .scaled(0.01, 0.0, "degC")
        .with_invalid();

    pub const DEF: MessageDef = MessageDef {
        id: ids::HVAC_STATUS,
        name: "HVAC_STATUS",
        sender: "HVAC",
        period: Period::Every(200),
        dlc: 8,
        signals: &[
            CABIN_TEMP,
            OFF,
            AUTO,
            AC,
            RECIRC,
            DEFROST,
            UPPER,
            LOWER,
            COMPRESSOR,
            BLOWER_DUTY,
            AUX_FAN_REQUEST,
            CMD_STALE,
            SAFE_DEFAULT,
            MODE,
            FAULT_PRESSURE,
            FAULT_EVAP_FREEZE,
            COLD_LOCKOUT,
            FAULT_CABIN_SENSOR,
            FAULT_EVAP_SENSOR,
            FAULT_SERVO_DRIVER,
            FAULT_ADC,
            EVAP_TEMP,
        ],
        comment: "Byte 4 bits 3 and 7, and byte 5 bit 7, reserved.",
    };
}

/// HVAC_STATUS byte 5.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HvacFaults {
    pub pressure_switch_open: bool,
    pub evap_freeze: bool,
    /// Not a fault: why there is no heat.
    pub cold_lockout: bool,
    pub cabin_sensor: bool,
    pub evap_sensor: bool,
    pub servo_driver: bool,
    pub adc: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HvacStatus {
    /// 0.01 °C.
    pub cabin_temp_cc: Option<i16>,
    pub off: bool,
    pub auto: bool,
    pub ac: bool,
    pub recirc: bool,
    pub defrost: bool,
    pub upper: bool,
    pub lower: bool,
    pub compressor_running: bool,
    pub blower_duty: u8,
    pub aux_fan_request: bool,
    pub cmd_stale_holding: bool,
    pub safe_default_active: bool,
    pub mode: HvacMode,
    pub faults: HvacFaults,
    /// 0.01 °C.
    pub evap_temp_cc: Option<i16>,
}

impl HvacStatus {
    pub fn encode(&self) -> Frame {
        use hvac_status::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        CABIN_TEMP.put_opt_i(d, self.cabin_temp_cc.map(i64::from));
        OFF.put_flag(d, self.off);
        AUTO.put_flag(d, self.auto);
        AC.put_flag(d, self.ac);
        RECIRC.put_flag(d, self.recirc);
        DEFROST.put_flag(d, self.defrost);
        UPPER.put_flag(d, self.upper);
        LOWER.put_flag(d, self.lower);
        COMPRESSOR.put_flag(d, self.compressor_running);
        BLOWER_DUTY.put_u(d, self.blower_duty as u64);
        AUX_FAN_REQUEST.put_flag(d, self.aux_fan_request);
        CMD_STALE.put_flag(d, self.cmd_stale_holding);
        SAFE_DEFAULT.put_flag(d, self.safe_default_active);
        MODE.put_raw(d, self.mode.raw());
        let x = &self.faults;
        FAULT_PRESSURE.put_flag(d, x.pressure_switch_open);
        FAULT_EVAP_FREEZE.put_flag(d, x.evap_freeze);
        COLD_LOCKOUT.put_flag(d, x.cold_lockout);
        FAULT_CABIN_SENSOR.put_flag(d, x.cabin_sensor);
        FAULT_EVAP_SENSOR.put_flag(d, x.evap_sensor);
        FAULT_SERVO_DRIVER.put_flag(d, x.servo_driver);
        FAULT_ADC.put_flag(d, x.adc);
        EVAP_TEMP.put_opt_i(d, self.evap_temp_cc.map(i64::from));
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use hvac_status::*;
        DEF.check_len(data)?;
        Ok(Self {
            cabin_temp_cc: CABIN_TEMP.get_opt_i(data).map(|v| v as i16),
            off: OFF.get_flag(data),
            auto: AUTO.get_flag(data),
            ac: AC.get_flag(data),
            recirc: RECIRC.get_flag(data),
            defrost: DEFROST.get_flag(data),
            upper: UPPER.get_flag(data),
            lower: LOWER.get_flag(data),
            compressor_running: COMPRESSOR.get_flag(data),
            blower_duty: BLOWER_DUTY.get_u(data) as u8,
            aux_fan_request: AUX_FAN_REQUEST.get_flag(data),
            cmd_stale_holding: CMD_STALE.get_flag(data),
            safe_default_active: SAFE_DEFAULT.get_flag(data),
            mode: HvacMode::from_raw(MODE.get_u(data)),
            faults: HvacFaults {
                pressure_switch_open: FAULT_PRESSURE.get_flag(data),
                evap_freeze: FAULT_EVAP_FREEZE.get_flag(data),
                cold_lockout: COLD_LOCKOUT.get_flag(data),
                cabin_sensor: FAULT_CABIN_SENSOR.get_flag(data),
                evap_sensor: FAULT_EVAP_SENSOR.get_flag(data),
                servo_driver: FAULT_SERVO_DRIVER.get_flag(data),
                adc: FAULT_ADC.get_flag(data),
            },
            evap_temp_cc: EVAP_TEMP.get_opt_i(data).map(|v| v as i16),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::assert_only;

    fn cmd() -> HvacCmd {
        HvacCmd::decode(&[0; 4]).unwrap()
    }

    #[test]
    fn hvac_cmd_round_trip_and_bits() {
        let m = HvacCmd {
            set_temp_cc: 2150,
            auto: true,
            ac: true,
            lower: true,
            fan: Fan::Med,
            sequence: 9,
            ..cmd()
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x400, 4));
        assert_eq!(f.bytes(), &[0x66, 0x08, 0b0100_0110, 0x92]);
        assert_eq!(HvacCmd::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn hvac_cmd_each_flag_bit() {
        let cases: [(fn(&mut HvacCmd), u16); 7] = [
            (|m| m.off = true, 16),
            (|m| m.auto = true, 17),
            (|m| m.ac = true, 18),
            (|m| m.recirc = true, 19),
            (|m| m.defrost = true, 20),
            (|m| m.upper = true, 21),
            (|m| m.lower = true, 22),
        ];
        for (set, bit) in cases {
            let mut m = cmd();
            set(&mut m);
            assert_only(m.encode().bytes(), &[(bit, 1, 1)]);
        }
    }

    #[test]
    fn hvac_cmd_ignores_reserved_bits() {
        let m = HvacCmd::decode(&[0, 0, 0x80, 0b0000_1101]).unwrap();
        assert_eq!(
            m,
            HvacCmd {
                fan: Fan::Low,
                ..cmd()
            }
        );
    }

    fn status() -> HvacStatus {
        HvacStatus::decode(&[0; 8]).unwrap()
    }

    #[test]
    fn hvac_status_round_trip_and_bits() {
        let m = HvacStatus {
            cabin_temp_cc: Some(2345),
            compressor_running: true,
            ac: true,
            blower_duty: 170,
            aux_fan_request: true,
            safe_default_active: true,
            mode: HvacMode::MaxCool,
            faults: HvacFaults {
                evap_sensor: true,
                ..HvacFaults::default()
            },
            evap_temp_cc: Some(-500),
            ..status()
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x401, 8));
        let [e0, e1] = (-500i16).to_le_bytes();
        assert_eq!(
            f.bytes(),
            &[
                0x29,
                0x09,
                0b1000_0100,
                170,
                0b0011_0101,
                0b0001_0000,
                e0,
                e1
            ]
        );
        assert_eq!(HvacStatus::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn hvac_status_invalid_temperatures() {
        let m = HvacStatus {
            cabin_temp_cc: None,
            evap_temp_cc: None,
            ..status()
        };
        let f = m.encode();
        assert_eq!(&f.bytes()[0..2], &[0xFF, 0x7F]);
        assert_eq!(&f.bytes()[6..8], &[0xFF, 0x7F]);
        assert_eq!(HvacStatus::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn hvac_status_each_fault_bit() {
        let cases: [(fn(&mut HvacFaults), u16); 7] = [
            (|x| x.pressure_switch_open = true, 40),
            (|x| x.evap_freeze = true, 41),
            (|x| x.cold_lockout = true, 42),
            (|x| x.cabin_sensor = true, 43),
            (|x| x.evap_sensor = true, 44),
            (|x| x.servo_driver = true, 45),
            (|x| x.adc = true, 46),
        ];
        for (set, bit) in cases {
            let mut m = HvacStatus {
                cabin_temp_cc: Some(0),
                evap_temp_cc: Some(0),
                ..status()
            };
            set(&mut m.faults);
            assert_only(m.encode().bytes(), &[(bit, 1, 1)]);
        }
    }

    #[test]
    fn hvac_status_mode_codes() {
        for &(raw, _) in HvacMode::VALUES {
            let m = HvacStatus {
                cabin_temp_cc: Some(0),
                evap_temp_cc: Some(0),
                mode: HvacMode::from_raw(raw),
                ..status()
            };
            assert_eq!(m.encode().bytes()[4], (raw as u8) << 4);
        }
    }
}
