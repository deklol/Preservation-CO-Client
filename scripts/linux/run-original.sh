#!/usr/bin/env bash
# The original client is Windows-only. Linux reference startup uses the isolated Wine lab.
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)"
exec bash "$root/scripts/linux/server-lab.sh" observe-client "$@"
