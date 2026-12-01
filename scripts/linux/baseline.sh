#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ "${1:-}" = --help ]]; then echo 'Usage: baseline.sh [snapshot|verify] [--assets PATH] [--manifest PATH]'; exit 0; fi
action="${1:-verify}"; [[ $# -eq 0 ]] || shift
assets=assets/5065; manifest=private-validation/baselines/5065-original.json
while [[ $# -gt 0 ]]; do
    case "$1" in
        --assets) assets="${2:?Missing assets path}"; shift 2;;
        --manifest) manifest="${2:?Missing manifest path}"; shift 2;;
        *) echo "Unknown argument $1" >&2; exit 2;;
    esac
done
case "$action" in snapshot|verify) ;; *) echo 'Use snapshot or verify' >&2; exit 2;; esac
assets="$(resolve_project_path "$assets")"; manifest="$(resolve_project_path "$manifest")"
if [[ "$action" = snapshot ]]; then mkdir -p -- "$(dirname -- "$manifest")"; fi
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
exec "$REPO_ROOT/dist/tools/linux-x64/client-tools" "reference-$action" "$assets" "$manifest"
