#!/usr/bin/env bash
# Model picture sheets (R72): every model group in assets/models/, 4 angles per model, triangle
# count, height in metres and a red dot at the origin. Nothing is written into the repo.
#
# usage: tools/model_sheets.sh [--out <folder>] [--group <name>]
#   --out     default /tmp/r72/model-sheets
#   --group   one group (for example vehicles); default: all groups
# Blender runs one group per process under the shared lock (~1-2 s per model).
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="/tmp/r72/model-sheets"
ONLY=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out)   OUT="${2:?--out needs a folder}"; shift 2 ;;
    --group) ONLY="${2:?--group needs a name}"; shift 2 ;;
    -h|--help) sed -n 2,8p "$0"; exit 0 ;;
    *) echo "model_sheets: unknown argument: $1" >&2; exit 2 ;;
  esac
done

ROOT="$PWD"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$OUT"

groups=()
for dir in assets/models/*/; do
  name="$(basename "$dir")"
  [ "$name" = "_previews" ] && continue
  if [ -z "$ONLY" ] || [ "$ONLY" = "$name" ]; then groups+=("$name"); fi
done
if [ "${#groups[@]}" -eq 0 ]; then
  echo "model_sheets: no group named '$ONLY'" >&2
  exit 2
fi

for group in "${groups[@]}"; do
  list="$WORK/$group.txt"
  find "$ROOT/assets/models/$group" -maxdepth 1 -name '*.glb' | sort > "$list"
  count="$(wc -l < "$list")"
  pics="$WORK/pics/$group"
  mkdir -p "$pics"
  echo "$group: $count model(s)"
  flock /tmp/rotland-heavy.lock blender -b --factory-startup \
    --python "$ROOT/tools/blender/model_sheet.py" -- "$list" "$pics" >"$WORK/$group.log" 2>&1 || {
      echo "model_sheets: Blender failed for $group (log: $WORK/$group.log)" >&2
      tail -5 "$WORK/$group.log" >&2
      exit 1
    }
  python3 -I "$ROOT/tools/model_sheet.py" "$pics" "$OUT" "$group"
done
echo "model_sheets: done -> $OUT"
