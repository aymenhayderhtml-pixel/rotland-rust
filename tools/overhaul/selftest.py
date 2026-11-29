#!/usr/bin/env python3
"""Proves the overhaul tools refuse bad answers:  python3 -I tools/overhaul/selftest.py"""
import contextlib, io, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import apply  # noqa: E402
from common import *  # noqa: E402,F403

AREA = load_area("shops")
BIG = "game_camp/src/economy/trader.rs"
DATA = "data/economy.json"
END = "=== PART 1 OF 1 DONE ===\n"


def block(path, text, lang="rust"):
    return f"=== FILE: {path} ===\n```{lang}\n{text.rstrip()}\n```\n=== END ===\n"


def answer(changes=None, skip=(), extra="", end=END):
    """An answer that keeps every file except `changes` {path: new text}."""
    changes = changes or {}
    out = [block(p, changes[p]) if p in changes else f"=== KEEP: {p} ===\n"
           for p in AREA["files"] if p not in skip]
    return "Plan: hello\n\n" + "\n".join(out) + extra + end


def run(text):
    with contextlib.redirect_stdout(io.StringIO()):
        return apply.check(AREA, text)


def main():
    bad = 0

    def expect(label, text, want):
        nonlocal bad
        errors, warnings, _, _ = run(text)
        ok = (not errors) if want is None else any(want in e for e in errors)
        bad += not ok
        print(("ok   " if ok else "FAIL ") + label + ("" if ok else f"  -> {errors[:3]}"))
        return warnings

    # The code reader must understand every file in the game.
    for p in git_files("*.rs"):
        why = bracket_error(lex(read(p)))
        if why:
            bad += 1
            print(f"FAIL code reader: {p}: {why}")
    src = read(BIG)
    same = {p: read(p) for p in AREA["files"]}
    expect("every file kept", answer(), None)
    w = expect("every file printed, unchanged", answer(same), None)
    if w:
        bad += 1
        print("FAIL unchanged files gave warnings:", w)
    two = answer(same).replace("=== FILE: rotland_ui/src/lib.rs", "=== PART 1 OF 2 DONE ===\nnext\n"
                               "=== FILE: rotland_ui/src/lib.rs", 1).replace("1 OF 1", "2 OF 2")
    expect("two parts", two, None)
    expect("new file", answer(extra=block("rotland_ui/src/shop_ui/row.rs", "pub fn a() {}")), None)
    expect("part 2 missing", answer(end="=== PART 1 OF 2 DONE ===\n"), "parts are missing")
    expect("no final line", answer(end=""), "parts are missing")
    expect("file forgotten", answer(skip=[BIG]), "missing from the answer")
    expect("file listed twice", answer(extra=f"=== DELETE: {BIG} ===\n"), "more than once")
    cut = answer({BIG: src}).replace("```\n=== END ===\n", "", 1)
    expect("block cut off", cut, "cut off")
    expect("fence lost", answer({BIG: src}).replace("```rust\n", "", 1), "code block")
    expect("half a file", answer({BIG: src[:src.rindex("}")]}), "before its brackets")
    expect("placeholder", answer({BIG: src + "\n// ... rest of the code unchanged\n"}), "placeholder")
    expect("bare dots", answer({BIG: src + "\n// ...\n"}), "placeholder")
    expect("unsafe", answer({BIG: src + "\nfn z() { unsafe {} }\n"}), "unsafe")
    expect("allow", answer({BIG: src + "\n#[allow(dead_code)]\nfn z() {}\n"}), "#[allow]")
    expect("todo", answer({BIG: src + "\nfn z() { todo!() }\n"}), "todo!")
    expect("program start", answer({BIG: src + "\nuse std::{process};\n"}), "process")
    for path in ("../x.rs", "/tmp/x.rs", "rotland_ui/src/shop_ui/../../x.rs"):
        expect(f"path {path}", answer(extra=block(path, "")), "bad path")
    expect("other file", answer(extra=block("rotland/src/main.rs", "")), "not part of this area")
    expect("existing file used as new",
           answer(extra=block("rotland_ui/src/camp_ui/draw.rs", "")), "not part of this area")
    expect("test file", answer(extra=block(AREA["tests"][0], "")), "locked")
    ui = "rotland_ui/src/gunsmith_ui/mod.rs"
    expect("test line removed", answer({ui: read(ui).replace("#[cfg(test)]", "", 1)}), "tests inside")
    data = read(DATA)
    expect("data unchanged", answer(extra=block(DATA, data, "json")), None)
    expect("data emptied", answer(extra=block(DATA, "{}", "json")), "lost value")
    expect("data broken", answer(extra=block(DATA, data.rstrip()[:-1], "json")), "not valid JSON")
    saved = [(p, n, s) for p, t in same.items() for (n, s) in serde_shapes(t)]
    print(f"     saved/settings types found in this area: {len(saved)}")
    p, n, _ = saved[0]
    renamed = re.sub(rf"\bstruct {n}\b|\benum {n}\b", lambda m: m.group() + "X", same[p], count=1)
    expect("saved type renamed", answer({p: renamed}), "data types changed")
    m = re.search(r"(?<![\w.])\d{2,}(?:\.\d+)?(?![\w.])", without_tests(same[ui]))
    if m:
        w = expect("number changed (warning)", answer({ui: same[ui].replace(m.group(), "98765.5")}), None)
        if not any("numbers" in x for x in w):
            bad += 1
            print("FAIL changed number gave no warning")
    print("SELFTEST: PASS" if not bad else f"SELFTEST: FAIL ({bad})")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
