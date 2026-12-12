# sshkit plan

Written 2026-12-12. The owner asked for a Rust SSH client library, and possibly a separate `sshdkit`.

## The problem

The Rust siblings have no SSH. A consumer that needs one today runs the OpenSSH binary or takes a third-party stack,
which the portfolio does not do.

## Shape

A sans-I/O protocol library: octets in, octets and events out, the caller supplies sockets, time, randomness, keys and
the trust decision. `no_std` + `alloc`, no `unsafe`, no third-party dependency.

## Split

**Recommendation: one repository, one workspace, three crates**: `sshkit-proto` (both ends), `sshkit` (client),
`sshdkit` (server). No separate `sshdkit` repository.

- SSH's two ends share most of the protocol: packets, ciphers, key exchange and rekeying, the authentication and
  channel messages, window accounting. The difference is who signs, who verifies and who decides.
- The siblings that have both ends keep them together: `tlskit` (server test peers beside the client), `rdpkit`,
  `wasihost` (protocol, host and client crates).
- Two repositories would need a third for the shared crate, or one depending on the other by path across checkouts,
  with a change to the protocol split over commits that CI cannot test together.
- The thing a separate repository would buy, that a client does not carry server code and a server has its own bar, a
  separate crate buys too.
- Moving `sshdkit` out later is cheap because it is already a crate with one dependency.

Against it: one issue list and one version for two audiences, and a server's security bar can be blurred by sharing a
repository. `ROADMAP.md` D6 states the bar.

## Not in scope

- SSH protocol version 1.
- A terminal emulator, a shell, running commands on a server (the caller does that), PAM, GSS-API.
- SCP. SFTP is later and separate (D7).
- An agent daemon; only the client side of the agent protocol.
- A second copy of the cryptography (D3).

## Ladder

| Rung | Ends with |
|---|---|
| M0 | scaffold, sources, matrix |
| M1 | wire types, identification, packets |
| M2 | key exchange with strict KEX; the client reaches SERVICE_ACCEPT |
| M3 | ciphers, rekeying, user authentication |
| M4 | channels; a command run against OpenSSH `sshd` |
| M5 | the server engine; the OpenSSH client runs a command against it |
| M6 | files (keys, `known_hosts`, `authorized_keys`), `keyboard-interactive`, limits |
| M7 | certificates, agent, forwarding |
| later | SFTP, `sntrup761`, ML-DSA keys once their drafts settle |

M2 needs a host key type. `ecdsa-sha2-nistp256` exists in `tlskit` today (row at M3, pull it forward if Ed25519 is
late); `ssh-ed25519` waits on D4.

## Threats

A hostile server or a hostile client: lengths before allocation, bounds on everything read before authentication,
strict KEX against sequence number manipulation, the tag checked before decryption where the cipher allows it,
constant-time comparison, no secret in an error or `Debug`, host keys never accepted silently. Not answered: a caller
that accepts every host key, or a compromised endpoint.
