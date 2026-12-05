#!/usr/bin/env bash
# Tool-image entry point. FFDec's XML converter needs a SWF-named input alias.
set -euo pipefail
if [[ "${1:-}" = -swf2xml && "${2:-}" != *.swf ]]; then
    cp -- "$2" /tmp/movie.swf
    set -- -swf2xml /tmp/movie.swf "$3"
fi
exec java -Djava.awt.headless=true -jar /opt/ffdec/ffdec.jar "$@"
