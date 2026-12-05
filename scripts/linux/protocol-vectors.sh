#!/usr/bin/env bash
# Public synthetic oracle generation/verification; no sockets or VM operations.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
[[ $# -ge 2 && $# -le 3 ]] || { echo 'Usage: protocol-vectors.sh generate NEW_PRIVATE_FIXTURE.json | verify NEW_PRIVATE_REPORT.json [FIXTURE.json]' >&2; exit 2; }
action=$1
output=$(resolve_project_path "$2")
[[ "$output" = "$REPO_ROOT/private-validation/"* && ! -e "$output" ]] || { echo 'Use a new private-validation output file.' >&2; exit 2; }
mkdir -p -- "$(dirname -- "$output")"
case "$action" in
 generate)
  [[ $# = 2 ]] || exit 2
  prepare_run ro
  "$ENGINE" "${RUN[@]}" --network none -v "$(dirname -- "$output"):/output:rw$LABEL" "$RUST_IMAGE" python3 /workspace/tools/protocol/generate_vectors.py /workspace "/output/$(basename -- "$output")"
  ;;
 verify)
  input=$(resolve_project_path "${3:-tools/protocol/vectors.json}")
  prepare_run ro
  container_output="/workspace/${output#"$REPO_ROOT/"}"
  "$ENGINE" "${RUN[@]}" -v "$(dirname -- "$output"):${container_output%/*}:rw$LABEL" "$RUST_IMAGE" cargo run --locked -p client-tools -- verify-protocol-vectors /workspace "/workspace/${input#"$REPO_ROOT/"}" "$container_output"
  ;;
 *) echo 'Specify generate or verify.' >&2; exit 2;;
esac
