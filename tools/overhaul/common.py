"""Shared helpers for the code overhaul tools: areas, a small Rust lexer, item lists."""
import json, os, re, subprocess
from collections import Counter, namedtuple

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
Tok = namedtuple("Tok", "kind text start end")
Item = namedtuple("Item", "kind name owner text file")

LEX = re.compile(r"""
  (?P<ws>\s+)
 |(?P<lc>//[^\n]*)
 |(?P<bc>/\*)
 |(?P<raw>(?:b|c)?r(?P<h>\#*)".*?"(?P=h))
 |(?P<str>(?:b|c)?"(?:\\.|[^"\\])*")
 |(?P<chr>b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[^}]*\}|.)|[^\\'\n])')
 |(?P<life>'[A-Za-z_]\w*)
 |(?P<num>\d[\d_]*(?:\.(?![.A-Za-z_])[\d_]*)?(?:[eE][+-]?\d+)?\w*)
 |(?P<id>(?:r\#)?[^\W\d]\w*)
 |(?P<p>.)
""", re.X | re.S)


def lex(src, comments=False):
    out, i = [], 0
    while i < len(src):
        m = LEX.match(src, i)
        kind, end = m.lastgroup, m.end()
        if m.group("raw") is not None:
            kind = "str"
        if kind == "bc":
            depth = 1
            while depth:
                n = re.compile(r"/\*|\*/").search(src, end)
                if not n:
                    end = len(src)
                    break
                depth += 1 if n.group() == "/*" else -1
                end = n.end()
        if kind in ("lc", "bc"):
            if comments:
                out.append(Tok("comment", src[i:end], i, end))
        elif kind != "ws":
            out.append(Tok(kind, src[i:end], i, end))
        i = end
    return out


PAIRS = {"(": ")", "[": "]", "{": "}"}


def bracket_error(toks):
    """None when every bracket is closed, else a short reason."""
    stack = []
    for t in toks:
        if t.kind != "p":
            continue
        if t.text in PAIRS:
            stack.append(PAIRS[t.text])
        elif t.text in PAIRS.values():
            if not stack or stack.pop() != t.text:
                return f"unexpected '{t.text}'"
        elif t.text == '"':
            return "unclosed text quote"
    return "file ends before its brackets are closed" if stack else None


def close(toks, i):
    """Index of the bracket matching the one at i (or the last token)."""
    depth = 0
    for j in range(i, len(toks)):
        if toks[j].kind == "p":
            if toks[j].text in PAIRS:
                depth += 1
            elif toks[j].text in PAIRS.values():
                depth -= 1
                if depth == 0:
                    return j
    return len(toks) - 1


def test_blocks(src, toks):
    """[(start, end)] of inline `#[cfg(test)] mod x { .. }` blocks."""
    out = []
    t = [x.text for x in toks]
    for i in range(len(t) - 9):
        if t[i:i + 7] == ["#", "[", "cfg", "(", "test", ")", "]"]:
            j = i + 7
            while j < len(t) and t[j] != "mod":
                if t[j] in ("{", ";", "fn"):
                    break
                j += 1
            if j + 2 < len(t) and t[j] == "mod" and t[j + 2] == "{":
                out.append((toks[i].start, toks[close(toks, j + 2)].end))
    return out


def without_tests(src):
    for a, b in reversed(test_blocks(src, lex(src))):
        src = src[:a] + src[b:]
    return src


KINDS = {"fn", "struct", "enum", "trait", "const", "static", "type"}


def attrs_start(toks, i):
    while i > 0 and toks[i - 1].text == "]":
        j, depth = i - 1, 0
        while j >= 0:
            depth += {"]": 1, "[": -1}.get(toks[j].text, 0)
            if depth == 0:
                break
            j -= 1
        if j < 1 or toks[j - 1].text != "#":
            break
        i = j - 1
    return i


def items(src, file, pub_only=True):
    """Items of one file. Functions give their signature, types their full text."""
    src = without_tests(src)
    toks, out, owners = lex(src), [], []
    for i, t in enumerate(toks):
        while owners and i > owners[-1][0]:
            owners.pop()
        prev = toks[i - 1].text if i else ";"
        if t.text in ("impl", "trait") and (prev in "};{]" or prev in ("unsafe", "pub", ")")):
            j = i
            while j < len(toks) and toks[j].text not in ("{", ";"):
                j += 1
            if j < len(toks) and toks[j].text == "{":
                owners.append((close(toks, j), src[t.start:toks[j].start].strip()))
        if t.text not in KINDS or i + 1 >= len(toks) or toks[i + 1].kind != "id":
            continue
        if t.text == "const" and toks[i + 1].text in ("fn", "unsafe", "async"):
            continue
        s = i
        while s > 0 and toks[s - 1].text in ("const", "async", "unsafe", "extern"):
            s -= 1
        is_pub = s > 0 and toks[s - 1].text == "pub"
        if is_pub:
            s -= 1
        elif s > 3 and toks[s - 1].text == ")":
            k = s - 1
            while k > 0 and toks[k].text != "(":
                k -= 1
            if toks[k - 1].text == "pub":
                is_pub, s = True, k - 1
        owner = owners[-1][1] if owners and t.text != "trait" else ""
        if pub_only and not is_pub and not owner.startswith("trait"):
            continue
        if not is_pub and owner.startswith("impl") and " for " in owner:
            continue
        j = i
        while j < len(toks) and toks[j].text not in ("{", ";", "("):
            if t.text in ("const", "static") and toks[j].text in PAIRS:
                j = close(toks, j)
            j += 1
        if t.text == "fn":
            while j < len(toks) and toks[j].text not in ("{", ";"):
                j = close(toks, j) + 1 if toks[j].text in ("(", "[") else j + 1
            e = toks[min(j, len(toks) - 1)].start
        else:
            while j < len(toks) and toks[j].text != ";":
                if toks[j].text in PAIRS:
                    end = close(toks, j)
                    if toks[j].text == "{" and t.text not in ("const", "static", "type"):
                        j = end
                        break
                    j = end
                j += 1
            e = toks[min(j, len(toks) - 1)].end
        s = attrs_start(toks, s)
        out.append(Item(t.text, toks[i + 1].text, owner, src[toks[s].start:e].strip(), file))
    return out


def serde_shapes(src):
    """{type name: its tokens} for every saved/loaded (serde) struct and enum."""
    out = Counter()
    for it in items(src, "", pub_only=False):
        if it.kind in ("struct", "enum") and re.search(r"\b(Serialize|Deserialize)\b", it.text):
            toks = [x.text for x in lex(it.text) if x.text not in ("pub", ",")]
            out[(it.name, " ".join(toks))] += 1
    return out


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def git_files(*patterns):
    r = subprocess.run(["git", "ls-files", *patterns], cwd=ROOT, capture_output=True,
                       text=True, check=True)
    return [p for p in r.stdout.splitlines() if os.path.isfile(os.path.join(ROOT, p))]


def is_test_path(p):
    parts = p.split("/")
    return "tests" in parts[:-1] or parts[-1] == "tests.rs" or parts[-1].endswith("_tests.rs")


def load_area(name):
    with open(os.path.join(HERE, "areas.json"), encoding="utf-8") as f:
        area = json.load(f)[name]
    area["files"] = [p for p in git_files(*area["files"]) if p.endswith(".rs") and not is_test_path(p)]
    return area


def size(src):
    """(code lines, code tokens, characters) without comments, blanks and tests."""
    toks = lex(without_tests(src))
    body = without_tests(src)
    starts = {body.count("\n", 0, t.start) for t in toks} if len(body) < 200_000 else set()
    return len(starts), len(toks), len(src)
