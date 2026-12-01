# Native packet field catalog

This is stage-3 static evidence for the frozen original client and supplied
native server. It is not a live session specification. All offsets below are
from the beginning of a plaintext packet, including its four-byte header;
the transport's eight-byte direction marker is excluded. Integers are little
endian. Reports and raw inputs remain private.

The exact binaries and hashes are listed in [protocol.md](protocol.md).
REA 7.0.0 complete Function dossiers, including instructions, were saved under
`private-validation/protocol/static-client` and `static-server`. Address queries
inside constructors were resolved to their containing entry points.

## Redirect and admission are separate contexts

Client redirect handler **0x4e3f9b** reads packet words at offsets 4 and 8. A zero
first word selects login rejection; its error branches recognize second-word
values 1, 10, 11, 12, 20, 21 and 22, plus a fallback. A nonzero first word is
saved in global 0x56eecc and later passed into character creation.

The handler reads the endpoint string at offset 12 and calls connect with
literal **5816**. It does not read the port field at offset 28 in the lab's
32-byte type-1055 reply. That trailing port is emitted by the Rust account
fixture; do not infer its use by this original-client branch. Another redirect
handler exists at 0x4e42bf and remains to be reviewed before generalizing this
behavior to every configuration.

Before closing its account connection, this handler constructs a **28-byte
type-1052 account acknowledgement** via **0x4e3e81**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 28 |
| 2 | 2 | Type 1052 |
| 4 | 4 | Redirect identity word |
| 8 | 4 | Resource value read from res.dat, initially zero |
| 12 | 16 | NUL-terminated text; this caller supplies res.dat |

After connecting to the game endpoint it uses **0x4e3ef1** to construct a
different **28-byte type-1052 game admission**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 28 |
| 2 | 2 | Type 1052 |
| 4 | 4 | First redirect word / identity |
| 8 | 4 | Second redirect word / admission token |
| 12 | 2 | Protocol version; this caller passes 123 (0x7b) |
| 14 | 2 | Language bytes from GameDataSetQuery |
| 16 | 6 | Opaque client bytes supplied by 0x4e3de6; exact producer not yet traced |
| 22 | 2 | Not assigned by this constructor; retain as unknown |
| 24 | 4 | Resource value read from res.dat |

**123 is the native protocol value, not version.dat's patch number 5065.**
Server admission handler **0x4a1c20** checks a version below 123 and compares
two language bytes. Its decompiler misrecovers the function signature; field
reads were also checked in the instruction dossier. The complete parser/body
binding and native token admission policy still need review.

There is also a **28-byte type-1052 account IPC admission** handled by native
**0x4978c0**. The lab account fixture supplies identity/token/text `6 0` there.
It is neither of the two client messages above. A length and packet ID cannot
select the correct interpretation without connection role and session state.

## Character creation

Constructor **0x4cb666** writes **60 bytes, type 1001**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 60 |
| 2 | 2 | Type 1001 |
| 4 | 16 | Account field after helper 0x4eccb9 |
| 20 | 16 | Requested character name |
| 36 | 16 | Credential field after the same helper; redacted in reports |
| 52 | 2 | Appearance/body selection |
| 54 | 2 | Initial profession |
| 56 | 4 | Redirect identity saved in 0x56eecc |

Each fixed string is a native byte string with at most 15 non-NUL bytes.
Do not assume UTF-8 or reuse the account-login RC5 transform for these fields:
the creation helper's transform remains unverified.

Caller **0x4549a9** constructs body values 1003/1004 or 2001/2002 from the UI
selections. Its class selection pairs map to professions 100, 10, 40 and 20;
these are the values sent during creation, not promoted professions. This does
not yet prove every creation-result/error response or the transition to loading.

## Walking and general actions

Walk constructor **0x4dcad5** produces **12 bytes, type 1005**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 12 |
| 2 | 2 | Type 1005 |
| 4 | 4 | Actor identity |
| 8 | 1 | Direction byte; actual direction is byte modulo 8 |
| 9 | 1 | Movement mode byte |
| 10 | 2 | Not assigned by this constructor |

Caller **0x4a78af** adds eight times the result of helper 0x4ec40c(31,0)
to the facing byte, and selects mode 0 or 1 in different movement branches.
The upper five bits cannot be treated as an invalid direction. Wrapper
**0x4dcb44** also explicitly uses modulo 8 and forwards the packet to the
ordinary send path. Timing and remote/server walk handling remain separate.

General action constructors **0x4c0578** and **0x4c060c** produce **24 bytes,
type 1010**:

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 2 | Length 24 |
| 2 | 2 | Type 1010 |
| 4 | 4 | Timestamp; timeGetTime unless the second constructor gets an override |
| 8 | 4 | Actor identity |
| 12 | 4 | Action-specific data; second constructor writes low/high u16 values |
| 16 | 2 | X field |
| 18 | 2 | Y field |
| 20 | 2 | Facing/direction field |
| 22 | 2 | Action subtype |

Client receive handler **0x4c06dd** reads subtype at offset 22. Its subtype 74
branch loads a map using data at offset 12 and reads coordinates at 16/18.
Its subtype 133 branch reads destination coordinates from the low/high halves
of data at 12/14, rather than assuming 16/18 always hold the destination.
Caller 0x4a78af sends 133 through the packed constructor. Keep the raw data and
both coordinate pairs until each subtype's semantics are recovered. Unknown
subtypes are not malformed packets merely because this catalog lacks a name.

## Offline decoder and verification

The maintained Rust command is `inspect-packet`. It requires an explicit
`account-ack`, `admission`, `creation`, `walk` or `action` profile and exactly one
plaintext packet without its footer. It rejects mismatched type/length, every
incomplete prefix and unterminated fixed strings. Legacy text is represented
as hex bytes; the creation credential field is redacted. No sockets are opened.
The `account-ack` profile does not inspect or certify account IPC traffic.

```powershell
./scripts/windows/protocol.ps1 -Action Packet -Profile admission -InputPath private-validation/protocol/admission.bin -OutputPath private-validation/protocol/admission-report.json
```

```sh
bash scripts/linux/protocol.sh packet admission private-validation/protocol/admission.bin private-validation/protocol/admission-report.json
```

Independent byte-literal regression cases check endian order, distinct contexts,
full-width values, upper direction bits, native text bounds, and credential
redaction. These are synthetic vectors checked against static layouts, not a
captured successful game exchange. Every report states `fullSessionVerified:
false`. The next gates are negotiated-stream vectors, complete native admission
policy, world information/spawn packets, map transitions and reconnect sequence.

The 2026-11-30 follow-up passed all 87 workspace tests, formatting, Clippy with
warnings denied, the Windows MSVC type check and Windows GNU tools build.
Native CLI checks decoded synthetic admission and noisy-direction walk packets
and rejected a wrong packet type without producing a success report. Both
platform wrappers passed syntax checks. No VM session or server mutation was
performed for this field-catalog work.
