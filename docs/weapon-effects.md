# Super weapon preview effects

Attack-triggered Super gem effects use a separate native server path. See the
[gem-effects audit](gem-effects.md); do not turn those procs into constant glows
or infer their triggers from the armor Cool burst.

Equipment-window portraits use a frontal camera for both meshes and attached
particles, separately from the world's isometric camera. Their idle/effect
timelines remain elapsed-time based. The animated quality backgrounds behind
equipment item icons are a different system: original effect.ani light frames
at 100ms intervals. See [world UI](world-ui.md) for the native quality mapping,
slot filters, cached GPU patches and comparison receipts.

The existing preview weapons already end in quality digit 9 (Super). Their
visible effects now load alongside the weapon parts, for both direct --scene
startup and locally created class previews. This changes rendering, not server
inventory, item grants, stats or combat behavior.

| Equipped item | Original 3DEffect.ini entry |
| --- | --- |
| 410339 blade (Warrior) | 410339 |
| 420239 sword (Trojan, right, level 120) | Swordeffect120 |
| 480239 club (Trojan, left, level 120) | Stick120 |
| 420339 sword (Trojan, right) | Swordeffect130 |
| 480339 club (Trojan, left) | Stick130 |
| 421339 backsword | Lightsword130 |
| 500329 bow | Bow130 |
| 900109 shield | 900x09 |

Numeric Super entries are tried first. The named entries above are
explicit bindings for the currently supported preview equipment. EffectId and
TextureId resolve through 3DEffectObj.ini and 3dtexture.ini. Attack-only Flash
entries are not used as continuous quality effects. Other item families need
their own verified bindings before claiming support.

Mesh effects follow the same left/right weapon attachment track as the item.
Equipment slots and visual hands are separate. The original GameRole.dll code
selects v_l_weapon for a main-slot bow (family 500), v_r_weapon for other main
weapons, v_r_weapon for off-slot arrows (item / 10000 = 105), and v_l_weapon for
other off-slot items. There is no sex/body branch in that selection. The current
preview does not render a nocked arrow or implement shooting.

| Preview class, both sexes and sizes | Visual hand |
| --- | --- |
| Trojan | Level-120 Super sword right, level-120 Super club left |
| Warrior | Blade right, shield left |
| Archer | Bow left; main equipment slot and bow action family retained |
| Taoist | Backsword right |

The check-creation audit verifies these bindings for all 16 class/body variants,
including actual C3 socket indices and associated Super mesh/particle tracks.
It then samples idle, walk, run and jump poses. This verifies attachment data;
it does not replace motion comparisons with the original client.

Static native evidence was recovered with the repository's REA 7.0.0 container.
GameRole.dll SHA-256 is
`cc443bb1de38a12a2fa8ce2bb72c6e698ae3ceaf1a33484cb4e8566cb822c428`.
The left/right strings are at 0x1001a200 / 0x1001a20c. Their references at
0x10003fb0 and 0x100041e0 fall within the same decompiled rendering routine,
beginning at 0x10003500. Canonical Xrefs/Decompile evidence remains in ignored
private-validation/rea. No original executable was modified.

Their local animations run at the effect's FrameInterval, independently of the
body action phase and monitor FPS. C3 draw, transparency and texture-atlas keys
are applied. Additive layers test actor depth without writing it, so a glow does
not hide later geometry. The supplied preview entries use source-alpha additive
blending; source-color additive and ordinary alpha modes are also supported.

The bounded C3 reader also handles the recorded PTCL form in these weapon files:
name and texture strings, atlas rows, maximum particles, frame count, then
per-frame positions, normalized ages, sizes and an emitter matrix. Empty frames
have no matrix. Counts, finite values, input lengths and total particles are
checked. Synthetic truncation tests and actual installed effects validate this
layout; other PTCL variants are not assumed compatible.

Particles use the original atlas and recorded timeline. Their emitter matrix is
composed with the animated weapon attachment; camera-facing quads follow the
character projection, including facing and jumping. Age selects an atlas tile.
The same simulation presentation clock drives mesh/particle effects. Exact
particle appearance and timing parity still require original-client motion
comparisons; a successful parse is not proof of complete visual parity.

Run the native headless content check after a Docker build:

```powershell
./dist/windows-x64/debug/conquer-sandbox.exe --assets assets/5065 --check-creation
```

It loads every class/body combination, decodes meshes and particle textures,
and samples all supported action attachments for finite vertices. Linux uses
the corresponding dist/linux-x64/debug/conquer-sandbox executable. GPU startup
and visible rendering are separate checks. Artwork preparation scripts export
the login birds and fit the full portrait border; those UI effects require no
Flash runtime in the game.

## Finite Super armor Cool effects

The world now loads original Cool C3 mesh/particle layers separately from weapon
attachments. Cool, Lie and Sit play their body clips once and hold their final
poses. The burst is rooted at the actor, uses authored blend/transparency/texture
keys and intervals, starts after its original Delay, and expires after one cycle.
Individual burst layers do not wrap. Movement/action changes cancel the burst.
Its textures join the online preparation stream and appearance worker; the first
Cool does not add synchronous DDS preparation to online rendering.

Native Conquer.exe 0x4b775b selects these names by profession family:
Trojan -> warrior-s, Warrior -> fighter-s, Archer -> archer-s, Taoist -> taoist-s.
The English effect names must not be used to infer their character class.
0x4a7711's effect stage checks the complete-set helper 0x4b2304, otherwise requires
Super armor; 0x4c06dd also handles the packed profession/variant metadata in native
action echoes. Complete qualifying equipment selects the names without -s.
Online rendering now follows the native server's packed effect grant instead of
predicting complete equipment from nine slots. See the December 5 correction below.
The offline preview keeps its explicit armor-only effect. Remote-player social
effects and full native action FSM parity remain separate work.

All sixteen class/body asset audits passed for the armor-only profiles, including
finite geometry, particle sampling, texture decoding and expiry/cancellation gates.
The explicit world-UI export includes nine cool-effect-N.png frames and
cool-effect-sequence.png using the same world pose/effect sampling with a software
rasterizer. cool-effect.json records the selected original profile and timing.
These fixtures do not log in, change items or prove interactive GPU/original motion
parity. Private native REA receipts remain under private-validation/rea-ui-state.

The follow-up export uses an opaque dark background so translucent mesh layers
can be assessed without a PNG viewer showing their uncomposited RGB channels.
The supplied armor-only meshes have unused zero vertex-color fields; these must
not be multiplied into opacity. Their texture alpha and authored transparency
keys control the fade. The private metadata records those zero fields for audit.

## December 5 Cool pose and server-granted variants

The owner's 014848 recording shows a held Cool pose and the orange firephoenix.
Cool, Lie and Sit now clamp to the final authored body frame instead of wrapping
or returning to idle. The finite effect has its own clock; retaining the pose
does not replay the burst. Walking, jumping and another action still cancel it.

Frozen MsgServer.exe 0x45d64a, subtype 81, accepts action 230 and packs the
effect's profession into byte 2 and the full-set indicator into byte 3 of data.
The low 16 bits remain the motion. It only supplies effect metadata after its
three-second Cool-effect interval. Its helper 0x416d29 checks equipped slots 1–9
while explicitly skipping bottle 7 and garment 9. It requires qualifying items
in head, necklace, armor, main weapon, ring and boots; the offhand condition
depends on profession, level and main-weapon category. If this full-set test
fails, a Super armor appearance (type ending in 9) supplies the smaller variant.
Server data and its item-quality exceptions remain authoritative.

Conquer.exe 0x4c06dd masks the motion and passes profession/10 and the high-byte
variant to 0x4b775b even for its own echoed action. Therefore requiring all nine
slots in the rewrite was wrong for this server. The renderer now preloads both
profiles but displays only the one granted by its native echo. A bare cooldown
reply starts the pose without an effect. Duplicate echoes preserve the existing
pose/burst clock. Full Trojan uses `warrior` (five firephoenix layers); armor-only
uses `warrior-s`. Warrior uses fighter/fighter-s, Archer archer/archer-s, and all
Taoist branches taoist/taoist-s. The native local finishing stage 231 and complete
remote-player FSM remain research boundaries; the rewrite sends native 230 and
does not invent a 231 request to this server.

The headless world snapshot check exercises both packed variant selections,
absence, expiry and action cancellation. The world-UI export additionally writes
`cool-full-set/` beside the armor-only sequence, explicitly as a software fixture.
`--check-creation` loads, decodes and samples both profiles for all sixteen
profession/body combinations. These checks do not mutate a live player or prove
interactive effect parity. Private native evidence is under rea-ui-state and
the owner's copied recordings remain under references/recordings.

The phoenix audit also found an atlas-coordinate error: its native mesh UVs
already span 0–0.25 of the four-by-four sheet. Dividing those UVs by four again
sampled transparent corners and hid the bird. Mesh texture keys 1–16 now translate
the authored cell to offsets 0–0.75, preserving its size and padding. GPU and
software effects share sandbox-data's mesh offset reader. This is separate from
PTCL billboard age animation, whose generated UVs still span one computed cell.
The explicit snapshot audit prints native mesh UV ranges; cool-layers.json keeps
per-layer frames, alpha keys, texture keys and sampled bounds for review.

Verification: 244 workspace tests, Clippy and MSVC checking passed, with GNU
Windows/Linux builds. Both profiles passed asset/finite-geometry checks for all
16 class/body combinations. The native snapshot replay checked packed grants,
expiry/cancellation and resident preparation without sockets/audio/GPU. The final
software phoenix sequence and both transfer-message sizes were inspected under
private-validation/ui-review/cool-transfer-04; GPU rendering uses linear texture
filtering whereas these software diagnostics sample nearest texels. The frozen
7,780-file corpus was verified unchanged. No server, account, inventory or SQL
baseline was changed, and no automated desktop input was sent. Interactive Cool
appearance and transfer duration remain to be checked in the updated game.
