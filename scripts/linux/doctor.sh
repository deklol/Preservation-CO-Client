#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ -r /etc/os-release ]]; then
    source /etc/os-release
    printf 'Distribution: %s\n' "${PRETTY_NAME:-unknown}"
fi
printf 'Repository: %s\n' "$REPO_ROOT"
getconf GNU_LIBC_VERSION || true
for program in docker podman bash realpath; do command -v "$program" || true; done
printf 'DISPLAY=%s WAYLAND_DISPLAY=%s\n' "${DISPLAY:-unset}" "${WAYLAND_DISPLAY:-unset}"
binary="$REPO_ROOT/dist/linux-x64/debug/conquer-sandbox"
if [[ -f "$binary" ]]; then ldd "$binary"; fi
echo "See docs/linux.md for Debian/Ubuntu, Fedora, Arch and Bazzite requirements."
