# Project utilities

Maintained executable tooling belongs here; platform scripts belong in
`scripts/windows/` and `scripts/linux/`.

- `client-tools/`: the shared Rust CLI for importing/checking references, asset
  and DAT audits, source ZIP creation and REA JSON validation.
- `Dockerfile.rust`: the Rust build environment, including Windows cross linking.
- `rea/Dockerfile`: the REA/Ghidra analysis environment, built using the imported
  repository-local Ghidra archive and pinned public tool packages.
- `source-package.txt`: public source allowlist used by the Rust ZIP writer.

Run the platform wrappers described in [the tool guide](../docs/tools.md).
The copied research materials under `references/` and original game installation
under `assets/5065/` are local, ignored inputs. They are not packaged source or
dependencies on another checkout.
