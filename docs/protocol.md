# Original 5065 protocol investigation

Stage 3 is in progress. The current approach prioritizes offline REA analysis
of the supplied client and native game server. The [online client](online-client.md)
now uses shared Rust transport and defaults to real login. Native admission
through user-info and initial equipment/map synchronization is observed. The
native movement probes now verify walk/run/jump position round trips. Ordinary
static NPCs and local movement are implemented; full gameplay remains pending.

The [native packet field catalog](protocol-packets.md) now records redirect
handling, both client type-1052 contexts, user information, 60-byte character creation, 12-byte
walking and 24-byte general actions. `inspect-packet` checks these plaintext
layouts offline. Full session validation remains pending.

## Authorities and evidence

| Input | Identity / role |
| --- | --- |
| assets/5065/Conquer.exe | SHA-256 97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89; original client |
| references/conquer/TQServer/GameServer/MsgServer.exe | SHA-256 38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351; native game server |
| Native GameServer/dh.pem and shell.ini | Supplied public DH parameters and mode selection |
| private-validation/protocol/static-client, static-server | Complete REA 7.0.0/Ghidra 12.2 results; exact image identity is in filenames |
| private-validation/server-lab/interactive01/game-wire-* | Earlier isolated relay greetings; these stalled attempts contain no client game reply |
| Emulator sources | Secondary hypotheses; never override contrary original-binary evidence |

Some optimized x86 functions have incorrectly reconstructed signatures, stack
variables and call arguments. Pseudocode alone cannot establish disputed offsets;
check instructions and matching callers. A query inside a function can resolve
to its containing function, rather than a new function at the queried address.
Use Xrefs for address references; Trace performs a literal search and an address
string can return no matches.

## Recovered bootstrap structure

The original client handler is at 0x004e34ce; its field reader is at 0x004e3ab5.
The native server greeting builder is at 0x004953e5.

The greeting uses Blowfish CFB64 with initial key `DR654dt34trg4UI6`, an all-zero
eight-byte feedback register and index zero. It is a separate exchange envelope,
not an ordinary game packet with the normal two-byte length/type header.

| Decrypted offset | Meaning |
| --- | --- |
| 0..10 | Eleven prefix bytes |
| 11..14 | Little-endian u32 length; complete envelope length is this value + 11 |
| 15 onward | u32 length followed by junk bytes |
| Following fields | Two u32-length-prefixed eight-byte IV fields |
| Even junk length | Explicit length-prefixed ASCII-hex P, G, then public key |
| Odd junk length | Public key only; client supplies its embedded P/G |
| Final eight bytes | TQServer marker |

The client checks a declared length from 12 through 1024 before accepting the
complete greeting. The Rust research parser additionally bounds every slice and
field; it does not reproduce native out-of-bounds reads or permissive parsing.

The native server makes junk-length parity agree with DHParamType. In the
supplied configuration mode 2 includes P/G from dh.pem. That prime starts
`C87E3BD3B770698E` and differs from the client's embedded default starting
`E7A69EBDF105F2A6`. The saved 359-byte greeting's P was compared with the DER
integer in the supplied dh.pem and matches exactly. A verifier that always
requires the emulator's fixed prime would incorrectly reject this native mode.

Client key expansion at 0x004f1330 copies 1,042 initial words and caps the key at
0x48 bytes. The post-DH path allocates a zero-filled DH-sized buffer and passes
that size into key expansion. Do not impose a generic 56-byte key limit on this
legacy profile: the native 64-byte DH path needs separate compatibility handling.
These are legacy compatibility rules; they do not establish a successful full
post-exchange game stream.

The complete client function dossier confirms the DH-size allocation and
zero-fill at 0x004e3883..0x004e38f0; 0x004e3956..0x004e3960 passes that retained
size to key expansion after the compute call. The matching server reply parser
is 0x00495662. The bundled libeay32.dll export table resolves its ordinals:
41 = BF_cfb64_encrypt, 46 = BF_set_key, 201 = DH_compute_key and 206 = DH_size.
No crypto DLL was executed to inspect those exports.

`DH_OpenSSL` returns method table 0x100fdff8. Its compute slot points to
0x1003f0f0, which calls `BN_bn2bin`; that exported conversion emits the minimal
big-endian integer without leading zero padding. `DH_size` returns the ceiling
of P's bit count divided by eight. Since both native callers zero the allocated
buffer and pass DH_size rather than the compute return length to BF_set_key,
short secrets retain trailing zero bytes in the Blowfish input. This is distinct
from left-padding the integer to DH_size. The full client instructions and
server/library routines support this static conclusion; a negotiated live vector
has not yet exercised the short-secret case.

The CFB routine is at 0x004f1130. Its feedback index and register persist across
calls. The verifier checks every possible two-part split of a saved greeting,
including the native fifteen-byte prefix split. It also verifies the standard
zero-key/zero-block Blowfish result `4ef997456198dd78` against the initial table
read from the hash-checked original executable.

All four saved server greetings (335, 359, 351 and 202 bytes) passed these
offline checks: three explicit-parameter exchanges and one embedded-default
exchange, across 1,251 total TCP split positions. Their client streams are empty;
none is a successful authenticated game-session vector.

Client reply builder 0x004e3332 uses seven prefix bytes, a u32 length at offset
7, length-prefixed junk and ASCII-hex public key, then `TQClient`. Its complete
length is the declared value + 7. It uses a fresh bootstrap-key/zero-IV cipher,
independent of the server greeting and negotiated gameplay direction states.
Server parser 0x00495662 agrees on this layout. Synthetic regression vectors
cover that shape; an original client reply has not yet been saved and verified.

## Ordinary game data

The native send wrapper at 0x00494cb4 encrypts the supplied packet, then encrypts
an additional `TQServer` marker through the same cipher state before sending.
The marker therefore consumes feedback bytes. In its encrypted branch, this
wrapper rejects a supplied payload larger than 0x400 bytes before adding the
eight-byte marker. This is a bound observed at this wrapper, not proof of a
universal limit for every native traffic path. Receive parser 0x00493bf5 checks
a little-endian u16 declared size from 4 through 1024, u16 type at offset 2,
body after the four-byte header, and `TQClient` at the declared-size boundary
when encrypted framing is enabled. It waits for declared size + 8 bytes. The
declared size excludes the footer.

Client send routine 0x004bb461 checks its declared size against supplied size,
encrypts the packet and then its footer through two calls to 0x004e39ac using
the same state. Its raw exchange branch is separate from normal packet framing.
The strict plaintext `verify-frames` tool consumes these complete envelopes;
it does not recover a missing negotiated key or decrypt arbitrary ciphertext.

Client receive routine 0x004bb655 calls the greeting parser, constructs the
freshly encrypted exchange reply and flushes it through the raw exchange path.
Only then does it clear the exchange flag and advance past the greeting. Key
derivation occurs before this reply is sent, while reply encryption still uses
its separate bootstrap context. Preserve the distinction when implementing the
Rust session state machine; a populated key schedule alone does not select the
normal packet-framing path.

Server encryption wrapper 0x004958fb selects the IV at security-object +0x1048
and index at +0x1050. The greeting builder sends this IV as its first IV field.
The client copies the first and second fields to security-object +0x0d and
+0x15 respectively. Client decrypt wrapper 0x004e39f2 uses +0x0d/index +4;
encrypt wrapper 0x004e39ac uses +0x15/index +8. Thus first IV is server-to-client
and second IV is client-to-server, established by paired native wrappers.

## Classic account login

The default branch of client login routine 0x004ada37 requires account/password
lengths below 16 bytes. It copies the password into a zero-filled 16-byte buffer
and encrypts it using 0x004e1937/0x004e19d8. These routines match RC5-32/12/16:
26 schedule words, 78 key-mixing steps and twelve rounds, applied independently
to the two eight-byte blocks. The 16-byte embedded key at file offset 0x135a34
matches the Rust fixture key. The verifier checks those exact bytes after the
full executable SHA and checks the RC5 zero-key/zero-block known answer.

Packet constructor 0x004e1723 sets type 1051 and length 52:

| Offset | Size | Field |
| --- | --- | --- |
| 0 | 2 | Little-endian declared size 52 |
| 2 | 2 | Little-endian type 1051 |
| 4 | 16 | Account; at most 15 bytes followed by termination |
| 20 | 16 | Encoded password bytes |
| 36 | 16 | Server/realm name; at most 15 bytes |

The login routine also contains two alternative configuration branches with
different credential handling. Do not silently use the classic profile for
those branches. The existing original-client lab login previously exercised the
classic packet against the Rust replacement account service; that is not proof
of the supplied managed account replacement's security or original account policy.

Client account transform 0x004bbc59 XORs the low/high counter-indexed key-table
bytes, swaps nibbles and XORs 0xab. It increments two wrapping byte counters,
and can restore them for a non-consuming probe. This agrees with the inverse
direction exposed by the fixture; do not label its encode and decode functions
interchangeable. Existing fixture tests cover the known RC5 block and account
counter continuity across the 65,536-byte wrap.

## Reproduce offline checks

No VM is required for these commands. Use repository-local inputs and a new
output directory inside private-validation. Diagnostic reports explicitly retain
`fullProtocolVerified: false`; missing or invalid greetings make the command fail.

```powershell
./scripts/windows/rea.ps1 -Action Decompile -Query 0x4e34ce -OutputDirectory private-validation/protocol/static-client
./scripts/windows/rea.ps1 -Action Xrefs -Query 0x4f1130 -OutputDirectory private-validation/protocol/static-client
./scripts/windows/rea.ps1 -BinaryPath references/conquer/TQServer/GameServer/MsgServer.exe -Action Decompile -Query 0x4953e5 -OutputDirectory private-validation/protocol/static-server
./scripts/windows/protocol.ps1 -InputPath <saved-server-stream.bin> -OutputDirectory <new-private-report-directory>
./scripts/windows/protocol.ps1 -Action Frames -Sender client -InputPath <decrypted-packets.bin> -OutputPath <new-private-report.json>
```

```sh
bash scripts/linux/rea.sh decompile --query 0x4e34ce --output private-validation/protocol/static-client
bash scripts/linux/rea.sh xrefs --query 0x4f1130 --output private-validation/protocol/static-client
bash scripts/linux/rea.sh decompile --binary references/conquer/TQServer/GameServer/MsgServer.exe --query 0x4953e5 --output private-validation/protocol/static-server
bash scripts/linux/protocol.sh <saved-server-stream.bin> <new-private-report-directory>
bash scripts/linux/protocol.sh frames client <decrypted-packets.bin> <new-private-report.json>
```

Replace placeholders with local paths. The raw-stream input has no automatic
session provenance; identify its source separately. Authenticated capture ZIPs
must match their receipt, exact client identity, entry allowlist and file hashes.
Raw captures and reports remain ignored and excluded from source packaging.

## Optional capture tooling and its limits

The reference launcher has an explicit `--capture-client` mode. It records only
the game socket in an append-only 2 MiB journal for 120 seconds, excludes account
traffic and MSG_PEEK duplicates, and flags dropped records. Detours do no file IO,
allocation or waiting. Normal launch and counter-only trace remain available.
This does not capture plaintext gameplay or DH private keys.

The synthetic native socket fixture passed unchanged-payload, account routing,
game pass-through, last-error preservation and game-only journal checks. The
actual new lab attempt transferred an empty game journal: no game connection
occurred during its recording window. It establishes transfer integrity only,
not login, key exchange, movement, or gameplay compatibility. Do not treat it as
a successful protocol capture. Its temporary receiver/firewall rule was cleaned up.

Windows administrator commands, for a future explicitly requested live session:

```powershell
./scripts/windows/protocol-capture.ps1 -Action Start
./scripts/windows/protocol-capture.ps1 -Action Status
# Use Stop to clean up a failed/abandoned receiver.
./scripts/windows/protocol-capture.ps1 -Action Stop
```

Start stages a fresh hook and launches the prepared original client. Optional
`-Login` automates the existing private account. Status removes the temporary
host-only receiver rule after a verified transfer. Capture uses the same one-use
authenticated transfer as native snapshots, with Windows accepted sockets
explicitly returned to blocking mode. Linux supports offline analysis/verification;
Hyper-V host capture is Windows-only.

## Remaining stage-3 gates

### Independent post-exchange compatibility vectors (December 2)

`tools/protocol/vectors.json` contains four **public synthetic fixtures**, not
native captures. The independent generator uses Python integer modular `pow`
for the DH calculation and system OpenSSL's `BF_set_key`/`BF_cfb64_encrypt` for
encryption. It loads no original executable or DLL; it only fingerprints the
client and reads the supplied public `dh.pem`. The generator's exponents, actor
IDs and tokens are deliberately published test constants, never live secrets.
The observed oracle was OpenSSL 3.0.20 in the dedicated Rust image.

The cases cover explicit native PEM parameters and the client's embedded
parameters, each with a 64-byte shared integer and a one-byte integer. The
native key construction copies the minimal big-endian integer to the **start**
of a zero-filled 64-byte allocation. The short cases reject ordinary left
padding. This comparison exercises the 64-byte Blowfish key expansion path,
which is longer than the usual 56-byte profile.

Rust independently recomputes both public keys and both endpoints' shared
integer with `num-bigint`, then checks the minimal bytes and native zero-filled
key allocation against the Python oracle. Modified exponents, public values and
shared-secret bytes fail. These are deterministic arithmetic comparisons using
published test exponents, not a runtime key-generation implementation.

`client-tools verify-protocol-vectors` compares these independent ciphertexts
against Rust using the hash-checked original client's initial Blowfish table.
It checks both bootstrap envelopes and both distinct gameplay IVs, then replays
three packets per direction with their encrypted directional footers. All
**2,126 two-part split positions** and byte-at-a-time input pass, including
coalesced exchange/gameplay bytes. Packet-boundary cipher resets, skipped footer
encryption, zero-IV state, conventional left padding, truncated inputs and
modified ciphertext are rejected. The tested modified-ciphertext fixture is
rejected before a success report is written. Repeated oracle generation produced
byte-identical JSON.

The three server packets are user-info (1006), walk (1005) and general action
(1010); client packets are admission (1052), walk and action. Recovered native
packet profiles validate their plaintext fields as well as transport framing.

The directional replay is an offline verifier, not the game's networking state
machine. It does not prove cross-direction send ordering, native key generation,
native authentication policy, or a live negotiated session. Every report retains
`syntheticOnly: true`, `dhArithmeticVerifiedByRust: true`,
`negotiatedLiveStreamVerified: false` and `fullProtocolVerified: false`.

```powershell
./scripts/windows/protocol-vectors.ps1 -OutputPath private-validation/protocol/vectors-report.json
./scripts/windows/protocol-vectors.ps1 -Action Generate -OutputPath private-validation/protocol/regenerated-vectors.json
```

```sh
bash scripts/linux/protocol-vectors.sh verify private-validation/protocol/vectors-report.json
bash scripts/linux/protocol-vectors.sh generate private-validation/protocol/regenerated-vectors.json
```

Use new output paths. Generation runs without networking and requires Python's
standard library plus system OpenSSL inside the Rust image; it adds no game
runtime dependency. Rust owns all maintained compatibility parsing, key-byte
construction and replay verification. The small Python helper deliberately uses
an independent crypto implementation. Generated reports stay private; only the
public deterministic fixture and generator are included in source packages.

The December 2 changes passed the workspace tests, formatting, Clippy with
warnings denied, Windows MSVC checks and the Windows tools build. Windows and
Linux verifier reports matched byte-for-byte. The updated `user-info` Windows
wrapper decoded the public packet, and both platform wrappers and the oracle
passed syntax checks. The four earlier native greetings remain separate
regression inputs; no VM, live server or player database is changed by this work.

### Native initial world entry (December 2)

The shared runtime now follows user-info with the original action sequence
74/75/76/77/78/97/130. Both Windows and Linux native-server probes completed it,
retaining Test[PM]'s Twin City map 1002 and coordinates (444,453). Private reports
separate admission, initial world synchronization and playability. See the
[constructor-backed sequence](protocol-packets.md#initial-world-entry-actions)
and [online boundary](online-client.md). Request 130 is sent after reply 97;
this does not claim another acknowledgement or a playable online scene.

### Remaining integration work

The earlier protocol implementation passed 80 workspace tests, formatting, Clippy with warnings
denied, the Windows MSVC type check and the Windows tools build. The separate
old-Windows hook passed six tests and its native host socket fixture; the shared
account helper passed its two compatibility tests and x86 build. All platform
scripts parsed. Four native greetings passed offline verification; empty
captures, incomplete frames and incorrect directional footers were rejected.
These checks establish the stated parser/primitive scope, not live world entry.

- Independent synthetic post-exchange vectors now cover continuity, short-secret
  key bytes, Rust DH arithmetic and coalesced exchange/game data. An actual
  negotiated stream remains a separate check. Static IV directions, both exchange
  envelopes, key padding and the client transition are not a complete session.
- Extend the constructor-backed field catalog with native admission policy,
  spawn packets, creation results and map transition/reconnect sequencing.
  User information, redirect, creation, walk and action constructors are now cataloged;
  their presence is not complete server-response or session validation. Keep
  account IPC distinct from both client-side type-1052 message contexts.
- Extend authentication policy/vectors and compare the existing independent
  post-exchange vectors with a captured native session. Distinguish the lab
  account replacement from original native game behavior.
- Verify the complete login/world/movement/portal/reconnect sequence later.
  Offline static findings and a bootstrap greeting do not certify that sequence.

Production security remains stage 14. These legacy compatibility findings are
not the specification for the later secured transport.
