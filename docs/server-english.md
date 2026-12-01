# English text in the native reference lab

The supplied native server has Chinese GBK/CP936 database strings. The English
client in the en-US guest interprets many of those bytes through Windows-1252,
producing the owner's unreadable names, dialogs and system messages. Installed
Chinese fonts alone do not correct this mismatch. The owner's chosen fix is
English text in a prepared private copy, with the guest locale unchanged.

## Inputs and implementation

`client-tools` owns strict GBK decoding, export validation, parameter protection,
name limits, continuation actions, SQL preconditions and patch manifests in Rust.
Monster identities now use the reviewed 5721 name dictionary and spawn-region
evidence in [the monster audit](monster-names.md). A shared Monster.dat model or
TypeID label is not used as proof of monster identity. Matching English client
system-resource IDs are reused only when their format codes agree.
`tools/localization/system-english.ini` supplies reviewed common server messages;
`english-overrides.json` supplies reviewed phrases and proper names.

For remaining prose, the optional Docker worker uses an offline
[Argos Chinese-to-English 1.9 model](https://data.argosopentech.com/argospm/v1/),
[CTranslate2](https://opennmt.net/CTranslate2/) 4.6.0 and SentencePiece 0.2.0.
Python is limited to the model binding; it is not a game dependency or patch
parser. Inference has no network access and uploads no server data.

Cache `translate-zh_en-1_9.argosmodel` in `references/tool-downloads/`. SHA-256:
`62e7af5a3a48b530e47b7b3e5c78c2de79073ecd815750d2bf3ab35b4a67da2d`.
The Dockerfile rejects a different archive and validates archive paths before
extracting it. Keep model metadata/license alongside private translation evidence;
the model and private translated database are excluded from public packaging.

## Reproduce

Start from a verified prepared server lab. The explicit
`scripts/linux/server-text-export.sh` entry point runs a disposable copy of its
bundled MySQL under Wine, with only container loopback and read-only source.
It exports `npcs.tsv`, `monsters.tsv`, `dynamic-npcs.tsv`, `actions.tsv`, plus
`Cn_Res.ini` and `StrRes.ini`. Text is exported as HEX, avoiding terminal encoding.
Action columns are `id,id_next,id_nextfail,type,data,HEX(param)`. Four-column
exports from earlier inspection experiments are deliberately rejected.

Use the Windows or Linux localization wrapper for these three steps:

```powershell
./scripts/windows/server-english.ps1 -Action Export -Directory private-validation/server-lab/native01 -Output private-validation/localization/source-new
./scripts/windows/server-english.ps1 -Action Plan -Directory private-validation/localization/source-new -Output private-validation/localization/english-new
./scripts/windows/server-english.ps1 -Action Translate -Directory private-validation/localization/english-new -BuildImage
./scripts/windows/server-english.ps1 -Action Patch -Directory private-validation/localization/english-new -Output private-validation/localization/patch-new
```

```sh
bash scripts/linux/server-english.sh export private-validation/server-lab/native01 private-validation/localization/source-new
bash scripts/linux/server-english.sh plan private-validation/localization/source-new private-validation/localization/english-new
bash scripts/linux/server-english.sh translate private-validation/localization/english-new --build-image
bash scripts/linux/server-english.sh patch private-validation/localization/english-new private-validation/localization/patch-new
```

The plan and patch outputs must be new directories. Translation resumes from a
checkpointed `translations.json`. Review `changes.json`, `names.json`, the
resource files and `untranslated-logic.json` before staging. Machine translation
is a first pass: Chinese wordplay, quizzes, historical names and some long
abbreviated NPC names need editorial review. It does not prove semantic parity.

The current private patch covers 24,569 existing rows, with 1,694 continuation
actions for longer messages. An additional guarded 69-row event-name supplement
is available through the `Events`/`events` action. It preserves matching
spawn/name-comparison operands and excludes rows changed by the installed
patch. Generate it with the original plan and `-AppliedPatch` on Windows, or
`events plan-directory applied-patch-directory new-output` on Linux. A newly
built complete patch already includes the reviewed entity-name dictionary.
Names fit 15 bytes; action parameters fit 127 bytes. English choices use `~`
for native whitespace escaping and keep their original link IDs. Input limits,
quest IDs, format conversions, runtime variables and name-based entity references
are preserved. Longer text gains linked continuation actions instead of losing
the end of the sentence; original successor/failure links are retained.

The four `*_NONE`-style sentinel values used by native data comparisons remain
GBK. Source comments also retain their encoding. These internal values are not
sent through the translator. Unsupported logic operands, logs, player names,
account records and item identifiers are not bulk-translated.

## Apply to the private Windows guest

From an administrator Windows PowerShell session:

```powershell
./scripts/windows/stage-server-english.ps1 -Patch private-validation/localization/patch-new
./scripts/windows/control-private-vm.ps1 -Action NativeEnglish
```

The staging helper validates the named host-only VM profile, creates a checkpoint
and copies only patch artifacts. The guest helper verifies hashes, disconnects
the prepared client, waits for logout and stops its MsgServer/NpcServer writers.
It preserves four complete tables with native mysqldump's `--result-file`, and
backs up both resources before changing anything. MySQL remains on loopback.

Every original ID, text HEX, action type/data/link and name lookface must match
before application. Every output row and inserted action is checked afterwards.
MyISAM has no transaction rollback: application failure restores the exact table
and resource backups while writers remain stopped. A failed precondition leaves
the server stopped for inspection and does not apply a partial translation.

After success the helper restarts only the prepared native game/NPC processes.
NPC IPC stays on guest loopback; player game traffic retains the server's private
IP redirect. Relaunch with `-Action ReferenceHook`, keeping the original Flash
pages. Never use this patch workflow to modify the frozen `assets/5065` corpus
or imported `references/conquer/TQServer` originals.

The SQL harness also accepts a read-only `/patch` mount and checks every
pre/post result against its expected count on a disposable database. Native
Windows application and an actual login/dialog/quest-choice test are separate
verification steps. SQL equality is not proof that every quest works.

The owner subsequently tested the English dialogs and reported that they mostly
work. Further automated English-dialog testing was explicitly stopped. Remaining
wording/quest-specific review should use the owner's observations.

The subsequent monster patch has 323 guarded name/reference checks: 290 monster
names and 33 exact name-bound action operands. No combat stats, spawn rectangles
or quest links change. Two geographically matched Wraith variants remain
unchanged because their shared quest-name operand is ambiguous. Their IDs and
all unsupported records are listed in the audit. Game/NPC restarts reapply the
explicit private punishment setting. The corrected full SQL content and English
resources are captured in [the repository server baseline](../server/README.md).
