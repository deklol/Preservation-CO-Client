# Tools and platform scripts

All maintained platform scripts are under scripts/windows/ or scripts/linux/.
Portable utilities are implemented once in [client-tools](../tools/client-tools/Cargo.toml).
Original inputs and research snapshots are copied inside this repository.

## Layout and first steps

| Path | Role |
| --- | --- |
| scripts/windows/ | PowerShell container/bootstrap/native-launch entry points |
| scripts/linux/ | Bash equivalents for Debian, Ubuntu, Fedora, Arch and Bazzite |
| tools/client-tools/ | Rust importer, reference checker, asset/DAT auditors, ZIP writer and REA JSON validator |
| tools/Dockerfile.rust | Rust 1.95, Linux libraries and Windows GNU/MSVC target support |
| tools/rea/Dockerfile | Pinned REA 6.10.1, Ghidra 12.2, Java, Node and archive-inspection environment |
| tools/source-package.txt | Explicit public source-package allowlist |
| assets/5065/ | Imported original game installation, ignored |
| references/ | Imported tools/source/server/archive/cache inputs, ignored |
| private-validation/ | Research and verification output, ignored |
| dist/ | Exported binaries and source ZIP, ignored |

Use [agent workflow](agent-workflow.md) for initial reference copying and
[Linux setup](linux.md) for distro/runtime requirements. No external checkout is
used by normal commands. Optional reference-paths.ps1 / reference-paths.sh set
convenience variables derived entirely from this checkout; they contain no
machine-specific source paths.

## Verification and builds

| Task | Windows PowerShell | Linux Bash |
| --- | --- | --- |
| Build image and check workspace | ./scripts/windows/verify.ps1 -BuildImage -Action Tests | bash scripts/linux/verify.sh tests --build-image |
| Format Rust | ./scripts/windows/verify.ps1 -Action Format | bash scripts/linux/verify.sh format |
| Windows MSVC type check | ./scripts/windows/verify.ps1 -Action WindowsCheck | bash scripts/linux/verify.sh windows-check |
| Export Windows GNU executable | ./scripts/windows/verify.ps1 -Action BuildWindows | bash scripts/linux/verify.sh build-windows |
| Export Linux executable | ./scripts/windows/verify.ps1 -Action BuildLinux | bash scripts/linux/verify.sh build-linux |
| Export host Rust utilities | ./scripts/windows/verify.ps1 -Action BuildTools | bash scripts/linux/verify.sh build-tools |
| Check local reference locations | ./scripts/windows/verify.ps1 -Action CheckReferences | bash scripts/linux/verify.sh check-references |

Tests runs fmt check, workspace tests and Clippy with warnings denied.
WindowsCheck does not link an MSVC executable. Windows exports use
x86_64-pc-windows-gnu; Linux exports use x86_64-unknown-linux-gnu. Defaults are
Debug; use -Configuration Release / --release for release exports.

Game outputs are dist/windows-x64/debug/conquer-sandbox.exe and
dist/linux-x64/debug/conquer-sandbox. Utility outputs are
dist/tools/windows-x64/client-tools.exe and dist/tools/linux-x64/client-tools.

The Rust image is preservation-co-rust:1.95.0. Windows uses the existing dedicated
registry/build volumes. Linux uses preservation-client-linux-cargo and
preservation-client-linux-target with host UID ownership. Source is mounted
read-only except Format; exports mount only their dist directory writable.
An initial build/dependency download requires networking.

## Native run

```powershell
./scripts/windows/run.ps1
./scripts/windows/run.ps1 -Map 1036 -Body 1
./scripts/windows/run.ps1 -CheckAssets
./scripts/windows/run.ps1 -HelpOnly
```

```sh
bash scripts/linux/run.sh
bash scripts/linux/run.sh --map 1036 --body 1
bash scripts/linux/run.sh --check-assets
bash scripts/linux/run.sh --help-only
```

Build the same configuration before running it. Native launch defaults to
assets/5065; optional asset arguments must stay inside the repository.
For uncommon options, invoke the exported executable directly: it accepts
--assets, --map, --body, --spawn X Y, --check-assets and --help.

The current scene is offline. Left click/hold moves, Ctrl+click jumps,
Shift+click turns, slash toggles walk/run, Space stops after the current segment,
and Escape exits. character.ini is compiled into the executable.

## Asset and content utilities

| Task | Windows | Linux |
| --- | --- | --- |
| Existing smoke check for all four bodies | ./scripts/windows/verify.ps1 -Action CheckAssets | bash scripts/linux/verify.sh check-assets |
| Complete map catalog inventory | ./scripts/windows/verify.ps1 -Action AuditAssets | bash scripts/linux/verify.sh audit-assets |
| One map | ./scripts/windows/verify.ps1 -Action AuditAssets -Map 1002 | bash scripts/linux/verify.sh audit-assets --map 1002 |
| Classic DAT verification | ./scripts/windows/verify.ps1 -Action AuditDat | bash scripts/linux/verify.sh audit-dat |
| All non-export checks | ./scripts/windows/verify.ps1 -Action All | bash scripts/linux/verify.sh all |

The Rust CLI exposes audit-assets, audit-dat, import-references, check-references,
package-source and validate-evidence. Run its --help for direct usage.

- audit-assets uses the client's actual resolver and map loader and prints TSV.
  A successful process may still report individual missing/unsupported maps.
  The supplied catalog has 153 IDs, of which 144 load; IDs 1712..1720 reference
  missing Kunlun files. Full inventory is slow; use --map for focused changes.
  Terrain texture/GPU parity is not checked, and counts describe retained fields.
- audit-dat checks the supplied itemtype/Monster headers and byte-exact codec
  round trips, and verifies plaintext Server.dat. It exports no decrypted tables.
  The Monster first-section check is specific to this supplied installation.
- sandbox_data::dat is the reusable classic byte transform. File extensions do
  not select a universal DAT codec. Binary MagicType.dat and plaintext Server.dat
  must not be passed through it indiscriminately.
- CheckAssets exercises selected movement/pose, character texture, movement-audio
  and available minimap content. It does not prove rendering or live login.

## REA

Build the analysis image using the local copied Ghidra archive:
```powershell
./scripts/windows/rea.ps1 -Action Image
./scripts/windows/rea.ps1 -Action Imports
./scripts/windows/rea.ps1 -Action Trace -Query TQServer
./scripts/windows/rea.ps1 -Action Decompile -Query 0x004e34ce
```

```sh
bash scripts/linux/rea.sh image
bash scripts/linux/rea.sh imports
bash scripts/linux/rea.sh trace --query TQServer
bash scripts/linux/rea.sh decompile --query 0x004e34ce
```

The default input is assets/5065/Conquer.exe. Select another local binary with
-BinaryPath / --binary. Actions Analyze/analyze, Search/search, Trace/trace and
Decompile/decompile use Ghidra; Imports/imports reads PE imports directly.
Search is literal. For advanced regex, mapping, instruction, bulk-export or
archive work use the [REA CLI](https://github.com/morluto/rea/blob/main/docs/getting-started/cli.md)
inside the local image. Addresses above belong to the executable in the audit.

The image is preservation-co-rea:6.10.1 and its maintained recipe is here.
If references/tool-downloads/ghidra_12.2.zip is absent, Image downloads the pinned
official archive through a container; the Dockerfile verifies SHA256 before use.
No image build uses another local repository.

Analysis disables container networking, mounts input read-only and saves
hash-keyed snapshots/results to private-validation/rea/. The Rust validator
rejects malformed/error/noncanonical JSON even when REA exits zero. It does not
prove the confidence or completeness of a successful analysis.
Live Windows-process instrumentation is separate from static Linux-container
analysis. No old executable is launched by these helpers.

## Copied format and launcher tools

Paths below are relative to references/felixco/. These are selected research
snapshots with original notices, not complete builds of the entire 5721 project.
They are not dependencies of the rewritten client's executable.

| Tool/source | Purpose and reuse boundary |
| --- | --- |
| src/Client/FelixCo.GameClient.Scene | C++ DMap/puzzle/WDF/DDS/C3 readers, scene/collision rendering, software/D3D11 comparisons and bounded caches. Adapt verified algorithms/fixtures to Rust; keep wgpu and verify 5065 layouts. |
| src/Client/FelixCo.DatCryptor | Classic DAT codec plus separate 5721 RSA/gzip Server.dat handling. Classic codec is now Rust; the RSA workflow does not apply to supplied 5065 Server.dat. |
| src/Server/FelixCo.DMapLoader | C# map/scene collision, rectangular indexing, 16-bit heights, cache fallback and atomic publication. Verify signedness/object layouts; .smap is a tool cache, not original DMap. |
| src/Client/FelixCo.Launcher.Core | C# configuration, executable profile and session behavior; copied shared core sources aid inspection. Profiles are version-specific. |
| src/Client/FelixCo.Launcher.Hook | C++ native hooks, bridge/fingerprinting and diagnostics. No 5721 address/patch bytes are valid by assumption for 5065. |
| src/Client/FelixCo.Launcher.Hook.Proxy | Shared hook source built as dinput8.dll; relevant to original-client instrumentation, not required by Rust runtime. |
| src/Client/FelixCo.Launcher.Loader | .NET x86 launcher and native hook initialization. This is not our Rust client's launcher. |
| src/Client/FelixCo.Launcher.Rust | Experimental Rust launcher/preview reference; separate workspace/toolchain, not our build driver. |
| tools/ClientReanalysis and scripts/Invoke-ClientReanalysis.ps1 | Original analysis recipe/workflow retained for provenance; use our maintained REA wrappers and recipe. |

references/conquer/emulators/ contains COPS, Redux and ConquerServer sources.
They are secondary algorithm/packet references, not proven modern production
servers. references/conquer/TQServer/ is the isolated original-server candidate;
its revision/startup/login compatibility is still unverified.
references/conquer/Loader.rar was statically inspected; no loader encryption
replacement was identified in the inspected paths. See [the audit](5065-audit.md).
Do not start legacy servers as a routine tool prerequisite.

## Source packaging and validation limits

```powershell
./scripts/windows/package-source.ps1
```

```sh
bash scripts/linux/package-source.sh
```

Both build/run the same native Rust ZIP writer. It uses tools/source-package.txt,
writes through a temporary archive, sorts entries and preserves executable modes
for Linux scripts. Stored ZIP entries avoid an extra compression backend.
Output is dist/Preservation-Conquer-Skeleton-Source.zip. Private roots, symlinks
and unlisted assets are excluded/rejected. Include new maintained sources in
the allowlist; never add copied references or evidence.

The earlier 48 client/data tests and native Debug builds passed. New tool checks,
platform-script checks and copied-reference validation are recorded in the final
verification for this layout. Debian-container testing does not certify Fedora,
Arch, Ubuntu, Bazzite, rootless Podman or every GPU; native distro testing remains
required. A build, headless asset check, screenshot and real server session are
different results.

## Verified repository-local workflow

The reorganized workspace passed 51 tests (48 client/data tests plus three tool
regressions), formatting, Clippy with warnings denied and the Windows MSVC type
check. The Rust importer copied 10,875 files and the reference checker confirmed
all required locations inside the repository. DAT audits and a selected-map
inventory ran against those local copies.

The Windows native launcher passed help and the Twin City headless check using
the default local installation. Bash syntax/help checks and the Linux native run
script's help/headless check passed inside the Debian build container. The REA
image rebuilt from the local recipe/cache and its PE-import evidence passed Rust
validation. Source packaging produced 80 public files with private inputs and
game binaries excluded.

These checks do not certify graphical execution on all five distributions,
rootless Podman/SELinux integration on a real Fedora/Bazzite host, or a live
original-server session. Imported source READMEs/configuration may retain their
historical paths; our maintained entry points use only the local copies.
