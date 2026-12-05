# Conquer Online 5065 rewrite audit

December 5 actor/combat follow-up: [actors-combat.md](actors-combat.md) records
the native 1014/1022/1103/1105/1015 implementation, creature appearance replay and
confirmed server melee/kill/proc results. These advance the actor/combat stages;
neither stage is complete. Remote-player round trips, manual spells, complete
death/revive, presentation and multiplayer validation remain acceptance work.

The current project is a useful Rust rendering and movement foundation. A playable
5065 replacement still needs the network protocol, a world containing multiple
entities, gameplay state, the original interface, effects, and broader content
support. Keep the existing wgpu, winit, asset readers, and movement work; build an
original-client comparison process around them before expanding the game.

This audit uses the supplied 5065 installation, static REA/Ghidra analysis, the
Rust source, and local server and launcher references. Linux container checks do
not establish Windows GPU appearance, sound playback, successful login, or live
gameplay compatibility. There is no defensible completion percentage yet.

## Current implementation and missing systems

| Area | What exists | Work required for the original experience |
| --- | --- | --- |
| Transport and login | Shared Rust sockets, native DH/CFB, bounded admission/world entry and online character creation; online default | Complete gameplay synchronization, richer server errors, reconnect and production transport |
| World state | Online local player/movement/corrections, bounded NPC/dialog/transfer and floor-item lifecycle | Remote players, monsters, other moving entities, full visibility/map lifecycle and status effects |
| Movement | Local A* collision plus network-worker walk/run/jump scheduling, authored durations, correction epochs and native acknowledgements | Native portal traversal verification, dynamic constraints, native speed calibration and recorded timing/collision comparisons |
| Character appearance | Offline `character.ini` plus initial online identity/equipment snapshot, body/hair/weapons, six movement actions | Complete item-action updates, headgear/face parity, broader appearance catalogs, NPC/monster rendering, attack/cast/hurt/death/emote actions |
| Map loading | DMap, flat puzzles, terrain sprites and fixed scenes | Layered PUX rendering, extra puzzle layers, native portal traversal verification, map effects and region behavior |
| Rendering | Textured sprites, CPU character transforms, depth ordering, reusable GPU vertex buffer | Original material behavior, animated transparency/visibility/texture keys, effect rendering, representative Windows screenshot comparisons |
| Audio | Cached movement/frontend sounds, volume settings and original region-music playlists decoded on a worker | Ambient map sounds, combat/effect sounds, remote sources and broader audible timing comparisons |
| Interface | Native login/creation/loading, dynamic catalog, HUD/Status/settings, inventory/equipment, silver shops, warehouse/savings and shortcut editor | Original animation/audio parity, outgoing chat/input/IME, skills, native dialog comparison, CP shops/repair, trade, team, full guild and friends |
| Items and progression | Server item/attribute updates, equip/unequip/removal/durability, use/drop/pickup, storage, point allocation and display refresh | Drag/drop and hotbar, full modifiers/expiry, progression commands, proficiency, skills and status effects |
| Combat and magic | Absent | Targeting, input commands, server result application, projectiles, attack/cast timing, damage presentation, death/revive |
| Persistence and launch | Command-line asset path and compiled profile | Runtime preferences, account/server selection, packaging and Windows launch behavior |
| Verification | Unit tests and a selected-map asset smoke check | Full catalog inventories, stream/cipher vectors, server replays, original/rewrite comparison cases, native Windows rendering and audio checks |

The absence of these systems is consistent with the upstream README, which calls
this an offline skeleton. The user's full rewrite goal extends that upstream
scope; preserve the original attribution and keep future upstream contributions
focused.

## Graphics and platform support

The rewrite uses **wgpu**, with DirectX 12 and Vulkan features enabled, rather
than the Scene reference's Direct3D 11 backend. `Renderer::new` lets wgpu select
an available adapter/backend. Windows can use DirectX 12 or Vulkan; Linux uses
Vulkan with native X11/Wayland window support. The workspace also enables wgpu's
Metal feature, but macOS support has not been validated.

The code compiles as native Rust for Windows and Linux. This audit passed Linux
build/tests and a Windows x64 MSVC **type check** in Docker. That cross check does
not link a Windows executable or exercise Windows graphics. The upstream README
documents Windows x64 as its tested platform; graphical Linux execution remains
unverified here. Windows 11 remains the primary original-client comparison target.

The later [tooling update](tools.md#verified-workflow-coverage) also linked and
exported Debug Windows x64 GNU and Linux executables through Docker. The Windows
binary passed native CLI/help and headless asset checks; interactive rendering
and a linked MSVC executable remain separate validation tasks.

## Important findings in the Rust source

1. **Map parsing exceeds runtime coverage.**
   `crates/sandbox/src/map.rs::Map::load` rejects cell layers and additional puzzle
   layers even though `sandbox-data/src/map/pux.rs` and `dmap.rs` parse them.
   `DMap` also retains portals, ordinary effects and trailing bytes. Version 1005
   exposes sound/transformed-effect records, while the classic paths skip
   type-15/type-19 payloads. Recover those classic layouts as well as implementing
   their runtime consumers. Loading a map does not establish that all its features
   are displayed or acted upon.

2. **The current smoke check cannot certify terrain textures.**
   `main.rs` checks character textures, movement, audio and the minimap, but does
   not decode every terrain animation frame. `Renderer::texture` logs a failed
   texture and caches it as missing. Add a strict content-validation mode that
   traverses all referenced frames, reports every failure, and fails when a
   required asset cannot be decoded. Keep tolerant interactive rendering as a
   separate behavior.

3. **Character material data is parsed but not consumed.**
   `C3Mesh` retains vertex colour, transparency keys, draw keys, texture keys and
   other mesh metadata. The current shader samples a texture and discards almost
   transparent pixels; it has no vertex colour or per-material animation inputs.
   The renderer combines mesh index sets under one actor pipeline. Recover the
   original draw/material rules before implementing equipment and effects that
   depend on them.

4. **Asset IO runs in the draw path.**
   `Renderer::draw` calls `texture`, which can resolve files, read WDF entries,
   decode images and upload GPU data synchronously. The texture cache has no
   eviction policy. Map loading also repeatedly reads/parses ANI definitions for
   scene parts. Preload definitions by normalized path, decode on workers, bound
   uploads per frame, and add a texture memory budget. Measure frame times and
   cache residency with crowded scenes before choosing batching or GPU skinning.

5. **Simulation uses a fixed clock with bounded catch-up.**
   The local simulation now advances in 10 ms steps, with render interpolation
   and held-input/audio updates inside the simulation loop. Ordinary stalls up
   to one second retain elapsed time; longer gaps and focus changes follow the
   suspension policy in [the timing audit](movement-timing.md). Walk/run cadence
   uses the loaded foot clips rather than hardcoded speed constants. Networking
   still needs server reconciliation, jump corrections and map-change handling;
   these timing checks do not establish complete original-client speed parity.

6. **Preserve intentional original behavior.**
   Both C3 transform implementations select the first positive bone influence.
   An existing test explicitly documents this as the stock rule. Do not replace
   it with conventional weighted skinning simply because it looks unusual.
   Likewise, keep original direction order, paired foot actions, action timing
   fallback, and WDF path hashing covered by regression cases. Expand evidence
   before changing collision or jump constants.

## Measured map coverage

The supplied `version.dat` reads **5065**. Its `GameMap.dat` contains **153 catalog
IDs** pointing to **124 distinct DMap/tile-size pairs**. The runtime map loader
successfully loaded **144 IDs**, covering **115 distinct map files**. The remaining
**nine IDs, 1712 through 1720**, reference `map/map/kunlun1.DMap` through
`kunlun9.DMap`, which the loose/WDF resolver could not find. No Kunlun files or
additional WDF/DNP archives were found in the installation's loose-file inventory.
Resolve those references against a complete matching content set before treating
them as parser bugs. No available catalog map failed due to the layered-map guard
in this run.

Twin City (1002) loaded as a **972 by 972** grid with **9,376 sprites** and five
portal records. Map 1354 loaded with **146 ordinary effect records** that the
current map renderer never consumes. These results establish structural loader
coverage; they do not establish visual or gameplay parity. The complete results
are retained locally in `private-validation/audit-5065/maps.tsv`.

## Original binary evidence

Static analysis used REA 6.10.1 with Ghidra 12.2 in Docker. The original installation
was mounted read-only. Raw evidence, snapshots and Ghidra checkpoints are local
under the ignored `private-validation/audit-5065/` directory.

| Artifact | SHA256 | Observed result |
| --- | --- | --- |
| `Conquer.exe` | `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89` | x86; Ghidra inventory contains 12,030 procedures and 2,708 strings |
| `Net.dll` | `89fc6bd533530684aca82dee5748ccea06bc0918986e057e6e158505a49fb3b0` | x86; 911 procedures and 570 strings |
| Extracted `LoaderHook.dll` | `e2d203ff0c74d4fde7856d59673f5b64d684b65582e3be2511edaa7ed4eafceb` | x86; 72 procedures and 61 strings |

These inventories are Ghidra observations, not proof that every function or string
was discovered or correctly reconstructed.

`Conquer.exe` imports the original graphics/role/game-data DLLs and Winsock.
`Net.dll` exports `_ClientSocketSendMsg@8` at `0x10002800`. Its decompiled wrapper
checks that a client object exists and compares the requested send size against
   an object limit before forwarding to `0x100011f0`. Inspect the main executable's
Winsock path as well; the existence of `Net.dll` does not prove every game packet
passes through it.

The `TQServer` string at `0x00536718` leads to `Conquer.exe` routine `0x004e34ce`.
Its decompilation contains an eight-byte `TQServer` comparison, the initial cipher
seed `DR654dt34trg4UI6`, two eight-byte field checks, and the same DH prime found
in the supplied Redux key-exchange reference. This gives a concrete handshake
investigation target. Ghidra's stack and calling-convention reconstruction here
contains anomalies; derive field boundaries, IV direction and byte consumption
from instructions and observed traffic before writing a protocol contract.

Evidence files: `conquer-imports.json`, `conquer-analysis.json`,
`conquer-tqserver-trace.json`, `conquer-receive.json`, `net-imports.json`,
`net-analysis.json`, and `net-send.json`.

## Loader findings and Rust reuse

The supplied `Loader.rar` contains `ConquerLoader.exe`, `LoaderHook.dll`,
`LoaderSet.ini`, and `msvcr90.dll`. It was extracted for static inspection only.

REA traced the configuration filename to `LoaderHook.dll::0x10001240`, which
reads `IPAddress`, `Force`, `LoginPort`, `GamePort`, and `Website`. The supplied
configuration uses login port **9958** and game port **5816**, whereas the DLL's
fallback login port is **9959**. Its `Force` check compares against the literal
`TRUE`. Its setup routine at `0x100013b0` resolves Winsock `connect` and
`ShellExecuteA` and installs hooks at `0x10001100` and `0x100011d0` respectively.
The connection hook contains comparisons for ports 9958, 9959, 9960 and 5816;
exact redirection behavior still needs instruction/runtime confirmation because
the decompiler reconstructs this hook's stack poorly.

The 5721 `LauncherBridge.cpp` explicitly targets a verified 5721 executable and
checks fixed function addresses, vtables, globals and patch bytes. Those addresses
and layouts cannot be carried into 5065. Its reusable ideas are executable
fingerprinting, explicit session states, bounded IO, diagnostics and clear failure
reporting. The existing Rust launcher's own README also states that Cargo does
not build the native C++ game hook or the .NET server.

For the rewritten client, use Rust sockets and runtime server configuration
directly. It does not need to inject the old loader or reproduce its hooks.
Keep any original-client instrumentation separate as a comparison tool. If an
original-client hook later becomes necessary, it must target the original x86
process and verified 5065 bytes even though the rewrite itself is x64.

## Loader encryption verification

Follow-up static inspection covered both binaries from the supplied `Loader.rar`.
The launcher was unpacked only inside a network-isolated Docker container and
never executed. Its SHA256 is
`5115aa279f6d9985351a68947eb170d7685dcc2a9d4cfa14dd30c2dda0e01c1c`.

`ConquerLoader.exe::0x00401000` launches the client with `blacknull`, allocates
remote memory for the `LoaderHook.dll` pathname, loads that DLL through a remote
`LoadLibraryA` thread, and resumes the client thread. The observed remote write
contains the DLL pathname; this path does not install cipher replacements.
The DLL's initialization installs the two previously identified hooks on
Winsock `connect` and `ShellExecuteA`. Its trampoline writer at `0x10001000`
writes five-byte jumps at those selected function entries. The unresolved
`ShellExecuteA` handler boundary was checked with x86 objdump disassembly; it
compares/replaces a website argument and forwards or suppresses that call.
No encryption replacement was identified in these inspected paths.

REA exported 32 internal launcher functions and 30 internal hook functions, with
59 and 42 external entries respectively and no reported export failures. The
missing ShellExecute function boundary demonstrates why those export counts do
not alone establish complete code coverage. Evidence is retained under
`loader-exe-decompiled/`, `loader-hook-decompiled/`, `loader-exe-export.json`,
`loader-hook-export.json`, and `loader-shell.asm` in the local audit directory.

The supplied original executable independently contains the following:

| Comparison | Static finding |
| --- | --- |
| Blowfish initialization | All **1,042 32-bit words** in the original table at VA `0x00536bc0` (file offset `0x136bc0`) match COPS's initial P-array and S-boxes, with zero mismatches. Original key setup `0x004f1330` copies that table. |
| Feedback mode | Original routine `0x004f1130` maintains a feedback index modulo eight and performs the encryption/decryption feedback updates expected for CFB64. COPS implements that mode explicitly; Redux selects OpenSSL `CFB64`. |
| Initial game key | `DR654dt34trg4UI6` occurs in the original handshake routine and both emulator sources. It is also present in the supplied TQ `MsgServer.exe`. |
| DH parameter | The original handshake and both emulator references use the same **512-bit** modulus. Matching parameters establish a useful comparison target, not a secure modern design. |
| Password-key bytes | The 16-byte RC5 key used by COPS `msgaccount.cpp` and Redux `Constants.RC5_PASSWORDKEY` occurs in the original executable at file offset `0x135a34`. Its presence does not establish all password-processing behavior. |

The conclusion is specific to this supplied loader and these source snapshots:
**the evidence supports shared legacy cryptographic primitives and bootstrap
parameters, rather than encryption introduced by this loader.** Other loaders
can patch different things. Complete authentication, IV direction, DH shared-secret
encoding, stream continuity and packet framing remain unverified until checked
with byte vectors and original-client/server traffic. No original/emulator login
was performed during this inspection.

Additional evidence files are `conquer-cfb.json`, `conquer-bf-key.json`, and
`blowfish-table-comparison.json`. COPS generates exchange IVs using `rand()`;
this Redux snapshot allocates zero-filled exchange IVs. Those implementation
differences must be accounted for in comparisons; do not copy either source as
a production security specification.

## Security direction for the rewrite

Production security implementation follows audio and environmental presentation
in the agreed development order. Earlier stages retain bounded parsing, input
validation, server authority and clean transport boundaries. Functional testing
uses the isolated reference environment; public deployment follows implementation
and validation of production security.

Use the original server as an **isolated behavioral reference**, not the
production security baseline. Preserve its wire protocol only in an explicit
compatibility profile when direct connection to an unchanged server is required.
The client can reproduce original 5065 gameplay and appearance while using a
different authenticated transport when the server side supports it.

For a production connection whose endpoints we control, use a maintained Rust
TLS implementation with **TLS 1.3**, verified server identity, and authenticated
encryption. Avoid custom key exchange/cipher construction and keep 0-RTT disabled
for login and gameplay transactions. The observed 512-bit finite-field DH is far
below the 2048-bit minimum in current TLS guidance; an eight-byte `TQServer`
constant is a marker, not a cryptographic authentication tag.
See [IETF TLS recommendations](https://www.rfc-editor.org/rfc/rfc9325.html#section-4.5),
[TLS version guidance](https://www.rfc-editor.org/rfc/rfc9325.html#section-3.1.1),
[TLS 1.3 authenticated encryption](https://www.rfc-editor.org/rfc/rfc8446.html#section-5.2),
and [0-RTT guidance](https://www.rfc-editor.org/rfc/rfc9325.html#section-3.10).

Changing the client alone cannot make an unchanged TQ server speak TLS. A modern
server endpoint or a Rust gateway is required. A gateway could terminate TLS,
bridge the verified legacy protocol, and keep the old server connection private;
that protects the client-to-gateway channel but does not fix the old server's
account storage, authorization, parser bugs or gameplay validation. A maintained
server is the stronger long-term foundation. Decide that endpoint independently
from using the original server to measure 5065 behavior.

## How to use the server references

The local COPS v7 README explicitly targets patch 5065 and lists the TQ cipher,
Blowfish CFB64, RC5 and Diffie-Hellman. Its
`src/Network/networkdef.h` and message implementations provide candidate layouts
for login, actor updates, movement, items, combat and dialogs. For example, it
declares account 1051, connect 1052, transfer response 1055, walk 1005, user info
1006, action 1010, and interaction 1022. Treat these as emulator reference values
until validated against the supplied original executable and packet captures.

Redux provides another reference in `Cryptography/BlowfishExchange.cs`,
`GameCryptographer.cs`, `AuthCryptographer.cs`, and its packet definitions.
Compare independent implementations rather than copying one emulator's behavior.
Read each source's license before transferring code; use independently written
Rust with documented behavioral evidence where appropriate.

The supplied TQ server tree contains `MsgServer.exe`, `NpcServer.exe`, native
plugins and database components. Its precise protocol revision and compatibility
with this client remain unverified. Use it later as an isolated behavioral oracle
after checking its version and configuration. There is no reason to rewrite the
server as a prerequisite to this client.

## Reusing the existing format tools

The supplied FelixCo projects contain useful references, but each needs a
format-specific compatibility check. Selected sources are now copied under references/felixco; no C# or C++ runtime dependency was added.

| Existing project | Reusable work | Compatibility boundaries |
| --- | --- | --- |
| `FelixCo.GameClient.Scene` | Bounded readers, WDF/DDS loading, scene overlays, depth composition, texture LRU, immutable render-resource keys and headless rendering comparisons | Its `DMapTerrain.h` accepts version 1004; `DMapObjects.h` recognizes types 1/4/10/15; `PuzzleLayout.h` accepts `PUZZLE2` only. The current Rust readers already cover additional layouts. Its C++ D3D11/Win32 backend should remain a reference while this client retains wgpu. |
| `FelixCo.DatCryptor` | The classic 128-byte XOR/rotation transform and independent original-utility byte vector | Its 5721 RSA/gzip Server.dat preparation is a separate format. The supplied **5065 Server.dat is plaintext INI**, and MagicType.dat has a binary count/index prefix. File extensions cannot select one codec for all DAT files. |
| `FelixCo.DMapLoader` | Rectangular indexing, reversed scene axes, complete 16-bit heights, per-map cache fallback, cancellation, atomic cache writes and transactional map publication | Its `DMS2` version-3 `.smap` is a tool cache, not the original DMap format. It supports a smaller object set and exposes heights as unsigned 16-bit values; the Rust source uses signed elevations. Preserve raw values and verify interpretation. The C# raw reader skips some scene metadata that the Rust reader already preserves. |

The first verified reuse is now implemented as `sandbox_data::dat`: an
independently written Rust transform with absolute chunk offsets, no new
dependencies, original-utility vector tests, key-boundary/chunk tests, and offset
overflow coverage. `audit_dat` verifies the supplied itemtype and Monster headers
and byte-exact decrypt/encrypt round trips without exporting their contents.
The header checks intentionally identify this supplied installation; other client
editions may author their Monster sections differently.

Prioritize porting the Scene project's cache/resource ownership and comparison
fixtures, then the DMapLoader's validated cache lifecycle. Keep original 5065
rendering behavior as the authority when the existing tools disagree. In
particular, the C++ scene documentation's two-influence skinning must not silently
replace the Rust client's intentionally tested first-positive-influence rule.

## Implementation order

1. **Define the exact compatibility target.** Freeze reference hashes and assets,
   inventory confirmed 5065 features, and define behavior and visual comparisons.
   See [the stage-1 contract](compatibility-target.md) for the frozen corpus,
   known gaps, comparison cases and original-capture acceptance procedure.
   Target definition is complete; paired original/rewrite results remain pending.
2. **Establish the server environments.** Verify the TQ server revision, configure
   isolated original-client/server tests, and prepare repeatable Rust fixtures.
   Assess the production server foundation without implementing its security yet.
   See [the server lab](server-lab.md) for identified builds, emulated account
   provenance, isolated startup/schema evidence and remaining compatibility gates.
   The native VM now has an original-client creation/world/TwinCity recording;
   see [the UI evidence](login-ui-reference.md#owner-recordings). This is reference
   interoperability, not networking implemented in the Rust rewrite.
3. **Finish protocol and encryption verification.** Record original sessions and
   verify authentication, field layouts, cipher vectors, IV direction, DH encoding
   and framing. Track observed behavior separately from emulator assumptions.
   See [the protocol investigation](protocol.md): paired native handshake/IV/
   framing analysis and four offline greeting vectors are verified. Full
   post-exchange session validation remains pending; the current work prioritizes
   offline REA rather than further automated original-client runs.
   The [native packet catalog](protocol-packets.md) adds explicit account/game
   type-1052 contexts and constructor-checked user-info, creation, walk and action layouts.
   Independent OpenSSL synthetic vectors now verify full/short DH key bytes,
   both direction states, encrypted footers and 2,126 exchange/game split points.
   Rust also independently recomputes the DH public keys and shared integers;
   Native encrypted admission/user-info is now observed with the shared runtime;
   the complete world session remains pending.
4. **Build the Rust networking foundation.** Implement the legacy session state
   machine, partial reads/writes, bounded buffers, validation, timeouts, recording
   and replay. Keep transport replaceable for the later modern endpoint.
   The shared sandbox-net worker now handles real account/game sockets, classic
   login, exchange/admission, user-info and cancellation. Windows/Linux probes reached
   the native Docker server's Test[PM] character. Online is default; --offline
   preserves the preview. World synchronization remains item 5. See
   [online setup and current limits](online-client.md).
5. **Reach server-backed Twin City.** Login, select/create a character, show a
   second actor/NPC, walk/jump, accept a correction, cross a portal and reconnect.
   In progress: the shared transport completes the native ordered world-entry
   handshake and receives Test[PM]'s actual Twin City map/position and 36 item
   records. The scene uses that equipment and a background map
   loader. Nearby static NPCs now have native spawn/update/despawn handling and
   catalog models; three native NPCs pass headless asset/animation checks.
   Windows/Linux native walk/run/jump round trips pass through fresh admissions;
   correction 108/ack 138 and stale-plan cancellation pass encrypted socket tests.
   Online creation now passes a disposable native-server test. Local attributes and
   item additions/updates feed status and background appearance preparation.
   Interactive comparisons, other moving entities, complete item actions and
   automatic reconnect remain pending. Native NPC
   dialogs and portal transfer loading are implemented; dialog open/cancel passes a
   native probe, while portal lifecycle passes synthetic encrypted socket checks.
   Real portal traversal and interactive dialog comparison still need verification.
   See [the tested boundary](online-client.md).
6. **Build the world and entity model.** Handle IDs, spawn/despawn, visibility,
   attributes, remote movement, corrections and map lifecycle.
7. **Complete content readers and tools.** Cover gameplay and UI catalogs, resolve
   missing map references, validate referenced frames, and adapt verified format
   tooling into Rust with malformed-file coverage.
8. **Complete maps and movement fidelity.** Implement portals, map effects,
   required layers and classic object layouts; verify collision, elevation,
   simulation timing, facing and jump behavior against the original.
9. **Complete character and object rendering.** Support runtime appearances,
   NPCs/monsters, action animations, materials, attachments, shadows and occlusion.
10. **Build the original interface and input behavior.** Cover login, HUD, chat,
    text input, inventory/equipment, skills, dialogs, shops, warehouse, trading,
    social windows, tooltips, shortcuts and settings.
    Recreate the original Flash login/group/server, creation and loading behavior
    natively in Rust without embedding Flash; see [the UI reference](login-ui-reference.md).
11. **Implement items and progression.** Apply server-confirmed inventory,
    equipment, item transactions, upgrades, attributes, XP, proficiency and skills.
12. **Implement combat and effects.** Cover targeting, attacks, spells, timing,
    projectiles, damage, status effects, death and revive using server results.
13. **Complete audio and environmental presentation.** Add ambient/region audio,
    remote and combat sounds, settings, weather and confirmed environmental effects.
14. **Implement modern production security.** After functional comparisons pass,
    implement the modern TLS endpoint or Rust gateway, server identity verification,
    authentication/session protections and the production server security review.
    Retest gameplay through the secured connection before public deployment.
15. **Optimize loading and rendering.** Measure populated scenes, IO stalls,
    frame time and memory; add definition caching, background loading, bounded
    texture ownership and justified rendering optimizations.
16. **Validate and release.** Run original/rewrite comparisons and adversarial
    protocol tests, build actual Windows/Linux executables, test graphics/input/
    audio on each platform, and complete packaging and authenticated updates.

Keep the protocol decoder, game state and rendering independent enough to replay
a recorded session without a window. Start with modules in the current workspace;
extract additional Rust crates when those boundaries become useful. The existing
`sandbox-data` crate is already a good content boundary. A new renderer or engine
is not required to start this work.

## Reproducible tooling

See [the maintained tool guide](tools.md) for the complete command/reference
inventory and [agent workflow](agent-workflow.md) for shared instructions and
ChatGPT/Codex, Claude, Gemini and Cursor entry files. The commands below summarize
the original audit workflows; the tool guide also covers native build/export/run.

`tools/Dockerfile.rust` builds `preservation-co-rust:1.95.0` from the official
Rust 1.95.0 Debian image with ALSA, udev, Wayland and xkbcommon development
dependencies, rustfmt and Clippy. It is independent of the 5721 build image.
It also installs the Windows x64 MSVC Rust standard library for cross type checks
and the GNU Windows target/linker for executable build/export.
The helper uses separate 5065 registry and build volumes and mounts source and
game files read-only. The initial build/dependency download requires network.

```powershell
./scripts/windows/verify.ps1 -BuildImage -Action Tests
./scripts/windows/verify.ps1 -Action WindowsCheck
./scripts/windows/verify.ps1 -Action CheckAssets
./scripts/windows/verify.ps1 -Action AuditAssets
./scripts/windows/verify.ps1 -Action AuditDat
```

`CheckAssets` exercises the existing Twin City smoke check for all four body
variants. `AuditAssets` runs the Rust client-tools utility against every `GameMap.dat`
record, caching repeated DMap/tile-size pairs. Its TSV reports map loader errors,
object counts and retained trailing bytes. The inventory succeeds even when
individual maps fail so that all findings can be collected; inspect the status
column and summary. It does not validate terrain textures, GPU rendering or
gameplay. Object counters describe retained parser fields: zero `sounds` or
`transformed_effects` does not exclude skipped classic records. Full map loading
can take several minutes on Windows bind mounts.

The REA helper uses the image built from tools/rea/Dockerfile and the copied Ghidra cache,
uses no container network, and retains separate hash-keyed 5065 checkpoints:

```powershell
./scripts/windows/rea.ps1 -BinaryPath 'assets/5065/Conquer.exe'
./scripts/windows/rea.ps1 -BinaryPath 'assets/5065/Conquer.exe' -Action Trace -Query TQServer
./scripts/windows/rea.ps1 -BinaryPath 'assets/5065/Conquer.exe' -Action Decompile -Query 0x004e34ce
```

Read [REA 7.0.0's documentation](https://github.com/morluto/rea/blob/rea-agents-7.0.0/README.md)
for the CLI/provider model. Keep raw decompilation and game files in ignored local
storage; the report and tools contain no bundled game assets.
The maintained toolchain has since moved to REA/rea-agents 7.0.0; see
[the current tool guide](rea.md). Earlier analysis observations above remain
attributed to 6.10.1 rather than being relabeled as fresh 7.0.0 evidence.

## Verification results

The dedicated image built successfully. Formatting, all **48 unit tests**
(16 client and 32 data tests), and Clippy with warnings denied passed after the
DAT addition. The supplied 890,629-byte itemtype.dat and 127,450-byte Monster.dat
passed header checks and byte-exact decrypt/encrypt round trips. The existing
Twin City smoke check passed for all four body variants, including decoded
movement sounds, movement/projection, character textures and minimap checks.

Both new PowerShell scripts parsed successfully. The helper's Tests and AuditDat
actions ran successfully, and the REA helper returned a valid decompilation
evidence file. Source packaging was checked for the new tools and examples and
excluded private evidence/game binaries. Original Windows rendering and live
server interoperability still require native validation.

The WindowsCheck helper also passed `cargo check --workspace --all-targets
--locked --target x86_64-pc-windows-msvc` in the dedicated Docker image. The
complete 153-ID map inventory and all four body checks finished successfully;
the map inventory reported the nine unresolved asset references listed above.

## December 4 action and effect follow-up

The native Action panel and draggable action/usable-item F1–F10 shortcuts are now
implemented, including keyboard/right-click activation and local cache profiles.
Cool and Lie use finite playback; Super armor Cool loads its original one-cycle
C3 profile. Shop paging/footer/repair controls and above-chat entry artwork use
native assets. See actions-hotbar.md, world-ui.md and weapon-effects.md for checks
and remaining interactive/service limits. These supersede the older table's
pending drag/drop/hotbar statement for the implemented item/action subset.

Combat and magic remain pending. The native Super gem effects audit in
[gem-effects.md](gem-effects.md) records the original server's offensive/defensive
selection, names, chance gates and blessed-gear override. Implement them from
server events alongside combat/actor presentation, without local fake procs.
