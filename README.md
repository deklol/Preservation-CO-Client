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

This is a small part of my Preservation Conquer client, shared for people who want to learn or build their own. It loads an empty Twin City locally as `dek`.

- Map and character rendering, equipment, shadows and nameplates
- Walking, running, jumping and collision
- Movement sounds
- Original minimap with a player marker, zoom and expand controls
- Readers for the original client files

**This is the skeleton, not the full client.** There is no server connection, combat, skill system, effects or game windows. Game assets are not included.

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

| Input | Action |
| --- | --- |
| Left click or hold | Move |
| Ctrl + click or hold | Jump |
| `/` | Toggle run/walk |
| Shift + click | Turn |
| Space | Stop after the current step or jump |
| Escape | Exit |
| Minimap buttons | Toggle crop/full-map view and expand/collapse |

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
- [Coding agent workflow](docs/agent-workflow.md): setup for ChatGPT/Codex, Claude Code, Gemini CLI and Cursor.
- [Shared agent instructions](AGENTS.md): project scope, Docker requirements, reference boundaries and completion checks.

`CLAUDE.md`, `GEMINI.md` and `.cursor/rules/project.mdc` point to the shared
instructions. Platform scripts are in `scripts/windows/` and `scripts/linux/`;
portable utilities are in `tools/client-tools/`. All default inputs are inside
this checkout. Copied game/server/reference files remain ignored and excluded
from source packages.
