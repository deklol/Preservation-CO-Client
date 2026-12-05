#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
conquer=""; felix=""
while [[ $# -gt 0 ]]; do
    case "$1" in
        --conquer-root) conquer="${2:?Missing source root}"; shift 2;;
        --felixco-root) felix="${2:?Missing source root}"; shift 2;;
        --help) echo "Usage: import-references.sh --conquer-root PATH --felixco-root PATH"; exit 0;;
        *) echo "Unknown argument $1" >&2; exit 2;;
    esac
done
[[ -n "$conquer" && -n "$felix" ]] || { echo "Both source roots are required for the initial copy." >&2; exit 2; }
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
exec "$REPO_ROOT/dist/tools/linux-x64/client-tools" import-references "$REPO_ROOT" "$conquer" "$felix"
