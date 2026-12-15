#!/usr/bin/env bash
# V3.1 T2: walks every territory and town in a test game (hidden window, scratch saves) and writes a report.
# Builds nothing: needs target/play/rotland (cargo build --profile play).
#   tools/sweep.sh                 # report: ./sweep_report.txt
#   SWEEP_OUT=/path/report.txt tools/sweep.sh
set -u
cd "$(dirname "$0")/.." || exit 1
OUT="$PWD/${SWEEP_OUT:-sweep_report.txt}"
SAVE="$(mktemp -d)"
if [ ! -x target/play/rotland ]; then
  echo "missing target/play/rotland: run cargo build --profile play first"
  exit 1
fi
tools/hidden.sh target/play/rotland --sweep --save-dir="$SAVE" --sweep-out="$OUT"
if [ -f "$OUT" ]; then
  echo "report: $OUT"
  tail -n 1 "$OUT"
else
  echo "no report written"
fi
