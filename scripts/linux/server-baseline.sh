#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ ${1:-} = --help ]]; then echo 'Usage: server-baseline.sh prepare new-lab | unpack snapshot.zip new-private-output | build snapshot-directory patch-directory new-baseline | refresh snapshot-directory new-baseline | promote verified-new-baseline'; exit 0; fi
action=${1:-};shift || exit 2
prepare_run rw
tool() { "$ENGINE" "${RUN[@]}" --network none "$RUST_IMAGE" cargo run --offline --locked -p client-tools -- "$@"; }
inside() { printf '/workspace%s' "${1#"$REPO_ROOT"}"; }
case "$action" in
 promote)
  [[ $# = 1 ]] || exit 2
  baseline=$(resolve_project_path "$1")
  tool promote-server-baseline /workspace "$(inside "$baseline")";exit;;
 prepare)
  [[ $# = 1 ]] || exit 2
  output=$(resolve_project_path "$1");mkdir -p -- "$(dirname -- "$output")"
  tool prepare-server-lab /workspace "$(inside "$output")";exit;;
 unpack)
  [[ $# = 2 ]] || exit 2
  snapshot=$(resolve_project_path "$1");output=$(resolve_project_path "$2")
  tool unpack-vm-export /workspace "$(inside "$snapshot")" "$(inside "$output")";exit;;
 build) [[ $# = 3 ]] || exit 2;;
 refresh) [[ $# = 2 ]] || exit 2;;
 *) exit 2;;
esac
snapshot=$(resolve_project_path "$1")
patch=''
if [[ "$action" = refresh ]]; then
 output=$(resolve_project_path "$2")
else
 patch=$(resolve_project_path "$2");output=$(resolve_project_path "$3")
 [[ -f "$patch/manifest.json" ]] || exit 2
fi
[[ -d "$snapshot" && ! -e "$output" ]] || exit 2
mkdir -p -- "$(dirname -- "$output")" "$REPO_ROOT/private-validation/server-baseline"
work=$(mktemp -d "$REPO_ROOT/private-validation/server-baseline/build-XXXXXXXX")
mkdir -- "$work/patched" "$work/roundtrip" "$work/roundtrip-input"
lab="$REPO_ROOT/private-validation/server-lab/native01"
ownership=(--user "$(id -u):$(id -g)")
if [[ "$ENGINE" = podman ]]; then ownership=(--userns=keep-id "${ownership[@]}"); fi
smoke() {
 local input="$1" evidence="$2" patch_source="${3:-}"
 local mounts=(-v "$lab:/lab:ro$LABEL" -v "$REPO_ROOT/scripts/linux:/scripts:ro$LABEL" -v "$input:/snapshot:ro$LABEL" -v "$evidence:/evidence:rw$LABEL")
 if [[ -n "$patch_source" ]]; then mounts+=(-v "$patch_source:/patch:ro$LABEL"); fi
 "$ENGINE" run --rm --network none --cpus 2 --memory 2g --cap-drop ALL --security-opt no-new-privileges --entrypoint bash "${ownership[@]}" "${mounts[@]}" preservation-co-server-lab:bookworm /scripts/server-snapshot-smoke.sh
}
printf 'SQL baseline evidence: %s\n' "$work"
smoke "$snapshot" "$work/patched" "$patch"
tool normalize-server-sql "$(inside "$work/patched/cq.sql")" "$(inside "$work/roundtrip-input/cq.sql")"
cp -- "$snapshot/counts.tsv" "$work/roundtrip-input/counts.tsv"
cp -- "$work/roundtrip-input/cq.sql" "$work/roundtrip/input.sql"
smoke "$work/roundtrip-input" "$work/roundtrip"
final_args=(finalize-server-baseline /workspace "$(inside "$snapshot")" "$(inside "$work/patched")" "$(inside "$work/roundtrip")" "$(inside "$output")")
if [[ "$action" = refresh ]]; then final_args+=(/workspace/server/baseline); fi
tool "${final_args[@]}"
