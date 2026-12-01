# Why the original client and server are being run

This is a development reference lab for the Rust rewrite. Its purpose is to
observe the supplied original client's appearance, input, timing and transitions,
then implement equivalent native Rust behavior without embedding Flash.

Login, the dynamic Server.dat hierarchy, character creation, loading/re-login,
and a native session reaching TwinCity have now been observed. The supplied
recordings also show movement, NPC dialogs and a shop. These are original-client
reference observations; the rewritten executable remains an offline scene.
Going past login requires a compatible server. Static SWF inspection supplies
artwork/ActionScript evidence but cannot certify the complete native-host flow.
Keep lab work tied to these observations; operating a legacy server is not the
rewrite's primary deliverable.

## Current account request

The owner changed the requested fixture from test/test to **admin/admin**, with
GM access. Only the requested account is provisioned in disposable databases.
Existing rows are backed up before changing that account's password. Do not
report GM access as verified until a character reaches the native game and its
permission check is exercised.

Disassembly of the supplied MsgServer.exe at 0x42668f checks character-name
markers [GM] and [PM]; the adjacent 0x4266c7 routine checks [PM]. These observations
guide the fixture, rather than an assumed emulator authority column. GM
configuration and successful authenticated play remain separate results.

## Native server beside the client

The owner requested moving the server into Win8.1Pro32bit to eliminate Wine and
TCP forwarding from the compatibility test. Client and server use the VM's own
private IPv4 address **10.50.65.2**. The original login rejects both 127.x.x.x
and its own hostname-resolved IPs, so putting that address in Server.dat does
not complete the same-VM setup. Use the [Rust reference hook](reference-hook.md)
for local routing while retaining the original Flash pages. MySQL and account
IPC use guest loopback. The VM stays on the host-only
Hyper-V switch, without an Internet gateway. No Windows services are installed.

Prepare a fresh server copy, build the native account helper, and create its
private transfer payload from the repository root:

```powershell
./dist/tools/windows-x64/client-tools.exe prepare-server-lab . private-validation/server-lab/native01
./scripts/windows/legacy-account.ps1 -BuildImage
./scripts/windows/native-server.ps1 -Action Prepare
```

Run these Hyper-V operations in administrator Windows PowerShell 5.1, after the
private VM network has been prepared:

```powershell
./scripts/windows/native-server.ps1 -Action Stage
./scripts/windows/control-private-vm.ps1 -Action NativeServer
./scripts/windows/control-private-vm.ps1 -Action Capture
```

Preparation checks ZIP entries against all 1,173 prepared source paths and bytes,
including recovery of a completed ZIP whose metadata write was interrupted.
Staging saves a new VM checkpoint, transfers files to a new native-server-* guest
directory and records its identity in native-transfer.json. The guest verifies
the ZIP/account-tool hashes and the native MySQL/MsgServer/NpcServer identities.
It starts local processes, creates/verifies admin, waits for account IPC and the
game listener, then changes only the disposable client's endpoints and restarts
it. The frozen assets and imported server are preserved.

The guest stores native-bootstrap.log, native-runtime.json and component logs in
its prepared native-server-* directory. Preserve them before retrying; the
bootstrap refuses duplicate native service processes. Readiness is not proof of
login, character creation, GM permission or a world session.

The routing-hook trial verified native account login: the original
Flash page sent packet 1051 (52 bytes), admin was accepted as account ID 3, and
the account fixture issued a game redirect. The first hook incorrectly forced
the game socket onto loopback, where this server did not send a greeting. Keeping
the native game redirect fixed that stall. The owner's recording subsequently
shows creation and a session reaching TwinCity. See [the hook result](reference-hook.md#observed-result)
and [recording evidence](login-ui-reference.md#owner-recordings). GM access has
not been verified; the owner created character Test, without a GM name marker.

The x86 helper reuses tools/client-tools/src/lab_account.rs. Its separate
tools/legacy-account crate has no external dependencies and uses Rust 1.77.2
only for the old reference OS: Rust raised the regular Windows target baseline
to Windows 10 in 1.78 ([Rust announcement](https://blog.rust-lang.org/2024/02/26/Windows-7/)).
The game and normal tools remain on Rust 1.95. The native fixture uses Windows
RtlGenRandom rather than /dev/urandom. The Linux build wrapper is:

```sh
bash scripts/linux/legacy-account.sh --build-image
```

Hyper-V host operations require Windows; they do not have a working Linux host
equivalent. Build success must be followed by execution in the reference VM.

## Earlier Docker experiment and verified limits

The original server binaries started under Wine, and the supplied managed
account replacement registered them, but inspection found that replacement
ignores passwords, derives IDs from the username's last digit and hardcodes a
game redirect IP. The lab's Rust account fixture replaces that component, not
the original native game server. It checks the admin password/realm, performs
bounded packet framing and exchanges account IPC with the native game process.

Real original-client login packets were accepted for admin, account ID 3 in the
Docker runtime, with a redirect to 10.50.65.1:5816. A deliberately invalid password
was rejected. The game greeted the original client, but the client sent zero
game bytes before disconnecting. Bounded captures are private; decoding the
initial greeting with the previously identified Blowfish key verified its
TQServer footer. Supported DH modes 1 and 2 both yielded no client reply. This
does not establish a compatible original world session or a client-side cause.

Docker's internal-only backend had no actual published host bindings despite
HostConfig listing requested ports. A separate Rust forwarding container fixed
this: verified host loopback 19958/15816 forwarded to the internal backend's
9958/5816. The Windows relay accepted only 10.50.65.2 on its host-only address.
A relay TCP connection alone did not prove end-to-end readiness; the account
probe and native 331-byte game greeting supplied stronger evidence.

Those Docker tools remain diagnostic alternatives, not requirements for the
same-VM setup. Stop only named lab containers/relay processes when the native
setup is ready. Do not prune unrelated images, containers or networks.

## Console versus enhanced session

The enhanced VM Connection session uses the RDP display driver. Its observed
DxDiag display had DirectDraw/AGP unavailable, unlike the basic console's enabled
features. A real Direct3D startup warning was captured there. An earlier audio
warning was owner-reported and remains a distinct observation.

The UseConsole option in the guest network helper transfers the same signed-in
session using tscon; it can disconnect the enhanced view. Capture/control the
console through the VM-scoped WMI helper. WMI coordinates use native display
pixels; captures at 1024x768 match the observed basic-console viewport.
Microsoft documents the VM mouse's
[pixel coordinates](https://learn.microsoft.com/en-us/windows/win32/hyperv_v2/setabsoluteposition-msvm-syntheticmouse)
and [button API](https://learn.microsoft.com/en-us/windows/win32/hyperv_v2/clickbutton-msvm-syntheticmouse).

Global host SendKeys was abandoned after a focus race sent part of a command to
chat. Do not reintroduce it. The enhanced-session helper posts to the exact RDP
input child; the private console helper targets only the prepared VM. Inspect
the current screen before sending any input, and avoid competing with the owner
for VM controls.
