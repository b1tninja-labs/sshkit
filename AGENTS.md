# Instructions for coding agents

`sshkit` is a Rust workspace (edition 2024, MSRV 1.85): a sans-I/O SSH library with a shared protocol crate, a client
(`sshkit`) and a server (`sshdkit`). `PLAN.md` is the design, `ROADMAP.md` the obligation matrix and the open owner
decisions, `docs/sources.md` the sources. This file takes precedence over `D:\code\AGENTS.md` for work in this
project. Read `docs/layout.md` before adding modules.

**Scaffold only: nothing is implemented.** The Python project `D:\code\aiossh` is a separate implementation; do not
copy its RFC numbers (`docs/plan.md`).

## Commands

Run these from this directory; all must pass before a change is done.

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo doc --no-deps          # with RUSTDOCFLAGS=-D warnings

On a memory-tight machine add `-j1` and set `RUSTC_WRAPPER` empty. CI also builds for a target with no `std`.

## Invariants

1. **The matrix and the code agree.** `ROADMAP.md` rows are `Status | Obligation | Anchor | Test`. A row is `[ok]` only
   when the named test exists and would fail if the behaviour regressed. Open rows have `#[ignore]` stubs; fill them
   in, never delete them. `crates/sshkit-proto/tests/roadmap_rows.rs` checks this.
2. **No layout, number or name from memory.** RFCs through the `rfc_*` tools of `primarysource`, errata included;
   drafts and OpenSSH files as `docs/sources.md` records them. Read a section before building on it and add it there.
3. **Sans-I/O.** No socket, clock, file or entropy source in these crates.
4. **The peer is hostile, at both ends.** Check a length before allocating for it; bound everything read before
   authentication.
5. **No secret in a log, an error message or `Debug` output:** passwords, private keys, session keys.
6. **A host key is never accepted by default, and the server grants nothing by default.**
7. **No third-party dependency** (portfolio rule). Sibling first-party crates only, with the reason in the commit
   message (`ROADMAP.md`, D3).
8. **`unsafe` is forbidden** by the lint table.
9. Third-party implementations are not wrapped and not copied from. Reading one to find a fault in our reading of a
   document is allowed; the document stays the source of truth.

## Rules

- Never run `cargo fmt` or `cargo clippy --fix` outside this directory.
- Do not raise `rust-version` without updating `clippy.toml`, `docs/msrv.md` and CI together.
- Write scratch output outside the repository; never `git add -A`.
- A test that cannot fail is not a test: break the code once, watch it fail, revert.
- Commit messages carry no AI attribution trailer.
