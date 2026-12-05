# Original 5065 reference hook

This Rust hook is a development aid for running the original 32-bit 5065 client
beside the supplied native server in the isolated Windows 8.1 VM. The owner
explicitly requires the original Flash login, dynamic server selection,
character creation and loading pages to remain in use. The hook does not skip
those pages or replace their native host callbacks. The separate Rust game
rewrite continues to implement its own screens without Flash.

The imported 5721 hook combines routing with packet-1542 password translation,
client-specific UI fixes and a separate launcher bridge. Only its routing and
verified-loader design informed this implementation. The 5065 fixture already
accepts the original packet-1051 password; no password capture, packet rewriting,
encryption changes, login bypass or 5721 memory offsets belong in this hook.
Server-side account validation remains in the existing lab fixture.

## Scope and checks

Source lives in tools/reference-hook, with no external Rust dependencies. It
uses the same Docker Rust 1.77.2 x86 toolchain as legacy-account because the
reference OS predates Rust's current Windows baseline. The rewritten game stays
on its normal toolchain.

The launcher accepts only a prepared ConquerLab client directory. It holds
read-only file locks and checks the frozen SHA-256 identities before starting:

| File | SHA-256 | connect import RVA |
| --- | --- | --- |
| Conquer.exe | 97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89 | 0x1267b0 |
| Net.dll | 89fc6bd533530684aca82dee5748ccea06bc0918986e057e6e158505a49fb3b0 | 0x1039c |

The bounded PE32 reader discovers imports by name or Winsock ordinal 4; the
table documents the observed result, rather than hard-coded patch addresses.
The launcher loads its own rebuilt DLL only into its newly created process.
It resolves LoadLibraryW relative to its actual owning module in that process,
checks the loaded DLL path and existing Winsock pointers, then replaces aligned
import slots and restores their memory protection. Failure closes only that new
process. There is no arbitrary PID attachment or persistent installation.

Conquer.exe supplies a Winsock path itself. Net.dll is patched only if it is
already loaded; its presence on disk does not establish that the running client
uses it. This version does not intercept future DLL loads or dynamically
resolved socket functions. Such paths need evidence before extending the hook.

The DLL redirects IPv4 account connect calls on exactly 9958 to 127.0.0.1,
preserving the port and the caller's sockaddr. The game endpoint on 5816 remains
the address supplied by the account redirect, currently 10.50.65.2. Other ports/
families pass through. Default mode replaces only connect. Optional diagnostic
mode also observes send/recv/closesocket through verified imports, without
reading or changing payload bytes. It installs nothing
from DllMain and does not patch executable code or the Flash/self-IP checks.
The implementation follows Microsoft's [PE import layout](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format)
and [remote thread API](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createremotethread).

## Build and test

From the repository root on Windows:

```powershell
./scripts/windows/reference-hook.ps1 -BuildImage
./dist/tools/windows-x86/reference-hook/reference-launcher.exe --smoke
```

On Linux, including Debian/Ubuntu, Fedora, Arch and Bazzite:

```sh
bash scripts/linux/reference-hook.sh --build-image
```

The Linux script cross-builds the Windows reference tools; native Linux game
development continues through the ordinary verify/run scripts. Hyper-V staging
requires a Windows host. Build outputs are ignored dist/tools/windows-x86/reference-hook/.

Five portable tests check account-only routing, source-buffer preservation,
game pass-through, malformed PE handling and named/ordinal diagnostic imports.
The Windows --smoke test starts only its own synthetic
child, installs the real hook, verifies account routing and game pass-through,
and compares byte-exact streams. It also checks game-only counters, peek handling
and Winsock error preservation. It requires free loopback ports 9958 and 5816, so run it on
the host before guest staging, where the native services already own those ports.
This test does not prove original-client/server interoperability.

## Use in the prepared VM

The native server must already be ready as described in
[the reference session](reference-session.md). From administrator Windows
PowerShell 5.1 on the host:

```powershell
./scripts/windows/stage-reference-hook.ps1
./scripts/windows/control-private-vm.ps1 -Action ReferenceHook
./scripts/windows/control-private-vm.ps1 -Action Capture
./scripts/windows/control-private-vm.ps1 -Action HookStatus
# Optional counter-only trial; original pages remain active:
./scripts/windows/control-private-vm.ps1 -Action ReferenceTrace
# Only when a bounded native greeting probe is needed:
./scripts/windows/control-private-vm.ps1 -Action GameProbe
```

Each transfer gets a new guest directory and hash metadata. The guest helper
checks the payload and loopback listeners, preserves Server.dat, retains all
11 groups/84 servers and changes only endpoint IP values in the disposable copy.
It uses TEST-NET address 192.0.2.1 as a placeholder because the original login
rejects loopback and its own hostname-resolved addresses. The hook routes the
account socket to loopback; the game socket uses the native private address.
No route to TEST-NET or Internet access is added.
Only Lab5065 is supported by the lab account fixture; the preserved other server
tiles do not connect to public services through this routing profile.

The original pages still collect admin/admin and initiate the login. A successful
hook installation is separate from password acceptance, character creation, GM
permission and a world session. Keep those outcomes distinct in session notes.

The guest hook directory contains session.log and Server.dat.before-hook; the
host records its location in private-validation/hyper-v/win81/interactive/hook-transfer.json.
On preparation failure the helper restores Server.dat. After a successful trial,
close the prepared client before restoring that backup to its Server.dat path
and restore its desktop shortcut to Conquer.exe blacknull. No server restart is
needed to undo the routing hook; closing the process unloads it.

## Observed result

The Windows host smoke test passed, and the rebuilt DLL loaded successfully in
Win8.1Pro32bit, replacing the original Conquer.exe connect import. Net.dll was
not loaded and was not forced into the process. The original splash and sound
warning remained visible. After the warning was dismissed, the owner reported
using the original login page and clicking Login; loading then remained stuck
for over 30 seconds and the owner closed the client. This establishes preserved
page flow through login into loading, not successful game-server entry. Creation,
world entry and GM permission remain unverified. Investigate the account/game
handoff separately rather than adding a page bypass to this hook.

The subsequent native account log confirmed packet 1051, length 52, accepted
admin credentials for account ID 3, and a redirect to 10.50.65.2:5816. The hook
routes the Conquer.exe game connect on that port to loopback. This verifies
native account authentication.

### Loading-stall correction and playable session

Counter-only diagnostics showed an established loopback game connection with
zero received bytes and repeated WSAEWOULDBLOCK. A bounded comparison probe timed
out reading 127.0.0.1:5816 but immediately received a 337-byte greeting from
10.50.65.2:5816. NPC communication also uses loopback in this server; a TCP
connection alone was insufficient to identify a usable game endpoint. The hook
was corrected to redirect account login only and preserve the game redirect.
No encryption or page bypass was needed for this correction.

The owner's subsequent recording 2026-11-30 041437 shows profession/body/name
selection, creation of Test (small male Trojan), a successful creation message
requiring re-login, then world entry and later TwinCity with NPCs, movement,
settings and a shop. See [recording evidence](login-ui-reference.md#owner-recordings)
for hashes and approximate timeline. This supersedes the earlier loading-stall
limit for the native setup. GM permission, exact protocol vectors, broad gameplay
coverage and Rust-rewrite networking remain separate unfinished work.

### Counter-only diagnostics

reference-launcher --trace-client monitors only its own new client for up to
120 seconds, writing game-trace-PID.log beside its DLL. The fixed 64-byte atomic
snapshot records connect results, sends/receives, accepted/consumed byte counts,
first received chunk size and closes. Authentication payloads and game payloads
are never read by this diagnostic code. MSG_PEEK does not count as consumed data;
failed and partial calls retain Winsock's result/error. Counter samples may span
concurrent calls and are observational, rather than packet captures.

An explicitly selected `--capture-client` mode now records bounded, encrypted
game-socket bytes in an append-only journal. Account payloads remain excluded,
and ordinary `--client` / `--trace-client` modes do not enable that journal.
See [the protocol guide](protocol.md) for format, limits, transfer commands and
the unsuccessful actual capture attempt. The current owner preference is
offline REA investigation before further automated original-client sessions.

The ordinary desktop shortcut uses --client. To inspect counters behind the
original full-screen loading surface, use TaskSwitch before HookStatus when
necessary; all input remains scoped to the named VM. A completed monitor leaves
the original client running. Do not interrupt the owner's active gameplay for
status collection.
