#!/usr/bin/env python3
"""Write one paste-ready file for Neon from tasks/<job>.md (run it in the round's worktree):

  python3 -I tools/neon_round/pack.py R50-N1
"""
import datetime, json, os, re, subprocess, sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403

WARN_TOKENS = 250_000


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


def full(path):
    lang = {"rs": "rust"}.get(path.rsplit(".", 1)[-1], path.rsplit(".", 1)[-1])
    return f"### `{path}`\n````{lang}\n{read(path).rstrip()}\n````\n"


def build(name):
    job = load_job(name)
    mine = [p for p in job["Files"] if p.endswith(".rs")]
    shown = set(mine) | {p for p in job["Context"] if p.endswith(".rs")}
    everything = {p: read(p) for p in git_files("*.rs")}
    outside = {p: s for p, s in everything.items() if p not in mine}
    outside_ids = {p: idents(s) for p, s in outside.items()}

    my_items = [it for p in mine if not is_test_path(p) for it in items(everything[p], p)]
    out_items = [it for p, s in outside.items() if not is_test_path(p) and "/examples/" not in p
                 for it in items(s, p)]
    my_names = {it.name for it in my_items}
    out_names = Counter(it.name for it in out_items)

    # Files that really use this code: they mention a name only these files define.
    unique = {n for n in my_names if n not in out_names and len(n) > 3}
    touching = [p for p, ids in outside_ids.items() if ids & unique]
    used = set().union(*[outside_ids[p] for p in touching]) if touching else set()
    locked = [it for it in my_items if it.name in used]

    # What the editable code and the brief mention, and where it is defined.
    need = set().union(idents(job["brief"]), *[idents(everything[p]) for p in shown])
    hidden = [it for it in out_items if it.file not in shown and it.name in need]
    types = [it for it in hidden if it.kind != "fn"]
    type_names = {it.name for it in types}
    fns = [it for it in hidden if it.kind == "fn" and (
        not it.owner or owner_type(it.owner) in type_names or out_names[it.name] <= 2)]

    with open(os.path.join(HERE, "prompt.md"), encoding="utf-8") as f:
        text = f.read()
    text = (text.replace("{name}", name).replace("{date}", datetime.date.today().isoformat())
            .replace("{new}", "\n".join(f"- `{p}`" for p in job["New"]) or "- (no new files)"))
    cargo = sorted({p.split("/")[0] + "/Cargo.toml" for p in mine})
    parts = [
        text,
        "# The job\n\n" + job["brief"] + "\n",
        f"# Files you can edit ({len(job['Files'])})\n" + "\n".join(f"- `{p}`" for p in job["Files"]) + "\n",
        *[full(p) for p in job["Files"]],
        "# Names used by other code (keep these exactly)\n" + listing(locked),
        "# Other files to read (do not change)\n", *[full(p) for p in job["Context"]],
        "# Other game code you can call (signatures only, do not change)\n" + listing(types + fns),
        "# Crate dependencies (do not change)\n", *[full(p) for p in cargo],
        "Now start with the short plan and part 1. Every part must end with its "
        "`=== PART k OF n DONE ===` line.\n",
    ]
    return "\n".join(parts), f"{len(job['Files'])} files to edit, {len(job['Context'])} to read, " \
                             f"{len(locked)} locked names, {len(types) + len(fns)} other items"


def private_hits(text):
    """Personal text from this PC that must not go to another company."""
    def cfg(key):
        return subprocess.run(["git", "config", key], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    home = os.path.expanduser("~")
    words = {home, os.path.basename(home), cfg("user.email"), cfg("user.name"), "BEGIN PRIVATE KEY"}
    low = text.lower()
    return [w for w in words if len(w) > 3 and w.lower() in low]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    name = sys.argv[1]
    if branch() == "main":
        sys.exit("PACK: STOP (run this in the round's worktree, not on main)")
    text, stats = build(name)
    if private_hits(text):
        sys.exit(f"PACK: STOP (the prompt holds {len(private_hits(text))} kind(s) of private text, "
                 "such as a home folder, name or email; remove it from the job's files first)")
    out = os.path.join(ROOT, "neon", "out", f"{name}.md")
    answer = os.path.join(ROOT, "neon", "in", f"{name}.md")
    for p in (out, answer):
        os.makedirs(os.path.dirname(p), exist_ok=True)
    if os.path.exists(answer) and os.path.getsize(answer):
        k = 1
        while os.path.exists(f"{answer[:-3]}.old{k}.md"):
            k += 1
        os.rename(answer, f"{answer[:-3]}.old{k}.md")
        print(f"kept the earlier answer as {answer[:-3]}.old{k}.md")
    with open(out, "w", encoding="utf-8") as f:
        f.write(text)
    open(answer, "w").close()
    with open(state_file(name, "base"), "w", encoding="utf-8") as f:
        json.dump(fingerprints(load_job(name)["Files"]), f)
    tokens = len(text) * 10 // 33
    print(stats)
    print(f"PROMPT (owner copies all of it): {out}  (~{tokens:,} tokens)")
    print(f"ANSWER (owner pastes it here):   {answer}")
    if tokens > WARN_TOKENS:
        print(f"WARNING: over {WARN_TOKENS:,} tokens; split the job or trim its lists")


if __name__ == "__main__":
    main()
