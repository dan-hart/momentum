// SPDX-License-Identifier: AGPL-3.0-only
// Keep interface names available to distinguish tunnels from cellular CGNAT.
pub use if_addrs::get_if_addrs;
// Compile the pinned transport with the local networking backport.
include!(concat!(env!("OUT_DIR"), "/lib.rs"));
