#!/usr/bin/env bash
# Screenshot a URL with headless Firefox, for visual comparison against frontend/prototype.html.
#
#   _tools/shot.sh <url> <out.png> [width] [height]
#   _tools/shot.sh "file://$PWD/frontend/prototype.html" frontend/shots/home.png 1440 1600
#   _tools/shot.sh http://127.0.0.1:8000/shop frontend/shots/shop.png
#
# Writes <out.png> plus a downscaled <out>-small.jpg (under 768 KB, so it can be read directly).
# A throwaway profile is required: a running Firefox makes plain --headless fail.
set -euo pipefail

url="${1:?usage: shot.sh <url> <out.png> [width] [height]}"
out="${2:?usage: shot.sh <url> <out.png> [width] [height]}"
w="${3:-1440}"
h="${4:-1600}"

# Firefox silently writes nothing for a relative --screenshot path; force absolute.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac

mkdir -p "$(dirname "$out")"
profile="$(mktemp -d)"
trap 'rm -rf "$profile"' EXIT

firefox --headless --profile "$profile" --window-size="${w},${h}" --screenshot "$out" "$url" >/dev/null 2>&1
[ -s "$out" ] || { echo "no screenshot produced for $url" >&2; exit 1; }

small="${out%.png}-small.jpg"
ffmpeg -y -loglevel error -i "$out" -vf "scale='min(1000,iw)':-1" -q:v 4 "$small"
echo "$out ($(du -h "$out" | cut -f1))"
echo "$small ($(du -h "$small" | cut -f1)) — readable copy"
