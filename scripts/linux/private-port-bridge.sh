#!/usr/bin/env bash
# Fixed-destination TCP proxy; the legacy backend stays internal-only.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
action=${1:-status}; [[ $# = 0 ]] || shift
backend=preservation-co-interactive; name=preservation-co-port-bridge
lab=private-validation/server-lab/interactive01; auth=19958; game=15816; capture=1
server_clock=1
internal=preservation-co-lab-private; loopback=preservation-co-lab-loopback
while [[ $# -gt 0 ]]; do case "$1" in
 --backend) backend=${2:?Missing backend};shift 2;;
 --name) name=${2:?Missing bridge name};shift 2;;
 --loopback-network) loopback=${2:?Missing publishing network};shift 2;;
 --lab) lab=${2:?Missing lab};shift 2;;
 --account-port) auth=${2:?Missing port};shift 2;;
 --game-port) game=${2:?Missing port};shift 2;;
 --no-capture) capture=0;shift;;
 --no-server-clock) server_clock=0;shift;;
 *) echo 'Unknown bridge option.' >&2;exit 2;;
esac;done
[[ "$backend" =~ ^preservation-co-[a-z0-9-]+$ && "$name" =~ ^preservation-co-[a-z0-9-]+$ && "$auth" =~ ^[0-9]{1,5}$ && "$game" =~ ^[0-9]{1,5}$ ]] || exit 2
[[ "$loopback" =~ ^preservation-co-[a-z0-9-]+$ ]] || exit 2
[[ $((10#$auth)) -ge 1 && $((10#$auth)) -le 65535 && $((10#$game)) -ge 1 && $((10#$game)) -le 65535 ]] || exit 2
select_engine
case "$action" in
 status) exec "$ENGINE" ps -a --filter "name=^/$name$" --format '{{.ID}} {{.Status}} {{.Ports}}';;
 stop) exec "$ENGINE" stop --time 5 "$name";;
 start) ;;
 *) echo 'Usage: private-port-bridge.sh start|status|stop [--backend NAME] [--name NAME] [--lab PATH] [--account-port PORT] [--game-port PORT] [--no-capture] [--no-server-clock]' >&2;exit 2;;
esac
[[ -z "$("$ENGINE" ps -a --filter "name=^/$name$" --format '{{.ID}}')" ]] || { echo 'Preserve the existing bridge first.' >&2;exit 2; }
[[ "$("$ENGINE" inspect --format '{{.State.Running}} {{index .Config.Labels "preservation.client.lab"}} {{len .NetworkSettings.Networks}}' "$backend")" = 'true interactive 1' ]] || { echo 'Expected a running isolated lab backend.' >&2;exit 2; }
[[ "$("$ENGINE" network inspect --format '{{.Internal}} {{index .Labels "preservation.client.lab"}}' "$internal")" = 'true interactive' ]] || exit 2
address=$("$ENGINE" inspect --format "{{(index .NetworkSettings.Networks \"$internal\").IPAddress}}" "$backend")
[[ "$address" =~ ^(10\.|172\.(1[6-9]|2[0-9]|3[01])\.|192\.168\.)[0-9.]+$ ]] || exit 2
lab=$(resolve_project_path "$lab")
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
bin="$lab/bin/port-bridge"; mkdir -p -- "$bin"
cp -- "$REPO_ROOT/dist/tools/linux-x64/client-tools" "$bin/client-tools"
evidence=$(mktemp -d "$lab/game-wire-XXXXXXXX")
if [[ -z "$("$ENGINE" network ls --filter "name=^$loopback$" --format '{{.Name}}')" ]];then "$ENGINE" network create --label preservation.client.lab=loopback-proxy "$loopback";fi
[[ "$("$ENGINE" network inspect --format '{{.Internal}} {{index .Labels "preservation.client.lab"}} {{len .Containers}}' "$loopback")" = 'false loopback-proxy 0' ]] || { echo 'Expected an empty dedicated publishing network.' >&2;exit 2; }
label='';[[ ! -r /sys/fs/selinux/enforce || $(cat /sys/fs/selinux/enforce) != 1 ]] || label=',z'
ownership=(--user "$(id -u):$(id -g)"); [[ "$ENGINE" != podman ]] || ownership+=(--userns=keep-id)
"$ENGINE" run -d --name "$name" --label preservation.client.lab=loopback-proxy --network "$loopback" \
 -p "127.0.0.1:$auth:9958" -p "127.0.0.1:$game:5816" --read-only --cap-drop ALL --security-opt no-new-privileges \
 --sysctl net.ipv4.ip_forward=0 --pids-limit 64 --memory 128m --cpus 1 "${ownership[@]}" \
 -e "LAB_CAPTURE_GAME=$capture" -e "LAB_SERVER_CLOCK=$server_clock" -v "$evidence:/evidence:rw$label" -v "$bin:/proxy:ro$label" \
 --entrypoint /proxy/client-tools preservation-co-server-lab:interactive lab-port-bridge "$address"
"$ENGINE" network connect "$internal" "$name"
actual=$("$ENGINE" inspect --format '{{range (index .NetworkSettings.Ports "9958/tcp")}}{{.HostIp}}:{{.HostPort}}{{end}} {{range (index .NetworkSettings.Ports "5816/tcp")}}{{.HostIp}}:{{.HostPort}}{{end}}' "$name")
[[ "$actual" = "127.0.0.1:$auth 127.0.0.1:$game" ]] || { echo 'Actual loopback bindings are missing.' >&2;exit 2; }
echo "Verified loopback publishing: $auth -> account, $game -> game; backend remains isolated."
