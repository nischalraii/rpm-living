#!/usr/bin/env bash
# Screenshot one screen of the static prototype.
#
#   _tools/shot_prototype.sh <route> <out.png> [width] [height]
#   _tools/shot_prototype.sh /shop            frontend/shots/proto-shop.png
#   _tools/shot_prototype.sh /product/apex-carbon frontend/shots/proto-product.png
#
# The prototype is a MemoryRouter pinned to "/", so a plain file:// load only ever
# shows Home. This copies prototype.html with initialEntries set to <route> and
# screenshots the copy. prototype.html itself is never modified.
set -euo pipefail

route="${1:?usage: shot_prototype.sh <route> <out.png> [width] [height]}"
out="${2:?usage: shot_prototype.sh <route> <out.png> [width] [height]}"
w="${3:-1440}"
h="${4:-1600}"

here="$(cd "$(dirname "$0")" && pwd)"
src="$here/../frontend/prototype.html"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

grep -q 'initialEntries={\["/"\]}' "$src" || { echo "initialEntries anchor not found in $src" >&2; exit 1; }
sed "s|initialEntries={\[\"/\"\]}|initialEntries={[\"$route\"]}|" "$src" > "$tmp/prototype.html"

"$here/shot.sh" "file://$tmp/prototype.html" "$out" "$w" "$h"
