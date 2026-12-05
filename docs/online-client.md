# Online and offline launch modes

Moving creatures/remote-player records and initial combat paths are now
implemented; see [actors and combat](actors-combat.md) for native packet evidence,
explicit disposable probes and remaining acceptance gaps. Real creature spawns,
melee/kill results, Phoenix and Aegis4 have been observed. Remote-player sessions,
manual spell confirmation, complete death/revive and interactive visual parity
remain unfinished; this is not complete online combat.

The top-left world label now follows the native English server/coordinates/ping/
FPS/date/weekday/time format. Native 1033 time updates and 1009/27 ping replies
are handled by the shared transport; ping scheduling stays on its worker, separate
from movement and rendering. Unknown ping/time stays unknown, and the server
calendar advances monotonically across map changes. See [world UI](world-ui.md#top-left-world-information)
and [the packet catalog](protocol-packets.md#world-info-clock-and-ping-december-5).
This adds compatibility RTT measurements, not complete heartbeat/anti-cheat or
modern production security. The December 5 encrypted loopback tests remain
synthetic and do not log in to an occupied owner account.

The configured private compatibility bridge supplies a missing calendar from its
server-side UTC clock before the account redirect. Account admission accepts up
to three calendar preludes under the shared 15-second deadline and keeps the
receive cipher continuous; game admission no longer erases the received clock.
This fixes live dashes without a client-PC clock fallback. Unmodified remote
servers that supply no calendar still show unknown time. See
[server clock configuration](server-lab.md#compatibility-server-clock).

December 4 input follow-up adds native-style inventory controls/quality effects
and item tooltips, right-click use/equip/unequip, dragging between inventory,
equipment and the floor, and native unequip ordering. Unfocused rendering
continues while movement/input is canceled. Recorded-snapshot input checks and
the scoped focus test are documented in [world UI](world-ui.md#original-client-interaction-evidence);
they are separate from live consumable/equipment transaction verification.

December 3 additions: silver shops, warehouse items/savings, inventory/equipment
transactions, consumables, floor drops/pickup, attribute spending, battle-power
breakdown and editable shortcuts. Native disposable-fixture receipts and explicit
limits are in [world UI](world-ui.md#npc-services-and-inventory). They do not change
the saved owner character or SQL baseline. Combat and remote actors remain pending.

**Online is the default.** `--offline` explicitly selects the existing local
login/creation/world preview. Both modes use the same executable and original
native Rust interface. There is no automatic preview fallback after a failed
login, disconnect or timeout.

## Verified connection boundary

The shared `sandbox-net` crate owns a cancellable worker with real TCP sockets,
bounded packet reads, timeouts, classic account encryption, redirect/account
acknowledgement, DH/Blowfish-CFB64 exchange, admission and user-info reception.
It then sends the original ordered world-entry requests: general actions
74, 75, 76, 77, 78, 97 and 130, retaining the server's initial map, coordinates
and facing. Initialization has an absolute 30-second deadline; unrelated packets
cannot keep it pending indefinitely. Later acknowledgements must match the
character identity and expected stage. Duplicate/out-of-order replies cannot
advance the sequence. The native type-74 receiver substitutes its own character
identity, so that reply's actor field is deliberately not used as an identity check.
The offline cryptographic verifier uses the same Blowfish implementation.
Passwords and tokens are not logged or saved in account history. Online and
offline histories are separate ignored files in the UI cache.

The December 2 Windows and Linux Rust transport probes authenticated through the loopback
proxy to a separate Docker copy of the supplied native server. It received
**Test[PM], level 130, profession 15 (Trojan)** with valid encrypted user-info.
This real admission result is separate from the synthetic socket checks.

The subsequent native Windows and Linux probes completed that entry sequence and received
map **1002 (Twin City), (444, 453), facing 0** for Test[PM]. Transport reports distinguish
`nativeWorldEntryObserved` from `nativeAdmissionObserved` and
`onlineWorldPlayable`.

After synchronization, a background asset worker prepares the **server-backed
scene**. It uses the received map/coordinates/facing,
character name/body/profession/hair, equipped armor/dye and weapon slots. Asset
failure returns to online login with an error; it cannot fall back to the local
profile or relocate a blocked server spawn. Cancellation discards pending asset
results. This stage is implemented and checked headlessly against native data;
the updated interactive scene still needs visual verification.

The native Windows/Linux probes decoded all **36 item records**, including main
club 480339, off-hand sword 420339 and armor 130109 with Black Tulip dye 2. This
is the preserved server inventory, independent of the offline level-120 loadout.
The Linux connection remained open for a 30-second post-entry observation.
Initial item add/update records are bounded to 512 distinct IDs; mode-4
other-player equipment is excluded. Full native packets retain unknown fields.

Nearby **static NPCs** now have native type-2030 spawn/update decoding, type-1010
subtype-132 despawn handling and a server-owned visibility store. At the current
position the Windows probe received GhostMaster (437,444), TCCaptain (435,438)
and Conductress (435,440). Their catalog models, textures, standby motion tracks
and finite animated vertices pass the same headless snapshot check.

NPC state is coalesced separately from the UI event queue, capped at 512 visible
IDs. Duplicate packets do not change its revision. Background model preparation
caches at most 256 appearances per session; names are cached per entity and
removed on despawn. Rendering uses the original npc.ini, 3DSimpleObj.ini, C3
catalogs and Action.dat timing, with the shared skinning influence rule. It adds
NPC shadows/names and keeps their geometry in scene zoom and map painter order.
Each actor receives a fresh local mesh depth buffer while retaining the color
buffer. This avoids unrelated actors occluding each other through local Z values.
These rendering changes still need interactive visual/performance verification.

The initial renderer deliberately supports ordinary alpha-blended NPCs with
FixDir=0 and no separate NPC effect. Other appearance profiles log one failure
per cached appearance and are omitted; no player model is substituted. NPC
name/visibility rules, fixed direction, additional blends/effects and full pose
parity remain incomplete. Monsters/guards, remote players, drops and their
movement use other packet/model profiles and are not implemented by this work.
Server map transfers now reload the destination scene; see the interaction section below.

**Online walking, running and jumping are enabled.** Left-click selects a route;
holding the button and moving the cursor changes the goal. `/` toggles walk/run,
Ctrl+left-click queues a jump, and Space cancels future movement. Routes use the
existing map collision/A* planner; jump landing uses the same distance/elevation
checks as the offline preview. Native server responses remain authoritative.
Shift+left-click turns in place online and offline. Ctrl+F2 disconnects and returns to login;
Escape opens the world exit panel. Cancellation/closing shuts down the owned
socket. Offline guild/rank and health values are never used online. Maximum HP
is not present in user-info, so its bar is hidden until authoritative maximum HP
updates are implemented. Face/headgear appearance parity is still incomplete:
the supplied armet catalog has no 117/118 family, so earrings/coronets currently
retain the server hairstyle; their native visibility rule remains unverified.
Preview timers cannot advance online login into creation or the world.

The network worker schedules movement on real monotonic time with the authored
foot-clip durations, independently of redraws and incoming traffic. The UI only
submits a bounded, coalesced intent; it never performs socket writes. The worker
services that intent while polling reads and during fragmented packet reads,
preserving one continuous negotiated transmit cipher. Routes have at most 256
cells, replacement plans must start at the currently committed endpoint, and
stalls do not cause a catch-up burst of walk packets. The renderer samples the
current step's time/progress directly, including the existing jump arc, facing,
left/right foot actions and movement sounds. Offline simulation stays separate.

Native type-1010 subtype 108 cancels the route and interpolation, advances a
correction epoch and replaces position from words 16/18. The client replies with
138 using packed coordinates at 12 and current facing, as the original does.
Queued intents from the old epoch cannot resume movement. Own jump echoes (133)
confirm a destination without starting a second jump; same-map location actions
are applied as corrections. Out-of-map positions fail explicitly. Focus loss,
Space and exit modals stop future steps while the already transmitted step ends.

The December 2 Windows and Linux native probes verified a walk, a run and both jump
directions through fresh admission after every action. Test[PM] returned to
(444,453), and item identities/types/slots/dyes were unchanged. These are real
native-server position observations, separate from synthetic forced-correction
tests. Exact native timing parity, long-session/heartbeat behavior and interactive
visual/input verification still need comparison work.

NPC conversations, portal transitions, online creation, continuing local attributes,
inventory/equipment and supported NPC services are implemented. Combat, moving
entities and automatic reconnection remain pending. This is not complete online gameplay.

## Run the client

```powershell
./scripts/windows/run.ps1
./scripts/windows/run.ps1 -Offline
./scripts/windows/run.ps1 -Offline -Scene
```

```sh
bash scripts/linux/run.sh
bash scripts/linux/run.sh --offline
bash scripts/linux/run.sh --offline --scene
```

Raw executable arguments include `--assets assets/5065`. No mode flag means
online; `--online` is also accepted explicitly. `--scene` and frontend
export/benchmark options require `--offline`. Headless asset checks open no sockets.

Online loads the repository's **server/Server.dat**, located next to the imported
assets tree; offline uses the frozen assets/5065/Server.dat. Override with
`-ServerCatalog <repo-file>` / `--server-catalog <file>`. Groups, display names,
wire realm names and endpoints remain data-driven. Authentication uses ServerNameN.

The local catalog targets account 127.0.0.1:9958 and explicitly sets
GameIp1=127.0.0.1 / GamePort1=5816. Both optional override fields must appear
together. Original catalogs omit them and follow the returned address on native
port 5816; the account reply's trailing port is not silently used. Only numeric
IP endpoints are currently supported.

The game has no original-client loopback/self-IP rejection. It accepts
127.0.0.1, LAN addresses and other configured IPs; the verified Docker test used
127.0.0.1. Only the separate hardcoded-admin lab probe restricts its destination
to host loopback. Docker forwarding and the original Flash client's address
checks are separate from the rewritten client's endpoint handling.

Compatibility mode fingerprints and reads the original client as data to obtain
its mathematical cipher constants; it never executes it. It accepts the two
verified 512-bit DH groups and generator 5. The six admission bytes use the
native helper's empty, zero-initialized value; other producers/policies for that
field remain separate research work.

## Isolated Docker server

These commands create fresh named copies from the repo baseline. Existing names
are refused rather than replaced. They do not redeploy the working VM.

```powershell
./scripts/windows/interactive-server.ps1 -Action Start -ContainerName preservation-co-online -LabPath private-validation/server-lab/online-client
# Wait for the backend log to report ready, then:
./scripts/windows/private-port-bridge.ps1 -Action Start -BackendContainerName preservation-co-online -ContainerName preservation-co-online-bridge -LabPath private-validation/server-lab/online-client -AccountPort 9958 -GamePort 5816 -NoCapture
```

```sh
bash scripts/linux/interactive-server.sh start --name preservation-co-online --lab private-validation/server-lab/online-client
# Wait for readiness, then:
bash scripts/linux/private-port-bridge.sh start --backend preservation-co-online --name preservation-co-online-bridge --lab private-validation/server-lab/online-client --account-port 9958 --game-port 5816 --no-capture
```

Docker Desktop suppresses effective publishing on this internal network;
requested HostConfig bindings alone do not prove host access. The fixed-target
Rust proxy verifies actual loopback bindings, disables IP forwarding and connects
only the native account/game ports. The server retains its sole internal network
without a default route. Normal online setup disables wire capture.
Capture is enabled only by the literal value `LAB_CAPTURE_GAME=1`; `0` or an
absent flag disables it. Explicit debug captures use per-run filenames so a
proxy restart cannot overwrite or collide with previous evidence.

Stop/resume existing copies without deleting their state:

```sh
docker stop preservation-co-online-bridge preservation-co-online
docker start preservation-co-online
docker start preservation-co-online-bridge
```

Check readiness and that the bridge's destination still matches the backend IP.
The research proxy currently expires after four hours; restart the existing
proxy container to resume host access. That expiry is not an address restriction
or an automatic offline fallback in the client.
Preserve and inspect existing containers if their baseline, address or labels
differ. Fresh preparation and existing player progress are separate operations.

## Verification

```powershell
./scripts/windows/network.ps1 -OutputPath private-validation/protocol/socket-smoke.json
./scripts/windows/network.ps1 -Action Probe -OutputPath private-validation/protocol/native-admission.json
```

```sh
bash scripts/linux/network.sh smoke private-validation/protocol/socket-smoke.json
bash scripts/linux/network.sh probe private-validation/protocol/native-admission.json
```

Use new report paths. Smoke opens temporary loopback fixtures for success,
rejection, partial account input, bad game footer and cancellation. It checks
directional state, account acknowledgement, the complete ordered initialization
exchange, fragmented reads, coalesced frames and socket
cleanup. Probe is an explicit private admin/admin experiment restricted to host
loopback; credentials are not command-line arguments. Linux runs that probe as a
native tool so loopback reaches host-published ports.

Synthetic reports retain nativeServerVerified=false. Real probes can set
nativeAdmissionObserved=true and nativeWorldEntryObserved=true while
onlineWorldPlayable remains false. Neither
certifies portals, reconnect state, combat or modern production security.

For an explicit headless asset replay, first create a new native probe report
with raw character/item fields, then run:

```powershell
./scripts/windows/run.ps1 -CheckOnlineWorld private-validation/protocol/native-equipment.json
```

```sh
bash scripts/linux/run.sh --check-online-world private-validation/protocol/native-equipment.json
```

The check calls the same online world/appearance loader, validates weapon slots
and attachment hands, rejects offline guild/health leakage, and loads/animates
NPCs when the private report includes their raw packets. It opens no
sockets, audio devices or GUI. Passing a recorded snapshot does not prove a
live interactive scene. Reports contain private character/inventory data and
stay excluded from source packages. The native probe tool accepts an optional
final observation duration of 0–30 seconds; this is a transport liveness check,
not an ongoing gameplay test.

For a reversible native movement check, first verify a walkable **adjacent**
target using a recorded snapshot with `-CheckOnlineWorld` / `--check-online-world`.
Ensure the admin character is not being used by another client. Then use a new
private report path (example target 445,453 assumes the recorded start 444,453):

```powershell
./scripts/windows/network.ps1 -Action Movement -TargetX 445 -TargetY 453 -OutputPath private-validation/protocol/native-movement.json
```

```sh
bash scripts/linux/network.sh movement private-validation/protocol/native-movement.json 445 453
```

This explicit loopback-only admin fixture probe walks out, runs back, jumps out
and jumps back, verifying positions by fresh logins and comparing item signatures.
It restores and verifies the starting tile, never imports SQL or resets player
stats/inventory. Completed checks record restoration and attempt a bounded return
after a failed stage when still on the same map. Early connection/setup failures
can return before writing a receipt. These actions must not be part of ordinary startup.

## NPC conversations and portals

Click a rendered nearby static NPC to send native type 2031. Type 2032 text,
choices, input and portrait records accumulate until finish action 100 publishes
a complete page. The nonmodal in-game panel uses the original `DialogTask.dds` painted
bounds and `NpcFace.Ani` portraits; `~` becomes a space. Click an offered choice,
use Enter for a text input, use local pages for longer choice lists, and close with
Escape or the native X. All outcomes, charges and destinations remain server-owned.
The panel is horizontally centered at the top and only captures pointer input within its bounds. Movement, minimap clicks and zoom work outside it; clicking an input row focuses typing, clicking outside releases it. Escape closes the NPC panel before opening the world exit panel. Press/release must hit
the same choice; stale or unoffered choice IDs are rejected. Pending pages time
out after eight seconds, rather than leaving movement blocked indefinitely.
Shop/warehouse/trade and other special windows are still separate work.

The network worker checks portals between completed movement steps, independently
of redraws and before advancing the next route cell. Detection uses the current
cell and eight neighboring cells from the
loaded DMap. Native general action 85 contains the **entrance cell coordinates**
in packed data and the actor's current coordinates in x/y; it never supplies a
destination map ID or DMap portal index. The request pauses new movement for up
to eight seconds. Walk away and re-enter to retry an unanswered entrance.
An arrival latch prevents immediately bouncing through an entrance at the spawn.

Server action 86 (or post-entry 74) clears old NPCs, conversation, commands and
movement, increments the movement epoch and starts background destination loading.
Only server coordinates are used. Input resumes when destination assets are ready;
unsupported maps fail explicitly to login. The renderer still supports flat PUL
maps, so this does not add layered PUX rendering. There is no invented 114/146
map-ready acknowledgement: native 114 clears an interaction context.

The synthetic Windows socket check now exercises fragmented/coalesced dialog
pages, input replies, duplicate/unoffered choices, cancellation, entrance 85,
transfer 86, retained equipment and clearing old NPC/movement state. This does
**not** establish native portal traversal. The native Windows Conductress probe
received her text, portrait and seven choices and cancelled without selecting
a gameplay choice; the character stayed at (444,453). No SQL/player reset was used.
Interactive dialog appearance/input and real portal traversal still need testing.
The headless panel export was inspected for painted bounds and text confinement;
it is a design check, not an original/rewrite parity comparison.

Explicit private dialog protocol probes (ensure the admin account is free):

```powershell
./scripts/windows/network.ps1 -Action Dialog -NpcId 10080 -OutputPath private-validation/protocol/native-dialog.json
./scripts/windows/run.ps1 -ExportNpcDialog private-validation/protocol/npc-dialog.png
```

```sh
bash scripts/linux/network.sh dialog private-validation/protocol/native-dialog.json 10080
bash scripts/linux/run.sh --export-npc-dialog private-validation/protocol/npc-dialog.png
```

The probe only opens/cancels; it selects no reward, spending or travel option.
The PNG command opens no sockets, audio or GUI and requires a new output file. Its image is rendered at 2x resolution for clearer 14px in-game text. Description words wrap together, and choices form a separate column below the text and portrait.

December 2 interaction checks: all 163 workspace tests, formatting, Clippy with
warnings denied, Windows MSVC checks and Windows GNU/Linux executable builds pass.
Five socket scenarios pass on Windows and in the Linux build container, with
NPC pages/input/cancellation and portal/map-transfer checks in the success case.
Conductress open/cancel also passes against the native private server from both
Windows and the Linux container sharing the existing bridge network namespace.
These are headless transport checks; no native portal traversal or live dialog
visual parity is claimed. Both platform entry scripts were syntax-checked.

The Windows game executable now declares the GUI subsystem for both debug and
release builds, so launching it directly does not create a console window.
CLI tools retain their console subsystem. Headless game commands still return
exit status and can write to explicitly redirected output/error files.

NPC panel correction: the panel now sits 12 reference pixels below the viewport
top, uses 2x-rasterized 14px word-wrapped text, and places the choices below both
description and portrait. The panel captures pointer input only within its bounds;
world movement/minimap/zoom continue outside it, and only focused NPC text input
captures typing. The socket success case now sends and verifies a walk while an
NPC page is still open, before selecting a choice. All 164 workspace tests,
Clippy, Windows checks and Windows/Linux builds pass. The actual Windows PE
subsystem was read back as GUI (2); the launcher explicitly waits for GUI exit.
The new portrait/text/choice export was inspected; live visual parity remains a
separate comparison.

## Live loading and movement follow-up

The December 2 205008 owner recording shows a nearly complete bar waiting for
world assets. Account/world-entry phases now cover the first 45% only. The
background job reports map, character and initial-view texture preparation (including all animation frames within the conservative renderer visibility bounds); a bounded
four-image channel streams decoded textures to the UI. Each event-loop pass
uploads at most two textures, yielding after four milliseconds. World entry waits
for both worker completion and the closed/drained texture channel. Cancellation
closes that receiver, so a blocked old worker cannot publish into a later session.
The screen retains only the original Loading lettering and animated dots; stage/count details stay internal. The lettering crop loops independently of progress at the authored 30 Hz, with ten frames per dot state;
there is no added preview timer or fabricated online success. Existing skipped
map/non-image resources remain skipped and are cached as unavailable. Required
character assets still fail explicitly. Headless `--check-online-world` now runs
the same bounded preparation stream without GPU/audio/sockets before its asset
and appearance checks.

The 205800 native NPC recording is the color reference: description text is
yellow, ordinary choices are white and only the hovered choice is red. Hover is
recomputed after scrolling/page arrival and does not turn every exit link red
when the footer is hovered. The panel remains nonmodal.

Movement presentation no longer inserts an idle action while waiting a few
milliseconds for the worker's next step. The worker explicitly clears the step
when a route stops. Completed finite motion/attachment clips hold their last
frame; subtracting f32::EPSILON from a frame count could round back to that count,
which C3 then wrapped to zero. Idle animations and independent Super effect loops
remain elapsed-time animations. The recording evidence and these regression
checks do not establish complete original movement parity.

The final recorded Twin City initial-view check prepared 71 texture records
(18.2 MiB decoded) in 10.81 seconds on the Windows debug build, compared with
1,406 records / 318.0 MiB / 19.13 seconds for the full-map trial. Startup now
prepares the initial viewport using the same conservative visibility bounds as
the renderer, rather than decoding the whole map. These are CPU preparation
measurements; they are not live GPU frame-time or native-client parity claims.
All 168 workspace tests, formatting, Clippy, Windows checks and Windows/Linux
builds pass. Windows socket checks pass with the new step-clearing behavior.
The exported dialog was inspected for yellow description and white choices;
red hover behavior has a regression case and uses the shared pointer transform.

Linux-container regression checks also pass: five encrypted socket scenarios and
the recorded initial-view preparation (71 records, 18.2 MiB, 18.54 seconds in that
debug/container environment). Timing is environment-dependent and excludes GPU
uploads. Interactive loading smoothness and motion still require owner testing.

Loading-lettering follow-up: all 169 workspace tests, Clippy, Windows checks and
Windows/Linux builds pass. The headless preview now exports four online loading
frames with progress held at 75%; consecutive images must differ. Pixel checks
found zero changes across the stationary bar and changes in each lettering crop.
The original and rewritten artwork were inspected. Only original gold lettering
and its independent dots are visible; internal preparation status is not drawn.

## Progress and scene stutter follow-up

The visible bar now eases toward actual progress with an 80ms response time;
it never advances beyond completed work. Its presented completion now also gates
the final world handoff described below. It resets
on a new loading stage. The original dot animation remains independent, with
no status details drawn. Loading PNGs are decoded on a background prefetch job
rather than first decoding each visited progress frame while drawing the bar.

Online movement retains the preceding committed step and presents motion with
a 20ms buffer. Small socket-polling delays preserve the prior step deadline
(instead of adding a pause to every cell); larger delays reset the schedule,
with one emitted step per poll and no catch-up burst. Corrections/map changes
clear the history and apply immediately. Tests cover continuous position through
207/416ms polling at 200ms clip durations, stopping and authoritative corrections.
Authored walk/run/jump durations and protocol authority are unchanged.

Once the online world is prepared, the asset reader moves to a bounded scene
texture worker: 64 queued requests, four decoded results, duplicate suppression
and nonblocking requests. The renderer uploads at most two results per draw,
yielding after two milliseconds, and prefetches nearby sprite frames. New scene
images are no longer decoded synchronously on the render thread as the camera
moves. Initial required character/viewport textures still gate entry; offline
preview loading retains its separate behavior. There may still be short upload
costs or missing art while a new texture is pending; complete frame-time parity
is not established by these checks.

The encrypted loopback fixture now measures steady 200ms steps without incoming
server traffic. Windows received intervals of 205/205/201ms; Linux received
199/192/196ms. These are socket cadence checks, not GPU or native-server visual
measurements. All 173 workspace tests, formatting, Clippy and Windows checks
pass; both clients build. Live movement/loading smoothness still needs testing.

The final Windows headless check prepared the recorded initial view and
successfully decoded an actual scene texture on the background worker using
the transferred asset reader. The original loading-screen export (including
stationary-bar dot animation) still passes. These checks do not measure live GPU
frame-time distribution; the owner should retest the reported stutter.

## Completed-bar and world handoff

CPU asset completion no longer switches directly to the world page. Preparation
includes decoded movement audio and minimap images. NPC models start preparing
during loading. The renderer warms the actual world geometry, labels, minimap,
six action families and rendering pipelines into an offscreen target. Entry
waits for known NPC models (or explicit unsupported results), an idle texture
queue, and completion of the GPU submission. Newly arriving NPCs or textures
invalidate that gate. The eased bar then reaches 100%; a successful presentation
of that full frame must occur before world input is enabled. Cancellation and
resize invalidate the pending handoff. Offline preview timing remains separate.

System fonts are shared across frontend, dialog and world labels. Previously a
new NPC name could enumerate all installed fonts synchronously in a world draw.
The native trace caught a two-second actor/label preparation draw during loading;
repeated font scanning is now removed. Slow scene draws above 50ms are logged
internally with component timings, never displayed on the loading page.

The optional native startup check requires the existing isolated Docker lab and
its loopback bridge (9958/5816), with the admin/Test[PM] account free:

```powershell
./scripts/windows/run.ps1 -ServerCatalog server/Server.dat -CheckOnlineWarmup private-validation/protocol/new-warmup.json
```

```sh
bash scripts/linux/run.sh --server-catalog server/Server.dat --check-online-warmup private-validation/protocol/new-warmup.json
```

Create the private report directory first and choose a new filename each time.
This explicit check logs in the fixed private fixture, opens a real GPU window,
records readiness and five seconds of idle CPU draw/frame interval timings, and
exits. An empty route checks that input is accepted without moving the character;
no inventory grants, SQL changes or movement are performed. It is separate from
headless snapshot checks and does not verify walking/jumping smoothness or impose
a hardware-independent performance threshold. Linux GUI execution still requires
native desktop validation.

The final December 2 Windows debug run (`world-handoff-native-04.json`, private)
confirmed all readiness gates, full-bar presentation and immediate input
acceptance. Offscreen warm-up took 2.11 seconds after CPU preparation; the next
five seconds recorded 719 frames, 7.14ms p95 CPU draw, 19.76ms maximum CPU draw
and 19.99ms maximum frame interval. No post-entry draw exceeded the 50ms log
threshold. This was an idle native-server/GPU startup check, not a movement test.
All 175 workspace tests, formatting, Clippy and Windows checks pass; Windows and
Linux executables build. PowerShell parsing, Bash syntax and the 256-file public
source package also pass. A focus-lost check trial was stopped and superseded by
the final report; ordinary unfocused gameplay still suspends rendering.

## December 3 creation, character updates and native HUD

Online NEW_ROLE opens the shared native creation pages. Registration validates
name/body/profession, shows server rejection without losing the selection, and
on success performs a fresh account/game admission. Credentials remain transient;
existing characters never receive an automatic registration request. Cancellation
returns to login. This fresh-admission strategy is not evidence of an identical
socket sequence in the original executable.

A fresh disposable Docker fixture created RustAuditArcher (body 2002, profession
40, level 1), received registration acceptance, and completed native world entry.
A separate authenticated snapshot probe also passed. The main server, Test[PM],
its inventory and the repository SQL baseline were not changed. The encrypted
synthetic fixture separately covers name rejection, retry and fresh admission.

Local 1017 attributes and 1008 item additions/updates now feed a bounded,
coalesced snapshot. Body/hair/equipment changes prepare on a worker without map
reload. Unknown values/padding are retained; complete item-action/removal and
status-icon handling remain pending. See [world UI](world-ui.md) for status,
settings and HUD support and [content coverage](content-coverage.md) for gaps.
Native portal travel and full interactive parity remain unverified.

The December 3 native Windows GPU check also received live attributes and exported
HUD/status/settings art for inspection against the owner recording. GUI.ini's
commented section headers are now parsed correctly. The final measured startup
check presented the full bar, accepted input immediately, and recorded 721/722
idle frames over five seconds (maximum interval 11.60/13.28ms across two checks).
These are idle debug runs, not movement, full UI or hardware parity results.
Fresh-Archer snapshot replay separately prepared map 1010 and 16 textures without
sockets/audio/GUI. The frozen 7,780-file reference manifest remains unchanged.

### HUD and direct-transfer correction

The December 5 follow-up checked the frozen Conquer.exe and MsgServer.exe with
REA 7.0.0. Client action receiver 0x4c06dd's subtype-86 branch loads the map
before applying coordinates/facing; the worker can publish that new location
before the UI consumes its queued World event. Redraw defers old-map movement
in that interval instead of validating destination coordinates against the old
map and returning to login. Player presentation also guards map identity;
invalid coordinates on the installed map still fail. A regression covers both.
The native server action dispatcher 0x45d64a retains its subtype-85 checks and
server-owned routing; no destination, extra map-ready packet or SQL change was added.

Transfers retain the prepared character/audio only when its applied server
appearance revision remains current, and skip decoding/uploading texture paths
already resident on the GPU. Unchanged character actions need one destination
offscreen pass and GPU completion, rather than warming every action again.
Initial entry still warms every action and presents its full loading bar.
ANI catalogs and fixed scenes now have bounded per-load caches, avoiding repeated
parsing for thousands of map objects. Handoff logs include CPU preparation time,
which earlier GPU-only timings omitted.

The saved Test[PM] snapshot's CPU-only Windows replay measured 13.87s initial /
11.284s resident preparation before the ANI cache, versus 2.05s / 0.779s after it.
These are debug asset replays, not live portal latency or a one-second guarantee.
`--check-online-world` exercises initial preparation and a resident replay without
sockets/audio/GPU; it verifies no repeated successful texture decode or character/audio load.

Native portal loader 0x48cc76 reads 12-byte DMap portal records, projects each
coordinate and calls 0x486cf5 with `Exit`, persistent lifetime -1. The new
world-effect renderer uses its C3 model 10 (`c3/effect/exit.C3`), texture 1
(`c3/effect/exit.dds`), native alpha blend and 33ms motion frames. It shares scene
projection, zoom and painter ordering and prepares textures through the bounded
worker. The six exported frames show the cyan swirl from the owner's recording.
`wave` and `flying` instead decode to a fountain and petals; neither is substituted
for a portal. This supports DMap portal markers only: general map effects,
transformed effects and trap packets remain separate work. Exact native effect
delay/loop-gap/offset parity and interactive placement still need comparison.
The supplied street.DMap (Market 1036) has no portal records; no exit is invented
there. The owner's recording demonstrates the Twin City doorway and checkered
destination, rather than proving a Market portal definition.

Evidence and exports are private under `private-validation/rea-ui-state/` and
`private-validation/ui-review/portal-transfer-03/`. The frozen 7,780-file corpus
was verified unchanged. No owner login, player-state mutation or English-dialog
desktop test was performed. The reported live NPC trip and timing require an
interactive retry; static analysis and replay do not establish that round trip.

Following the owner's December 5 014523 recording and still, in-world map changes
now show a black frame with centered white italic
"Connecting to the server... Please wait..." during destination CPU/GPU preparation,
then switch to the ready world. At least one transfer frame must actually present;
there is no fixed delay or loading bar. This supersedes retaining the previous
map throughout the transfer. They never enter the login loading page. Initial login
retains its full-bar/GPU gate. Input stays paused during destination preparation.
The handoff regression test covers the different gates; live native portal travel
still needs an interactive comparison.

The restored HUD now follows the original draw order and atlas rectangles; see
[world UI](world-ui.md). Its glossy frame is layered above the gauges, and a
gourd contributes to HP/MP capacities while remaining excluded from battle power.
The earlier 7585/0 calculation was caused by that omitted equipment slot; it did
not establish a problem with stored player values. Top-only centered end caps
replace the old bottom-corner mask. Native nobility reception and the original
battle-power components now supply the status badge instead of an empty circle.

## Action panel and F1–F10

The Action footer control opens the native ten-action panel. Actions and usable
inventory items can be dragged onto F1–F10, then activated with that key or a
right-click. Plain F2/F6 now belong to this bar; Ctrl+F2 returns to login and
Ctrl+F6 changes the render cap. Social actions use the movement worker and native
1010/81, finish an already sent step, and clear future movement. The ten native
server echoes passed on the separate RustAuditArcher fixture without movement or
item changes. Consumables retain the existing server-authoritative item-use path.
See [actions and shortcuts](actions-hotbar.md) for cache behavior, original-client
button findings and verification limits. Shortcut cells keep the normal cursor;
only the action-panel buttons use the pointing hand.

NPC dialog presentation update: choices now use two columns and at most six rows,
with content-sized height and local paging for excess server links. This supersedes
the earlier wheel-scroll instructions above. There is no Close [Esc] footer;
Escape/native X and a no-options See you later fallback cancel the dialog. Hover
and picking use the same dynamic placement; the panel takes input priority over
other overlapping world panels. The CP Mall uses native shop ID 2888 and 1009 buy
requests without requiring a nearby NPC; a live purchase remains unverified.

Item transactions now use the bounded worker command queue without the former
shared 500ms UI rejection timer. CP purchases carry one bounded quantity at 1009
wire20 after the original quantity and total-cost confirmation pages. Right-click
bag use/equip remains use/equip while a shop is open; selling is an explicit drag
into a silver shop. See world-ui.md for native evidence and remaining live checks.
