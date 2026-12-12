# Crate layout

A Cargo workspace. The root `Cargo.toml` holds shared package metadata and the lint table; each member lives in
`crates/<name>/` and inherits both with `workspace = true`. `sshkit` and `sshdkit` depend on `sshkit-proto` and
re-export it as `proto`. Neither depends on the other.

| Crate | std | Depends on | Holds |
|---|---|---|---|
| `sshkit-proto` | `no_std` + `alloc` | nothing yet (D3) | wire types, identification, packets, ciphers, key exchange, host keys, authentication and channel messages, channel accounting |
| `sshkit` | `no_std` + `alloc` | `sshkit-proto` | the client engine |
| `sshdkit` | `no_std` + `alloc` | `sshkit-proto` | the server engine |

- Keep `lib.rs` to module declarations and re-exports.
- Role-neutral code goes in `sshkit-proto`; a role crate holds only what one end does.
- Sockets, clocks, entropy, files, agents' pipes and the CLI are not in these crates. When an I/O adapter is written it
  is a fourth, `std` crate, as `tlskit-io` is.
- Integration tests live in `tests/` and use only the public API. A test a matrix row names is a top-level function.
  `tests/roadmap_stubs.rs` holds the `#[ignore]` stubs of open rows; a stub moves to its module's test file when the
  row is built, and the row's Test cell moves with it. `sshkit-proto/tests/roadmap_rows.rs` checks this.
- Client-against-server tests go in `sshdkit/tests` with `sshkit` as a development dependency.
