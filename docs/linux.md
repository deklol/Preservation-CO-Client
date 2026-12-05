# Linux setup

The Linux scripts target Debian, Ubuntu, Fedora, Arch and Bazzite on x86_64.
They use Bash, GNU coreutils and Docker or Podman to build Rust; no host Rust
installation is needed. The game runs natively with Vulkan and X11/Wayland.

## Common workflow

```sh
bash scripts/linux/doctor.sh
bash scripts/linux/verify.sh tests --build-image
bash scripts/linux/verify.sh check-references
bash scripts/linux/verify.sh build-linux
bash scripts/linux/run.sh --check-assets
bash scripts/linux/run.sh
bash scripts/linux/run.sh --offline
```

Normal startup is online; `--offline` selects the local preview. See
[online client](online-client.md) for the lab, initial server scene and online
walking/running/jumping. Ordinary static NPCs have native lifecycle/model support.
NPC interaction, other moving entities and full gameplay remain pending.

On a fresh clone, import the supplied folders first using
scripts/linux/import-references.sh as documented in [agent workflow](agent-workflow.md).
All routine paths then stay inside this repository. Run the scripts with bash;
their LF line endings also permit direct execution after chmod +x.

Wrappers prefer Podman when installed; override with CONTAINER_ENGINE=docker
or CONTAINER_ENGINE=podman. Docker daemon access/rootless Podman must be configured
for your user. Build caches are initialized with host ownership; Podman uses
keep-id and named-volume ownership. On enforcing SELinux systems repository
mounts use a shared z label. This labels only our local copies, not the original
external import sources. SELinux is not disabled.

## Runtime requirements

Use a Vulkan driver/ICD appropriate for the GPU, ALSA, X11 or Wayland libraries,
xkbcommon, system fonts and a desktop session. doctor.sh prints ldd diagnostics
for the source-built binary. Native Debug output inspected during setup required
GLIBC_2.35; inspect the actual exported file after toolchain/dependency changes.
Debian 12 and Ubuntu 22.04 or newer provide a suitable glibc baseline for that
observed binary. Older systems need a compatible build/runtime environment.

Suggested runtime packages on a conventional mutable installation:

| Distribution | Runtime package examples |
| --- | --- |
| Debian 12 | libasound2, libxkbcommon0, libvulkan1, libwayland-client0, libx11-6, libxcursor1, libxrandr2, libxi6, fonts-dejavu-core |
| Ubuntu 22.04 | Same general package names as Debian 12 |
| Ubuntu 24.04 and newer | libasound2t64 replaces libasound2; check the release's package names |
| Fedora | alsa-lib, libxkbcommon, vulkan-loader, libX11, libXcursor, libXrandr, libXi, dejavu-sans-fonts |
| Arch | alsa-lib, libxkbcommon, vulkan-icd-loader, libx11, libxcursor, libxrandr, libxi, ttf-dejavu |
| Bazzite | Use installed host runtime where available, or Distrobox as described below |

Install the actual vendor/mesa Vulkan driver as appropriate; a Vulkan loader
alone does not provide a GPU implementation. Avoid changing GPU drivers merely
to run a documentation or headless check. Distribution package versions and
hardware availability can differ; verify missing libraries with doctor.sh.

## Bazzite

Prefer Bazzite's existing Podman tooling for builds. Do not use ordinary
dnf installation commands against the immutable host. If runtime libraries are
missing, use a Distrobox environment rather than automatically layering packages
onto the host. For example, build on the host, then create/enter a runtime box:

```sh
bash scripts/linux/verify.sh build-linux
distrobox create --name client-runtime --image ubuntu:24.04
distrobox enter client-runtime
# Inside the box: install required runtime libraries, enter this checkout,
# then run: bash scripts/linux/run.sh
```

Distrobox is designed to integrate desktop applications and the host environment.
Consult [Bazzite's Distrobox documentation](https://docs.bazzite.gg/Installing_and_Managing_Software/Distrobox/)
for its GUI/GPU integration and supported workflows. Creating that environment
is an explicit optional setup step, not something our scripts do automatically.

## Validation and troubleshooting

- Tests and CLI/headless checks can run without a desktop. They do not verify
  Vulkan rendering, audio-device playback, Wayland/X11 input or focus handling.
- The native client needs DISPLAY or WAYLAND_DISPLAY and the corresponding
  desktop/runtime access. Build containers do not automatically forward these.
- Our scripts do not start the original Windows client/server. Those binaries
  remain behavioral references and require their own compatible test environment.
- Missing engine or permission errors require normal container setup; do not
  substitute a host Rust build or disable protections to bypass access controls.
- SELinux/UID behavior follows the documented
  [Podman volume/user options](https://docs.podman.io/en/latest/markdown/podman-run.1.html).
  Native execution on each requested distro/GPU remains part of the release matrix.
