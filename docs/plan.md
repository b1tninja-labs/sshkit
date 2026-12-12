# Portfolio position

Written by hand in the shape `projecthub shells generate` gives generated projects. `D:\code\PORTFOLIO.md` is the
authority on sequencing; `../ROADMAP.md` governs the work itself.

**Tier: not assigned. Wave: not assigned.** Registered 2026-12-12.

## Depends on

- Nothing declared today. `tlskit` for the cryptography is proposed (`../ROADMAP.md`, D3). What it has and lacks, by
  reading its source on 2026-12-12 (not by building against it):

  | SSH needs | In `tlskit` |
  |---|---|
  | X25519, ML-KEM-768, SHA-1, SHA-2, HMAC | yes (`x25519`, `mlkem`, `sha1`, `sha2`, `hmac`) |
  | AES-GCM; AES block for CTR | yes (`gcm`; `aes`, CTR itself is to be written over it) |
  | ChaCha20, Poly1305 | yes. The SSH construction uses a 64-bit nonce; `chacha20_block` takes 96 bits. With four zero octets in front the state is the same while the block counter fits 32 bits. Reasoned from the layout, not tested |
  | ECDSA and ECDH, P-256, P-384, P-521 | yes (`ecdsa`, `p256`, `p384`, `p521`) |
  | RSA verify and sign | yes (`rsa`) |
  | finite-field DH, group 14 | the arithmetic (`bignum`, `mod_exp_secret`); `ffdhe` holds the RFC 7919 groups, not the RFC 3526 ones |
  | Ed25519, Ed448 | **no** (D4) |
  | sntrup761 | **no** |
  | Blowfish, `bcrypt_pbkdf` | **no** |
  | zlib | **no**; compression is not planned |

## Relation to `aiossh`

`aiossh` is the Python client of the same protocol (sans-I/O state machines over `asyncio`; its interoperability note
records a handshake with OpenSSH 10.3 up to the key exchange, with no encryption, authentication or channels after
it). `sshkit` is a separate implementation, not a port: it shares the shape (transport first, the caller owns sockets
and trust) and nothing else. The two can be run against each other, which is a useful check and not third-party
evidence.

Its obligation research was read and **mostly could not be carried over**, because several citations in its
`ROADMAP.md`, `README.md` and `docs/rfc-map.md` (and in `projecthub`'s SSH shell data) do not match the documents:

| `aiossh` says | The document is (primarysource, 2026-12-12) |
|---|---|
| RFC 4419 is `chacha20-poly1305@openssh.com` | RFC 4419 is Diffie-Hellman group exchange; the cipher is `draft-ietf-sshm-chacha20-poly1305` |
| RFC 4432 is SHA-256 and SHA-512 data integrity | RFC 4432 is RSA key exchange; the MACs are RFC 6668 |
| RFC 5647 is `curve25519-sha256` | RFC 5647 is AES-GCM; `curve25519-sha256` is RFC 8731 |
| RFC 8308 is `rsa-sha2-256` and `-512` | RFC 8308 is extension negotiation; those are RFC 8332 |
| the RFC series does not define `ssh-ed25519` and `ssh-ed448` | RFC 8709 does |
| authentication methods: RFC 4254 (module table) | RFC 4252 |

Correcting `aiossh` is that project's work; nothing there was edited.

## Consumed by

Nothing yet. `lgc`, `aiogit` and `rdpkit` have been named as wanting an SSH transport; none has a dependency arrow.

## Sequencing rules

- Check `PORTFOLIO.md` before starting: at most two projects carry real effort at once.
- No server row before the client handshake (M2) is `[ok]`.
