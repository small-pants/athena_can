# athena-can

CAN message definitions for Athena, a 1985 Mercedes 300TD (W123) restomod:
IDs, node ids, and encode/decode for every frame on the bus. It follows the
"CAN message byte layouts" appendix of the Athena Custom Controller Firmware
Spec, and is shared by every node's firmware (including `athena_hvac`) so they
all agree on the bits.

The crate is `no_std`. Run its tests on a PC:

```sh
cargo test
```
