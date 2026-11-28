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
[ "$ROOT" = "$MAIN" ] && exit 0
[ -d "$DST" ] && exit 0
[ -d "$SRC" ] || { mkdir -p "$DST"; exit 0; }

# Our crates (file/dir names start with these, then '-' or '.').
OURS='^(lib)?(engine|rotland|rotland_ui|pack|baker|world|physics|game|game_core|game_zombie|game_camp|game_player|game_world|humanoid|paths|save|audio)[-.]'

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
