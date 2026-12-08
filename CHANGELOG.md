# Changelog

Any change to the wire format (an ID, DLC, field position, size, scale or
enum value) bumps the minor version and updates the spec appendix in the
same change.

## 0.1.1 — 2026-12-08

No wire-format change.

- `MessageDef::stale_after_ms()` and the `freshness` module: the spec's
  staleness rule (5 periods, minimum 500 ms; HVAC_CMD 1 s; on-change-only
  messages never stale), so every node and can-sim judge it the same way.
- `message_def(id)` looks up a message's definition by ID.

## 0.1.0 — 2026-12-07

First release. Implements every message in the "CAN message byte layouts"
appendix of the Athena Custom Controller Firmware Spec.

- Encode and decode for ENG_FAST, ENG_SLOW, SPEED, BATTERY, CRUISE_STATUS,
  OVHD_SWITCHES, OVHD_ANALOG, CNSL_INPUTS, DISP_EVENTS, DISP_TRIP,
  PWR_STATUS, PWR_CURRENTS, HVAC_CMD, HVAC_STATUS, CLUS_STATUS,
  CLUS_ATTITUDE and HEARTBEAT; `decode(id, data)` for any frame.
- Enums carry their wire values as discriminants.
- Event-counter and wrapping-total helpers for receivers.
- `docs/messages.md` and `athena.dbc` generated from the signal
  descriptions; tests fail when either is stale.
- Golden-frame test with expected bytes computed independently from the
  spec appendix.
- `no_std`; CI checks formatting, clippy, host tests and a riscv32imac build.
