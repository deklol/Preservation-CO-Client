# Native world HUD, status and settings

## Top-left world information

The build-credit banner is replaced by the original English status line:
`[Lab5065] (422,370) Ping: 0047; Fps: 20; 12/31/1969 Wednesday 16:42`.
That example is a synthetic reproduction of the owner's December 5 still.
Live rendering uses the selected Server.dat name, network-worker tile coordinates,
matched native ping replies, actual presented client FPS and received server time.
Offline preview uses local tiles/FPS but has no fabricated server ping or clock.
Missing values show dashes until supplied. Nothing sets a fixed 1969 date or reads
the host wall clock to impersonate server time.

The private server bridge now supplies an otherwise missing calendar from its UTC
clock during account login. The client retains it through game admission, then
advances it monotonically. This is a compatibility-server addition, not proof of
the original MsgServer sending time. See [configuration](server-lab.md#compatibility-server-clock).

Conquer.exe 0x469599 supplies formatting, yellow italic text and English weekday
selection. Its FPS is a frame-period estimate; the rewrite shares the measured
half-second title-bar FPS. The banner bitmap/GPU texture changes only when the
formatted content changes, and fonts remain shared/cached. Native server calendar
and ping layouts, raw-byte retention and the bounded worker scheduler are in
[the packet catalog](protocol-packets.md#world-info-clock-and-ping-december-5).

The world-UI export writes world-info-synthetic.png for visual comparison with
references/recordings/world-info-original-023652.png. Unit calendar/formatting
checks, 249 workspace tests and Clippy passed, as did Windows/MSVC/Linux builds.
Six encrypted synthetic session cases additionally checked fragmented calendar
updates and ping replies interleaved with movement, dialogs and transfers.
These tests opened no owner account and changed no server/database state; they
do not establish a new native live-session latency measurement or clock sample.

The reference is the imported Recording 2026-12-01 222414.mp4, its cropped
frames, and static REA on the frozen 5065 Conquer.exe. Original Control.Ani DDS
art and GUI.ini bounds are used directly. The client does not run Flash.

The native action panel and draggable F1–F10 action/consumable bindings are
described in [actions and shortcuts](actions-hotbar.md), including original-client
findings for Help, Shopping Mall, Mentor Reward and Item Lock. The shortcut cells
keep the normal Conquer cursor; action-panel buttons use the pointing hand.

## Panel layout and equipment

Inventory anchors to the viewport's right edge; the Status/equipment frame stays
at the left edge. Battle power opens as an independent nonmodal Dialog60 beside
Status (native child origin 262,95), with its own Close/Help controls. Drawing,
picking and tooltip placement share these anchors, including odd viewport widths.
Tooltips are composited after panel placement, so moving the left frame cannot
cut an item tooltip into separate pieces. Modal drop confirmations dim the full
viewport above all panels while leaving their contents visible underneath.

Equipment uses the common Status frame/tabs and native Dialog16 slot bounds.
It adds an animated idle portrait from the actual character's C3 meshes, textures
and hand bindings. The GPU draws the idle tracks and attached Super mesh/PTCL
effects using elapsed simulation time, independently of world movement and FPS.
One camera fit samples the idle cycle and stays fixed across redraws; equipment
appearance changes invalidate it. Actor-local depth, native blend modes and a
panel scissor keep the body/effects contained. The portrait draws above native
slot frames/icons; tooltips and modals remain above it through separate cached HUD layers. Closing Equipment
stops portrait submissions. Normal redraws perform no portrait bitmap
rasterization or HUD texture uploads solely for animation. Explicit headless
exports use software rendering of the same geometry and add six timed frames
plus equipment-preview-sequence.png; they do not prove original motion parity.
The owner's original 04:55.232 equipment-panel still supplies the frontal camera
and placement comparison: the portrait faces forward with no world-camera pitch,
in a 140x195 viewport at (51,160). Mesh and particle projection share that camera;
the world's facing and isometric projection are unchanged.

Equipment-slot quality is a separate animation behind each item icon. Native
0x43efc6 maps quality digits 9/8/7/6 to FireLight/RedLight/BlueLight/RoyalBlueLight;
ordinary slots exclude the native quest/non-equipment families, with the original
slot-7/9 exceptions. The setter 0x466122 resets its timer. Draw 0x465658 selects
an authored effect.ani frame every 100ms, cropping the 64x64 source to each control's
extent before drawing its item icon. The renderer caches eight composed native
slot patches per animated control and advances those textures on the GPU. Slot
changes invalidate the patch cache; animation alone never reuploads the full HUD.
Headless exports add equipment-quality-0.png through equipment-quality-7.png.
Double-clicking an owned item uses/equips it or unequips its current
slot. Armor/headgear icons use registered color-prefixed ItemMinIcon.Ani entries,
including received black dye, rather than falling through to the default flower.
Warehouse icon colors come from native row byte 23 (wire byte 39).

Received chat lines anchor at the viewport's left edge and stack upward above
the orb controls. Clearing the visible messages remains local to the client.

## XP, stamina and EXP

Native initialization 0x435590 and drawing 0x436338 distinguish three controls:

| Control | Source and bounds at a 1024x768 reference viewport | Value |
| --- | --- | --- |
| XP ring | Progress42, 92x92 at 0,677 | Received attribute 28, capped at 100 for drawing |
| Stamina | Progress46, 8x70 at 42,685 | Received attribute 9, base range 0..100 |
| Bonus stamina | Progress47, 8x35 at 42,679 | The portion above 100, through 150 |
| Level EXP | Native four-row gold fill at 99,724, width 398 | Received 64-bit attribute 5 / native level requirement |

The ring and stamina use the original bottom-up bitmap cropping from 0x4670d8.
They are independent of HP/MP and have separate hover labels. Incoming changes
invalidate the HUD cache even while all panels are closed; headless exports
exercise that update path. No counter is advanced by redraws or fabricated.

The original 0x4a96ce loader reads ini/LevExp.dat through a file object seeded
with 1234. Its 128-byte MSVC-rand key, XOR and indexed right rotation are separate
from the fixed-key item DAT codec; 0x4ef027 confirms the transform. The bounded
reader lives in sandbox-data and preserves 64-bit thresholds and the third field.
The supplied table has 137 sequential records and a terminal zero requirement.
The different LevelExp.dat file is not used for this display.

## Region music and application icons

World music reads the original MusicRegion.ini map rectangles, title tracks,
playlist entries, declared times and delays. Entry/exit follows the player's
current map and cell; unmapped space is silent. Decoding runs on a bounded worker,
with one shared movement/frontend output device and the Music setting controlling
world playback. Returning to the frontend stops world music. The headless music
report decodes the referenced MP3s and checks selection samples without opening
an audio device; it does not prove audible timing parity for every region.

The build extracts the original executable's 16/32-pixel icon variants using a
bounded Rust PE resource reader. Windows links the original icon group into the
EXE; the window uses the small variant and the taskbar uses the 32-pixel variant.
The runtime carries the generated icon bytes and does not require the original
executable for icons. Linux supplies the compiled 32-pixel image to winit; desktop
integration on every compositor remains a separate runtime check. Build with the
repository-local original inputs to include this artwork. Source packages contain
the reader/build logic, excluding the generated proprietary icon and executables.

## Original HUD composition

Native draw function 0x436338 draws Progress45 backing, HP/MP, then Dialog4 over
them. The final alpha layer contains the frame and glass sheen. Putting the
colored fill above it removes that sheen. Its four atlas rectangles are:

| Frame | Source x,y,w,h | Destination relative to HUD origin (0,627) |
| --- | --- | --- |
| Dialog4 frame 0 | 0,112,256,144 | 0,-3 |
| Dialog4 frame 0 | 0,0,256,54 | 256,88 |
| Dialog4 frame 1 | 0,0,256,54 | 512,88 |
| Dialog4 frame 1 | 0,64,256,54 | 768,88 |

Native 0x456e86 draws the four Dialog5 chat-strip tiles at 256-pixel intervals,
two pixels above its GUI.ini origin. These complete the strip's artwork; chat
submission/history are still unavailable. Native buttons retain their images and
explain unavailable actions. No solid color is painted over authored glass or art.

The HUD controls keep a 1024-pixel reference width, bottom centered on wider windows,
scaling down on smaller ones. The decorative footer continues to both window
edges by continuing the actual composed right-hand blue pattern and gold trim,
at their original size. Each native row is preserved; reflected repeat boundaries
share identical edge pixels. This avoids square texture-patch seams, vertical
repetition and any use of the owner's example image. Status is anchored to the viewport's left edge;
settings remain centered. Drawing and picking share these transforms. Scene zoom
never scales the UI. The full-width footer has straight, square outer edges.
There is no artificial corner clipping; this supersedes the earlier centered
panel's rounded end caps. The gauge retains its native circular frame.

When the gauge is exposed away from the window edge, its missing left rim is
completed from the six exposed native gold right-rim columns (Dialog4 frame 0,
94,156,6,100), constrained to the circular rim. The panel/hotkey joint below
the circle is excluded, and the original left-side pixels are not overwritten.
It extends six logical pixels into the left gutter; icons, glass and the gauges are not mirrored. These are
centered-layout adaptations and do not modify any imported source texture.
The full-width patterned band occupies the bottom 73 reference pixels. Drawing
and input share its bounds: clicks and wheel input on it cannot move/zoom the
world, while the scene above the band remains available. Control positions and
their native sizes do not change with the gutter width.

## Gauges and server values

Native initialization 0x4355f9..0x435674 and SetImageSize 0x467999 use 74 rows,
36-pixel HP width, 86-pixel full-health width and 34-pixel MP width. Preserve these
registrations, including transparent padding. Draw 0x4670d8 selects Frame2 for
full health. The zero-maximum-mana mode uses the whole red HP sphere; positive
mana uses the red HP half and blue MP half. Both halves have current/max tooltips;
when the right half represents health, its tooltip also represents health.

Explicit server maxima take precedence. Otherwise stat/promotion, equipment base,
+N health and enchantment bonuses are used. Native maximum-health function
0x4a8058 traverses all nine equipment slots: the gourd supplies health/mana bonuses.
The earlier 7585/0 discrepancy came from incorrectly excluding it, not proof of
bad stored character values. Unrecognized capacities remain unknown. These are
display calculations; no server attributes or database fields are rewritten.
Transforms, expiry flags, every status modifier and delayed damage-fill animation
still need broader native comparisons.

## Status and battle power

Status shows the received name, level, profession title, PK points, mate, four
attributes and free points. Empty/None/Chinese no-spouse sentinels use the same
`--` placeholder as unavailable guild/position. Native guild ID/rank/leader updates
are decoded; a missing guild name uses `Guild <id>` rather than an invented name.
Combat details derive base attack/defence and magic values from original item and
upgrade tables, including offhand attack and Dragon/Phoenix gems. Unknown metadata
displays `--`; transformations, expiry and all temporary modifiers are not covered.
Allocation uses the recovered eight-byte type-1024 layout, bounds the spend against
received free points and preserves first-life fixed-stat caps (Water Saint: 110;
others: 120). Server authority remains final. The owner subsequently requested
the original immediate allocation feedback: native client 0x4a8948 adjusts its
local values before sending 1024 (constructor 0x4de339). Status now projects
queued deltas immediately and consumes their local free-point budget. Confirmed
network state stays separate, and received values/fresh admission reconcile it.
Plus buttons stay usable until all available points are allocated. Allocation
uses the bounded worker command queue;
there is no wait/relogin notice, asterisk or automatic retry. The existing
disposable native-server item-attributes-03 receipt confirms persistence:
Strength 74->75 and free points 10->9 after a fresh admission. That receipt is
server evidence; the immediate display behavior is established by client REA.

Native 0x4aac39 computes battle power from level, five points per rebirth, quality,
sockets, Super gems, upgrades and other bonuses. It excludes the bottle and arrow
contribution and doubles the qualifying main backsword/two-handed weapon while
excluding its off slot. This is deliberately separate from vitals, which include
the gourd. Local item updates and level/rebirth changes refresh the displayed total.

Native peerage receiver 0x4e307e and parser 0x4b8028 supply the nobility bonus.
Type 2064 uses its packed strings at wire 16 and info mode 3; both the header and
text identity must match. The four ASCII fields are identity, donation, bonus and
ranking. Accepted native bonuses are 0,1,3,5,7,9,12. Bounds and native padding are
retained; another player's update cannot change local battle power. The native
fixture supplied a 12-point bonus and the derived total was 282, agreeing with
the original recording. A separate breakdown window now lists the supported
contributions. Badge effects, shared guild/mentor bonuses and every equipment-expiry
rule remain incomplete. Item removal and equip/unequip acknowledgements update it.

## Settings and checks

Options support music/effect volume, name visibility, 800x600/1024x768 windows,
borderless fullscreen and the existing exit dialog. Settings contain no credentials
and live only in ignored assets/ui/5065/settings.json. Full shadows, kill counter,
extra options and deletion remain unavailable. Five editable letter shortcuts
default to I (inventory), C (Status), E (equipment), O (Options), R (walk/run).
Duplicate assignments swap bindings; Reset restores defaults. Windows are
nonmodal; Escape closes an open panel before the exit confirmation.

The explicit native GPU warm-up check exports private HUD/status/settings and
gauge-tooltip PNGs beside its report. Clearly named synthetic gauge fixtures
exercise partial mana and zero-mana fallback in memory, without sending packets
or changing the live snapshot. This opens no original-client VM and does not run
English-dialog tests. See online-client.md for live check receipts and limits.

## Latest comparison receipt

The final native Windows check retained initial-login full-bar/GPU readiness and
exported the panels for comparison with the original recording. It displayed
8093/8385 health, 800/800 mana and battle power 282 with a received 12-point
nobility bonus. The gourd correction restored both capacities without altering
SQL or character values. An alpha check across the lower panel interior found
zero transparent or partially transparent pixels. Real current/max tooltips and
the separately named synthetic zero-mana fallback were visually inspected.

190 workspace tests, formatting/Clippy, MSVC checking and Windows/Linux builds
pass. Six synthetic encrypted session cases and PowerShell/Bash syntax checks
pass. Native battle-power receipt and GUI checks are distinct from unit tests;
they do not establish all character configurations, badge animation, every bonus
source, movement or native portal parity.

The latest footer adaptation completes the gauge's exposed gold left rim and
continues the native right-edge pattern/trim across both gutters, with no
vertical patch repetition. The owner's example image is not a runtime asset.
The owner subsequently requested square corners for this full-width design;
all artificial corner clipping has been removed. Seam equality, native control
placement, opaque corners and footer input bounds pass regression checks.
190 workspace tests, formatting/Clippy, Windows checking and Windows/Linux
builds pass. These decorative changes do not modify server/player data.

## NPC services and inventory

Click nearby shop NPCs to open their original Shop.dat catalog. Silver-only offers
support paging and right-click purchase. Right-click bag items to use/equip;
selling requires dragging an owned bag item into the shop. Drag an offer into
Inventory to buy. CP offers use the quantity/confirmation flow described below. Silver-shop Repair selects damaged bag equipment
and submits a native request; a live repair round trip remains unverified.
Warehouse NPCs open item storage and savings; right-click
an inventory item to store it or a stored item to withdraw it. Dragging between
the two panels performs the same actions. The invented Buy/Sell/Store/Withdraw
item buttons are removed; currency Deposit/Withdraw controls remain. Enter a
positive silver amount for Deposit/Withdraw. Moving away closes the service.
Other NPCs retain native quest-dialog pages and offered links; this is not a quest
journal or proof that every quest action works.

Inventory uses Dialog12, the native 40-cell grid, grouped silver/CP balances,
currency artwork and Help/Close controls from GUI.ini group 153. Owned item icons
use the same native animated quality backgrounds as Equipment. Item tooltips
have an icon column, translucent backing, italic text and colored requirements,
base stats, sockets, upgrade/blessing/enchantment and description lines. Their
layout follows the owner's December 4 132839 recording; unsupported item-specific
modifiers and specialized use dialogs are not complete native parity.

Right-click and double-click dispatch use/equip/unequip; right-click equip chooses
the normal slot rather than inferring automatic off-hand placement. Drag an
inventory item to a compatible equipment slot, equipped gear back to Inventory,
or an inventory item onto the floor. A six-pixel threshold distinguishes dragging
from clicking. Invalid targets, focus loss and changed/removed source items cancel
the gesture. Main-hand removal requires an empty off hand and inventory space.
Server acknowledgements alone change ownership or slots. Transactions remain
serialized/rate-limited. Recovery items do not dispatch use when their known
capacity is full. Ordinary recovery/unenhanced equipment drops are immediate;
valuable, enhanced and unclassified profiles retain an in-viewport confirmation.
This is conservative for native special flags not yet mapped completely.

Drops choose a free cell in the player's surrounding 3x3 neighborhood, including
the occupied-by-self center. Cursor distance/direction does not select the tile.
Collision, static NPCs and existing floor items exclude cells; the server
validates the final request. Other moving actors remain unsupported. The owner's
December 4 155920 recording demonstrates nearby drops and stable bag positions.
Native 0x4b0c40 confirms the nine-cell boundary and legality checks, but includes
a directional preference before a fixed fallback. Random free-cell selection is
the owner's requested placement policy, not a claim of native uniform randomness.
Floor items use MapItemIcon art. One click approaches the item's tile and sends
one pickup request after the last movement step completes. Item disappearance,
changed coordinates/map/epoch, new movement, focus loss, modals and a 30-second
timeout cancel the intent. The original pickup.ani supplies the animated hand
cursor with its native hotspots/sequence/jiffy timing. Pickup actor animation and
sounds remain incomplete. Incoming server notices appear above the footer; outgoing chat,
the F-key item bar, sash and complete social windows remain pending.

Bag cells are separate presentation state from the server's ID-sorted ownership
map. Pickup fills the first empty cell. The owner's subsequent clarification
requires removal/equipping to shift every later cell forward by one, preserving
their current order rather than sorting/grouping by item type or identity.
Dragging between bag cells moves or
swaps them without a server transaction. A normal left click does not select
or highlight an item; shop/warehouse selection remains service-specific.
Layout currently lasts for the admission and resets on disconnect.
Ground artwork is centered horizontally and vertically on its map tile, as
native renderer 0x493a94 does; the old bottom alignment with +8px was incorrect.
Hit testing uses the same centering. Pickup waits for both worker arrival and
the presented character position to reach that tile, including interpolation.
Shift-click sends native action 79 via the movement worker after its current
step; it cancels queued steps and changes facing without relocating the player.
Item class requirements use the exact ProfessionalName.ini promotion title
(e.g. TrojanMaster), without a numeric code or basic-class fallback.
Per the owner's subsequent clarification, footer buttons (Status, Items,
Friends, Guild, Options and the other bottom-panel buttons) have no tooltips.
Health/mana, XP/stamina/EXP and item tooltips remain enabled. The native chat-emote button is
Button513/TalkBtnAct at GUI 145-1096; the control and tooltip are restored.
Emote selection/chat submission remain unavailable with the other unfinished
outgoing chat controls; this does not claim a working chat composer.

The supplied native TQ table includes type 1060039, absent from the English
installation's itemtype.dat. Its original ItemMinIcon/MapItemIcon ANI entries
alias 1060100. A display-only compatibility entry translates 虚空传送符 as
VoidTeleportScroll and reuses the English corpus's registered scroll artwork;
the original description identifies a Serpent-area bridge at (535,558).
It is a translation, not an asserted official English item name. Existing English
records are never replaced, and no database/item grants or frozen inputs change.
The HUD Friend control uses Button41/SkillBtn (the English Friend caption),
not Button54/TalkBtnH, which belongs to a chat-channel control.

December 4 pickup/bag verification: containerized workspace tests, formatting,
Clippy, MSVC checking and Windows/Linux builds passed. The Windows headless
inventory-pickup-02 receipt verifies single-click neutrality, local bag swapping,
successive point reservations and free-point-only acknowledgement using a
recorded snapshot and explicitly synthetic attribute updates. All 36 recorded
item records have known names and decoded icons, including the two 1060039
scrolls. Three original pickup cursor frames and their authored sequence/rates
decoded successfully. The HUD export was inspected for the Friend artwork.
These checks opened no sockets/audio devices and made no live player changes;
live pickup/drop, allocation acceptance and interactive cursor parity still need
an owner test. The REA7 server query at client address 0x4de339 failed and is not
server evidence; the verified allocation constructor/sender are in Conquer.exe.

## Original-client interaction evidence

December 4 interaction follow-up: workspace tests, formatting/Clippy, MSVC
checking and Windows/Linux builds passed. The private native-interactions-01
export exercises 23 consecutive synthetic allocation clicks, all four native
shop/storage commands through right-click and drag, stale stored-item drag
cancellation and HUD hover placement. Recorded item metadata resolves 130109
and 118109 to TrojanMaster; 130065 requires Trojan. New movement/pickup tests
cover action79 after a current step and waiting for the presented pickup position.
The intermediate hud-tooltips-gpu-05 offline window rendered the Status tooltip
and restored emote art before the owner clarified that footer-button tooltips
must be disabled. It exited normally and opened no server session. Its title
reported about 145 FPS; this is a short offline observation, not a sustained
online performance claim. No owner character or server SQL was changed. Live
facing/pickup/service/allocation acceptance still needs owner verification.

Additional frozen-client REA: 0x493a94 centers floor icon width and height about
the projected cell; its MapItemIcon string is at 0x55fc34. Store helper 0x4b467b
passes action1 and the item identity into native package constructor 0x4e28e0.
The existing native-server persistence receipt is reused for allocation; no
further gameplay commands or English-dialog tests were sent to the live server.
After the owner's button-tooltip clarification, native-interactions-02 passes
with footerButtonTooltipsDisabled=true. Health/right-gauge, stamina, XP/EXP and
item-tooltip exports remain available. The final Windows/Linux builds, MSVC
check, workspace tests, formatting and Clippy pass without the temporary trace.

The repository-local reference is Screen Recording 2026-12-04 132839.mp4,
sampled under private-validation/video-review/inventory-native-132839-01.
Static REA uses the frozen Conquer.exe SHA-256
97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89.
Pseudocode is analysis evidence, not recovered original source.

| Feature | Original evidence |
| --- | --- |
| Use/equip dispatch | 0x4b108b sends native item action 4 with the ordinary equipment slot or consumable parameter 0; recovery items check current/capacity first. |
| Unequip ordering/capacity | 0x4b192c refuses main slot 4 while slot 5 is present, checks inventory count below 40, then sends action 6. StrRes 100052/100053 supply the native notices. |
| Off-hand visibility | Local panel binder 0x44cbcc enables it for professions 11..15, 21..25 and 40..45. An unexpectedly received off-hand item remains accessible for removal. Image160 supplies its native frame. |
| Drag/drop | 0x473444 dispatches inventory/world drag operations; 0x478203 (query 0x478414) distinguishes ordinary direct drops from rare/special confirmation. 0x4b0c40 chooses an adjacent cell and performs its bounded fallback search. |
| Inventory layout | GUI.ini 153-1126/1127/1128/1129/1561/1562/1667 and original Dialog12/Button120/Button121/EmoneyNavigation art. |
| Tooltip styling | Equipment and inventory hover frames in the owner's recording: icon at left, italic stat column, white base values, green sockets, purple upgrades and colored blessing/enchantment. |

StrRes 10402 and native 0x471ae4..0x471aea confirm Attack Rate uses
100000 / attack interval, rather than displaying the interval itself.

Unfocused windows continue receiving redraws and advancing the presentation clock;
focus loss still cancels pointer gestures and future movement. This is the owner's
requested rewrite behavior. A scoped native-window WM_KILLFOCUS/WM_SETFOCUS check
compares two equipment-portrait captures; it is separate from real Alt-Tab,
minimization, driver/compositor throttling or original-client background parity.

The reviewed input follow-up passed 225 workspace tests, formatting/Clippy,
MSVC checking and GNU Windows/Linux builds. inventory-native-reviewed contains
the visual exports and item-input-checks.json: recorded-snapshot right-click,
drag equip, protected-drop confirmation, stale-drag cancellation and unequip
ordering passed without sockets or live player changes. Missing fixture content
is reported as inapplicable rather than a successful interaction test.
inventory-focus-gpu-01 compared two portrait captures after scoped focus loss;
the portrait changed, the window reported 143.2 FPS / 6.98 ms, and confirmed exit
returned zero. This does not retest a live consume/equip/drop round trip, special
item dialogs, every native protection flag, actual Alt-Tab or minimization.

Disposable native-server receipts under private-validation/protocol cover
item-shop-03, item-equipment-04, item-warehouse-03, item-attributes-03 and
item-use-drop-06. They verify native item/currency round trips and a fresh
admission for allocation. They use RustAuditArcher, not the owner's Test[PM], and
do not promote a new baseline or run original-client English-dialog tests.
Headless `--check-world-ui <saved-probe.json> <new-directory>` exports the panels
without sockets, GPU or audio; synthetic layout fixtures are named explicitly.
These exports are distinct from interactive original-client visual parity.

December 3 verification: 206 workspace tests, formatting/Clippy, MSVC checking,
GNU Windows and Linux builds passed. Six synthetic encrypted session cases passed.
PowerShell parsing and separate Bash syntax checks passed for changed wrappers.
The frozen manifest verified 7,780 files / 1,303,934,126 bytes with no changes
(manifest SHA-256 de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1).
Private services-final-01 exports were inspected for inventory, shop, Status
details, item tooltip, warehouse and shortcuts. These are composited UI exports,
not a new interactive GPU/server session. Source packaging includes the new Rust
modules and excludes the private reports, assets, player SQL and binaries.

December 4 follow-up: 215 workspace tests, formatting/Clippy and MSVC checking
passed. The Windows executable built and its headless hud-followup-04 exports
were inspected for right-edge inventory, independent battle power, equipment
portrait and contiguous tooltips, left-edge chat, and partial XP/stamina fills.
The counter fixtures exercise received-value cache invalidation without changing
the live character. The music report decodes all seven referenced MP3s across
194 configured regions and distinguishes Twin City castle and hunting-area
selection samples. Compiled window-icon bytes and the linked Windows executable
resource both match the original icon group. These checks do not establish
audible transition parity, animated portrait effects or an interactive GPU
comparison. The portrait was a cached static idle pose in this receipt; the
subsequent animated implementation and its checks are described above.

The animated-portrait follow-up passed 219 workspace tests, formatting/Clippy,
MSVC checking and GNU Windows/Linux builds. The --check-creation check sampled
all 16 class/body idle portraits and attachments without GPU/audio devices.
Private equipment-animation-01 exports include six distinct timed frames of
Test[PM]'s recorded equipment. A separate offline native GPU check captured
equipment-gpu-01/equipment-a.png and equipment-b.png with changing idle/effect
frames, contained rendering and slot occlusion; closing Equipment removed the
portrait. The window reported 145 FPS / 6.90 ms with the preview open on this
machine, then exited through confirmation with code zero. This was an offline
rendering check, without logging into or changing the live character, and is
not a claim of motion parity with the original equipment preview.

The subsequent facing/quality correction passed 221 workspace tests,
formatting/Clippy, MSVC checking, Windows/Linux builds and all 16 class/body
portrait checks. The owner supplied the original 04:55.232 still; compared
equipment-quality-02 exports face forward with the body aligned below the
title area and native quality animations behind the item icons. All eight
quality exports have distinct frame hashes. Static REA receipts for 0x43efc6,
0x466122 and 0x465658 are under private-validation/rea-ui-state. The isolated
offline equipment-quality-gpu-01 capture verifies the frontal GPU portrait,
clipping and clean exit; it reported 144.2 FPS / 6.94 ms. This offline scene has
no server-owned inventory and therefore does not establish a live quality-slot
round trip. Original motion comparisons beyond the supplied still remain open.

## December 4 shop and above-chat follow-up

GUI152 uses Button203/Button204 paging arrows, Button121 footer Close,
Button444 Help and Button110 Repair. The invented text arrows and Shop X are
removed. Original initialization 0x43dfee constructs these controls; renderer
0x43e21c draws Repair only when 0x4bcbfa's shop currency flag is zero, and uses
Dialog58 instead of Dialog11 for the other shop profile. Repair clicks are also
guarded by this flag in 0x43e46b. CP purchase support is described in the later quantity follow-up.

Silver-shop Repair toggles item-selection mode, shows the original Fix.cur over
inventory items, and submits 1009/14 for a damaged, unequipped owned item.
Right-click cancels this mode without selling or consuming anything. The client
checks ownership/revision, bag location and NPC proximity; the server owns price,
silver balance and resulting durability. Synthetic UI dispatch and packet checks
passed; a native repair transaction has not yet been observed. Never describe the
synthetic damaged-item fixture as a repair on the owner's inventory.

Hovering a visible NPC now selects original Npc.ani using the same model hit test
as clicking it. Picking runs on pointer changes, without redraw-frequency mesh
scans. UI, minimap and modal priority is retained. Shop offers use the normal cursor;
F1–F10 shortcut cells still keep the normal cursor.

Help, Shopping Mall, Mentor Reward and Item Lock entry artwork is now visible at
the original above-chat coordinates, within the centered HUD reference column.
The owner requested these visible entries after reporting them missing. Help
opens usage guidance; Mentor Reward and Item Lock services remain unavailable
and cannot grant rewards or lock equipment. Mall support is described below. No fake notification blink
or VIP condition is added. The native pending-help and Mall visibility conditions
still require further compatibility work; see actions-hotbar.md.

The private shop-cool-followup-01 headless export was inspected against the
owner's shop comparison. shop-followup-checks.json verifies native control art,
Close/Repair dispatch, cancellation, currency filtering and four entry hitboxes.
The damaged item is synthetic; the export opens no sockets/audio/GPU and changes
no live player data. Interactive cursor and repair round trips remain pending.

Final receipt: workspace tests, formatting/Clippy, MSVC checking and GNU
Windows/Linux builds passed. shop-cool-followup-05 includes the inspected native
shop/footer/entry layout, successful synthetic repair/cancellation checks, decoded
five-frame Npc.ani and Fix.cur, and the finite original armor burst sequence.
The sixteen class/body Cool asset checks passed. The frozen original client
baseline verifies all 7,780 files unchanged. No desktop input, combat, owner login
or live player/database mutation was performed for these final checks.

## Content-sized dialogs and CP Mall follow-up

NPC pages now center horizontally at the viewport's top and fit their text/portrait and
choices. Choices use two columns with a maximum of six rows. Longer server pages
retain every offered link through local Previous/Next pages, reserving the sixth
row for navigation. Wheel scrolling and the Close [Esc] footer are removed. Pages
without choices offer See you later, which sends cancel rather than a gameplay
choice. Description text is yellow; options are white and red on hover. The native
small X and Escape close the panel. Panel picking takes priority over overlapping
Status/Inventory; world input still works outside it.

Shopping Mall opens the original gold Dialog58 using Shop.dat catalog 2888 and
MoneyType 1, without a nearby NPC. Conquer.exe's root-window command 1099 opens
this same ID through 0x437af5. Only this global catalog bypasses NPC proximity;
ordinary shop transactions keep their existing ownership/revision/proximity
checks. Purchases use native 1009 buy requests, with server-owned CP deductions
and item results. CP prices come from ItemType field 36; CP shops reject sales
and do not expose silver repair. A live Mall purchase remains unverified.

Inventory, warehouse balances/entry and shop prices share comma grouping for
money and CPs. Trade remains unimplemented; its eventual typed amounts must use
the same formatter. Visible bag, storage and shop items retain the normal
cursor, as do F1-F10 slots. Equipment previews now draw above slot
frames and quality backgrounds, with tooltips and modals still composed last.

The headless world-UI check additionally writes npc-short.png, npc-six-rows.png,
npc-paged.png, npc-paged-last.png, npc-fallback.png, npc-layout-checks.json,
shopping-mall.png and mall-catalog-checks.json. These synthetic/saved-snapshot
checks open no sockets and cannot prove a live purchase or visual parity.

Verification receipt: 237 workspace tests and Clippy passed, with MSVC checking
and GNU Windows/Linux builds. The dialog-mall-six-rows-02 saved-snapshot exports
were inspected for the six-row layout, gold Mall/edge composition and grouped
balances; the equipment preview layer export was also inspected. Overflow checks
preserved all 32 synthetic server choices. These checks used no live account or
socket and establish neither a native Mall purchase nor complete visual parity.

## Quantity purchase and item input correction

The owner's 222115/222153 originals show GUI290's quantity page. Static REA on
frozen Conquer.exe verifies initialization at 0x4189b2, quantity setup at
0x41912a, total-cost page at 0x4194ab and two-stage acceptance at 0x41960e.
The client limits purchases to min(CPs/unit CP price, 40 - occupied bag slots).
2/5/10 replace the input; Max uses that limit. Original 0x419839 sets edit text
rather than adding to it. Confirm first shows total CP cost; a second confirmation
sends one native 1009/1 with quantity at wire20, as constructed by 0x4bbf7d.
No local CP deduction or item grant is performed. Both limits are rechecked against
current state at final confirmation; the server remains authoritative.

Panel item hover now keeps the normal cursor. Click an inventory/shop/storage
item to carry it without holding the mouse, then click its destination; traditional
held dragging remains supported. Right-click or Escape cancels carrying. Original
identity/raw-data checks still invalidate stale carried items. Inventory right-click
uses/equips even while a shop is open. Selling requires dropping into a silver
shop; CP shops do not buy items. Warehouse right-click still stores/withdraws.
This corrects the path that sold Vanilla instead of requesting healing. The former
shared 500ms item-request rejection timer is removed; commands retain their bounded
16-entry worker queue and server-owned item/stat results.

The owner's 223218 recording was copied into references/recordings and sampled
under private-validation/video-review/sale-tooltip-01. It shows a yellow Sell at:
33333 line for the full-durability club. Original tooltip 0x4726be calls 0x4b2948:
(price * current durability / maximum durability) / 3, or zero when maximum is zero.
Bag tooltips in silver shops now show this amount with comma grouping. Unknown
metadata does not acquire a guessed price. Native object restriction byte +0x150
can force zero; its wire mapping is still unverified, so special-item eligibility
and the final amount remain server-owned.

The headless world UI export adds mall-quantity.png, mall-confirmation.png and
inventory-sale-tooltip.png. It exercises excessive-quantity rejection, two-stage
confirmation, current limits, normal item cursors, click-to-carry, and synthetic
Vanilla use while a shop is open. These saved/synthetic fixtures change no live
character, and are not live CP-purchase or HP-restoration evidence.

Verification receipt: 239 workspace tests, Clippy, MSVC checks and Windows/Linux
GNU builds passed. item-quantity-01 completed headlessly and its quantity,
confirmation and sale-tooltip PNGs were inspected against the supplied originals.
The synthetic Vanilla check emitted use/equip action 4 with parameter zero while
a shop was open; it did not emit a sale. All 7,780 frozen original files passed
reference verification (manifest de4f88225d9a60bed2325cc19822a6f08d1c519d09c81e43556b45ae58da26d1).
Live CP deductions and live HP restoration have not been verified by these checks.

Mall/shop tooltips now use the colored item detail layout, icon and description,
with yellow Price and CP/silver units. Original ItemType base amount/limit,
sockets and plus fields supply offer details; no owned item or network state is
created. The owner's 231657 recording and the new shopping-mall.png export were
inspected. Shortcut follow-up details, native geometry/ItemUse registration,
full-vital silence and server findings are recorded in actions-hotbar.md.
