#!/usr/bin/env bash
# Wave status: for every `### <JOB-ID>` job in a wave task file, is its `#### Notes`
# block filled, and which changed/untracked files belong to it?
#
# usage: tools/wave_status.sh tasks/V10-W1.md [--build]
#   --build  also runs `cargo check --all-targets` under the shared lock and says
#            whether the workspace compiles.
#
# A changed/untracked file (git status) belongs to a job when the job ID is in its
# path (case-insensitive) or when the path is named in that job's notes.
set -uo pipefail

FILE=""
BUILD=0
for arg in "$@"; do
  case "$arg" in
    --build) BUILD=1 ;;
    -h|--help)
      echo "usage: tools/wave_status.sh <wave-task-file> [--build]"
      exit 0 ;;
    -*)
      echo "wave_status: unknown option: $arg" >&2
      exit 2 ;;
    *)
      if [ -n "$FILE" ]; then
        echo "wave_status: one task file at a time" >&2
        exit 2
      fi
      FILE="$arg" ;;
  esac
done
if [ -z "$FILE" ]; then
  echo "usage: tools/wave_status.sh <wave-task-file> [--build]" >&2
  exit 2
fi

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"
if [ ! -f "$FILE" ]; then
  echo "wave_status: no such file: $FILE" >&2
  exit 2
fi

python3 - "$FILE" <<'PY'
import re
import subprocess
import sys

path = sys.argv[1]
with open(path, encoding="utf-8", errors="replace") as f:
    lines = f.read().splitlines()

# Sections: `### <JOB-ID> ...`, each with an optional `#### Notes` block.
jobs, cur, notes, in_notes = [], None, [], False
for line in lines:
    m = re.match(r"^###\s+(\S+)(.*)$", line)
    if m:
        if cur is not None:
            cur["notes"] = notes
            jobs.append(cur)
        cur, notes, in_notes = {"id": m.group(1)}, [], False
        continue
    if cur is None:
        continue
    if re.match(r"^####\s+Notes\b", line, re.I):
        in_notes = True
        continue
    if re.match(r"^####\s+", line):
        in_notes = False
        continue
    if in_notes:
        notes.append(line)
if cur is not None:
    cur["notes"] = notes
    jobs.append(cur)

status = subprocess.run(["git", "status", "--short"], capture_output=True, text=True).stdout
paths = []
for st in status.splitlines():
    p = st[3:].strip()
    if " -> " in p:  # rename: old -> new
        p = p.split(" -> ")[-1]
    p = p.strip().strip('"')
    if p:
        paths.append(p)

for job in jobs:
    jid = job["id"]
    notes_text = "\n".join(job["notes"])
    filled = any(line.strip() for line in job["notes"])
    mine = [p for p in paths if jid.lower() in p.lower() or p in notes_text]
    print(f'{jid}  notes: {"yes" if filled else "no "}  files: {", ".join(mine) if mine else "-"}')
PY

echo "changed/untracked: $(git status --short | wc -l)"

if [ "$BUILD" = 1 ]; then
  echo "build: cargo check --all-targets ..."
  if flock /tmp/rotland-heavy.lock tools/cargo.sh check -q --all-targets 2>&1 | tail -30; then
    echo "build: OK"
  else
    echo "build: FAILED"
  fi
fi
