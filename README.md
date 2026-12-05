<p align="center">
  <a href="https://playconqueronline.com/"><img src="docs/images/logo.png" alt="Preservation Conquer" width="720"></a>
</p>

<h1 align="center">Preservation CO Client (5065)</h1>

<p align="center">An open source Conquer Online skeleton client. Written in Rust. Forks and contributions welcome.</p>

<p align="center">
  <a href="https://github.com/deklol/Preservation-CO-Client/releases/latest"><img src="https://img.shields.io/github/v/release/deklol/Preservation-CO-Client?label=Latest%20release" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-0078D4" alt="Platform: Windows x64">
  <img src="https://img.shields.io/badge/Language-Rust-CE422B?logo=rust" alt="Language: Rust">
  <img src="https://img.shields.io/badge/Renderer-wgpu-6E56CF" alt="Renderer: wgpu">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache%202.0-blue" alt="License: Apache 2.0"></a>
</p>

<p align="center">
  <a href="https://discord.gg/CvKPXEHYRY">Discord</a> ·
  <a href="https://playconqueronline.com/">Preservation Conquer</a> ·
  <a href="https://dek.cx">dek.cx</a> ·
  <a href="https://x.com/digitalm1nd">@digitalm1nd</a> ·
  <a href="https://github.com/deklol">GitHub</a>
</p>

[Watch the gameplay video](https://i.dek.cx/8xcp.mp4)

## What's here

This fork starts in **online mode**. Its Rust transport can authenticate against
the compatibility lab, complete the native game exchange/admission and receive
character data and the server's initial map/position through its ordered entry
handshake. The initial online scene loads the server character's equipment and
map, with nearby ordinary static NPCs and server-backed walking/running/jumping.
NPC dialogs, direct portal transfers, silver shops, warehouse storage/banking and inventory/equipment controls are implemented. Disposable native-server probes cover buying/selling, equipment, storage and allocation. Combat and other moving entities remain pending; see [world UI](docs/world-ui.md) for supported controls and limits.
Use **`--offline`** for the independent login/creation/Twin City preview.

Arabic/RTL shaping and color emoji are available behind **`--experimental-unicode`**
(`run.ps1 -ExperimentalUnicode`). See [Unicode text](docs/unicode-text.md) for font
preparation and checks. This prepares client presentation for a future UTF-8
server; the current transport retains its strict legacy GBK encoding.

- Map and character rendering, equipment, shadows and nameplates
- Walking, running, jumping and collision
- Movement sounds
- Original minimap with a player marker, zoom and expand controls
- Readers for the original client files
- Native login, dynamic Server.dat groups/servers, creation and timed loading previews

**This is a rewrite in progress, not the full client.** Online creation now uses
the native registration protocol. A centered native-art HUD, status and settings
windows show continuing character updates. Other moving entities, combat,
trade and social windows remain pending. Offline movement,
class equipment and Super effects are available for visual testing. Game assets
are not included. See [online setup and current limits](docs/online-client.md).

Want to play the full client? **[Try it on the Preservation CO server](https://playconqueronline.com/).**

## Build and run

You need a **Conquer Online 5065 installation**. The preferred local workflow uses
Windows 11, PowerShell and Docker Desktop with Linux containers; Rust and the
Windows cross linker run inside the dedicated 5065 image. Windows x64 is the
primary target. Linux builds and headless checks are supported; graphical Linux
validation remains open.

[Download the 5065 client files](https://mega.nz/#!lVwQyJBZ!mIe5uRJu0SZGJQloky0l0kfbxRkT8UmrzYU7Z4Rb7Hg) and extract them into `assets/5065`. That folder must directly contain `ini`, `map`, `data.wdf` and `c3.wdf`, not another folder containing them. The installation stays inside this checkout under ignored assets/5065; it is excluded from source packages.

Build in Docker and launch the exported Rust executable natively on Windows:

```powershell
./scripts/windows/verify.ps1 -BuildImage -Action BuildWindows
./scripts/windows/run.ps1 -AssetsPath 'assets/5065'
```

Prepare the original static UI artwork using the Windows or Linux instructions
in [frontend preview](docs/frontend-preview.md). No Flash runtime is required.
For the offline preview, run `./scripts/windows/run.ps1 -Offline` (Linux:
`bash scripts/linux/run.sh --offline`). Use any nonempty preview credentials:
login, 3.5 seconds loading, character
creation, then another loading screen and Twin City. This does not use the server.
Use `-Offline -Scene` (Linux `--offline --scene`) to open the scene directly.

The default build exports `dist/windows-x64/debug/conquer-sandbox.exe`. Add
`-Configuration Release` to both commands for release output. The original loader
and server are not needed for the current offline sandbox. See the
[tool guide](docs/tools.md) for checks, Linux builds and reference tools.

The upstream native development route requires Rust 1.95 or newer plus Visual
Studio C++ Build Tools and the Windows SDK. Coding agents in this workspace use
the Docker workflow above.

```sh
git clone https://github.com/deklol/Preservation-CO-Client.git
cd Preservation-CO-Client
cargo run --release --locked -- --assets "assets/5065"
```

For developer references, use the import workflow in [agent workflow](docs/agent-workflow.md).
Normal commands use repository-local copies and preserve the original folders.

On Debian, Ubuntu, Fedora, Arch or Bazzite:

```sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh
```

See [Linux setup](docs/linux.md) for runtime libraries, Docker/Podman and Bazzite guidance.

## Controls

The window title shows average FPS and frame time, refreshed every half-second.
These measure frames submitted for presentation over wall time, including frame
pacing/waits; they are not GPU-only timings. Skipped surface frames are not counted.

| Input | Action |
| --- | --- |
| Left click or hold | Move |
| Ctrl + click or hold | Jump |
| `/` | Toggle run/walk |
| Shift + click | Turn |
| Space | Stop after the current step or jump |
| Action panel / inventory drag to F1–F10 | Bind an action or usable item |
| F1–F10 or right-click a shortcut | Perform the bound action or use the item |
| Ctrl+F6 | Cycle render cap: 30, 60, 144, display rate |
| Ctrl+F2 in world | Return to the login preview |
| Escape | Login: confirm exit; creation: Back; world: open exit dialog |
| Minimap buttons | Toggle crop/full-map view and expand/collapse |

Movement uses a fixed simulation clock with interpolated rendering. Walk/run
step durations come from the selected original animation clips. See the
[timing audit and remaining fidelity limits](docs/movement-timing.md).

Edit `character.ini` and rebuild to change the local character. Use `--help` for launch options. Layered PUX maps are not supported.

## Contribute

This is an open source project for the Conquer community. Fork it, experiment, fix bugs and send pull requests. You don't need to join Discord to contribute.

Improvements to rendering, movement, collision, file readers, the minimap, tests and documentation are welcome. Keep changes focused. For larger features, open an issue first so we can agree on what belongs in the skeleton.

Read the short [contribution guide](CONTRIBUTING.md), or [open an issue](https://github.com/deklol/Preservation-CO-Client/issues) if you find a bug.

## Developers and preservationists

Working on a Conquer client, researching the old game, or interested in helping preserve it? **[Join the Discord](https://discord.gg/CvKPXEHYRY).**

I share more detailed explanations, source snippets and progress there. You can also get involved in beta testing the full Preservation Conquer client. Find me as **_dek**.

## License and credit

By [@digitalm1nd](https://x.com/digitalm1nd) / **_dek** on Discord, for Preservation Conquer.

The source code is licensed under [Apache 2.0](LICENSE). You can use, modify and distribute it, including commercially. When redistributing, include the license, retain applicable source attribution notices, mark changed files and reproduce the relevant credits from [NOTICE](NOTICE), as required by the license.

Credit in your README or credits screen is appreciated, but Apache 2.0 also allows the NOTICE file or accompanying documentation. Game assets and the project logo are not covered by this source code license. Dependencies keep their own licenses.

## Tests

```sh
cargo test --workspace --locked
cargo run --release --locked -- --assets "assets/5065" --check-assets
```

Run `./scripts/windows/package-source.ps1` to create a source ZIP in `dist/`. No game assets or build files are packaged.

For Docker verification on Windows, run `./scripts/windows/verify.ps1 -BuildImage -Action Tests`.
See the [5065 rewrite audit](docs/5065-audit.md) for original-client findings, reusable
format-tool references, asset inventories, DAT checks and REA investigation commands.

## Tools and coding agents

- [Project and reference tools](docs/tools.md): commands, outputs, local path setup and compatibility limits.
- [REA 7.0.0](docs/rea.md): pinned analysis container, local upstream docs and agent workflow snapshot.
- [Native GM/PM commands](docs/server-admin.md) and [prison diagnosis](docs/server-prison.md): the private original-server lab.
- [Skills and class equipment](docs/server-catalog.md): weapon proficiencies, all native magic types and level caps, maximum-level Super items and upgraded grant commands.
- [Final fixed class attributes](docs/attribute-points.md): non-reborn class baselines and free points above the fixed-stat cap.
- [Repo server baseline](server/README.md): SQL-first fresh setups preserving the configured character and inventory; [monster-name audit](docs/monster-names.md).
- [Protocol investigation](docs/protocol.md): native client/server analysis, offline crypto/framing checks and remaining integration gates.
- [Coding agent workflow](docs/agent-workflow.md): setup for ChatGPT/Codex, Claude Code, Gemini CLI and Cursor.
- [Shared agent instructions](AGENTS.md): project scope, Docker requirements, reference boundaries and completion checks.
- [5065 compatibility target](docs/compatibility-target.md): frozen input identity, known content gaps and comparison cases.
- [Original-server lab](docs/server-lab.md): identified builds, disposable test copies and network-isolated startup evidence.
- [Login, creation and loading reference](docs/login-ui-reference.md): original Flash design evidence for a native Rust UI, without a Flash runtime.

`CLAUDE.md`, `GEMINI.md` and `.cursor/rules/project.mdc` point to the shared
instructions. Platform scripts are in `scripts/windows/` and `scripts/linux/`;
portable utilities are in `tools/client-tools/`. All default inputs are inside
this checkout. Copied game/server/reference files remain ignored and excluded
from source packages.
