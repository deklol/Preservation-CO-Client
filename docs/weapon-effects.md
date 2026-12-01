# Super weapon preview effects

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
