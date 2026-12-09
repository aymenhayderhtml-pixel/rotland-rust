#!/usr/bin/env bash
# Lead review packet after a wave: a compact (< 120 lines) summary of what changed
# plus two cheat detectors (test tampering and out-of-scope files).
#
# usage: tools/lead_packet.sh [wave-task-file]
#
# No cargo build runs in here: only git, tools/sigmap.sh and a JSON parse check.
set -uo pipefail

WAVE_ARG="${1:-}"
if [ -n "$WAVE_ARG" ] && [ ! -f "$WAVE_ARG" ]; then
  echo "lead_packet: no such wave file: $WAVE_ARG" >&2
  exit 2
fi

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
WAVE_REL=""
if [ -n "$WAVE_ARG" ]; then
  WAVE_ABS="$(realpath "$WAVE_ARG")"
  WAVE_REL="${WAVE_ABS#"$ROOT"/}"
fi
cd "$ROOT"

# every changed or untracked path, once
changed_all() {
  { git diff --name-only; git ls-files --others --exclude-standard; } | sort -u
}

echo "== lead packet =="
echo "-- diff stat (tail)"
STAT="$(git diff --stat | tail -n 10)"
echo "${STAT:-(no unstaged changes)}"

echo "-- changed files per crate"
COUNTS="$(changed_all | awk -F/ '
  /^docs\/sig\// { next }
  { crate = ($2 == "" ? "(root)" : $1); n[crate]++ }
  END { for (c in n) { printf "%s%s %d", sep, c, n[c]; sep = ", " } }' | sort)"
echo "crates: ${COUNTS:-none}"

echo "-- sigmap + docs/sig diff"
tools/sigmap.sh 2>&1 | tail -n 1 || true
if [ -z "$(git diff --name-only -- docs/sig/)" ]; then
  echo "(no tracked docs/sig changes)"
else
  git diff -U0 -- docs/sig/ | head -60
fi

echo "-- added unwrap(/expect(/panic!/todo!/unsafe (max 20)"
{
  git diff -U0 | awk '
    /^\+\+\+ / { file = $2; sub(/^b\//, "", file); next }
    /^\+/ && !/^\+\+\+/ {
      line = substr($0, 2)
      if (line ~ /unwrap\(|expect\(|panic!|todo!|unsafe/) print file ": " line
    }'
  git ls-files --others --exclude-standard | while read -r f; do
    case "$f" in docs/sig/*) continue ;; esac
    [ -f "$f" ] || continue
    grep -Iq . "$f" 2>/dev/null || continue
    grep -nE 'unwrap\(|expect\(|panic!|todo!|unsafe' "$f" | sed "s|^|$f:|" || true
  done
} | head -20

echo "-- data/*.json parse"
python3 - <<'PY'
import glob
import json

paths = sorted(glob.glob("data/*.json"))
bad = 0
for path in paths:
    try:
        with open(path, encoding="utf-8") as f:
            json.load(f)
    except Exception as exc:  # noqa: BLE001 - show any parse error
        bad += 1
        if bad <= 8:
            print(f"data: FAIL {path}: {exc}")
if bad > 8:
    print(f"data: ... {bad - 8} more bad files")
if not bad:
    print(f"data: OK ({len(paths)} files)")
PY

echo "-- latest gate report"
LATEST="$(grep -rlE '^## Gate report' tasks/ 2>/dev/null | xargs -r ls -t 2>/dev/null | head -1)"
if [ -n "$LATEST" ]; then
  echo "$LATEST"
  sed -n '/^## Gate report/,$p' "$LATEST" | tail -n 8
else
  echo "none"
fi

echo "-- TEST-TAMPER: removed lines in test files or with #[test]/assert (max 30)"
TAMPER="$(
  git diff -U0 | awk '
    /^--- / { old = $2; sub(/^a\//, "", old); next }
    /^\+\+\+ / {
      new = $2; sub(/^b\//, "", new)
      file = (new == "/dev/null" ? old : new)
      next
    }
    /^-/ && !/^---/ {
      body = substr($0, 2)
      is_test = (file ~ /_tests\.rs$/ || file ~ /(^|\/)tests\//)
      if (is_test || body ~ /#\[test\]/ || body ~ /assert/) print file ": " body
    }' | head -30
)"
if [ -n "$TAMPER" ]; then printf '%s\n' "$TAMPER"; else echo "(none)"; fi

if [ -n "$WAVE_REL" ]; then
  echo "-- SCOPE: changed files not in any job's Files: list ($WAVE_REL)"
  python3 - "$WAVE_REL" <<'PY'
import fnmatch
import os
import re
import subprocess
import sys

wave = sys.argv[1]
with open(wave, encoding="utf-8", errors="replace") as f:
    lines = f.read().splitlines()


def split_tokens(text):
    """Split on commas and spaces, but keep {a,b,c} groups together."""
    out, cur, depth = [], "", 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth = max(0, depth - 1)
        if (ch.isspace() or ch == ",") and depth == 0:
            if cur:
                out.append(cur)
                cur = ""
        else:
            cur += ch
    if cur:
        out.append(cur)
    return out


def brace_expand(pattern):
    m = re.search(r"\{([^{}]*)\}", pattern)
    if not m:
        return [pattern]
    out = []
    for part in m.group(1).split(","):
        out += brace_expand(pattern[:m.start()] + part + pattern[m.end():])
    return out


# Collect the path-like tokens of every Files: line inside a `### JOB` section.
patterns = []
in_job, in_files = False, False
for line in lines:
    if re.match(r"^###\s+", line):
        in_job, in_files = True, False
        continue
    if re.match(r"^##\s+", line) and not line.startswith("###"):
        in_job, in_files = False, False
        continue
    if not in_job:
        continue
    m = re.match(r"^\s*Files:\s*(.*)$", line)
    if m:
        in_files = True
        text = m.group(1)
    elif in_files:
        if re.match(r"^\s*(Sig|Do|Rules|Who|Test|####)\b", line) or not line.strip():
            in_files = False
            continue
        text = line
    else:
        continue
    for token in split_tokens(text):
        token = token.strip("`'\"()[]{};:.")
        if not token:
            continue
        if "/" in token or re.search(r"\.\w+$", token):
            # <id> placeholders and {a,b} groups in task files are wildcards
            for expanded in brace_expand(re.sub(r"<[^>]+>", "*", token)):
                patterns.append(expanded)


def matches(path, pattern):
    pat = pattern.rstrip("/")
    if path == pat or path.startswith(pat + "/"):
        return True
    if any(ch in pat for ch in "*?["):
        return fnmatch.fnmatch(path, pat) or fnmatch.fnmatch(path, pat + "/**")
    return False


def paths(*args):
    return subprocess.run(args, capture_output=True, text=True).stdout.split()


changed = sorted(set(paths("git", "diff", "--name-only"))
                 | set(paths("git", "ls-files", "--others", "--exclude-standard")))
out = [p for p in changed
       if p != wave and not p.startswith("docs/sig/")
       and not any(matches(p, pat) for pat in patterns)]
if not out:
    print("SCOPE: OK (every changed file is in a job list)")
else:
    print(f"SCOPE: {len(out)} changed file(s) not in any job list:")
    for path in out[:15]:
        print("  " + path)
    if len(out) > 15:
        print(f"  ... {len(out) - 15} more")
PY
fi
