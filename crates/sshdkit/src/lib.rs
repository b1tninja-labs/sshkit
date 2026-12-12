//! A sans-I/O SSH server engine: the caller owns the sockets, the host keys, the account database and whatever
//! a session runs.
//!
//! Scaffold only: nothing is implemented. It is a test peer for `sshkit` until the hardening rows of
//! `ROADMAP.md` say otherwise, and is not to be exposed to a network.
#![no_std]

extern crate alloc;

pub use sshkit_proto as proto;
