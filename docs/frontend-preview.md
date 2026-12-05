# Native login and creation preview

## Opening dragon sequence

The owner's `Screen Recording 2026-12-04 192939.mp4` is imported under
references/recordings/. It shows a distinct opening before the login controls:
two gold dragons join, followed by the header/account-panel handoff.
Original loginFlash.swf (SHA-256
558f1f2ebb523f05676a1cbc5fe2e6c601e67b45622e855859f34b942d78c577),
sprite 11, runs **27 frames at 30 Hz**. Frames 1–24 display video stream 1;
frames 25–27 replace it with the native bitmap/mask matrices. The sprite's
frame-1 mask consumes clicks, and frame 27 stops the sprite and calls
`_root.play()` to release the parent login timeline. The original root also has
an 8.5-second load-failure fallback; that is not the normal animation duration.
This local presentation has no server transaction to emulate.

The platform ui-assets scripts extract the original FLV offline with JPEXS and
decode PNGs with FFmpeg. Rust `prepare-ui-assets --finish-intro` combines the
first 24 movie frames and the last three native bitmap/mask poses into bounded
1024x768 `login-intro/1.png` through `27.png`, preserving source provenance.
Native subpixel placements are rounded to pixels. Prepared handoff frames retain
the authored bitmap labels as reference material; responsive playback instead
uses the same English header/account artwork and anchors as the interactive UI.
No Flash runtime, video
decoder, ActionScript execution or shell process is needed by the game.

Normal startup predecodes all 27 frames before the game window starts displaying
them. Windows startup explicitly restores the window and requests focus once
after initialization; the PowerShell launcher requests a normal window state.
Later user minimization is left alone. Windows foreground activation policy can
still decline the focus request. The playback clock starts at the first
successfully presented frame, advances with elapsed time and holds the last
frame until it has been presented.
After the authored 900 ms it releases controls. Clicks, keyboard/IME insertion,
Tab, Enter and login/group/server actions cannot pass through the opening.
Login background music begins during the opening and continues into login
without restarting. Interactive page/hover cues wait until the opening ends;
the extracted movie itself contains no authored audio stream. The movie fills
the viewport with uniform GPU scaling, preserving dragon proportions and
cropping outer edges as needed instead of adding black
side bars. The last three handoff poses reflow between the viewport center and
the UI edges; horizontal strips expand while the dragon/account artwork keeps
its existing proportions. The last pose lands on the normal responsive login
layout. Native-sized video frames are uploaded once per authored frame; the
runtime does not resize large movie bitmaps on the CPU for each frame.

Play once per normal process launch in both online and offline modes. Returning
to login or changing groups does not replay it. `--offline --scene` and explicit
diagnostic/ordinary frontend screenshot flows bypass it; they do not establish
interactive intro presentation. The dedicated check exports every frame and a
wide/ultrawide/tall/small-window samples without sockets/audio/GPU:

```powershell
./scripts/windows/run.ps1 -CheckLoginIntro private-validation/dragon-intro/new-check
```

```sh
bash scripts/linux/run.sh --check-login-intro private-validation/dragon-intro/new-check
```

`checks.json` records input blocking, final-frame presentation and release to
login. Timing/input tests cover both launch modes and delayed first/final
presentation. Original recording frames and exported rewrite frames were
inspected; live desktop playback remains a separate check.

December 5 validation passed 254 workspace tests, Clippy, Windows/MSVC/Linux
build checks and the dedicated 27-frame intro export with wide-window/input-gate
checks. Prepared frames are sealed into the UI manifest; frozen inputs and server
state are unchanged.
The resize follow-up also exported movie/handoff/end samples at wide,
ultrawide, tall and small sizes; wide movie and wide/tall final chrome were
visually inspected. The runtime GPU path and headless export share the same
uniform-fill rectangle calculation.

## Preview flow

Use `--offline` to open this preview; normal startup is [online](online-client.md).
This is an offline preview for testing the
screens together; it does not authenticate, create server characters, or change
the native server/database. Do not enter a real password. Any nonempty preview
account and password work; the password is masked and cleared on login.
Normal online and offline launches first play the original one-shot dragon
opening; server selection and text input become available after it finishes.

1. Select a group and server, enter preview credentials and click Login.
2. Loading lasts 3.5 seconds, then opens character selection.
3. Choose profession and gender, continue, choose body size and name, then
   confirm creation.
4. Loading lasts at least another 3.5 seconds, waiting longer if character assets
   are still loading, then opens the existing Twin City scene.

The chosen name, body and profession carry into the scene. Each profession uses
matching preview armor/weapons: Trojan level-120 Super sword (420239) in
the right hand and club (480239) in the left, Warrior blade/shield, Archer
bow and Taoist backsword/robe. These are local display sets in the same level
range as the existing scene profile, not newborn server inventory or grants.
Movement poses/timing and audio are reloaded for the selected equipment. Armor
for every class/body uses the original black dye textures (ArmorColor=2
in character.ini), including direct scene startup. Meshes and weapon effects
retain their original colors.
The world window title shows the selected profession. Direct --offline --scene startup retains
the compiled character.ini equipment profile. Character choices
are not saved. Explicitly remembered account names persist locally; passwords
are never written. Ctrl+F2 in the world returns to login to repeat the flow. Use Tab
to switch login fields and Enter to continue. Escape asks for exit confirmation
at login, follows Back during creation, and opens the in-game exit panel in the
world. An existing modal or account dropdown is dismissed first. Held Escape
does not repeatedly toggle dialogs or confirm exit.

The bracketed name at the top of the world and in its window title comes from
the selected Server.dat server's display name. Returning to login and choosing
another server updates both labels on the next world entry. Banner rasterization
is cached by server name. This displays the local selection, not a live connection.

Groups, server order, names, endpoints and artwork paths are parsed dynamically
from assets/5065/Server.dat. Larger catalogs paginate; empty groups are retained.
Selecting a server does not initiate a connection in this preview.

The account field is an editable combo box with up to ten remembered names.
The arrow opens its list; Up/Down navigate and Enter chooses an entry. The round
Remember button asks for confirmation before saving the current name; Clear
asks before forgetting that name and emptying the credential fields. Names live
in ignored assets/ui/5065/account-history.json. Cancel preserves the fields and
history. Exit also asks for confirmation. Escape cancels/dismisses an open
dialog or closes a list before navigating away. Sign Up, DB Purchase and
Help have original button states and tooltips; registration/purchase show local
preview notices, while Help describes the controls. No historical website opens.

Login and creation errors use a modal panel drawn by the game renderer inside
the game viewport. No OS message-box window is created. The original start.dat
dialog background and OK/Cancel button states accompany a dimmed page and red
14-pixel Courier text. Native panel registration is (360.5,257.35,297,194),
recentered by the same layout transform as its hit targets. Remember uses the
original public/shared-computer warning and two-button layout; errors use one
centered OK button. Text is wrapped and clipped inside its authored field.

Mouse, text/IME, account-list navigation and form actions behind a dialog are
blocked. Enter acknowledges an error or accepts a confirmation; Escape dismisses
an error or cancels a confirmation. The underlying form and entered values stay
available after dismissal. The independent portrait-based character-creation
confirmation keeps its existing layout. Dialog show/hide and button sounds use
the original INI cues. Full Flash dialog entrance/exit animation remains a
separate parity task.

The UI reflows for wide and tall windows. Foreground cards, buttons, text and
cursor images retain their proportions; backgrounds and empty bar spans expand.
Rendering and mouse hit testing use the same logical layout. The cursor reader
loads the original CUR/ANI files, including palette/AND masks, hotspots, ANI
sequence and jiffy timing. The original ANI's legacy total-length RIFF field is
accepted with bounded chunk validation. Text fields use the native text cursor.

Hover cards replace their underlying image, so the original black name is not
left behind. Hover-in/out bitmap sequences, neighboring-card spring motion,
selection-border and dragon-scroll timelines run from elapsed 30 Hz time.
Server selection uses start.dat sprite 179: its 47-frame opening settles into
the authored frame-23-to-47 loop. Hover uses the separate 34-frame sprite 84;
launch and group changes restart that thumbnail sequence. These are separate from
the working character-selection effects in role.dat. All run at elapsed 30 Hz,
independent of monitor FPS. Tooltips remain above controls.
The full-stage rsDragon.swf server-selection overlay is not rendered. The owner
requested thumbnail-sized selection dragons, so the first selection after the
opening and later group changes use the thumbnail's own authored effect.
This is separate from the loginFlash.swf opening described above. Selected
groups use Group1.swf's 25-frame fire background under their own label. The
group fire and hover glow align to the normal card's painted alpha bounds,
excluding the transparent space at the bottom of the 158x58 stage. Effect
registration margins are fitted to that same frame; hit testing retains the
authored control rectangle. No independent downward fire offset is applied.
The
character selection border and click effect are clipped to the portrait, above the name strip.
The 13-frame border's transparent registration margins are removed as one
shared crop, then its complete path is fitted to the portrait; the bottom edge
is retained rather than cropped off. Login uses the original 18-frame bird wing
cycle with three staggered left-to-right background flights. Flight paths are
reconstructed native presentation, not an exact replay of the 602-frame Flash
display list. Panels/controls cover the birds, following background layering.
The loader uses cropped original sprite-150 timeline compositions,
including its frame, ends, background and lettering. Five horizontal slices
keep the dragon ends and central lettering proportional in wide windows.

Frontend music and UI sounds are decoded from the original sound/ assets.
flashLogin.ini and selectCharacter.ini supply the cue names and volumes:
server/group hover and selection, class/body selection, buttons, account lists,
typing, dialogs and page transitions. Music loops at the configured 40% volume;
effects use the configured sound volume. The frontend shares the movement audio
device, limits concurrent effects, and stops its music/effects on entering the
world. Returning with Ctrl+F2 restarts frontend music. No audio device leaves the
preview usable with a diagnostic. Headless checks decode clips without opening
an output device; audible timing still needs listening on the host.

## Prepare artwork and run

The client uses Rust input/layout and wgpu rendering, with original bitmap
resources and native animation timing. It never embeds Flash or executes ActionScript. The development-only
exporter uses the pinned FFDec image for original button states and selected timeline frames, alongside
the Rust bitmap extractor. Outputs and their provenance manifest live in the
ignored assets/ui/5065 directory; frozen assets/5065 remains read-only.

Windows, from the repository root with Docker Desktop running:

```powershell
./scripts/windows/flash.ps1 -Action Image
docker build -f tools/video/Dockerfile -t preservation-co-video:bookworm .
./scripts/windows/ui-assets.ps1
./scripts/windows/verify.ps1 -Action BuildWindows
./scripts/windows/run.ps1 -Offline
# Skip preview and open the scene directly:
./scripts/windows/run.ps1 -Offline -Scene
```

Linux (Debian, Ubuntu, Fedora, Arch and Bazzite), with Docker or Podman:

```sh
bash scripts/linux/flash.sh image
docker build -f tools/video/Dockerfile -t preservation-co-video:bookworm .
bash scripts/linux/ui-assets.sh
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh --offline
bash scripts/linux/run.sh --offline --scene
```

Artwork preparation needs the imported original assets and pinned FFDec inputs;
see [the tools guide](tools.md). Repeat it after explicitly changing a catalog
or artwork source. Missing exported images use native fallback controls, so
prepare the cache for visual comparisons. No Flash installation is needed to run.

For deterministic screen and interaction PNGs without opening a window, run the built
executable with `--offline --assets assets/5065 --preview-screens private-validation/new-run`.
The output directory must not already exist. `--ui-assets <directory>` overrides
the static artwork cache. `--check-assets` keeps its headless validation behavior.

## Verification and limits

State tests cover timed transitions, asset readiness, duplicate confirmation,
Unicode editing and invalid actions. Layout tests cover letterboxing, catalog
pagination and confirmation-modal hit testing. Server.dat tests cover order,
GBK display names, malformed counts, duplicates and unsafe paths.

The revised layout follows the owner's 041437 recording: eight profession/gender
cards, a separate two-silhouette body/name page, a portrait confirmation and a
black loading screen with the original dragon ends, bar and loading lettering.
Positions and dimensions now follow the original movie display lists, including
the parchment's 41.5-pixel origin, natural card/button sizes, and silhouette
registration bounds. Full-size silhouettes are clipped by the foreground footer;
they are not reduced to fit the page. The login uses start.dat's English panel
(bitmap 328), and creation descriptions use Courier New with a system monospace
fallback. Confirmation preserves the body/name page behind its dimming layer.

Selected layout bounds, in the authored 1024×768 coordinate space:

| Element | Bounds (x, y, width, height) | Evidence |
| --- | --- | --- |
| Parchment | 0, 41.5, 1024, 637 | role.dat shape 52 bitmap matrix |
| Logo | 776, 2, 248, 78 | selectCharacter.ini and embedded video dimensions |
| Card i (zero-based) | 32.5 + 120i, 181.5, 120, 410 | root card placements and loaded movie bounds |
| Back | 41.4, 700.3, 132, 40 | root button placement and bitmap bounds |
| Male Big component | 31.45, 141.35, 500, 705 | frame-41 body placement plus sprite-335 union bounds |
| Male Small component | 399.7, 318.362, 312, 453 | frame-41 body placement plus sprite-348 union bounds |
| English login panel | 256.5, 606.4, 508, 98 | start.dat sprite 373 and bitmap 328 |

Component bounds include transparent registration space. Keep that space when
placing an exported sprite; scaling or aligning only its visible pixels changes
the silhouette proportions and location. The foreground footer supplies the
original clipping. Static captures cannot establish all animated states.
The confirmation dimmer sits below the dragon trim and logo, following the
original display-list order. Native ready buttons and the selected card label
use the original warm highlight colors; hover and transition timing still need
motion comparisons beyond these static captures.
Card hover/selection uses the original bitmap states with a 30 Hz elapsed-time
clock; the selection light uses the authored role.dat bitmap sequence. The logo
is decoded from the embedded video into a PNG during preparation. The exporter
ignores movie background colors so composited controls retain transparency.
This is still incomplete animation parity: full card entrance/exit choreography,
complete background/ornament animation and logo video playback remain.
Clipboard paste and complete IME composition presentation remain unfinished.
Its creation-to-world transition is deliberately convenient for testing; keep
the observed original creation/relogin contract in
[login UI research](login-ui-reference.md) for future server integration.
Native host GUI testing and Linux executable checks are separate validation
steps; a Windows build does not establish every Linux desktop's behavior.

## Escape and the in-game exit panel

The final seconds of the owner's `Recording 2026-12-01 222414.mp4` are retained
under the ignored `references/recordings/` directory for comparison. The in-game
panel is distinct from the Flash-derived login confirmations: it uses
`Control.Ani`'s Dialog15 background, Exercise (OfflineTG), Button0 (OK), and
Button7 (Cancel), with yellow italic text. Its authored 290x110 image has a
translucent interior; the world is drawn behind it without a full-screen dimmer.
The reference origin is 395,295 at 1024x768. Foreground scaling and button hit
testing share the same transform when resizing.

Escape on Login opens the existing red-Courier confirmation panel; OK/Enter
exits and Cancel/Escape dismisses it. Creation follows its Back buttons, including
returning from portrait confirmation to name/body entry. Errors and the remembered
account dropdown are dismissed before Back/exit. Escape during loading does not
abort asset preparation. Key repeat cannot turn the initial press into an exit.

In the world, Escape opens the separate panel and clears held walking/queued
jumps while allowing the current motion segment and world animations to finish.
Its mouse/keyboard input takes priority over movement and minimap controls.
Cancel/Escape returns to the world; OK/Enter exits. OfflineTG currently displays
an in-game notice that training is unavailable in the local preview. It does not
start a server operation or pretend to provide offline training.

`--preview-screens` also exports `world-exit-dialog.png` and
`world-offline-notice.png`. The small overlay is cached and uploaded only when
its contents/hover/pressed state changes, then positioned by the GPU; it does
not rebuild a full-window CPU image on every world frame.

Verification: 127 workspace tests, Clippy, Windows MSVC check and native Windows
build passed. Window-directed checks verified login/world Escape opening and
cancellation, the world Cancel button, and Enter-confirmed process exit. Native
captures were compared with the supplied recording. Creation Back transitions
and modal/history priority are covered by state tests; resized button hit tests
cover wide, tall and small viewports. No server or database operation was used.

## Rendering performance regression

`--benchmark-ui` reports CPU composition timing independently of presentation.
It warms the real local artwork, then samples login, creation, body/name and
loading updates. It fails if timed updates rebuild a static page or resize an
image. It does not claim a GPU frame rate. Static page composition, scaled images
and glyph rasters are cached; caret, progress and card effects reuse the page.
The previous implementation resized/blended the complete background on every
caret/progress update, producing the owner's roughly 1.4 FPS regression.

```powershell
./dist/windows-x64/debug/conquer-sandbox.exe --assets assets/5065 --benchmark-ui
# Decode every profession/body preview, texture and movement sound without GUI:
./dist/windows-x64/debug/conquer-sandbox.exe --assets assets/5065 --check-creation
```

The debug game package uses optimization level 2 while retaining debug symbols,
assertions and overflow checks. This keeps the cached CPU animation compositor
within the frame budget; simulation and authored animation clocks remain separate.

Loading lettering uses the existing original gold bitmap crop at authored
(448,128), 128x64, centered under the bar. Its empty/one/two/three-dot states
come from prepared frames 48/64/80/97 and run on their own 40-frame, 30 Hz cycle.
The entire crop (including its background) replaces the progress-selected text,
so a stationary bar cannot freeze the dots or retain dots from a previous state.
No preparation phases/counts or replacement system-font label are displayed.
This applies to both online loading and the independent offline preview.

The bar eases toward reported progress with an 80ms response, never exceeding
actual progress. Its visual easing cannot enter the world or change the offline
3.5-second gate. Loading frame PNGs prefetch on a background job; the original
lettering clock and appearance remain unchanged. No preparation text is shown.
