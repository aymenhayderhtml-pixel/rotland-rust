#!/usr/bin/env bash
# Rotland gate: the only build command workers run.
# clippy (-D warnings) -> cargo test -> task scope / number / unused checks.
# Heavy work runs under flock. Each checkout builds into its OWN target/; a new worktree's target/
# is seeded with main's third-party crates as hard links (tools/seed_target.sh), so nothing is wiped.
#
# usage: tools/gate.sh [--task tasks/X.md] [--base main] [--test <filter>] [--quick|--wave]
#   --quick  while fixing: clippy + only the task's tests (the `Test:` line or --test); no full suite.
#            The FINAL run before committing must be without --quick.
#   --wave   wave fixer run: like --quick, but the scope check is skipped (many helpers share the
#            checkout) and with no test filter the whole suite runs instead of being skipped.
set -euo pipefail

TASK=""
BASE="main"
FILTER=""
QUICK=0
WAVE=0
ORIG_ARGS=("$@")

while [ $# -gt 0 ]; do
  case "$1" in
    --task)   TASK="${2:-}"; shift 2 ;;
    --base)   BASE="${2:-}"; shift 2 ;;
    --test)   FILTER="${2:-}"; shift 2 ;;
    --quick)  QUICK=1; shift ;;
    --wave)   QUICK=1; WAVE=1; shift ;;
    -h|--help)
      echo "usage: tools/gate.sh [--task tasks/X.md] [--base main] [--test <filter>] [--quick|--wave]"
      exit 0 ;;
    *) echo "gate: unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [ -n "$TASK" ]; then
  case "$TASK" in /*) ;; *) TASK="$PWD/$TASK" ;; esac
fi

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  echo "GATE: FAIL (not a git worktree)"
  exit 1
fi

# One lock for every heavy command.
# Already inside `flock /tmp/rotland-heavy.lock ...` (a parent holds it)? Then taking it again would
# wait forever on ourselves (deadlock seen 2026-11-21), so treat it as held.
lock_held_by_ancestor() {
  local pid=$PPID
  while [ "$pid" -gt 1 ] 2>/dev/null; do
    # Only a real `flock` process whose own argument is the lock file counts
    if tr '\0' '\n' < "/proc/$pid/cmdline" 2>/dev/null | awk 'NR==1 && $0 !~ /(^|\/)flock$/ {exit 1} $0=="/tmp/rotland-heavy.lock" {found=1} END {exit !found}'; then
      return 0
    fi
    pid=$(awk '{print $4}' "/proc/$pid/stat" 2>/dev/null || echo 1)
  done
  return 1
}
if [ "${ROTLAND_GATE_LOCKED:-}" != "1" ] && lock_held_by_ancestor; then
  export ROTLAND_GATE_LOCKED=1
fi
if [ "${ROTLAND_GATE_LOCKED:-}" != "1" ]; then
  if ! command -v flock >/dev/null 2>&1; then
    echo "GATE: FAIL (flock not installed)"
    exit 1
  fi
  export ROTLAND_GATE_LOCKED=1
  SELF="$(readlink -f "$0")"
  exec flock /tmp/rotland-heavy.lock bash "$SELF" "${ORIG_ARGS[@]}"
fi

cd "$ROOT"
# Own target dir per checkout (a shared one made worktrees reuse each other's stale builds).
export CARGO_TARGET_DIR="$ROOT/target"
"$ROOT/tools/seed_target.sh" 2>/dev/null || true

# Test filter: --test wins; in --quick mode a `Test:` line in the task file is used too.
# A normal (final) run without --test always runs the whole suite.
if [ "$QUICK" = 1 ] && [ -z "$FILTER" ] && [ -n "$TASK" ] && [ -f "$TASK" ]; then
  FILTER="$(sed -n -E 's/^[[:space:]]*[Tt]est:[[:space:]]*(.*)$/\1/p' "$TASK" \
    | head -1 | sed -E 's/^[[:space:]]+//; s/[[:space:]]+$//')"
fi

LOGDIR="$(mktemp -d)"
trap 'rm -rf "$LOGDIR"' EXIT

DATE="$(date +%Y-%m-%d)"
FAILED=""
CLIPPY_ST=SKIP
TEST_ST=SKIP
CHECKS_ST=SKIP
TESTS=0

# ---------------------------------------------------------------- clippy
if tools/cargo.sh clippy --all-targets --message-format=json -- -D warnings \
     >"$LOGDIR/clippy.json" 2>"$LOGDIR/clippy.err"; then
  CLIPPY_ST=PASS
  echo "clippy: PASS"
else
  CLIPPY_ST=FAIL
  SHORT="$(python3 -I tools/ai_errors.py <"$LOGDIR/clippy.json" || true)"
  echo "clippy: FAIL"
  printf '%s\n' "$SHORT"
  if [ "$SHORT" = "OK: 0 errors" ]; then
    head -8 "$LOGDIR/clippy.err" || true
  fi
  FAILED=clippy
fi

# ---------------------------------------------------------------- tests
if [ "$CLIPPY_ST" = PASS ] && [ "$QUICK" = 1 ] && [ "$WAVE" = 0 ] && [ -z "$FILTER" ]; then
  echo "test: SKIP (--quick without a Test: line or --test filter)"
elif [ "$CLIPPY_ST" = PASS ]; then
  if [ -n "$FILTER" ]; then
    tools/cargo.sh test --no-fail-fast "$FILTER" >"$LOGDIR/test.log" 2>&1 && TEST_OK=1 || TEST_OK=0
  else
    tools/cargo.sh test --no-fail-fast >"$LOGDIR/test.log" 2>&1 && TEST_OK=1 || TEST_OK=0
  fi
  TESTS="$(grep -E '^test result:' "$LOGDIR/test.log" \
    | sed -E 's/.* ([0-9]+) passed.*/\1/' | awk '{s+=$1} END {print s+0}')"
  NOMATCH=0
  if [ "$TEST_OK" = 1 ] && [ -n "$FILTER" ] && [ "$TESTS" -eq 0 ]; then
    TEST_OK=0
    NOMATCH=1
    echo "test: FAIL (filter matched no tests: $FILTER)"
  fi
  if [ "$TEST_OK" = 1 ]; then
    TEST_ST=PASS
    echo "test: PASS ($TESTS passed${FILTER:+, filter $FILTER})"
  else
    TEST_ST=FAIL
    if [ "$NOMATCH" = 0 ]; then
      if grep -qE '^test .+ \.\.\. FAILED$|^---- .* stdout ----' "$LOGDIR/test.log"; then
        {
          grep -E '^test .+ \.\.\. FAILED$' "$LOGDIR/test.log" \
            | sed -E 's/^test (.+) \.\.\. FAILED$/fail: \1/'
          awk '
            /^---- .* stdout ----$/ {
              name = $0; sub(/^---- /, "", name); sub(/ stdout ----$/, "", name)
              print "panic: " name; n = 0; inblock = 1; next
            }
            /^---- / { inblock = 0 }
            inblock && /^[[:space:]]*$/ { inblock = 0 }
            inblock && n < 3 { print "  " $0; n++ }
          ' "$LOGDIR/test.log"
        } | head -40 || true
      else
        head -8 "$LOGDIR/test.log" || true
      fi
    fi
    FAILED=test
  fi
fi

# ---------------------------------------------------------------- checks
if [ "$TEST_ST" = PASS ]; then
  if [ "$WAVE" = 1 ]; then
    echo "checks: scope skipped (--wave), number sources and unused code still checked"
  fi
  if [ -n "$TASK" ] && [ "$WAVE" = 0 ]; then
    python3 -I tools/gate_checks.py --base "$BASE" --task "$TASK" >"$LOGDIR/checks.log" 2>&1 \
      && CHECKS_ST=PASS || CHECKS_ST=FAIL
  else
    python3 -I tools/gate_checks.py --base "$BASE" >"$LOGDIR/checks.log" 2>&1 \
      && CHECKS_ST=PASS || CHECKS_ST=FAIL
  fi
  if [ "$CHECKS_ST" = PASS ]; then
    cat "$LOGDIR/checks.log"
  else
    head -12 "$LOGDIR/checks.log" || true
    FAILED=checks
  fi
fi

# ---------------------------------------------------------------- report
CHANGES="$(
  { git diff --name-only "$BASE...HEAD" 2>/dev/null || true
    git diff --name-only 2>/dev/null || true
    git ls-files --others --exclude-standard 2>/dev/null || true
  } | sort -u
)"

if [ -z "$FAILED" ] && [ "$WAVE" = 1 ]; then
  FINAL="WAVE: PASS (scope skipped; run the full gate without --wave before committing)"
  GATE_ST=PASS
  RC=0
elif [ -z "$FAILED" ] && [ "$QUICK" = 1 ]; then
  FINAL="QUICK: PASS (now run the full gate without --quick before committing)"
  GATE_ST=PASS
  RC=0
elif [ -z "$FAILED" ]; then
  FINAL="GATE: PASS"
  GATE_ST=PASS
  RC=0
else
  FINAL="GATE: FAIL ($FAILED)"
  GATE_ST="FAIL ($FAILED)"
  RC=1
fi

if [ "$QUICK" = 0 ] && [ -n "$TASK" ] && [ -f "$TASK" ]; then
  python3 -I - "$TASK" "$GATE_ST" "$DATE" "$BASE" "$TESTS" \
    "$CLIPPY_ST" "$TEST_ST" "$CHECKS_ST" "$CHANGES" <<'PY'
import sys

path, gate, date, base, tests, clippy, test, checks, changes = sys.argv[1:10]
with open(path, encoding="utf-8") as f:
    lines = f.read().splitlines()

keep = []
for line in lines:
    if line.strip() == "## Gate report":
        break
    keep.append(line)
while keep and not keep[-1].strip():
    keep.pop()

files = [c for c in changes.splitlines() if c.strip()]
out = keep + [
    "",
    "## Gate report",
    f"- date: {date}",
    f"- base: {base}",
    f"- files changed ({len(files)}): " + (", ".join(files) if files else "none"),
    f"- tests passed: {tests}",
    f"- clippy: {clippy}",
    f"- test: {test}",
    f"- checks: {checks}",
    f"- gate: {gate}",
    "",
]
with open(path, "w", encoding="utf-8") as f:
    f.write("\n".join(out))
PY
fi

echo "$FINAL"
exit "$RC"
