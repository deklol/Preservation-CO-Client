#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ "${1:-}" = --help ]]; then echo "Usage: rea.sh [image|analyze|imports|search|trace|decompile] [--binary PATH] [--query TEXT] [--output PATH]"; exit 0; fi
action="${1:-analyze}"; [[ $# -eq 0 ]] || shift
binary="$REPO_ROOT/assets/5065/Conquer.exe"; query=""; output="$REPO_ROOT/private-validation/rea"
while [[ $# -gt 0 ]]; do
    case "$1" in
        --binary) binary="${2:?Missing binary path}"; shift 2;;
        --query) query="${2:?Missing query}"; shift 2;;
        --output) output="${2:?Missing output path}"; shift 2;;
        *) echo "Unknown option $1" >&2; exit 2;;
    esac
done
select_engine
image=preservation-co-rea:6.10.1
if [[ "$action" = image ]]; then
    archive="$REPO_ROOT/references/tool-downloads/ghidra_12.2.zip"
    mkdir -p -- "$(dirname -- "$archive")"
    label=""; if [[ -r /sys/fs/selinux/enforce ]] && [[ "$(cat /sys/fs/selinux/enforce)" = 1 ]]; then label=",z"; fi
    if [[ ! -f "$archive" ]]; then
        "$ENGINE" run --rm -v "$(dirname -- "$archive"):/downloads:rw$label" "$RUST_IMAGE" curl --fail --location --output /downloads/ghidra_12.2.zip https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_12.2_build/ghidra_12.2_PUBLIC_20261016.zip
    fi
    "$ENGINE" build -f "$REPO_ROOT/tools/rea/Dockerfile" -t "$image" "$REPO_ROOT"
    exit 0
fi
binary="$(resolve_project_path "$binary")"; [[ -f "$binary" ]] || { echo "Import references first." >&2; exit 1; }
output="$(resolve_project_path "$output")"; mkdir -p -- "$output"
name="$(basename -- "$binary")"; digest="$(sha256sum -- "$binary")"; digest="${digest%% *}"
key="$(printf '%s' "$name" | tr -c '[:alnum:]_.-' '_')-$digest"
target="/target/$name"
case "$action" in
    analyze) args=(analyze "$target");;
    imports) args=(inspect-pe-imports "$target");;
    search) args=(search "$target" --pattern "${query:?--query is required}");;
    trace) args=(trace "$target" --query "${query:?--query is required}");;
    decompile) args=(decompile "$target" --procedure "${query:?--query is required}");;
    *) echo "Unknown action $action" >&2; exit 2;;
esac
if [[ "$action" != imports ]]; then args+=(--provider ghidra --snapshot "/evidence/$key.snapshot.json"); fi
label=""; if [[ -r /sys/fs/selinux/enforce ]] && [[ "$(cat /sys/fs/selinux/enforce)" = 1 ]]; then label=",z"; fi
ownership=(); if [[ "$ENGINE" = podman ]]; then ownership+=(--userns=keep-id --user "$(id -u):$(id -g)"); else ownership+=(--user "$(id -u):$(id -g)"); fi
destination="$(mktemp "$output/$key-$action-XXXXXX.json")"
if ! "$ENGINE" run --rm --network none -e HOME=/tmp -e JAVA_TOOL_OPTIONS=-Duser.home=/tmp "${ownership[@]}" -v "$(dirname -- "$binary"):/target:ro$label" -v "$output:/evidence:rw$label" "$image" "${args[@]}" --json > "$destination"; then
    echo "REA failed; inspect $destination" >&2; exit 1
fi
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
"$REPO_ROOT/dist/tools/linux-x64/client-tools" validate-evidence "$destination"
printf '%s\n' "$destination"
