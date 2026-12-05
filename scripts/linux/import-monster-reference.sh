#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ ${1:-} = --help ]]; then echo 'Usage: import-monster-reference.sh /supplied/5721/Code'; exit 0; fi
[[ $# = 1 ]] || exit 2
# The explicit importer runs natively to read the owner's external source path.
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
"$REPO_ROOT/dist/tools/linux-x64/client-tools" import-monster-reference "$REPO_ROOT" "$1"
