# Project utilities

Item/service checks and headless world-UI exports are documented in
[the tools guide](../docs/tools.md#item-services-and-headless-ui-checks).
New portable helpers remain Rust; platform scripts only orchestrate them.

`sandbox-net` is the shared Rust runtime transport. `network-smoke` checks
loopback account/game sockets and cleanup; `lab-session-probe` explicitly tests
the private admin fixture through host-loopback ports. Platform network and port
bridge scripts are described in [online client](../docs/online-client.md).
The game is online by default; `--offline` retains the independent preview.

`client-tools prepare-ui-assets <repo>` extracts bounded original UI bitmaps.
The platform `ui-assets` scripts add original FFDec button/timeline frames and seal their source
hashes into a local provenance manifest. See [frontend preview](../docs/frontend-preview.md).
Generated art stays ignored in assets/ui/5065; the game runs native Rust UI.

`localization/` contains the optional offline translation image/worker and
reviewed English overrides. Rust in `client-tools` validates GBK exports and
builds guarded SQL/resource patches. See [English localization](../docs/server-english.md)
and [native staff commands](../docs/server-admin.md).

Maintained executable tooling belongs here; platform scripts belong in
`scripts/windows/` and `scripts/linux/`.

`server-lab/market-npcs.json` records reviewed period-compatible NPC placements.
The Rust Market commands review source identity, generate guarded coordinate
SQL, check original maps and saved positions, and bundle frozen collision
dependencies. Use `market.ps1` / `market.sh`; see [Market review](../docs/market-npcs.md).
Baseline promotion verifies and archives the old private payload before updating
fresh-install defaults; it never resets a running database.

- `client-tools/`: the shared Rust CLI for importing/checking references, asset
  and DAT audits, reference SHA-256 snapshots/verification, source ZIP creation
  and REA JSON validation. It also packages verified private VM client payloads
  and decodes Hyper-V RGB565 thumbnails; see
  [the desktop research guide](../docs/original-client-vm.md).
  `verify-protocol` checks the original bootstrap crypto/envelopes offline;
  `verify-frames` validates complete decrypted game frames. See the
  [protocol evidence and limits](../docs/protocol.md).
  `verify-protocol-vectors` checks public synthetic OpenSSL ciphertexts against
  the original-table Rust implementation, including short keys and fragmented
  exchange/gameplay transitions. `tools/protocol/generate_vectors.py` is the
  independent test oracle; use the platform protocol-vectors wrappers in Docker.
  `inspect-packet` checks one native plaintext field layout with an explicit
  context; see [the packet catalog](../docs/protocol-packets.md).
- `Dockerfile.rust`: the Rust build environment, including Windows cross linking.
- `rea/Dockerfile`: the REA/rea-agents 7.0.0/Ghidra analysis environment, built using the imported
  repository-local Ghidra archive and pinned public tool packages.
  `rea/sync-docs.mjs` mirrors/verifies matching upstream docs and agent workflows
  without installing host integrations. See [REA maintenance](../docs/rea.md).
- `server-lab/Dockerfile`: the isolated Wine/.NET harness for explicit startup
  observations of disposable legacy-server copies; no services start during tests.
- `flash/Dockerfile`: pinned JPEXS for static inspection of the original login,
  creation and loading movies. This is a development tool, not a game dependency.
- `legacy-account/`: bounded Rust account fixture for the old reference VM.
- `reference-hook/`: Rust x86 connection routing for the original client, keeping
  its Flash login/creation/loading pages. See [build, tests and VM use](../docs/reference-hook.md).
- `server-lab/Dockerfile.windows-x86`: the separate Rust 1.77.2 cross-build image
  for the old guest's account helper and reference hook.
- `source-package.txt`: public source allowlist used by the Rust ZIP writer.
- `localization/monster-names.json`: reviewed monster identities backed by native
  and imported 5721 spawn regions. Rust tools import the reference, review names,
  build guarded patches and prepare the [SQL server baseline](../server/README.md).
  The baseline contains current player data locally; the public source ZIP
  includes its manifest and tooling while excluding the private SQL payload.
- `video/Dockerfile`: FFmpeg for copied original-client recordings. The platform
  reference-video scripts inspect metadata and export bounded visual indexes;
  [recording notes](../docs/login-ui-reference.md#owner-recordings) document their scope.

Run the platform wrappers described in [the tool guide](../docs/tools.md).
The copied research materials under `references/` and original game installation
under `assets/5065/` are local, ignored inputs. They are not packaged source or
dependencies on another checkout.

`lab-dialog-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json>
<npc-id>` opens/cancels one nearby NPC dialog against the explicit loopback admin
fixture. It never selects travel, spending or reward choices. Do not use it while
that account is occupied. Platform `network` wrappers expose the Dialog/dialog
mode; socket fixtures also cover dialog choices/input and portal transitions.

`audit-content` checks all NPC definition links and interface bitmap references;
`export-interface` exports original art for comparison. Platform wrappers live in
scripts/windows/content.ps1 and scripts/linux/content.sh. See
[coverage](../docs/content-coverage.md). `lab-create-probe` verifies registration
and fresh admission only against an explicit disposable creation fixture; see
[server lab](../docs/server-lab.md).
