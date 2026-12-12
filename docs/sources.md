# Sources

Read 2026-12-12. No specification text is held in this repository. Labels:

- **primarysource**: read as document text through the `primarysource` tools.
- **fetched**: the raw file was downloaded and the named parts read.
- **web-read**: fetched with a tool that converts the page and answers a question about it with a small model; a
  summary, not the raw text.
- **reached**: the address answered; the content was not read.

## RFCs

[rfc-map.md](rfc-map.md) (primarysource).

## Internet-Drafts

None is stored in `primarysource` yet (`draft_list` on 2026-12-12 held no SSH draft), so these were **fetched** from
`https://www.ietf.org/archive/id/<name>.txt`. A draft is work in progress: check for a newer revision before building
on it.

| Draft | Date | Read | Use here |
|---|---|---|---|
| draft-ietf-sshm-strict-kex-03 | 2026-11-17 | 3.1 to 3.2 | `kex.strict` |
| draft-ietf-sshm-chacha20-poly1305-04 | 2026-05-26 | 6, 7, 8 | `cipher.chacha20poly1305` |
| draft-miller-sshm-aes-gcm-01 (expired 2026-05-14) | 2025-11-10 | 1, 2 (opening) | `cipher.aesgcm` |
| draft-ietf-sshm-cert-02 | 2026-11-17 | abstract | `hostkey.cert` |
| draft-ietf-sshm-sshsig-format-00 | 2026-11-17 | headings | not planned here |
| draft-ietf-sshm-hostkey-update-00 | 2026-04-05 | front matter | not planned yet |
| draft-ietf-sshm-composite-sigs-01 | 2026-11-17 | front matter | watch: ML-DSA composite keys |
| draft-sfluhrer-ssh-mldsa-08 | 2026-08-28 | front matter | watch: `ssh-mldsa-*` |
| draft-harrison-mlkem-ssh-01 (expired) | 2025-02-18 | front matter | pure ML-KEM; not planned |
| draft-ietf-secsh-filexfer-02, -13 (expired) | 2001, 2006 | front matter | SFTP, D7 |
| draft-ietf-secsh-filexfer-extensions-00 | | reached | SFTP, D7 |
| draft-miller-secsh-compression-delayed-00, draft-miller-secsh-umac-01 | 2006, 2007 | front matter | not planned |

## IANA

`ssh-parameters` (updated 2026-09-08) is **not imported** in `primarysource`; it was **fetched** as XML from
<https://www.iana.org/assignments/ssh-parameters/ssh-parameters.xml>, and the key exchange, cipher, MAC, public key,
extension and message number registries read. The IANA "implement" column marks `diffie-hellman-group14-sha256` MUST,
`curve25519-sha256` and `mlkem768x25519-sha256` SHOULD.

## OpenSSH

| Source | Label | Used for |
|---|---|---|
| <https://www.openssh.org/specs.html> | fetched | which documents OpenSSH implements |
| `openssh-portable` at `4b7c22698f82b390cd777d32204b286a5b7ce5d2` | fetched (`PROTOCOL` 1.5 and section headings, `PROTOCOL.agent`, `PROTOCOL.key`, `PROTOCOL.sshsig` opening; `sshd.8` headings) | rows anchored to OpenSSH files |

Addresses, licences and hashes: [extras.md](extras.md).

## Microsoft

`openspecs_search` for "SSH", "SSH public key" and "OpenSSH" found no Open Specification of an SSH protocol or
extension. Nothing Microsoft is a source here.

## Prior work in this workspace

`aiossh` (Python), `sigwire` (`sigwire/ssh.py`, SSH public keys and SSHSIG) and `keyproof` (pins of `PROTOCOL.krl`
and `PROTOCOL.sshsig`). See [plan.md](plan.md) for what was and was not carried over from `aiossh`.
