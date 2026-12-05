#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
[[ $# = 2 ]] || { echo 'Usage: content.sh audit|combat-assets|export-interface NEW_PRIVATE_OUTPUT' >&2; exit 2; }
input=/workspace
case "$1" in audit) command=audit-content;;combat-assets) command=audit-combat-assets;input=/workspace/assets/5065;;export-interface) command=export-interface;;*) exit 2;;esac
output=$(resolve_project_path "$2")
prepare_run rw
cargo_run run --offline --locked -p client-tools -- "$command" "$input" "/workspace/${output#"$REPO_ROOT/"}"
