#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
[[ $# = 0 ]] || { echo 'Usage: unicode-fonts.sh' >&2;exit 2; }
select_engine
fonts=$(resolve_project_path assets/fonts)
mkdir -p -- "$fonts"
label=''; [[ ! -r /sys/fs/selinux/enforce || $(cat /sys/fs/selinux/enforce) != 1 ]] || label=',z'
ownership=(--user "$(id -u):$(id -g)"); [[ "$ENGINE" != podman ]] || ownership+=(--userns=keep-id)
while IFS=$'\t' read -r name url hash; do
    destination="$fonts/$name"
    if [[ -f "$destination" ]];then
        printf '%s  %s\n' "$hash" "$destination" | sha256sum --check --status || { echo "Existing font input differs: $name" >&2;exit 1; }
        continue
    fi
    temporary="$destination.download"
    if [[ ! -f "$temporary" ]];then
        "$ENGINE" run --rm "${ownership[@]}" -v "$fonts:/fonts:rw$label" "$RUST_IMAGE" curl --fail --location --max-filesize 16777216 --output "/fonts/$name.download" "$url"
    fi
    printf '%s  %s\n' "$hash" "$temporary" | sha256sum --check --status || { echo "Downloaded font input differs; preserved for inspection: $name" >&2;exit 1; }
    [[ ! -e "$destination" ]] || exit 1
    mv -- "$temporary" "$destination"
done < "$REPO_ROOT/tools/fonts/manifest.tsv"
echo 'Verified local Noto Color Emoji v2.051 and OFL license in assets/fonts.'
