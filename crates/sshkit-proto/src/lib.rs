//! What both ends of an SSH connection share: wire types, the identification string, packets, key exchange,
//! and the authentication and connection messages. No I/O, clock or entropy source belongs in this crate.
//!
//! Scaffold only: nothing is implemented. `ROADMAP.md` lists what is owed.
#![no_std]

extern crate alloc;
