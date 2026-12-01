#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ "${1:-}" = --help ]]; then echo 'Usage: server-lab.sh [inspect|image|prepare|prepare-client|configure-client|observe|observe-client|hold] [--lab PATH] [--client-address PRIVATE_IPV4 (configure-client only)]'; exit 0; fi
action="${1:-inspect}"; [[ $# -eq 0 ]] || shift
lab=private-validation/server-lab/run01
client_address=()
original_database=()
while [[ $# -gt 0 ]]; do
    case "$1" in --lab) lab="${2:?Missing lab path}"; shift 2;; --client-address) client_address=("${2:?Missing private IPv4}"); shift 2;; --original-db) original_database=(--original-db);shift;; *) echo "Unknown option $1" >&2; exit 2;; esac
done
if [[ ${#client_address[@]} -gt 0 && "$action" != configure-client ]]; then echo '--client-address applies only to configure-client.' >&2; exit 2; fi
if [[ ${#original_database[@]} -gt 0 && "$action" != prepare ]]; then echo '--original-db applies only to prepare.' >&2; exit 2; fi
case "$action" in inspect|image|prepare|prepare-client|configure-client|observe|observe-client|hold) ;; *) echo 'Unknown lab action' >&2; exit 2;; esac
select_engine
image=preservation-co-server-lab:bookworm
if [[ "$action" = image ]]; then "$ENGINE" build -f "$REPO_ROOT/tools/server-lab/Dockerfile" -t "$image" "$REPO_ROOT"; exit 0; fi
if [[ "$action" = inspect || "$action" = prepare || "$action" = prepare-client || "$action" = configure-client ]]; then
    bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
    tool="$REPO_ROOT/dist/tools/linux-x64/client-tools"
    if [[ "$action" = inspect ]]; then exec "$tool" inspect-server "$REPO_ROOT"; fi
    lab="$(resolve_project_path "$lab")"; mkdir -p -- "$(dirname -- "$lab")"
    command=prepare-server-lab; [[ "$action" != prepare-client ]] || command=prepare-lab-client
    [[ "$action" != configure-client ]] || command=configure-lab-client
    exec "$tool" "$command" "$REPO_ROOT" "$lab" "${client_address[@]}" "${original_database[@]}"
fi
lab="$(resolve_project_path "$lab")"
[[ -f "$lab/PREPARED.json" ]] || { echo 'Prepare this lab first.' >&2; exit 2; }
label=""; if [[ -r /sys/fs/selinux/enforce ]] && [[ "$(cat /sys/fs/selinux/enforce)" = 1 ]]; then label=",z"; fi
[[ "$action" != observe-client ]] || action=client
ownership=(--user "$(id -u):$(id -g)" -e HOME=/tmp)
[[ "$ENGINE" != podman ]] || ownership+=(--userns=keep-id)
exec "$ENGINE" run --rm --network none --cap-drop ALL --security-opt no-new-privileges \
    --pids-limit 512 --memory 3g --cpus 2 "${ownership[@]}" -v "$lab:/lab:rw$label" "$image" "$action"
