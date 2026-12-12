//! A sans-I/O SSH client engine: the caller moves octets, supplies time and randomness, and decides which host
//! keys to trust.
//!
//! Scaffold only: nothing is implemented. `ROADMAP.md` lists what is owed.
#![no_std]

extern crate alloc;

pub use sshkit_proto as proto;
