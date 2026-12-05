# Instructions for coding agents

These rules apply throughout this repository. Claude, Gemini and Cursor entry
files import or point here; maintain shared instructions in this file.

## Original behavior first

- December 6 combat follow-up: see docs/actors-combat.md for native pickup 280,
  hit 320, TME terrain sequences and status-driven Cyclone timing. Local pickup
  presentation starts after writing the request; never await a self-echo or use
  the floor item ID as the picker. Incoming pickup animations drive remote actors.
  Keep XP-ready and active-buff display clocks separate and reset both on fresh
  character initialization. Super gem and
  target role effects follow actor translation without inheriting actor size or
  facing. Persistent effects loop until received status removal, preserving their
  clocks through movement. Camera clamping and zoom picking share the displaced
  player anchor. The XP bar is raised 10px by owner request. Active-XP extra time,
  kill extensions, projectile/special playback and full skill visual parity remain
  explicit gaps; never clear server buffs from a presentation timeout.

- Before implementing or changing a game feature, use the repository's Docker
  REA/rea-agents 7.0.0 tools to investigate how the original 5065 client and
  supplied original server implement it. Read [the REA guide](docs/rea.md) and
  existing feature evidence first. Reuse verified findings for the exact frozen
  binaries where they already answer the question; do not repeat analysis solely
  to satisfy this rule.
- Check both sides: client presentation, input and timing, and server validation,
  packet handling, state changes and responses. Follow relevant callers/callees,
  cross-references and original asset/configuration mappings. If one side is not
  applicable to a purely local feature, record why. Use repository-local original
  files under assets/5065 and references/conquer/TQServer; emulator and 5721
  sources are secondary comparison evidence, not authority for 5065 behavior.
- Verify binary hashes before using native addresses. Record the relevant binary,
  function addresses, packet fields, conditions and asset mappings in the feature
  documentation; keep raw REA output and captures in ignored private-validation/.
  Distinguish verified original behavior, observations, hypotheses and deliberate
  compatibility workarounds. A missing packet in one session, failed search or
  emulator implementation does not prove the original feature is absent.
- Base the Rust implementation and regression cases on those findings before
  guessing behavior or designing a replacement. Where evidence is incomplete,
  state the gap and investigate the relevant original path before claiming parity.
  Prefer static analysis before live sessions; retain the existing restrictions
  on occupied accounts, VM interaction and player-state mutations. This rule
  does not authorize new live experiments or require a Flash runtime in the rewrite.

## Project and scope

- Footer Skill and right-edge skill-tray icons/page controls keep the normal
  cursor, per the owner's latest clarification; preserve skill tooltips. All four
  Status pages retain their selected tab and dynamic battle-power badge.
  Proficiency categories use Control.Ani Button90/91/92 and native level marks
  (0x46636e / 0x4663bd), not plain replacement labels or a single rank symbol.
  XP-ready status 26/0x10 starts a worker-owned 20-second window. Its shrinking
  green/yellow/red bar is an independent GPU layer, not a full-HUD redraw clock.
  Expiry sends native action 93 once; preserve received flags separately from
  the expired presentation window. Clearing/reinitializing discards its clock.
  Actor status 26/0x800 starts the native 3.75-second mesh fade; dead spawns must
  retain death state. Server 132 still owns entity removal. Floor items wait for
  native 1101/action 2; never delete them on an invented client TTL or poll the
  server per render. See docs/actors-combat.md for lifetime assignments and limits.

- Shared effect support includes native C3 SHAP/SMOT ribbons. Use the shared
  loader for gem/skill trails; do not patch only goldendragon. Audit via
  content.ps1 -Action CombatAssets / content.sh combat-assets. Missing source
  assets and rejected particle profiles stay explicit. 2100096/2100097 CP-card
  artwork is absent from the frozen English corpus; do not claim corrected icons
  from metadata names or substitute unrelated item art as native parity.
  Self-targeting XP selections activate without replacing the regular footer
  skill. Disabled/passive skills are dark and silent in both UI locations; clear
  an unusable/removed selection. Native 1025 proficiency and owned 109/110 removal
  are server-driven, not local awards. Sent attack cues are presentation only,
  separate from damage; preserve the committed clip and defer new locomotion on
  the worker. See docs/actors-combat.md for native evidence and remaining limits.

- December 5 feedback: the footer Skill control toggles right-edge physical/magic
  trays, with XP between them when the received status permits it; the status
  skill page is separate. Use Magic.Ani and its native 50-pixel icon region,
  excluding padded DDS space. Enabled selection updates the footer icon and
  closes every tray. Unavailable skills use dark icons and silently ignore input;
  explicit server resources/equipment determine eligibility. Use native attack
  sound mappings through the shared mixer. Moving actors need the ground-shadow
  pass too. Ordinary death uses authored 330 -> 331, not hit reaction 320;
  severity/moving variants and full corpse lifecycle visual parity remain pending.
  Creature bars
  start from spawn HP and are red; dead actors have no empty bar. Unknown maxima
  remain unknown even when an alive status bar is shown. Ctrl-left-click latches
  worker-paced repeats; other actions cancel queued melee/bow requests. Keep
  latency/corrections/server death authoritative and never pace hits on redraws.
  Cancellation stops approach/future attacks, not the finite attack animation
  already playing; retain its presentation clock and finish the committed step.
  See docs/actors-combat.md for exact evidence, secondary XP mapping and pending
  interactive verification; do not treat the synthetic XP-ready image as live proof.

- Actor/combat work is documented in docs/actors-combat.md. Keep native 1014
  name count at wire 90 and its one-byte tail, 32-byte 1022, 12-byte 1103,
  1105 count at 16 with twelve-byte rows/tail, and 1015's two-byte tail.
  Actor state and appearances are bounded and reset across maps/sessions;
  never derive a remote actor from the local preview. Reserve bounded combat
  history for both local and remote fights. Native creature reception, melee/kill,
  Phoenix and Aegis4 were observed in a separate disposable lab. Hercules remains
  unconfirmed; a sent cast is not success. Remote-player sessions, spell effects,
  complete death/revive and interactive parity remain pending. The guarded
  actors-combat-01 probe temporarily equips an existing spare club and restores
  the sword; inspect interrupted copies before retrying. Never promote its
  combat/XP/equipment experiment state to the SQL baseline or working server.

- Arabic/RTL/emoji presentation is an opt-in extension via
  `--experimental-unicode`; see docs/unicode-text.md. Keep UTF-8 UI strings,
  shaping, bidi, grapheme editing and fallback fonts separate from the legacy
  GBK wire profile. Never silently send UTF-8 or replacement bytes to a 5065
  server. Future UTF-8 servers require an explicit encoding/profile agreement;
  text rendering fixtures do not establish online chat delivery. Noto emoji
  downloads are explicit, pinned and repository-local under assets/fonts.
- This project builds a native MMORPG game client for Conquer Online 5065.
  Design features for a persistent, shared online world: multiple players,
  server-owned characters and inventory, NPCs/monsters, combat, progression,
  economy and social interactions. These are requirements to implement, not a
  claim that all multiplayer systems already work.
- Online gameplay is the primary product and acceptance target. The offline
  preview, synthetic fixtures and headless replays are development/testing tools;
  their success does not complete a server-backed feature. Implement applicable
  requests, responses, entity lifecycles and synchronization as well as the UI.
  Preserve server authority over gameplay outcomes; presentation/interpolation
  must reconcile with server state and handle latency, corrections, disconnects
  and map/session changes. Never substitute local grants, simulated opponents or
  offline-only interactions for requested online functionality. Report the actual
  online verification boundary and any remaining gaps for each feature.
- Build a Rust rewrite matching the supplied Conquer Online 5065 behavior and
  appearance. Windows 11 x64 is primary; Linux targets are Debian, Ubuntu,
  Fedora, Arch and Bazzite. Keep wgpu/winit and prefer Rust for new logic/tools.
- Online is the default. `--offline` explicitly selects the separate local
  login/creation/world preview; never silently fall back after a connection error.
  The shared sandbox-net crate implements real account/game sockets, RC5 account
  login, native DH/CFB exchange, admission, user-info and the ordered world-entry
  handshake (74/75/76/77/78/97/130). The December 2 Docker probe reached Test[PM]
  level 130 and received Twin City map 1002 at (444,453). The initial
  online scene loads its server equipment/map in a background job; cancellation
  discards its pending result without applying stale assets to a later session;
  recorded native snapshot assets pass, while interactive visual checks remain
  pending. Nearby ordinary static NPCs now have a bounded/coalesced 512-ID store,
  native 2030 spawn/update and 1010/132 despawn. Their model worker caches up to
  256 appearances per session and ignores stale results after disconnect.
  npc.ini / 3DSimpleObj.ini and C3/Action.dat supply standby visuals; special
  FixDir/blend/effect profiles remain unsupported and must not use fake models.
  NPC name/visibility and rendering performance still need visual verification.
  Online walking/running/jumping now use a monotonic worker scheduler and native
  12-byte walks / 24-byte jumps. The UI submits one coalesced intent; never put
  socket writes or movement pacing on redraws. Use authored foot durations,
  bounded 256-cell plans and the existing jump landing checks. Corrections 108
  cancel queued plans, invalidate their epoch, snap position and send packed
  acknowledgement 138. Own jump echoes confirm rather than replay motion.
  Map relocation reloads server-owned destination assets, clears old NPC/dialog/plans, and increments the movement epoch.
  Space/focus loss/modals stop future steps while the last sent step finishes.
  Native Windows/Linux round trips verified walk/run/jumps and restored (444,453),
  preserving item identities/types/slots/dyes. See docs/online-client.md for the
  explicit loopback fixture probe; never run it during ordinary startup or against
  an occupied account. Speed parity, interactive input/visual checks, long-session
  heartbeat behavior, complete progression/item synchronization, combat,
  monsters and remote players remain pending; do not claim complete online gameplay.
  Initial inventory uses the native 44-byte type-1008 profile, not Redux's 52
  bytes. Keep mode-4 other-player equipment out of the local snapshot, bound
  distinct items to 512, and retain raw unknown fields. Online appearance never
  inherits local weapons, dye, guild/rank or HP. Prefer explicit server maxima;
  the vitals catalog supplies classic display capacities from received stats and
  original item tables for recognized profiles. Unknown capacities stay unknown.
  The native catalog has no 117/118
  headgear family; retaining the server hair for coronets/earrings is provisional,
  not verified native visibility parity. See docs/online-client.md and use the
  explicit headless --check-online-world <private-probe.json> for asset replay.
  Native NPC packed-string count is at wire offset 19 (empty packet 20 bytes),
  not Redux's 18. Preserve unknown fields, ID-based lifecycle, elapsed clip timing,
  and actor-local depth-buffer resets within map painter order. Protocol/asset
  checks and a compiled renderer do not prove interactive visual parity.
- NPC dialogs use native 2031 contact and 2032 pages/replies: count at wire 12,
  strings at 13, three trailing bytes, action 100 finish / 101 reply. Bound pages,
  validate offered links/revisions and GBK input (127 bytes max). Preserve server
  authority. The DialogTask/NpcFace panel is nonmodal and horizontally centered at the top of the viewport;
  size it to content with two choice columns and at most six rows. Preserve excess
  choices using local pages, without a scroll/footer hint. If no choices arrive,
  add See you later as cancel only. World clicks, minimap and wheel zoom work
  outside it. Only focused NPC text input captures typing; Escape closes the panel
  first. Choices go below both description and portrait. Render 14px text at 2x
  resolution with word wrapping. The Windows game uses the GUI subsystem (tools remain console applications). The Conductress native
  open/cancel probe passed without selecting any gameplay choice or changing position.
  Portal action 85 sends packed entrance coordinates, never map ID or portal index.
  Check current plus eight neighboring DMap cells in the network worker between
  completed steps; redraw-based detection can skip a gate during held movement.
  Suppress arrival bounce, rearm after same-map corrections, and pause
  input during destination loading. Do not invent action 114/146 map-ready packets;
  native 114 clears interaction state. Synthetic transfer checks are not native
  portal traversal or interactive parity. Silver/CP shops and warehouse storage/banking now use native transactions; live CP purchase verification remains pending. Silver-shop repair requests are implemented; native repair round-trip verification remains pending.
  See docs/online-client.md; the explicit dialog probe must not run on an occupied account.
- Native registration now handles NEW_ROLE on channel 2101 and registration
  replies on 2100, then performs a fresh authenticated admission. Keep credentials
  transient, preserve rejection/retry, and never submit creation for an existing
  character. Native disposable fixture creation passed for body 2002/profession 40.
  Use only a fresh dedicated creation lab for lab-create-probe; never the main
  fixture or its SQL baseline. See docs/online-client.md and docs/server-lab.md.
- Live local 1017 attributes and 1008 item additions/updates are coalesced in
  sandbox-net; appearance changes prepare on a worker. Preserve native allocation
  tails (Talk: 3 bytes; attributes: 12 bytes), bounds and unknown values. Item-action
  removal and equipment acknowledgements are implemented; status icons and complete progression remain pending.
- World HUD/status/settings use Control.Ani and GUI.ini. Keep the 1024-pixel
  reference column bottom centered, scaling down only when needed; Status stays
  against the viewport's left edge. Share drawing
  and picking transforms and keep scene zoom separate. Do not guess max HP/MP,
  unsupported combat modifiers or allocation layouts. Native 1024 allocation and 1009/1102/1101 item/storage/floor layouts are documented in docs/protocol-packets.md. The owner requested immediate native allocation display and uninterrupted point clicks; project queued deltas separately from confirmed network state. A disposable native server required a fresh admission to observe persisted values. See docs/world-ui.md.
- XP Progress42 is drawn after the HUD frame; do not merge it with HP/MP.
  Its native size is 92x92 at 0,677. Stamina uses Progress46 (8x70 at 42,685)
  and bonus Progress47 (8x35 at 42,679). Attributes 28/9/5 and level changes must
  invalidate the closed-panel HUD cache. LevExp.dat uses seed 1234, a generated
  128-byte key and indexed rotation; use sandbox-data's reader, never item DAT
  decryption or the separate LevelExp.dat. See docs/world-ui.md.
- Keep bag presentation cells separate from the ID-sorted ownership map. Added
  items fill holes. The owner subsequently clarified that removing/equipping an
  item shifts later cells forward by one while preserving their order. Never
  sort/group by type/identity. A drag between bag cells moves or swaps them.
  Ordinary inventory left clicks do not select; service selections
  remain separate. Pickup intents send once after arrival and cancel on stale
  item/map/epoch, new movement, focus loss or modals. Use original pickup.ani.
  Owner-requested drops choose a free tile within the surrounding 3x3 cells,
  including the player's own tile, independently of the cursor. Native 0x4b0c40
  confirms the neighborhood but has a directional preference; do not call the
  requested random policy exact native placement parity. Attribute submissions
  project native immediate Status feedback from a bounded unspent budget;
  received server stats remain separate and reconcile predictions. Do not show
  a wait/relogin notice or block further point clicks. Attribute requests use
  the bounded queue without the item throttle; never retry automatically.
  Floor art uses native 0x493a94's centering on both axes. Pickup must wait for
  displayed arrival as well as worker arrival. Shift-click uses worker action79.
  Shop/warehouse transfers use right-click and cross-panel drag, not invented
  item-action buttons. Use exact promotion names from ProfessionalName.ini in
  requirements. See docs/world-ui.md.
- Footer buttons such as Status, Items, Friends and Guild intentionally have no
  tooltips, per the owner's clarification. Keep gauge/counter and item tooltips.
- Inventory anchors right, Status/equipment left, and independent Dialog60 battle
  power next to Status. Share placement with picking; compose tooltips last and
  full-viewport modals above every panel. Keep equipment's native frame controls
  and animated C3 idle portrait. Render the portrait on the GPU using its own
  actor depth and scissor, with native attached mesh/PTCL effects and elapsed
  simulation time. Cache the fit across frames and reset it on appearance changes;
  never rasterize/recompose the full HUD each animation frame. Portraits draw above
  slot frames/icons; tooltips and modals stay above the portrait. Software portrait rendering is
  limited to explicit headless exports. Original preview motion parity remains
  a separate visual comparison.
  Equipment portraits use the frontal camera, not world facing/pitch. Native
  quality-slot effects are separate: effect.ani FireLight/RedLight/BlueLight/
  RoyalBlueLight map to Super/Elite/Unique/Refined and animate behind icons at
  100ms per frame. Preserve native family filters and slot-7/9 exceptions; cache
  slot patches and advance them on the GPU without full-HUD redraws/uploads.
  Respect registered dyed armor/headgear icon keys, including 1008 color at wire
  40 and warehouse row color byte 23. Do not show default flowers for known gear.
- Focus loss cancels pointer/drag and movement intent, but does not suspend
  redraws or animation time. Inventory retains original Help/Close/currency art;
  no invented Use/Drop/Off-hand buttons. Native right-click uses action 4 and the
  normal slot (consumables parameter 0); dragging chooses an explicit slot.
  Off-hand eligibility follows native professions 11..15, 21..25 and 40..45.
  Native action 6 requires inventory space and off-hand removal before the main
  weapon. Preserve stale-gesture checks and server-owned item state. The 132839
  recording and static evidence are documented in docs/world-ui.md.
- World music uses repository-local MusicRegion.ini and a bounded decode worker,
  sharing the existing output mixer and Music setting. Headless decode checks
  never open audio devices. Icon extraction is build-time; normal client startup
  must not depend on Conquer.exe. Preserve original 16/32 variants and the Windows
  EXE resource. Generated art stays private. See docs/world-ui.md.
- Original HUD 0x436338 draws Progress45, colored gauges, then four Dialog4
  rectangles; that order preserves the authored glass sheen. Use native 74-row
  gauges (36/86 HP widths, 34 MP), and Frame2 whole-health mode when maximum mana
  is zero. Include all nine equipment slots, including the gourd, in vitals;
  battle power deliberately excludes the gourd. Keep current/max hover labels.
  The full-width footer uses straight square outer edges; do not clip or round
  its corners. This supersedes the earlier centered-panel corner treatment.
  Battle power follows 0x4aac39 with bounded native 2064 nobility updates, not
  a constant from a screenshot. See docs/world-ui.md for decoded components and
  incomplete shared-bonus/expiry behavior. Synthetic visual fixtures never
  mutate the live state or send packets.
- Keep HUD controls in their centered reference column, with the right-hand
  native pattern continued across both footer gutters, preserving each row and
  the gold trim. Do not paste the owner's example image or introduce rectangular
  texture-patch seams. Complete the exposed left
  gauge rim with native gold-rim pixels only; do not reflect icons/glass/fills.
  Footer fill and input use the same bottom-band bounds; do not stretch controls
  or allow world movement/wheel picking through the extended opaque footer.
- In-world server map transfers show the owner's December 5 native black screen,
  with centered white italic "Connecting to the server... Please wait..." until
  destination assets/GPU work are ready. Present at least one actual transfer frame;
  do not add a minimum-duration timer or the login loading bar. Initial admission still
  requires its full-bar presentation. Pause movement/input during transfer.
  A movement snapshot can precede its queued World event: never validate its
  destination coordinates against the old map. Same-map bounds checks remain strict.
  Reuse character/audio only when the applied server appearance revision is unchanged;
  reuse only actual resident GPU texture paths. A retained character needs one destination
  render/fence, while a new character still warms every action. Parse shared ANI/scene
  catalogs once per map preparation, with bounded local caches. Native 0x48cc76 creates
  the Exit C3 effect for DMap portal records; wave/flying are decorative effects and
  must not be substituted for portals. See docs/online-client.md for evidence and limits.
- Live loading reserves progress for CPU assets and incremental GPU uploads;
  use the bounded four-image preparation channel, drain it before world entry,
  and close it on cancellation/new sessions. Do not put bulk DDS decoding/upload
  back into the first world draw or use the offline timer as server completion.
  Headless online snapshot checks exercise this same preparation stream.
  Live entry also waits for NPC readiness, offscreen world/action rendering and
  a completed GPU fence, then an actually presented 100% loading-bar frame.
  Prepare movement audio and minimaps on the asset worker; share cached fonts
  across frontend/world/NPC labels instead of rescanning system fonts per name.
  `--check-online-warmup` is an explicit private loopback admin/Test[PM] GUI check;
  it records readiness and five seconds of idle frames without movement/grants.
  It must not run on an occupied account or be described as movement verification.
  NPC descriptions are yellow, choices white, hovered choices red (owner 205800
  recording). Recompute hover after page/scroll changes. Between network steps,
  hold the final finite pose until the worker advances/clears the step; clamp
  motion/attachment frames to the final authored frame, avoiding epsilon wrap.
- The loading screen shows only its original artwork and Loading lettering;
  never add asset names, preparation phases/counts or diagnostic text to it.
  Animate the original lower-center lettering crop independently of progress:
  its four dot states loop over 40 authored frames at 30 Hz, including during
  stalled network/asset progress. Progress/readiness still gates world entry.
- Smooth the visible loading bar toward actual progress (80ms response), never
  beyond readiness; preserve the separate native dot clock and keep details hidden.
  Prefetch loading PNGs outside rendering. Online scene texture misses use the
  prepared asset reader on a bounded worker (64 requests / 4 results), with small
  GPU upload batches and nearby prefetch; do not restore synchronous scene image
  decoding to the online draw loop. Retain one previous committed movement step
  and the 20ms presentation buffer. Carry small polling lateness within 50ms or
  half a clip, reset after larger stalls, and never burst packets to catch up.
  Corrections/transfers clear interpolation history and remain authoritative.
- Keep the offline preview's 3.5-second loading stages and asset-readiness gate
  separate from server responses. Ctrl+F2 repeats it; --offline --scene bypasses it.
  See docs/online-client.md and docs/frontend-preview.md.
  Prepare static artwork with the platform ui-assets script; never run Flash in
  the rewritten client. Catalog contents come from Server.dat, not fixed arrays.
- Match frontend layout to the original movie display lists and cropped owner
  recordings. Preserve natural bitmap sizes and exported sprite registration
  bounds; full-size body silhouettes are clipped by the foreground footer.
  Use the English start.dat login panel and the original Courier description
  typography. See the measured bounds in docs/frontend-preview.md. Inspect
  original/rewrite screenshots before describing a visual change as matching.
- Normal launch first plays loginFlash.swf sprite 11's one-shot 27-frame/30-Hz
  opening, before server/account interaction. Use predecoded local frames; start
  at first successful presentation and require the final frame before unlocking.
  Preserve its native video/timing, separate from thumbnail
  start.dat/rsDragon selection effects. Do not replay on group changes or return
  to login. See docs/frontend-preview.md and --check-login-intro. The direct
  offline scene and explicit diagnostic flows can bypass the opening.
  Start the login background music during the intro and retain the same voice
  into login without restarting; defer interactive page/hover cues until unlock.
  Fill the movie viewport uniformly on the GPU, cropping edges rather than
  pillarboxing or stretching the dragons. Reflow handoff chrome with the same
  header/account art and anchors as the login UI; do not letterbox the prepared
  whole-stage handoff frames or crop away its final header/footer.
- Frontend resizing reflows the reference layout through frontend_layout.rs;
  share its transforms with hit testing and retain foreground aspect ratios.
  Account history stores only explicitly remembered names in the ignored UI
  cache. Never persist passwords or copy a real history into visual fixtures.
  Cursor timing uses the original CUR/ANI frames and jiffy sequence; preserve
  the bounded compatibility case for the supplied ANI's total-length RIFF field.
- Server selection is separate from the working class-card effect: start.dat
  sprite 179 plays frames 1-47, then loops label aa (23-47); hover uses sprite
  84 (34 frames). Startup/group changes restart the thumbnail's sprite 179;
  do not overlay the large rsDragon.swf sprite 51 across the screen.
  Preserve their elapsed 30 Hz timing. Frontend audio uses the original INI
  mappings/volumes and the shared movement output device. Stop frontend music
  and effects on entering the world; headless checks must not open audio devices.
- The owner requested thumbnail-sized dragons on startup/group changes; use the
  authored thumbnail effect rather than shrinking rsDragon.swf. Group1.swf sprite 60 supplies the selected-group
  fire loop (25 frames). Keep class border effects above the name strip.
  Align group fire/hover effects to the normal artwork's painted alpha bounds;
  its 158x58 canvas includes transparent bottom space. Do not use independent
  y-offset guesses or center effects on the full hit rectangle.
  Created local previews retain the selected profession and class-specific
  display equipment/poses/audio; --offline --scene retains character.ini. These are local
  display sets, not server characters or inventory grants. --check-creation
  verifies all four professions across all four body variants without GUI.
- Fit the complete cropped portrait-border loop above the class name; clipping
  alone must not remove its bottom edge. Login bird wings come from start.dat
  sprite 21 (18 frames); three native background paths are reconstructed.
  Super weapons use the original mesh and recorded PTCL layers, authored timing
  and attachment tracks; see docs/weapon-effects.md. Do not label attack flashes
  as continuous Super effects or use a screen-space glow in place of attachments.
- Separate equipment slots from visual hands: main-slot bows attach to the
  anatomical left-hand C3 track for all bodies; other main weapons attach right.
  Off-slot arrows attach right; other off-slot items attach left. Preserve bow
  action family 500 and move its Super effects with the visual attachment.
  --check-creation audits all class/body hand bindings against these native rules.
  The owner's current Trojan display loadout is the level-120 Super sword 420239
  in the right/main hand and club 480239 in the left/off hand, in both the
  creation preview and character.ini. Keep their native Swordeffect120/Stick120
  quality effects from Action3DEffect.ini. The Warrior's 410339 is a blade.
  All class/body preview armor and the direct scene use black native dye textures
  (ArmorColor=2 in character.ini); change the texture's hundreds digit while
  preserving the authored texture family and mesh, not a whole-character tint.
  The world banner's bracketed name and window title use the selected Server.dat
  display name, not a fixed Preservation label or the character name. Cache the
  banner by its formatted content. It shows the native English status fields:
  selected server, worker-owned tile coordinates, matched 1009/27 RTT, measured
  presented FPS and the 1033 server calendar with weekday/time. Use yellow italic
  12px text. Missing ping/clock stays unknown; never substitute the host date.
  The configured private Rust port bridge supplies missing time from its server
  UTC clock as a bounded 1033 account prelude; preserve its receive cipher and
  calendar across game admission. This adapter is not a native MsgServer send
  claim. Reference runs can opt out with NoServerClock / --no-server-clock.
  Native time fields are tm_year (+1900), zero-based month, ignored year-day,
  day/hour/minute/second. Advance from receipt using a monotonic clock, retaining raw
  bytes and server calendar semantics across maps. The session worker alone paces
  bounded ping requests; rendering never writes sockets. See docs/world-ui.md.
  Offline world rendering remains a local preview.
- Frontend errors/notices and Remember/Clear/Exit confirmations are modal panels
  rendered inside the game viewport, never OS message boxes. Match start.dat's
  panel/button art and red Courier text. Gate input/hit testing as well as drawing;
  Enter accepts/acknowledges and Escape cancels/dismisses. Persist history changes
  only after confirmation. Preserve the separate portrait creation confirmation.
- Scene wheel zoom is presentation-only, centered on the player's ground position,
  clamped to 100-250% with 10 percentage points per notch. Invert zoom for movement
  picking; leave HUD/minimap/dialogs unscaled and block wheel changes in modals,
  frontend pages and unfocused windows. See docs/movement.md.
- Escape must never immediately terminate the app: login opens its native
  confirmation, creation follows Back (Confirm -> Details -> Class -> Login),
  and the world opens its separate exit panel. Dismiss an existing modal/history
  dropdown first and ignore key repeat for Escape/Enter. The world panel uses
  Control.Ani Dialog15, Exercise, Button0 and Button7; PublicInfoBG and the
  ExeConfirm training button are different art. Keep the translucent 290x110
  panel, yellow italic message and OfflineTG/OK/Cancel controls inside the game
  viewport, sharing scaling with hit tests. World animation continues; held
  movement, queued jumps and minimap clicks must not leak through the modal.
  OfflineTG only explains its unavailability in the local preview. Only explicit
  OK/Enter accepts exit. See the owner's December 1 222414 recording and
  docs/frontend-preview.md. This does not add server/offline-training support.
- Implement login, server groups/servers, character creation and loading screens
  natively in Rust. Original Flash/SWF movies and ActionScript are research
  references only; do not ship or embed a Flash runtime in the rewritten client.
- Follow docs/5065-audit.md. Production security implementation follows audio/
  environmental work, at stage 14. Keep bounded IO, validation, server authority
  and replaceable transports from the beginning; public deployment follows security.
- Use docs/compatibility-target.md for the frozen 5065 corpus and comparison
  cases. Verify the reference manifest before comparison sessions; do not replace
  the baseline to hide changed content or claim original parity from unit tests.
- Follow docs/server-lab.md for explicit legacy-service experiments. Use prepared
  private copies and the network-none harness; distinguish its emulated account
  replacement and Wine/.NET overrides from original 5065 client interoperability.
- Follow docs/original-client-vm.md for original-client desktop experiments.
  Hyper-V helpers target only the named, checkpointed, disconnected test guest.
  Legacy ActiveX dependency registration is a guest-only experiment, never a
  host setup requirement or part of the rewritten client's runtime.
- Normal Docker interactive login now reads the live CQ account table using the
  explicit --database profile; do not add a separate account file or hardcoded
  test-account map. test1..test5 were created in the existing online runtime with
  matching passwords and no characters. Preserve them on restart. Creation-probe
  containers retain their separately guarded fixture mapping. See docs/server-lab.md.
- For the interactive server test, provision the owner's updated player account
  admin / admin with character Test[PM] and verify PM access in the disposable lab. This supersedes the
  earlier test / test request. Existing server IPC credentials are separate.
- Keep reference-lab work tied to capture goals in docs/reference-session.md.
  The current requested experiment puts server and client in Win8.1Pro32bit.
  Its explicit host-only profile supersedes the disconnected startup profile;
  native world entry/TwinCity are now shown in the owner's recordings; PM access
  still requires a permission check. Those recordings predate the Rust transport;
  its currently verified connection boundary is documented above.
- The owner has tested the English dialogs and reports that they mostly work.
  Do not run further English-dialog UI tests. Current follow-up is native
  GM/PM command recovery. The owner has now authorized moving Test[PM] to Twin
  City and disabling native punishment in the private lab, including persistence
  in its startup helper. Preserve character backups and original executables.
- The PM rescue and punishment setting have been read-back verified. The
  VM desktop Lab Server shortcut is maintained by stage-server-shortcut.ps1 and
  guest-server-desktop.ps1; see docs/server-prison.md. Preserve its same-VM
  routing hook and reapply punishment-off on startup. Do not launch the original
  client unhooked or put the guest's own IP into Server.dat. The owner's separate
  one-time VIP 6 request changes only account 3's VIP field after a row backup;
  guest-native-vip.ps1 is never part of normal server startup. Database VIP alone
  does not establish original-client VIP perks or UI support.
  The official patch 5072 preview introduces in-game VIP, including level 6;
  the lab account service does not read account.VIP. Do not claim the database
  update activates later VIP benefits in 5065 or guess admission-string fields.
  Creature readiness requires NpcServer's connection to MsgServer, verified at
  both endpoints by guest-native-creatures.ps1. An old NpcServer process survived
  after its worker threads closed and caused missing monsters/guards. The repair
  restarts only that disconnected prepared process and preserves SQL/player data.
  Cold startup waits for the game listener; see docs/monster-names.md. Process
  existence, static NPC visibility and zero orphaned spawn links alone are not
  proof of active creatures. Keep this check in the desktop and native bootstrap.
  After the repair the owner confirmed both monsters and guards appeared again;
  do not undo the reviewed names or replace spawn tables to fix this incident.
  The native
  skill/equipment reference is docs/server-catalog.md. Its 72 optional item-grant
  actions are installed in the guest; no equipment was granted by that work.
  Never invent extra `/awarditem` parameters: upgraded grants use native type-501
  actions. Generating the catalog must not mutate the live VM or player state.
- The owner subsequently requested and confirmed level 130 with normal first-life
  Trojan stats and a 5,000,000 CP balance. This was backed up and SQL read-back
  verified: Strength 185, Agility 72, Vitality 110, Spirit 0, free points 30,
  EXP 0, profession 10 and rebirth 0 preserved. See docs/attribute-points.md;
  it saves only each class's final fixed allocation, not level-by-level tables.
  These stats agree with the original AutoAllot.dat and native database. Do not
  repeat the mistaken screenshot reading that native Trojan strength was 72.
  The CP checksum is required. Do not reapply this player-state reset during
  normal startup or validation; it was an explicit owner maintenance request.
- The owner requested English server names/dialog/system messages. Follow
  docs/server-english.md for prepared-copy patches and docs/server-admin.md for
  native commands. Preserve internal sentinel values, quest links, format codes,
  private table backups and the original GBK inputs. Do not change the guest
  system locale as a substitute for translation.
- The owner requested the configured native server as the repo baseline and
  explicitly chose to preserve current character/inventory state. Follow
  server/README.md: use the verified SQL baseline for fresh preparations, import
  only into an empty CQ database, and retain existing player data on restart.
  `--original-db` preserves the historical comparison workflow. Never overwrite
  frozen inputs or copy a changed runtime over them. Player-bearing SQL and
  resource payloads stay ignored locally; do not put them in the public source ZIP.
- Monster names are reviewed against the imported 5721 definitions and spawn
  rectangles. Follow docs/monster-names.md and the canonical ID dictionary under
  tools/localization. Shared models are not identity evidence; later-patch IDs,
  stats, spawns and map populations must not be copied into 5065. Keep ambiguous
  quest-name bindings unchanged until their context is verified. Do not resume
  English-dialog UI tests while applying/verifying these SQL changes.
- Market NPC coordinates and the matching 5065 collision overlay follow
  docs/market-npcs.md. Prefer compatible Redux identity evidence; the older
  ConquerServer dump is 5017. Later 5721 coordinates alone are insufficient.
  Preserve unresolved NPCs. The owner subsequently prepared a new fixture with
  43 item records, five inventory MoonBoxes, three Emeralds, profession 15 and
  4,994,941 CPs. Preserve this newer progress; do not restore the earlier Market
  fixture. A baseline refresh must preserve every captured player field. Promote
  only the final round-trip-verified SQL baseline with its map dependencies;
  never a pending migration preview.
  The owner requested the December 1 live server as the new baseline. Its
  captured Test[PM] state supersedes that November 30 fixture: level 130,
  profession 15, CPs 4,994,918, Strength 189, Agility 75, Vitality 110, Spirit 0,
  free points 23, 36 character item records, five MoonBoxes and two Emeralds;
  account VIP is 6 as database data only. Refresh preserves all 90 tables without
  SQL patches and carries map metadata only after live map/NPC validation.
  Preparation defaults include the baseline manifest hash so an older immutable
  preparation cannot silently seed a new setup. Existing live databases are
  retained; promotion never imports SQL over the working VM.
- Follow docs/reference-hook.md for the Rust original-client routing hook. Keep
  the original Flash login/creation/loading pages active in that reference client;
  never port the 5721 launcher's page bypass or password translation into it.
  This does not change the rewritten game's requirement to run without Flash.
- The owner authorized full rewrite work beyond the upstream skeleton scope.
  Upstream contribution guidance does not require reapproval for requested local work.
- Preserve unrelated edits and existing private/generated material such as .vs/.
  Do not commit, amend or push without an explicit instruction.

## Start and reference locations

1. Read docs/agent-workflow.md, the relevant tools guide and the source.
2. Inspect git status --short before editing.
3. Use repository-local assets/5065 and references/. The original external folders
   were copied and preserved. Do not fall back to a sibling checkout.
4. On a fresh machine import missing references using the platform import script.
   Only the explicit import command accepts external source paths.
5. Keep research assets, server binaries/configuration, captures and raw
   decompilation in ignored assets/, references/ and private-validation/.
   They are local inputs, not public source-package content.

## Platforms and commands

Rust compilation, Cargo, formatting and Clippy run inside containers. Host Rust
is optional. Use the dedicated tools/Dockerfile.rust image, not a 5721 build driver.

Examples below run from the repository root. Each script resolves project paths
from its own location when invoked by an absolute path.

Windows PowerShell:
```powershell
./scripts/windows/verify.ps1 -BuildImage -Action Tests
./scripts/windows/verify.ps1 -Action BuildWindows
./scripts/windows/run.ps1
./scripts/windows/verify.ps1 -Action CheckReferences
```

Linux Bash (Debian/Ubuntu/Fedora/Arch/Bazzite):
```sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh
bash scripts/linux/verify.sh check-references
```

- Entry scripts are in scripts/windows/ and scripts/linux/. Keep PowerShell and
  Bash orchestration thin. Portable logic belongs in tools/client-tools (Rust).
  Tool definitions stay in tools/. Do not add platform scripts there.
- Windows uses Docker by default; Linux prefers Podman if installed, otherwise
  Docker. CONTAINER_ENGINE can explicitly select docker or podman.
- Linux wrappers preserve host ownership and support shared SELinux labels on
  repository-local mounts. Do not disable SELinux or engine sandbox protections.
- See docs/linux.md for runtime libraries, glibc requirements and Bazzite/Distrobox.
  Do not install ordinary dnf packages directly into Bazzite's immutable host.
- WindowsCheck is an MSVC type check. BuildWindows produces a GNU x64 executable.
  Actual UI/rendering is native, not a window forwarded by the build container.
- Use Format / format for Rust formatting. Use -Configuration Release / --release
  when release output is needed. character.ini is compiled in and needs rebuilding.
- Request permitted Docker escalation when blocked. Do not bypass approval with a
  host build or prune unrelated containers, images or caches.

## Code and evidence

- Protocol stage 3 currently prioritizes offline REA on the original client and
  server; see docs/protocol.md. The owner prefers static analysis before further
  automated client sessions. Requested screenshots are read-only observations.
  Keep bootstrap verification separate from full protocol/world-entry claims.
  Native DH mode parity, supplied dh.pem and the 64-byte key path matter; do not
  assume the emulator's fixed prime or impose a generic 56-byte key limit.
  Native field layouts and explicit message contexts are in docs/protocol-packets.md.
  The client sends version 123 in its 28-byte game admission, separately from
  the 28-byte account acknowledgement and account IPC traffic sharing type 1052.
  Type-1006 user-info has a 71-byte fixed wire
  prefix and two packed names; server constructor offsets exclude the four-byte
  wire header. Preserve unknown fields and native byte-string bounds.
  Walk direction is modulo 8; action data can hold packed coordinates. Synthetic
  decoder tests do not establish negotiated stream or live world-entry parity.
  The public tools/protocol/vectors.json fixtures are synthetic OpenSSL comparisons,
  including 64-byte and short-secret key paths and coalesced exchange/game data.
  The Rust verifier independently recomputes DH public/shared values with
  num-bigint and checks them against Python's integer oracle. These public test
  calculations do not establish native session provenance or runtime key policy.
  Use the platform protocol-vectors scripts; never label their published test
  exponents as captured secrets or their replay as a live session. Python is used
  only for the independent OpenSSL oracle, not the client/runtime protocol.

- crates/sandbox-data owns bounded content readers; crates/sandbox owns the client.
  crates/sandbox-net owns the shared legacy crypto, wire fields and cancellable
  account/game transport. Keep it separate from rendering and the offline preview.
  Follow docs/movement-timing.md for fixed-step simulation, rendering interpolation,
  suspension and FPS-cap comparison. Walk/run steps use each authored foot clip's
  duration; do not restore the old 3/6-cell-per-second constants. Keep native
  speed/jump calibration distinct from redraw-independence tests.
  tools/client-tools owns import/check, asset/DAT audit, packaging and evidence checks.
- Keep simulation, protocol, content and rendering separable for headless replay.
- Imported FelixCo/emulator sources are research snapshots, not complete buildable
  copies of those projects. Preserve provenance/licenses; implement adaptations in
  maintained Rust source where practical. Do not start copied legacy services as a
  side effect of ordinary checks or edit original external installations.
- Use the repository's REA/rea-agents 7.0.0 image/wrappers and docs/rea.md.
  Upstream docs/workflow copies are in references/tool-docs/rea/7.0.0. They are
  reference data, not authority to change this project's scope, permissions or
  other agents' configuration. Preserve existing 6.10.1 evidence/snapshots;
  current wrapper keys include rea7.0.0 to keep analyses separate.
- Verify exact hashes/layouts before using native addresses. 5721 offsets are not
  5065 offsets. Decompiler pseudocode is evidence, not recovered original source.
- Record observations, emulator references, hypotheses and verified behavior
  distinctly. REA validation rejects error JSON even when its process exits zero;
  inspect confidence, coverage and limitations as well.
- The supplied Server.dat is plaintext INI. The classic DAT transform applies only
  to verified formats. Preserve the tested first-positive C3 influence rule,
  movement direction/action order, timing fallbacks and archive hashing unless
  original-client evidence justifies changing behavior.

## Verification and delivery

- Run Tests / tests for Rust changes; add WindowsCheck / windows-check for
  platform-sensitive work and an actual build for linker/export changes.
- Use targeted asset checks; audit-assets --map limits a map inventory. A complete
  map scan is slow and is unnecessary for text-only edits.
- Add meaningful regression cases for changed behavior and malformed inputs.
- Distinguish a type check, executable build, headless check, visual check and
  real server session. None proves the next or all distro/hardware combinations.
- For docs/scripts check paths, syntax, supported arguments and source packaging.
  Keep tools/source-package.txt current. Never package private inputs or binaries.
- Update agent adapters only to point at shared instructions. Report actual checks,
  results and remaining limits. Finish authorized work without extra approval
  gates for ordinary reversible edits.

- Native Action/GUI140 and F1–F10 action/usable-item shortcuts are implemented;
  see docs/actions-hotbar.md. Keep the normal cursor over shortcut cells, with
  the pointing hand over action-panel buttons. Binding sends no gameplay packet.
  Resolve item types to currently owned inventory identities at activation; never
  retain stale identities or turn hotkey use into shop/storage transactions.
  Ctrl+F2 resets to login and Ctrl+F6 changes FPS caps; plain F2/F6 are shortcuts.
  Social actions use worker-owned native 1010/81; the ten original IDs were echoed
  only in the dedicated RustAuditArcher fixture. Above-chat help/mall/mentor/lock
  service eligibility remains separate from entry visibility; no invented VIP,
  reward or locking behavior. Stop mouse-driven GUI checks if the owner is using
  the pointer; use headless exports until the desktop is free.
- Cool, Lie and Sit play once and retain their final pose. Original Super
  armor burst layers use root attachment, a delayed one-cycle clock, authored
  blend/alpha/texture keys. Unused zero vertex-color fields are not alpha. Keep them separate from weapon loops
  and include their textures in background online preparation. The native effect
  names are counterintuitive: Trojan warrior-s, Warrior fighter-s; see
  docs/weapon-effects.md. Online subtype-81 action data packs motion in low 16 bits,
  profession in byte 2 and full-set variant in byte 3. Preserve raw echoes; packed
  acknowledgements must not restart the pose. Only native effect grants trigger
  online Cool bursts; absent grants (including the server's 3s cooldown) stay silent.
  Preload both variants, including Trojan warrior/firephoenix and warrior-s.
  Never require bottle/garment to predict a server full-set grant.
- GUI152 shops use native Button203/204 arrows and Repair/Help/footer Close art.
  Only silver shops expose repair mode. Right-click cancels repair without an item
  transaction; server ownership, proximity, cost and durability remain authoritative.
  Four native above-chat entry icons are visible per owner request; this does not
  establish native notification conditions. Mall now opens global CP catalog 2888
  with Dialog58 and native buy requests; only that ID bypasses NPC proximity.
  Prices use ItemType field 36, balances/prices share comma grouping. Mentor Reward
  and Item Lock services remain unavailable. Do not claim a live Mall purchase
  from a headless dispatch check. Equipment portraits draw above slot/quality art;
  tooltips and modals remain above them.
- Super gem attack/defense visuals are researched in docs/gem-effects.md. Native
  Fury is fastflash, not Redux's lounder1. Native selection uses occupied sockets
  and caller-specific chance gates; Tortoise recovery is defensive, with a
  separate blessed-gear Aegis override. Server sends 1015/10 role effects. Combat
  now has a bounded receiver/presentation path; live proc timing and visual parity
  remain pending. Never fake proc timing
  locally or copy emulator probabilities. Keep the verified native rules separate
  from the existing Cool burst and continuous weapon effects.
- Inventory/shop/storage item hover keeps the normal cursor. Left-click lifts an
  item; the next left-click drops it, with held dragging also supported. Right-click
  or Escape cancels a carried item. Validate identity/raw data before dropping.
  Shop inventory right-click uses/equips; selling requires dropping into a silver
  shop. Warehouse right-click still stores/withdraws. Silver-shop bag tooltips add
  yellow Sell at with comma grouping, using native durability-adjusted price /3.
- Shortcut geometry comes from GUI130-1021: native reference origin (90,725),
  41-pixel column spacing. Share bounds with held/click dragging, and retain mouse
  capture for the entire drag. Action icons keep native +3/+5 offsets; item counts
  use 12px text at top left with a black shadow. Full known HP/MP targets silently
  suppress recovery use, including inventory, keyboard and right-click shortcuts;
  do not show a notice or start a new effect. Unknown capacities stay unknown.
  Valid consumable shortcut attempts use ItemUse's nine 50ms frames, once, using
  native 0x437c46 registration (column+1)*41-101 and HUD top+30. Keep padded frames;
  do not center the padded DDS canvas. Upload once and animate separately on GPU,
  without recomposing/uploading the HUD every animation frame. No local HP gains
  or consumption prediction. See docs/actions-hotbar.md.
- Mall/shop offer tooltips share the colored item detail layout and icon, with
  original ItemType amount/sockets/plus metadata and a yellow currency price.
  Offer display records must never enter inventory or network state.
- CP offers open native GUI290 quantity and cost-confirmation stages, using
  VipInfoBG/VipInfo1/VipInfo2, VipNO02/05/10/Max and ExeConfirm/Cancel.
  Quantity is limited by current CPs and 40-slot bag capacity, rechecked on confirm.
  Native 1009 buy count is u32 at wire20 (0x4bbf7d); send one bounded request,
  never a burst of purchases. Item transactions use the bounded command queue;
  do not restore the arbitrary shared 500ms item-request rejection timer.
