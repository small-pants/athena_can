//! Golden frames computed independently of this crate (a separate Python bit-packer working
//! straight from the spec appendix). If one of these fails, the encoder and the spec disagree:
//! fix the code, never the expected bytes, unless the spec itself changed.

use athena_can::*;
use athena_can::{
    eng::EngFast, heartbeat::Heartbeat, hvac::HvacCmd, ovhd::OvhdSwitches, pwr::PwrStatus,
};

fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn golden() {
    let a = EngFast {
        boost_dkpa: Some(1205),
        intake_air_temp_dc: Some(350),
        coolant_temp_dc: Some(883),
        egt_c: Some(450),
        engine_rpm: Some(2200),
    }
    .encode();
    assert_eq!(hex(a.bytes()), "B5 04 52 73 56 C2 C1 44");
    assert_eq!(
        EngFast::decode(a.bytes()).unwrap().coolant_temp_dc,
        Some(883)
    );
    let b = EngFast {
        boost_dkpa: Some(-200),
        intake_air_temp_dc: None,
        coolant_temp_dc: Some(-100),
        egt_c: None,
        engine_rpm: Some(0),
    }
    .encode();
    assert_eq!(hex(b.bytes()), "38 FF FF 0F 19 FF 07 00");
    let c = HvacCmd {
        set_temp_cc: 2100,
        off: false,
        auto: true,
        ac: true,
        recirc: false,
        defrost: false,
        upper: true,
        lower: true,
        fan: Fan::Auto,
        sequence: 3,
    }
    .encode();
    assert_eq!((c.id, hex(c.bytes()).as_str()), (0x400, "34 08 66 30"));
    let mut ch = [ChannelState::Off; 27];
    ch[0] = ChannelState::On;
    ch[3] = ChannelState::AutoOn;
    ch[26] = ChannelState::Fault;
    let d = PwrStatus {
        channels: ch,
        shore_power: true,
        block_heater: false,
        glow_active: false,
        front_wiper_parked: false,
        rear_wiper_parked: false,
        driver_door_locked: false,
        any_door_open: false,
        left_flasher: false,
        right_flasher: true,
    }
    .encode();
    assert_eq!(hex(d.bytes()), "81 00 00 00 00 00 70 40");
    let e = OvhdSwitches {
        head: Head::Low,
        tail: false,
        fog_front: false,
        fog_rear: false,
        drl_auto: true,
        door_lights_arm: false,
        engine_cutoff: false,
        front_wiper: FrontWiper::Int,
        rear_wiper: RearWiper::Mist,
        wash_front: false,
        wash_rear: false,
        fwd_dome: Dome::Off,
        aft_dome: Dome::Off,
        intercooler: Intercooler::High,
        aux_fuel: false,
        eng_fan_on: false,
        wheel_heat: false,
        mirror_heat: false,
        eng_fire_lamp: false,
        agent_squib_lamp: false,
        agent_disch_lamp: false,
        preheat_presses: 5,
        shore_eject_presses: 15,
        rear_def_presses: 1,
    }
    .encode();
    assert_eq!(hex(e.bytes()), "21 21 20 00 F5 01");
    let f = Heartbeat {
        node: Node::Hvac,
        power_state: PowerState::Running,
        reset_reason: ResetReason::Watchdog,
        uptime_s: 3600,
        fw_major: 1,
        fw_minor: 2,
        fault_count: 0,
    }
    .encode();
    assert_eq!(
        (f.id, hex(f.bytes()).as_str()),
        (0x706, "06 0A 10 0E 00 01 02 00")
    );
}
