#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
[[ $# = 3 || ( $# = 4 && $1 = bundle ) ]] || { echo 'Usage: market.sh review|plan|patch|check-maps|check-spawns INPUT NEW_OUTPUT; market.sh bundle BASELINE PATCH NEW_OUTPUT' >&2; exit 2; }
case "$1" in review) command=review-market;;plan) command=plan-market;;patch) command=patch-market;;check-maps) command=check-market-maps;;check-spawns) command=check-market-spawns;;bundle) command=bundle-market-assets;;*) exit 2;;esac
input=$(resolve_project_path "$2");output=$(resolve_project_path "$3")
prepare_run rw
if [[ $1 = bundle ]]; then
 [[ $# = 4 ]] || exit 2
 destination=$(resolve_project_path "$4")
 cargo_run run --offline --locked -p client-tools -- "$command" /workspace "/workspace/${input#"$REPO_ROOT/"}" "/workspace/${output#"$REPO_ROOT/"}" "/workspace/${destination#"$REPO_ROOT/"}"
else
 cargo_run run --offline --locked -p client-tools -- "$command" /workspace "/workspace/${input#"$REPO_ROOT/"}" "/workspace/${output#"$REPO_ROOT/"}"
fi
