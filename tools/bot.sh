#!/usr/bin/env bash
# Runs the bot scenes (data/scenes/bot_*.json, V3.1 T3-BOT) hidden, each with its own scratch save and
# folder. Prints only PASS/FAIL lines and a total. Exit 1 when any check fails or a scene does not run.
#
# Usage: tools/bot.sh [--bin <path>] [--out <folder>]
#   --bin  game binary (default: target/play/rotland)
#   --out  scratch folder for saves and steps.txt (default: /tmp/rotland-bot)
set -uo pipefail
cd "$(dirname "$0")/.."

BIN="$PWD/target/play/rotland"
OUT="/tmp/rotland-bot"

while [ $# -gt 0 ]; do
  case "$1" in
    --bin) BIN="${2:?--bin needs a path}"; shift 2 ;;
    --out) OUT="${2:?--out needs a folder}"; shift 2 ;;
    -h|--help) sed -n '2,8p' "$0"; exit 0 ;;
    *) echo "bot.sh: unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [ ! -x "$BIN" ]; then
  echo "bot.sh: game binary not found or not executable: $BIN" >&2
  exit 2
fi

rm -rf "$OUT"
mkdir -p "$OUT"
total=0
failed=0

for scene in data/scenes/bot_*.json; do
  name="$(basename "$scene" .json)"
  dir="$OUT/$name"
  mkdir -p "$dir/save"
  log="$dir/run.log"
  # Heavy run: one at a time, on the hidden screen (never over the owner's desktop).
  flock /tmp/rotland-heavy.lock tools/hidden.sh "$BIN" --scene="$scene" --save-dir="$dir/save" \
    --out="$dir" --no-picture --mute >"$log" 2>&1
  code=$?
  lines=0
  if [ -f "$dir/steps.txt" ]; then
    while IFS= read -r line; do
      case "$line" in
        PASS\ *|FAIL\ *)
          echo "$line"
          lines=$((lines + 1))
          total=$((total + 1))
          case "$line" in FAIL*) failed=$((failed + 1)) ;; esac
          ;;
      esac
    done < "$dir/steps.txt"
  fi
  if [ "$code" -ne 0 ] || [ "$lines" -eq 0 ]; then
    echo "FAIL $name run exit=$code checks=$lines (see $log)"
    total=$((total + 1))
    failed=$((failed + 1))
  fi
done

echo "TOTAL $total checks, $failed failed"
[ "$failed" -eq 0 ]
