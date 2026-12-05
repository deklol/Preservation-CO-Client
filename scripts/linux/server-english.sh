#!/usr/bin/env bash
# Optional private reference-server localization; no game runtime dependency.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ ${1:-} = --help ]]; then
 echo 'Usage: server-english.sh export|plan|patch input new-output; translate plan [--build-image]; events plan applied-patch new-output'
 exit 0
fi
[[ $# -ge 2 ]] || { echo 'Usage: server-english.sh export|plan|translate|patch input [new-output|--build-image]' >&2; exit 2; }
action=$1
directory=$(resolve_project_path "$2")
[[ -d "$directory" ]] || exit 2
select_engine
image=preservation-co-localization:zh-en
label=''
if [[ -r /sys/fs/selinux/enforce && $(cat /sys/fs/selinux/enforce) = 1 ]]; then label=',z'; fi
ownership=(--user "$(id -u):$(id -g)")
if [[ "$ENGINE" = podman ]]; then ownership=(--userns=keep-id "${ownership[@]}"); fi
if [[ "$action" = translate ]]; then
 if [[ ${3:-} = --build-image ]]; then "$ENGINE" build -f "$REPO_ROOT/tools/localization/Dockerfile" -t "$image" "$REPO_ROOT"; fi
 "$ENGINE" run --rm --network none --cpus 4 --memory 2g --cap-drop ALL --security-opt no-new-privileges "${ownership[@]}" -v "$REPO_ROOT/tools/localization:/tool:ro$label" -v "$directory:/work:rw$label" "$image" python /tool/translate.py /work
 exit
fi
parameters=()
if [[ "$action" = events ]]; then
 [[ $# = 4 ]] || exit 2
 applied=$(resolve_project_path "$3")
 [[ -f "$applied/changes.json" ]] || exit 2
 parameters+=("/workspace${applied#"$REPO_ROOT"}")
 output=$(resolve_project_path "$4")
else
 [[ $# = 3 ]] || exit 2
 output=$(resolve_project_path "$3")
fi
[[ ! -e "$output" ]] || { echo 'Use a new output directory; preserve existing evidence.' >&2; exit 2; }
case "$action" in
 export)
  [[ -f "$directory/PREPARED.json" ]] || exit 2
  mkdir -p -- "$output"
  "$ENGINE" run --rm --network none --cpus 2 --memory 2g --cap-drop ALL --security-opt no-new-privileges --entrypoint bash "${ownership[@]}" -e HOME=/tmp -e WINEPREFIX=/tmp/wine -v "$directory:/lab:ro$label" -v "$REPO_ROOT/scripts/linux:/scripts:ro$label" -v "$output:/evidence:rw$label" preservation-co-server-lab:bookworm /scripts/server-text-export.sh
  ;;
 plan|patch|events)
  prepare_run rw
  command=prepare-server-english
  [[ "$action" = plan ]] || command=build-server-english
  [[ "$action" != events ]] || command=build-server-english-events
  "$ENGINE" "${RUN[@]}" --network none "$RUST_IMAGE" cargo run --offline --locked -p client-tools -- "$command" /workspace "/workspace${directory#"$REPO_ROOT"}" "${parameters[@]}" "/workspace${output#"$REPO_ROOT"}"
  ;;
 *) exit 2;;
esac
