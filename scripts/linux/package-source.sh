#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
bash "$REPO_ROOT/scripts/linux/verify.sh" build-tools
exec "$REPO_ROOT/dist/tools/linux-x64/client-tools" package-source "$REPO_ROOT"
