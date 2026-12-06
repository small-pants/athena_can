# athena-can

CAN message definitions for Athena, a 1985 Mercedes 300TD (W123) restomod:
IDs, node ids, and encode/decode for every frame on the bus. It implements the
"CAN message byte layouts" appendix of the Athena Custom Controller Firmware
Spec, and is shared by every node's firmware (including `athena_hvac`) so they
all agree on the bits.

- **[docs/messages.md](docs/messages.md):** every message and field, as tables.
- **[athena.dbc](athena.dbc):** the same, for SavvyCAN, can-sim and other CAN tools.

Both are generated from the signal descriptions in `src/`, so they can't drift
from the code. A test fails if either is out of date. After changing a
layout, regenerate them:

```sh
UPDATE_GENERATED=1 cargo test
```

## Using it

The crate is `no_std`, so firmware can depend on it directly. Each message is
a struct with `encode() -> Frame` and `decode(&[u8])`, and
`athena_can::decode(id, data)` decodes any frame by ID. Fields that can be
invalid (sensor fault or not available) are `Option`s. `events::EventCounter`
and `events::WrappingTotal` implement the spec's rules for receiving event
counters.

```rust
use athena_can::hvac::HvacCmd;

let cmd = HvacCmd::decode(frame_data)?;
```

## Tests

Run on a PC:

```sh
cargo test
```

They round-trip every message, check every field's bit position against the
spec, fail if two messages share an ID or two fields overlap, and check the
generated files are current.
