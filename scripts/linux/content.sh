#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
[[ $# = 2 ]] || { echo 'Usage: content.sh audit|export-interface NEW_PRIVATE_OUTPUT' >&2; exit 2; }
case "$1" in audit) command=audit-content;;export-interface) command=export-interface;;*) exit 2;;esac
output=$(resolve_project_path "$2")
prepare_run rw
cargo_run run --offline --locked -p client-tools -- "$command" /workspace "/workspace/${output#"$REPO_ROOT/"}"
