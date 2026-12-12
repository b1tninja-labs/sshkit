# sshkit

A sans-I/O SSH library in Rust, built from the published specifications: a shared protocol crate, a client and a
server. No third-party dependency, `no_std` + `alloc`, no `unsafe`.

**Status: scaffold, 2026-12-12. Nothing is implemented; it cannot connect to anything.** `publish = false`; local
repository, no remote.

| Crate | What it will hold |
|---|---|
| `crates/sshkit-proto` | wire formats and role-neutral protocol state |
| `crates/sshkit` | the client engine |
| `crates/sshdkit` | the server engine (a test peer until hardened) |

Read [PLAN.md](PLAN.md), [ROADMAP.md](ROADMAP.md), [docs/rfc-map.md](docs/rfc-map.md),
[docs/sources.md](docs/sources.md) and [docs/extras.md](docs/extras.md).

## Develop

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo doc --no-deps

Minimum supported Rust version: 1.85 (`docs/msrv.md`). Licence: Apache-2.0. Contributing: `CONTRIBUTING.md`.
