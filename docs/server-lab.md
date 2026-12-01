# Original-server compatibility lab

The default preparation now uses the [repo SQL baseline](../server/README.md)
when its manifest/payload are available. That baseline preserves the requested
English content, reviewed monster names and captured player/inventory state.
For an historical database comparison, Windows `server-lab.ps1 -Action Prepare`
accepts `-OriginalDatabase`; Linux `server-lab.sh prepare` accepts `--original-db`.
The Rust command's equivalent is `prepare-server-lab ... --original-db`.
Frozen imported inputs are preserved in both modes.

Stage 2 uses the supplied server as a candidate behavioral reference. It does
not make it a production server, and a running process does not establish 5065
wire compatibility. The Rust game remains offline until networking is implemented.

See [the reference-session purpose and current native-VM workflow](reference-session.md)
for the owner-requested same-VM experiment and updated admin/admin GM fixture.
The Docker startup profile below is a diagnostic alternative. Original-client
account authentication, character creation and a native session reaching TwinCity
have now been observed using the corrected routing hook. GM permission and
complete protocol/gameplay coverage remain unverified. See the
[owner's recordings](login-ui-reference.md#owner-recordings).

## Identified inputs

The imported bundle is `references/conquer/TQServer`: **1,173 files**, totaling
**451,779,091 bytes**. The preparation tool copies and hashes every file, compares
the copy against its source, then changes only the copied connection settings.
It records the original file identities in the private lab's source-manifest.json.
The measured source-manifest SHA-256 is
`92efc5c13c6e2ccdc872590834e3e3ca0d51d5e81f3ebf36eeda3bd85bdebafe`.
The original external installation and imported reference tree are not executed
or modified by the harness.

| Component | Identified build | SHA-256 |
| --- | --- | --- |
| GameServer/MsgServer.exe | PE x86; Windows version resource 2007,1210,0,123 | `38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351` |
| GameServer/NpcServer.exe | PE x86; Windows version resource 2007,1210,0,123 | `6d2761ac6a5b27756cdeaa610c4edb42db583374a1df118be3c06b7fd7c48dd5` |
| AccServer/TQAccServer.dll | Managed emulated account replacement; netcoreapp3.1 | `5d5a6e909503ca63986e4c8dde4da31ca55725f90de18b4926d98c344625a3d9` |
| MYSQL/bin/mysqld-nt.exe | PE x86; runtime SELECT VERSION() reports 4.0.17-nt | `19e80afd45d80f8b21638326eedbba9c9a51a26eef3b0a6cac219873bbc21dc4` |

MsgServer's window/log identifies **Apr 19 2008 02:52:41** and NpcServer identifies
**Apr 19 2008 02:52:18**. Resource versions, embedded build dates and client patch
numbers are different identifiers. None alone proves the server implements the
entire protocol/behavior of our frozen 5065 client.

The account DLL identifies itself as “Emulated TQ Account Server.” It is not an
original native TQ account service. The supplied x64 TQAccServer.exe is its .NET
app host; the game/NPC/database processes are x86. Preserve this distinction when
attributing authentication behavior or comparing COPS/Redux/loader encryption.
The Rust inspector reports PE machine IDs and candidate fixed-version signatures;
the resource versions above were also checked with Windows FileVersionInfo.

## Commands

### Shared interactive test account

The owner now requests username **admin**, password **admin**, with GM access;
this supersedes test/test. Provision it only in the disposable
lab database/account service, preserve unrelated accounts, and verify a real
login before reporting it ready. This is a requested fixture, not an account
already verified for playable GM access. The account table has a 16-byte password
column; determine the account replacement's actual authentication behavior
before choosing its stored representation. Do not infer it from the schema.

The existing GameServer shell.ini LOGINNAME/PASSWORD test/test values identify
the server-to-account-service connection; they do not create this player account.
The current network-none Docker profile cannot be reached from the Windows VM.
Record the eventual isolated connection instructions alongside account readiness.

Windows PowerShell:

```powershell
./scripts/windows/server-lab.ps1 -Action Inspect
./scripts/windows/server-lab.ps1 -Action Image
./scripts/windows/server-lab.ps1 -Action Prepare -LabPath private-validation/server-lab/my-run
./scripts/windows/server-lab.ps1 -Action Observe -LabPath private-validation/server-lab/my-run
# Optional original-client working copy and isolated launch observation:
./scripts/windows/server-lab.ps1 -Action PrepareClient -LabPath private-validation/server-lab/my-run
./scripts/windows/server-lab.ps1 -Action ObserveClient -LabPath private-validation/server-lab/my-run
```

Linux Bash (Debian/Ubuntu/Fedora/Arch/Bazzite):

```sh
bash scripts/linux/server-lab.sh inspect
bash scripts/linux/server-lab.sh image
bash scripts/linux/server-lab.sh prepare --lab private-validation/server-lab/my-run
bash scripts/linux/server-lab.sh observe --lab private-validation/server-lab/my-run
bash scripts/linux/server-lab.sh prepare-client --lab private-validation/server-lab/my-run
bash scripts/linux/server-lab.sh observe-client --lab private-validation/server-lab/my-run
```

Prepare requires a **new** destination under private-validation; it refuses to
overwrite an existing lab. The wrappers build client-tools inside Docker/Podman
and run the Rust copy/inspection logic natively. Direct commands are
`client-tools inspect-server <repo>` and
`client-tools prepare-server-lab <repo> <new-lab-directory>`.
Neither command starts services. Ordinary verify/test commands do not start them.

PrepareClient / prepare-client verifies assets/5065 against the frozen manifest,
copies all files, verifies that copy again and changes only its Server.dat. It
preserves all 11 groups and 84 server entries, ordering, counts, pictures and hints;
all declared endpoints are redirected to loopback and Group1/Server1 is labeled
Lab5065 to match the isolated account service. Other server labels remain original.
It refuses to overwrite an existing client copy. ConfigureClient / configure-client
can restore this hierarchy from the frozen Server.dat in an already verified lab
without recopying assets; it verifies the source-file identity/provenance first.
The binary and loader are not patched; no loader is used. ObserveClient launches
Conquer.exe with its observed blacknull argument inside the same network namespace
and saves an isolated desktop image/log. It does not claim a login succeeded.

### Loopback is a startup-only profile

The owner attempted test/test at the live login screen and received resource
10012: "Failed to open the Server.dat file. Please reinstall the game." That
message is also used for endpoint validation, so it does not establish file
absence or corruption. For the frozen Conquer.exe hash above, disassembly shows
the login path at 0x43201b calling 0x432d10; its 0x432d6c helper calls the Winsock
ordinal-11 IPv4 conversion import, then rejects addresses whose first octet is
127. A true result routes to resource 10012 at 0x432028. Other branches use the
same message; runtime confirmation with a private endpoint remains pending.

Our prepared Server.dat uses 127.0.0.1, so this is a known incompatibility in our
initial startup configuration. Also, loopback in the client VM refers to that
VM, not the separate Docker container. No server is running inside the guest.
Do not patch out the client check or expose recovery-mode services on a home LAN
to work around it. The interactive test needs an explicit isolated private
network and reachable account/game services on non-loopback addresses.

ConfigureClient now accepts an explicit RFC1918 IPv4 endpoint while preserving
the complete server hierarchy. This changes only the disposable client config;
it does not assign an address, connect a VM, publish ports or configure services:

```powershell
# Example only: first provision the isolated network and services at this address.
./scripts/windows/server-lab.ps1 -Action ConfigureClient -LabPath private-validation/server-lab/my-run -ClientAddress 10.50.65.2
```

```sh
bash scripts/linux/server-lab.sh configure-client --lab private-validation/server-lab/my-run --client-address 10.50.65.2
```

Explicit public/loopback/invalid addresses are rejected. Without the option,
the startup-only loopback profile is retained with a warning and provenance
metadata marking the original client's loopback rejection. The live VM retains
its original transferred payload until a real reachable endpoint is provisioned;
the illustrative address is not a running server.

Observe explicitly starts copied binaries, captures startup evidence and stops
them. A TCP listener on the game port is a readiness check, not a successful login.
`Hold` / `hold` retains a ready lab until interrupted; it does not publish ports.
Do not start two containers against the same lab directory simultaneously.

## Isolation and runtime differences

- The server image is built from tools/server-lab/Dockerfile. It contains Wine,
  .NET, Xvfb and desktop diagnostics; it does not contain the supplied server or
  database. The runtime mounts only the prepared lab, never assets/5065 or the
  source reference directories. Scripts live in scripts/windows and scripts/linux.
  Linux launch preserves host UID ownership, including rootless Podman keep-id,
  and uses the shared SELinux mount label where enforcing.
- Both wrappers enforce `--network none`, no published ports, all Linux
  capabilities dropped, no-new-privileges and CPU/memory/process limits. The entry
  script also rejects a network namespace containing an interface other than lo.
  MySQL and account listeners bind loopback. MsgServer was observed binding
  **0.0.0.0:5816** despite the copied config's loopback address; with only lo in
  this namespace it is still unreachable externally. A native Windows client cannot connect to
  this profile; it is an isolated startup/schema environment.
- At startup the prepared server is copied to /tmp/server inside the container.
  Legacy Wine map loading issues many small reads; doing those against a Windows
  bind mount delayed world initialization. Runtime changes are temporary; schema,
  listener/process observations, desktop images and server logs are exported to
  the lab's unique logs/attempt-* directory. A fresh preparation remains the
  cleanest repeatability check.
  Optional original-client startup uses the already prepared disposable client/
  working copy directly; that private copy can acquire logs/settings. Frozen
  assets/5065 is never mounted. Wine uses a virtual desktop and software OpenGL;
  this is not a native Windows rendering or performance reference.
- The bundled **MySQL 4.0.17** reads its copied MyISAM tables directly. The startup
  profile disables InnoDB and uses skip-grant-tables for private recovery/inspection
  only. Do not substitute the installed MySQL 5.7 image against the old data
  directory or expose this recovery profile to another network.
- The account DLL requests .NET Core 3.1. The harness runs that unchanged DLL on
  Linux **.NET 8.0.34** with Major roll-forward. This is an observed compatibility
  workaround, not verification of its intended Windows/.NET 3.1 environment.
  It also supplies its Windows-style config filename in an ephemeral Linux scratch
  directory and a private PTY for Console.ReadKey; it does not patch the DLL.
- Only copied shell.ini, config.ini and account config.json are rewritten by
  preparation: loopback addresses, matching Lab5065 server name, local DB settings
  and a scratch logging path. The INI writer retains other bytes, comments and
  line endings, including the original legacy text encoding. It fails if a
  requested key is missing or duplicated.

## Evidence and repeatability

Each prepared lab contains:

| File/directory | Role |
| --- | --- |
| source-manifest.json | Sorted source paths, byte lengths and SHA-256, before configuration changes |
| server-inspection.json | Critical binary identities, architecture/version candidates, account runtime and table-definition count |
| PREPARED.json | Preparation completion marker, intentional config mutations and runtime/isolation caveats |
| server/ | Verified copy with explicit lab configuration; not a distributable server package |
| client/ and CLIENT-PREPARED.json | Optional verified original-client working copy and provenance/config-mutation record |
| logs/attempt-*/ | Each startup attempt's evidence, kept independently |

The startup evidence includes mysql-version.txt, database-tables.txt and
**cq-schema.sql**, exported with mysqldump --no-data. All **90 table definitions**
were retrieved. No account/player rows are exported by these inspection queries.
The initial 66,575-byte schema fixture SHA-256 is
`96a86224416fef160efdf55e279f28629845fde9d29c2877af3f641eb95bcf0b`.
Later attempts also export numeric server-map metadata in server-maps.tsv without
exporting player names or accounts.
Schema/default encodings remain original bytes; do not assume UTF-8 when adapting
readers. Server/account logs and the bundled database may contain private records,
so keep all raw evidence local and outside source packages.

These verified source snapshots and schema exports are the initial reproducible
data fixtures for Rust work. Keep their hashes with a run record. Packet/replay
fixtures require stage-3 captures; no gameplay or cipher vector is inferred from
successful schema inspection. Config rewriting and malformed-PE handling have
synthetic Rust regression tests and do not require proprietary inputs.

<!-- STARTUP-RESULT -->
On 2026-11-29, run02/logs/attempt-7Pumh348 passed the game-port readiness check.
MySQL answered queries and the account replacement listened on 9865/9958.
MsgServer opened 5816 and logged initialization complete, NPC server login OK and
account server login OK. NpcServer logged game-server login OK. The game log
reports 202 map loads in group 0; this is not a distinct map-ID count or a claim
of matching the client's 153 catalog IDs.
No original-client login or world session has been verified.
<!-- /STARTUP-RESULT -->

The initial logs also report a WorldKernel CHECKF(pRes) assertion and a missing
verify.dat. Those attempts progressed beyond the messages to initialization and
login success. Keep them as open observations; do not invent the file or patch
out checks. The account IPC log's Version 40001 is an IPC field; do not label it
the original-client patch number.
The readiness command fails if port 5816 does not listen within its bounded wait.

Workspace tests (59 total), formatting, Clippy and Windows MSVC type checking
passed for this tooling. Windows preparation and Docker startup were exercised;
native Linux wrappers have syntax/help coverage, not a full Podman/SELinux test.

The subsequent run02/logs/attempt-ErnP0xox observation also launched the verified
original-client copy. Its captured desktop reports a Direct3D initialization error
before a usable login screen. This Wine/software-display result is **not** a
successful original-client login, creation sequence or 5065 protocol comparison.
The follow-up attempt-iGTmUFJc used forced llvmpipe and a Wine virtual desktop;
it captured an empty desktop with original processes still present and COM/WMI
errors in the log, not a usable login. The client-side graphics/host-runtime
environment remains unresolved; no binary checks or graphics checks were patched out.
The same run retrieved 202 numeric map-metadata rows; these are database records,
not a claim that all are distinct client content files or visually verified maps.

## Production foundation and next gate

Native Windows and Hyper-V reference experiments are documented in
[original-client desktop research](original-client-vm.md). A working desktop,
enabled Direct3D features or successful payload transfer does not establish an
original-client login. The VM remains disconnected from this network-none lab.

Use this build only as an isolated **candidate** 5065 oracle. Its account service
is emulated, its database/runtime are legacy and its exact client protocol remains
unverified. No production server foundation has been certified or deployed.
Keep the Rust session/transport boundary replaceable; modern production security
remains stage 14, after audio/environmental fidelity.

Before calling the environment an original-client comparison session, record:

1. The server and frozen-client manifest hashes, actual runtime/image versions,
   configuration changes and startup/readiness evidence.
2. An explicit host-access profile or an original client inside the same isolated
   environment. Do not remove network isolation or use host networking as an
   incidental workaround. Any future published ports must bind only to host loopback.
3. Matching login, character selection/creation and Twin City entry with the
   original client, followed by a second actor, movement and a portal. Use a
   disposable working client copy, not the frozen asset installation.
4. Sanitized packet/state captures for the [compatibility cases](compatibility-target.md).
   Attribute account-emulator behavior separately from original game-server behavior.

These original-session and packet checks lead into stage 3; server startup and
packet compatibility remain separate results.
