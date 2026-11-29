#!/usr/bin/env python3
"""Check Neon's answer and, only when every safety check passes, write it.

  python3 -I tools/overhaul/apply.py shops            # check only, changes nothing
  python3 -I tools/overhaul/apply.py shops --write    # check, then write the files
  --allow-save-change   accept a change to saved data (only after someone looked at it)
"""
import json, os, re, subprocess, sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403

MARK = re.compile(r"^===\s*(.*?)\s*===\s*$")
LAZY = re.compile(r"^\W*\.\.\.\W*$|\b(rest of|remaining) (the )?(code|file|function|impl)|"
                  r"\b(code|rest) (is |stays )?(unchanged|the same|omitted)|"
                  r"\b(existing|previous) code\b.*\.\.\.", re.I)
# Neon's code runs on this PC during the tests, so it may not add any of these.
BANNED = {"unsafe", "process", "net", "fs", "Command", "TcpStream", "UdpSocket", "File",
          "OpenOptions", "extern", "libc", "no_mangle"}
BANNED_ATTRS = {"allow", "expect", "path", "ignore"}
BANNED_MACROS = {"todo", "unimplemented", "include", "include_str", "include_bytes", "env",
                 "option_env", "asm", "global_asm"}


def parse(text):
    """-> files {path: text}, deleted, kept, notes {name: text}, errors"""
    files, deleted, kept, notes, errors, parts = {}, [], [], {}, [], []
    cur, body = None, []
    for line in text.replace("\r\n", "\n").split("\n"):
        m = MARK.match(line)
        word = m.group(1) if m else None
        if word is None:
            if cur:
                body.append(line)
            continue
        if word == "END":
            if not cur:
                errors.append("an END line without a block before it")
                continue
            kind, path = cur
            inner = "\n".join(body).strip("\n").split("\n")
            if len(inner) < 2 or not re.match(r"^```\w*\s*$", inner[0]) or inner[-1].strip() != "```":
                errors.append(f"{path}: the code block (```) is missing or not closed")
            content = "\n".join(inner[1:-1]).strip("\n") + "\n"
            if kind == "note":
                notes[path] = content
            elif path in files:
                errors.append(f"{path}: written twice")
            else:
                files[path] = content
            cur, body = None, []
            continue
        if cur:
            errors.append(f"{cur[1]}: cut off (no END line)")
            cur, body = None, []
        key, _, rest = word.partition(":")
        rest = rest.strip().strip("`")
        done = re.match(r"^PART (\d+) OF (\d+) DONE$", word)
        if done:
            parts.append((int(done[1]), int(done[2])))
        elif key == "FILE":
            cur, body = ("file", rest), []
        elif key == "DELETE":
            deleted.append(rest)
        elif key == "KEEP":
            kept.append(rest)
        elif word in ("NOTES", "IMPROVEMENTS"):
            cur, body = ("note", word), []
        else:
            errors.append(f"unknown line: === {word} ===")
    if cur:
        errors.append(f"{cur[1]}: cut off (no END line)")
    total = parts[-1][1] if parts else 0
    if not parts or parts != [(k, total) for k in range(1, total + 1)]:
        errors.append(f"parts are missing or out of order (found {parts or 'none'})")
    return files, deleted, kept, notes, errors


def superset(old, new, where=""):
    """Paths in `old` JSON whose value is missing or different in `new`."""
    if isinstance(old, dict) and isinstance(new, dict):
        return [e for k, v in old.items() for e in
                (superset(v, new[k], f"{where}.{k}") if k in new else [f"{where}.{k}"])]
    return [] if type(old) is type(new) and old == new else [where or "(whole file)"]


def test_parts(src):
    """Everything a file says about tests: test module lines, blocks and #[test] functions."""
    toks = lex(src)
    t = [x.text for x in toks]
    out = Counter()
    for a, b in test_blocks(src, toks):
        out[" ".join(x.text for x in lex(src[a:b]))] += 1
    for i in range(len(t)):
        if t[i:i + 7] == ["#", "[", "cfg", "(", "test", ")", "]"]:
            out["cfg(test) " + " ".join(t[i + 7:i + 10])] += 1
        if t[i:i + 4] == ["#", "[", "test", "]"]:
            out["#[test]"] += 1
    return out


def literals(srcs):
    nums, texts = Counter(), Counter()
    for s in srcs:
        for t in lex(without_tests(s)):
            if t.kind == "num":
                v = re.sub(r"_?(f32|f64|[iu](8|16|32|64|128|size))$", "", t.text).replace("_", "")
                try:
                    nums[float(v)] += 1
                except ValueError:
                    nums[t.text] += 1
            elif t.kind == "str" and len(t.text) > 3:
                texts[t.text] += 1
    return nums, texts


def check(area, answer, allow_save=False):
    """-> (errors, warnings, plan, report)"""
    files, deleted, kept, notes, errors = parse(answer)
    warnings, mine = [], set(area["files"])
    for path in [*files, *deleted, *kept]:
        bad = (not path or os.path.isabs(path) or "\\" in path
               or any(x in ("", ".", "..") for x in path.split("/")))
        if bad:
            errors.append(f"{path or '(empty)'}: bad path")
        elif is_test_path(path):
            errors.append(f"{path}: tests are locked")
        elif path not in mine:
            real = os.path.realpath(os.path.join(ROOT, path))
            new_ok = (path in files and path.endswith(".rs") and not os.path.lexists(os.path.join(ROOT, path))
                      and real == os.path.join(os.path.realpath(ROOT), path)
                      and any(path.startswith(d) for d in area["new_under"]))
            if not new_ok and not (path in files and path in area["data"]):
                errors.append(f"{path}: not part of this area")
    seen = Counter([p for p in files if p in mine] + deleted + kept)
    errors += [f"{p}: missing from the answer" for p in sorted(mine - set(seen))]
    errors += [f"{p}: listed more than once" for p, n in seen.items() if n > 1]
    if errors:
        return errors, warnings, None, notes

    before = {p: read(p) for p in mine}
    after = {p: s for p, s in before.items() if p in kept}
    after.update({p: s for p, s in files.items() if p.endswith(".rs")})
    for p, s in files.items():
        if not p.endswith(".rs"):
            try:
                lost = superset(json.loads(read(p)), json.loads(s))
                errors += [f"{p}: changed or lost value {x}" for x in lost[:10]]
            except ValueError as e:
                errors.append(f"{p}: not valid JSON ({e})")
            continue
        why = bracket_error(lex(s))
        if why:
            errors.append(f"{p}: {why}")
        for t in lex(s, comments=True):
            if t.kind == "comment" and LAZY.search(t.text.strip("/*! \n")):
                errors.append(f"{p}: placeholder comment: {t.text[:70]}")
    if errors:
        return errors, warnings, None, notes

    def total(fn, srcs):
        return sum((fn(s) for s in srcs), Counter())

    old_tests, new_tests = total(test_parts, before.values()), total(test_parts, after.values())
    if old_tests != new_tests:
        errors.append("the tests inside these files (or their `#[cfg(test)]` lines) changed")

    def banned(s):
        t = [x.text for x in lex(s)]
        out = Counter(x for x in t if x in BANNED)
        for i in range(len(t) - 1):
            if t[i + 1] == "!" and t[i] in BANNED_MACROS:
                out[t[i] + "!"] += 1
            if t[i] == "[" and t[i + 1] in BANNED_ATTRS and i and t[i - 1] in "#!":
                out[f"#[{t[i + 1]}]"] += 1
        return out

    more = total(banned, after.values()) - total(banned, before.values())
    errors += [f"adds forbidden code: `{w}` ({n} more than before)" for w, n in more.items()]

    old_save, new_save = total(serde_shapes, before.values()), total(serde_shapes, after.values())
    if old_save != new_save:
        names = sorted({n for n, _ in (old_save - new_save) + (new_save - old_save)})
        msg = "save or settings data types changed: " + ", ".join(names)
        (warnings if allow_save else errors).append(msg)

    (n0, t0), (n1, t1) = literals(before.values()), literals(after.values())
    for label, a, b in (("numbers", n0, n1), ("texts", t0, t1)):
        gone, new = sorted(map(str, set(a) - set(b))), sorted(map(str, set(b) - set(a)))
        if gone:
            warnings.append(f"{label} no longer in the code ({len(gone)}): " + ", ".join(gone[:40]))
        if new:
            warnings.append(f"new {label} in the code ({len(new)}): " + ", ".join(new[:40]))

    def names(srcs):
        return {it.name for p, s in srcs.items() for it in items(s, p)}
    gone = sorted(names(before) - names(after))
    if gone:
        warnings.append(f"public names removed ({len(gone)}): " + ", ".join(gone[:60]))

    a = [sum(x) for x in zip(*(size(s) for s in before.values()))]
    b = [sum(x) for x in zip(*(size(s) for s in after.values()))]
    print(f"files {len(before)} -> {len(after)}")
    for label, x, y in zip(("code lines", "code tokens", "characters"), a, b):
        print(f"{label:12} {x:7,} -> {y:7,}  ({100 * (y - x) / x:+.1f}%)")
    return errors, warnings, (files, deleted), notes


def main():
    name, flags = sys.argv[1], set(sys.argv[2:])
    if flags - {"--write", "--allow-save-change"}:
        sys.exit(__doc__)
    area = load_area(name)
    with open(os.path.join(ROOT, "neon", "in", f"{name}.md"), encoding="utf-8") as f:
        answer = f.read()
    errors, warnings, plan, notes = check(area, answer, "--allow-save-change" in flags)
    for w in warnings:
        print("CHECK THIS:", w)
    if errors:
        print("\n".join(f"REJECTED: {e}" for e in errors))
        print("APPLY: REJECTED (nothing was changed)")
        return 1
    files, deleted = plan
    if "--write" not in flags:
        print("APPLY: OK (nothing written yet; add --write)")
        return 0
    touched = sorted({*area["files"], *area["data"], *files, *deleted})
    dirty = subprocess.run(["git", "status", "--porcelain", "--", *touched], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout
    branch = subprocess.run(["git", "branch", "--show-current"], cwd=ROOT,
                            capture_output=True, text=True, check=True).stdout.strip()
    if dirty or branch == "main":
        print("APPLY: REJECTED (" + ("on main" if branch == "main" else "these files have unsaved changes") + ")")
        return 1
    for p, s in files.items():
        full = os.path.join(ROOT, p)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as f:
            f.write(s)
    for p in deleted:
        os.remove(os.path.join(ROOT, p))
    if notes:
        os.makedirs(os.path.join(ROOT, "tasks", "overhaul"), exist_ok=True)
        with open(os.path.join(ROOT, "tasks", "overhaul", f"{name}-notes.md"), "w", encoding="utf-8") as f:
            f.write("\n".join(f"## Neon {k.lower()} (not checked)\n\n{v}" for k, v in notes.items()))
    print(f"APPLY: WRITTEN ({len(files)} files written, {len(deleted)} deleted)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
