# Native login, creation and loading UI reference

The rewritten client must implement these screens **natively in Rust**, without
shipping or embedding Adobe Flash, an SWF player or an ActionScript runtime.
The original Flash movies are research inputs for visual assets, layout,
interaction, timing and state transitions. Inspection tools are development-only.

## Identified movies and configuration

| Input under assets/5065 | Identity and role |
| --- | --- |
| data/main/start.dat | Compressed SWF (CWS), Flash 6, 1024×768 stage, 30 fps, four root frames; login and server selection |
| data/main/role.dat | Compressed SWF (CWS), Flash 6, 1024×768 stage, 30 fps, six root frames; profession/body/name/creation flow |
| data/main/flash/ | 125 loose SWFs: backgrounds, logo, group/server artwork, character previews and transitions |
| Server.dat | Plaintext INI: 11 ordered groups and 84 declared servers in this frozen corpus |
| ini/flashLogin.ini | Login placement, music, UI sound triggers, tooltips and link configuration |
| ini/selectCharacter.ini | Creation placement, class descriptions, gender/class/body labels and sound triggers |
| ini/GameSetUp.ini | Persisted screen, group and server selections |

The frozen start.dat SHA-256 is
`270a504f965045e02fa9551d1b110c659c2cc553c55df575039d7693cfe89e1a`.
The frozen role.dat SHA-256 is
`0a5b0f30bac0b1e3ff5d68b22f4512354df103dc63aa497c6cb9b403ece9dd6b`.
They are compressed Flash containers, **not classic encrypted DAT tables**.
Do not run the itemtype/Monster XOR codec on them.

The supplied group sizes are **3, 8, 8, 12, 8, 8, 8, 8, 8, 6, 7**. Their group
movie references are Group11.swf, then Group1.swf through Group10.swf. Preserve
declared ordering and authored artwork; do not derive the order by sorting filenames.

The metadata stage size is not a guarantee that every original display mode uses
that physical viewport. Both movies contain alternate scaling/position branches;
native original-client captures must establish their effective layouts and DPI behavior.

## Login and hierarchical server selection

### Live Windows 8.1 observation

The original client reached login in Win8.1Pro32bit after guest-only registration
of its bundled ActiveX dependencies. The enhanced-session window capture at
private-validation/hyper-v/win81/vm-enhanced-window-7ba443e42da547ddb5751664f97aa626.png
shows version 5065, parchment background, gold dragon borders, group buttons on
the left, a three-column/four-row server-card grid on the right and account/
password controls along the bottom. Elements is selected; its first card reads
Lab5065, followed by Light and Fire, with unused card slots blank. This verifies
that the running native host reads our renamed server entry from Server.dat.
It does not verify every group, pagination, credentials or protocol behavior.

The owner dismissed an audio-driver warning during splash/startup. Enhanced
session device redirection differs from the basic console. Hyper-V WMI captures
showed a black/locked basic console while the enhanced session displayed login;
capture that session explicitly using [the desktop guide](original-client-vm.md).
That earlier capture's desktop taskbar overlaps the bottom of the game. The
subsequent [owner recordings](#owner-recordings) show the complete login/creation
stage inside VM Connection chrome and establish the runtime flow described below.
They do not establish pixel parity across display modes or exact event timings.

### Static movie and bridge evidence

The reference is substantially more than account/password fields:

- Group/region choices and the servers within the selected group, with separate
  artwork, hover/selected states, hints, availability state and pagination controls.
  The inspected group selector defines 16 reusable slots; the server selector
  defines 12. Current content counts are not hardcoded capacity limits for a new catalog.
- Dragon-framed account and password fields; remembered-account popup, remember
  and clear actions, password masking, Caps Lock feedback, focus/selection and
  Enter/Escape handling. The bridge accepts ten remembered-account slots.
- Enter and Exit buttons, Sign Up, DragonBall Purchase, Help, error/confirmation
  panels, music, hover/click sounds and animated scene elements.
- Persistence of selected group/server and remembered-account behavior.

Server.dat remains the content authority. In the inspected non-demo path, the
native host supplies the movie with REGION and SERVER messages derived from that
catalog. The demo branch contains direct INI-data initialization; it must not be
mistaken for the complete production bridge. REGION/SERVER data include ordered
names, pictures, hints and server state. Native Rust can consume the catalog
directly and maintain the equivalent typed UI state.

Observed host messages also include PATH, LOGINUSER, LOGINPASS, ACCOUNT0–ACCOUNT9,
CURWORLD, CURSERVER, focus/selection notifications, ERROR, PROGRESS and RETURNLOGIN.
Observed outgoing commands include CMD_SELECTGROUP, CMD_SELECTSERVER,
CMD_SAVEWORLD, CMD_SAVESERVER, CMD_ENTERGAME, remember/clear-account actions and
CMD_GETURL. These names identify interface responsibilities; they are not network
packet IDs and do not establish wire layouts.

The original Sign Up action opens an external registration URL through the host;
it is separate from in-game character creation. No external registration,
payment or help link was opened during inspection.

## Character creation

role.dat and selectCharacter.ini identify eight gender/profession previews:
male/female Taoist, Trojan, Archer and Warrior. The descriptions discuss Water/Fire
Taoist promotion later; those are not eight additional starting profession buttons.

The movie defines profession selection with animated previews and descriptions,
Next/Back actions, large/small body selection, a character-name field, a Create
action and a confirmation panel displaying the chosen character details. It also
has error and exit dialogs and different sounds for the relevant interactions.
The Create action checks that a name and body selection are present before
opening confirmation. Confirmation includes an additional safeguard when the
character name equals the account name; reproduce its observed behavior only
after checking the dialog wording and native-host validation.

The submission bridge sends nickname, body selection and vocation through
CMD_NICK, CMD_BODYSIZE, CMD_VOCATION and CMD_ENTERGAME. The Flash indices are
converted before submission. Do not infer the final server profession/body codes
from those UI indices alone; trace the original host and validate packet captures.
CMD_DRIVERBACK returns toward login; CREATEFAIL/ERROR return failure information.

## Loading and world entry

Loading is a first-class UI state, not an omitted interval after the Login/Create
button. The exported login loading component visibly contains a dragon-framed
bar and “Loading…” text. It also masks credential interaction during loading and
uses a separate exit-confirmation path. Errors reset the loading movie and expose
the login error presentation.

In start.dat, the native-host PROGRESS messages with values "1" and "80" advance
the loading timeline. The inspected component emits CMD_ENTERGAME at frame 17,
CMD_GAMESTART with argument 100 at frame 36, and CMD_CLOSE at frame 99. These are
observed animation/host synchronization points, **not proof of a linear percentage
calculation or permission to enter the world before initialization succeeds**.

role.dat also receives PROGRESS/CREATEFAIL and contains a loading component with
isLoading state and 292 authored frames. Its exported script calls getProgress,
but a matching function definition was not found in the exported role scripts.
The exact creation-to-world progress mapping remains a native-host/runtime
investigation; do not invent that mapping from the login movie's implementation.

The Rust state model should explicitly represent server selection/credentials,
authentication/connection, creation where required, creation submission, world
loading, ready-to-enter-world, errors and return-to-login. Actual server replies
and content readiness must control transitions. Preserve original animation/sound
ordering using elapsed time and the authored 30 fps reference; do not advance
30 Hz timeline steps once per arbitrary monitor redraw.

The recorded successful creation returns to login with “Your character is ready.
Please re-login to play.” The player dismisses that message, logs in again and
passes through loading into the world. Model creation success and the required
re-login explicitly; do not automatically connect creation completion directly
to world entry for this reference behavior.

## Owner recordings

The two owner-provided MP4s were copied into references/conquer/recordings/ and
SHA-256 compared with their originals. Source recordings and derived frames stay
private and excluded from source packaging; the external originals were preserved.
recordings.json beside the copies records their original paths and identities.

| Recording basename | Duration | Encoded dimensions/rate | SHA-256 |
| --- | --- | --- | --- |
| Recording 2026-11-30 023108.mp4 | 182.97 s | 1028×846, 30 fps | bab063ddbef16139ccaef226bbe5fa47a22872feca54ce5c10511bda7d405eb8 |
| Recording 2026-11-30 041437.mp4 | 274.47 s | 1026×876, 30 fps | 2e6cc6a2b0b89762277d534548f856339a09809bdd51134884c32c49300c39d7 |

Both have AAC stereo, 48 kHz audio streams. This review inspected visual samples
and full-size key frames; it did not audit the audio cues. The dimensions include
VM Connection/window chrome and must not replace the authored 1024×768 stage.

The first recording demonstrates group changes repopulating the server-card grid,
different group/server artwork, highlighted/hovered buttons/cards, blank unused
slots, account-history interaction, masked password entry, exit confirmation and
login error dialogs. Treat group/server choices as catalog content, not a fixed
menu baked into the Rust UI. The Sign Up link and character creation are separate
paths; this recording does not establish successful external account registration.

The second recording provides this approximate sequence (five-second samples;
times include operator navigation/waiting and are not animation-duration targets):

| Time in second recording | Observed behavior |
| --- | --- |
| 00:00–00:25 | Eight profession/gender cards with animated, highlighted previews; Back returns toward login. |
| 00:25–01:05 | Login/server-group interaction, then another transition into profession selection. |
| 01:05–02:20 | Repeated Next/Back navigation between profession and body/name pages. Male/female/class changes alter the silhouettes and description. Both Big/Small silhouettes remain visible; the active one is darker, with a corresponding button state. |
| About 02:20 | Creation confirmation shows portrait, name Test, Small body and Male Trojan, with OK/Cancel over a dimmed page. |
| About 02:25–02:40 | Dragon-framed loading bar with moving light, then the character-ready/re-login message on the login page, followed by another loading interval after login. |
| About 02:45 onward | Original world/HUD, first-login Apply for a Merchant dialog, movement and NPC interactions in the starting area. |
| About 04:00–04:34 | Later arrival in visibly labelled TwinCity, NPCs including Storekeeper/GuildChief, options and shop/inventory windows. |

Card order is Male Taoist, Female Taoist, Male Trojan, Female Trojan, Male Archer,
Female Archer, Male Warrior, Female Warrior. Body selection is a separate page
with class description at upper right, character name beneath, Big/Small buttons,
Back at bottom left and Create the character at bottom right. The UI uses the
shared parchment background, gold dragon framing and distinct normal/active
button colors. Preserve authored imagery and the animated transitions rather
than replacing this flow with a single form.

The creation success frame is private-validation/video/creation-041437/frame-0032.jpg;
the confirmation is frame-0029.jpg, and frame-0052.jpg visibly labels TwinCity.
Character Test is on account admin; this is not evidence that Test has GM access.
Some server-provided world/dialog text is visibly garbled. Record that as a
localization/encoding compatibility issue, not intended text for the Rust rewrite.
Exact wire fields, map IDs, sound timing, animation durations and unexercised
validation errors still need separate evidence.

Use the repository's FFmpeg image and thin platform wrappers to reproduce the
sampled visual index. They accept copied repository-local MP4s and require a new
private-validation output directory; inputs are mounted read-only, extraction
runs without network and output is capped at 240 samples:

```powershell
./scripts/windows/reference-video.ps1 -BuildImage -InputPath 'references/conquer/recordings/Recording 2026-11-30 041437.mp4' -OutputDirectory private-validation/video/creation-new
```

```sh
bash scripts/linux/reference-video.sh 'references/conquer/recordings/Recording 2026-11-30 041437.mp4' private-validation/video/creation-new --build-image
```

Current sample sets are private-validation/video/login-023108/ and
private-validation/video/creation-041437/. Each has metadata.json, frame-NNNN.jpg
and numbered contact sheets in reading order. Five-second samples help locate
events; use the original clip for motion/precise timing comparisons. These frames
are development references, not game assets to ship.

## Repeatable inspection

[JPEXS 26.6.0](https://github.com/jindrapetrik/jpexs-decompiler/releases/tag/version26.6.0)
is cached inside references/tool-downloads and used only by tools/flash/Dockerfile.
Its ZIP SHA-256 was verified against the official release's published digest:
`91ca988d223ba111e0c73b70b2c4929e1d042083cae9c5be13bf605c5f5c2615`.
The scripts follow the [official CLI](https://github.com/jindrapetrik/jpexs-decompiler/wiki/Commandline-arguments).

Windows:

```powershell
./scripts/windows/flash.ps1 -Action Image
./scripts/windows/flash.ps1 -MoviePath assets/5065/data/main/start.dat -Sprites '181,261,373,395' -Frames '1,2,5,15,17,30,36,99'
./scripts/windows/flash.ps1 -MoviePath assets/5065/data/main/role.dat -Sprites '50,150,351,398' -Frames '1,2,5,6,15,26,30,41'
```

Linux:

```sh
bash scripts/linux/flash.sh image
bash scripts/linux/flash.sh inspect --movie assets/5065/data/main/start.dat --sprites 181,261,373,395 --frames 1,2,5,15,17,30,36,99
bash scripts/linux/flash.sh inspect --movie assets/5065/data/main/role.dat --sprites 50,150,351,398 --frames 1,2,5,6,15,26,30,41
```

Each inspection creates a new private output directory, preserving earlier runs.
It exports ActionScript, images/text, root frames, button states, XML metadata and
optional component frames. Sprite IDs above identify these exact hashed movies,
not a cross-version API. Original inputs are mounted read-only; container network
access is disabled, and exported ActionScript is **not executed**.

The tool entry script uses a temporary .swf-named copy for XML export because the
installed CLI returned nonzero for a .dat name. Component export uses explicit
sprite frame prefixes to avoid a null-prefix exception in JPEXS 26.6.0's all:
selection path. The tool binary was not patched.

## Evidence coverage and limits

Completed Windows-wrapper inspections are stored locally at:

- private-validation/flash/start-270a504f9650-9e0f4552/
- private-validation/flash/role-0a5b0f30bac0-82af0b80/

The login export contains 137 embedded images and 115 script exports; the role
export contains 98 embedded images and 127 script exports. XML stage metadata and
account/body/confirmation/loading component PNGs were inspected. These counts
describe embedded resources/exports, not the number of complete UI screens.

Static root frames are mostly empty because initialization, placement, visibility
and nested movie loading depend on host calls and ActionScript. Component PNGs
may show uninitialized or simultaneously visible tooltips and fallback fonts;
they are reference assets, not screenshots proving original layout or behavior.
The owner recordings add live composition and transition/creation/re-login/world
evidence. Exact text metrics, focus/IME, audio cues and loading timings still
need targeted comparisons. A subsequent [native frontend preview](frontend-preview.md)
implements the local screen sequence. Its revised layout uses these recordings
and original bitmap/component resources, with partial native animation timing;
it is not evidence of full original UI or server-integration parity.

Further static selection research distinguishes start.dat sprite 180's hover
child 84 (34 frames) from its selected child 179 (47 frames). The latter loops
from label aa at frame 23 after its opening. Selecting a server also triggers
the account panel's flash1/flash2 hooks; these must not be confused with the
class-card selection effect. Group changes invoke rsDragon.swf item sprite 51
(28 frames, root alpha 80%). The native preview plays the exported thumbnail
timeline at 30 Hz. Account-panel flash1/flash2 host wiring still
needs separate verification; it is not supplied by reusing role.dat's animation.
Frontend music and interaction cues are read from flashLogin.ini and
selectCharacter.ini, with 14 unique MP3 clips decoded from sound/. Audible
parity remains a listening comparison, separate from successful decode checks.
The owner subsequently requested that startup/group-change dragons stay in
the selected server thumbnail. The preview now restarts the thumbnail's own
sprite 179 and omits the large rsDragon.swf overlay. The selected group's animated fire comes from Group1.swf sprite 60,
a separate 25-frame loop, not the static start.dat bitmap previously substituted.

The original client's earlier Wine launch reported a Direct3D initialization
error. The subsequent native VM setup and corrected account-only routing hook
reached character creation and TwinCity, as shown in the recordings. Preserve
the distinction between Wine startup results and native session evidence in
[the compatibility matrix](compatibility-target.md).
