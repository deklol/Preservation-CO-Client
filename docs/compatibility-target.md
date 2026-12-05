# 5065 compatibility target

This is the stage-1 contract for the rewrite. The authority is the supplied
original installation in `assets/5065`, identifying itself as version **5065**.
Reproduce its appearance, input and server-confirmed gameplay on Windows 11 x64,
then validate the same behavior on native Linux (Debian/Ubuntu/Fedora/Arch/Bazzite).
The current Rust executable is an offline sandbox, not a complete replacement.
The replacement UI must be native Rust: original Flash is a behavioral/artwork
reference, not a runtime dependency. Include the full Server.dat group/server
hierarchy, character creation and loading/transition screens in UI parity checks.

The original server's revision and live client interoperability remain unverified.
COPS, Redux and the 5721 FelixCo snapshots are supporting references; their features,
packet fields, offsets and rendering choices do not define 5065 correctness.
Production security remains stage 14, after audio/environmental presentation.

## Frozen input identity

Run from the repository root with the original client and patcher closed:

```powershell
./scripts/windows/baseline.ps1 -Action Snapshot
./scripts/windows/baseline.ps1 -Action Verify
```

```sh
bash scripts/linux/baseline.sh snapshot
bash scripts/linux/baseline.sh verify
```

Snapshot streams SHA-256 over **every regular installation file**, including loose
files, configuration, archives and binaries. Its sorted JSON records relative
paths, byte lengths and hashes, schema 1 and version 5065. It omits timestamps and
machine paths so an identical installation produces identical JSON bytes.
The manifest is local at `private-validation/baselines/5065-original.json`;
the public anchor below identifies that exact manifest without bundling assets.
Snapshot refuses to overwrite it. Verify fails on missing, changed or added files.
Symlinks and unsupported filesystem entries are rejected.

Hashing is a sequential observation, not an atomic filesystem snapshot. Keep the
tree quiescent and verify after recording. These hashes identify the owner's
supplied corpus; they do not prove publisher authenticity or a complete release.
Copy the manifest with any private evidence handoff and check its hash against
this document. Hashes alone cannot restore missing original files.

Reference use can alter configuration/logs. Keep this imported tree as the
baseline; use a separate repository-local, ignored working copy for original
client/server sessions. Record deliberate mutations and their hashes separately.
Do not regenerate the baseline to hide a verification failure. A content change
requires a new manifest name, documented reason and updated public anchor.

<!-- BASELINE-ANCHOR -->
Initial snapshot (2026-11-29): **7,780 files**, **1,303,934,126 bytes**.
Manifest SHA-256:
`de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1`.
Full verification passed on 2026-11-29 with no missing, changed or added files.
Repeat verification before treating a later session as using this baseline.

| Reference file | Bytes | SHA-256 |
| --- | ---: | --- |
| Conquer.exe | 1593344 | `97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89` |
| Net.dll | 114688 | `89fc6bd533530684aca82dee5748ccea06bc0918986e057e6e158505a49fb3b0` |
| version.dat | 4 | `09c8798b150c5a2e68b678431f10dd92509346c6325f447fc04ef85cd41fab26` |
| ini/GameMap.dat | 4985 | `d89a533aeb9fdbc4038d36b901455ee569cb8a1d3765438ace945ade9a179956` |
| ini/itemtype.dat | 890629 | `391f9e6272531ce1ca3a246afa852add101c789894e424f6738cd6426363b815` |
| ini/Monster.dat | 127450 | `cb2e8d80c2cf4d7fc545610339b4dde392e63cbaccef48148bb537f225180c44` |
| ini/MagicType.dat | 1043320 | `6083c0d8ca72dd3c8d17d5c641b2583d4b2c066cfc307a0fe40cc2dbaa6b260e` |
| data.wdf | 392245257 | `fc628e4adeb7de48b0b7cde3c7793c7177a289a6defe9b90a33a1f683dcdb132` |
| c3.wdf | 359069116 | `ab68f57cc24ae10052031583ce7aa4676247fe8dde5a7bdd98e572adcf7b7243` |

The loose-file inventory includes 4,421 DDS images, 768 JPEGs, 702 C3 files,
425 WAVs, 194 scene files, 144 DMaps and 143 PUL files. These are physical file
counts, not decoded assets or distinct map IDs; archive members are not expanded.
<!-- /BASELINE-ANCHOR -->

## Confirmed scope and evidence limits

| Area | Evidence in the supplied corpus/current source | Compatibility requirement |
| --- | --- | --- |
| Version and transport | version.dat is 5065; original Conquer.exe/Net.dll statically inspected | Original-session framing, IV direction and login semantics still need captures; keep a replaceable legacy compatibility profile |
| Maps | 153 IDs, 124 DMap/tile-size pairs; 144 IDs/115 files loaded in the recorded inventory | Preserve original coordinates, terrain, scenes, depth, collision and transfers; loader success does not prove visual fidelity |
| Missing content | IDs 1712–1720 refer to unresolved kunlun1–9 DMaps | Known corpus gap; retain explicit failures until matching content or evidence resolves the catalog entries |
| Appearance | Four body variants; local armor/weapons/hair; idle 100, walk 110/111, run 120/121, jump 130 | Match motion timing, facing, occlusion and authored material behavior; other actions remain to implement/verify |
| Content codecs | itemtype.dat/Monster.dat classic DAT headers and round trips verified; Server.dat plaintext INI | Select codecs by verified format, preserve original bytes/encoding; MagicType.dat is a distinct binary format |
| Input and movement | Offline pathfinding, collision and jump tests; original-derived catalog/direction rules | Compare original and rewrite paths, stop behavior, run toggle, turning, jump/clamping and correction behavior |
| Audio | Movement sounds decode; local selection rules tested | Playback/timing/volume, ambient, regional, remote and combat sounds need original comparison |
| Gameplay/UI | No Rust network session or complete interface | Login/creation, world actors, inventory, skills/combat, NPC/shops, social windows, chat/IME and persistence are required candidates from the roadmap; exact 5065 variants require observation |

Detailed source and static-analysis findings are in [the audit](5065-audit.md).
The existing map inventory is local at `private-validation/audit-5065/maps.tsv`.
It predates this snapshot; its structural counts are recorded evidence, not a
fresh full-map scan tied cryptographically to the new manifest.

## Comparison cases

Each case needs **two independent results**: original observation and rewrite
result. A Rust unit/headless pass is not an original-client comparison pass.
All paired original/rewrite comparisons below are pending. Cases requiring a live
server start after stage 2 establishes an isolated compatible environment.

| Case | Setup and action | Observable acceptance | Current supporting evidence |
| --- | --- | --- | --- |
| C01 Start/login | Launch original working copy; group/server selection, pagination and persistence; valid/invalid credentials; select/create character; loading/world entry | Same ordered catalog, states, fields, loading transitions, errors and disconnect behavior; no plaintext credentials in evidence | Native Rust UI unimplemented; static design plus owner recordings of login, creation, required re-login and world entry; paired comparison pending |
| C02 Twin City still frame | Map 1002, cell 430,380; match body/equipment/hair/name and direction | Same terrain/scene placement, character anchor, depth, labels and minimap projection | Headless map/body checks; screenshots pending |
| C03 Body/action matrix | Bodies 1–4, eight facings; idle/walk/run/jump with matching equipment | Same silhouettes, attachments, material keys, action IDs and foot alternation | Catalog/skin-influence tests; original frames pending |
| C04 Ground movement | Straight and diagonal routes; wall, blocked corner, held click; turn/run toggle/stop | Same accepted cells/facing and stop semantics; measured timing by action | Path/collision/direction tests; original route and timing pending |
| C05 Jump boundaries | Short/maximum/over-range jumps; blocked landing; change input mid-flight | Same accepted landing, facing, arc and timing; no terrain escape | Clamp/angle/headless checks; original sequence pending |
| C06 Terrain/occlusion | Walk behind/in front of Twin City structures, walls and raised ground | Same visible ordering, elevation, shadow and click-to-cell mapping | DMap/projection tests; paired scene pending |
| C07 Map variety | Twin City 1002, market 1036, effect-heavy 1354; portal and return | Matching terrain, scenes, effects, spawn/transfer and resource lifetime | Loader inventory only; transfers/effects incomplete |
| C08 Missing content | Request IDs 1712–1720 using this corpus | Explicit missing-content result; do not claim parser or visual compatibility | Nine unresolved references in inventory |
| C09 Remote world | Second player/NPC/monster/drop enters/leaves view; correction and reconnect | Same actor identity, appearance, state ordering and authoritative movement | Networking/entity model pending |
| C10 Interface/input | HUD/chat/IME, inventory/equipment, skills, dialogs, shops, warehouse, trade, social/settings | Same layout/content and input/focus behavior at matched resolution/DPI | Original recording covers HUD, selected NPC dialogs, options and shop/inventory windows; Rust interface, IME and broader cases pending |
| C11 Combat/progression | Attack/cast, damage/status, death/revive; acquire/equip/use item, XP | Match server-confirmed transitions and action/effect presentation | Pending protocol/world/combat stages |
| C12 Sound/environment | Walk/run with weapon variants; silent entry; enter region; combat/weather | Match selected clip, trigger, loop/stop, gain and environmental behavior | Movement decode/selection checks; playback comparison pending |
| C13 Lifecycle | Resize/focus loss/frame stall; portal/disconnect/reconnect; close/relaunch | Correct state/timing, persistence and resource recovery | Native interactive/server cases pending |
| C14 Native platforms | Repeat applicable cases on Windows DX12/Vulkan and Linux Vulkan/X11/Wayland | Same gameplay/state/appearance with recorded driver/backend differences | Builds/headless checks exist; GPU/input/audio matrix pending |

## Capture and acceptance procedure

See [login UI references](login-ui-reference.md) for the original group/server,
creation and loading evidence and the explicit native Rust/no-Flash requirement.

1. Verify the baseline before a session. Record the full manifest hash, source
   commit, original binary hashes, working-copy differences and server identity.
   Server identity is “unverified” until stage 2 establishes it.
2. Record case ID, map/cell/direction, body/equipment/hair, other actor state,
   input sequence, capture time, OS/GPU/driver/backend, physical viewport, DPI,
   display refresh, VSync/frame limit, audio settings and relevant client settings.
   Do not reuse 5721 addresses or undocumented defaults as 5065 observations.
3. Match the original's supported **physical viewport and DPI** on the rewrite.
   Its current default is 1366×768; that is not evidence of an original supported
   resolution. Save lossless PNG stills and frame-timestamped video for motion;
   keep unedited originals. Synchronize action/camera/animation phase before
   comparing. Record the original resolution options when first observed.
4. Store private results under `private-validation/comparisons/<case>/<run>/`:
   `session.json`, `original.png`, `rewrite.png`, optional `difference.png`,
   `original.mp4`, `rewrite.mp4`, and a findings note. Record file hashes and
   timestamp units. Redact account/player identifiers before sharing evidence.
5. For deterministic data, require exact parsed/wire values and accepted cell
   sequences. For timing, report frame quantization, timestamp uncertainty and
   repeated measurements before selecting a tolerance. For images, inspect
   matched regions/anchors, occlusion, transparency, text, effects and minimap;
   a low global pixel error alone is insufficient. Preserve failure images.
6. Mark each case `pending`, `pass`, `fail`, or `blocked`, with evidence paths and
   limitations. No numeric timing/pixel tolerances are frozen before original
   captures exist. Propose tolerances from those measurements and document them;
   never declare parity by relaxing a threshold to fit the rewrite.

Suggested session record (fill every unknown rather than implying a default):

```json
{
  "case_id": "C02",
  "status": "pending",
  "reference_manifest_sha256": "REQUIRED",
  "rewrite_commit": "REQUIRED",
  "server_identity": "unverified",
  "map": 1002,
  "cell": [430, 380],
  "appearance": "record body, armor, both weapons, hair, labels and facing",
  "viewport_physical": null,
  "dpi_scale": null,
  "environment": "record OS, GPU, driver, backend, refresh and audio settings",
  "input_sequence": [],
  "evidence": [],
  "limitations": "No original capture yet"
}
```

## Stage-1 handoff

Stage 1 is complete for target definition: the corpus was snapshotted and fully
verified, its identity and known gaps are recorded, and repeatable comparison
cases are defined. It does not certify visual parity or execute server-dependent cases.
Stage 2 must establish the original-server revision and isolated sessions before
those pending observations can become evidence. Recheck the manifest whenever
content changes; preserve this baseline and document any replacement explicitly.

The baseline implementation passed workspace tests (53 total), formatting,
Clippy and Windows MSVC type checking. Its regressions cover SHA-256 against a
known vector, content/membership changes, baseline overwrite refusal and unsafe
manifest names. The actual full snapshot/verification ran with the native Windows
tool built in Docker; the Linux wrapper has syntax/help coverage. Native Linux
baseline execution and interactive original comparisons remain unverified.
