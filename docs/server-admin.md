# Native reference server administration

This guide applies to the supplied, hash-identified **native MsgServer** in the
private Win8.1Pro32bit lab. It is not a Redux/COPS command list, nor implemented
networking in the Rust rewrite. Login remains `admin` / `admin`; the requested
character name is `Test[PM]`. PM supersedes the earlier GM request.

Native predicates at `0x42668f` and `0x4266c7` inspect character names for
`[GM]`/`[PM]` and `[PM]` respectively. PM includes GM commands. This legacy
name-based privilege mechanism belongs only to the disposable reference lab.
The command dispatcher is `0x45877c` in MsgServer SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
Private REA evidence and decoded command strings are under
`private-validation/rea-server/`; decompiler argument recovery has limitations.

Enter slash commands in normal chat. The native log shows `!@cps 5000` as ordinary
chat: that spelling is not a command in this dispatcher. No direct `cps` or
`emoney` award command was found here; `/awardmoney` awards silver.
Start with `/pos` (read-only), `/life`,
`/mana`, or `/chgmap 1002 430 380` (Twin City). Numeric IDs are this server's
IDs, not those from another emulator. Commands parse whitespace-separated
tokens; broadcasts and names do not accept arbitrary unescaped spaces.

Arguments appear inside `<...>`; replace the whole placeholder, including the
brackets. Optional arguments use `[<...>]`. Fixed words such as `all`, `map`,
`on`, `off` and the literal values in examples are typed as shown.
The [complete skill and equipment catalog](server-catalog.md) contains every
weapon proficiency, every native magic type and its maximum stored level, plus
maximum-level Super equipment and upgraded grant commands for each class.
See [final fixed class attributes](attribute-points.md) for the non-reborn
baselines, free-point rules and the guarded CP/level/stat database helper.

The tables list the native dispatcher branches found by static analysis.
Presence and argument parsing are distinct from successful live execution.
Entries explicitly marked uncertain need further tracing before use; no guessed
item-quality, socket or profession arguments have been added.

## GM and PM

| Command | Effect / limits |
| --- | --- |
| `/pos` | Print your current coordinates. |
| `/life` | Restore your HP. |
| `/mana` | Restore your MP. |
| `/fullxp` | Fill your XP gauge. |
| `/fly <x> <y>` | Move to valid coordinates on the current map. |
| `/chgmap <map ID> <x> <y>` | Move to valid coordinates on another map. |
| `/find <character name>` | Locate/move to an online player; confirm destination before use. |
| `/mapdata <x> <y>` | Inspect map attributes, mask and altitude at a cell. |
| `/showaction` | Toggle action diagnostics. |
| `/player all` | Global player statistics; this branch additionally restricts account IDs to 100 or below. |
| `/player map` | Current-map player information; same account-ID restriction. |
| `/punish <0 or 1>` | 0 disables global cheat punishment; 1 enables it. |
| `/newbiemap <map ID> <on or off>` | `on` enables the newbie-map flag; another final token clears it. |
| `/lock <account ID>` | Ban an account. |
| `/unlock <account ID>` | Unban an account. For staff this branch takes precedence over the protection-lock command of the same name. |
| `/lockname <character name>` | Resolve and ban an online character's account. |
| `/unlockname <character name>` | Resolve and unban an online character's account. |
| `/arrest <character ID>` | Send a player to jail. Chinese alias: `/逮捕 <character ID>`. |
| `/arrestname <character name>` | Send an online named player to jail. |
| `/kickout <character name>` | Disconnect a player. |
| `/kickoutall` | Disconnect everyone and initiate server-stop handling; logins may be disabled. |
| `/broadcast <message>` | Server announcement. Chinese alias: `/千里传音 <message>`. Use `~` for spaces where required by the native parser. |
| `/reloadaction <action ID>` | Reload one database action. Zero reloads the whole action set and requires PM. |
| `/client` | Native client-manager operation with a fixed argument of 180; its detailed effect remains unverified. No target-name argument is consumed by this branch. |
| `/cheatwnd <argument 1> <argument 2>` | Sends native client control type 23; argument meaning remains unverified. |
| `/cmd <server command>` | Dispatch a raw native server-console command. Can affect the entire lab. Nested command vocabulary has not been recovered. |
| `/焰火` | Native self firework/effect branch. |
| `/焰火2 <effect name>` | Native named effect; token length is restricted to eight bytes. |
| `/查询 <target>` | Native relationship query with spouse/pair restrictions; not a general database query. |
| `/奖品` | Native prize handler; availability depends on server-side prize data. |
| `/web <URL>` | Client URL control, restricted to a specific recipient; not an ALLUSERS broadcast. |

## Additional PM branches

| Command | Effect / limits |
| --- | --- |
| `/queryid <character name>` | Query a named entity's ID/position on your current map. |
| `/QueryRole <role ID>` | Native role/entity diagnostics; detailed category output remains unverified. |
| `/statuslist <role ID>` | List native status information. |
| `/pro <profession ID>` | Change profession using this server's numeric profession IDs. |
| `/kickoutcheat <mask>` | Change the global cheat-disconnection bitmask; each bit selects a native cheat category. |
| `/action <action ID>` | Execute a database action chain as your character. Quest, item, account or map effects depend on that chain. |
| `/sp <amount>` | Set your stamina (native attribute 9). |
| `/awardmoney <amount>` | Award silver to yourself. |
| `/awarditem <item type ID>` | Award an item of a database type. Only one numeric argument was found; do not append Redux-style quality/socket arguments. |
| `/uplev <number>` | Native level handler. Precise set/add semantics remain unverified. |
| `/xp [<amount>]` | Set XP gauge, capped at 100; default is 100 when an amount is not supplied. |
| `/awardwskill <weapon type> <level>` | Award weapon proficiency. Correct spelling has `wskill`; see the full catalog for IDs and maximum levels. |
| `/awardmagic <magic type> <level>` | Award/advance a magic skill. See the full catalog for IDs and maximum stored levels. |
| `/superman` | Set four basic attributes to 500. This changes character progression. |
| `/setmaxplayer <count>` | Change maximum online players. |
| `/lotterytest <argument 1> <argument 2> <argument 3>` | Lottery test; three unsigned numeric arguments. Their exact meanings remain unverified. |
| `/reloadmagictype` | Rebuild native magic-type data. |
| `/reloadaction 0` | Reload the complete database action set. |

Protection-lock commands are resource-named (`setlock`, `unlock`, `clearlock`).
They protect player storage and are not staff-privilege grants. The staff
account-unban branch shadows `/unlock` as noted above. Do not mistake these for
commands to secure a production server.
Their argument forms are `/setlock <password>`, `/unlock <password>` and
`/clearlock <old password>`; staff `/unlock` follows the account-ID branch instead.

## Upgraded equipment

The [catalog](server-catalog.md#class-loadouts) lists physical and caster sets
for Trojan, Warrior, Archer, Water Taoist and Fire Taoist. `/awarditem` grants
the base Super item only. The generated `/action` grants use native action type
501, whose twelve optional parameters were recovered at `0x442a6a` and checked
against its assembly and item-schema field order:

```text
<durability> <maximum durability> <bound flag> <gem 1> <gem 2> <magic 1> <magic 2> <plus> <blessing> <HP enchantment> <anti-monster> <color>
0 0 0 13 13 0 0 12 7 255 0 3
```

Zero durability overrides preserve the native item-type defaults. The physical
example sets two Super Dragon Gems; caster actions use `3 3` for two Super
Phoenix Gems. Empty sockets would use `255 255`. Plus, blessing and HP values
are the requested lab grants, not additional `/awarditem` arguments. The native
item factory performs creation and checksum updates; no raw `cq_item` inserts
are used. Actions create one inventory item and do not equip it or bypass level,
profession, attribute or proficiency requirements.

Install the repository's generated `tools/server-lab/admin-equipment.sql` into
the prepared guest using the scoped helper:

```powershell
./scripts/windows/control-private-vm.ps1 -Action NativeEquipment
```

Then, as Test[PM], reload the action table once and run the desired catalog
command, for example the upgraded physical blade:

```text
/reloadaction 0
/action 1900000820
```

The installer checks the exact lab/database/character identity, validates every
grant row and target item, refuses action-ID or incoming-link collisions,
backs up the reserved action range, and verifies every inserted row. Repeating
installation accepts only already-identical rows. It never grants items itself.
Reserved IDs are `1900000000 + family * 2` (physical) and the following ID
(caster). These IDs are private-lab additions, not original TQ commands/data.
The layouts are statically verified; upgraded item creation has not been tested
by granting gear to the owner's character.
The catalog's `+12 data` column identifies matching native addition-table keys;
shared one-/two-handed weapon keys are labeled as candidates. Exact stat-bonus
resolution for those grouped keys still needs a live item check. Displaying a
plus level alone does not prove that every bonus stat has been applied.

The current prepared VM has **72 grant actions installed and read-back verified**.
No items were granted. Run `/reloadaction 0` after login before using these new
actions, or restart through the maintained native-server helper.

## Regenerating the catalog

Use the repository's existing Rust and `preservation-co-server-lab:bookworm`
images (see [server lab setup](server-lab.md)). These commands copy the prepared
database into a disposable network-isolated Wine container, query the copy and
run the Rust catalog generator. They do not connect to or change the live VM:

```powershell
./scripts/windows/server-catalog.ps1 -PreparedLab private-validation/server-lab/native01 -OutputDirectory private-validation/admin-catalog/new-export
```

```sh
bash scripts/linux/server-catalog.sh private-validation/server-lab/native01 private-validation/admin-catalog/new-export
```

Outputs are `catalog.md`, `catalog.sql` and the native TSV evidence in the new
directory. Existing output directories are refused to preserve evidence. After
review, copy Markdown to `docs/server-catalog.md` and SQL to
`tools/server-lab/admin-equipment.sql`. The Rust command alone is:

```text
client-tools admin-catalog <repository> <export directory> <new Markdown path>
```

Its SQL output uses the same path with `.sql`. The catalog intersects the native
628 magic records with the original client's indexed 1,584-byte magic records,
and intersects equipment IDs with the decrypted original item table. It rejects
unexpected binary sizes/index keys and grant IDs already used by native actions
or their links. Highest-level equipment selection is reproducible by family,
required level, Super quality digit and type-ID tie break; it is not a later-patch
item list. One client earrings label is untranslated and is explicitly marked.

Account-ban/unban branches send account-server IPC. The current Rust account
fixture logs incoming post-registration IPC but does not implement ban state;
`lock`, `unlock`, `lockname` and `unlockname` are recovered native commands,
not verified working bans in this fixture.

## Maintenance and recovery

`scripts/windows/control-private-vm.ps1 -Action NativePm` runs the scoped
character maintenance helper, disconnects only the prepared client, waits for
logout/save, backs up the exact row with native mysqldump, then conditionally
renames the existing admin character. Account ID and character ID stay stable.
The row backup and `rename.json` are in guest `maintenance-*` directories.

The English patch has its own checkpoint, table/resource backups and guarded
pre/post checks. See [English localization](server-english.md). An English patch
does not make untested administrative commands safe or certify quest parity.

The owner's character was found in native cheat prison (map 6002), with zero PK
points. The recorded reason and verifier path are documented in
[the prison investigation](server-prison.md). Renaming a character to PM does
not reset an already-saved prison location. On the owner's subsequent request,
the rescue helper backed up the character row, saved map 1002 at 430,380 and
disabled the native punishment flag with read-back verification. Level 7,
silver 1603 and PK 0 were preserved. The setting is reapplied by the prepared
startup helper; original executable bytes are unchanged. See the prison guide
for the scope of this workaround.

The command strings above were cross-checked against the native dispatcher's
assembly, not just a string inventory. Private `commands.asm` and the token
audit are under `private-validation/rea-server/7.0.0/`. Some argument/effect
details remain explicitly unverified; the `/cmd` console's nested vocabulary
is a separate dispatcher and is not claimed complete here.
