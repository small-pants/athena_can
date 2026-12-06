# Athena CAN messages

Generated from the `athena-can` crate. Do not edit by hand: change the signal descriptions in `src/` and run `UPDATE_GENERATED=1 cargo test`.

Classic CAN 2.0B, 11-bit IDs, 500 kbit/s. Little-endian (Intel); start bit 0 is the least significant bit of byte 0. Physical value = raw × scale + offset. "Invalid" is the raw value meaning sensor fault or not available. Unlisted bits are reserved: sent as 0, ignored on receipt.

## 0x100 ENG_FAST

ENG · every 50 ms · DLC 8

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 16 | Boost | signed | 0.1 | 0 | kPa | 0x7FFF | Gauge pressure; negative = vacuum |
| 16 | 12 | IntakeAirTemp | unsigned | 0.1 | -50 | degC | 0xFFF |  |
| 28 | 12 | CoolantTemp | unsigned | 0.1 | -50 | degC | 0xFFF |  |
| 40 | 11 | EGT | unsigned | 1 | 0 | degC | 0x7FF |  |
| 51 | 13 | EngineSpeed | unsigned | 1 | 0 | rpm | 0x1FFF |  |

## 0x101 ENG_SLOW

ENG · every 200 ms · DLC 8

Bits 56-63 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 12 | IntercoolerWaterTemp | unsigned | 0.1 | -50 | degC | 0xFFF |  |
| 12 | 12 | OutsideAirTemp | unsigned | 0.1 | -50 | degC | 0xFFF |  |
| 24 | 10 | FuelLevel | unsigned | 0.1 | 0 | % | 0x3FF | 0-1000. Calibrated percentage; the 60 s average applies on DISP |
| 34 | 12 | FuelSenderRaw | unsigned | 1 | 0 | counts | 0xFFF | ADC counts 0-4094; DISP applies the calibration table |
| 46 | 1 | AuxFuelLowPressure | flag | 1 | 0 |  |  | 1 = pressure switch reads low |
| 47 | 1 | FaultBoostSensor | flag | 1 | 0 |  |  |  |
| 48 | 1 | FaultIntakeAirTemp | flag | 1 | 0 |  |  |  |
| 49 | 1 | FaultEGT | flag | 1 | 0 |  |  | Thermocouple open or shorted |
| 50 | 1 | FaultCoolantTemp | flag | 1 | 0 |  |  |  |
| 51 | 1 | FaultIntercoolerWaterTemp | flag | 1 | 0 |  |  |  |
| 52 | 1 | FaultOutsideAirTemp | flag | 1 | 0 |  |  |  |
| 53 | 1 | FaultFuelSender | flag | 1 | 0 |  |  | Out of range |
| 54 | 1 | FaultVehicleSpeed | flag | 1 | 0 |  |  |  |
| 55 | 1 | FaultEngineSpeed | flag | 1 | 0 |  |  |  |

## 0x102 SPEED

ENG · every 20 ms · DLC 6

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 16 | VehicleSpeed | unsigned | 0.01 | 0 | km/h | 0xFFFF | 0-655.34 km/h |
| 16 | 32 | SpeedPulseTotal | unsigned | 1 | 0 | pulses |  | Counts since ENG boot, wraps at 2^32; consumers use the wrapping difference between frames |

## 0x110 BATTERY

ENG · every 100 ms · DLC 7

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 16 | BatteryVoltage | unsigned | 0.001 | 0 | V | 0xFFFF |  |
| 16 | 16 | BatteryCurrent | signed | 0.1 | 0 | A | 0x7FFF | Positive = charging |
| 32 | 16 | StateOfCharge | unsigned | 0.1 | 0 | % | 0xFFFF | 0-1000 |
| 48 | 8 | ShuntLinkStatus | unsigned | 1 | 0 |  |  | 0 OK; 1 no data from shunt; 2 shunt reports a fault; 255 unknown |

## 0x120 CRUISE_STATUS

ENG · every 100 ms and on change · DLC 4

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | CruiseState | unsigned | 1 | 0 |  |  | 0 OFF; 1 ARMED; 2 ACTIVE; 3 OVERRIDE; 4 FAULT; 255 UNKNOWN |
| 8 | 8 | SetSpeed | unsigned | 1 | 0 | mph |  | 0 = none stored; shown on SPD |
| 16 | 1 | ResumableSpeedStored | flag | 1 | 0 |  |  | Drives the RES lamp |
| 20 | 4 | CancelCounter | unsigned | 1 | 0 |  |  | Event counter: +1 on every cancel, including brake; CNSL flashes CNCL once per step |
| 24 | 8 | FaultCode | unsigned | 1 | 0 |  |  | 0 none; 1 speed signal lost; 2 speed jumped more than 10 mph in 100 ms; 3 actuator not following target within 500 ms; 4 CNSL heartbeat stale; 5 ENG watchdog reset while ACTIVE; 255 unknown; Holds the last fault until ARM is cycled |

## 0x200 OVHD_SWITCHES

OVHD · every 50 ms and on change · DLC 6

Bits 29-31 and 44-47 reserved. The air-conditioning korries, FAN, TEMP and HVAC OFF are not in this frame: OVHD sends them as levels in HVAC_CMD.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 2 | Head | unsigned | 1 | 0 |  |  | 0 OFF; 1 LOW; 2 HIGH; 3 invalid |
| 2 | 1 | Tail | flag | 1 | 0 |  |  |  |
| 3 | 1 | FogFront | flag | 1 | 0 |  |  |  |
| 4 | 1 | FogRear | flag | 1 | 0 |  |  |  |
| 5 | 1 | DRL | flag | 1 | 0 |  |  | 1 AUTO, 0 OFF |
| 6 | 1 | DoorLights | flag | 1 | 0 |  |  | 1 ARM |
| 7 | 1 | EngineCutoff | flag | 1 | 0 |  |  | Sensed. 1 CUTOFF |
| 8 | 3 | FrontWiper | unsigned | 1 | 0 |  |  | 0 PARK; 1 INT; 2 LOW; 3 HIGH; 4 MIST; 7 invalid |
| 11 | 3 | RearWiper | unsigned | 1 | 0 |  |  | 0 PARK; 1 INT 1; 2 INT 2; 3 ON; 4 MIST; 7 invalid |
| 14 | 1 | WashFront | flag | 1 | 0 |  |  | 1 held |
| 15 | 1 | WashRear | flag | 1 | 0 |  |  | 1 held |
| 16 | 2 | FwdDome | unsigned | 1 | 0 |  |  | 0 OFF; 1 DOOR; 2 ON; 3 invalid |
| 18 | 2 | AftDome | unsigned | 1 | 0 |  |  | 0 OFF; 1 DOOR; 2 ON; 3 invalid |
| 20 | 2 | Intercooler | unsigned | 1 | 0 |  |  | 0 OFF; 1 LOW; 2 HIGH; 3 invalid |
| 22 | 1 | AuxFuel | flag | 1 | 0 |  |  |  |
| 23 | 1 | EngFan | flag | 1 | 0 |  |  | 1 ON (forced), 0 AUTO |
| 24 | 1 | WheelHeat | flag | 1 | 0 |  |  |  |
| 25 | 1 | MirrorHeat | flag | 1 | 0 |  |  |  |
| 26 | 1 | EngFireLamp | flag | 1 | 0 |  |  | Sensed. 1 FIRE lit |
| 27 | 1 | AgentSquibLamp | flag | 1 | 0 |  |  | Sensed. 1 lit |
| 28 | 1 | AgentDischLamp | flag | 1 | 0 |  |  | Sensed. 1 lit |
| 32 | 4 | PreheatPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 36 | 4 | ShorePwrEjectPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 40 | 4 | RearDefPressCounter | unsigned | 1 | 0 |  |  | Event counter |

## 0x201 OVHD_ANALOG

OVHD · every 100 ms · DLC 4

The TEMP set point travels only in HVAC_CMD.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | PanelLevel | unsigned | 1 | 0 |  |  | 0-255 |
| 8 | 8 | FloodLevel | unsigned | 1 | 0 |  |  | 0-255 |
| 16 | 8 | MapLevel | unsigned | 1 | 0 |  |  | 0-255 |
| 24 | 2 | Lights | unsigned | 1 | 0 |  |  | 0 BRT; 1 DIM; 2 TEST; 3 invalid |

## 0x210 CNSL_INPUTS

CNSL · every 50 ms and on change · DLC 5

Byte 0 bit 3 and byte 3 bits 4-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | ATArm | flag | 1 | 0 |  |  | 1 ARM |
| 1 | 1 | RearLock | flag | 1 | 0 |  |  | Sensed. 1 LOCK |
| 2 | 1 | BatteryKey | flag | 1 | 0 |  |  | Sensed. 1 ON |
| 4 | 2 | SeatHeatLeft | unsigned | 1 | 0 |  |  | 0 OFF; 1 LO; 2 MED; 3 HI |
| 6 | 2 | SeatHeatRight | unsigned | 1 | 0 |  |  | 0 OFF; 1 LO; 2 MED; 3 HI |
| 8 | 4 | SetPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 12 | 4 | ResPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 16 | 4 | CnclPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 20 | 4 | DoorsLockPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 24 | 4 | DoorsUnlockPressCounter | unsigned | 1 | 0 |  |  | Event counter |
| 32 | 8 | SpeedAdjustTotal | unsigned | 1 | 0 |  |  | Wraps 255 -> 0. +1/-1 per slow detent, +5/-5 per fast (clockwise positive); ENG takes the signed 8-bit wrapping difference from the last frame as the mph change |

## 0x220 DISP_EVENTS

DISP · on change · DLC 7

Byte 1 bits 4-7 reserved. Sent three times 20 ms apart on each change so a single lost frame doesn't drop an event (the counters make repeats harmless).

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 4 | TripAResetCounter | unsigned | 1 | 0 |  |  | Event counter |
| 4 | 4 | OdometerOffsetSetCounter | unsigned | 1 | 0 |  |  | Event counter |
| 8 | 4 | FuelCalStepCounter | unsigned | 1 | 0 |  |  | Event counter; one step per recorded calibration point |
| 16 | 32 | OdometerOffset | unsigned | 1 | 0 | m |  | The offset now stored |
| 48 | 8 | CalibrationPointIndex | unsigned | 1 | 0 |  |  | 0 = empty tank, 1-15 = steps recorded so far |

## 0x221 DISP_TRIP

DISP · every 1000 ms · DLC 8

Byte 0 is the multiplexer; each second DISP sends mux 0, 1 and 2 back to back. Unused bytes reserved. Displays convert to miles, mpg and gallons.

| Mux | Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| multiplexer | 0 | 8 | Mux | unsigned | 1 | 0 |  |  |  |
| 0 | 8 | 32 | TripADistance | unsigned | 1 | 0 | m |  |  |
| 0 | 40 | 24 | TripAElapsed | unsigned | 1 | 0 | s |  |  |
| 1 | 8 | 32 | Odometer | unsigned | 1 | 0 | m |  |  |
| 1 | 40 | 16 | TankAverage | unsigned | 0.01 | 0 | L/100km | 0xFFFF |  |
| 2 | 8 | 16 | Range | unsigned | 0.1 | 0 | km | 0xFFFF |  |

## 0x300 PWR_STATUS

PWR · every 100 ms · DLC 8

Channel numbering as the PWR channel list. Bit 63 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 2 | Ch1State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 2 | 2 | Ch2State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 4 | 2 | Ch3State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 6 | 2 | Ch4State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 8 | 2 | Ch5State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 10 | 2 | Ch6State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 12 | 2 | Ch7State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 14 | 2 | Ch8State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 16 | 2 | Ch9State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 18 | 2 | Ch10State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 20 | 2 | Ch11State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 22 | 2 | Ch12State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 24 | 2 | Ch13State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 26 | 2 | Ch14State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 28 | 2 | Ch15State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 30 | 2 | Ch16State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 32 | 2 | Ch17State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 34 | 2 | Ch18State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 36 | 2 | Ch19State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 38 | 2 | Ch20State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 40 | 2 | Ch21State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 42 | 2 | Ch22State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 44 | 2 | Ch23State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 46 | 2 | Ch24State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 48 | 2 | Ch25State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 50 | 2 | Ch26State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 52 | 2 | Ch27State | unsigned | 1 | 0 |  |  | 0 OFF; 1 ON; 2 AUTO-ON; 3 FAULT |
| 54 | 1 | ShorePowerConnected | flag | 1 | 0 |  |  | AC sensed at the inlet |
| 55 | 1 | BlockHeaterOn | flag | 1 | 0 |  |  |  |
| 56 | 1 | GlowActive | flag | 1 | 0 |  |  | Factory glow indicator (C130 pin 3) |
| 57 | 1 | FrontWiperParked | flag | 1 | 0 |  |  |  |
| 58 | 1 | RearWiperParked | flag | 1 | 0 |  |  |  |
| 59 | 1 | DriverDoorLocked | flag | 1 | 0 |  |  | From the actuator's position switch |
| 60 | 1 | AnyDoorOpen | flag | 1 | 0 |  |  | Four doors and tailgate |
| 61 | 1 | LeftFlasherOn | flag | 1 | 0 |  |  |  |
| 62 | 1 | RightFlasherOn | flag | 1 | 0 |  |  |  |

## 0x301 PWR_CURRENTS

PWR · every 500 ms · DLC 7

Byte 0 is the multiplexer m = 0-8; frame m carries channels 3m+1 to 3m+3. Each period PWR sends all nine frames back to back. Invalid (0xFFFF) = no current sense on that channel.

| Mux | Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| multiplexer | 0 | 8 | Mux | unsigned | 1 | 0 |  |  |  |
| 0 | 8 | 16 | Ch1Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 0 | 24 | 16 | Ch2Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 0 | 40 | 16 | Ch3Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 1 | 8 | 16 | Ch4Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 1 | 24 | 16 | Ch5Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 1 | 40 | 16 | Ch6Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 2 | 8 | 16 | Ch7Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 2 | 24 | 16 | Ch8Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 2 | 40 | 16 | Ch9Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 3 | 8 | 16 | Ch10Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 3 | 24 | 16 | Ch11Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 3 | 40 | 16 | Ch12Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 4 | 8 | 16 | Ch13Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 4 | 24 | 16 | Ch14Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 4 | 40 | 16 | Ch15Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 5 | 8 | 16 | Ch16Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 5 | 24 | 16 | Ch17Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 5 | 40 | 16 | Ch18Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 6 | 8 | 16 | Ch19Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 6 | 24 | 16 | Ch20Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 6 | 40 | 16 | Ch21Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 7 | 8 | 16 | Ch22Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 7 | 24 | 16 | Ch23Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 7 | 40 | 16 | Ch24Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 8 | 8 | 16 | Ch25Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 8 | 24 | 16 | Ch26Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |
| 8 | 40 | 16 | Ch27Current | unsigned | 0.01 | 0 | A | 0xFFFF |  |

## 0x400 HVAC_CMD

OVHD · every 100 ms and on change · DLC 4

All flags are the driver's selected states, not presses: OVHD toggles them and sends the result. Byte 2 bit 7 and byte 3 bits 2-3 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 16 | SetTemperature | signed | 0.01 | 0 | degC |  | OVHD sends 1556-2944 (60-85 degF); HVAC clamps to 1550-2950 |
| 16 | 1 | Off | flag | 1 | 0 |  |  | 1 = whole system off |
| 17 | 1 | Auto | flag | 1 | 0 |  |  |  |
| 18 | 1 | AC | flag | 1 | 0 |  |  |  |
| 19 | 1 | Recirc | flag | 1 | 0 |  |  |  |
| 20 | 1 | Defrost | flag | 1 | 0 |  |  |  |
| 21 | 1 | Upper | flag | 1 | 0 |  |  |  |
| 22 | 1 | Lower | flag | 1 | 0 |  |  |  |
| 24 | 2 | Fan | unsigned | 1 | 0 |  |  | 0 AUTO; 1 LOW; 2 MED; 3 HIGH |
| 28 | 4 | Sequence | unsigned | 1 | 0 |  |  | +1 every frame sent; staleness is judged on frame arrival, not on this |

## 0x401 HVAC_STATUS

HVAC · every 200 ms · DLC 8

Byte 4 bits 3 and 7, and byte 5 bit 7, reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 16 | CabinTemperature | signed | 0.01 | 0 | degC | 0x7FFF |  |
| 16 | 1 | OffApplied | flag | 1 | 0 |  |  |  |
| 17 | 1 | AutoApplied | flag | 1 | 0 |  |  |  |
| 18 | 1 | ACApplied | flag | 1 | 0 |  |  |  |
| 19 | 1 | RecircApplied | flag | 1 | 0 |  |  |  |
| 20 | 1 | DefrostApplied | flag | 1 | 0 |  |  |  |
| 21 | 1 | UpperApplied | flag | 1 | 0 |  |  |  |
| 22 | 1 | LowerApplied | flag | 1 | 0 |  |  |  |
| 23 | 1 | CompressorRunning | flag | 1 | 0 |  |  | Drives the A/C COMP annunciator |
| 24 | 8 | BlowerDuty | unsigned | 1 | 0 |  |  | 0-255 as actually applied |
| 32 | 1 | AuxFanRequest | flag | 1 | 0 |  |  | 1 while the compressor is on; PWR runs the fan in AUTO |
| 33 | 1 | CommandStaleHolding | flag | 1 | 0 |  |  | HVAC_CMD stale, last settings held |
| 34 | 1 | SafeDefaultActive | flag | 1 | 0 |  |  | Hold time expired, or booted without a command |
| 36 | 3 | InternalMode | unsigned | 1 | 0 |  |  | 0 Off; 1 FanOnly; 2 Auto; 3 MaxCool; 4 MaxHeat; 5 Defrost; 7 unknown |
| 40 | 1 | FaultPressureSwitchOpen | flag | 1 | 0 |  |  | Compressor locked out |
| 41 | 1 | FaultEvaporatorFreeze | flag | 1 | 0 |  |  |  |
| 42 | 1 | ColdEngineLockout | flag | 1 | 0 |  |  | Not a fault; reported so DISP can say why there is no heat |
| 43 | 1 | FaultCabinTempSensor | flag | 1 | 0 |  |  |  |
| 44 | 1 | FaultEvaporatorTempSensor | flag | 1 | 0 |  |  |  |
| 45 | 1 | FaultServoDriver | flag | 1 | 0 |  |  | PCA9685 |
| 46 | 1 | FaultADC | flag | 1 | 0 |  |  | ADS1115 |
| 48 | 16 | EvaporatorTemperature | signed | 0.01 | 0 | degC | 0x7FFF |  |

## 0x500 CLUS_STATUS

CLUS · every 200 ms · DLC 3

Byte 0 bits 3-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | ShutdownRequested | flag | 1 | 0 |  |  | CLUS has started its shutdown |
| 1 | 1 | ShutdownDone | flag | 1 | 0 |  |  | Safe for PWR to cut channel 27 |
| 2 | 1 | NightPaletteActive | flag | 1 | 0 |  |  |  |
| 8 | 8 | RendererHealth | unsigned | 1 | 0 |  |  | 0 starting; 1 OK; 2 degraded; 3 stalled; 255 unknown |
| 16 | 8 | FrameRate | unsigned | 1 | 0 | fps |  | Over the last second |

## 0x501 CLUS_ATTITUDE

CLUS · every 50 ms · DLC 6

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 16 | RoadGrade | signed | 0.01 | 0 | % | 0x7FFF | Positive = uphill |
| 16 | 16 | BodyRoll | signed | 0.01 | 0 | deg | 0x7FFF | Positive = right side down |
| 32 | 16 | Heading | unsigned | 0.01 | 0 | deg | 0xFFFF | 0-35999, magnetic, 0 = north |

## 0x701 HEARTBEAT_ENG

ENG · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |

## 0x702 HEARTBEAT_PWR

PWR · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |

## 0x703 HEARTBEAT_OVHD

OVHD · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |

## 0x704 HEARTBEAT_CNSL

CNSL · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |

## 0x705 HEARTBEAT_DISP

DISP · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |

## 0x706 HEARTBEAT_HVAC

HVAC · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |

## 0x707 HEARTBEAT_CLUS

CLUS · every 100 ms · DLC 8

Byte 1 bits 6-7 reserved.

| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 8 | NodeId | unsigned | 1 | 0 |  |  | Matches the ID's low byte |
| 8 | 2 | PowerState | unsigned | 1 | 0 |  |  | 0 PARKED; 1 IGNITION; 2 RUNNING; 3 CRANKING; PWR's value is authoritative; other nodes send the state they are acting on |
| 10 | 4 | ResetReason | unsigned | 1 | 0 |  |  | 0 power-on; 1 brown-out; 2 watchdog; 3 panic; 4 software request; 5 external reset pin; 6 deep-sleep wake; 15 unknown |
| 16 | 24 | Uptime | unsigned | 1 | 0 | s |  | Since boot; saturates at 0xFFFFFF |
| 40 | 8 | FirmwareMajor | unsigned | 1 | 0 |  |  |  |
| 48 | 8 | FirmwareMinor | unsigned | 1 | 0 |  |  |  |
| 56 | 8 | ActiveFaultCount | unsigned | 1 | 0 |  |  | Saturates at 255 |
