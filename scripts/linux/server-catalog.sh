#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ ${1:-} = --help ]]; then echo 'Usage: server-catalog.sh prepared-lab new-output-directory'; exit 0; fi
[[ $# = 2 ]] || exit 2
lab=$(resolve_project_path "$1")
output=$(resolve_project_path "$2")
[[ -f "$lab/PREPARED.json" && ! -e "$output" ]] || { echo 'Use a prepared lab and a new output directory.' >&2; exit 2; }
prepare_run rw
ownership=(--user "$(id -u):$(id -g)")
if [[ "$ENGINE" = podman ]]; then ownership=(--userns=keep-id "${ownership[@]}"); fi
mkdir -p -- "$output"
"$ENGINE" run --rm --network none --cpus 2 --memory 2g --cap-drop ALL --security-opt no-new-privileges --entrypoint bash "${ownership[@]}" -e HOME=/tmp -e WINEPREFIX=/tmp/wine -v "$lab:/lab:ro$LABEL" -v "$REPO_ROOT/scripts/linux:/scripts:ro$LABEL" -v "$output:/evidence:rw$LABEL" preservation-co-server-lab:bookworm /scripts/server-catalog-export.sh
"$ENGINE" "${RUN[@]}" --network none "$RUST_IMAGE" cargo run --offline --locked -p client-tools -- admin-catalog /workspace "/workspace${output#"$REPO_ROOT"}" "/workspace${output#"$REPO_ROOT"}/catalog.md"
