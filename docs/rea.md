# REA 7.0.0 in this project

The maintained static-analysis image is `preservation-co-rea:7.0.0`.
`rea` and `rea-agents` are two executable names from the **same**
`rea-agents@7.0.0` package. The Docker build checks both commands' versions.
Ghidra remains the verified local 12.2 installation; Java 25 and Node 24.22.1
base images are pinned by digest. This toolchain is separate from game builds.
For decompilation, function dossiers and traces the maintained wrappers request `--detail complete`, so large results are
saved as full canonical evidence rather than REA's default summary projection.
The Rust evidence validator still rejects errors and unexpected delivery shapes.
The wrappers also support Function/function (complete dossier with instructions)
and Xrefs/xrefs (address references). Trace performs literal searching; an address
string with no matches is not proof that a function has no callers. Windows reuses
an existing built validator; run verify.ps1 -Action BuildTools after changing it.

The upstream release is
[rea-agents-7.0.0](https://github.com/morluto/rea/releases/tag/rea-agents-7.0.0),
dated November 30, 2026, commit `fc6867c`. The package is MIT licensed and
includes third-party notices. The official package's runtime requirement accepts
Node 24.22.1. Do not use a moving `latest` tag for reproducible project analysis.

## Build, inspect and update local docs

Run from this repository:

```powershell
./scripts/windows/rea.ps1 -Action Image
./scripts/windows/rea.ps1 -Action Version
./scripts/windows/rea.ps1 -Action Docs
./scripts/windows/rea.ps1 -Action Imports
./scripts/windows/rea.ps1 -Action Analyze -BinaryPath assets/5065/Net.dll
```

```sh
bash scripts/linux/rea.sh image
bash scripts/linux/rea.sh version
bash scripts/linux/rea.sh docs
bash scripts/linux/rea.sh imports
bash scripts/linux/rea.sh analyze --binary assets/5065/Net.dll
```

Image preparation downloads missing official archives into
`references/tool-downloads/`, then builds from repository-local files. It never
uses the sibling 5721 checkout. A Dockerfile-specific context includes only the
REA package and Ghidra archive. Existing downloads are checked, not silently
replaced. A failed download uses a `.download` file rather than publishing a
partial completed archive.

| Cache | Identity |
| --- | --- |
| `rea-agents-7.0.0.tgz` | Official npm artifact; SHA-512 below |
| `rea-agents-7.0.0-source.tar.gz` | Official tagged GitHub source; SHA-256 below |
| `ghidra_12.2.zip` | Existing verified Ghidra 12.2 archive; SHA-256 in Dockerfile |

Package integrity, from the official npm distribution metadata:

```text
sha512-aIQx6EVG94lYF0B6CR9LZY0Su+rfhekljIgEdCrAvB/YwIeL9heJYgDDXvKn/2XIbuggNLAs512JmWmAodGMng==
```

Source archive SHA-256:

```text
2a7a08642669cf28f153e8600fbbc1206ca21ea94986c337d7b5a54e6ff67434
```

`Docs` copies or verifies **238** upstream documentation/workflow files under
`references/tool-docs/rea/7.0.0/`:

| Path within the mirror | Contents |
| --- | --- |
| `README.md`, `CHANGELOG.md`, `docs/` | Tagged source documentation and provider/CLI guides |
| `agents/skills/` | Published REA investigation workflow |
| `agents/.codex-plugin/`, `agents/.claude-plugin/`, `agents/.cursor-plugin/` | Published plugin metadata and shipped Cursor workflow files |
| `agents/package.json`, `agents/README.md` | Exact published package identity and README |
| `LICENSE`, `THIRD_PARTY_NOTICES.md`, `agents/LICENSE` | Upstream notices |
| `SOURCE.json` | Both archive identities and every mirrored file's SHA-256 |

The copier reads archive data without extracting symlinks or running package
code. It checks versions, digests, paths, duplicate names and copy limits. A
second `Docs` call verifies the existing snapshot and refuses modified files;
it does not overwrite local changes. The archives and snapshot stay ignored and
are excluded from the public source ZIP. The maintained recipe/copier are included.

## Agent workflow

ChatGPT/Codex, Claude, Gemini and Cursor continue to follow this repository's
[shared workflow](agent-workflow.md) and `AGENTS.md`. Use the maintained wrappers
for private binary analysis and consult the local versioned REA guides. Mirrored
upstream skills/plugin files are reference data; copying them does not register
MCP servers or modify an agent's global configuration.

REA's upstream interactive integration instructions are in the mirrored
`docs/getting-started/installation.md` and `client-configuration.md`, or the
[tagged installation guide](https://github.com/morluto/rea/blob/rea-agents-7.0.0/docs/getting-started/installation.md).
Host MCP/plugin integration is a distinct setup step with runtime/path requirements.
The project currently exercises the container CLI; it does not claim a refreshed
host-global REA installation or successful integration in every agent application.

## Evidence and version changes

Analysis disables container networking, mounts the selected binary directory
read-only and saves snapshots/results under the chosen `private-validation/`
output. Keys now contain `rea7.0.0` and the exact image ID prefix; Ghidra checkpoints use
`checkpoints/rea7.0.0`. Existing 6.10.1 JSON, checkpoints and conclusions are
preserved. Earlier audit findings retain their historical tool version.
The image ID also separates snapshots when a provider setting changes within
the same REA release. A mismatched snapshot must remain an integrity error;
do not overwrite it or turn off the binding check to reuse it.

Version 7 adds compact retained Evidence views, paged inspection and structured
error/retry information. Consult the local
`docs/getting-started/cli.md` for `inspect-analysis-view`, `--format jsonl` and
bounded input/output options. Keep complete canonical JSON when using this
project's `validate-evidence` tool. A projected page or emitted JSONL rows are
not proof of complete analysis; failure and coverage fields still matter.

For example, a saved Evidence view request can name its file and request a
summary. Paths must be the paths visible **inside the container**:

```json
{
  "source": { "kind": "evidence-file", "path": "/evidence/result.json" },
  "view": { "kind": "summary" }
}
```

Save that request beside the result and invoke
`rea inspect-analysis-view /evidence/view-request.json --json` inside the image
with the usual evidence-directory mount. Never pass the host `C:\...` path to
a Linux-container provider.

CLI/provider errors remain failures even if the process exits zero. The Rust
validator rejects malformed, error-shaped and noncanonical JSON. Inspect actual
confidence, coverage and limitations after validation; it does not certify the
analysis conclusions or original-client/server interoperability.

The container is for static PE/Ghidra research. Its npm installation reported
Frida's native install script as not enabled by the package-manager policy.
Live Frida/Windows-process instrumentation was not verified by this upgrade;
the existing Rust reference hook remains a separate, explicitly scoped tool.
