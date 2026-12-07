#!/usr/bin/env bash
# Speed benchmark on scene files (R71). Each scene is data/scenes/<name>.json, run muted at 1080p
# with the wall clock (no --fixed-dt), for --seconds, into a scratch folder.
# Prints a markdown table and, with --json, writes the benchmark JSON (avg FPS, p99 frame ms, draw calls,
# pass/fail against the floor in data/scene_bench.json).
#
# Usage: tools/perf_scenes.sh [--bin <path>] [--seconds <n>] [--out <file>] [--json <file>] [--scale <f>]
#                             [--set <default|biomes|metro|island|river|plains|ride|danger|horde20|cars|camp_max|siege|stalker|crowds|stress|all>]
# Old options still work: --set metro --seconds 20 --bin target/play/rotland (used by tools/owner_fps.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="${CARGO_TARGET_DIR:-$PWD/target}/release/rotland"
RUN_SECONDS=30
OUT_FILE=""
JSON_FILE=""
SCALE=""
SET="default"
SAVE_DIR="/tmp/r71-saves"

usage() {
  echo "usage: tools/perf_scenes.sh [--bin <path>] [--seconds <n>] [--out <file>] [--json <file>] [--scale <f>] [--set <name>]"
}

need_value() {
  if [ -z "${2:-}" ]; then
    echo "perf_scenes: $1 requires a value" >&2
    exit 2
  fi
}

while [ $# -gt 0 ]; do
  case "$1" in
    --bin)     need_value "$1" "${2:-}"; BIN="$2"; shift 2 ;;
    --seconds) need_value "$1" "${2:-}"; RUN_SECONDS="$2"; shift 2 ;;
    --out)     need_value "$1" "${2:-}"; OUT_FILE="$2"; shift 2 ;;
    --json)    need_value "$1" "${2:-}"; JSON_FILE="$2"; shift 2 ;;
    --scale)   need_value "$1" "${2:-}"; SCALE="$2"; shift 2 ;;
    --set)     need_value "$1" "${2:-}"; SET="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "perf_scenes: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

STRESS="$(python3 -I -c 'import json; print(" ".join(json.load(open("data/scene_bench.json"))["stress_scenes"]))')"
case "$SET" in
  default) SCENES=(camp forest city night zombies) ;;
  biomes)  SCENES=(desert snow swamp mountains) ;;
  camp)    SCENES=(camp) ;;
  metro)   SCENES=(metro) ;;
  island)  SCENES=(lake island) ;;
  river)   SCENES=(river) ;;
  plains)  SCENES=(plains) ;;
  ride)    SCENES=(ride) ;;
  danger)  SCENES=(danger) ;;
  horde20) SCENES=(horde20) ;;
  cars)    SCENES=(cars) ;;
  camp_max) SCENES=(camp_max) ;;
  siege)   SCENES=(siege) ;;
  stalker) SCENES=(stalker) ;;
  crowds)  SCENES=(crowd100 crowd200) ;;  # R79: 100 and 200 real zombies round a standing player (god mode); CPU split in cpuPhaseMsAvg
  stress)  read -r -a SCENES <<<"$STRESS" ;;
  all)     SCENES=(camp forest city night zombies desert snow swamp mountains town_desert town_snow metro) ;;
  *)
    echo "perf_scenes: unknown --set value: $SET" >&2
    exit 2
    ;;
esac

if [ ! -x "$BIN" ]; then
  echo "perf_scenes: binary not found or not executable: $BIN" >&2
  exit 1
fi

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT INT TERM
mkdir -p "$TMPDIR/out"

lock_held_by_ancestor() {
  local pid=$PPID
  while [ "$pid" -gt 1 ] 2>/dev/null; do
    if tr '\0' '\n' < "/proc/$pid/cmdline" 2>/dev/null | awk 'NR==1 && $0 !~ /(^|\/)flock$/ {exit 1} $0=="/tmp/rotland-heavy.lock" {found=1} END {exit !found}'; then
      return 0
    fi
    pid=$(awk '{print $4}' "/proc/$pid/stat" 2>/dev/null || echo 1)
  done
  return 1
}

run_locked() {
  if [ "${ROTLAND_GATE_LOCKED:-}" = "1" ] || lock_held_by_ancestor; then
    tools/hidden.sh "$@"
  else
    flock /tmp/rotland-heavy.lock tools/hidden.sh "$@"
  fi
}

emit_line() {
  printf '%s\n' "$1"
  if [ -n "$OUT_FILE" ]; then
    mkdir -p "$(dirname "$OUT_FILE")"
    printf '%s\n' "$1" >> "$OUT_FILE"
  fi
}

run_scene() {
  local scene="$1"
  local extra=()
  [ -n "$SCALE" ] && extra+=("--scale=$SCALE")
  run_locked "$BIN" \
    --scene="data/scenes/$scene.json" \
    --save-dir="$SAVE_DIR" \
    --out="$TMPDIR/out" \
    --no-picture \
    --size=1920x1080 \
    --warmup=2 \
    --seconds="$RUN_SECONDS" \
    --spikes="$TMPDIR/$scene.spikes.txt" \
    "${extra[@]}" \
    >/dev/null
}

format_row() {
  python3 -I - "$1" "$TMPDIR/out/$1.stats.json" "$TMPDIR/$1.spikes.txt" <<'PY'
import json, re, sys
scene, stats_path, spikes_path = sys.argv[1:4]
stats = json.load(open(stats_path, encoding="utf-8"))
game = stats.get("game") or {}
worst_ms = None
try:
    for line in open(spikes_path, encoding="utf-8"):
        m = re.search(r'"?total(?:_ms)?"?[=:]\s*([0-9]+(?:\.[0-9]+)?)', line)
        if m:
            v = float(m.group(1))
            worst_ms = v if worst_ms is None else max(worst_ms, v)
except FileNotFoundError:
    pass
if worst_ms is None:
    worst_ms = float(stats.get("p99FrameMs", 0.0))
print(f"| {scene} | {float(stats.get('avgFps', 0)):.1f} | {float(stats.get('worst1PercentFps', 0)):.1f} | {worst_ms:.1f} | {float(stats.get('p95FrameMs', 0)):.1f} | {int(game.get('drawCalls', 0))} ({int(game.get('shadowDrawCalls', 0))}) |")
PY
}

emit_line "| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |"
emit_line "|---|---|---|---|---|---|"
INPUTS=""
for scene in "${SCENES[@]}"; do
  run_scene "$scene"
  emit_line "$(format_row "$scene")"
  INPUTS+="${INPUTS:+,}$scene=$TMPDIR/out/$scene.stats.json"
done

if [ -n "$JSON_FILE" ]; then
  mkdir -p "$(dirname "$JSON_FILE")"
  "$BIN" --bench-summary="$JSON_FILE" --inputs="$INPUTS"
fi
