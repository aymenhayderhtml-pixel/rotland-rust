#!/usr/bin/env bash
# Golden picture check (R71): renders the 5 golden scenes (data/scenes/{camp,forest,city,night,
# zombie_fight}.json) into a scratch folder and compares them with tests/golden/*.png.
# Limits and the green-ground check: data/golden_check.json.
#
#   tools/golden_check.sh            render, compare; exit 0 when all pass
#   tools/golden_check.sh --update   render, then copy the new pictures over tests/golden (after a planned look change)
#
# Uses the release build (target/release/rotland): the owner's play build may round differently.
# It takes the shared lock itself: do not wrap this script in flock.
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="target/release/rotland"
NEW_DIR="/tmp/r71/golden-new"
SAVE_DIR="/tmp/r71-saves"
UPDATE=0
[ "${1:-}" = "--update" ] && UPDATE=1

if [ ! -x "$BIN" ]; then
  echo "golden_check: build first: flock /tmp/rotland-heavy.lock cargo build --release" >&2
  exit 2
fi

rm -rf "$NEW_DIR"
mkdir -p "$NEW_DIR"
SCENES=$(python3 -I -c 'import json; print(" ".join(json.load(open("data/golden_check.json"))["pictures"]))')
for scene in $SCENES; do
  flock /tmp/rotland-heavy.lock tools/hidden.sh "$BIN" \
    --scene="data/scenes/$scene.json" \
    --save-dir="$SAVE_DIR" \
    --out="$NEW_DIR" >/dev/null
done

if [ "$UPDATE" = 1 ]; then
  for scene in $SCENES; do
    cp "$NEW_DIR/$scene.png" "tests/golden/$scene.png"
  done
  echo "golden_check: copied $(echo $SCENES | wc -w) pictures to tests/golden (look at them before committing)"
fi

"$BIN" --golden-check --golden=tests/golden --new="$NEW_DIR"
