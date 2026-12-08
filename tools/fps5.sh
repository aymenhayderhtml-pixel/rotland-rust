#!/usr/bin/env bash
# v2.2 speed table: the 5 main areas run like real play (wall clock, no fixed time step), 1920x1080, muted,
# on the hidden screen. Judges AVERAGE FPS only (owner 2026-12-08: target 30 avg, max detail).
#   tools/fps5.sh [--bin <path>] [--seconds <n>] [--scenes "forest city"] [-- <extra game flags>]
set -euo pipefail
cd "$(dirname "$0")/.."
BIN=target/release/rotland; SECS=20; SCENES="forest city metro camp zombies"; EXTRA=()
while [ $# -gt 0 ]; do
  case "$1" in
    --bin) BIN="$2"; shift 2 ;;
    --seconds) SECS="$2"; shift 2 ;;
    --scenes) SCENES="$2"; shift 2 ;;
    --) shift; EXTRA=("$@"); break ;;
    *) echo "fps5: unknown $1" >&2; exit 2 ;;
  esac
done
# FPS5_OUT=<dir> keeps the stats files (gpuPassMs / cpuPhaseMsAvg per pass) for a closer look.
if [ -n "${FPS5_OUT:-}" ]; then TMP="$FPS5_OUT"; else TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT; fi
mkdir -p "$TMP/scenes" "$TMP/out" "$TMP/saves"
for s in $SCENES; do
  python3 -I - "data/scenes/$s.json" "$TMP/scenes/$s.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
for k in ("fixed_dt", "frames", "picture"): d.pop(k, None)
d["size"] = [1920, 1080]
json.dump(d, open(sys.argv[2], "w"))
PY
  flock /tmp/rotland-heavy.lock tools/hidden.sh "$BIN" --scene="$TMP/scenes/$s.json" --save-dir="$TMP/saves" \
    --out="$TMP/out" --no-picture --warmup=3 --seconds="$SECS" "${EXTRA[@]}" >/dev/null 2>&1 || true
done
python3 -I - "$TMP/out" $SCENES <<'PY'
import json, sys, os
out = sys.argv[1]
print("| area | avg FPS | triangles | shadow tris | draws | GPU world ms | GPU total ms | CPU update ms |")
print("|---|---|---|---|---|---|---|---|")
for s in sys.argv[2:]:
    p = os.path.join(out, f"{s}.stats.json")
    if not os.path.exists(p):
        print(f"| {s} | (no stats) |"); continue
    d = json.load(open(p)); g = d.get("game", {}); gp = d.get("gpuPassMs", {}); cp = d.get("cpuPhaseMsAvg", {})
    tot = sum(v for k, v in gp.items() if k != "world 3D")
    print(f"| {s} | {d.get('avgFps',0):.1f} | {g.get('triangles',0)//1000}k | {g.get('shadowTriangles',0)//1000}k | {g.get('drawCalls',0)} | {gp.get('world 3D',0):.1f} | {tot:.1f} | {cp.get('game update (all)',0):.1f} |")
PY
