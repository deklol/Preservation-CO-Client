#!/usr/bin/env bash
# Shared Bash container setup for Debian/Ubuntu, Fedora, Arch and Bazzite.
set -euo pipefail
REPO_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)"
RUST_IMAGE=preservation-co-rust:1.95.0
resolve_project_path() {
    local path="$1"
    [[ "$path" = /* ]] || path="$REPO_ROOT/$path"
    path="$(realpath -m -- "$path")"
    case "$path" in "$REPO_ROOT"/*) printf '%s\n' "$path";; *) echo "Use repository-local paths; import references first." >&2; return 1;; esac
}
select_engine() {
    ENGINE="${CONTAINER_ENGINE:-}"
    if [[ -z "$ENGINE" ]]; then
        if command -v podman >/dev/null 2>&1; then ENGINE=podman; else ENGINE=docker; fi
    fi
    case "$ENGINE" in docker|podman) ;; *) echo "CONTAINER_ENGINE must be docker or podman" >&2; return 1;; esac
    command -v "$ENGINE" >/dev/null || { echo "Install/configure Docker or Podman first." >&2; return 1; }
}
prepare_run() {
    select_engine
    local access="${1:-ro}" label="" volume_access=""
    if [[ -r /sys/fs/selinux/enforce ]] && [[ "$(cat /sys/fs/selinux/enforce)" = 1 ]]; then label=",z"; fi
    RUN=(run --rm -e CARGO_HOME=/cargo -e HOME=/tmp)
    if [[ "$ENGINE" = podman ]]; then
        RUN+=(--userns=keep-id --user "$(id -u):$(id -g)")
        volume_access=":U"
    else
        # Only named build caches are initialized as root; project files keep host ownership.
        "$ENGINE" run --rm -v preservation-client-linux-cargo:/registry -v preservation-client-linux-target:/target "$RUST_IMAGE" sh -c 'if [ "$(stat -c %u /registry)" != "$1" ] || [ "$(stat -c %u /target)" != "$1" ]; then chown -R "$1:$2" /registry /target; fi' sh "$(id -u)" "$(id -g)"
        RUN+=(--user "$(id -u):$(id -g)")
    fi
    LABEL="$label"
    RUN+=(-v "$REPO_ROOT:/workspace:$access$label"
        -v "preservation-client-linux-cargo:/cargo$volume_access"
        -v "preservation-client-linux-target:/build/target$volume_access")
}
cargo_run() { "$ENGINE" "${RUN[@]}" "$RUST_IMAGE" cargo "$@"; }
