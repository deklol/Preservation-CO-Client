#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ "${1:-}" = --help ]]; then echo "Usage: run.sh [--release] [--assets PATH] [--map ID] [--body 1..4] [--scene] [--check-assets] [--help-only]"; exit 0; fi
profile=debug; assets="$REPO_ROOT/assets/5065"; options=(); help=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --release) profile=release; shift;;
        --assets) assets="${2:?Missing assets path}"; shift 2;;
        --map|--body) options+=("$1" "${2:?Missing option value}"); shift 2;;
        --check-assets|--scene) options+=("$1"); shift;;
        --help-only) help=true; shift;;
        *) echo "Unknown option: $1" >&2; exit 2;;
    esac
done
binary="$REPO_ROOT/dist/linux-x64/$profile/conquer-sandbox"
[[ -f "$binary" ]] || { echo "Build first: bash scripts/linux/verify.sh build-linux" >&2; exit 1; }
if "$help"; then exec "$binary" --help; fi
assets="$(resolve_project_path "$assets")"
exec "$binary" --assets "$assets" "${options[@]}"
