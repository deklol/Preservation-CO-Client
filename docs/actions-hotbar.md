# Actions and F1–F10 shortcuts

The Action footer button opens the original GUI 140 / Dialog22 panel. Click an
action to perform it, or drag it onto an F1–F10 cell. Drag a usable inventory item
onto a cell to bind its item type. Press that function key or right-click the cell
to activate it. Left-clicking a shortcut does not activate it. Drag existing
shortcuts between cells to swap them; drag one outside the bar to clear it.
Binding an item never consumes, equips, sells, stores or drops it. The shortcut cells keep the normal cursor; action-panel buttons use the pointing hand.

Shortcuts resolve a currently owned inventory item each time they are used. They
never retain a removed item's identity. An exhausted item binding remains visible
but sends nothing. Item use still passes through the existing native transaction
validation and the bounded command queue. A shop or warehouse being open does not turn a shortcut
into a sale or storage operation. Magic/XP-skill shortcuts are not implemented.

Bindings are stored in the ignored UI cache, separately by server display name
and character identity. Offline previews use identity zero. The bounded schema-1
JSON contains only action IDs and item types, never credentials. Ctrl+F2 returns
to login; Ctrl+F6 cycles the rendering cap. Plain F2 and F6 activate their slots.
Focused NPC input, confirmation panels and unfocused windows retain input priority.

## Native action evidence

| Native label | Action ID | GUI 140 control |
| --- | ---: | ---: |
| Cool | 230 | 1536 |
| Kneel | 210 | 1537 |
| Sad | 170 | 1538 |
| Happy | 150 | 1539 |
| Angry | 160 | 1540 |
| Lie | 270 | 1541 |
| Dance | 1 | 1088 |
| Wave | 190 | 1726 |
| Bow | 200 | 1090 |
| Sit | 250 | 1091 |

For the frozen Conquer.exe SHA-256 beginning `97ccc3276d46`, REA 7.0.0's
0x410d13 initialization explicitly registers GUI 140 and constructs these ten
ButtonA%d controls with these IDs. 0x4641a3 draws action shortcuts with ButtonA%d;
0x4732ed draws the dragged action with the same art, separately from items and
magic. Control.Ani, GUI.ini and 3DMotion.ini provide artwork, placement and C3 clips.
Do not substitute Redux's alternate Kneel/Think aliases for the native panel IDs.

Online actions use a typed worker intent and native type 1010, subtype 81. They
cancel future movement and wait for an already sent step to finish. Own echoes
confirm the action without restarting its animation clock. Walking, jumping,
corrections and map transfers clear the pose. Rendering uses elapsed time and
authored clip durations, independently of redraw count. All sixteen supported
body/profession previews load the six movement and ten social clips and their
attachments. This asset coverage does not establish exact original pose timing.

The December 4 explicit disposable probe received all ten matching native server
echoes, with unchanged map/position and byte-identical item records. It used only
RustAuditArcher/4983956 on loopback 39958/35816. The private report is
private-validation/protocol/native-actions-01.json. It did not use the owner's
character, grant items, allocate points, or import a baseline. Stamina naturally
regenerated during the test. The two test containers were stopped afterward.

The socket-free world-UI export checks all ten panel buttons, drag bindings,
activation dispatch, swaps, current-owned consumable resolution, exhausted items
and Escape. See hotbar-checks.json in its output. Synthetic inventory checks do
not establish a native consumable-use round trip.

## Buttons above chat: original-client findings

These are separate dialogs, not decoration belonging to the action panel.
Coordinates below are in the original 1024×768 reference layout. The rewritten
client does not yet implement their complete help, CP-mall, mentor or lock services.

| Entry | Native dialog / rectangle | Verified visibility behavior |
| --- | --- | --- |
| Help question mark | 272; (110,663), 15×32 collapsed | 0x42e5cc clears the pending notification and shows the collapsed icon at screen-height minus 105. 0x4394c1 calls this reset when closing other panels if the help control is expanded. 0x42e309 alternates frames 0/2 every 500 ms while a notification is pending. Expanded help queries role-dependent data; this is not a generic quest icon or a fixed level-only rule. |
| Shopping Mall | 289; (132,653), 40×40 | 0x4271c0 registers this dialog and EmoneyShopON artwork; 0x42720b tracks WM_SHOWWINDOW. Neither routine checks CP balance or VIP. The exact caller deciding its initial visibility remains unverified. |
| Mentor Reward | 325; (165,639), 53×53 | HUD initialization near 0x435f4c creates it and immediately calls ShowWindow(5), without a reward-balance or level check around that call. OnInit at 0x425883 binds btn-dssy. Availability of a reward is separate from the entry's visibility. |
| Item Lock | 328; (223,654), 53×40 | The same initialization explicitly shows the entry without a gear/level eligibility check. 0x415f81 binds EquipTie_TieLockBtn. Dialog329 is the separate service window. |

All four resource templates have WS_CHILD without WS_VISIBLE; resource styles
alone therefore do not prove runtime visibility. The Mall artwork filename
Shop/Vip.dds does not establish VIP level-6 support. No admission fields, reward
eligibility or lock transactions are inferred from those labels. Private REA
receipts and resource-style evidence remain under private-validation/rea-ui-state.

## Verification receipt

The workspace test suite, formatting/Clippy, MSVC check and GNU Windows/Linux
builds passed after the shortcut cursor correction. The private actions-hotbar-02
headless export confirms all ten panel buttons, drag targets, dispatch, swaps,
owned-item resolution and both cursor rules without sockets or desktop input.
The separate --check-creation asset audit passed all sixteen body/profession
combinations with the expanded movement/social clip set.

The interactive offline actions-gpu-02 window ran at 144 FPS and exited through
confirmation, but its mouse automation overlapped the owner's pointer use.
Its screenshots and partial bindings are not reliable drag/activation evidence.
The subsequent attempt was stopped when the owner reported this conflict.
A controlled interactive comparison remains pending; do not report those runs
as passed GUI action tests. No further pointer automation is needed to use the
headless checks or the recorded native-server echo result.

## Cool, Lie and visible entry follow-up

Cool, Lie and Sit play their transition once and hold the final pose. None wraps
its authored clip. Repeating a shortcut starts a fresh action instance. Super
armor Cool uses a separate original C3 effect with its own 500 ms delay and one
cycle; moving, jumping or changing action cancels it. See weapon-effects.md.

The four above-chat entry icons are now rendered at the bounds listed above,
with native art and shared hit testing. This implements the owner's explicit
request to show them. Their initial visibility is no longer left implicit in the
rewrite. Help provides usage guidance; Mall opens global CP catalog 2888 using
the native gold Dialog58. Mentor Reward and Item Lock display unavailability
notices. Pending-help notifications and complete visibility eligibility remain
pending. See world-ui.md for Mall purchase wiring and verification limits.

## Shortcut rendering and use feedback follow-up

The owner's 231933 still and 232409 original-client recording supply the shortcut
comparison. Both recordings for this follow-up are copied into references/recordings;
sampled frames live in private-validation/video-review/hotbar-activation-01 and
mall-tooltip-01. GUI.ini 130-1021 starts at (90,98) within the HUD at y627, giving
reference y725. The previous y731 rectangle was six pixels too low. Drawing and
picking now share the corrected row and retain mouse capture for any live drag,
including held drags released away from their source panel. Click-to-carry remains
available. Native 0x4641a3 draws social icons at cell +3/+5 and counts at cell origin
with a black text shadow. Counts now use 12px text at upper left.

Native Conquer.exe 0x436338 draws ItemUse from ani/effect.ani, nine authored frames,
one per 50ms, then clears the effect. 0x437c46 sets its coordinates using one-based
41px columns minus 101 relative to the grid, and HUD top+30. Preserve the full
padded DDS canvases and these registration offsets; centering on their DDS size
puts the painted ring in a different cell. The Rust renderer uploads these small
textures once and selects a frame on a separate GPU layer above the HUD, beneath
tooltips/modals. Its elapsed clock does not depend on FPS or rebuild the HUD bitmap.
Keyboard and right-click valid consumable attempts share this presentation path.
This is request feedback, not confirmation of healing or consumption.

The owner explicitly requested silence at full HP/mana. The common inventory/use
path returns no command or notice, and shortcut activation starts no new effect,
when a positive recovery target is known to be full. Unknown capacities remain
unknown. Frozen MsgServer item dispatch 0x47f079 routes action 4 to 0x4626bc; that
helper reads positive recovery fields 0x13/0x14 and compares current/max values
before applying recovery. The dispatcher has a Ghidra stack warning, so it is not
used to infer additional wire fields or class layouts. Server validation, item
removal and actual HP/MP updates remain authoritative. No server/player patch was
needed. The prior synthetic HP item type 1000000 is named Stancher in this corpus;
its earlier description as Vanilla was a fixture-label error, not an item remap.

The headless check tests all ten held action bindings, consumable binding/use,
full HP and mana silence through keyboard/right-click, current owned identity
resolution, and the 450ms animation boundary. hotbar-use-0.png through -8.png
compose the original effect over a clearly synthetic shortcut fixture. These
exports verify asset/layout/timing paths without sockets or a GPU window; they do
not establish interactive Windows/Linux input or rendered-animation parity.

Verification receipt: 240 workspace tests and Clippy passed, with MSVC checking
and GNU Windows/Linux builds. The hotbar-tooltip-02 layout/effect exports were
inspected against the recordings; the final tooltip outline is included in
hotbar-tooltip-03. The full original corpus verification again passed all 7,780
files with manifest SHA256 de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1.
The checks and static REA opened no live character session or gameplay socket.
