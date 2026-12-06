//! Athena CAN bus message definitions.
//!
//! The single source of truth for every frame on the Athena bus: IDs, node
//! ids, and encode/decode for each message, following the "CAN message byte
//! layouts" appendix of the Athena Custom Controller Firmware Spec.
//!
//! `no_std` so firmware can use it; tests run on the host with `cargo test`.

#![cfg_attr(not(test), no_std)]
