# Instructions for coding agents

These rules apply throughout this repository. Claude, Gemini and Cursor entry
files import or point here; maintain shared instructions in this file.

## Project and scope

- Build a Rust rewrite matching the supplied Conquer Online 5065 behavior and
  appearance. Windows 11 x64 is primary; Linux targets are Debian, Ubuntu,
  Fedora, Arch and Bazzite. Keep wgpu/winit and prefer Rust for new logic/tools.
- The current client is an offline sandbox. Do not describe planned networking,
  gameplay, security or complete visual parity as implemented.
- Default startup is the native offline login/creation preview described in
  docs/frontend-preview.md. Keep its 3.5-second loading stages and asset-readiness
  gate separate from future server responses. F2 repeats it; --scene bypasses it.
  Prepare static artwork with the platform ui-assets script; never run Flash in
  the rewritten client. Catalog contents come from Server.dat, not fixed arrays.
- Match frontend layout to the original movie display lists and cropped owner
  recordings. Preserve natural bitmap sizes and exported sprite registration
  bounds; full-size body silhouettes are clipped by the foreground footer.
  Use the English start.dat login panel and the original Courier description
  typography. See the measured bounds in docs/frontend-preview.md. Inspect
  original/rewrite screenshots before describing a visual change as matching.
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
  display equipment/poses/audio; --scene retains character.ini. These are local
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
  banner by server selection; this remains a local preview, not a live connection.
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
- For the interactive server test, provision the owner's updated player account
  admin / admin with character Test[PM] and verify PM access in the disposable lab. This supersedes the
  earlier test / test request. Existing server IPC credentials are separate.
- Keep reference-lab work tied to capture goals in docs/reference-session.md.
  The current requested experiment puts server and client in Win8.1Pro32bit.
  Its explicit host-only profile supersedes the disconnected startup profile;
  native world entry/TwinCity are now shown in the owner's recordings; PM access
  still requires a permission check. Rust networking remains unimplemented.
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
  Walk direction is modulo 8; action data can hold packed coordinates. Synthetic
  decoder tests do not establish negotiated stream or live world-entry parity.

- crates/sandbox-data owns bounded content readers; crates/sandbox owns the client.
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
