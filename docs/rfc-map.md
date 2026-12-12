# RFC spine

Status read from the `primarysource` RFC collection (`rfc_browse` of subject `ssh`, `rfc_info` where an "updated by" or
errata count is given) on 2026-12-12. All listed documents are current. "Read" says which sections were read for this
scaffold; "outline" means section numbers only, no text. Errata not mentioned were not checked.

## Core

| RFC | Title | Status | Read | Errata, updates |
|---|---|---|---|---|
| 4251 | SSH Protocol Architecture | Proposed Standard | outline; 4.1, 5 | none; updated by 8308, 9141 |
| 4252 | SSH Authentication Protocol | Proposed Standard | outline; 4, 5.1, 7 | 1 verified (section 8); updated by 8308, 8332 |
| 4253 | SSH Transport Layer Protocol | Proposed Standard | outline; 4.2, 6 to 6.3 (opening), 7.1, 7.2, 9, 11 | 3 verified (5.3, 7.1, 12); updated by 6668, 8268, 8308, 8332, 8709, 8758, 9142 |
| 4254 | SSH Connection Protocol | Proposed Standard | outline; 5.1 to 5.3 | 3 verified (4, 5.1, 5.2); updated by 8308 |
| 4250 | SSH Assigned Numbers | Proposed Standard | info only | none; updated by 8268, 9142, 9519 |

## Algorithms and key exchange

| RFC | Title | Status | Read | Use here |
|---|---|---|---|---|
| 4344 | Transport Layer Encryption Modes | Proposed Standard | outline; 3 | `aes*-ctr`, rekey limits |
| 5647 | AES Galois Counter Mode | Informational | outline | AES-GCM packets; its negotiation is superseded in practice (`extras.md`) |
| 6668 | SHA-2 Data Integrity | Proposed Standard | outline; 2 | `hmac-sha2-256`, `-512` |
| 5656 | Elliptic Curve Algorithm Integration | Proposed Standard | outline; 4 (start) | `ecdsa-sha2-*`, `ecdh-sha2-*` |
| 8731 | Curve25519 and Curve448 key exchange | Proposed Standard | 3, 3.1 | `curve25519-sha256` |
| 10042 | PQ/T hybrid key exchange with ML-KEM | Informational, 2026-08 | outline; 2.1, 2.4; errata | `mlkem768x25519-sha256` |
| 9941 | sntrup761x25519-sha512 | Informational, 2026-04 | outline; 3 | later: needs sntrup761 |
| 8268 | More MODP DH groups | Proposed Standard | info only | group 14 to 18 with SHA-2 |
| 3526 | MODP groups for IKE | Proposed Standard | info only | the group 14 prime |
| 4419 | DH Group Exchange | Proposed Standard | info only | not planned |
| 8270 | Minimum DH modulus 2048 | Proposed Standard | info only | floor |
| 9142 | KEX recommendations | Proposed Standard | 4 (heading; the table was read as the IANA registry); errata | what to offer |
| 8758 | Deprecating RC4 | BCP | info only | not offered |

## Keys, extensions, authentication

| RFC | Title | Status | Read | Use here |
|---|---|---|---|---|
| 8709 | Ed25519 and Ed448 public keys | Proposed Standard | outline | `ssh-ed25519` |
| 8332 | RSA keys with SHA-256 and SHA-512 | Proposed Standard | outline; 3.2 | `rsa-sha2-*` |
| 8308 | Extension Negotiation | Proposed Standard | 2 | `ext-info-*`, `server-sig-algs` |
| 4256 | keyboard-interactive | Proposed Standard | outline | authentication method |
| 4716 | Public Key File Format | Informational | info only | key files |
| 9987 | SSH Agent Protocol | Proposed Standard, 2026-05 | outline | agent client |
| 9519 | SSH registry policy update | Proposed Standard | info only | registries are Expert Review |

## Listed, no row yet

4255 and 6594 (SSHFP records), 4335 (break), 4345 (Historic arcfour), 4432 (RSA key exchange), 4462 and 8732
(GSS-API), 4819 and 7076 (public key subsystem), 6187 (X.509 keys), 6242 (NETCONF over SSH), 8160 (IUTF8 mode),
9212 (CNSA profile), 9644 (YANG).

## Primitives

Used through `tlskit` if `ROADMAP.md` D3 is accepted; their RFCs (7748, 8032, 8439, 8017, 2104, 6979) and NIST
documents (FIPS 180-4, 186-5, 197, 203; SP 800-38A, 800-38D) are read there or through the `nist_*` tools. None was
re-read for this scaffold.
