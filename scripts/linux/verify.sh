#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
usage() { echo "Usage: bash scripts/linux/verify.sh [tests|format|build-linux|build-windows|build-tools|windows-check|check-assets|audit-assets|audit-dat|check-references|all] [--build-image] [--release] [--assets PATH] [--map ID]"; }
if [[ "${1:-}" = --help || "${1:-}" = -h ]]; then usage; exit 0; fi
action="${1:-tests}"; [[ $# -eq 0 ]] || shift
profile=debug; assets="$REPO_ROOT/assets/5065"; map=""; image=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --build-image) image=true; shift;;
        --release) profile=release; shift;;
        --assets) assets="${2:?--assets requires a path}"; shift 2;;
        --map) map="${2:?--map requires an ID}"; shift 2;;
        *) usage >&2; exit 2;;
    esac
done
case "$action" in tests|format|build-linux|build-windows|build-tools|windows-check|check-assets|audit-assets|audit-dat|check-references|all) ;; *) usage >&2; exit 2;; esac
select_engine
if "$image"; then "$ENGINE" build -f "$REPO_ROOT/tools/Dockerfile.rust" -t "$RUST_IMAGE" "$REPO_ROOT"; fi
access=ro; [[ "$action" != format ]] || access=rw
prepare_run "$access"
if [[ "$action" = format ]]; then cargo_run fmt --all; exit 0; fi
if [[ "$action" = build-linux || "$action" = build-windows || "$action" = build-tools ]]; then
    target=x86_64-unknown-linux-gnu; platform=linux-x64; package=conquer-sandbox; binary=conquer-sandbox
    if [[ "$action" = build-windows ]]; then target=x86_64-pc-windows-gnu; platform=windows-x64; binary=conquer-sandbox.exe; fi
    if [[ "$action" = build-tools ]]; then package=client-tools; binary=client-tools; fi
    build=(build --locked -p "$package" --target "$target")
    [[ "$profile" != release ]] || build+=(--release)
    cargo_run "${build[@]}"
    output="$REPO_ROOT/dist/$platform/$profile"
    [[ "$action" != build-tools ]] || output="$REPO_ROOT/dist/tools/linux-x64"
    mkdir -p -- "$output"
    "$ENGINE" "${RUN[@]}" -v "$output:/artifacts:rw$LABEL" "$RUST_IMAGE" cp "/build/target/$target/$profile/$binary" "/artifacts/$binary"
    printf '%s\n' "$output/$binary"
    exit 0
fi
if [[ "$action" = tests || "$action" = all ]]; then
    cargo_run fmt --all -- --check
    cargo_run test --workspace --locked
    cargo_run clippy --workspace --all-targets --locked -- -D warnings
fi
if [[ "$action" = windows-check || "$action" = all ]]; then cargo_run check --workspace --all-targets --locked --target x86_64-pc-windows-msvc; fi
if [[ "$action" = check-references || "$action" = all ]]; then cargo_run run --locked -p client-tools -- check-references /workspace; fi
if [[ "$action" = check-assets || "$action" = audit-assets || "$action" = audit-dat || "$action" = all ]]; then
    assets="$(resolve_project_path "$assets")"
    [[ -d "$assets" ]] || { echo "Import assets first." >&2; exit 1; }
    container_assets="/workspace${assets#"$REPO_ROOT"}"
    if [[ "$action" = audit-assets || "$action" = all ]]; then
        audit=(run --locked -p client-tools -- audit-assets "$container_assets")
        [[ -z "$map" ]] || audit+=(--map "$map")
        cargo_run "${audit[@]}"
    fi
    if [[ "$action" = audit-dat || "$action" = all ]]; then cargo_run run --locked -p client-tools -- audit-dat "$container_assets"; fi
    if [[ "$action" = check-assets || "$action" = all ]]; then
        for body in 1 2 3 4; do cargo_run run --locked -p conquer-sandbox -- --assets "$container_assets" --body "$body" --check-assets; done
    fi
fi
