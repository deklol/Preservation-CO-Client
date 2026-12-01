#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ "${1:-}" = --help ]]; then echo 'Usage: flash.sh [image|inspect] [--movie PATH] [--output PATH] [--frames RANGES] [--sprites IDS]'; exit 0; fi
action="${1:-inspect}"; [[ $# -eq 0 ]] || shift
movie=assets/5065/data/main/start.dat; output=private-validation/flash; frames=1,2,5,15,30; sprites=""
while [[ $# -gt 0 ]]; do
    case "$1" in
        --movie) movie="${2:?Missing movie path}"; shift 2;;
        --output) output="${2:?Missing output path}"; shift 2;;
        --frames) frames="${2:?Missing frame ranges}"; shift 2;;
        --sprites) sprites="${2:?Missing sprite IDs}"; shift 2;;
        *) echo "Unknown option $1" >&2; exit 2;;
    esac
done
[[ "$frames" =~ ^[0-9,-]+$ && ( -z "$sprites" || "$sprites" =~ ^[0-9]+(,[0-9]+)*$ ) ]] || { echo 'Invalid frame/sprite selection' >&2; exit 2; }
select_engine
image=preservation-co-flash:26.6.0
label=""; if [[ -r /sys/fs/selinux/enforce ]] && [[ "$(cat /sys/fs/selinux/enforce)" = 1 ]]; then label=",z"; fi
ownership=(--user "$(id -u):$(id -g)" -e HOME=/tmp -e JAVA_TOOL_OPTIONS=-Duser.home=/tmp)
[[ "$ENGINE" != podman ]] || ownership+=(--userns=keep-id)
if [[ "$action" = image ]]; then
    directory="$REPO_ROOT/references/tool-downloads"; mkdir -p -- "$directory"
    if [[ ! -f "$directory/ffdec_26.6.0.zip" ]]; then
        "$ENGINE" run --rm "${ownership[@]}" -v "$directory:/downloads:rw$label" "$RUST_IMAGE" curl --fail --location --output /downloads/ffdec_26.6.0.zip https://github.com/jindrapetrik/jpexs-decompiler/releases/download/version26.6.0/ffdec_26.6.0.zip
    fi
    exec "$ENGINE" build -f "$REPO_ROOT/tools/flash/Dockerfile" -t "$image" "$REPO_ROOT"
fi
[[ "$action" = inspect ]] || { echo 'Use image or inspect' >&2; exit 2; }
movie="$(resolve_project_path "$movie")"; [[ -f "$movie" ]] || { echo 'Movie not found' >&2; exit 2; }
output="$(resolve_project_path "$output")"; mkdir -p -- "$output"
digest="$(sha256sum -- "$movie")"; digest="${digest%% *}"
name="$(basename -- "$movie")"; output="$(mktemp -d "$output/${name%.*}-${digest:0:12}-XXXXXXXX")"
run=(run --rm --network none --cap-drop ALL --security-opt no-new-privileges --memory 2g --cpus 2 "${ownership[@]}"
    -v "$(dirname -- "$movie"):/input:ro$label" -v "$output:/evidence:rw$label" "$image")
"$ENGINE" "${run[@]}" -onerror abort -timeout 30 -exportTimeout 120 -select "$frames" -export script,text,image,frame,button /evidence/export "/input/$name" >"$output/export.log" 2>&1
"$ENGINE" "${run[@]}" -swf2xml "/input/$name" /evidence/movie.xml >"$output/xml.log" 2>&1
if [[ -n "$sprites" ]]; then
    selection=""; IFS=, read -ra sprite_ids <<< "$sprites"
    for id in "${sprite_ids[@]}"; do selection+="${selection:+,}$id:$frames"; done
    "$ENGINE" "${run[@]}" -onerror abort -exportTimeout 120 -selectid "$sprites" -select "$selection" -export sprite /evidence/components "/input/$name" >"$output/sprites.log" 2>&1
fi
printf 'JPEXS 26.6.0\nSHA256 %s\nFrames %s\nSprites %s\nActionScript executed: false\n' "$digest" "$frames" "$sprites" > "$output/input.txt"
printf '%s\n' "$output"
