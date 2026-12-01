# Native character prison investigation

The owner asked to stop further English-dialog tests and investigate why the
character was sent to prison. The following is a read-only investigation of
the supplied native server in Win8.1Pro32bit. No teleport, character edit,
punishment toggle or forged verification response was performed.

## Recorded incident

The native server log `GameServer/gmlog/cheater 2026-11-29.log` records:

```text
cheater[Test] found: verify data failed. account id=[3]
```

Its appended **guest-log timestamp** is November 29, 2026, 18:26:34. Do not
silently convert that timestamp to host time: host/guest clocks differ in
these reference captures. The character was still named `Test` at the time;
this predates the GM/PM rename and English text patch.

The read-only native MySQL report observed:

| Field | Value |
| --- | --- |
| Account ID | 3 |
| Character ID | 4983955 |
| Current character name | Test[PM] |
| Level | 7 |
| PK points | 0 |
| Saved map | 6002 |
| Saved coordinates at inspection | 30,76 |
| Map name GBK HEX | CDE2B9D2BCE0D3FC |
| Decoded map name | 外挂监狱 (cheat/bot prison) |

The live game-server working directory is missing `verify.dat`; the imported
TQ server and prepared copy also contain no such file. The native verifier loads
its request/expected-value table from that file. With an empty table it returns
zero request data, so the request sender sends nothing, but the verification
timer is still armed. Its expiry reaches the recorded failure/prison handler.
This explains a false verification failure caused by an incomplete server setup.
It does not establish deliberate cheating by the player.

Private screenshots containing the SQL/log evidence:

- `private-validation/hyper-v/win81/vm-desktop-17eb887740a345d4a54699139ccef942.raw.png`
- `private-validation/hyper-v/win81/vm-desktop-e07bf6fe7f5d4d6eacde889a830ef503.raw.png`
- `private-validation/hyper-v/win81/vm-desktop-cfa031c08dc94f04ba0fe9f0f44be603.raw.png`
  additionally confirms `verify.dat exists=False; bytes=0; complete records=0`.

## Native execution path

Analysis targets MsgServer SHA-256
`38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351`.
REA 7.0.0/Ghidra evidence and an assembly cross-check are kept under
`private-validation/rea-server/7.0.0/`.

| Address | Observed role |
| --- | --- |
| `0x40b85e` | Loads 16-byte records from `verify.dat` into the native verification table. |
| `0x40b8cf` | Selects a request and expected value; an empty table leaves all outputs zero. |
| `0x41370a` | Tests whether the character is already on map 6002. This is **not** the data verifier. |
| `0x413ccc` | Decides whether to issue verification; GM/PM characters and characters already in cheat prison are exempt. |
| `0x413d0f` | Builds/sends the verification request, including data-action value 128; zero request data skips sending it. |
| `0x45fe10` | Initializes the verification object and its request/failure timers. |
| `0x45fe87` | Runs the request/retry and failure timers; an expired failure timer reaches `0x413dc5`. |
| `0x413dc5` | When punishment is enabled, logs the recorded verification failure and invokes the prison transfer. |
| `0x41cdf1` | Performs the map transfer and related notification. |

The rejection is therefore on a timed native client-verification path with a
missing server-side input. Do not relabel it as a database `chk_sum` failure,
a PK penalty, a speed-hack subtype or a translation error. Restoring verification
for ordinary players requires the correct matching `verify.dat` and a separate
protocol check; an arbitrary replacement file is not a verified repair.

The ordinary-player failure happened before the staff rename. PM exemption
prevents new verification requests on this path, but it does not rewrite the
persisted map. The native staff command to return to Twin City is:

```text
/chgmap 1002 430 380
```

The initial investigation was read-only. On the owner's subsequent explicit
request, `NativeRescue` disconnected only the prepared client, waited for logout,
backed up the exact character row and saved Test[PM] on map 1002 at 430,380.
Read-back confirmed level 7, silver 1603 and PK 0 were preserved.

The same authorized maintenance disabled global native cheat punishment and
verified the flag read back as 0. `guest-native-settings.ps1` checks the original
MsgServer hash, recorded process path/start time and image base before changing
the writable data byte at RVA `0xf74e7`, the flag used by `/punish`. It writes a
private result record and `native-lab-settings.json`; `guest-native-server.ps1`
reapplies that explicit setting on startup through the maintained `NativeServer`
entry point. No executable on disk was patched. The owner may still change the
runtime flag with `/punish <0 or 1>`.

This is the requested private-lab workaround, not a repair of missing
`verify.dat`, a removal of every jail/PK mechanic or production anti-cheat.
Restore proper matching verification data before attempting original enforcement
parity. The rescue backup and results are in guest `rescue-*` directories.

## Desktop startup in the prepared VM

Use **Lab Server** on the Windows 8.1 VM desktop, accept its administrator
prompt, and wait for `Lab Server READY`. Then use the existing **Lab Client**
shortcut. Starting `MsgServer.exe` directly skips this setup. The launcher
reuses verified lab processes and starts missing services in dependency order;
it rejects unrelated or duplicate instances instead of terminating them. If the complete lab is already
running, it checks its endpoints and reapplies the requested punishment setting.

The same-VM account route retains the hook's TEST-NET server-list placeholders,
loopback account listener and native game redirect to `10.50.65.2:5816`.
Putting the VM's own IP into Server.dat triggers the original client's self-IP
guard. Group/server entries remain dynamic. Preparation changes only the IP
fields when needed, saving the preceding file first. The client is not launched
or disconnected by this server shortcut.

Install or refresh from an administrator Windows PowerShell on the host:

```powershell
./scripts/windows/stage-server-shortcut.ps1
```

The stager verifies the named running VM and its internal switch, transfers
versioned helpers and their hash profile, and creates the guest's public desktop
shortcut. Logs and readiness results live beside the prepared guest server as
`desktop-server.log` and `desktop-server-status.json`. It retains existing SQL
player data; normal startup does not import the baseline again or reset stats,
items, CPs or VIP. The memory flag is applied before startup completes and is
read back after all services are ready. This is a Windows/Hyper-V helper; Linux
server/container entry points remain documented in server-lab.md.

The separate `guest-native-vip.ps1 -Apply` helper performs the owner's one-time
VIP 6 update for account 3 / Test[PM], after checking identities and backing up
the account row. It changes only `cq.account.VIP` and verifies the result. It is
not called by Lab Server. Database VIP is distinct from name-based PM access;
VIP interface/benefit behavior in this historical server is not established by
the database update alone. The Rust lab account fixture does not read this
database field; its admission string remains the previously tested `6 0`, whose
fields must not be relabeled as VIP without native evidence. The official
[patch 5072 preview](https://co.99.com/content/2008-11-10/20081110181059016.shtml)
introduced the in-game VIP system and explicitly lists level 6. That is later
than this 5065 target. Saving VIP=6 is an account database update, not an
implementation of those later in-game privileges. Preserve the 5065 target;
do not insert guessed VIP packet fields or import later-patch features silently.

The December 1 guest check backed up account 3 and read VIP back as 6 (previously
0). Desktop startup recovered a missing game service while retaining the other
three, then a subsequent launch with all four running reported `Lab Server
READY`, routing ready and punishment verified OFF. The readiness account check
parses the historical ZEROFILL ID `0003` numerically. These checks establish
startup readiness; they do not replace a new end-to-end client login test.

That initial readiness check missed an inactive NpcServer process. The updated
launcher additionally requires a verified creature-to-game TCP connection using
`guest-native-creatures.ps1`; it restarts only that exact service if disconnected
and retains its preceding logs/runtime metadata. It fails instead of reporting
READY if reconnection does not succeed. See [creature diagnostics](monster-names.md).

## Read-only diagnostics

From administrator Windows PowerShell, with the prepared VM desktop available:

```powershell
./scripts/windows/control-private-vm.ps1 -Action NativeReport
./scripts/windows/control-private-vm.ps1 -Action NativeReport -Page 1
```

Page 0 shows character/map state and matching enforcement lines. Page 1 shows
recent matching lines; page 2 lists inspected log files; page 3 focuses on
GM/crime logs. The guest helper validates the native MySQL identity and admin
fixture, selects explicit non-secret fields and reads bounded log files with
sharing enabled. It writes a private JSON report beside the prepared server.
It does not start a dialog test or change database rows.
