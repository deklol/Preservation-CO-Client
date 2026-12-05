# Coding agent workflow

We are building a native MMORPG client for a persistent shared online world.
Online gameplay is the primary acceptance target: features need the applicable
server transactions, multiplayer/entity synchronization and authoritative state,
alongside their presentation. Design for latency, corrections, disconnects and
session/map changes. Offline previews and synthetic/headless checks support
development; they do not establish that an online feature is complete. State
what was verified against a server and what remains unsupported.

Start with [AGENTS.md](../AGENTS.md), [the tool guide](tools.md) and
[the audit and roadmap](5065-audit.md). The project is a Rust rewrite in progress;
its executable now defaults to online login, with real compatibility transport
through native user-info reception and the ordered world-entry handshake.
The scene uses server map/coordinates and initial equipment.
Nearby ordinary static NPCs have native lifecycle decoding and catalog rendering;
walking/running/jumping now use the native transport with server corrections.
Native NPC dialog pages/replies and direct portal map transfers are implemented; native
portal traversal and interactive comparisons still need verification. Silver shops,
warehouse storage/banking and inventory/equipment now use native transactions.
Other moving actors, combat and full gameplay remain pending.
Native character registration, continuing local attributes/item updates and the
bottom HUD/status/settings are now implemented. See [world UI](world-ui.md) for
supported controls and [content coverage](content-coverage.md) for measured gaps.
Use `--offline` for the separate login/creation preview followed by a local scene.
See [frontend preview](frontend-preview.md) for artwork preparation, transitions
and direct scene startup. See [online client](online-client.md) for the private
Docker server, explicit mode flags and tested connection boundary.

## ChatGPT Claude Gemini and Cursor

| Environment | Entry file | Use |
| --- | --- | --- |
| ChatGPT/Codex with a local coding workspace | AGENTS.md | Open this repository as the workspace; ask which project instructions loaded. |
| Claude Code | CLAUDE.md | Imports AGENTS.md; inspect loaded context with /memory when needed. |
| Gemini CLI | GEMINI.md | Imports AGENTS.md; inspect with /memory show and reload with /memory reload. |
| Cursor Agent | .cursor/rules/project.mdc | Always-applied rule directs the agent to read AGENTS.md and the guides. |

These files supply instructions, not filesystem permissions, model connections
or Docker access. A chat-only web conversation needs attached source/docs and
manually supplied results; it cannot execute these commands automatically.

Adapters follow the documented
[Codex convention](https://developers.openai.com/codex/guides/agents-md),
[Claude imports](https://code.claude.com/docs/en/memory#import-additional-files),
[Gemini imports](https://geminicli.com/docs/cli/gemini-md/#modularize-context-with-imports)
and [Cursor rules](https://cursor.com/docs/rules). Managed settings can override
discovery. The adapters were inspected, not tested by launching every agent app.

## Repository-local inputs

This workspace already contains the imported references:

| Location | Contents |
| --- | --- |
| assets/5065/ | Supplied original game installation |
| references/conquer/TQServer/ | Original account/game/NPC server and database files |
| references/conquer/emulators/ | Selected emulator source trees |
| references/conquer/Loader.rar | Original loader archive for static inspection |
| references/felixco/ | Selected Scene, DAT, map, launcher and research sources |
| references/tool-downloads/ | Cached pinned Ghidra, REA, FFDec and translation-model archives |
| references/tool-docs/rea/7.0.0/ | Verified upstream REA docs and published agent workflow snapshot |
| private-validation/ | Local logs, captures, inventories and REA evidence |
| references/recordings/ | Owner-supplied videos copied locally for UI/animation comparisons; private, excluded from packaging |
| references/felixco/monster-reference-5721/ | Imported monster definitions, spawns and source context; no sibling-checkout runtime dependency |
| server/baseline/ | Verified SQL baseline and English resources; player-bearing SQL/resources are local private payloads |

All three input/evidence roots are ignored and excluded from source packaging.
Do not depend on the original folders outside this repository.

For a fresh checkout the initial copy is explicit:
```powershell
./scripts/windows/import-references.ps1 -ConquerRoot 'C:/Supplied/conquer 5065' -FelixCoRoot 'C:/Supplied/FelixCo/Code'
```

```sh
bash scripts/linux/import-references.sh --conquer-root '/supplied/conquer 5065' --felixco-root '/supplied/FelixCo/Code'
```

The importer is Rust, built in Docker/Podman and then run natively so copying
does not need to relabel/mount the external originals. It never deletes source
files, skips build outputs in source snapshots and rejects conflicting existing
imports. It copies the game/server fully and selected FelixCo/emulator sources.
These source snapshots are research material, not guaranteed standalone builds.
The original import copied 10,875 files; references/IMPORT.txt records its scope.

A player installation only needs its own game files copied into assets/5065.
The full reference import is for development/research. No host Rust is required.

## Windows workflow

Use PowerShell with Docker Desktop running Linux containers:
```powershell
./scripts/windows/verify.ps1 -BuildImage -Action Tests
./scripts/windows/verify.ps1 -Action CheckReferences
./scripts/windows/verify.ps1 -Action BuildWindows
./scripts/windows/run.ps1
./scripts/windows/run.ps1 -CheckAssets
```

The GUI command starts the rewritten Rust executable, never the original loader.
Use -Configuration Release on both build and run for a release configuration.
Edit character.ini and rebuild to change the compiled local profile.

## Linux workflow

Use Bash on Debian, Ubuntu, Fedora, Arch or Bazzite:
```sh
bash scripts/linux/doctor.sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh check-references
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh
bash scripts/linux/run.sh --check-assets
```

Linux wrappers prefer Podman, falling back to Docker; set CONTAINER_ENGINE to
override. Read [Linux setup](linux.md) for libraries, GPU drivers, SELinux,
glibc and immutable Bazzite systems. Build containers run headless; the exported
game runs in a native desktop session. Builds do not certify every distro.

## Work and completion

1. Read relevant source and git status. Define a concrete observable result.
   For original/rewrite comparisons, follow [the compatibility contract](compatibility-target.md)
   and verify the frozen installation with baseline.ps1 -Action Verify or
   bash scripts/linux/baseline.sh verify before recording a session.
2. Before implementing a feature or behavioral fix, follow AGENTS.md's
   **Original behavior first** rule. Read existing verified evidence, then use
   [Docker REA/rea-agents](rea.md) on the frozen original 5065 client and server
   paths needed to establish input, presentation, timing, packets, validation and
   state changes. Record why either side is inapplicable, if so. Verify hashes,
   trace relevant callers/callees and original asset mappings, and document the
   findings and remaining uncertainty. Emulator/5721 behavior is supporting
   evidence; missing packets or failed searches do not prove native absence.
3. Make a focused change and preserve unrelated work.
4. Run the relevant platform checks. Rust behavioral changes need workspace
   tests; changes involving formats/movement need appropriate local asset checks.
5. Check git diff --check, documentation links and affected script syntax.
6. Update docs and report commands/results accurately. Do not commit or push
   without an explicit user instruction.

For REA, match input hashes and inspect errors/coverage/limitations. Static
binary findings do not establish a successful original login. The shared Rust
utility validates canonical evidence, but does not certify its conclusions.

## Example task prompt

```text
Read AGENTS.md and the agent/tool guides.
Implement [one concrete task] in this workspace using containerized Rust tooling.
First inspect existing evidence and use Docker REA on the original 5065 client
and server to establish how this feature works; document findings and gaps.
Use repository-local references and preserve unrelated edits.
Done when [specific behavior and appropriate regression/asset check].
Run relevant checks and report results without committing or pushing.
```
