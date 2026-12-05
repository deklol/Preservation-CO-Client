# Original content integrity and remaining gaps

The content audit reads the repository-local 5065 installation without changing
it. It checks every npc.ini standby/blaze/rest motion, simple-object mesh and
texture reference, and every bitmap in Control.Ani. C3 files are structurally
parsed and bitmaps are decoded; a failed reference makes the audit exit nonzero
after writing its private report. This is an integrity check, not visual parity.

```powershell
./scripts/windows/content.ps1 -Action Audit -OutputPath private-validation/content/new-catalog.json
./scripts/windows/content.ps1 -Action ExportInterface -OutputPath private-validation/ui-review/new-interface
```

```sh
bash scripts/linux/content.sh audit private-validation/content/new-catalog.json
bash scripts/linux/content.sh export-interface private-validation/ui-review/new-interface
```

Create the output parent first. Outputs must be new and under private-validation.
Interface export preserves native bitmap dimensions and writes a source manifest.
The Rust `export-interface <repo> <new-directory> [bitmap-path ...]` command can
also inspect up to 64 explicit installation-relative bitmap paths. Missing
optional inspection candidates are recorded; they are not substituted.

The December 3 inventory found **591 NPC definitions**, **1,143 unique referenced
files**, **zero broken NPC catalog links**, and these seven unavailable bitmaps:

- data/main/dssy-a1.dds
- data/interface/Style01/Exercise/ExeDeleLine.dds
- data/interface/Style01/Exercise/ExeMoneyBG.dds
- data/interface/Style01/Exercise/ExeTimeBG.dds
- data/interface/Style01/Exercise/PayDown.dds
- data/interface/Style01/Exercise/PayDownClick.dds
- data/interface/Style01/Exercise/PayDownH.dds

Six belong to offline-training controls. Another dssy-a1.dds exists under
data/pic/tutor, but a shared basename alone does not establish an intended alias.
Keep this discrepancy visible rather than modifying the frozen installation.
The normal HUD/status/settings bitmaps used by the rewrite decode successfully.

Integrity does not mean every NPC profile is rendered. 508 definitions use the
currently supported ordinary alpha/no-effect/non-fixed-direction profile; the
remaining 83 require native effect, blend or orientation work. Missing runtime
appearance IDs also remain explicit failures rather than substituted players.
The earlier nine absent Kunlun maps remain unresolved; see the map inventory in
[the audit](5065-audit.md#measured-map-coverage). These are outstanding content
coverage tasks, not claimed as fixed by a passing parser or interface export.

A native live startup requested appearances 324 and 939 that are absent from
npc.ini. They are reported and omitted, not replaced with unrelated models.
The all-definition audit cannot detect server IDs absent from the catalog; these
runtime observations supplement its zero broken links among existing definitions.
