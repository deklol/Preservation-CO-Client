# Market NPC and collision map review

The supplied native server uses an older 360 by 360 Market collision map.
The frozen 5065 client uses a 384 by 384 Market. Correcting NPC coordinates
requires aligning the server map too. Original imported inputs remain unchanged.

The reviewed dictionary is `tools/server-lab/market-npcs.json`. Only map ID and
cell coordinates change; native names, facing, appearance, scripts, shops and
ownership remain intact. No later-patch NPC is added.

## Evidence and limits

Of 144 native Market identities, 133 have supported placements: 121 use Redux
3.05 identity plus matching appearance, and 12 use agreement between older and
later references. The latter are inferred stable placements, not direct 5065
proof. The ConquerServer reference identifies itself as **5017**, not 5065.
The supplied COPS 5065 SQL lacks its static NPC table and cannot supply positions.
The imported 5721 SQL is corroboration only; its later relocations are rejected
when compatible Redux evidence exists. Reused IDs with different appearances
are rejected.

132 positions change, including 104 stall flags. Three NPCs return to their
reference locations outside Market. One reviewed identity already agrees.
Eleven unresolved IDs retain their existing positions:
`410, 430, 431, 1502, 1503, 1509, 1550, 2320, 3085, 35015, 200000`.
Their locations still need stronger period evidence. The LoveStone position is
a pedestal, so a nonwalkable NPC tile alone does not justify relocating it.

## Map and saved character

The overlay contains exactly two hash-verified frozen-client files:
`map/map/street.DMap` and its `map/puzzle/agora.pul` dependency. Both DMaps use
native header 1004. The Market contains no fixed scene dependencies. The DMap
SHA-256 is `fe2330854206213051830478f5156de44dc8083b48a61dd025c7ea97b1da610b`.
Asset payloads are private and excluded from Git and source packages.

At migration time, Test[PM]'s saved position, Market 303,237, was blocked in that map.
A guarded position-only repair moves it to walkable 218,221, preserving its
relative offset from the relocated Market Controller. That snapshot contained
19 inventory/equipment rows, profession 12, 4,995,937 CPs and 30 free points.
Those values and every other player field must survive unchanged. Do not
reapply the earlier 5-million-CP fixture reset.

## Reproduce and update

Use `scripts/windows/market.ps1` or `scripts/linux/market.sh`. Portable parsing,
identity selection, SQL generation, map validation and migration checks are Rust.
Review, Plan, Patch and CheckSpawns take a verified snapshot (Plan takes the
review directory); CheckMaps takes the canonical dictionary. Each operation
requires a new output path. Review results and raw SQL stay private.

1. Export and verify a fresh native snapshot using the baseline workflow.
2. Generate the review, inspect unresolved identities, and generate the guarded
   NPC patch. Do not automatically replace the reviewed dictionary.
3. Build an intermediate SQL baseline with that NPC patch.
4. Bundle its collision dependencies and player rescue using `Bundle` with
   `-InputPath <intermediate-baseline> -PatchPath <npc-patch> -OutputPath <new-bundle>`;
   Linux uses `market.sh bundle BASELINE PATCH NEW_BUNDLE`.
5. Build the final baseline from the original snapshot and `NEW_BUNDLE/patch`.
   The bundle's preview baseline is not promotable while player repair is pending.
6. Apply the combined patch in the checkpointed private VM. The guest backs up
   affected tables and map assets with writers stopped, checks exact SQL before
   and after, installs assets, restarts, and restores on failure. NativeReport
   page 5 checks placement SQL, map hashes/dimensions, processes and player state.
7. Promote only the verified final baseline, then prepare a fresh private copy.
   Promotion archives the previous baseline and publishes the manifest last.

The build compares all 90 tables through fresh MySQL restore and SQL round trip.
Only reviewed NPC coordinates and declared player position repairs may differ;
all other player fields and tables must match exactly. This is data and native
startup validation, not a completed original-client visual parity test.

## Verified application

On 2026-11-30 the private native VM passed all 134 postconditions after applying
132 NPC changes and one player position repair. Both game and NPC processes
were alive, both map asset hashes matched, installed dimensions were 384 by 384,
and Test[PM] retained level 130, 4,995,937 CPs, 30 free points and 19 items at
Market 218,221. Punishment remained disabled. That migration baseline SQL SHA-256 was
`d7065d1a6c43429bb34de6fabfa1e08849bdfd548367c3db3acd9f2ee6ba8af8`.
It passed the complete 90-table round trip and was promoted with the previous
baseline archived privately. No original-client login/dialog UI test was run.

The owner later prepared a newer character fixture, documented in
[the baseline guide](../server/README.md). Its snapshot supersedes the migration
fixture's player state while retaining all reviewed NPC and collision fixes.
