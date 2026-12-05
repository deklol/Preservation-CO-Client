# Native Super gem combat effects

This is a static audit of the supplied original 5065 server and client assets.
It does not implement combat, grant gems or change the database. Super armor's
Cool burst and constant Super weapon effects are separate systems; see
[weapon effects](weapon-effects.md).

## Native selection and names

The frozen MsgServer.exe SHA-256 is
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
REA 7.0.0 routine 0x417672 enumerates equipped slots 1 through 9. It skips missing
items and items whose native current-amount field 4 is zero, then collects both
socket values, fields 8 and 9, unless a value is 0 or 255. The supplied cq_item
schema names these fields amount, gem1 and gem2 respectively.

It samples one entry from the occupied socket list. Normal/refined or unrelated
selected gems can produce no visual. It does not display an effect for every
equipped Super gem simultaneously.

Collector helper 0x473801 appends an entry without checking for duplicates.
Consequently k matching sockets among N occupied sockets give selection weight
k/N after the caller's chance gate. Repeated gems are not collapsed to one type.

| Socket value | Gem | Native effect | Selection path |
| ---: | --- | --- | --- |
| 3 | Super Phoenix | phoenix | Offensive |
| 13 | Super Dragon | goldendragon | Offensive |
| 23 | Super Fury | fastflash | Offensive |
| 33 | Super Rainbow | rainbow | Offensive |
| 43 | Super Kylin | goldenkylin | Offensive |
| 53 | Super Violet | purpleray | Offensive |
| 63 | Super Moon | moon | Offensive |
| 73 | Super Tortoise | recovery | Defensive, subject to the blessed-gear override below |

Every name has an original 3DEffect.ini definition with C3/texture bindings. The
Moon string at native address 0x4f7bb4 was directly read as moon; Ghidra had not
named that string. Use fastflash for Fury: Redux's lounder1 mapping is different.

## Trigger gates

The caller supplies an offensive/defensive selector. Native call sites 0x46a872
and 0x4713da explicitly pass 1; 0x41804f explicitly passes 0. Instruction bytes
were checked because the decompiler omitted these stack arguments in some calls.
Other references occur at 0x417bd8 and 0x417e38.

Observed callers gate the attempt with 0x4a3606(10) equal to 3 or 7. The helper
returns `(rand() + rand() * 32768) % n` for positive n: roughly a 10% gate in those
paths. It then samples the occupied socket list with the same helper. This is a
context-specific attempt gate, not a promise that 10% of all clicks, attacks or
spells display an effect. Positive-damage guards and a weapon socket guard occur
in the recovered callers; preserve the ordering of these combat paths.

The path around 0x417bd8 and defensive path around 0x41804f have positive-damage
checks. The offensive weapon path around 0x46a872 checks that its weapon has a
nonempty socket before its chance gate. The skill path around 0x4713da also has
a chance gate. Do not copy Redux's `2 + distinct Super gem types` probability or
its socket bookkeeping. Its imported EquipmentManager uses Gem1 when adding a
Gem2-only Super entry. Emulator code is comparison evidence, not the native rule.

## Separate blessed-gear defense effect

In defensive mode, native helper 0x4178cb sums field 14, reduce_dmg, across equipped
items with nonzero current amount. It selects:

| Sum | Native effect |
| ---: | --- |
| 1–17 | Aegis1 |
| 18–29 | Aegis2 |
| 30–41 | Aegis3 |
| 42 or more | Aegis4 |

A selected Aegis replaces an earlier recovery name in this routine. Blessed gear
can therefore supply a shield visual even when no Super Tortoise was selected.
Do not mislabel every Aegis as a gem proc or play recovery on every attack.

## Packet authority and remaining rewrite work

For a nonempty selected name, the server calls 0x47620d with command 10, the name
and actor identity, then uses the actor's broadcast path. The constructor sets
packet type 0x3f7 (1015). The server therefore issues the role-effect notification.
Exact packed-string/allocation bounds need separate wire-layout verification;
do not copy an emulator allocation size or infer a native broadcast radius from
Redux's comments.

The rewrite now consumes bounded native 1015/10 role-effect events and prepares
named effects on workers; see [combat](actors-combat.md). The common C3 loader
now includes SHAP/SMOT ribbons, including goldendragon's previously missing tails.
Named asset/geometry replay passes for all eight listed gem effects and Aegis4.
This does not establish live proc probabilities, spatial audio or visual parity.
The original research sequence below is retained as context; native visual and
long-session verification remain outstanding:

1. Recover and bound native 1015/10 strings, retaining unknown fields.
2. Queue server-issued events by actor/map/session without client proc RNG.
3. Prepare original named C3/particle profiles on bounded workers and honor delay,
   cycle count, blend, root placement and actor lifetime.
4. Compare native offensive/defensive, repeated-socket, non-Super selection,
   broken-gear and blessed-override cases using saved combat records.

The Cool renderer provides reusable effect support, not proof of gem procs,
attacks, magic or remote actors. Private REA receipts are under
private-validation/rea-gems. Source resources were unchanged; the frozen
7,780-file client baseline was verified after this audit.
