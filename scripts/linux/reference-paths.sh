#!/usr/bin/env bash
# Optional convenience variables; source this file in Bash.
_client_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)"
export CLIENT_ASSETS="$_client_root/assets/5065"
export CLIENT_REFERENCE_ROOT="$_client_root/references/conquer"
export CLIENT_TQ_SERVER="$CLIENT_REFERENCE_ROOT/TQServer"
export CLIENT_EMULATORS="$CLIENT_REFERENCE_ROOT/emulators"
export CLIENT_LOADER_ARCHIVE="$CLIENT_REFERENCE_ROOT/Loader.rar"
export FELIXCO_REFERENCE_ROOT="$_client_root/references/felixco"
unset _client_root
