#!/usr/bin/env bash
# Offline verification works on Linux; Hyper-V capture is Windows-only.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
command=verify-protocol
sender=()
if [[ "${1:-}" = frames ]]; then
 [[ $# = 4 && ( "$2" = client || "$2" = server ) ]] || { echo 'Usage: protocol.sh frames client|server INPUT NEW_PRIVATE_REPORT.json' >&2; exit 2; }
 command=verify-frames;sender=("$2");shift 2
elif [[ "${1:-}" = packet ]]; then
 [[ $# = 4 ]] || { echo 'Usage: protocol.sh packet PROFILE PLAINTEXT_PACKET NEW_PRIVATE_REPORT.json' >&2; exit 2; }
 case "$2" in account-ack|admission|creation|user-info|walk|action) ;; *) exit 2;; esac
 command=inspect-packet;sender=("$2");shift 2
fi
[[ $# = 2 ]] || { echo 'Usage: protocol.sh INPUT NEW_PRIVATE_OUTPUT_DIRECTORY' >&2; exit 2; }
input=$(resolve_project_path "$1")
output=$(resolve_project_path "$2")
prepare_run rw
cargo_run run --locked -p client-tools -- "$command" /workspace "${sender[@]}" "/workspace/${input#"$REPO_ROOT/"}" "/workspace/${output#"$REPO_ROOT/"}"
