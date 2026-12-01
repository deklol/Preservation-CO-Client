#!/usr/bin/env bash
# Inspect copied MP4 references; write only new private evidence directories.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ $# -lt 2 ]]; then
    echo 'Usage: reference-video.sh <repo-mp4> <new-private-output> [--interval 1..30] [--build-image]' >&2; exit 2
fi
input_file="$(resolve_project_path "$1")"; output="$(resolve_project_path "$2")"; shift 2
interval=5; build_image=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --build-image) build_image=true; shift;;
        --interval) [[ $# -ge 2 && "$2" =~ ^([1-9]|[12][0-9]|30)$ ]] || { echo 'Interval must be 1..30 seconds.' >&2; exit 2; }; interval="$2"; shift 2;;
        *) echo "Unknown argument: $1" >&2; exit 2;;
    esac
done
image=preservation-co-video:bookworm
select_engine
if "$build_image"; then "$ENGINE" build -f "$REPO_ROOT/tools/video/Dockerfile" -t "$image" "$REPO_ROOT"; fi
[[ -f "$input_file" && "$input_file" = *.mp4 && "$output" = "$REPO_ROOT/private-validation/"* && ! -e "$output" ]] || { echo 'Choose a copied MP4 and a new private-validation output directory.' >&2; exit 2; }
mkdir -p "$output"
label=''
if [[ -r /sys/fs/selinux/enforce ]] && [[ "$(cat /sys/fs/selinux/enforce)" = 1 ]]; then label=',z'; fi
run=(run --rm --network none -e HOME=/tmp -v "$(dirname -- "$input_file"):/input:ro$label" -v "$output:/evidence:rw$label")
if [[ "$ENGINE" = podman ]]; then run+=(--userns=keep-id); fi
run+=(--user "$(id -u):$(id -g)")
"$ENGINE" "${run[@]}" "$image" ffprobe -v error -show_entries format=duration:stream=codec_type,codec_name,width,height,r_frame_rate,sample_rate,channels -of json "/input/$(basename -- "$input_file")" > "$output/metadata.json"
"$ENGINE" "${run[@]}" "$image" ffmpeg -hide_banner -loglevel error -nostdin -n -i "/input/$(basename -- "$input_file")" -an -vf "fps=1/$interval,scale=1280:-2" -frames:v 240 /evidence/frame-%04d.jpg
"$ENGINE" "${run[@]}" "$image" ffmpeg -hide_banner -loglevel error -nostdin -n -framerate 1 -i /evidence/frame-%04d.jpg -vf scale=320:-2,tile=4x4 -fps_mode vfr /evidence/contact-%02d.jpg
printf 'Reference frames/contact sheets: %s (%s-second samples, maximum 240 frames).\n' "$output" "$interval"
