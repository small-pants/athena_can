//! Messages sent by OVHD (overhead panel). HVAC_CMD is in `hvac`.

use crate::enums::{Dome, FrontWiper, Head, Intercooler, Lights, RearWiper};
use crate::{DecodeError, Frame, MessageDef, Period, Signal, ids};

// ---- 0x200 OVHD_SWITCHES (50 ms and on change, DLC 6) ----------------------

pub mod ovhd_switches {
    use super::*;

    pub const HEAD: Signal = Signal::uint("Head", 0, 2).with_values(Head::VALUES);
    pub const TAIL: Signal = Signal::flag("Tail", 2);
    pub const FOG_F: Signal = Signal::flag("FogFront", 3);
    pub const FOG_R: Signal = Signal::flag("FogRear", 4);
    pub const DRL: Signal = Signal::flag("DRL", 5).note("1 AUTO, 0 OFF");
    pub const DOOR_LTS: Signal = Signal::flag("DoorLights", 6).note("1 ARM");
    pub const ENGINE_CUTOFF: Signal = Signal::flag("EngineCutoff", 7).note("Sensed. 1 CUTOFF");
    pub const FRONT_WIPER: Signal =
        Signal::uint("FrontWiper", 8, 3).with_values(FrontWiper::VALUES);
    pub const REAR_WIPER: Signal = Signal::uint("RearWiper", 11, 3).with_values(RearWiper::VALUES);
    pub const WASH_FRONT: Signal = Signal::flag("WashFront", 14).note("1 held");
    pub const WASH_REAR: Signal = Signal::flag("WashRear", 15).note("1 held");
    pub const FWD_DOME: Signal = Signal::uint("FwdDome", 16, 2).with_values(Dome::VALUES);
    pub const AFT_DOME: Signal = Signal::uint("AftDome", 18, 2).with_values(Dome::VALUES);
    pub const INTERCOOLER: Signal =
        Signal::uint("Intercooler", 20, 2).with_values(Intercooler::VALUES);
    pub const AUX_FUEL: Signal = Signal::flag("AuxFuel", 22);
    pub const ENG_FAN: Signal = Signal::flag("EngFan", 23).note("1 ON (forced), 0 AUTO");
    pub const WHEEL_HEAT: Signal = Signal::flag("WheelHeat", 24);
    pub const MIRROR_HEAT: Signal = Signal::flag("MirrorHeat", 25);
    pub const ENG_FIRE: Signal = Signal::flag("EngFireLamp", 26).note("Sensed. 1 FIRE lit");
    pub const AGENT_SQUIB: Signal = Signal::flag("AgentSquibLamp", 27).note("Sensed. 1 lit");
    pub const AGENT_DISCH: Signal = Signal::flag("AgentDischLamp", 28).note("Sensed. 1 lit");
    pub const PREHEAT_COUNTER: Signal =
        Signal::uint("PreheatPressCounter", 32, 4).note("Event counter");
    pub const SHORE_EJECT_COUNTER: Signal =
        Signal::uint("ShorePwrEjectPressCounter", 36, 4).note("Event counter");
    pub const REAR_DEF_COUNTER: Signal =
        Signal::uint("RearDefPressCounter", 40, 4).note("Event counter");

    pub const DEF: MessageDef = MessageDef {
        id: ids::OVHD_SWITCHES,
        name: "OVHD_SWITCHES",
        sender: "OVHD",
        period: Period::EveryAndOnChange(50),
        dlc: 6,
        signals: &[
            HEAD,
            TAIL,
            FOG_F,
            FOG_R,
            DRL,
            DOOR_LTS,
            ENGINE_CUTOFF,
            FRONT_WIPER,
            REAR_WIPER,
            WASH_FRONT,
            WASH_REAR,
            FWD_DOME,
            AFT_DOME,
            INTERCOOLER,
            AUX_FUEL,
            ENG_FAN,
            WHEEL_HEAT,
            MIRROR_HEAT,
            ENG_FIRE,
            AGENT_SQUIB,
            AGENT_DISCH,
            PREHEAT_COUNTER,
            SHORE_EJECT_COUNTER,
            REAR_DEF_COUNTER,
        ],
        comment: "Bits 29-31 and 44-47 reserved. The air-conditioning korries, FAN, TEMP and \
                  HVAC OFF are not in this frame: OVHD sends them as levels in HVAC_CMD.",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OvhdSwitches {
    pub head: Head,
    pub tail: bool,
    pub fog_front: bool,
    pub fog_rear: bool,
    /// true = AUTO.
    pub drl_auto: bool,
    /// true = ARM.
    pub door_lights_arm: bool,
    /// Sensed. true = CUTOFF.
    pub engine_cutoff: bool,
    pub front_wiper: FrontWiper,
    pub rear_wiper: RearWiper,
    pub wash_front: bool,
    pub wash_rear: bool,
    pub fwd_dome: Dome,
    pub aft_dome: Dome,
    pub intercooler: Intercooler,
    pub aux_fuel: bool,
    /// true = ON (forced), false = AUTO.
    pub eng_fan_on: bool,
    pub wheel_heat: bool,
    pub mirror_heat: bool,
    /// Sensed lamp states.
    pub eng_fire_lamp: bool,
    pub agent_squib_lamp: bool,
    pub agent_disch_lamp: bool,
    /// 4-bit event counters.
    pub preheat_presses: u8,
    pub shore_eject_presses: u8,
    pub rear_def_presses: u8,
}

impl OvhdSwitches {
    pub fn encode(&self) -> Frame {
        use ovhd_switches::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        HEAD.put_raw(d, self.head.raw());
        TAIL.put_flag(d, self.tail);
        FOG_F.put_flag(d, self.fog_front);
        FOG_R.put_flag(d, self.fog_rear);
        DRL.put_flag(d, self.drl_auto);
        DOOR_LTS.put_flag(d, self.door_lights_arm);
        ENGINE_CUTOFF.put_flag(d, self.engine_cutoff);
        FRONT_WIPER.put_raw(d, self.front_wiper.raw());
        REAR_WIPER.put_raw(d, self.rear_wiper.raw());
        WASH_FRONT.put_flag(d, self.wash_front);
        WASH_REAR.put_flag(d, self.wash_rear);
        FWD_DOME.put_raw(d, self.fwd_dome.raw());
        AFT_DOME.put_raw(d, self.aft_dome.raw());
        INTERCOOLER.put_raw(d, self.intercooler.raw());
        AUX_FUEL.put_flag(d, self.aux_fuel);
        ENG_FAN.put_flag(d, self.eng_fan_on);
        WHEEL_HEAT.put_flag(d, self.wheel_heat);
        MIRROR_HEAT.put_flag(d, self.mirror_heat);
        ENG_FIRE.put_flag(d, self.eng_fire_lamp);
        AGENT_SQUIB.put_flag(d, self.agent_squib_lamp);
        AGENT_DISCH.put_flag(d, self.agent_disch_lamp);
        PREHEAT_COUNTER.put_raw(d, (self.preheat_presses & 0x0F) as u64);
        SHORE_EJECT_COUNTER.put_raw(d, (self.shore_eject_presses & 0x0F) as u64);
        REAR_DEF_COUNTER.put_raw(d, (self.rear_def_presses & 0x0F) as u64);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use ovhd_switches::*;
        DEF.check_len(data)?;
        Ok(Self {
            head: Head::from_raw(HEAD.get_u(data)),
            tail: TAIL.get_flag(data),
            fog_front: FOG_F.get_flag(data),
            fog_rear: FOG_R.get_flag(data),
            drl_auto: DRL.get_flag(data),
            door_lights_arm: DOOR_LTS.get_flag(data),
            engine_cutoff: ENGINE_CUTOFF.get_flag(data),
            front_wiper: FrontWiper::from_raw(FRONT_WIPER.get_u(data)),
            rear_wiper: RearWiper::from_raw(REAR_WIPER.get_u(data)),
            wash_front: WASH_FRONT.get_flag(data),
            wash_rear: WASH_REAR.get_flag(data),
            fwd_dome: Dome::from_raw(FWD_DOME.get_u(data)),
            aft_dome: Dome::from_raw(AFT_DOME.get_u(data)),
            intercooler: Intercooler::from_raw(INTERCOOLER.get_u(data)),
            aux_fuel: AUX_FUEL.get_flag(data),
            eng_fan_on: ENG_FAN.get_flag(data),
            wheel_heat: WHEEL_HEAT.get_flag(data),
            mirror_heat: MIRROR_HEAT.get_flag(data),
            eng_fire_lamp: ENG_FIRE.get_flag(data),
            agent_squib_lamp: AGENT_SQUIB.get_flag(data),
            agent_disch_lamp: AGENT_DISCH.get_flag(data),
            preheat_presses: PREHEAT_COUNTER.get_u(data) as u8,
            shore_eject_presses: SHORE_EJECT_COUNTER.get_u(data) as u8,
            rear_def_presses: REAR_DEF_COUNTER.get_u(data) as u8,
        })
    }
}

// ---- 0x201 OVHD_ANALOG (100 ms, DLC 4) -------------------------------------

pub mod ovhd_analog {
    use super::*;

    pub const PANEL: Signal = Signal::uint("PanelLevel", 0, 8).note("0-255");
    pub const FLOOD: Signal = Signal::uint("FloodLevel", 8, 8).note("0-255");
    pub const MAP: Signal = Signal::uint("MapLevel", 16, 8).note("0-255");
    pub const LIGHTS: Signal = Signal::uint("Lights", 24, 2).with_values(Lights::VALUES);

    pub const DEF: MessageDef = MessageDef {
        id: ids::OVHD_ANALOG,
        name: "OVHD_ANALOG",
        sender: "OVHD",
        period: Period::Every(100),
        dlc: 4,
        signals: &[PANEL, FLOOD, MAP, LIGHTS],
        comment: "The TEMP set point travels only in HVAC_CMD.",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OvhdAnalog {
    pub panel_level: u8,
    pub flood_level: u8,
    pub map_level: u8,
    pub lights: Lights,
}

impl OvhdAnalog {
    pub fn encode(&self) -> Frame {
        use ovhd_analog::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        PANEL.put_u(d, self.panel_level as u64);
        FLOOD.put_u(d, self.flood_level as u64);
        MAP.put_u(d, self.map_level as u64);
        LIGHTS.put_raw(d, self.lights.raw());
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use ovhd_analog::*;
        DEF.check_len(data)?;
        Ok(Self {
            panel_level: PANEL.get_u(data) as u8,
            flood_level: FLOOD.get_u(data) as u8,
            map_level: MAP.get_u(data) as u8,
            lights: Lights::from_raw(LIGHTS.get_u(data)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::assert_only;

    fn all_off() -> OvhdSwitches {
        OvhdSwitches::decode(&[0; 6]).unwrap()
    }

    #[test]
    fn ovhd_switches_round_trip_and_bits() {
        let m = OvhdSwitches {
            head: Head::High,
            tail: true,
            drl_auto: true,
            front_wiper: FrontWiper::Mist,
            rear_wiper: RearWiper::Int2,
            fwd_dome: Dome::Door,
            aft_dome: Dome::On,
            intercooler: Intercooler::High,
            eng_fan_on: true,
            agent_disch_lamp: true,
            preheat_presses: 3,
            shore_eject_presses: 15,
            rear_def_presses: 9,
            ..all_off()
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x200, 6));
        assert_only(
            f.bytes(),
            &[
                (0, 2, 2),
                (2, 1, 1),
                (5, 1, 1),
                (8, 3, 4),
                (11, 3, 2),
                (16, 2, 1),
                (18, 2, 2),
                (20, 2, 2),
                (23, 1, 1),
                (28, 1, 1),
                (32, 4, 3),
                (36, 4, 15),
                (40, 4, 9),
            ],
        );
        assert_eq!(OvhdSwitches::decode(f.bytes()), Ok(m));
    }

    #[test]
    fn ovhd_switches_each_flag_bit() {
        let cases: [(fn(&mut OvhdSwitches), u16); 15] = [
            (|m| m.tail = true, 2),
            (|m| m.fog_front = true, 3),
            (|m| m.fog_rear = true, 4),
            (|m| m.drl_auto = true, 5),
            (|m| m.door_lights_arm = true, 6),
            (|m| m.engine_cutoff = true, 7),
            (|m| m.wash_front = true, 14),
            (|m| m.wash_rear = true, 15),
            (|m| m.aux_fuel = true, 22),
            (|m| m.eng_fan_on = true, 23),
            (|m| m.wheel_heat = true, 24),
            (|m| m.mirror_heat = true, 25),
            (|m| m.eng_fire_lamp = true, 26),
            (|m| m.agent_squib_lamp = true, 27),
            (|m| m.agent_disch_lamp = true, 28),
        ];
        for (set, bit) in cases {
            let mut m = all_off();
            set(&mut m);
            assert_only(m.encode().bytes(), &[(bit, 1, 1)]);
        }
    }

    #[test]
    fn ovhd_selectors_between_positions_decode_as_invalid() {
        // HEAD = 3, FRONT wiper = 7.
        let m = OvhdSwitches::decode(&[0b11, 0b111, 0, 0, 0, 0]).unwrap();
        assert_eq!(m.head, Head::Invalid);
        assert_eq!(m.front_wiper, FrontWiper::Invalid);
    }

    #[test]
    fn ovhd_analog_round_trip_and_bits() {
        let m = OvhdAnalog {
            panel_level: 200,
            flood_level: 0,
            map_level: 255,
            lights: Lights::Test,
        };
        let f = m.encode();
        assert_eq!((f.id, f.len), (0x201, 4));
        assert_eq!(f.bytes(), &[200, 0, 255, 2]);
        assert_eq!(OvhdAnalog::decode(f.bytes()), Ok(m));
    }
}
