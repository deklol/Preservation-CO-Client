#!/usr/bin/env bash
# Docker/Podman backend only; host/guest networking is configured separately.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
action="${1:-status}"; [[ $# -eq 0 ]] || shift
lab=private-validation/server-lab/interactive01
name=preservation-co-interactive
creation_id=0
while [[ $# -gt 0 ]]; do case "$1" in --lab) lab="${2:?Missing lab path}";shift 2;; --name) name="${2:?Missing container name}";shift 2;; --creation-account-id) creation_id="${2:?Missing fixture ID}";shift 2;; *) echo 'Unknown option' >&2;exit 2;; esac; done
[[ "$creation_id" =~ ^[0-9]{1,10}$ ]] || exit 2
[[ "$creation_id" = 0 || "$name" = preservation-co-creation-* ]] || { echo 'Creation fixtures need their own preservation-co-creation-* container.' >&2;exit 2; }
[[ "$name" =~ ^preservation-co-[a-z0-9-]+$ ]] || { echo 'Invalid lab container name.' >&2; exit 2; }
select_engine
network=preservation-co-lab-private
case "$action" in
    status) exec "$ENGINE" ps -a --filter "name=^/$name$" --format '{{.ID}} {{.Status}} {{.Ports}}';;
    stop) exec "$ENGINE" stop --time 10 "$name";;
    start) ;;
    *) echo 'Usage: interactive-server.sh [start|status|stop] [--lab PATH]' >&2;exit 2;;
esac
[[ -z "$("$ENGINE" ps -a --filter "name=^/$name$" --format '{{.ID}}')" ]] || { echo 'Preserve the existing named container first.' >&2;exit 2; }
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
tool="$REPO_ROOT/dist/tools/linux-x64/client-tools"
lab="$(resolve_project_path "$lab")"
[[ "$creation_id" = 0 || ! -e "$lab" ]] || { echo 'Creation checks require a new lab directory.' >&2;exit 2; }
[[ -f "$lab/PREPARED.json" ]] || "$tool" prepare-server-lab "$REPO_ROOT" "$lab"
mkdir -p "$lab/bin"
cp "$tool" "$lab/bin/client-tools"
image=preservation-co-server-lab:interactive
"$ENGINE" build -f "$REPO_ROOT/tools/server-lab/Dockerfile" -t "$image" "$REPO_ROOT"
if [[ -z "$("$ENGINE" network ls --filter "name=^$network$" --format '{{.Name}}')" ]]; then "$ENGINE" network create --internal --label preservation.client.lab=interactive "$network";fi
[[ "$("$ENGINE" network inspect --format '{{.Internal}} {{index .Labels "preservation.client.lab"}}' "$network")" = 'true interactive' ]] || { echo 'Dedicated internal network required.' >&2;exit 2; }
label='';if [[ -r /sys/fs/selinux/enforce && "$(cat /sys/fs/selinux/enforce)" = 1 ]];then label=',z';fi
ownership=(--user "$(id -u):$(id -g)" -e HOME=/tmp);[[ "$ENGINE" != podman ]] || ownership+=(--userns=keep-id)
exec "$ENGINE" run -d --name "$name" --label preservation.client.lab=interactive --network "$network" \
    --cap-drop ALL --security-opt no-new-privileges \
    --pids-limit 512 --memory 3g --cpus 2 "${ownership[@]}" -e LAB_REDIRECT_IP=10.50.65.1 -e "LAB_CREATION_ACCOUNT_ID=$creation_id" -v "$lab:/lab:rw$label" "$image" interactive
