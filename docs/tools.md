# Tools and platform scripts

`content.ps1 -Action CombatAssets -OutputPath <new-private-report.json>` and
`bash scripts/linux/content.sh combat-assets <new-private-report.json>` run the
Rust `client-tools audit-combat-assets` audit. They inspect every original item
record and registered inventory/floor image, probe server-only CP-card paths,
scan all effect objects for shared SHAP/SMOT ribbons, and retain missing files,
decoder failures and attack timing metadata. `skillPresentation` covers every
MagicType identity/level, role/sound/TME dependencies, timing offsets and explicit
playback coverage gaps. This checks assets, not successful online casts. Reports must be new files under
private-validation. No sockets, audio devices, player mutations or source-asset
changes are involved. See [combat evidence and limits](actors-combat.md).

The world-UI replay also writes a labelled synthetic local pickup sequence and
pickup-animation.json. It exercises action 280 without an incoming echo, ignores
self echoes during/after the clip, and checks return to idle using the recorded
character's native motion. It does not pick up a live item or mutate inventory.

Actor replay now also writes combat-effects.json for common gem/Hercules/Cyclone
geometry/texture checks and decoded attack/death sound metadata in actors.json.
The world-UI replay writes combat-audio.json and explicitly synthetic proficiency
captures. None of these checks establishes audible playback or live progression.

Actor model replay uses `run.ps1 -CheckActorAssets <native-probe> -UiOutput
<new-directory>` / `run.sh --check-actor-assets <native-probe> <new-directory>`.
It decodes the captured native actor records and checks original meshes,
textures and poses without sockets/audio. See [actors and combat](actors-combat.md)
for the explicit disposable fixture and current verification limits.

`run.ps1 -CheckLoginIntro <new-directory>` / `run.sh --check-login-intro
<new-directory>` export the original opening and check its input gate, with no
server login. Platform ui-assets scripts now decode the loginFlash movie and
call Rust `prepare-ui-assets --finish-intro` before sealing frame provenance.
See [frontend opening](frontend-preview.md#opening-dragon-sequence).

Experimental Arabic/RTL/emoji rendering and checks use
`run.ps1 -ExperimentalUnicode` / `run.sh --experimental-unicode`.
`unicode-fonts.ps1` / `unicode-fonts.sh` explicitly prepare the pinned local Noto
emoji font and license. See [Unicode text](unicode-text.md) for offline/online
examples and the separate legacy GBK boundary.

## Item services and headless UI checks

`run.ps1 -CheckWorldUi <saved-probe.json> -UiOutput <new-directory>` or
`bash scripts/linux/run.sh --check-world-ui <saved-probe.json> <new-directory>`
exports HUD, inventory, equipment, Status, battle-power, shortcuts and service
layouts without sockets/audio/GPU. Synthetic empty storage/drop fixtures are named.
world-info-synthetic.png reproduces the owner's native information-line example;
it does not replace live clock/ping data. `network-smoke` additionally checks
fragmented 1033 clock updates and native ping echo interleaving on synthetic,
ephemeral loopback sockets, with no live player/database mutation.
Its success case supplies time only in the account prelude, checking preservation
through game admission. `lab-login-probe test1` can additionally report the actual
private bridge UTC calendar without entering a character into the game. Bridge
clock options are documented in [server lab](server-lab.md#compatibility-server-clock).
The map-effects-1002/ and map-effects-1036/ exports sample the native Exit portal
model at six times; map-effects.json records DMap portal coordinates and texture
paths. Maps with no native portal records export no invented marker. These are
asset checks, not live portal traversal or complete effect-timing parity.
The export also includes map-transfer-1024x768.png and map-transfer-1366x768.png
for the native black transfer message, plus cool-full-set/ for comparison with
the original firephoenix. These effect fixtures do not grant equipment or claim
that a native server has granted that variant; the online path requires its echo.
Equipment exports include six timed native idle/effect frames and
equipment-preview-sequence.png, plus eight equipment-quality-N.png frames for
the native animated slot backgrounds. The --check-creation audit samples animated
portrait geometry for all 16 profession/body combinations without opening a GPU.
Use private-validation for player-bearing reports and exports.
When the snapshot includes a usable inventory item, spare weapon and both weapon
slots, the export also exercises right-click, drag equip/drop, stale-drag
cancellation and unequip ordering. item-input-checks.json distinguishes these
socket-free UI checks from live transactions; incomplete fixtures report
applicable=false. Clearly named synthetic drag/confirmation images are exported.
The input checks also cover click-to-carry without a transaction, bag-cell swapping and
successive allocation reservations/partial acknowledgements. The export includes
item-display-coverage.json (received types, names, icon paths/decode results) and
pickup-cursor.json plus original decoded cursor frames. These are read-only
asset/synthetic checks, not evidence of a live pickup transaction.
interaction-checks.json additionally exercises all 23 synthetic free-point
clicks without waiting, right-click buy/use/store/withdraw, drag-only sales, cancellation
of a removed stored item, and the absence of footer-button tooltips. HUD hover
screenshots cover Status, Items, Friends and the restored chat-emote control.
Gauge/item tooltip exports remain separate. The warehouse
row and allocation budget are explicitly synthetic; no service requests are sent.
It also validates closed-panel gauge invalidation, exports clearly named synthetic
XP/stamina/EXP/chat fixtures, checks the compiled/native Windows icon resources,
and writes regional-music.json with region-selection and MP3 decode results.
Decoding audio here does not open a playback device or establish audible parity.
The audit-dat tool distinguishes the seeded LevExp reader from classic item DAT.

`client-tools map-cell <repo> <map-id> <x> <y>` checks original map collision.
`network.ps1 -Action Items -ItemPhase shop|equipment|warehouse|attributes|items|actions
-OutputPath <new-private-report.json>` (Linux: `network.sh items REPORT PHASE`)
tests real transactions only on loopback 39958/35816, account 65066, character
RustAuditArcher/4983956. It refuses the owner fixture; it does mutate that dedicated
test character and requires a prepared disposable server and SQL backup. Endpoint
overrides are not accepted for this action. It never promotes a SQL baseline.

The `actions` phase is limited to the ten native social-action requests and their
matching server echoes; it checks unchanged map/position and raw item records.
It does not grant, equip, consume, allocate or move. Stamina may regenerate.
See [actions and shortcuts](actions-hotbar.md) for the native IDs, UI interaction
checks and original above-chat button findings. Hotbar export checks also verify
normal cursors over shortcut cells and pointing hands over action-panel buttons.

The Linux-only `lab-native-game` command is an explicit owned-child Wine launcher;
see [server lab](server-lab.md). It is not a normal client or verification side effect.

The game defaults to [online login](online-client.md); `run.ps1 -Offline` /
`run.sh --offline` retains the local preview. `network.ps1` / `network.sh` test
the shared Rust transport with loopback fixtures or an explicit native-server
probe. Both platforms also have `private-port-bridge` scripts for verified host
loopback access to an internal Docker backend without giving it a default route.
`run.ps1 -CheckOnlineWorld <private-probe.json>` and
`run.sh --check-online-world <private-probe.json>` replay the native character/item
snapshot through the online asset loader without sockets, audio or a GUI. These
headless content checks include NPC models/standby animation when their native
packets are present in the report; they do not certify a live interactive world. See
[online verification](online-client.md#verification).
`run.ps1 -CheckOnlineWarmup <new-private-report.json>` /
`run.sh --check-online-warmup <new-private-report.json>` instead opens a real
window/GPU against the existing private loopback admin/Test[PM] fixture. It
checks the completed bar/GPU handoff and records five seconds of idle frame
timings, then exits. Use only while that account is free; the report must be a
new file under `private-validation/`. It sends no movement or item grants.
`network.ps1 -Action Movement -TargetX X -TargetY Y -OutputPath <new-private-report>`
and `network.sh movement <new-private-report> X Y` wrap the explicit Rust
`lab-movement-probe`. It checks an adjacent-target walk/run/jump round trip with
fresh admissions and restores the start tile. Check target collision and ensure
the fixture account is free first; this test is separate from normal startup.

`ui-assets.ps1` / `ui-assets.sh` prepare static original login/creation artwork
under assets/ui/5065 using Rust extraction, transparent FFDec button/component and timeline
exports and an offline FFmpeg decode of the embedded logo video.
No Flash runtime runs in the rewritten game. See [native frontend preview](frontend-preview.md)
for setup, local transitions, Ctrl+F2 replay, --scene and interaction PNG output.

`market.ps1` / `market.sh` wrap the Rust NPC review, placement patch, map/spawn
checks and collision-asset bundle. See [Market corrections](market-npcs.md) for
source priority, unresolved identities and the combined SQL/map migration.
`server-baseline.ps1 -Action Promote` / `server-baseline.sh promote` archive the
old verified payload and activate a completed new baseline for fresh setups.

The [protocol investigation](protocol.md) documents offline REA findings and
independent OpenSSL compatibility vectors. `protocol-vectors.ps1` and
`protocol-vectors.sh` verify the public synthetic fixtures or regenerate them
through system OpenSSL in Docker/Podman; reports and regenerated copies use new
private-validation paths. This does not start a VM/server or connect the game.
`protocol.ps1` / `protocol.sh` validate saved greetings or
decrypted packet envelopes without a running VM. The Windows-only
`protocol-capture.ps1` is an optional, explicitly selected original-client
experiment; it is not part of normal rewritten-client launch or validation.

Use `protocol.ps1 -Action Packet -Profile <context>` or `protocol.sh packet
<context> INPUT REPORT` for one plaintext packet without its footer. The Rust
`inspect-packet` command validates the [native field catalog](protocol-packets.md),
preserves unknown fields and redacts creation credentials. Reports stay private.

Native reference administration and English text are documented in
[server commands](server-admin.md) and [English localization](server-english.md).
The [SQL-first server baseline](../server/README.md) replaces copied CQ database
files as the seed for new prepared runtimes. `server-baseline.ps1` /
`server-baseline.sh` prepare it or build a new version using complete database
round-trip fingerprints. Current player data is retained on ordinary startup.
`import-monster-reference.ps1` / `.sh` explicitly copy only the needed 5721
reference files into this repo. Rust `review-monsters` compares IDs/stats and
spawn geography; `patch-monster-names` writes guarded SQL and a change audit.
Windows-only `export-native-server.ps1` and `guest-native-export.ps1` capture
the prepared live VM, restart its writers and perform a one-use authenticated
transfer. The Rust receiver/unpacker bounds sizes, verifies hashes and rejects
unexpected archive entries. Exports and SQL containing players stay private.
The [skill/equipment catalog](server-catalog.md) includes every recovered native
magic type and maximum stored level, proficiency IDs and class equipment sets.
`admin-catalog` in the Rust client-tools binary reads bounded native TSV exports,
the original binary MagicType table and decrypted itemtype data; it writes
Markdown plus native grant-action SQL without changing a character.
`server-catalog.ps1` / `server-catalog.sh` run the isolated read-only export and
the same Rust generator. See the server command guide for invocation and checks.
Windows-only guest helpers `guest-native-rescue.ps1`, `guest-native-settings.ps1`
and `guest-native-equipment.ps1` are scoped to the prepared Hyper-V native lab:
respectively back up/move the PM fixture, persist the requested punishment flag,
and install validated grant actions. They are not Linux server/runtime tools.
`guest-native-progress.ps1` inspects or backs up and repairs the specific PM
fixture's CPs, level and attributes. Its current target and source checks are in
[the fixed-attribute reference](attribute-points.md); it is an explicit guest
maintenance action, not part of ordinary tool verification or game startup.
`server-english.ps1` / `server-english.sh` export a disposable database, prepare
Rust translation jobs, run optional offline inference, and build guarded patches.
Hyper-V staging/application is Windows-only. These tools do not enable networking
in the offline Rust game.

All maintained platform scripts are under scripts/windows/ or scripts/linux/.
Portable utilities are implemented once in [client-tools](../tools/client-tools/Cargo.toml).
Original inputs and research snapshots are copied inside this repository.

See [original-client desktop research](original-client-vm.md) for private Rust
payload packaging, Hyper-V inspection/staging, guest diagnostics, screenshot
decoding and the experimental application-local Flash launcher. These are
reference tools; the rewritten client does not embed Flash.

[Reference-session scope](reference-session.md) explains why the original client
needs a server for creation/loading captures, the native same-VM workflow,
admin/admin fixture, bounded Rust account/relay tools and their validation limits.

The [Rust reference hook](reference-hook.md) routes the original 5065 client's
connections to the same-VM server while keeping its Flash pages. Build it with
scripts/windows/reference-hook.ps1 or scripts/linux/reference-hook.sh; Hyper-V
staging/control is Windows-only. It is separate from the native Rust game.

Owner MP4 references can be indexed with scripts/windows/reference-video.ps1 or
scripts/linux/reference-video.sh and tools/video/Dockerfile. They write bounded
frame/contact-sheet evidence under private-validation. See
[recording identities, observations and commands](login-ui-reference.md#owner-recordings).

## Layout and first steps

| Path | Role |
| --- | --- |
| scripts/windows/ | PowerShell container/bootstrap/native-launch entry points |
| scripts/linux/ | Bash equivalents for Debian, Ubuntu, Fedora, Arch and Bazzite |
| tools/client-tools/ | Rust importer, reference checker, asset/DAT auditors, ZIP writer and REA JSON validator |
| tools/Dockerfile.rust | Rust 1.95, Linux libraries and Windows GNU/MSVC target support |
| tools/rea/Dockerfile | Pinned REA/rea-agents 7.0.0, Ghidra 12.2, Java, Node and archive-inspection environment |
| tools/source-package.txt | Explicit public source-package allowlist |
| assets/5065/ | Imported original game installation, ignored |
| references/ | Imported tools/source/server/archive/cache inputs, ignored |
| private-validation/ | Research and verification output, ignored |
| dist/ | Exported binaries and source ZIP, ignored |

Use [agent workflow](agent-workflow.md) for initial reference copying and
[Linux setup](linux.md) for distro/runtime requirements. No external checkout is
used by normal commands. Optional reference-paths.ps1 / reference-paths.sh set
convenience variables derived entirely from this checkout; they contain no
machine-specific source paths.

## Verification and builds

Original Flash design inspection is development-only; the rewritten client uses
native Rust UI and does not embed Flash. See [login, creation and loading references](login-ui-reference.md)
for scripts/windows/flash.ps1, scripts/linux/flash.sh and the pinned tool image.

The explicitly started legacy-server harness is described in [server lab](server-lab.md).
Use scripts/windows/server-lab.ps1 or scripts/linux/server-lab.sh to inspect,
build its separate image, prepare a new private copy and observe startup. These
actions are separate from the normal Rust verification workflow.

| Task | Windows PowerShell | Linux Bash |
| --- | --- | --- |
| Build image and check workspace | ./scripts/windows/verify.ps1 -BuildImage -Action Tests | bash scripts/linux/verify.sh tests --build-image |
| Format Rust | ./scripts/windows/verify.ps1 -Action Format | bash scripts/linux/verify.sh format |
| Windows MSVC type check | ./scripts/windows/verify.ps1 -Action WindowsCheck | bash scripts/linux/verify.sh windows-check |
| Export Windows GNU executable | ./scripts/windows/verify.ps1 -Action BuildWindows | bash scripts/linux/verify.sh build-windows |
| Export Linux executable | ./scripts/windows/verify.ps1 -Action BuildLinux | bash scripts/linux/verify.sh build-linux |
| Export host Rust utilities | ./scripts/windows/verify.ps1 -Action BuildTools | bash scripts/linux/verify.sh build-tools |
| Check local reference locations | ./scripts/windows/verify.ps1 -Action CheckReferences | bash scripts/linux/verify.sh check-references |

Tests runs fmt check, workspace tests and Clippy with warnings denied.
WindowsCheck does not link an MSVC executable. Windows exports use
x86_64-pc-windows-gnu; Linux exports use x86_64-unknown-linux-gnu. Defaults are
Debug; use -Configuration Release / --release for release exports.

Game outputs are dist/windows-x64/debug/conquer-sandbox.exe and
dist/linux-x64/debug/conquer-sandbox. Utility outputs are
dist/tools/windows-x64/client-tools.exe and dist/tools/linux-x64/client-tools.

The Rust image is preservation-co-rust:1.95.0. Windows uses the existing dedicated
registry/build volumes. Linux uses preservation-client-linux-cargo and
preservation-client-linux-target with host UID ownership. Source is mounted
read-only except Format; exports mount only their dist directory writable.
An initial build/dependency download requires networking.

## Native run

```powershell
./scripts/windows/run.ps1
./scripts/windows/run.ps1 -Map 1036 -Body 1
./scripts/windows/run.ps1 -CheckAssets
./scripts/windows/run.ps1 -HelpOnly
```

```sh
bash scripts/linux/run.sh
bash scripts/linux/run.sh --map 1036 --body 1
bash scripts/linux/run.sh --check-assets
bash scripts/linux/run.sh --help-only
```

Build the same configuration before running it. Native launch defaults to
assets/5065; optional asset arguments must stay inside the repository.
For uncommon options, invoke the exported executable directly: it accepts
--assets, --map, --body, --spawn X Y, --check-assets and --help.

The current scene is offline. Left click/hold moves, Ctrl+click jumps,
Shift+click turns, slash toggles walk/run, Space stops after the current segment,
and Escape exits. character.ini is compiled into the executable.

## Asset and content utilities

### Frozen reference baseline

Use [the compatibility target](compatibility-target.md) for the authoritative
corpus fingerprint, known gaps and original/rewrite comparison cases.

| Task | Windows | Linux |
| --- | --- | --- |
| Initial full installation snapshot | ./scripts/windows/baseline.ps1 -Action Snapshot | bash scripts/linux/baseline.sh snapshot |
| Verify unchanged reference | ./scripts/windows/baseline.ps1 -Action Verify | bash scripts/linux/baseline.sh verify |

Both wrappers build the Rust utility in the container and run it natively to avoid
slow per-file container bind-mount IO. Defaults are assets/5065 and
private-validation/baselines/5065-original.json. Use -AssetsPath/-Manifest on
Windows or --assets/--manifest on Linux for other repository-local paths.
The manifest's parent is created for snapshots; existing manifests are never
overwritten. Close the original client/patcher and keep files quiescent. Verification
hashes every file again and fails on missing, changed or added files; it does not
silently repair or delete anything. Keep full manifests private and preserve the
public fingerprint in docs/compatibility-target.md.

Direct commands: `client-tools reference-snapshot <installation> <manifest.json>`
and `client-tools reference-verify <installation> <manifest.json>`.

### Existing asset checks

| Task | Windows | Linux |
| --- | --- | --- |
| Existing smoke check for all four bodies | ./scripts/windows/verify.ps1 -Action CheckAssets | bash scripts/linux/verify.sh check-assets |
| Complete map catalog inventory | ./scripts/windows/verify.ps1 -Action AuditAssets | bash scripts/linux/verify.sh audit-assets |
| One map | ./scripts/windows/verify.ps1 -Action AuditAssets -Map 1002 | bash scripts/linux/verify.sh audit-assets --map 1002 |
| Classic DAT verification | ./scripts/windows/verify.ps1 -Action AuditDat | bash scripts/linux/verify.sh audit-dat |
| All non-export checks | ./scripts/windows/verify.ps1 -Action All | bash scripts/linux/verify.sh all |

The Rust CLI exposes audit-assets, audit-dat, import-references, check-references,
package-source and validate-evidence. Run its --help for direct usage.

- audit-assets uses the client's actual resolver and map loader and prints TSV.
  A successful process may still report individual missing/unsupported maps.
  The supplied catalog has 153 IDs, of which 144 load; IDs 1712..1720 reference
  missing Kunlun files. Full inventory is slow; use --map for focused changes.
  Terrain texture/GPU parity is not checked, and counts describe retained fields.
- audit-dat checks the supplied itemtype/Monster headers and byte-exact codec
  round trips, and verifies plaintext Server.dat. It exports no decrypted tables.
  The Monster first-section check is specific to this supplied installation.
- sandbox_data::dat is the reusable classic byte transform. File extensions do
  not select a universal DAT codec. Binary MagicType.dat and plaintext Server.dat
  must not be passed through it indiscriminately.
- CheckAssets decodes the original frontend music/UI clips and exercises selected movement/pose, character texture, movement-audio
  and available minimap content. It does not prove rendering or live login.

## REA

Build the analysis image using the local copied Ghidra archive:
```powershell
./scripts/windows/rea.ps1 -Action Image
./scripts/windows/rea.ps1 -Action Imports
./scripts/windows/rea.ps1 -Action Trace -Query TQServer
./scripts/windows/rea.ps1 -Action Decompile -Query 0x004e34ce
```

```sh
bash scripts/linux/rea.sh image
bash scripts/linux/rea.sh imports
bash scripts/linux/rea.sh trace --query TQServer
bash scripts/linux/rea.sh decompile --query 0x004e34ce
```

The default input is assets/5065/Conquer.exe. Select another local binary with
-BinaryPath / --binary. Actions Analyze/analyze, Search/search, Trace/trace and
Decompile/decompile, Function/function and Xrefs/xrefs use Ghidra;
Imports/imports reads PE imports directly. Function returns a complete dossier
including instructions; Xrefs accepts an address, while Trace searches literals.
Search is literal. For advanced regex, mapping, instruction, bulk-export or
archive work use the [REA 7.0.0 CLI](https://github.com/morluto/rea/blob/rea-agents-7.0.0/docs/getting-started/cli.md)
inside the local image. Addresses above belong to the executable in the audit.

The image is preservation-co-rea:7.0.0 and its maintained recipe is here.
The `rea` and `rea-agents` commands come from the same pinned npm package.
See [REA version and local documentation](rea.md) for the release identity,
offline docs/workflow snapshot and version-specific evidence paths.
If references/tool-downloads/ghidra_12.2.zip is absent, Image downloads the pinned
official archive through a container; the Dockerfile verifies SHA256 before use.
No image build uses another local repository.

Analysis disables container networking, mounts input read-only and saves
hash-keyed snapshots/results to private-validation/rea/. The Rust validator
rejects malformed/error/noncanonical JSON even when REA exits zero. It does not
prove the confidence or completeness of a successful analysis.
Live Windows-process instrumentation is separate from static Linux-container
analysis. No old executable is launched by these helpers.

## Copied format and launcher tools

Paths below are relative to references/felixco/. These are selected research
snapshots with original notices, not complete builds of the entire 5721 project.
They are not dependencies of the rewritten client's executable.

| Tool/source | Purpose and reuse boundary |
| --- | --- |
| src/Client/FelixCo.GameClient.Scene | C++ DMap/puzzle/WDF/DDS/C3 readers, scene/collision rendering, software/D3D11 comparisons and bounded caches. Adapt verified algorithms/fixtures to Rust; keep wgpu and verify 5065 layouts. |
| src/Client/FelixCo.DatCryptor | Classic DAT codec plus separate 5721 RSA/gzip Server.dat handling. Classic codec is now Rust; the RSA workflow does not apply to supplied 5065 Server.dat. |
| src/Server/FelixCo.DMapLoader | C# map/scene collision, rectangular indexing, 16-bit heights, cache fallback and atomic publication. Verify signedness/object layouts; .smap is a tool cache, not original DMap. |
| src/Client/FelixCo.Launcher.Core | C# configuration, executable profile and session behavior; copied shared core sources aid inspection. Profiles are version-specific. |
| src/Client/FelixCo.Launcher.Hook | C++ native hooks, bridge/fingerprinting and diagnostics. No 5721 address/patch bytes are valid by assumption for 5065. |
| src/Client/FelixCo.Launcher.Hook.Proxy | Shared hook source built as dinput8.dll; relevant to original-client instrumentation, not required by Rust runtime. |
| src/Client/FelixCo.Launcher.Loader | .NET x86 launcher and native hook initialization. This is not our Rust client's launcher. |
| src/Client/FelixCo.Launcher.Rust | Experimental Rust launcher/preview reference; separate workspace/toolchain, not our build driver. |
| tools/ClientReanalysis and scripts/Invoke-ClientReanalysis.ps1 | Original analysis recipe/workflow retained for provenance; use our maintained REA wrappers and recipe. |

references/conquer/emulators/ contains COPS, Redux and ConquerServer sources.
They are secondary algorithm/packet references, not proven modern production
servers. references/conquer/TQServer/ is the isolated original-server candidate;
its revision/startup/login compatibility is still unverified.
references/conquer/Loader.rar was statically inspected; no loader encryption
replacement was identified in the inspected paths. See [the audit](5065-audit.md).
Do not start legacy servers as a routine tool prerequisite.

## Source packaging and validation limits

```powershell
./scripts/windows/package-source.ps1
```

```sh
bash scripts/linux/package-source.sh
```

Both build/run the same native Rust ZIP writer. It uses tools/source-package.txt,
writes through a temporary archive, sorts entries and preserves executable modes
for Linux scripts. Stored ZIP entries avoid an extra compression backend.
Output is dist/Preservation-Conquer-Skeleton-Source.zip. Private roots, symlinks
and unlisted assets are excluded/rejected. Include new maintained sources in
the allowlist; never add copied references or evidence.

The earlier 48 client/data tests and native Debug builds passed. New tool checks,
platform-script checks and copied-reference validation are recorded in the final
verification for this layout. Debian-container testing does not certify Fedora,
Arch, Ubuntu, Bazzite, rootless Podman or every GPU; native distro testing remains
required. A build, headless asset check, screenshot and real server session are
different results.

## Verified repository-local workflow

`server-baseline.ps1 -Action Refresh` and `server-baseline.sh refresh` rebuild a
current-state SQL baseline without applying patches. They restore twice, compare
all row/schema fingerprints, and preserve the verified Market assets only when
the live capture matches. Promotion archives the preceding baseline. Windows
Prepare/native packaging defaults use the active manifest hash in the directory
name, preserving old preparations. See [the server baseline guide](../server/README.md).
The Windows export helper verifies creature readiness after restart and supports
`control-private-vm.ps1 -Action NativeExportResume` for transferring the latest
already completed snapshot after a transfer/restart failure. Resume checks every
payload hash; it does not take a fresh capture. Inspect its captured timestamp
before promoting. The temporary receiver/firewall rule is cleaned up with the
export helper's Status action after receipt, or Stop on cancellation/failure.

The Windows-only Hyper-V desktop launcher is installed with
`scripts/windows/stage-server-shortcut.ps1` from an administrator host shell.
It copies versioned repo helpers into the prepared Win8.1Pro32bit guest and
creates **Lab Server** on its desktop. `guest-server-desktop.ps1` checks service
identity, routing, account/game readiness and punishment-off; it retains live
player data. `guest-native-vip.ps1` is separate one-time account maintenance,
with backup and SQL read-back. See [desktop startup](server-prison.md#desktop-startup-in-the-prepared-vm).
`guest-native-creatures.ps1` verifies the creature service's connection at both
endpoints and can restart only a disconnected prepared NpcServer. The maintained
bootstrap waits for the game listener and desktop READY requires that connection.
`control-private-vm.ps1 -Action NativeWorld [-Page 1]` provides read-only spawn
counts/reference checks and service connections/logs. VIP=6 in the account
database does not implement the later patch 5072 in-game VIP services in 5065.
There is no Linux equivalent for controlling this Windows Hyper-V guest;
portable lab/container scripts remain under `scripts/linux/`.

The reorganized workspace passed 51 tests (48 client/data tests plus three tool
regressions), formatting, Clippy with warnings denied and the Windows MSVC type
check. The Rust importer copied 10,875 files and the reference checker confirmed
all required locations inside the repository. DAT audits and a selected-map
inventory ran against those local copies.

The Windows native launcher passed help and the Twin City headless check using
the default local installation. Bash syntax/help checks and the Linux native run
script's help/headless check passed inside the Debian build container. The REA
image rebuilt from the local recipe/cache and its PE-import evidence passed Rust
validation. Source packaging produced 80 public files with private inputs and
game binaries excluded.

These checks do not certify graphical execution on all five distributions,
rootless Podman/SELinux integration on a real Fedora/Bazzite host, or a live
original-server session. Imported source READMEs/configuration may retain their
historical paths; our maintained entry points use only the local copies.

NPC interaction checks: `network.ps1 -Action Dialog -NpcId <id> -OutputPath <new-private-report>` /
`network.sh dialog <new-private-report> <id>` run an explicit native open/cancel
probe against the free admin fixture, with no gameplay choice selected.
The same `network-smoke` now also checks encrypted dialog/input/choice/cancel and
portal/map-transfer lifecycle on synthetic loopback sockets. Use `run.ps1
-ExportNpcDialog <new.png>` / `run.sh --export-npc-dialog <new.png>` for a headless
original-art panel preview. See [online client](online-client.md) for boundaries.

Content and interface inventory: `content.ps1 -Action Audit -OutputPath ...` /
`content.sh audit ...` use Rust `audit-content`; `ExportInterface` /
`export-interface` export original Control.Ani artwork. See
[content coverage](content-coverage.md). The direct `export-interface` command
also accepts explicit bitmap paths. `network` Creation tests require the separate
fresh fixture described in [server lab](server-lab.md), never the main account.

The world-UI export also writes shop-followup-checks.json and
shop-native-controls.png for the original shop arrows/footer, four above-chat
entry icons and a synthetic damaged-item repair dispatch/cancellation check.
It never sends the repair. cool-effect-N.png, cool-effect-sequence.png and
cool-effect.json are explicit software-rendered world-pose/Super armor fixtures.
The creation audit additionally checks all sixteen native armor-only Cool
profiles, decoded textures, finite geometry and one-cycle expiry.
The same export decodes the actual Npc.ani and Fix.cur inputs into
npc-cursor-N.png, npc-cursor.json and repair-cursor.png, without creating OS
cursors or taking desktop input. Interactive cursor selection is a separate check.

The world-UI export also includes content-sized NPC dialog fixtures (two columns,
maximum six rows, preserved overflow links, no-options cancellation) and the
native gold Shopping Mall with decoded CP prices and socket-free buy dispatch.
See world-ui.md for file names and the live-purchase verification limit.

The shortcut export now includes hotbar-use-0.png through -8.png, native 50ms
ItemUse timing and registration, corrected GUI130-1021 bounds, held-drag capture
and synthetic full-HP/full-MP silent-use checks. The Mall export uses full colored
item tooltips rather than a one-line price label. See actions-hotbar.md.
