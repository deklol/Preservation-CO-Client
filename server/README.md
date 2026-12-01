# Repository server baseline

Fresh reference-server setups now use **baseline/cq.sql**, a normal SQL dump
containing schema and data. It includes the English dialogs/system resources,
reviewed monster names, the 72 equipment-grant actions, and the captured current
character and inventory. `baseline/native-lab-settings.json` preserves the
requested punishment setting. Original TQ binaries and the frozen imported
database remain separate research inputs under `references/`.

The native MySQL engine still creates its own runtime files. Those files are
generated after import; the prepared repo baseline does not carry `cq/*.MYD`,
`*.MYI` or `*.frm` as its game-data seed. This is the existing native compatibility
server, not a newly implemented Rust server or a modern database migration.

## Run a fresh setup

With the repository-local original references, baseline payload and existing
Docker images available:

```powershell
./scripts/windows/server-baseline.ps1 -Action Prepare
./scripts/windows/native-server.ps1 -Action Prepare
```

```sh
bash scripts/linux/server-baseline.sh prepare private-validation/server-lab/repo-baseline
```

Both preparation paths use the Rust tools built in Docker/Podman. The Windows
native packaging command and Windows Prepare use
`private-validation/server-lab/repo-baseline-<manifest-hash-prefix>` when this
baseline exists. Each baseline gets its own immutable preparation so the default
cannot silently package the previous database seed. Use `-PreparedLab` to select
an explicit preparation.
Hyper-V staging remains Windows-only and follows [the VM guide](../docs/original-client-vm.md).
It refuses an existing transfer rather than replacing a running server. The
current working VM is maintained in place; creating this baseline does not
redeploy it or overwrite its player database.

The Linux Wine image needs the current initialization helper. Rebuild it after
updating these scripts:

```powershell
./scripts/windows/server-lab.ps1 -Action Image
```

```sh
bash scripts/linux/server-lab.sh image
```

On first startup, the prepared runtime verifies the SQL digest, requires a fresh
CQ database, imports the SQL and writes an import receipt. Subsequent startups
keep existing player data. A mismatched receipt or pre-existing unmarked CQ is
an error; startup never resets characters from the baseline. Baseline updates
are explicit operations and are not automatic player-state resets.

## Baseline contents and privacy

The maintained native startup baseline is `scripts/windows/guest-native-server.ps1`
and `guest-server-desktop.ps1`, installed by `stage-server-shortcut.ps1` as the
VM's **Lab Server** shortcut. It retains existing SQL data, verifies local client
routing, reapplies punishment-off, waits for the game listener and verifies the
creature service's connection. An inactive NpcServer process is restarted on its
own; process existence alone does not mean monsters and guards are running.
See [desktop startup](../docs/server-prison.md#desktop-startup-in-the-prepared-vm).

| File | Purpose |
| --- | --- |
| baseline/cq.sql | Complete native schema/data, including captured player state |
| baseline/Cn_Res.ini, baseline/StrRes.ini | Captured English server resources |
| baseline/native-lab-settings.json | Explicit startup setting: punishment disabled |
| baseline/manifest.json | File hashes, capture time, all table counts/content/schema fingerprints |
| baseline/assets/map/ | Verified 5065 Market collision map and puzzle dependency; private payload |

The SQL and resource payloads stay inside this repo workspace but are ignored
by Git and Docker build contexts; the SQL contains account and player records.
The source package includes the manifest, settings and tooling, and excludes
the private payload. Keep these baseline payload files with the other local
game/reference inputs when moving this workspace to another machine. Their
hashes must match the manifest. No runtime tool reads the sibling 5721 checkout.

The historical owner-ready character capture at 2026-11-30 19:40:35 UTC contained Test[PM],
level 130, profession 15, rebirth 0, 4,994,941 CPs and 30 free points. It preserves
43 inventory/equipment records, including five inventory MoonBoxes (721020)
and three Emeralds (1080001), and saved position map 1015 at 286,90. These are
the owner's preparations at that capture; the December 1 refresh below supersedes them.
Every captured player field and item is preserved by full-content comparison.
Startup must never reset progress to either the original 5-million-CP fixture
or the earlier 19-item Market snapshot. The existing Market collision overlay,
NPC corrections, English resources and punishment setting remain included.
See [class attributes](../docs/attribute-points.md) and
[Market corrections](../docs/market-npcs.md).

The December 1 refresh captures Test[PM] at 2026-12-01 21:09:41 UTC: level 130,
profession 15, rebirth 0, 4,994,918 CPs, Strength 189, Agility 75, Vitality 110,
Spirit 0 and 23 free points. Its 36 character item records include five inventory
MoonBoxes and two Emeralds; the complete database has 46 item records across its
players. Account 3's VIP field is 6. This later state supersedes the earlier
43-item/30-free-point fixture; preserve the owner's spending, allocation and
inventory changes. SQL refresh does not reapply the old maintenance values.

This refresh passed full row-content/schema comparisons for all 90 tables across
two isolated SQL restores, without applying SQL patches. The preceding baseline
was archived before promotion. A fresh preparation copied 1,173 verified base
files, excluded the original CQ runtime database files, and produced a verified
native server ZIP bound to the new manifest. The live VM was not re-seeded.

Validation on 2026-11-30 restored and compared all 90 tables through a full SQL
round trip. A separate fresh-preparation check verified first import, eight
character items, preservation of a changed balance on repeated initialization,
and refusal of an existing CQ database without its import receipt. That earlier
eight-item fixture test preceded the latest 19-item snapshot. The running
native VM passed all 323 monster-patch postconditions, with both game/NPC
processes alive and the character's balance, free points and inventory retained.

## Rebuild from a current native server

The owner requested preservation of the current character and inventory.
`export-native-server.ps1 -Action Start` closes only the prepared client, waits
for logout/save, stops the recorded native game/NPC writers, exports all CQ
tables with quoted identifiers, then restarts the writers and reapplies the
punishment setting. It transfers a verified archive through a one-use token
receiver bound to the existing private host/guest addresses. Its temporary
firewall rule is restricted to that binary, guest address, private interface and
port 9866; `Status` removes it after the verified receipt. `Stop` also cleans it up.

From administrator Windows PowerShell:

```powershell
./scripts/windows/export-native-server.ps1 -Action Start
./scripts/windows/export-native-server.ps1 -Action Status
$capture = Get-Content private-validation/server-baseline/active-export.json -Raw | ConvertFrom-Json
./scripts/windows/server-baseline.ps1 -Action Unpack -Snapshot $capture.archive -OutputDirectory (Join-Path $capture.directory 'snapshot')
```

For a current-state refresh without additional SQL patches, use a new output
directory and then promote it:

```powershell
./scripts/windows/server-baseline.ps1 -Action Refresh -Snapshot <verified-snapshot-directory> -OutputDirectory <new-baseline-directory>
./scripts/windows/server-baseline.ps1 -Action Promote -BaselineDirectory <new-baseline-directory>
```

```sh
bash scripts/linux/server-baseline.sh refresh <verified-snapshot-directory> <new-baseline-directory>
bash scripts/linux/server-baseline.sh promote <new-baseline-directory>
```

Refresh performs two restores and compares every table's count, full row content
and schema. No captured table may change during this operation. It retains the
previous verified Market overlay only when the captured live map hashes and NPC
fingerprint still match; changed placement or assets require a separate review.
The snapshot export checks those installed map hashes and verifies the creature
connection again after restarting the writers. Start **Lab Server** to READY
before capture; a stopped or changed recorded process causes export to refuse.

Account VIP=6 can be preserved as data. It does not enable the later patch 5072
in-game VIP features in the 5065 client/server. Normal startup never reapplies
the one-time VIP, level, CP or item maintenance operations.

Build against a newly reviewed patch and a new output directory:

```powershell
./scripts/windows/server-baseline.ps1 -Action Build -Snapshot <verified-snapshot-directory> -Patch <reviewed-patch-directory> -OutputDirectory server/baseline-next
```

```sh
bash scripts/linux/server-baseline.sh build <verified-snapshot-directory> <reviewed-patch-directory> server/baseline-next
```

Replace angle-bracket placeholders with repository-local paths. The baseline
builder imports the full snapshot in a disposable network-isolated MySQL copy,
checks every name-patch precondition/postcondition, dumps the corrected database,
and converts non-ASCII SQL literals to byte-preserving hex literals. This keeps
the SQL ASCII/UTF-8 readable without converting native GBK sentinel/player bytes
into a different database encoding. English text remains readable SQL strings.

It then imports that SQL into another fresh CQ database and compares all 90
tables' row counts, complete row-content hashes and schema hashes. Only the
reviewed patch tables may differ from the captured snapshot. Market patches
permit only reviewed NPC positions and explicitly declared player position
repairs; other player fields and tables must remain identical. The native dumper needs
`--quote-names`: its defaults leave the `cq_forbidname.check` column unquoted and
produce an import error. Failed build evidence is retained privately.

The verified SQL/files and manifest are immutable build outputs: choose a new
directory for an update, inspect the comparison evidence, and preserve the
previous baseline before promoting it. Use the verified promotion command:

```powershell
./scripts/windows/server-baseline.ps1 -Action Promote -BaselineDirectory server/baseline-next
```

```sh
bash scripts/linux/server-baseline.sh promote server/baseline-next
```

Promotion verifies payload hashes, archives the previous baseline privately,
and publishes the manifest last. Pending map or player migrations are rejected.
Fresh preparations copy the verified map overlay into their own server tree;
the frozen references stay unchanged. Follow the combined SQL/map build sequence
in [Market corrections](../docs/market-npcs.md), rather than promoting its
intermediate or preview baseline.

To prepare the frozen original database
for an historical comparison, use `--original-db` with `prepare-server-lab`, or
the platform lab wrapper's original-database option.

## Monster identity review

[The monster-name audit](../docs/monster-names.md) records every native type and
its map/region evidence. The versioned dictionary is
`tools/localization/monster-names.json`. English localization now uses those
reviewed IDs/names before machine translation and no longer treats a shared
Monster.dat model/TypeID label as proof of monster identity.

The 5721 source is reference evidence only: its IDs, combat stats, map content
and spawn population are not copied into 5065. Some map IDs, including the 1360
series, contain different populations in that source. Unsupported names remain
unchanged for later review. No additional English-dialog UI test was run.
