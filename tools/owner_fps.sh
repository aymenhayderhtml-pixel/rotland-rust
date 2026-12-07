#!/usr/bin/env bash
# The owner's FPS check at the end of a round. Close every other program first (T3, browsers,
# AI tools), then run:
#
#   cd ~/Documents/rotland-rust && tools/owner_fps.sh
#
# It measures the city 3 times (20 s each), takes the average, and appends one line to
# docs/OWNER_FPS.md (date, round, commit, the 3 runs, the average). The next Claude session
# reads that file and commits it. It never writes saves outside a scratch folder.
set -uo pipefail
cd "$(dirname "$0")/.."

BIN=target/play/rotland
RUNS=3
SECONDS_PER_RUN=20
OUT=docs/OWNER_FPS.md

if [ ! -x "$BIN" ]; then
  echo "The game is not built yet. Ask Claude to run: cargo build --profile play"
  exit 1
fi

ROUND="$(sed -n -E 's/^Updated: .*\((R[0-9.]+)[^)]*\).*/\1/p' docs/STATUS.md | head -1)"
COMMIT="$(git rev-parse --short HEAD)"
echo "Measuring the city $RUNS times ($SECONDS_PER_RUN s each). Don't touch the computer..."

vals=()
for i in $(seq 1 "$RUNS"); do
  line="$(ROTLAND_SHOW=1 flock /tmp/rotland-heavy.lock tools/perf_scenes.sh --set metro --seconds "$SECONDS_PER_RUN" --bin "$BIN" 2>/dev/null | grep -E '^\| metro \|' | tail -1)"
  v="$(awk -F'|' '{gsub(/ /,"",$3); print $3}' <<<"$line")"
  if [ -z "$v" ]; then
    echo "Run $i failed (no result). Try again with everything else closed."
    exit 1
  fi
  echo "  run $i: $v FPS"
  vals+=("$v")
done

avg="$(printf '%s\n' "${vals[@]}" | awk '{s+=$1} END {printf "%.1f", s/NR}')"
verdict="$(awk -v a="$avg" 'BEGIN {print (a >= 20) ? "PASS" : "FAIL"}')"

if [ ! -f "$OUT" ]; then
  printf '# Owner FPS checks (city, play build, everything else closed)\n\n| Date | Round | Commit | Runs (avg FPS) | Average | 20 FPS floor |\n|---|---|---|---|---:|---|\n' > "$OUT"
fi
printf '| %s | %s | %s | %s | %s | %s |\n' "$(date '+%Y-%m-%d %H:%M')" "${ROUND:-?}" "$COMMIT" \
  "$(IFS=', '; echo "${vals[*]}")" "$avg" "$verdict" >> "$OUT"

echo
echo "City average: $avg FPS ($verdict, the floor is 20). Saved in $OUT."
echo "Tell Claude \"FPS done\" next session; it will read and save it."
