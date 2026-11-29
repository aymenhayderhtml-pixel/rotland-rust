#!/usr/bin/env python3
"""Write one paste-ready file for Neon:  python3 -I tools/overhaul/pack.py shops"""
import os, re, sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403


def idents(src):
    return {t.text for t in lex(src) if t.kind == "id"}


def owner_type(owner):
    """`impl<T> Foo<T> for Bar` -> Bar"""
    owner = re.sub(r"^(impl|trait)\s*(<[^{]*?>\s+)?", "", owner).split(" where ")[0]
    m = re.search(r"([A-Za-z_]\w*)\s*(<.*)?$", owner.split(" for ")[-1].strip())
    return m.group(1) if m else ""


def listing(found):
    """Items grouped by file and impl block, as Rust text."""
    out, groups = [], defaultdict(list)
    for it in found:
        groups[(it.file, it.owner)].append(it.text)
    for (file, owner), texts in sorted(groups.items()):
        body = "\n".join(dict.fromkeys(texts))
        out.append(f"// {file}" + (f"  in `{' '.join(owner.split())}`" if owner else "") + f"\n{body}\n")
    return "````rust\n" + "\n".join(out) + "````\n"


def full(path, lang="rust"):
    return f"### `{path}`\n````{lang}\n{read(path).rstrip()}\n````\n"


def build(name):
    area = load_area(name)
    mine = set(area["files"])
    everything = {p: read(p) for p in git_files("*.rs")}
    outside = {p: s for p, s in everything.items() if p not in mine}
    outside_ids = {p: idents(s) for p, s in outside.items()}

    my_items = [it for p in area["files"] for it in items(everything[p], p)]
    out_items = [it for p, s in outside.items() if not is_test_path(p) and "/examples/" not in p
                 for it in items(s, p)]
    my_names = {it.name for it in my_items}
    out_names = Counter(it.name for it in out_items)

    # Files that really use this area: they mention a name only this area defines.
    unique = {n for n in my_names if n not in out_names and len(n) > 3}
    touching = [p for p, ids in outside_ids.items() if ids & unique]
    used = set().union(*[outside_ids[p] for p in touching]) if touching else set()
    locked = [it for it in my_items if it.name in used]

    mods = {os.path.splitext(os.path.basename(p))[0] for p in mine} | {
        os.path.basename(os.path.dirname(p)) for p in mine}
    mods -= {"mod", "lib", "src", "screen", "action", "config", "rules", "actions"}
    uses = set()
    for p in touching:
        for m in re.finditer(r"^\s*((?:pub(?:\([^)]*\))?\s+)?use\s[^;]+;)", outside[p], re.M):
            if idents(m.group(1)) & (mods | unique):
                uses.add(" ".join(m.group(1).split()) + f"  // {p}")
        for m in re.finditer(r"\b(?:\w+::)+\w+", outside[p]):
            if set(m.group().split("::")[:-1]) & mods:
                uses.add(m.group() + f"  // {p}")

    need = set().union(*[idents(everything[p]) for p in mine])
    types = [it for it in out_items if it.kind != "fn" and it.name in need]
    type_names = {it.name for it in types}
    fns = [it for it in out_items if it.kind == "fn" and it.name in need and (
        not it.owner or owner_type(it.owner) in type_names or out_names[it.name] <= 2)]

    with open(os.path.join(HERE, "prompt.md"), encoding="utf-8") as f:
        text = f.read()
    text = text.replace("{title}", area["title"]).replace(
        "{new_under}", "\n".join(f"- `{p}`" for p in area["new_under"]))
    file_list = "\n".join(f"- `{p}`" for p in area["files"])
    cargo = sorted({p.split("/")[0] + "/Cargo.toml" for p in mine})
    parts = [
        text,
        f"## Files to redesign ({len(mine)})\n{file_list}\n",
        *[full(p) for p in area["files"]],
        "## Names used by other code (keep these exactly)\n" + listing(locked),
        "## Paths other code uses (these must keep working)\n````rust\n"
        + "\n".join(sorted(uses)) + "\n````\n",
        "## Other game code you can call (signatures only, do not change)\n" + listing(types + fns),
        "## Crate dependencies (do not change)\n", *[full(p, "toml") for p in cargo],
        "## Data files (you may only add keys)\n", *[full(p, "json") for p in area["data"]],
        "## Locked tests (must pass as they are)\n", *[full(p) for p in area["tests"]],
        "Now start with the short plan and part 1. Every part must end with its "
        "`=== PART k OF n DONE ===` line.\n",
    ]
    stats = dict(files=len(mine), code=sum(len(everything[p]) for p in mine), locked=len(locked),
                 context=len(types) + len(fns), touching=len(touching), paths=len(uses))
    return "\n".join(parts), stats


def main():
    name = sys.argv[1]
    text, stats = build(name)
    out = os.path.join(ROOT, "neon", "out", f"{name}.md")
    answer = os.path.join(ROOT, "neon", "in", f"{name}.md")
    for p in (out, answer):
        os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        f.write(text)
    if not os.path.exists(answer):
        open(answer, "w").close()
    print(stats)
    print(f"paste this into Neon: {out}  (~{len(text) * 10 // 33:,} tokens)")
    print(f"paste the answer in:  {answer}")


if __name__ == "__main__":
    main()
