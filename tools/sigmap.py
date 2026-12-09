#!/usr/bin/env python3
"""sigmap: a compact "engine map" of the Rust workspace, one line per public item.

Writes docs/sig/<crate>.sig (one file per crate) and docs/sig/INDEX.md, then prints
a summary (files, items, .sig bytes vs .rs bytes).

  python3 -I tools/sigmap.py [--out docs/sig]

Pure text parsing (regex + brace counting), no rustc needed. Files under a
`tests/` folder, `tests.rs` and `*_tests.rs` are skipped, as is `target/`.

What is printed per public item:
  pub fn full signature                    pub const/static NAME: TYPE
  pub struct Name<T> { field: Type }       pub enum Name<T> { Variant, ... }
  pub trait Name  +  Name::method(sig)     pub mod name
  impl X blocks' pub fns as X::name(sig)
The first line of a `///` doc comment is kept as a trailing `// ...`.

Known limits (text parsing, on purpose): items inside inline `mod x { ... }`
blocks and `pub(crate)` items are not listed; macro-generated items do not exist
in the text, so they are not listed either.
"""

import argparse
import os
import re
import subprocess
import sys
import time

SKIP_DIRS = {"target", ".git", "tests"}
ITEM_RE = re.compile(
    r"^(?:async\s+|unsafe\s+|extern\s+(?:\"[^\"]*\"|[A-Za-z_]\w*)\s+)*"
    r"(?:const\s+)?(fn|struct|enum|trait|const|static|mod)\b"
)


# --------------------------------------------------------------------------- source masking
INTERESTING_RE = re.compile(r"//|/\*|\"|'")
STRING_RE = re.compile(r'"(?:[^"\\]|\\.)*"', re.S)
CHAR_RE = re.compile(r"'(?:\\.|[^'\\])'")


def _raw_hashes(text, quote):
    """Hash count when the quote starts a raw string (r"...", br#"..."#), else None."""
    k, hashes = quote, 0
    while k > 0 and text[k - 1] == "#":
        hashes += 1
        k -= 1
    if k > 0 and text[k - 1] == "r":
        p = k - 1
        if p > 0 and text[p - 1] in "bc":
            p -= 1
        if p == 0 or not (text[p - 1].isalnum() or text[p - 1] == "_"):
            return hashes
    return None


def _blank(s):
    return "".join(ch if ch == "\n" else " " for ch in s)


def mask_source(text):
    """Same text with comments and string/char literal contents blanked (newlines kept).

    Only braces/parens in real code survive, so brace counting cannot be fooled by
    `"{"`, `'}'`, comments or raw strings. Jumps between literal/comment starts, so
    plain code is copied in big slices instead of char by char.
    """
    out = []
    pos, n = 0, len(text)
    while True:
        m = INTERESTING_RE.search(text, pos)
        if not m:
            out.append(text[pos:])
            break
        i = m.start()
        out.append(text[pos:i])
        tok = m.group()
        if tok == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i))
            pos = j
        elif tok == "/*":
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append(_blank(text[i:j]))
            pos = j
        elif tok == '"':
            hashes = _raw_hashes(text, i)
            if hashes is not None:
                term = '"' + "#" * hashes
                j = text.find(term, i + 1)
                end = n if j < 0 else j + len(term)
            else:
                sm = STRING_RE.match(text, i)
                end = sm.end() if sm else n
            out.append(_blank(text[i:end]))
            pos = end
        else:  # '
            cm = CHAR_RE.match(text, i)
            if cm:
                out.append(_blank(cm.group()))
                pos = cm.end()
            else:
                out.append("'")  # a lifetime like 'a, not a char literal
                pos = i + 1
    return "".join(out)


# --------------------------------------------------------------------------- small helpers
def norm(s):
    s = " ".join(s.split())
    s = re.sub(r"\(\s+", "(", s)
    s = re.sub(r"\s+\)", ")", s)
    s = re.sub(r"\s+,", ",", s)
    s = re.sub(r"<\s+", "<", s)
    s = re.sub(r"\s+>", ">", s)
    s = re.sub(r"\[\s+", "[", s)
    s = re.sub(r"\s+\]", "]", s)
    s = re.sub(r"&\s+", "&", s)
    return s


def with_doc(line, doc):
    return f"{line} // {doc}" if doc else line


def doc_before(orig, i):
    """First line of the /// block just above line i (skipping attributes/plain comments)."""
    doc = None
    j = i - 1
    while j >= 0:
        s = orig[j].strip()
        if s.startswith("///"):
            doc = s[3:].strip()
            j -= 1
            continue
        if s.startswith("#[") or s.startswith("//") or s == "":
            j -= 1
            continue
        break
    return doc


def header_end(lines, i, stops="{;"):
    """Join lines from i until a stop char; returns (header, line, char index, char)."""
    parts = []
    for j in range(i, len(lines)):
        line = lines[j]
        idx = -1
        for k, ch in enumerate(line):
            if ch in stops:
                idx = k
                break
        if idx >= 0:
            parts.append(line[:idx])
            return norm(" ".join(parts)), j, idx, line[idx]
        parts.append(line)
    return norm(" ".join(parts)), len(lines) - 1, -1, ""


def matching_body(lines, j, idx):
    """Text between the `{` at lines[j][idx] and its match; returns (body, end line, end col)."""
    depth = 0
    chunks = []
    for li in range(j, len(lines)):
        line = lines[li]
        start = idx + 1 if li == j else 0
        for ci in range(start, len(line)):
            ch = line[ci]
            if ch == "{":
                depth += 1
                chunks.append(ch)
            elif ch == "}":
                if depth == 0:
                    return "".join(chunks), li, ci
                depth -= 1
                chunks.append(ch)
            else:
                chunks.append(ch)
        chunks.append("\n")
    return "".join(chunks), len(lines) - 1, -1


def original_span(orig, j, idx, ej, ec):
    """The original text matching a masked body span (same line structure)."""
    if j == ej:
        return orig[j][idx + 1:ec]
    parts = [orig[j][idx + 1:]]
    parts.extend(orig[j + 1:ej])
    parts.append(orig[ej][:ec])
    return "\n".join(parts)


def split_top(text, sep=","):
    """Split at `sep` outside (), [], {} and <> (ignores the > of ->)."""
    parts, cur, depth = [], [], 0
    for k, ch in enumerate(text):
        if ch in "([{<":
            depth += 1
        elif ch in ")]}>":
            if not (ch == ">" and k > 0 and text[k - 1] == "-"):
                depth = max(0, depth - 1)
        if ch == sep and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return parts


def strip_angle(s):
    depth = 0
    for i, ch in enumerate(s):
        if ch == "<":
            depth += 1
        elif ch == ">":
            if i > 0 and s[i - 1] == "-":
                continue
            depth -= 1
            if depth == 0:
                return s[i + 1:].strip()
    return s


def impl_target(h):
    rest = re.sub(r"^(?:unsafe\s+)?impl\b", "", h).strip()
    if rest.startswith("<"):
        rest = strip_angle(rest)
    rest = re.split(r"\bwhere\b", rest)[0].strip()
    if " for " in rest:
        rest = rest.split(" for ", 1)[1].strip()
    return norm(rest)


# --------------------------------------------------------------------------- item bodies
def struct_fields(body):
    fields = []
    for seg in split_top(body):
        s = seg.strip()
        if not s:
            continue
        s = re.sub(r"^(?:#\[[^\]]*\]\s*)+", "", s)
        s = re.sub(r"^(?:pub(?:\s*\([^)]*\))?\s+)?", "", s)
        if ":" in s:
            name, ty = s.split(":", 1)
            name, ty = name.strip(), norm(ty)
            if name and ty:
                fields.append(f"{name}: {ty}")
        else:
            fields.append(norm(s))
    return fields


def enum_variants(body):
    names = []
    for seg in split_top(body):
        s = seg.strip()
        if not s:
            continue
        s = re.sub(r"^(?:#\[[^\]]*\]\s*)+", "", s)
        m = re.match(r"([A-Za-z_]\w*)", s)
        if m:
            names.append(m.group(1))
    return names


def methods_in_body(masked_body, orig_body, owner, require_pub):
    out = []
    ml = masked_body.splitlines()
    ol = orig_body.splitlines()
    depth = 0
    i = 0
    pat = re.compile(r"^(?:pub\s+)?(?:async\s+|unsafe\s+|const\s+)*fn\b")
    while i < len(ml):
        s = ml[i].strip()
        if depth == 0 and s and not s.startswith("#") and pat.match(s):
            if not require_pub or re.match(r"^pub\s+", s):
                h, _j, _idx, _term = header_end(ml, i, "{;")
                h = re.sub(r"^(?:pub\s+)?(?:const\s+|async\s+|unsafe\s+)*fn\s+", "", h)
                doc = doc_before(ol, i)
                out.append(with_doc(f"{owner}::{h}", doc))
        depth += ml[i].count("{") - ml[i].count("}")
        i += 1
    return out


# --------------------------------------------------------------------------- one file
def parse_file(text):
    masked = mask_source(text).splitlines()
    orig = text.splitlines()
    items = []
    i, n = 0, len(masked)
    while i < n:
        s = masked[i].strip()
        if not s:
            i += 1
            continue
        if s.startswith("pub "):
            m = ITEM_RE.match(s[4:])
            if not m:
                i += 1
                continue
            kind = m.group(1)
            doc = doc_before(orig, i)
            if kind in ("const", "static"):
                h, j, _idx, _term = header_end(masked, i, ";{")
                items.append(with_doc(h.split("=", 1)[0].strip(), doc))
                i = j + 1
                continue
            if kind == "mod":
                h, j, idx, term = header_end(masked, i, ";{")
                mm = re.match(r"pub\s+mod\s+([A-Za-z_]\w*)", h)
                items.append(with_doc(f"pub mod {mm.group(1)}" if mm else h, doc))
                if term == "{":
                    _body, ej, _ec = matching_body(masked, j, idx)
                    i = ej + 1
                else:
                    i = j + 1
                continue
            h, j, idx, term = header_end(masked, i, "{;")
            body = None
            if term == "{":
                body, ej, _ec = matching_body(masked, j, idx)
                next_i = ej + 1
            else:
                next_i = j + 1
            if kind == "fn":
                items.append(with_doc(h, doc))
            elif kind == "struct":
                if body is not None:
                    items.append(with_doc(h + " { " + ", ".join(struct_fields(body)) + " }", doc))
                else:
                    items.append(with_doc(h, doc))
            elif kind == "enum":
                if body is not None:
                    items.append(with_doc(h + " { " + ", ".join(enum_variants(body)) + " }", doc))
                else:
                    items.append(with_doc(h, doc))
            elif kind == "trait":
                tm = re.match(r"pub\s+trait\s+([A-Za-z_]\w*)", h)
                tname = tm.group(1) if tm else "?"
                items.append(with_doc(h, doc))
                if body is not None:
                    items.extend(methods_in_body(body, body, tname, require_pub=False))
            i = next_i
            continue
        if re.match(r"(?:unsafe\s+)?impl\b", s):
            h, j, idx, term = header_end(masked, i, "{")
            if term == "{":
                owner = impl_target(h)
                body, ej, ec = matching_body(masked, j, idx)
                orig_body = original_span(orig, j, idx, ej, ec)
                items.extend(methods_in_body(body, orig_body, owner, require_pub=True))
                i = ej + 1
            else:
                i = j + 1
            continue
        i += 1
    return items


# --------------------------------------------------------------------------- workspace
def repo_root():
    r = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 and r.stdout.strip() else os.getcwd()


def workspace_crates(root):
    try:
        with open(os.path.join(root, "Cargo.toml"), encoding="utf-8") as f:
            text = f.read()
    except OSError:
        return []
    m = re.search(r"\[workspace\](.*?)(?:\n\[|\Z)", text, re.S)
    if not m:
        return []
    names = re.findall(r'"([^"]+)"', m.group(1))
    crates = []
    for member in names:
        d = os.path.join(root, member)
        if os.path.isdir(d):
            crates.append((os.path.basename(member.rstrip("/")), d))
    return sorted(crates)


def skip_file(rel):
    parts = rel.split(os.sep)
    if "target" in parts:
        return True
    if "tests" in parts[:-1]:
        return True
    name = parts[-1]
    stem = name[:-3] if name.endswith(".rs") else name
    return stem == "tests" or stem.endswith("_tests")


def rust_files(crate_dir):
    found = []
    for base, dirs, files in os.walk(crate_dir):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS and not d.startswith("."))
        for name in sorted(files):
            if name.endswith(".rs"):
                rel = os.path.relpath(os.path.join(base, name), crate_dir)
                if not skip_file(rel):
                    found.append(os.path.join(base, name))
    return sorted(found)


def crate_doc(crate_dir):
    for name in ("src/lib.rs", "src/main.rs"):
        path = os.path.join(crate_dir, name)
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                docs = [line.strip()[3:].strip() for line in f if line.strip().startswith("//!")]
        except OSError:
            continue
        for doc in docs:
            if doc and not doc.startswith("#"):
                return doc
        for doc in docs:
            if doc:
                return doc
    return ""


def main():
    ap = argparse.ArgumentParser(description="Write docs/sig/<crate>.sig and INDEX.md")
    ap.add_argument("--out", default="docs/sig", help="output folder (default: docs/sig)")
    args = ap.parse_args()

    root = repo_root()
    os.chdir(root)
    out_dir = args.out if os.path.isabs(args.out) else os.path.join(root, args.out)
    os.makedirs(out_dir, exist_ok=True)

    started = time.time()
    total_files = total_items = sig_bytes = rs_bytes = 0
    index = ["# Engine map index", "",
             "One line per public item, made by `tools/sigmap.sh`; details in `docs/sig/<crate>.sig`.", ""]
    for crate, crate_dir in workspace_crates(root):
        files = rust_files(crate_dir)
        lines = []
        crate_items = 0
        for path in files:
            rel = os.path.relpath(path, root)
            try:
                with open(path, encoding="utf-8", errors="replace") as f:
                    text = f.read()
            except OSError:
                continue
            rs_bytes += len(text.encode("utf-8"))
            items = parse_file(text)
            lines.append(rel)
            lines.extend(items)
            lines.append("")
            crate_items += len(items)
        content = "\n".join(lines).rstrip() + "\n" if lines else ""
        with open(os.path.join(out_dir, f"{crate}.sig"), "w", encoding="utf-8") as f:
            f.write(content)
        sig_bytes += len(content.encode("utf-8"))
        total_files += len(files)
        total_items += crate_items
        doc = crate_doc(crate_dir)
        index.append(f"- {crate}: {doc + ' ' if doc else ''}({len(files)} files, {crate_items} items)")

    with open(os.path.join(out_dir, "INDEX.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(index) + "\n")

    secs = time.time() - started
    share = (100.0 * sig_bytes / rs_bytes) if rs_bytes else 0.0
    print(f"sigmap: {total_files} files, {total_items} items, "
          f"sig {sig_bytes:,} bytes vs rs {rs_bytes:,} bytes ({share:.1f}%), {secs:.2f} s")
    print(f"sigmap: wrote {len(workspace_crates(root))} crate files + INDEX.md to {os.path.relpath(out_dir, root)}/")
    return 0


if __name__ == "__main__":
    sys.exit(main())
