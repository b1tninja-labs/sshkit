# Sources to add to primarysource

What rows in `ROADMAP.md` need that the `primarysource` server did not serve on 2026-12-12. Nothing in `primarysource`
was changed. Its `primarysource_collections` listed 20 served collections; none holds SSH material outside the RFC
series.

## 1. Already takeable by an existing collection (an import, no code)

| Source | Address | Terms as read | Format | Rows | Command (not run) |
|---|---|---|---|---|---|
| IANA SSH Protocol Parameters | <https://www.iana.org/assignments/ssh-parameters/ssh-parameters.xml> (fetched; updated 2026-09-08) | CC0 1.0 for the protocol registries (`primarysource/docs/iana.md`, terms read 2026-11-13; not re-read) | XML | every algorithm and message number | `primarysource iana import ssh-parameters`; add it to `iana/catalogue.json` to keep it |
| Internet-Drafts in [sources.md](sources.md) | `https://www.ietf.org/archive/id/<name>.txt` (each fetched or reached) | per draft: BCP 78 and the IETF Trust Legal Provisions; the collection's volume-only placement (`primarysource/docs/draft.md`) | text | `kex.strict`, `cipher.*`, `hostkey.cert`, SFTP | `primarysource draft import draft-ietf-sshm-strict-kex draft-ietf-sshm-chacha20-poly1305 draft-miller-sshm-aes-gcm draft-ietf-sshm-cert draft-ietf-sshm-sshsig-format draft-ietf-sshm-hostkey-update draft-ietf-sshm-composite-sigs draft-sfluhrer-ssh-mldsa draft-ietf-secsh-filexfer-02 draft-ietf-secsh-filexfer-extensions` |

`draft-ietf-secsh-filexfer-02` is SFTP protocol version 3, the one <https://www.openssh.org/specs.html> says OpenSSH
implements; `-13` is a later, different version.

## 2. Needs a new collection: OpenSSH

No existing collection takes these: `gitdocs` is git's `Documentation/` only. The `c2sp` collection is the model
(named files at a pinned commit, each checked against a sha256).

Repository <https://github.com/openssh/openssh-portable> (a mirror of the OpenBSD sources), commit
`4b7c22698f82b390cd777d32204b286a5b7ce5d2` (2026-12-12). Raw address:
`https://raw.githubusercontent.com/openssh/openssh-portable/<commit>/<file>`. All were fetched.

Terms: `LICENCE` at that commit says all components are under a BSD licence or a freer one, and that there is no GPL
code. The `PROTOCOL*` files carry no notice of their own (no "copyright" line found); `sshd.8` and `ssh_config.5`
carry Tatu Ylonen's and BSD-style notices. Attribution and the notices should travel with the text. This is
information, not legal advice.

| File | Revision | sha256 | Format | Why a row needs it |
|---|---|---|---|---|
| `PROTOCOL` | 1.61 | `91b7534f158c66ae0a7d22454818c3cea7fb210c75b466145a184cc88ee2447a` | text | encrypt-then-MAC, AES-GCM names, strict KEX, public key lines |
| `PROTOCOL.key` | 1.4 | `8479c767aeb256e4b2465d23f96dd98998d4210f12c0c9b41bd0a6f1f2e6f17c` | text | `key.openssh_private`; the only definition of the format |
| `PROTOCOL.agent` | 1.26 | `1092c17faa25c715b2da4e43481e2c0359de1d15b81491866053e7212126d4c6` | text | `cli.agent` extensions over RFC 9987 |
| `PROTOCOL.sshsig` | 1.5 | `4085625b945ae59fac11232176ad5c1ae366684b281604420e396276ac447964` | text | `sigwire`, `keyproof` |
| `PROTOCOL.krl` | 1.7 | `4656a4e7cb213f8c1c29d4659852c6bd2f25dd3d111aa7ca76c485a2a31b2eae` | text | certificate revocation; `keyproof` |
| `PROTOCOL.u2f` | 1.28 | `9c55d6fd5659fdde5ba2684f1c7aaa46e64995003a19c84b2030c54c4f567ee0` | text | `sk-*` FIDO keys (no row yet) |
| `PROTOCOL.mux` | 1.14 | `fb3dead01961a8a5008222025357d193f1a5e2a15b8f36b0fd362245ca33d315` | text | no row; completeness |
| `sshd.8` | | `1947717ca8ab606811008e2a567d53833c7d0738d2fb933dceb1608e09647f7d` | mdoc | `known_hosts` and `authorized_keys` formats |
| `ssh_config.5` | | `f9c43182a49db6778e17bfca90b63753d8e72379ea9506a2dba00cc8ab4586a1` | mdoc | host pattern matching; no row yet |
| `LICENCE` | | `5bb5b160726ef5756e4f32fe95b35249c294962419650f48d05134b486d27ccb` | text | the terms |

Whether an existing `primarysource` reader handles mdoc was not checked.

`PROTOCOL.certkeys` is not in the tree at that commit: certificates are now `draft-ietf-sshm-cert`.

## 3. Needed later, terms not settled

| Source | Address | State | Needed for |
|---|---|---|---|
| `bcrypt_pbkdf.c` | `openssh-portable`, `openbsd-compat/bcrypt_pbkdf.c` (sha256 `37eb9b8c19d1090a144fcd601360038a56d5379a8f51d0f7d091d74a727a5e4c`) | fetched; ISC-style notice, Ted Unangst 2013. Source code, not a document: read for behaviour, do not copy | encrypted private keys |
| Provos and Mazieres, "A Future-Adaptable Password Scheme", USENIX 1999 | <https://www.usenix.org/legacy/events/usenix99/provos/provos.pdf> | reached (HTTP 200, PDF); contents and terms **unverified** | `bcrypt`; Blowfish itself needs a source too, **not identified** |
| Streamlined NTRU Prime submission | <https://ntruprime.cr.yp.to/nist/ntruprime-20201007.pdf> | reached (HTTP 200, PDF); contents and terms **unverified**; that it is the document RFC 9941 cites was not checked | `sntrup761x25519-sha512` |

## 4. Not needed or not looked for

- NIST and the other RFCs are already served.
- The Windows named pipe of the OpenSSH agent, and PuTTY's key file format, were **not researched**; neither has a row.
