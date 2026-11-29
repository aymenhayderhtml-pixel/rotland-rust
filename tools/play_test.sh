#!/usr/bin/env bash
# Owner's play test: plays this folder's game on a COPY of the saves, so the real saves stay safe.
#   tools/play_test.sh        (build first: cargo build --profile play)
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
[ -x target/play/rotland ] || { echo "The game is not built here yet. Ask Claude to build it."; exit 1; }
COPY="$(mktemp -d /tmp/rotland-playtest-XXXXXX)"
trap 'rm -rf "$COPY"' EXIT
REAL="$HOME/.local/share/rotland-rust"
if [ -d "$REAL/saves" ]; then cp -r "$REAL/saves/." "$COPY/"; fi
if [ -f "$REAL/settings.json" ]; then cp "$REAL/settings.json" "$COPY/"; fi
echo "Playing on a copy of your saves. Nothing you do here is kept."
target/play/rotland --save-dir="$COPY" "$@"
