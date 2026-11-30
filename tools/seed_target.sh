#!/usr/bin/env bash
# Give a helper worktree its OWN target/ that starts with the main checkout's already-built
# third-party crates, as hard links (instant, no extra disk). Our own crates are left out, so
# they build fresh in this worktree and never mix with another checkout's (the old shared
# target dir needed a full wipe before every build because of that mix-up).
#
#   tools/seed_target.sh            # run inside a worktree; does nothing in the main checkout
#                                   # or when target/ already exists
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
MAIN="$(git -C "$ROOT" worktree list --porcelain | awk '/^worktree /{print $2; exit}')"
SRC="$MAIN/target"
DST="$ROOT/target"
if [ "${1:-}" != "--print-pattern" ]; then
  [ "$ROOT" = "$MAIN" ] && exit 0
  [ -d "$DST" ] && exit 0
  [ -d "$SRC" ] || { mkdir -p "$DST"; exit 0; }
fi

# Everything built from OUR source must stay out: the workspace crates AND every test/example/bench
# program (e.g. game/tests/all/main.rs builds "all-<hash>"). A linked one is ONE file shared by all
# checkouts, so each build overwrites the others' test program (R50: helpers ran each other's tests).
# The names are read from the repo, so a new crate or test file is left out automatically.
our_names() {
  local toml dir
  for toml in "$MAIN"/*/Cargo.toml "$ROOT"/*/Cargo.toml; do
    [ -f "$toml" ] || continue
    sed -n -E 's/^name[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "$toml"
    dir="$(dirname "$toml")"
    find "$dir"/{tests,examples,benches} -mindepth 1 -maxdepth 1 -name '*.rs' -printf '%f\n' 2>/dev/null | sed 's/\.rs$//' || true
    find "$dir"/{tests,examples,benches} -mindepth 2 -maxdepth 2 -name main.rs -printf '%h\n' 2>/dev/null | sed 's#.*/##' || true
  done
}
# Cargo uses both "-" and "_" spellings of a name.
NAMES="$(our_names | sed 'p;s/-/_/g' | sort -u | paste -sd'|')"
OURS="^(lib)?(${NAMES})[-.]"
if [ "${1:-}" = "--print-pattern" ]; then echo "$OURS"; exit 0; fi

for prof in debug release play; do
  [ -d "$SRC/$prof" ] || continue
  for sub in deps .fingerprint build; do
    [ -d "$SRC/$prof/$sub" ] || continue
    mkdir -p "$DST/$prof/$sub"
    find "$SRC/$prof/$sub" -mindepth 1 -maxdepth 1 -printf '%f\n' | grep -Ev "$OURS" |
      while read -r name; do cp -al "$SRC/$prof/$sub/$name" "$DST/$prof/$sub/" 2>/dev/null || true; done
  done
done
echo "seeded $DST from $SRC (third-party crates, hard links)"
