//! Shared enums and node ids.
//!
//! Each enum knows its raw values, and decodes any raw value it doesn't
//! define to a named fallback (the spec's "between positions or invalid"
//! value where it has one), so an unexpected code never fails a whole frame.

macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$vmeta:meta])* $var:ident = $val:literal => $label:literal, )*
        }
        fallback $fb:ident
    ) => {
        $(#[$meta])*
        ///
        /// Discriminants are the wire values, so `as u8` equals `raw()`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum $name {
            $( $(#[$vmeta])* $var = $val, )*
        }

        impl $name {
            /// Raw value and label of every variant, for the DBC and docs.
            pub const VALUES: &'static [(u64, &'static str)] = &[$(($val, $label),)*];

            pub const fn raw(self) -> u64 {
                match self { $(Self::$var => $val,)* }
            }

            /// Undefined raw values decode to the fallback variant.
            #[allow(unreachable_patterns)]
            pub const fn from_raw(raw: u64) -> Self {
                match raw { $($val => Self::$var,)* _ => Self::$fb }
            }
        }
    };
}

wire_enum! {
    /// Power state (2 bits). PWR's value is authoritative.
    pub enum PowerState {
        Parked = 0 => "PARKED",
        Ignition = 1 => "IGNITION",
        Running = 2 => "RUNNING",
        Cranking = 3 => "CRANKING",
    }
    fallback Parked
}

wire_enum! {
    /// Reset reason (4 bits).
    pub enum ResetReason {
        PowerOn = 0 => "power-on",
        Brownout = 1 => "brown-out",
        Watchdog = 2 => "watchdog",
        /// Panic flag found in RTC memory.
        Panic = 3 => "panic",
        Software = 4 => "software request",
        ExternalPin = 5 => "external reset pin",
        DeepSleepWake = 6 => "deep-sleep wake",
        Unknown = 15 => "unknown",
    }
    fallback Unknown
}

wire_enum! {
    /// PWR channel state (2 bits).
    pub enum ChannelState {
        Off = 0 => "OFF",
        /// The driver asked for it.
        On = 1 => "ON",
        /// PWR logic switched it on.
        AutoOn = 2 => "AUTO-ON",
        Fault = 3 => "FAULT",
    }
    fallback Off
}

wire_enum! {
    /// Cruise state (u8).
    pub enum CruiseState {
        Off = 0 => "OFF",
        Armed = 1 => "ARMED",
        Active = 2 => "ACTIVE",
        Override = 3 => "OVERRIDE",
        Fault = 4 => "FAULT",
        /// Not in the spec: any undefined code.
        Unknown = 255 => "UNKNOWN",
    }
    fallback Unknown
}

wire_enum! {
    /// Cruise fault code (u8). Held until ARM is cycled.
    pub enum CruiseFault {
        None = 0 => "none",
        SpeedSignalLost = 1 => "speed signal lost",
        SpeedJumped = 2 => "speed jumped more than 10 mph in 100 ms",
        ActuatorNotFollowing = 3 => "actuator not following target within 500 ms",
        CnslHeartbeatStale = 4 => "CNSL heartbeat stale",
        WatchdogResetWhileActive = 5 => "ENG watchdog reset while ACTIVE",
        /// Not in the spec: any undefined code.
        Unknown = 255 => "unknown",
    }
    fallback Unknown
}

wire_enum! {
    /// HVAC FAN selector (2 bits).
    pub enum Fan {
        Auto = 0 => "AUTO",
        Low = 1 => "LOW",
        Med = 2 => "MED",
        High = 3 => "HIGH",
    }
    fallback Auto
}

wire_enum! {
    /// HEAD switch (3-position selector, 2 bits).
    pub enum Head {
        Off = 0 => "OFF",
        Low = 1 => "LOW",
        High = 2 => "HIGH",
        /// Between positions or invalid.
        Invalid = 3 => "invalid",
    }
    fallback Invalid
}

wire_enum! {
    /// FRONT wiper (5-position rotary, 3 bits).
    pub enum FrontWiper {
        Park = 0 => "PARK",
        Int = 1 => "INT",
        Low = 2 => "LOW",
        High = 3 => "HIGH",
        Mist = 4 => "MIST",
        /// Between positions or invalid.
        Invalid = 7 => "invalid",
    }
    fallback Invalid
}

wire_enum! {
    /// REAR wiper (5-position rotary, 3 bits).
    pub enum RearWiper {
        Park = 0 => "PARK",
        Int1 = 1 => "INT 1",
        Int2 = 2 => "INT 2",
        On = 3 => "ON",
        Mist = 4 => "MIST",
        /// Between positions or invalid.
        Invalid = 7 => "invalid",
    }
    fallback Invalid
}

wire_enum! {
    /// FWD DOME and AFT DOME (3-position selector, 2 bits).
    pub enum Dome {
        Off = 0 => "OFF",
        Door = 1 => "DOOR",
        On = 2 => "ON",
        /// Between positions or invalid.
        Invalid = 3 => "invalid",
    }
    fallback Invalid
}

wire_enum! {
    /// INTERCOOLER selector (3-position, 2 bits).
    pub enum Intercooler {
        Off = 0 => "OFF",
        Low = 1 => "LOW",
        High = 2 => "HIGH",
        /// Between positions or invalid.
        Invalid = 3 => "invalid",
    }
    fallback Invalid
}

wire_enum! {
    /// SEAT HEAT selectors (2 bits).
    pub enum SeatHeat {
        Off = 0 => "OFF",
        Lo = 1 => "LO",
        Med = 2 => "MED",
        Hi = 3 => "HI",
    }
    fallback Off
}

wire_enum! {
    /// LIGHTS switch (2 bits).
    pub enum Lights {
        Brt = 0 => "BRT",
        Dim = 1 => "DIM",
        /// TEST held.
        Test = 2 => "TEST",
        /// Not in the spec: between positions or invalid.
        Invalid = 3 => "invalid",
    }
    fallback Invalid
}

wire_enum! {
    /// SmartShunt link status (u8).
    pub enum ShuntLink {
        Ok = 0 => "OK",
        NoData = 1 => "no data from shunt",
        ShuntFault = 2 => "shunt reports a fault",
        /// Not in the spec: any undefined code.
        Unknown = 255 => "unknown",
    }
    fallback Unknown
}

wire_enum! {
    /// CLUS renderer health (u8).
    pub enum RendererHealth {
        Starting = 0 => "starting",
        Ok = 1 => "OK",
        /// Dropping frames.
        Degraded = 2 => "degraded",
        Stalled = 3 => "stalled",
        /// Not in the spec: any undefined code.
        Unknown = 255 => "unknown",
    }
    fallback Unknown
}

wire_enum! {
    /// HVAC internal mode (3 bits).
    pub enum HvacMode {
        Off = 0 => "Off",
        FanOnly = 1 => "FanOnly",
        Auto = 2 => "Auto",
        MaxCool = 3 => "MaxCool",
        MaxHeat = 4 => "MaxHeat",
        Defrost = 5 => "Defrost",
        /// Not in the spec: codes 6 and 7.
        Unknown = 7 => "unknown",
    }
    fallback Unknown
}

wire_enum! {
    /// Node ids. HEARTBEAT ID = 0x700 + id.
    pub enum Node {
        Eng = 1 => "ENG",
        Pwr = 2 => "PWR",
        Ovhd = 3 => "OVHD",
        Cnsl = 4 => "CNSL",
        Disp = 5 => "DISP",
        Hvac = 6 => "HVAC",
        Clus = 7 => "CLUS",
        /// Not a node: any undefined id.
        Unknown = 0 => "unknown",
    }
    fallback Unknown
}

impl Node {
    pub const ALL: [Node; 7] = [
        Node::Eng,
        Node::Pwr,
        Node::Ovhd,
        Node::Cnsl,
        Node::Disp,
        Node::Hvac,
        Node::Clus,
    ];

    pub const fn id(self) -> u8 {
        self.raw() as u8
    }

    pub const fn heartbeat_id(self) -> u16 {
        crate::ids::HEARTBEAT_BASE + self.raw() as u16
    }

    pub const fn name(self) -> &'static str {
        match self {
            Node::Eng => "ENG",
            Node::Pwr => "PWR",
            Node::Ovhd => "OVHD",
            Node::Cnsl => "CNSL",
            Node::Disp => "DISP",
            Node::Hvac => "HVAC",
            Node::Clus => "CLUS",
            Node::Unknown => "UNKNOWN",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undefined_codes_decode_to_fallback() {
        assert_eq!(Head::from_raw(3), Head::Invalid);
        assert_eq!(FrontWiper::from_raw(5), FrontWiper::Invalid);
        assert_eq!(CruiseState::from_raw(9), CruiseState::Unknown);
        assert_eq!(ResetReason::from_raw(9), ResetReason::Unknown);
        assert_eq!(HvacMode::from_raw(6), HvacMode::Unknown);
    }

    #[test]
    fn raw_round_trips_for_every_variant() {
        for &(raw, _) in ResetReason::VALUES {
            assert_eq!(ResetReason::from_raw(raw).raw(), raw);
        }
        for &(raw, _) in RearWiper::VALUES {
            assert_eq!(RearWiper::from_raw(raw).raw(), raw);
        }
    }

    #[test]
    fn as_u8_casts_give_wire_values() {
        assert_eq!(ResetReason::Unknown as u8, 15);
        assert_eq!(CruiseState::Unknown as u8, 255);
        assert_eq!(FrontWiper::Invalid as u8, 7);
        assert_eq!(Node::Hvac as u8, 6);
    }

    #[test]
    fn node_ids_match_spec() {
        let ids: Vec<(u8, u16)> = Node::ALL
            .iter()
            .map(|n| (n.id(), n.heartbeat_id()))
            .collect();
        assert_eq!(
            ids,
            [
                (1, 0x701),
                (2, 0x702),
                (3, 0x703),
                (4, 0x704),
                (5, 0x705),
                (6, 0x706),
                (7, 0x707)
            ]
        );
    }
}
