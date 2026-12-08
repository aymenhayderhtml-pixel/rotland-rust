#!/usr/bin/env bash
# Merge a wave of helper branches into main, check it, and clean up.
#
#   tools/merge_wave.sh merge <round> <branch> [<branch> ...]   # merge --no-ff each branch, stop on conflict
#   tools/merge_wave.sh check                                   # test count + clippy count (retries a stale build once)
#   tools/merge_wave.sh clean <branch> [<branch> ...]           # remove their worktrees + delete the branches
#
# Between "merge" and "check", add the shared lines the helpers list in their Worker notes
# (mod lines in lib.rs / main.rs / mod.rs / game/tests/all/main.rs).
# Run from the main checkout. Heavy steps take /tmp/rotland-heavy.lock.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

cmd="${1:-}"; shift || true

worktree_of() {  # print the worktree path that has branch $1 checked out
    git worktree list --porcelain | awk -v b="refs/heads/$1" '/^worktree /{w=$2} $0=="branch "b{print w}'
}

case "$cmd" in
merge)
    round="$1"; shift
    for b in "$@"; do
        if ! git merge --no-ff -q "$b" -m "Merge $round ($b)

Co-Authored-By: Claude <noreply@anthropic.com>"; then
            echo "CONFLICT in $b:"; git status --short | grep -v '^??' | head -20; exit 1
        fi
        echo "merged $b"
    done
    git log --oneline -1
    ;;
check)
    run_tests() { flock /tmp/rotland-heavy.lock tools/cargo.sh test --no-fail-fast 2>&1 | grep -E '^error|FAILED|panicked|test result'; }
    out="$(run_tests)"
    if grep -q '^error' <<<"$out"; then
        echo "build error; touching merged .rs files once (stale build guard) and retrying"
        git diff --name-only HEAD~1 -- '*.rs' 2>/dev/null | xargs -r touch
        out="$(run_tests)"
    fi
    grep -E '^error|FAILED|panicked' <<<"$out" | head -10
    echo "tests passed: $(awk '/test result/{s+=$4} END{print s+0}' <<<"$out")"
    echo "clippy warnings+errors: $(flock /tmp/rotland-heavy.lock tools/cargo.sh clippy --all-targets 2>&1 | grep -cE '^(warning|error)')"
    ;;
clean)
    for b in "$@"; do
        w="$(worktree_of "$b")"
        [ -n "$w" ] && git worktree remove -f -f "$w"
        git branch -D -q "$b" && echo "removed $b"
    done
    git worktree list
    ;;
*)
    sed -n '2,10p' "$0"; exit 2
    ;;
esac
