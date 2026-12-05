#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
[[ $# -ge 2 ]] || { echo 'Usage: network.sh smoke REPORT | dialog REPORT NPC_ID [ACCOUNT_IP:PORT GAME_IP:PORT] | probe REPORT [ACCOUNT_IP:PORT GAME_IP:PORT] | movement REPORT TARGET_X TARGET_Y [ACCOUNT_IP:PORT GAME_IP:PORT] (new private reports only; check target collision first)' >&2; exit 2; }
action=$1; output=$(resolve_project_path "$2"); shift 2
[[ "$output" = "$REPO_ROOT/private-validation/"* && ! -e "$output" ]] || { echo 'Use a new private-validation report.' >&2; exit 2; }
mkdir -p -- "$(dirname -- "$output")"
prepare_run rw
case "$action" in
 combat)
  [[ $# = 0 ]] || exit 2
  [[ $("$ENGINE" inspect --format '{{.State.Running}}' preservation-co-actors-combat-01) = true ]] || exit 1
  [[ $("$ENGINE" inspect --format '{{range .Mounts}}{{if eq .Destination "/lab"}}{{.Source}}{{end}}{{end}}' preservation-co-actors-combat-01) = "$REPO_ROOT/private-validation/server-lab/actors-combat-01" ]] || { echo 'Unexpected combat fixture mount.' >&2;exit 1; }
  [[ $("$ENGINE" port preservation-co-actors-combat-bridge-01 9958/tcp) = 127.0.0.1:49958 && $("$ENGINE" port preservation-co-actors-combat-bridge-01 5816/tcp) = 127.0.0.1:45816 ]] || exit 1
  bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
  "$REPO_ROOT/dist/tools/linux-x64/client-tools" lab-combat-probe "$REPO_ROOT" "$output";;
 items)
  [[ $# = 1 ]] || { echo 'Usage: network.sh items NEW_REPORT shop|equipment|warehouse|attributes|items|actions' >&2;exit 2; }
  bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
  "$REPO_ROOT/dist/tools/linux-x64/client-tools" lab-item-probe "$REPO_ROOT" "$output" "$1";;
 smoke) [[ $# = 0 ]] || exit 2; cargo_run run --locked -p client-tools -- network-smoke /workspace "/workspace/${output#"$REPO_ROOT/"}";;
 probe)
  [[ $# = 0 || $# = 2 ]] || exit 2
  # A container's loopback is its own namespace. Build first, then run the native
  # Linux tool against ports published to the host's loopback.
  bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
  "$REPO_ROOT/dist/tools/linux-x64/client-tools" lab-session-probe "$REPO_ROOT" "${1:-127.0.0.1:9958}" "${2:-127.0.0.1:5816}" "$output";;
 movement)
  [[ $# = 2 || $# = 4 ]] || exit 2
  bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
  "$REPO_ROOT/dist/tools/linux-x64/client-tools" lab-movement-probe "$REPO_ROOT" "${3:-127.0.0.1:9958}" "${4:-127.0.0.1:5816}" "$output" "$1" "$2";;
 dialog)
  [[ $# = 1 || $# = 3 ]] || exit 2
  bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
  "$REPO_ROOT/dist/tools/linux-x64/client-tools" lab-dialog-probe "$REPO_ROOT" "${2:-127.0.0.1:9958}" "${3:-127.0.0.1:5816}" "$output" "$1";;
 creation)
  [[ $# = 5 ]] || { echo 'Usage: network.sh creation NEW_REPORT NAME BODY PROFESSION FIXTURE_ACCOUNT_IP:PORT FIXTURE_GAME_IP:PORT' >&2;exit 2; }
  bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
  "$REPO_ROOT/dist/tools/linux-x64/client-tools" lab-create-probe "$REPO_ROOT" "$4" "$5" "$output" "$1" "$2" "$3";;
 *) echo 'Specify smoke, probe, movement, dialog, creation, items or combat.' >&2; exit 2;;
esac
