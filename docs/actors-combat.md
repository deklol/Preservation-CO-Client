# Moving actors and combat

## Lifetimes, XP countdown and Status-page corrections

REA/rea-agents 7.0.0 checked the frozen Conquer.exe SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
and MsgServer.exe SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
Receipts are ignored `private-validation/rea-ui-state/lifetime-*`, `xp-*` and
`proficiency-native-rank-*`. Failed undefined-function lookups are retained;
the subsequent Decompile receipts are the usable evidence where applicable.

| Original path | Verified behavior |
| --- | --- |
| Client 0x4dcfac, 0x486cac | Native 20-byte 1101 action 1 adds floor identity; action 2 removes it; action 3 is pickup presentation, not an independent removal. |
| Server 0x4875c1 | Generated floor equipment gets lifetime 180 seconds, monotonic seconds anchor at object +0x74, lifetime at +0x70. |
| Server 0x487720 | Dropped existing items use catalog field 12 / 8 + 60 seconds, capped at 180; missing catalog uses 180. This is the server's assignment, not time since a new observer first sees it. |
| Server 0x487828 | Unowned silver uses amount / 8 + 60 seconds, capped at 180; owned silver uses 180. Nonzero owner also gets a separate 30-second protection clock; protection is not disappearance. |
| Server 0x487525 | Floor destructor unregisters it from the map and broadcasts 1101/action 2. |
| Server 0x47ae4c, 0x4790f1 | Creature removal path records a 10-second interval/seconds anchor; explicit removal broadcasts 1010/132. The complete scheduler/AI transition into that removal remains outside this static slice. |
| Client 0x4b7305 | Status mask 0x800 stores the actor's fade start at +0x3d4. |
| Client 0x4a42e3 | Mesh alpha decreases by approximately 0.00026666667 per millisecond, reaching zero after 3.75 seconds. This is distinct from the death-animation clock. |
| Client 0x4a8a52, 0x4db40c | XP-ready mask 0x10 draws a 20,000ms countdown, x=100 through screen width-10, y=height-85, height=10. Its left edge advances and its color changes green/yellow/red. |
| Client 0x4a8d8e; server 0x45d64a / 0x41e806 | XP-ready expiry sends 1010/93 with zero data/coordinates. The server clears XP-start state; the separate nonzero diagnostic sentinel is not used. |
| Client 0x46636e / 0x4663bd | Level 20 uses its centered emblem. Other stock levels divide into level/5 large symbols and level%5 stars; large spacing 26px, star spacing 14px in two rows, and star origin after large symbols uses 24px per large symbol. |

The existing floor receiver already removes action-2 identities and publishes a
new ground snapshot to the renderer. Its regression covers add, pickup indication
and removal. No automatic local floor TTL or query packet was added: that would
hide server-owned items early when entering an area containing older drops.
The owner's report of indefinitely retained drops still needs a session capture
showing whether the live server sends action 2 after its lifetime; this work did
not log in to the occupied account, drop items, or restart its services.

Actors now retain dead/fade spawn state and received status 26, render a monotonic
3.75-second fade, and stop drawing/picking after it reaches zero. Server despawns
still remove the authoritative record; new live spawns reset the visual clock.
Names, particles and shadows share the actor fade for consistent disappearance;
the native shadow has a separate curve, and full shadow/death-variant parity is
not claimed. Kill alone is not permission to start an invented expiry timer.

XP timing starts on the network-owned ready transition, survives map changes,
and clears on a fresh initialization. At expiry the worker sends action 93 once
and closes the presentation window without falsifying received attribute bits.
Rejections, subsequent readiness and real skill casts remain server-owned. The
bar uses a single uploaded palette and a changing GPU rectangle; no per-frame
HUD image composition/upload is needed. Headless countdown images are explicitly
synthetic; they do not establish a live XP-selection/timeout round trip.

Skills/proficiency pages now retain the shared battle-power badge and selected
Status tab. Proficiency categories use native Button90/91/92 artwork and the
native rank-symbol arrangement above, within GUI134's Dialog9 background.
Footer Skill and its right-edge tray icons/page controls keep the normal cursor,
per the owner's latest instruction; skill tooltips remain. These are local
presentation changes; the existing native 1025/1103 records remain their server
data source. Neither a new server command nor a local skill grant is required.

Validation: 279 workspace tests and Clippy with warnings denied passed, as did
Windows GNU/Linux builds and the MSVC check. Logs use the
`private-validation/rea-ui-state/lifecycle-ui-*-final.log` prefix. Native Windows
headless UI replay exited successfully into `private-validation/ui-review/lifecycle-ui-01`;
proficiency and midpoint XP-countdown images were visually inspected. Synthetic
countdowns cover 0/10/19.5 seconds. No live login, XP cast, floor drop, player-data
mutation, or server restart was performed for this follow-up. Interactive native
fade/XP timing and the reported long-lived floor-drop session remain unverified.

## Current December 5 follow-up

Shared C3 `SHAP`/`SMOT` support reconstructs bounded, elapsed-time ribbon geometry.
This fixes goldendragon's omitted tail layer through the common effect loader.
Docker/REA 7.0.0 checked C3_CORE_DLL.dll SHA-256
`16ea2e1027ffb989abec4786dbd0975e8a98cb80a0f51f56bdf4261d8ccbfbb5`:
Shape_Load 0x10013640 reads name, polygon point arrays, texture and segment count;
SMotion_Load 0x10013420 reads frame count and 64-byte matrices. Shape_Draw
0x10013ae0 builds endpoint-history strips with 0.95 texture-U span. Reconstruction
uses authored history, independent of redraw rate. Exact world/attachment history
during movement and native visual comparison remain separate from format coverage.

The read-only audit examined 6,865 original item records, registered inventory/
floor images including dye variants, and 1,828 distinct effect C3 files. 353 files
contain supported ribbons; their generated geometry passed. 46 registered effect
files are absent and one separate particle profile fails finite-value validation.
Keep these failures visible; do not invent effects or relax the particle validator.
Named-effect replay checks Super gems, Aegis4, Hercules and Cyclone resources.
Goldendragon has sixteen mesh layers, including eight formerly omitted ribbons.
The complete audit is private-validation/rea-ui-state/combat-assets-all-05.json;
named replay is private-validation/ui-review/combat-effects-08. Earlier failed
or partial reports are retained as diagnostics and are not successful evidence.

Confirmed 1105 results now drive native sender/target effects and sounds.
Conquer.exe 0x4921e2 reads sender effect/sound at raw MagicType offsets 792/856,
target delay/effect at 1116/1120 and impact sound at 1184 after the additional
1580 delay. Learned profiles prefetch on bounded workers. Audio waits briefly
for decoding; map/session changes discard pending cues. This adds ordinary role
effects, not full projectile, ground-spell or persistent-status visual parity.
Hercules requires two matching weapon types; club plus sword cannot activate it.
A sent request still does not prove a successful cast.

Attack presentation cues follow successful socket writes, separately from damage
results. This avoids starting another swing from a delayed hit/kill receipt.
Animation and ActionSound.ini share those cues. Dying creatures use their own
body sound bank, with a bounded short cache when death and removal coalesce.
Native dispatcher 0x4dfe12 and attack handler 0x4d5cf4 distinguish presentation
from hit results; the latter also cycles 401..404, whose full combo policy remains
pending. The body-3 club/sword 401 clip has 31 frames at the 33ms fallback interval
(1.023 seconds). No arbitrary faster repeat timer was added. Facing follows the
target without requiring approach movement. New locomotion/jumps wait for the
committed attack's configured authored duration on the worker. Cancellation stops
future requests, preserving the current animation. Live timing/audibility remain
owner acceptance checks.

Native 0x474f7f immediately casts self-targeting XP choices (flag 2), retaining
the regular footer selection. Other choices select the footer and close trays.
0x4c4444 excludes passive flag 8 and verifies equipment/status. Disabled icons
and silent rejection apply to both trays and status. Server removal or new
equipment/resource/death restrictions clear an unusable footer selection.
0x4c06dd confirms owned 1010/109 magic and 1010/110 proficiency removal, using
the ID at wire 12 and identity at wire 8.

Weapon proficiency is now received from the server. MsgServer 0x47d891 constructs
1025 with a twelve-byte payload (sixteen bytes including header): ID u32 at 4,
level u16 at 8, reserved bytes 10..12, EXP u32 at 12. Keep bounded rows and raw
reserved bytes. Status uses original Control.Ani Weapon*/Weaponlevel* art and
WeaponSkillName.ini / WeaponSkillLevelExp.ini. Grouping follows native 0x4ca80b.
Synthetic proficiency captures test layout, not live awards or progression.

The lab items are types 2100096/2100097 (large/small CP cards), rather than the
extra-zero IDs in the report. Native SQL names/zero requirements were read only.
English itemtype.dat, both ANI catalogs and all four expected archive paths lack
their art. Readable compatibility names are supplied; icons remain unsupported
pending source artwork. The owner is unsure whether the original English client
displays them. BurningBlade 410318's stock floor filename contains an extra digit
(4102585 instead of 410285). BlueCrane 723466 has missing floor art but intact
inventory art. Corrections are outside the frozen corpus; using BlueCrane's
inventory bitmap on the floor is a compatibility treatment, not a native mapping.

No working-account login, grants, swaps, VM interaction or database mutation
was performed. Offline captures do not establish complete online combat,
native round trips or audible playback parity.

Acceptance checks passed 274 workspace tests, Clippy with warnings denied,
Windows GNU/Linux builds and the MSVC cross-check. The 7,780-file reference
manifest remains unchanged. Recorded world-UI replay passed enabled/disabled
selection and tray/cursor picking, selection removal and synthetic proficiency
layouts. Actor/named-effect replay decoded native Pheasant attack/death WAVs and
all fourteen requested gem/Aegis/Hercules/Cyclone profiles without opening a sound
device. Pointer/focus transitions now invalidate the local OS cursor cache;
this winit delivery repair has no server-side protocol requirement. Live cursor,
timing, cast confirmation and audible playback still require interactive review.

This work adds real online actor and combat paths. It is in progress: native
spawn/skill reception and captured actor assets have passed; a sent spell is not
treated as a successful spell. No opponents, damage, drops or skill grants are
generated locally. The working VM/database and repository SQL baseline are not
used for gameplay experiments.

## Original evidence

REA/rea-agents 7.0.0 inspected the frozen client and supplied server in Docker.
The original manifest was verified unchanged (7,780 files,
SHA-256 de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1).
Client Conquer.exe is 97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89;
server MsgServer.exe is 38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351.
Raw dossiers, traces and private logs are in private-validation/rea-ui-state/
and private-validation/rea-server/7.0.0/.

| Native path | Finding |
| --- | --- |
| Client 0x4ea362 / 0x4ea441; server 0x46e2bc / 0x46e39c | MsgPlayer 1014 carries creatures and remote players. Name table starts at wire 90; native allocation retains one trailing byte. |
| Client 0x4b528e | Actor identity classification distinguishes ordinary creatures, human-form guards, summons and players. Do not infer identity from mesh alone. |
| Client 0x4ea441 | Guild is the low 24 bits at wire 20, rank the high byte; equipment at 24/28/32/36/40, dye words at 84/86/88, coordinates 52/54, hair 56, facing/action 58/59. Monster HP/level use 48/50, player level 62. |
| Client 0x4a34a5 | View creation receives lookface modulo 1000 and a separate view kind. Native monster-name metadata supplies zoom and other presentation settings; TypeID is not a replacement mesh. |
| Server 0x4a5624 | Packed-string size includes count and length bytes. This establishes the actor's one-byte and MsgString's two-byte allocation tails. |
| Client 0x4be51c / 0x4be59b / 0x4be685; server 0x476b1a / 0x476bd8 | Native MsgInteract 1022 is 32 bytes, not Redux's 40. Action is a word at 20; value and extra are separate dwords at 24 and 28. |
| Server 0x476bd8 | Magic requests use action 21 and a timestamp/level-byte check before decoding ID, target and coordinates. Stamp/obfuscate on the worker at send time. Native melee and bow paths use 2 and 25. |
| Client 0x478bb2 / 0x4c4423 | Input tests record+36 target flags: 4 ground, 1 another actor, 2 self. Ground casts use target zero and clicked coordinates through 0x4c48e8. Sort 1/6 targeted casts use target coordinates through 0x4c4c9e; its targeted Hercules branch centers on the caster. |
| Client 0x4c48e8 / 0x4c4c9e / 0x4b29cf | Hercules 1115 and skill 2000 require two equipped weapons with equal native subtype. Club plus sword is insufficient. |
| Server 0x477506 / 0x477592 / 0x47766d | MsgMagicEffect 1105 has count byte 16, 12-byte target rows at 20, and a 12-byte allocation tail; total 32 + 12*count. Preserve target auxiliary values. |
| Server 0x4858c6 | Learned skill 1103 is 12 bytes: experience at 4, ID at 8, level at 10. |
| Server 0x476151 / 0x47620d | MsgString 1015 has actor at 4, command at 8, count at 9; command 10 requests named role effects. Preserve its two allocation-tail bytes. See gem-effects.md for server proc conditions. |
| Client 0x4a8294; server 0x45d64a / 0x41e34c | Revive uses action 94. Normal revival is timed; blessed revival is a separate condition. Do not invent an instant revive or restore HP locally. |

The native attack receiver uses action 401 for the local attack path and 310 for
the hit reaction. Full weapon-specific attack selection, spell presentation,
death/revive controls, status masks and timing comparisons remain separate work.
The server validates target existence, combat state, skill eligibility and results;
client presentation never chooses damage. Empty/failed literal searches in the
data DLLs do not establish that spell metadata or effects are absent.

## Creature presentation and skill availability (December 5)

The same frozen Conquer.exe was inspected with Docker REA 7.0.0. Receiver
0x4be685 schedules death command 27, normally after 200ms; action 320 is a
positive-damage hit reaction, not a dead pose. Dispatcher 0x4a4082 reaches
0x4d687a. Its ordinary handler 0x4d68c6 selects falling actions 330/336/332/334
and follows them with 331/337/333/335. Handler 0x4d6b4e has additional moving
death variants and changes direction; 0x4d69f0 handles another special profile.
The rewrite now uses the ordinary 330 -> 331 sequence with authored durations,
holds its final pose and rejects late walks on killed actors. Server removal
still removes the actor. Fade-mask timing is now documented above. Severity-specific
variants, moving death and complete corpse-removal scheduling remain unverified;
this is not full death parity.
Raw dossiers are death-start/flat/finish/flight and monster-death-controller
logs under private-validation/rea-ui-state.

Moving actors now receive the same native shadow resource as player/static NPC
rendering, centered at their unraised ground point and scaled by Monster.dat.
The captured Pheasant (mesh 104, scale 0.6) and Guard1 (900, scale 1) meshes have
ground endpoints near zero (1.28 and -0.04 native units); no guessed vertical
translation was added. Headless measurements do not establish visual grounding.

Attack sounds now use the existing native ActionSound.ini body/weapon/action-401
mapping and shared Sound volume/device for received local attack events. A paired
kill notification does not replay the same swing. This does not implement remote
spatial combat audio, all attack variations or exact native cue-frame timing.

Native 0x4c4c9e checks MP at definition+0x38 (raw record 44), stamina at +0x84
(raw 120), and weapon subtype at +0x68 (raw 92), accepting either hand for the
generic subtype check. Hercules/2000 retain the stricter matching-hand rule above.
The UI now disables unavailable learned skills from explicit received resources,
equipment and XP state, silently rejects their selection/use, and refreshes after
equipment changes. Unknown capacities/resources are not fabricated. Native icon
control 0x465577 stores the disabled flag at +0x10c; exact native tint math remains
unrecovered, so RGB-halving with preserved alpha is a compatibility treatment.
Selecting an enabled tray skill dismisses all rows, including the XP row until
reopened or a new XP-ready transition. Server validation remains authoritative.

## Runtime

The session coalesces up to 512 remote actors independently of local inventory
and static NPC records. Spawn replacement, walks, jumps/facing/social actions,
attributes and 132 despawns use actor IDs; map/session reset discards actors and
combat events. Unknown spawn/attribute/result fields survive in raw records or
attribute maps. Actor appearances prepare on a worker, with 64 cached profiles
and four preparations per batch. Unsupported profiles are reported and omitted.

Models use the original armor/weapon/motion catalogs and the existing C3/particle
renderer, sharing painter order with terrain and actor-local depth resets.
Monster zoom/max-life are used only when the received name matches Monster.dat;
unknown maxima remain unknown. Remote appearance never borrows character.ini.
The captured Pheasant/Guard1 appearances pass texture and finite-geometry checks;
that does not prove every requested action has distinct authored animation.

Left-clicking an actor starts a bounded chase/attack intent. New clicks, movement,
focus loss, modals and map/epoch changes cancel pending targeting. The current
chase closes to an adjacent cell; original weapon-specific reach remains to be
calibrated. Skills shows server-learned records with original English catalog
names; selecting one enables right-click world casting. The server's learned
level is used, not a UI-selected or locally granted level. Full native skill
icons, tabs, hotbar bindings, passive/XP eligibility UI and tooltips remain pending.

Attack/spell messages feed a bounded 64-event presentation history, reserving
space for both local and remote results during busy creature fights. Combat numbers
come from received results. Named role effects load original C3/PTCL profiles
asynchronously and play at the server actor, without local Super-gem randomness.
Particle/material/loop and spell-projectile parity still require comparisons.
Death is server-confirmed; revival UI and the complete lifecycle are unfinished.

## Native observations and headless replay

A new actors-combat-01 private server copy and separately named bridge use only
host-loopback 49958/45816. The first eight-second observation decoded 35 real
creatures (33 Pheasants and two Guard1) and eight learned skills. World entry
stayed at Twin City (444,453). These were observations, not rendered live combat.
The first gameplay probe sent Hercules but did not observe its confirmation;
keep that failed receipt rather than claiming spell interoperability.

Later native probes confirmed the local character's 1022 melee result and kill
(types 2/14), a 1105 Phoenix 5030 weapon proc, and the server's 1015 Aegis4 role
effect. Native captures are not interactive visual comparisons. Hercules remains
unconfirmed, including after matching-club equipment and ground-targeting checks;
the guarded combat command intentionally fails until both its requested spell
and separate melee confirmation pass. Do not relabel these failed receipts as
successful spell verification. The native learned list contains Accuracy,
Cyclone, Hercules, SpiritHealing, Golem, StrandedMonster, Phoenix and Celestial;
listing a learned record does not establish its activation/eligibility UI.

The command temporarily replaces the disposable character's off-hand sword with
an existing spare club, checks native equipment acknowledgements, then restores
the sword. Successful restoration was independently read back after the probes.
An interrupted setup/acknowledgement failure requires inspecting that disposable
copy before retrying. It never grants an item or promotes a database baseline.

Validation currently includes 266 workspace tests, Clippy with warnings denied,
Windows GNU and Linux builds and an MSVC cross-check. Native appearance replay
passes for Pheasant (mesh 104, scale 60%) and Guard1 (mesh 900); missing authored
creature actions may retain their own idle clip. Reusing player jump geometry
does not establish remote movement timing parity.

Actor asset replay opens no sockets or audio devices:

```powershell
./scripts/windows/run.ps1 -CheckActorAssets private-validation/protocol/native-actors-town-01.json -UiOutput private-validation/ui-review/new-actor-check
```

```sh
bash scripts/linux/run.sh --check-actor-assets private-validation/protocol/native-actors-town-01.json private-validation/ui-review/new-actor-check
```

The input is an explicitly captured private probe, not bundled fixture data.
The new output directory receives per-appearance idle strips and actors.json,
including coverage failures. Software export never runs during ordinary drawing.
Use the separate disposable combat fixture for lab-combat-probe; it mutates that
copy's movement/combat/XP state. It must never be pointed at an occupied account,
the working server, or a baseline promotion workflow.

Still required: remote-player native round trips; crowded-scene and movement
timing comparisons; spell confirmation/effects/projectiles; original skill UI;
complete HP/status/death/revive synchronization; native Super-gem/Aegis visual
comparisons; combat audio; and Windows/Linux interactive validation.

## December 5 health, targeting and skill-tray feedback

The owner supplied seven original-client screenshots. Initial monster health now
draws from the 1014 observation instead of waiting for a 1017 update. Native
0x4ea441 already calls 0x4b7cce with the spawn's wire-48 health. Living creature
bars are red; zero health removes the bar rather than leaving an empty black
rectangle. Known capacities still come from Monster.dat. A translated/unmatched
name such as Guard1 can have an unquantified full red status bar while alive;
this compatibility presentation does not invent a maximum or a numeric HP label.
Its depleted fraction remains unavailable until a capacity is known.

Left-clicking a distant actor retains a chase intent through displayed arrival,
then requests one native attack. Ctrl-left-click latches repeat until a new world
click, movement/jump, another interaction, focus loss, death, target loss or an
epoch/map change. Repeats are paced on the socket worker using elapsed authored
attack clips, not redraws; late polls never burst to catch up. Cancellation removes
unsent melee/bow requests without deleting unrelated commands. Original weapon
reach/cooldown calibration remains incomplete; the server validates every hit.
Cancellation means stopping the approach or the next attack. It never erases
accepted combat presentation events or resets an attack clip halfway through.
An already playing attack finishes; a committed movement step also finishes
while future chase steps are discarded. This is the owner's clarified policy.

The footer Skill control now toggles compact right-edge trays separately from
the left status skill page. Physical skills use the upper row, ordinary magic
the lower row, and available XP skills the middle row. Selecting an icon updates
the footer slot. The server-gated XP row can appear independently while the
ordinary trays are closed. Rows page after ten entries; drawing and picking share placement.
The native GUI188 controls have 50-pixel cells. Magic.Ani's MagicSkillType/XpSkillType
images have padded 64-pixel DDS canvases: preserve their native 50-pixel region,
instead of shrinking the whole canvas. Status skills use icon cells, category tabs
and a clipped upper description containing received level/EXP and native upgrade
text. Proficiency rank badges are now recovered above; native list ordering
remains separate work.

Additional exact-hash REA evidence: 0x4347f7/0x434ace populate/page the ordinary
magic tray, 0x4c487a filters record+88 category zero, and 0x4c4437 excludes
record+1576 value three. The supplied table and owner references distinguish
categories zero/one/two as magic/XP/physical. Native XP visibility/timing is now
recovered at 0x4a8a52 / 0x4a8d8e as documented above. The older failed 0x4e88f5
lookup remains a diagnostic receipt. Synthetic XP screenshots do not establish
a live XP activation round trip.

The explicit world-UI export reconstructs learned skills from observed probe
fields, opens no sockets/audio, and checks tray picking at 1024/1366 widths.
Its separate XP-ready image is labelled synthetic. Interactive chase/repeat,
XP availability and final presentation still require comparison in play; these
changes do not complete combat, spells or death/revive.

## December 6 pickup, camera, spell placement and persistent buffs

Pickup correction after the owner's interactive test: the incoming 1101/action 3
path alone did not animate the local player. Native client 0x4a78af already has
action 280 active when it constructs/sends the pickup request through 0x4dce52 /
0x4dcf86; the received 0x4dcfac animation path is separate. The rewrite now emits
`PickupStarted` only after the socket write succeeds, using the movement
snapshot's local actor ID and the request's coordinates. The request's wire-4
floor identity must never be used as the picker ID. This is presentation, not
an inventory grant or confirmation of pickup success. Incoming animations are
used for remote actors; a self-echo never restarts the local clip.
Movement/death and map/session invalidation retain the existing controls.

Additional Docker REA 7.0.0 server evidence (same hash below): `MsgMapItem` trace
finds the `MSGMAPITEM_PICK` assertion at 0x5010cc, referenced at 0x466393 inside
0x4658db. After native pickup handling it calls constructor 0x484c86 with actor
ID, actor coordinates and action 3, then broadcasts via virtual +0x140 with zero
as its second argument. The exact recipient filtering of that virtual method
has not been established; the fix does not depend on receiving a self-echo.
Client 0x4c95e5 confirms that lookup mode zero used by 0x4dcfac searches the
actor collection instead of explicitly resolving the local-player global; the
receiver has no local-player fallback. The local request path remains separate.
Receipts: ignored `pickup-fix-server-trace.log` / `pickup-fix-server-handler.log`.

The explicit world-UI replay now writes `pickup-animation.json` and
`synthetic-local-pickup-sequence.png` through the same reaction/mesh sampler used
in the world. It checks local action 280 without an incoming echo and returns to
idle after one authored clip. This fixture is labelled synthetic and never
opens a socket or changes a character; an interactive pickup retest is pending.

Pickup-fix validation: 289 workspace tests and Clippy passed. Windows GNU/Linux
clients and Windows tools were rebuilt; the MSVC check passed. The recorded
Trojan fixture sampled the 560ms clip through standing, bending, reaching and
return to idle, including injected self echoes during and after the clip. The
exported sequence was visually inspected. This validates the local presentation
path; live pickup acceptance remains server-owned and needs an interactive retest.

This investigation uses the same frozen Conquer.exe SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`
and MsgServer.exe SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
Docker REA/rea-agents 7.0.0 receipts are under ignored
`private-validation/rea-ui-state/feedback-*`. The original corpus is unchanged.

Verified native paths:

| Behavior | Original evidence |
| --- | --- |
| Pickup pose | Client 0x4dcfac handles 1101/action 3 using the picker identity at wire 4, coordinates at 12/14, and action 280 via 0x4d755b. Floor removal is separate action 2. |
| Camera boundary | Client 0x481933 clamps map scrolling against viewport/map dimensions. 0x481caa is a direction quantizer, not camera clamping. |
| Independent role effects | Actor draw 0x4a42e3 invokes the role component at actor+0x84c with screen position/color, independently of the actor mesh scale/facing. 0x4b7ba5 adds/removes mapped role effects on status transitions. |
| Spell dispatch | 0x491e6e selects record+140 playback: 1 role effects (0x4921e2), 2 projectile (0x492b93), 3 terrain sequence (0x49271d), 98/99 special handlers. |
| Terrain sequence | 0x48745e reads count plus 144-byte records: 128-byte name, delay, jitter, X and Y; it negates X. 0x487333 schedules the rows; 0x4875d4/0x491b55 quantize directional offsets. Source is ini/tme/ plus MagicType record+1444. |
| Fast Blade / Scent Sword | IDs 1045/1046 use playback 3, sort 14, cast 401, and windblade/swordrain TME sequences. Sorts 3/4/14 anchor the sequence at the captured caster position and direct it toward the packet target coordinates. |
| Hit reactions | Role playback 0x4921e2 applies action 320 to positive hits for sorts 1/3/4/5 after record+1116 and +1580. Melee 0x4be685 distinguishes positive action 320 and zero-damage action 310. This is visual feedback, not a client-invented gameplay stun. |
| Cyclone / Superman | statuseffect.ini maps received 0x800000 to Tornado, 0x40000 to SuperSoldier. 0x4a3891 halves movement-like intervals for Cyclone and uses 2/3 attack intervals for 0x200000/0x40000/0x800000, without stacking multipliers. |
| Server duration | MsgServer 0x470f91 -> 0x48ce9f -> 0x48cf2e dispatches sort 6 to 0x490294, which validates, sends 1105 and attaches timed status through 0x424141. cq_magictype defines Cyclone/Superman with step_secs 20, with additional owner duration possible. Database status IDs must not be treated directly as client wire masks. |
| XP clocks | Client 0x4a9066 initializes active clocks at flag updates; 0x4a8a52 draws the bar. 0x4a8e8c extends the post-counter clock on kills (800/1000ms) and clamps future anchors. 0x4a8fe4 sends action 139; it is not a duration initializer. |

The rewrite uses the sent local pickup request and remote server animation to play action 280,
loads action 320 and cast actions 403/903, and renders role C3/PTCL/ribbon effects
without actor scale/facing. The owner's clarified gem policy is translation
following with independent facing/size/animation, not a fixed world origin.
Target role effects draw after actors with their own depth group, so intervening
monsters cannot hide Thunder. Terrain sequences retain captured world origins.
Persistent effects keep their clock across movement and loop until received
status removal; the initial SuperXp-3 cast remains separate from Tornado.
Worker movement/repeat pacing and visual attack timing use the received status
modifiers; clearing flags restores authored intervals for subsequent steps.

The camera clamps to the puzzle rectangle and shares its off-center player zoom
anchor with picking. A map smaller than the viewport is centered; unseen artwork
is not fabricated. Native wide-window insets and irregular blank puzzle regions
still need visual comparison. No server change applies to this local camera rule.
The owner-requested XP bar lift is 10px (viewport height minus 95 instead of 85).
Active XP has a presentation-only 20-second baseline countdown; server flags own
actual expiry. Native extra-duration blocks, kill extensions and exact repeated
flag timer resets remain unimplemented and must not be described as full timer
parity. No local timeout removes a server buff or grants speed independently.
Commit review additionally separates XP-ready expiry from the active XP display
clock: timing out the ready prompt preserves an overlapping active buff clock;
initializing a new character clears both clocks. Regressions cover both cases.

`content.ps1 -Action CombatAssets` / `content.sh combat-assets` now report every
MagicType identity/level, playback type, role/sound/TME dependencies and explicit
renderer gaps. Playback 2 projectiles, special handlers 98/99, intone presentation
and unrecognized cast actions remain incomplete. Nonzero TME jitter uses stable
per-cast sampling instead of native per-tick resampling; the reported Fast Blade
and Scent Sword sequences have zero jitter. The audited catalog is not proof that
every skill renders correctly online.

Regression coverage includes camera edges/zoom picking, native status intervals,
future-step pacing, TME field/offset decoding and persistent effect clock/clear.
Headless actor exports now exercise standalone effect sampling and write sampled
effect PNGs without sockets or audio devices. Online pickup/combat/transfer speed
and final visual comparisons remain pending; no live account or VM was used for
this follow-up.

December 6 validation: 288 workspace tests and Clippy with warnings denied passed,
along with Windows GNU/Linux builds and the MSVC check. The read-only audit
inspected 651 skill/level records: 455 role, 155 terrain, 39 pending projectile
and two unclassified playback records. All 155 terrain records resolved readable
TME sequences. Nineteen named role/gem effects loaded and exported through the
standalone sampler. Headless screenshots were inspected for Dragon, Phoenix and
Tornado geometry; this does not verify final GPU blending, online timing or
interactive original-client parity.
All four body variants passed the headless asset check with pickup/hit/cast clips.
The audit additionally found 20 unresolved role-effect references across three
names (`tj-s`, `hitlight`, `zf2-e324`); preserve those missing-asset findings rather
than inventing replacement artwork.

Follow-up validation passed 269 workspace tests, Clippy with warnings denied,
Windows/Linux builds and the MSVC cross-check. The world-UI export checked icon
selection and drawing/picking at both widths, plus the independent synthetic
XP row. Exported screenshots were inspected against the owner's references;
this is not a live online chase/repeat or XP-use verification.
