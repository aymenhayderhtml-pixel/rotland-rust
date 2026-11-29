#!/usr/bin/env python3
"""Check Neon's answer and, only when every safety check passes, write it.

  python3 -I tools/neon_round/apply.py R50-N1            # check only, changes nothing
  python3 -I tools/neon_round/apply.py R50-N1 --write    # check, then write the files
  --allow-save-change   accept the printed saved-data changes (only after you read them)
"""
import argparse, difflib, json, os, re, subprocess, sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403

MARK = re.compile(r"^===\s*(.*?)\s*===\s*$")
NOTE_BLOCKS = ("NOTES", "FIXES", "IMPROVEMENTS")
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
    """-> files {path: text}, edits {path: text}, deleted, kept, notes {name: text}, errors"""
    files, edits, deleted, kept, notes, errors, parts = {}, {}, [], [], {}, [], []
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
            elif path in files or path in edits:
                errors.append(f"{path}: written twice")
            else:
                (files if kind == "file" else edits)[path] = content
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
        elif key == "EDIT":
            cur, body = ("edit", rest), []
        elif key == "DELETE":
            deleted.append(rest)
        elif key == "KEEP":
            kept.append(rest)
        elif word in NOTE_BLOCKS:
            cur, body = ("note", word), []
        else:
            errors.append(f"unknown line: === {word} ===")
    if cur:
        errors.append(f"{cur[1]}: cut off (no END line)")
    total = parts[-1][1] if parts else 0
    if not parts or parts != [(k, total) for k in range(1, total + 1)]:
        errors.append(f"parts are missing or out of order (found {parts or 'none'})")
    errors += [f"the {n} block is missing" for n in NOTE_BLOCKS if n not in notes]
    return files, edits, deleted, kept, notes, errors


def apply_edits(path, body):
    """-> (new text, errors) after the FIND / WITH / DONE groups of one EDIT block."""
    text, state, find, new, errors, count = "\n" + read(path), None, [], [], [], 0
    for line in body.rstrip("\n").split("\n"):
        word = line.strip()
        if word in ("@@ FIND", "@@ WITH", "@@ DONE"):
            if word != {None: "@@ FIND", "find": "@@ WITH", "with": "@@ DONE"}[state]:
                return None, [f"{path}: '{word}' is in the wrong place"]
            if word == "@@ FIND":
                state, find, new = "find", [], []
            elif word == "@@ WITH":
                state = "with"
            else:
                state, count = None, count + 1
                old = "\n" + "\n".join(find) + "\n"
                hits = len(re.findall("(?=" + re.escape(old) + ")", text))
                if not "".join(find).strip():
                    errors.append(f"{path}: edit {count} has an empty FIND")
                elif hits != 1:
                    errors.append(f"{path}: edit {count} FIND appears {hits} times (must be 1): "
                                  f"{next(x for x in find if x.strip()).strip()[:60]}")
                else:
                    text = text.replace(old, "\n" + "".join(x + "\n" for x in new))
        elif state == "find":
            find.append(line)
        elif state == "with":
            new.append(line)
        elif word:
            errors.append(f"{path}: text outside an edit: {word[:60]}")
    if state:
        errors.append(f"{path}: the last edit is cut off")
    if not count:
        errors.append(f"{path}: EDIT block without edits")
    return text[1:], errors


def superset(old, new, where=""):
    """Paths in `old` JSON whose value is missing or different in `new`."""
    if isinstance(old, dict) and isinstance(new, dict):
        return [e for k, v in old.items() for e in
                (superset(v, new[k], f"{where}.{k}") if k in new else [f"{where}.{k}"])]
    if isinstance(old, list) and isinstance(new, list) and all(isinstance(x, (dict, str)) for x in old + new):
        k = 0  # every old entry must still be there, in the same order
        for i, v in enumerate(old):
            while k < len(new) and superset(v, new[k]):
                k += 1
            if k == len(new):
                return [f"{where}[{i}]"]
            k += 1
        return []
    return [] if type(old) is type(new) and old == new else [where or "(whole file)"]


def test_parts(src, path=""):
    """Every locked test piece: whole functions, constants and types in test code, `mod` lines."""
    out, toks = Counter(), lex(src)
    t = [x.text for x in toks]
    for i in range(len(t) - 9):
        if t[i:i + 7] == ["#", "[", "cfg", "(", "test", ")", "]"]:
            out["cfg(test) " + " ".join(t[i + 7:i + 10])] += 1
    areas = [(0, len(src))] if is_test_path(path) else test_blocks(src, toks)
    for a, b in areas:
        part = [x for x in toks if a <= x.start < b]
        words = [x.text for x in part]
        for i in range(len(part) - 1):
            named = words[i] in KINDS | {"mod"} and part[i + 1].kind == "id"
            if not named and words[i:i + 2] != ["macro_rules", "!"]:
                continue
            s = i
            while s and words[s - 1] in ("pub", "const", "async", "unsafe"):
                s -= 1
            s, j = attrs_start(part, s), i
            while j < len(part) and words[j] not in ("{", ";"):
                j = close(part, j) + 1 if words[j] in ("(", "[") else j + 1
            if j < len(part) and words[j] == "{":
                # a test module may gain tests; its own pieces are checked one by one
                j = i + 1 if words[i] == "mod" else close(part, j)
            out[" ".join(words[s:j + 1])] += 1
    return out


def save_parts(src):
    """{(name, tokens): text} for serde types and to_save/from_save functions."""
    out = {}
    for it in items(src, "", pub_only=False):
        if it.kind in ("struct", "enum") and re.search(r"\b(Serialize|Deserialize)\b", it.text):
            words = [x.text for x in lex(it.text) if x.text not in ("pub", ",")]
            out[(it.name, " ".join(words))] = it.text
    body = without_tests(src)
    toks = lex(body)
    for i in range(len(toks) - 1):
        if toks[i].text == "fn" and re.match(r"(to|from)_save", toks[i + 1].text):
            j = i
            while j < len(toks) - 1 and toks[j].text not in ("{", ";"):
                j = close(toks, j) + 1 if toks[j].text in ("(", "[") else j + 1
            end = close(toks, j) if toks[j].text == "{" else j
            text = body[toks[i].start:toks[end].end]
            out[(toks[i + 1].text, " ".join(x.text for x in toks[i:end + 1]))] = text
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


def check(job, answer, allow_save=False):
    """-> (errors, warnings, (files, deleted), notes)"""
    files, edits, deleted, kept, notes, errors = parse(answer)
    warnings, mine = [], set(job["Files"])
    for path in [*files, *edits, *deleted, *kept]:
        if (not path or os.path.isabs(path) or "\\" in path
                or any(x in ("", ".", "..") for x in path.split("/"))):
            errors.append(f"{path or '(empty)'}: bad path")
        elif path in mine:
            if path in deleted and (is_test_path(path) or not path.endswith(".rs")):
                errors.append(f"{path}: this file may not be deleted")
        elif path not in files or os.path.lexists(os.path.join(ROOT, path)):
            errors.append(f"{path}: not in the job's Files list")
        else:
            real = os.path.join(os.path.realpath(ROOT), path)
            if not (path.endswith(EDITABLE) and os.path.basename(path) != "build.rs"
                    and any(path.startswith(d) for d in job["New"])
                    and os.path.realpath(os.path.join(ROOT, path)) == real):
                errors.append(f"{path}: new files are not allowed there")
    seen = Counter([p for p in [*files, *edits] if p in mine] + deleted + kept)
    errors += [f"{p}: missing from the answer" for p in sorted(mine - set(seen))]
    errors += [f"{p}: listed more than once" for p, n in seen.items() if n > 1]
    if errors:
        return errors, warnings, None, notes
    for path, body in edits.items():
        files[path], bad = apply_edits(path, body)
        errors += bad
    if errors:
        return errors, warnings, None, notes

    mine = {p for p in mine if p.endswith(".rs")}
    before = {p: read(p) for p in mine}
    after = {p: s for p, s in before.items() if p in kept}
    after.update({p: s for p, s in files.items() if p.endswith(".rs")})
    for p, s in files.items():
        if p.endswith(".wgsl"):
            continue
        if not p.endswith(".rs"):
            try:
                new = json.loads(s)
                lost = superset(json.loads(read(p)), new) if p in job["Files"] else []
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

    def tests(srcs):
        return sum((test_parts(s, p) for p, s in srcs.items()), Counter())

    gone = tests(before) - tests(after)
    errors += [f"a locked test was changed or removed: {x[:90]}" for x in list(gone)[:8]]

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

    def saved(srcs):
        return {k: v for s in srcs.values() for k, v in save_parts(s).items()}

    old_save, new_save = saved(before), saved(after)
    changed = {k: v for k, v in old_save.items() if k not in new_save}
    for (name, _), text in changed.items():
        now = [v for k, v in new_save.items() if k[0] == name and k not in old_save]
        print(f"--- saved data: {name} " + ("changed" if now else "REMOVED"))
        for v in now or [""]:
            print("\n".join(list(difflib.unified_diff(text.splitlines(), v.splitlines(), lineterm="", n=1))[2:]))
    if changed:
        msg = "saved or loaded data changed, read it above: " + ", ".join(sorted({n for n, _ in changed}))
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

    a = [sum(x) for x in zip(*(size(s) for p, s in before.items() if not is_test_path(p)))]
    b = [sum(x) for x in zip(*(size(s) for p, s in after.items() if not is_test_path(p)))]
    print(f"files {len(before)} -> {len(after)}")
    for label, x, y in zip(("code lines", "code tokens", "characters"), a, b):
        print(f"{label:12} {x:7,} -> {y:7,}  ({100 * (y - x) / max(x, 1):+.1f}%)")
    return errors, warnings, (files, deleted), notes


def changed_since(job, base):
    """Files of the job that are not the same as when the prompt was made."""
    now = fingerprints(job["Files"])
    return sorted(p for p in set(now) | set(base) if now.get(p) != base.get(p))


def write_fix(name, problems):
    """A short message the owner pastes into the same Neon chat."""
    out = os.path.join(ROOT, "neon", "out", f"{name}-fix.md")
    with open(out, "w", encoding="utf-8") as f:
        f.write("Your answer could not be used. None of it was kept: the files are the same as in my "
                "first message.\n\nProblems:\n````\n" + "\n".join(problems)[:20_000] + "\n````\n\n"
                "Find the cause of each problem and check the rest of your answer for the same mistake. "
                "Follow every rule from my first message. Then send your **whole corrected answer** again, "
                "from part 1, in exactly the same format (every file as EDIT, FILE, DELETE or KEEP, plus "
                "the NOTES, FIXES and IMPROVEMENTS blocks). EDIT blocks must match the original files "
                "from my first message.\n")
    print(f"FIX MESSAGE (owner pastes it into the same Neon chat): {out}")


def undo(name):
    """Put back every file the last --write changed, unless someone changed it since."""
    path = state_file(name, "written")
    if branch() == "main" or not os.path.exists(path):
        sys.exit("UNDO: STOP (on main, or nothing was written)")
    with open(path, encoding="utf-8") as f:
        written = json.load(f)
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True,
                          check=True).stdout.strip()
    edited = [p for p, h in fingerprints(written["files"]).items() if h != written["files"][p]]
    if edited or head != written["head"]:
        sys.exit(f"UNDO: STOP (changed after the answer was written: {edited or 'a new commit'})")
    old = [p for p in written["files"] if p not in written["new"]]
    if old:
        subprocess.run(["git", "restore", "--staged", "--worktree", "--", *old], cwd=ROOT, check=True)
    if written["new"]:
        subprocess.run(["git", "rm", "-q", "--cached", "--ignore-unmatch", "--", *written["new"]], cwd=ROOT, check=True)
    for p in written["new"]:
        os.remove(os.path.join(ROOT, p))
    os.remove(path)
    print(f"UNDO: DONE ({len(old)} files put back, {len(written['new'])} new files removed)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("job")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--allow-save-change", action="store_true")
    ap.add_argument("--undo", action="store_true", help="put back what the last --write changed")
    ap.add_argument("--fix-from", metavar="LOG", help="make a fix message for Neon from a gate log")
    args = ap.parse_args()
    name = args.job
    if args.fix_from:
        with open(args.fix_from, encoding="utf-8", errors="replace") as f:
            write_fix(name, f.read().splitlines())
        return 0
    if args.undo:
        undo(name)
        return 0
    job = load_job(name)
    with open(os.path.join(ROOT, "neon", "in", f"{name}.md"), encoding="utf-8") as f:
        answer = f.read()
    if not answer.strip():
        sys.exit("APPLY: STOP (the answer file is empty)")
    with open(state_file(name, "base"), encoding="utf-8") as f:
        moved = changed_since(job, json.load(f))
    if moved:
        sys.exit(f"APPLY: STOP (changed after the prompt was made, so pack again: {', '.join(moved)})")
    errors, warnings, plan, notes = check(job, answer, args.allow_save_change)
    for w in warnings:
        print("CHECK THIS:", w)
    if errors:
        print("\n".join(f"REJECTED: {e}" for e in errors))
        print("APPLY: REJECTED (nothing was changed)")
        if not all(e.startswith("saved or loaded data") for e in errors):
            write_fix(name, errors)
        return 1
    files, deleted = plan
    print(f"{len(files)} files to write, {len(deleted)} to delete: {' '.join(deleted) or 'none'}")
    if not args.write:
        print("APPLY: OK (nothing written yet; add --write)")
        return 0
    touched = sorted({*job["Files"], *files, *deleted})
    dirty = subprocess.run(["git", "status", "--porcelain", "--", *touched], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout
    if dirty or branch() == "main":
        sys.exit("APPLY: STOP (" + ("on main" if branch() == "main" else "these files have unsaved changes") + ")")
    new = [p for p in files if not os.path.lexists(os.path.join(ROOT, p))]
    for p, s in files.items():
        full = os.path.join(ROOT, p)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as f:
            f.write(s)
    for p in deleted:
        os.remove(os.path.join(ROOT, p))
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True,
                          check=True).stdout.strip()
    with open(state_file(name, "written"), "w", encoding="utf-8") as f:
        json.dump({"head": head, "new": new, "files": fingerprints([*files, *deleted])}, f)
    with open(os.path.join(ROOT, "tasks", f"{name}-neon-notes.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(f"## Neon {k.lower()} (not checked)\n\n{v}" for k, v in notes.items()))
    print(f"APPLY: WRITTEN ({len(files)} files written, {len(deleted)} deleted)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
