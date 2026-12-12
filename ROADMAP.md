# sshkit roadmap: the obligation matrix and the open decisions

Written 2026-12-12. Rows are `Status | Obligation | Anchor | Test`, the grammar `projecthub sync` reads for Rust
projects; the row id leads the Obligation cell and the milestone closes it. `PLAN.md` holds scope and ladder,
`docs/sources.md` what was read.

- `[open]` not built; the named test is an `#[ignore]` stub, never deleted, moved to the owning module's tests when the
  row is built.
- `[ok]` the named test exists, passes, and was shown to fail when the behaviour was broken once.

An anchor is where to read, not proof that every word of the obligation was checked there: `docs/sources.md` says
which sections were read. Read the anchor and its errata before building a row.

## Obligations

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | `plan.matrix`: every row names a test that exists, open rows are `#[ignore]` stubs, done rows are not, and no stub lacks a row (M0) | `AGENTS.md` invariant 1 | `crates/sshkit-proto/tests/roadmap_rows.rs::roadmap_rows_match_the_tests` |
| [open] | `wire.types`: encode and decode `byte`, `boolean` (any non-zero reads true, only 0 or 1 is written), `uint32`, `uint64`, `string`, `mpint` (minimal two's complement) and `name-list`; truncated or hostile input is an error, never a panic or an allocation larger than the input (M1) | RFC 4251 5 | `crates/sshkit-proto/tests/roadmap_stubs.rs::wire_types` |
| [open] | `ident.exchange`: build and parse the identification string: at most 255 octets with CR LF, no NUL; the lines a server sends first are accepted up to a bound; the octets without CR LF are kept for the exchange hash (M1) | RFC 4253 4.2 | `crates/sshkit-proto/tests/roadmap_stubs.rs::ident_exchange` |
| [open] | `packet.frame`: frame and unframe binary packets: at least 4 padding octets, a total that is a multiple of the larger of the cipher block and 8, packets of 35000 octets accepted, an oversize length refused before anything is buffered for it (M1) | RFC 4253 6, 6.1 | `crates/sshkit-proto/tests/roadmap_stubs.rs::packet_frame` |
| [open] | `msg.generic`: DISCONNECT, IGNORE, DEBUG and UNIMPLEMENTED; an unrecognized message number is answered with UNIMPLEMENTED carrying its sequence number, in order (M1) | RFC 4253 11 | `crates/sshkit-proto/tests/roadmap_stubs.rs::msg_generic` |
| [open] | `kex.negotiate`: KEXINIT and algorithm selection, the wrong-guess packet discarded, no common algorithm is a disconnect, and the reserved field is hashed as received (M2) | RFC 4253 7.1; erratum 4533 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_negotiate` |
| [open] | `kex.derive`: the six keys and IVs from K, H and the session identifier, extended when longer than the hash; the session identifier does not change on re-exchange (M2) | RFC 4253 7.2 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_derive` |
| [open] | `kex.strict`: strict key exchange: the standard and pre-standard markers are not mixed, KEXINIT is the first packet, no other message passes during the first exchange, sequence numbers reset at NEWKEYS (M2) | draft-ietf-sshm-strict-kex-03 3 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_strict` |
| [open] | `kex.extinfo`: `ext-info-c` and `ext-info-s`, EXT_INFO at the permitted points, unknown extensions ignored whatever their octets (M2) | RFC 8308 2 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_extinfo` |
| [open] | `kex.curve25519`: `curve25519-sha256` (and its `@libssh.org` name): 32-octet public keys, an all-zero result aborts, K encoded as an mpint (M2) | RFC 8731 3, 3.1 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_curve25519` |
| [open] | `kex.mlkem768x25519`: `mlkem768x25519-sha256`: lengths checked before use, K is the hash of the two secrets, fed to derivation as a string (M2) | RFC 10042 2.1 to 2.5; errata 9159, 9160 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_mlkem768x25519` |
| [open] | `kex.group14`: `diffie-hellman-group14-sha256` with the peer value range-checked; IANA marks it MUST (M2) | RFC 4253 8; RFC 8268; RFC 3526; RFC 9142 4 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_group14` |
| [open] | `cipher.chacha20poly1305`: the `chacha20-poly1305` construction under both names: two keys, the sequence number as nonce, the length decrypted first, the tag checked before the payload is decrypted (M3) | draft-ietf-sshm-chacha20-poly1305-04 6, 7 | `crates/sshkit-proto/tests/roadmap_stubs.rs::cipher_chacha20poly1305` |
| [open] | `cipher.aesgcm`: AES-GCM packets with the invocation counter, offered under the names deployed peers use, with no MAC negotiated (M3) | RFC 5647 7; draft-miller-sshm-aes-gcm-01 2; OpenSSH PROTOCOL 1.6 | `crates/sshkit-proto/tests/roadmap_stubs.rs::cipher_aesgcm` |
| [open] | `cipher.aesctr_hmac`: `aes*-ctr` with `hmac-sha2-256` and `-512`, in the RFC order and the encrypt-then-MAC order (M3) | RFC 4344 4; RFC 6668 2; OpenSSH PROTOCOL 1.5 | `crates/sshkit-proto/tests/roadmap_stubs.rs::cipher_aesctr_hmac` |
| [open] | `kex.rekey`: either side re-exchanges under the current keys; the engine asks for one before the packet and block limits and at the caller's time limit (M3) | RFC 4253 9; RFC 4344 3 | `crates/sshkit-proto/tests/roadmap_stubs.rs::kex_rekey` |
| [open] | `hostkey.ed25519`: `ssh-ed25519` public keys and signatures, encoded, parsed and verified (M2) | RFC 8709 4 to 7 | `crates/sshkit-proto/tests/roadmap_stubs.rs::hostkey_ed25519` |
| [open] | `hostkey.ecdsa`: `ecdsa-sha2-nistp256`, `384` and `521` keys and signatures, the point validated (M3) | RFC 5656 3.1 | `crates/sshkit-proto/tests/roadmap_stubs.rs::hostkey_ecdsa` |
| [open] | `hostkey.rsa_sha2`: `rsa-sha2-256` and `rsa-sha2-512` over the `ssh-rsa` key format; SHA-1 `ssh-rsa` signatures are refused (M3) | RFC 8332 3 | `crates/sshkit-proto/tests/roadmap_stubs.rs::hostkey_rsa_sha2` |
| [open] | `auth.codec`: authentication messages for `none`, `publickey`, `password` and `keyboard-interactive`, with the message number 60 and 61 meanings chosen by the method in progress (M3) | RFC 4252 5 to 8; RFC 4256 3 | `crates/sshkit-proto/tests/roadmap_stubs.rs::auth_codec` |
| [open] | `auth.signdata`: the exact octets a `publickey` signature covers, with the same algorithm name inside and outside the signature (M3) | RFC 4252 7; RFC 8332 3.2 | `crates/sshkit-proto/tests/roadmap_stubs.rs::auth_signdata` |
| [open] | `chan.codec`: channel, channel request and forwarding messages (M4) | RFC 4254 5 to 7 | `crates/sshkit-proto/tests/roadmap_stubs.rs::chan_codec` |
| [open] | `chan.window`: window and maximum packet accounting in both directions, never above 2^32 - 1; which count erratum 3878 asks for is decision D8 (M4) | RFC 4254 5.2; erratum 3878 | `crates/sshkit-proto/tests/roadmap_stubs.rs::chan_window` |
| [open] | `chan.lifecycle`: open, confirmation or failure with reason, EOF, CLOSE answered once, a number reused only after both CLOSE messages (M4) | RFC 4254 5.1, 5.3 | `crates/sshkit-proto/tests/roadmap_stubs.rs::chan_lifecycle` |
| [open] | `chan.global`: global requests answered in order, and never answered when no reply was asked for (M4) | RFC 4254 4; erratum 8764 | `crates/sshkit-proto/tests/roadmap_stubs.rs::chan_global` |
| [open] | `key.public_formats`: the one-line public key form and the RFC 4716 file form (M6) | RFC 4716; OpenSSH PROTOCOL 5.1 | `crates/sshkit-proto/tests/roadmap_stubs.rs::key_public_formats` |
| [open] | `key.openssh_private`: read `openssh-key-v1` private keys, unencrypted and `bcrypt` encrypted; secrets are cleared on drop and absent from `Debug` (M6) | OpenSSH PROTOCOL.key | `crates/sshkit-proto/tests/roadmap_stubs.rs::key_openssh_private` |
| [open] | `hostkey.cert`: parse and verify SSH certificates: type, validity, principals, critical options, signature (M7) | draft-ietf-sshm-cert-02 | `crates/sshkit-proto/tests/roadmap_stubs.rs::hostkey_cert` |
| [open] | `cli.handshake`: a client engine from identification to SERVICE_ACCEPT: octets in, octets and events out, randomness and time from the caller (M2) | RFC 4253 4.2, 7, 10 | `crates/sshkit/tests/roadmap_stubs.rs::cli_handshake` |
| [open] | `cli.hostkey`: the signature over the exchange hash is verified and the caller is asked to accept the host key; no answer means no connection (M2) | RFC 4251 4.1; RFC 4253 8 | `crates/sshkit/tests/roadmap_stubs.rs::cli_hostkey` |
| [open] | `cli.publickey`: `publickey` authentication with a signer the caller supplies, the algorithm picked from `server-sig-algs` (M3) | RFC 4252 7; RFC 8308 3.1; RFC 8332 3.2 | `crates/sshkit/tests/roadmap_stubs.rs::cli_publickey` |
| [open] | `cli.password`: `password` authentication, sent only under encryption, never logged or shown by `Debug` (M3) | RFC 4252 8 | `crates/sshkit/tests/roadmap_stubs.rs::cli_password` |
| [open] | `cli.session`: a session channel: exec, shell, subsystem, pseudo-terminal, environment, stderr and exit status (M4) | RFC 4254 6 | `crates/sshkit/tests/roadmap_stubs.rs::cli_session` |
| [open] | `cli.interop`: a hand-run or opted-in test against OpenSSH `sshd` runs a command and reads its exit status, with the version recorded (M4) | RFC 4253; RFC 4252; RFC 4254 | `crates/sshkit/tests/roadmap_stubs.rs::cli_interop` |
| [open] | `cli.kbdint`: `keyboard-interactive` prompts handed to the caller, control characters filtered (M6) | RFC 4256 3 | `crates/sshkit/tests/roadmap_stubs.rs::cli_kbdint` |
| [open] | `cli.known_hosts`: match a host against `known_hosts` text, including hashed names and revoked and CA markers; a changed key is a refusal, not a prompt (M6) | OpenSSH sshd.8 SSH_KNOWN_HOSTS FILE FORMAT | `crates/sshkit/tests/roadmap_stubs.rs::cli_known_hosts` |
| [open] | `cli.forward`: `direct-tcpip` and `forwarded-tcpip`; a forwarded channel nobody requested is refused (M7) | RFC 4254 7 | `crates/sshkit/tests/roadmap_stubs.rs::cli_forward` |
| [open] | `cli.agent`: speak the agent protocol: list identities and sign; the agent transport is the caller's (M7) | RFC 9987 | `crates/sshkit/tests/roadmap_stubs.rs::cli_agent` |
| [open] | `srv.handshake`: a server engine through key exchange, signing with a host key the caller supplies (M5) | RFC 4253 4.2, 7, 10 | `crates/sshdkit/tests/roadmap_stubs.rs::srv_handshake` |
| [open] | `srv.auth`: nothing is granted before the caller's policy says so; attempts and elapsed time are bounded; unknown and known users answer alike (M5) | RFC 4252 4, 5.1, 7 | `crates/sshdkit/tests/roadmap_stubs.rs::srv_auth` |
| [open] | `srv.channels`: only channel types and requests the caller accepts succeed; the library runs nothing itself (M5) | RFC 4254 5.1, 6 | `crates/sshdkit/tests/roadmap_stubs.rs::srv_channels` |
| [open] | `srv.interop`: a hand-run or opted-in test in which the OpenSSH client authenticates and runs one command (M5) | RFC 4253; RFC 4252; RFC 4254 | `crates/sshdkit/tests/roadmap_stubs.rs::srv_interop` |
| [open] | `srv.authorized_keys`: parse `authorized_keys` lines and their options; an option that is not understood rejects the line (M6) | OpenSSH sshd.8 AUTHORIZED_KEYS FILE FORMAT | `crates/sshdkit/tests/roadmap_stubs.rs::srv_authorized_keys` |
| [open] | `srv.limits`: memory and work before authentication are bounded per connection, and a peer that stalls can be dropped by the caller's clock (M6) | RFC 4253 6.1; RFC 4252 4 | `crates/sshdkit/tests/roadmap_stubs.rs::srv_limits` |

## Open decisions for the owner

- **D1, names.** `sshkit`, `sshdkit` and `sshkit-proto` answered 404 on the crates.io API on 2026-12-12. **`sshkit` is
  taken on PyPI** (0.1.8, an unrelated SSH tool) and a RubyGems `sshkit` exists. Trademarks were not checked. Nothing is
  published until this is decided.
- **D2, one repository or two.** The scaffold is one workspace with the server in the `sshdkit` crate
  (`PLAN.md`, "Split"). Say so if `sshdkit` should be its own repository.
- **D3, where the cryptography comes from.** `tlskit` (`no_std`, no dependency) already has X25519, ML-KEM, SHA-2,
  HMAC, AES, AES-GCM, ChaCha20, Poly1305, ECDSA and ECDH over the three NIST curves, RSA and big integers
  (`docs/plan.md`). Proposed: depend on it by path. That makes CI check out a sibling repository. The alternative is a
  shared crypto crate split out of `tlskit`. No dependency is declared until this is decided.
- **D4, Ed25519.** No Rust sibling implements it (`tlskit` recognises the code point only; its own D7). It blocks
  `hostkey.ed25519` and, against most deployed servers, `publickey` with the common user key. Proposed: build it in
  `tlskit`.
- **D5, legacy algorithms.** Proposed: no SHA-1 key exchange or MAC, no SHA-1 `ssh-rsa`, no CBC, no `ssh-dss`, no
  `none`. RFC 4253 marks some of these REQUIRED, so this is a stated departure, not an oversight. A lab peer that
  speaks only those (old network gear) would need an explicit opt-in, as `tlskit` has for TLS 1.0.
- **D6, the server's bar.** Proposed: `sshdkit` stays a test peer, as `tlskit`'s servers are, until `srv.limits` and a
  fuzzing campaign exist.
- **D7, SFTP.** Only drafts exist, and OpenSSH implements the old version 3 one. Proposed: a later `sshkit-sftp` crate
  in this workspace; not in this matrix.
- **D8, window accounting.** Verified erratum 3878 says the window is reduced by the data length including its length
  field. Before `chan.window` is built, observe what OpenSSH does and choose; record the choice here.
- **D9, tier and wave.** Unassigned. `PORTFOLIO.md` allows two projects with real effort at once.
