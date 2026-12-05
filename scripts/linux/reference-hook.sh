#!/usr/bin/env bash
# Cross-build the Windows x86 reference hook; the rewritten game stays native.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
select_engine
image=preservation-co-lab-rust:1.77.2-x86
if [[ "${1:-}" = --build-image && $# = 1 ]]; then
    "$ENGINE" build -f "$REPO_ROOT/tools/server-lab/Dockerfile.windows-x86" -t "$image" "$REPO_ROOT"
elif [[ $# -gt 0 ]]; then
    echo 'Usage: reference-hook.sh [--build-image]' >&2; exit 2
fi
# Reuse the ownership/SELinux-aware container setup, with this helper's toolchain.
RUST_IMAGE="$image"
prepare_run
RUN+=(--network none -e CARGO_TARGET_DIR=/build/target)
output="$REPO_ROOT/dist/tools/windows-x86/reference-hook"
mkdir -p "$output"
"$ENGINE" "${RUN[@]}" "$image" cargo test --locked --manifest-path tools/reference-hook/Cargo.toml
for file in Conquer.exe Net.dll; do
    "$ENGINE" "${RUN[@]}" "$image" cargo run --locked --manifest-path tools/reference-hook/Cargo.toml -- --inspect "assets/5065/$file"
done
"$ENGINE" "${RUN[@]}" "$image" cargo build --locked --release --target i686-pc-windows-gnu --manifest-path tools/reference-hook/Cargo.toml
"$ENGINE" "${RUN[@]}" -v "$output:/artifacts:rw$LABEL" "$image" cp /build/target/i686-pc-windows-gnu/release/reference-launcher.exe /build/target/i686-pc-windows-gnu/release/reference_hook.dll /artifacts/
