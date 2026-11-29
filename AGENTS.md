# Instructions for coding agents

These rules apply throughout this repository. Claude, Gemini and Cursor entry
files import or point here; maintain shared instructions in this file.

## Project and scope

- Build a Rust rewrite matching the supplied Conquer Online 5065 behavior and
  appearance. Windows 11 x64 is primary; Linux targets are Debian, Ubuntu,
  Fedora, Arch and Bazzite. Keep wgpu/winit and prefer Rust for new logic/tools.
- The current client is an offline sandbox. Do not describe planned networking,
  gameplay, security or complete visual parity as implemented.
- Follow docs/5065-audit.md. Production security implementation follows audio/
  environmental work, at stage 14. Keep bounded IO, validation, server authority
  and replaceable transports from the beginning; public deployment follows security.
- The owner authorized full rewrite work beyond the upstream skeleton scope.
  Upstream contribution guidance does not require reapproval for requested local work.
- Preserve unrelated edits and existing private/generated material such as .vs/.
  Do not commit, amend or push without an explicit instruction.

## Start and reference locations

1. Read docs/agent-workflow.md, the relevant tools guide and the source.
2. Inspect git status --short before editing.
3. Use repository-local assets/5065 and references/. The original external folders
   were copied and preserved. Do not fall back to a sibling checkout.
4. On a fresh machine import missing references using the platform import script.
   Only the explicit import command accepts external source paths.
5. Keep research assets, server binaries/configuration, captures and raw
   decompilation in ignored assets/, references/ and private-validation/.
   They are local inputs, not public source-package content.

## Platforms and commands

Rust compilation, Cargo, formatting and Clippy run inside containers. Host Rust
is optional. Use the dedicated tools/Dockerfile.rust image, not a 5721 build driver.

Examples below run from the repository root. Each script resolves project paths
from its own location when invoked by an absolute path.

Windows PowerShell:
```powershell
./scripts/windows/verify.ps1 -BuildImage -Action Tests
./scripts/windows/verify.ps1 -Action BuildWindows
./scripts/windows/run.ps1
./scripts/windows/verify.ps1 -Action CheckReferences
```

Linux Bash (Debian/Ubuntu/Fedora/Arch/Bazzite):
```sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh
bash scripts/linux/verify.sh check-references
```

- Entry scripts are in scripts/windows/ and scripts/linux/. Keep PowerShell and
  Bash orchestration thin. Portable logic belongs in tools/client-tools (Rust).
  Tool definitions stay in tools/. Do not add platform scripts there.
- Windows uses Docker by default; Linux prefers Podman if installed, otherwise
  Docker. CONTAINER_ENGINE can explicitly select docker or podman.
- Linux wrappers preserve host ownership and support shared SELinux labels on
  repository-local mounts. Do not disable SELinux or engine sandbox protections.
- See docs/linux.md for runtime libraries, glibc requirements and Bazzite/Distrobox.
  Do not install ordinary dnf packages directly into Bazzite's immutable host.
- WindowsCheck is an MSVC type check. BuildWindows produces a GNU x64 executable.
  Actual UI/rendering is native, not a window forwarded by the build container.
- Use Format / format for Rust formatting. Use -Configuration Release / --release
  when release output is needed. character.ini is compiled in and needs rebuilding.
- Request permitted Docker escalation when blocked. Do not bypass approval with a
  host build or prune unrelated containers, images or caches.

## Code and evidence

- crates/sandbox-data owns bounded content readers; crates/sandbox owns the client.
  tools/client-tools owns import/check, asset/DAT audit, packaging and evidence checks.
- Keep simulation, protocol, content and rendering separable for headless replay.
- Imported FelixCo/emulator sources are research snapshots, not complete buildable
  copies of those projects. Preserve provenance/licenses; implement adaptations in
  maintained Rust source where practical. Do not start copied legacy services as a
  side effect of ordinary checks or edit original external installations.
- Verify exact hashes/layouts before using native addresses. 5721 offsets are not
  5065 offsets. Decompiler pseudocode is evidence, not recovered original source.
- Record observations, emulator references, hypotheses and verified behavior
  distinctly. REA validation rejects error JSON even when its process exits zero;
  inspect confidence, coverage and limitations as well.
- The supplied Server.dat is plaintext INI. The classic DAT transform applies only
  to verified formats. Preserve the tested first-positive C3 influence rule,
  movement direction/action order, timing fallbacks and archive hashing unless
  original-client evidence justifies changing behavior.

## Verification and delivery

- Run Tests / tests for Rust changes; add WindowsCheck / windows-check for
  platform-sensitive work and an actual build for linker/export changes.
- Use targeted asset checks; audit-assets --map limits a map inventory. A complete
  map scan is slow and is unnecessary for text-only edits.
- Add meaningful regression cases for changed behavior and malformed inputs.
- Distinguish a type check, executable build, headless check, visual check and
  real server session. None proves the next or all distro/hardware combinations.
- For docs/scripts check paths, syntax, supported arguments and source packaging.
  Keep tools/source-package.txt current. Never package private inputs or binaries.
- Update agent adapters only to point at shared instructions. Report actual checks,
  results and remaining limits. Finish authorized work without extra approval
  gates for ordinary reversible edits.
