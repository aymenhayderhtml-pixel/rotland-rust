#!/usr/bin/env python3
"""ai_errors: turn cargo `--message-format=json` output into a short error list.

Reads JSON lines on stdin, or runs a command given after `--`:

  tools/cargo.sh check --message-format=json 2>&1 | python3 -I tools/ai_errors.py
  python3 -I tools/ai_errors.py -- cargo check --message-format=json

Prints only real errors (warnings when there are no errors), at most 5 lines:

  file:line:col [CODE] message | source line

Follow-on errors in the same file after its first 3 are skipped, duplicates
are dropped, and a clean run prints `OK: 0 errors`. Non-JSON lines are ignored
(cargo's own stderr text still shows when it runs the command for you).
"""

import json
import subprocess
import sys

MAX_LINES = 5
PER_FILE = 3


def one_line(text):
    return " ".join(str(text).split())


def read_diag(message):
    """A cargo JSON compiler message -> (level, file, 'file:line:col [CODE] msg | src') or None."""
    level = message.get("level")
    if level not in ("error", "warning"):
        return None
    text = one_line(message.get("message", ""))
    if level == "error" and text.startswith(("aborting due to", "could not compile")):
        return None
    code = (message.get("code") or {}).get("code") or level
    spans = message.get("spans") or []

    def local(candidate):
        return candidate.get("file_name") and not str(candidate["file_name"]).startswith("<")

    span = next((s for s in spans if s.get("is_primary") and local(s)), None)
    if span is None:
        span = next((s for s in spans if local(s)), None)
    if span is None and spans:
        span = spans[0]
    if span:
        path = span.get("file_name") or "?"
        line = span.get("line_start") or 0
        col = span.get("column_start") or 0
        source = one_line(" ".join(t.get("text", "") for t in span.get("text") or []))
    else:
        path, line, col, source = "?", 0, 0, ""
    if len(text) > 160:
        text = text[:157] + "..."
    if len(source) > 120:
        source = source[:117] + "..."
    out = f"{path}:{line}:{col} [{code}] {text}"
    if source:
        out += f" | {source}"
    return level, path, out


def report(lines):
    """Print the short list. Returns how many diagnostic lines (0 = clean)."""
    errors, warnings, seen = [], [], set()
    per_file = {}
    for raw in lines:
        raw = raw.strip()
        if not raw:
            continue
        try:
            record = json.loads(raw)
        except json.JSONDecodeError:
            continue
        if not isinstance(record, dict) or record.get("reason") != "compiler-message":
            continue
        diag = read_diag(record.get("message") or {})
        if diag is None:
            continue
        level, path, line = diag
        if line in seen:
            continue
        seen.add(line)
        if level == "error":
            count = per_file.get(path, 0) + 1
            per_file[path] = count
            if count > PER_FILE:
                continue  # follow-on error cascade in the same file
            errors.append(line)
        else:
            warnings.append(line)
    picked = errors or warnings
    if not picked:
        print("OK: 0 errors")
        return 0
    for line in picked[:MAX_LINES]:
        print(line)
    rest = len(picked) - MAX_LINES
    if rest > 0:
        print(f"... {rest} more {'errors' if errors else 'warnings'}")
    return min(len(picked), MAX_LINES)


def main(argv):
    if argv and argv[0] == "--":
        argv = argv[1:]
    if not argv:
        report(sys.stdin)
        return 0
    command = list(argv)
    if "--" not in command and not any("message-format" in arg for arg in command):
        command.append("--message-format=json")
    try:
        proc = subprocess.run(command, stdout=subprocess.PIPE, text=True)
    except OSError as exc:
        sys.exit(f"ai_errors: cannot run {command[0]}: {exc}")
    printed = report(proc.stdout.splitlines())
    if proc.returncode != 0 and printed == 0:
        print("(command failed without JSON diagnostics; see its output above)")
    return proc.returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
