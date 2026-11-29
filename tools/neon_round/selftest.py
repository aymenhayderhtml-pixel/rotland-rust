#!/usr/bin/env python3
"""Proves the Neon tools accept good answers and refuse bad ones. Changes no files.

  python3 -I tools/neon_round/selftest.py
"""
import contextlib, io, json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import apply, pack  # noqa: E402
from common import *  # noqa: E402,F403

RS = "game_camp/src/economy/trader.rs"
SAVE = "game_camp/src/economy/wallet.rs"
LIB = "rotland_ui/src/gunsmith_ui/mod.rs"
TESTS = "game/tests/all/main.rs"
OLD_TESTS = "game/tests/all/economy_tests.rs"
DATA = "data/gunsmith.json"
JOB = {"Files": [RS, SAVE, LIB, TESTS, OLD_TESTS, DATA], "New": ["game/tests/all/", "rotland_ui/src/shop_ui/"],
       "Context": [], "brief": ""}
END = "=== PART 1 OF 1 DONE ===\n"
NOTES = "".join(f"=== {n} ===\n```text\nnone\n```\n=== END ===\n" for n in apply.NOTE_BLOCKS)


def block(path, text, lang="rust", kind="FILE"):
    return f"=== {kind}: {path} ===\n```{lang}\n{text.rstrip()}\n```\n=== END ===\n"


def edit(path, *pairs):
    groups = "\n".join(f"@@ FIND\n{a}\n@@ WITH\n{b}\n@@ DONE" if b else f"@@ FIND\n{a}\n@@ WITH\n@@ DONE"
                       for a, b in pairs)
    return block(path, groups, kind="EDIT")


def answer(changes=None, skip=(), extra="", notes=NOTES, end=END):
    """Keeps every file except `changes` {path: block text}."""
    changes = changes or {}
    out = [changes.get(p) or f"=== KEEP: {p} ===\n" for p in JOB["Files"] if p not in skip]
    return "Plan: hello\n\n" + "\n".join(out) + extra + notes + end


def main():
    bad = 0

    def report(label, ok, why=""):
        nonlocal bad
        bad += not ok
        print(("ok   " if ok else "FAIL ") + label + ("" if ok else f"  -> {why}"))

    def run(text, **kw):
        with contextlib.redirect_stdout(io.StringIO()):
            return apply.check(JOB, text, **kw)

    def expect(label, text, want=None, **kw):
        errors, warnings, plan, _ = run(text, **kw)
        report(label, (not errors) if want is None else any(want in e for e in errors), errors[:3])
        return warnings, plan

    broken = [p for p in git_files("*.rs") if bracket_error(lex(read(p)))]
    report("the code reader understands every Rust file", not broken, broken[:3])

    src, data, old_tests = read(RS), read(DATA), read(OLD_TESTS)
    whole = {p: block(p, read(p), "json" if p.endswith("json") else "rust") for p in JOB["Files"]}
    expect("every file kept", answer())
    warnings, _ = expect("every file printed, unchanged", answer(whole))
    report("unchanged files give no warnings", not warnings, warnings)
    two = answer(whole).replace(f"=== FILE: {LIB}", f"=== PART 1 OF 2 DONE ===\nnext\n=== FILE: {LIB}", 1)
    expect("two parts", two.replace("1 OF 1", "2 OF 2"))

    # edits
    lines = src.split("\n")
    once = [x for x in lines if x.strip() and lines.count(x) == 1]
    first, last = once[0], once[-1]
    _, plan = expect("edit", answer({RS: edit(RS, (first, first + "\n// added"), (last, last))}))
    report("edit gives exactly the right text", plan and plan[0][RS] == src.replace(first + "\n", first + "\n// added\n", 1))
    _, plan = expect("edit that deletes a line", answer({TESTS: edit(TESTS, ("mod none_such;", ""))}),
                     "appears 0 times")
    body, errs = apply.apply_edits(RS, f"@@ FIND\n{first}\n@@ WITH\n@@ DONE")
    report("empty WITH deletes the line", body == src.replace(first + "\n", "", 1) and not errs, errs)
    twice = next(x for x in lines if x.strip() and lines.count(x) > 1)
    expect("FIND that appears twice or more", answer({RS: edit(RS, (twice, "x"))}), "must be 1")
    expect("FIND that is empty", answer({RS: edit(RS, ("", "x"))}), "empty FIND")
    expect("edit cut off", answer({RS: block(RS, f"@@ FIND\n{first}\n@@ WITH\nx", kind="EDIT")}), "cut off")
    expect("edit out of order", answer({RS: block(RS, "@@ WITH\nx\n@@ DONE", kind="EDIT")}), "wrong place")
    expect("edit without groups", answer({RS: block(RS, "hello", kind="EDIT")}), "outside an edit")
    expect("edit and file together", answer({RS: whole[RS] + edit(RS, (first, first))}), "written twice")
    expect("edit of another file", answer(extra=edit("rotland/src/main.rs", ("x", "y"))), "not in the job")
    expect("edit that breaks brackets", answer({RS: edit(RS, (first, first + "\nfn x() {"))}), "before its brackets")

    # cut off or careless answers
    expect("part 2 missing", answer(end="=== PART 1 OF 2 DONE ===\n"), "parts are missing")
    expect("no final line", answer(end=""), "parts are missing")
    expect("FIXES block missing", answer(notes=NOTES.replace("=== FIXES ===", "=== NOTES ===")), "FIXES block is missing")
    expect("file forgotten", answer(skip=[RS]), "missing from the answer")
    expect("file listed twice", answer(extra=f"=== DELETE: {RS} ===\n"), "more than once")
    expect("block cut off", answer(whole).replace("```\n=== END ===\n", "", 1), "cut off")
    expect("fence lost", answer(whole).replace("```rust\n", "", 1), "code block")
    expect("half a file", answer({RS: block(RS, src[:src.rindex("}")])}), "before its brackets")
    expect("placeholder", answer({RS: block(RS, src + "\n// ... rest of the code unchanged")}), "placeholder")

    # forbidden code and places
    for label, code, want in (
            ("unsafe", "fn z() { unsafe {} }", "unsafe"), ("todo", "fn z() { todo!() }", "todo!"),
            ("allow", "#[allow(dead_code)]\nfn z() {}", "#[allow]"), ("program start", "use std::{process};", "process"),
            ("file access", "use std::fs;", "`fs`")):
        expect(f"forbidden: {label}", answer({RS: block(RS, src + "\n" + code)}), want)
    expect("forbidden code in a new test file",
           answer(extra=block("game/tests/all/zz_new_tests.rs", "fn z() { std::fs::read(\"x\"); }")), "`fs`")
    for path in ("../x.rs", "/tmp/x.rs", "rotland_ui/src/shop_ui/../../x.rs"):
        expect(f"bad path {path}", answer(extra=block(path, "")), "bad path")
    expect("file outside the job", answer(extra=block("rotland/src/main.rs", "")), "not in the job")
    expect("existing file used as new", answer(extra=block("game/tests/all/gunsmith_tests.rs", "")), "not in the job")
    expect("new file in another folder", answer(extra=block("engine/src/zz.rs", "")), "not allowed there")
    expect("new script", answer(extra=block("game/tests/all/zz.sh", "")), "not allowed there")
    expect("new build script", answer(extra=block("rotland_ui/src/shop_ui/build.rs", "")), "not allowed there")

    # tests: new ones are welcome, old ones are locked
    new_test = "\n#[test]\nfn zz_new() {\n    assert_eq!(1 + 1, 2);\n}\n"
    expect("new test file", answer(
        {TESTS: block(TESTS, read(TESTS) + "\nmod zz_new_tests;")},
        extra=block("game/tests/all/zz_new_tests.rs", new_test)))
    expect("new test in an old file", answer({OLD_TESTS: block(OLD_TESTS, old_tests + new_test)}))
    weaker = old_tests.replace("assert", "let _ = 1; assert", 1)
    expect("old test changed", answer({OLD_TESTS: block(OLD_TESTS, weaker)}), "locked test")
    i = old_tests.index("#[test]")
    expect("old test switched off", answer({OLD_TESTS: block(OLD_TESTS, old_tests[:i] + old_tests[i + 7:])}), "locked test")
    expect("old test ignored", answer(
        {OLD_TESTS: block(OLD_TESTS, old_tests.replace("#[test]", "#[test]\n#[ignore]", 1))}), "#[ignore]")
    expect("test file deleted", answer({OLD_TESTS: f"=== DELETE: {OLD_TESTS} ===\n"}), "may not be deleted")
    mod = next(x for x in read(TESTS).split("\n") if x.startswith("mod "))
    expect("test module line removed", answer({TESTS: edit(TESTS, (mod, ""))}), "locked test")
    expect("cfg(test) line removed", answer({LIB: block(LIB, read(LIB).replace("#[cfg(test)]", "", 1))}), "locked test")
    inline = "#[cfg(test)]\nmod t {\n    #[test]\n    fn a() {\n        assert!(true);\n    }\n}\n"
    more = inline.replace("}\n}\n", "}\n    #[test]\n    fn b() {}\n}\n")
    lost = apply.test_parts(inline) - apply.test_parts(more)
    report("inline tests may grow", not lost, lost)
    report("inline tests may not change",
           bool(apply.test_parts(inline) - apply.test_parts(inline.replace("assert!(true)", "return"))))

    # data
    obj = json.loads(data)
    expect("data key added", answer({DATA: block(DATA, json.dumps({**obj, "zzNew": 1}), "json")}))
    expect("data emptied", answer({DATA: block(DATA, "{}", "json")}), "lost value")
    expect("data broken", answer({DATA: block(DATA, data.rstrip()[:-1], "json")}), "not valid JSON")
    report("data list may gain an entry", not apply.superset([{"a": 1}, {"a": 2}], [{"a": 1}, {"a": 3}, {"a": 2, "b": 1}]))
    report("data list may not lose an entry", bool(apply.superset([{"a": 1}, {"a": 2}], [{"a": 1}])))
    report("data number list may not grow", bool(apply.superset([1, 2], [1, 2, 3])))

    # saves
    same = {p: read(p) for p in JOB["Files"] if p.endswith(".rs")}
    p, name, text = next((p, k[0], v) for p, s in same.items() for k, v in apply.save_parts(s).items()
                         if "struct" in v)
    changed = same[p].replace(text, text.rstrip()[:-1] + "    pub zz: u32,\n}")
    expect("saved type changed", answer({p: block(p, changed)}), f"read it above: {name}")
    expect("saved type changed, then allowed", answer({p: block(p, changed)}), allow_save=True)
    p, text = next((p, v) for p, s in same.items() for k, v in apply.save_parts(s).items()
                   if k[0].startswith(("to_save", "from_save")))
    i = text.index("{") + 1
    expect("save function changed",
           answer({p: block(p, same[p].replace(text, text[:i] + " let _zz = 1; " + text[i:]))}), "data changed")

    num = re.search(r"(?<![\w.])\d{2,}(?:\.\d+)?(?![\w.])", without_tests(same[LIB]))
    if num:
        warnings, _ = expect("number changed", answer({LIB: block(LIB, same[LIB].replace(num.group(), "98765.5"))}))
        report("changed number gives a warning", any("numbers" in w for w in warnings), warnings)
    base = fingerprints(JOB["Files"])
    report("unchanged files pass the same-as-prompt check", apply.changed_since(JOB, base) == [])
    report("a file changed after the prompt is found", apply.changed_since(JOB, {**base, RS: "old"}) == [RS])
    report("private text is found", bool(pack.private_hits(f"see {os.path.expanduser('~')}/x")))
    print("SELFTEST: PASS" if not bad else f"SELFTEST: FAIL ({bad})")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
