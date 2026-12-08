//! Messages sent by PWR (power distribution).

use crate::enums::ChannelState;
use crate::{DecodeError, Frame, MessageDef, Mux, Period, Signal, ids};

/// Number of PWR load channels.
pub const CHANNELS: usize = 27;

const CH_STATE_NAMES: [&str; CHANNELS] = [
    "Ch1State",
    "Ch2State",
    "Ch3State",
    "Ch4State",
    "Ch5State",
    "Ch6State",
    "Ch7State",
    "Ch8State",
    "Ch9State",
    "Ch10State",
    "Ch11State",
    "Ch12State",
    "Ch13State",
    "Ch14State",
    "Ch15State",
    "Ch16State",
    "Ch17State",
    "Ch18State",
    "Ch19State",
    "Ch20State",
    "Ch21State",
    "Ch22State",
    "Ch23State",
    "Ch24State",
    "Ch25State",
    "Ch26State",
    "Ch27State",
];

const CH_CURRENT_NAMES: [&str; CHANNELS] = [
    "Ch1Current",
    "Ch2Current",
    "Ch3Current",
    "Ch4Current",
    "Ch5Current",
    "Ch6Current",
    "Ch7Current",
    "Ch8Current",
    "Ch9Current",
    "Ch10Current",
    "Ch11Current",
    "Ch12Current",
    "Ch13Current",
    "Ch14Current",
    "Ch15Current",
    "Ch16Current",
    "Ch17Current",
    "Ch18Current",
    "Ch19Current",
    "Ch20Current",
    "Ch21Current",
    "Ch22Current",
    "Ch23Current",
    "Ch24Current",
    "Ch25Current",
    "Ch26Current",
    "Ch27Current",
];

// ---- 0x300 PWR_STATUS (100 ms, DLC 8) --------------------------------------

pub mod pwr_status {
    use super::*;

    /// State of channel n (1-27) at bits 2 × (n − 1).
    pub const fn channel(n: usize) -> Signal {
        Signal::uint(CH_STATE_NAMES[n - 1], 2 * (n as u16 - 1), 2).with_values(ChannelState::VALUES)
    }

    pub const SHORE_POWER: Signal =
        Signal::flag("ShorePowerConnected", 54).note("AC sensed at the inlet");
    pub const BLOCK_HEATER: Signal = Signal::flag("BlockHeaterOn", 55);
    pub const GLOW_ACTIVE: Signal =
        Signal::flag("GlowActive", 56).note("Factory glow indicator (C130 pin 3)");
    pub const FRONT_WIPER_PARKED: Signal = Signal::flag("FrontWiperParked", 57);
    pub const REAR_WIPER_PARKED: Signal = Signal::flag("RearWiperParked", 58);
    pub const DRIVER_DOOR_LOCKED: Signal =
        Signal::flag("DriverDoorLocked", 59).note("From the actuator's position switch");
    pub const ANY_DOOR_OPEN: Signal =
        Signal::flag("AnyDoorOpen", 60).note("Four doors and tailgate");
    pub const LEFT_FLASHER: Signal = Signal::flag("LeftFlasherOn", 61);
    pub const RIGHT_FLASHER: Signal = Signal::flag("RightFlasherOn", 62);

    const fn build() -> [Signal; CHANNELS + 9] {
        let mut out = [SHORE_POWER; CHANNELS + 9];
        let mut n = 1;
        while n <= CHANNELS {
            out[n - 1] = channel(n);
            n += 1;
        }
        out[CHANNELS] = SHORE_POWER;
        out[CHANNELS + 1] = BLOCK_HEATER;
        out[CHANNELS + 2] = GLOW_ACTIVE;
        out[CHANNELS + 3] = FRONT_WIPER_PARKED;
        out[CHANNELS + 4] = REAR_WIPER_PARKED;
        out[CHANNELS + 5] = DRIVER_DOOR_LOCKED;
        out[CHANNELS + 6] = ANY_DOOR_OPEN;
        out[CHANNELS + 7] = LEFT_FLASHER;
        out[CHANNELS + 8] = RIGHT_FLASHER;
        out
    }

    pub const SIGNALS: [Signal; CHANNELS + 9] = build();

    pub const DEF: MessageDef = MessageDef {
        id: ids::PWR_STATUS,
        name: "PWR_STATUS",
        sender: "PWR",
        period: Period::Every(100),
        dlc: 8,
        signals: &SIGNALS,
        comment: "Channel numbering as the PWR channel list. Bit 63 reserved.",
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PwrStatus {
    /// Index 0 is channel 1.
    pub channels: [ChannelState; CHANNELS],
    pub shore_power: bool,
    pub block_heater: bool,
    pub glow_active: bool,
    pub front_wiper_parked: bool,
    pub rear_wiper_parked: bool,
    pub driver_door_locked: bool,
    pub any_door_open: bool,
    pub left_flasher: bool,
    pub right_flasher: bool,
}

impl PwrStatus {
    /// State of channel n, numbered 1-27 as in the spec.
    pub fn channel(&self, n: usize) -> ChannelState {
        self.channels[n - 1]
    }

    pub fn encode(&self) -> Frame {
        use pwr_status::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        for (i, state) in self.channels.iter().enumerate() {
            channel(i + 1).put_raw(d, state.raw());
        }
        SHORE_POWER.put_flag(d, self.shore_power);
        BLOCK_HEATER.put_flag(d, self.block_heater);
        GLOW_ACTIVE.put_flag(d, self.glow_active);
        FRONT_WIPER_PARKED.put_flag(d, self.front_wiper_parked);
        REAR_WIPER_PARKED.put_flag(d, self.rear_wiper_parked);
        DRIVER_DOOR_LOCKED.put_flag(d, self.driver_door_locked);
        ANY_DOOR_OPEN.put_flag(d, self.any_door_open);
        LEFT_FLASHER.put_flag(d, self.left_flasher);
        RIGHT_FLASHER.put_flag(d, self.right_flasher);
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use pwr_status::*;
        DEF.check_len(data)?;
        let mut channels = [ChannelState::Off; CHANNELS];
        for (i, state) in channels.iter_mut().enumerate() {
            *state = ChannelState::from_raw(channel(i + 1).get_u(data));
        }
        Ok(Self {
            channels,
            shore_power: SHORE_POWER.get_flag(data),
            block_heater: BLOCK_HEATER.get_flag(data),
            glow_active: GLOW_ACTIVE.get_flag(data),
            front_wiper_parked: FRONT_WIPER_PARKED.get_flag(data),
            rear_wiper_parked: REAR_WIPER_PARKED.get_flag(data),
            driver_door_locked: DRIVER_DOOR_LOCKED.get_flag(data),
            any_door_open: ANY_DOOR_OPEN.get_flag(data),
            left_flasher: LEFT_FLASHER.get_flag(data),
            right_flasher: RIGHT_FLASHER.get_flag(data),
        })
    }
}

// ---- 0x301 PWR_CURRENTS (500 ms, DLC 7, multiplexed) -----------------------

pub mod pwr_currents {
    use super::*;

    /// Number of multiplexed frames (m = 0-8).
    pub const FRAMES: u8 = 9;

    pub const MUX: Signal = Signal::uint("Mux", 0, 8).muxed(Mux::Multiplexor);

    /// Current of channel n (1-27): frame m = (n − 1) / 3, slot (n − 1) % 3
    /// at bytes 1-2, 3-4 or 5-6.
    pub const fn current(n: usize) -> Signal {
        let m = (n - 1) / 3;
        let slot = (n - 1) % 3;
        Signal::uint(CH_CURRENT_NAMES[n - 1], 8 + 16 * slot as u16, 16)
            .scaled(0.01, 0.0, "A")
            .with_invalid()
            .muxed(Mux::Muxed(m as u8))
    }

    const fn build() -> [Signal; CHANNELS + 1] {
        let mut out = [MUX; CHANNELS + 1];
        let mut n = 1;
        while n <= CHANNELS {
            out[n] = current(n);
            n += 1;
        }
        out
    }

    pub const SIGNALS: [Signal; CHANNELS + 1] = build();

    pub const DEF: MessageDef = MessageDef {
        id: ids::PWR_CURRENTS,
        name: "PWR_CURRENTS",
        sender: "PWR",
        period: Period::Every(500),
        dlc: 7,
        signals: &SIGNALS,
        comment: "Byte 0 is the multiplexer m = 0-8; frame m carries channels 3m+1 to 3m+3. Each \
                  period PWR sends all nine frames back to back. Invalid (0xFFFF) = no current \
                  sense on that channel.",
    };
}

/// One PWR_CURRENTS frame: three channels' currents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PwrCurrents {
    /// Multiplexer m, 0-8.
    pub frame: u8,
    /// Channels 3m+1, 3m+2, 3m+3, in units of 10 mA. None = no current
    /// sense on that channel.
    pub currents_10ma: [Option<u16>; 3],
}

impl PwrCurrents {
    /// Channel number (1-27) of `currents_10ma[0]`.
    pub fn first_channel(&self) -> usize {
        3 * self.frame as usize + 1
    }

    pub fn encode(&self) -> Frame {
        use pwr_currents::*;
        let mut f = DEF.frame();
        let d = &mut f.data;
        let frame = self.frame.min(FRAMES - 1);
        MUX.put_u(d, frame as u64);
        for (slot, value) in self.currents_10ma.iter().enumerate() {
            current(3 * frame as usize + slot + 1).put_opt_u(d, value.map(u64::from));
        }
        f
    }

    pub fn decode(data: &[u8]) -> Result<Self, DecodeError> {
        use pwr_currents::*;
        DEF.check_len(data)?;
        let frame = MUX.get_u(data) as u8;
        if frame >= FRAMES {
            return Err(DecodeError::BadMux(frame));
        }
        let mut currents_10ma = [None; 3];
        for (slot, value) in currents_10ma.iter_mut().enumerate() {
            *value = current(3 * frame as usize + slot + 1)
                .get_opt_u(data)
                .map(|v| v as u16);
        }
        Ok(Self {
            frame,
            currents_10ma,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::assert_only;

    fn all_off() -> PwrStatus {
        PwrStatus::decode(&[0; 8]).unwrap()
    }

    #[test]
    fn pwr_status_channel_positions() {
        for n in 1..=CHANNELS {
            for state in [ChannelState::On, ChannelState::AutoOn, ChannelState::Fault] {
                let mut m = all_off();
                m.channels[n - 1] = state;
                let f = m.encode();
                assert_only(f.bytes(), &[(2 * (n as u16 - 1), 2, state.raw())]);
                assert_eq!(PwrStatus::decode(f.bytes()).unwrap().channel(n), state);
            }
        }
        // Spec: channel 27 at bits 52-53.
        assert_eq!(pwr_status::channel(27).start, 52);
    }

    #[test]
    fn pwr_status_flags() {
        let cases: [(fn(&mut PwrStatus), u16); 9] = [
            (|m| m.shore_power = true, 54),
            (|m| m.block_heater = true, 55),
            (|m| m.glow_active = true, 56),
            (|m| m.front_wiper_parked = true, 57),
            (|m| m.rear_wiper_parked = true, 58),
            (|m| m.driver_door_locked = true, 59),
            (|m| m.any_door_open = true, 60),
            (|m| m.left_flasher = true, 61),
            (|m| m.right_flasher = true, 62),
        ];
        for (set, bit) in cases {
            let mut m = all_off();
            set(&mut m);
            let f = m.encode();
            assert_eq!((f.id, f.len), (0x300, 8));
            assert_only(f.bytes(), &[(bit, 1, 1)]);
            assert_eq!(PwrStatus::decode(f.bytes()), Ok(m));
        }
    }

    #[test]
    fn pwr_currents_round_trip_every_frame() {
        for frame in 0..pwr_currents::FRAMES {
            let m = PwrCurrents {
                frame,
                currents_10ma: [Some(150), None, Some(frame as u16 * 100)],
            };
            let f = m.encode();
            assert_eq!((f.id, f.len), (0x301, 7));
            let [a0, a1] = 150u16.to_le_bytes();
            let [c0, c1] = (frame as u16 * 100).to_le_bytes();
            assert_eq!(f.bytes(), &[frame, a0, a1, 0xFF, 0xFF, c0, c1]);
            assert_eq!(PwrCurrents::decode(f.bytes()), Ok(m));
            assert_eq!(m.first_channel(), 3 * frame as usize + 1);
        }
    }

    #[test]
    fn pwr_currents_rejects_unknown_mux() {
        assert_eq!(
            PwrCurrents::decode(&[9, 0, 0, 0, 0, 0, 0]),
            Err(DecodeError::BadMux(9))
        );
    }
}
