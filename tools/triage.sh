#!/usr/bin/env bash
# One line per bug snapshot: `<folder> | <note> | <summary.txt>` (v3.1 T1).
# Usage: tools/triage.sh [snapshots_dir] [--since <folder>]
#   snapshots_dir  default ~/.local/share/rotland-rust/snapshots
#   --since        show only folders whose name sorts after <folder> (names sort by time)
set -u

base="$HOME/.local/share/rotland-rust/snapshots"
since=""
while [ $# -gt 0 ]; do
    case "$1" in
        --since) since="$(basename "${2:-}")"; shift 2 ;;
        --since=*) since="$(basename "${1#--since=}")"; shift ;;
        -h|--help) sed -n '2,5p' "$0"; exit 0 ;;
        *) base="$1"; shift ;;
    esac
done

if [ ! -d "$base" ]; then
    echo "no snapshots folder: $base"
    exit 0
fi

count=0
for dir in "$base"/*/; do
    [ -d "$dir" ] || continue
    dir="${dir%/}"
    name="$(basename "$dir")"
    if [ -n "$since" ] && [ ! "$name" \> "$since" ]; then
        continue
    fi
    note="-"
    if [ -s "$dir/note.txt" ]; then
        note="$(tr '\n' ' ' < "$dir/note.txt" | sed 's/[[:space:]]*$//')"
        [ -n "$note" ] || note="-"
    fi
    summary="-"
    if [ -s "$dir/summary.txt" ]; then
        summary="$(tr '\n' ' ' < "$dir/summary.txt" | sed 's/[[:space:]]*$//')"
    fi
    echo "$dir | $note | $summary"
    count=$((count + 1))
done

echo "$count snapshot(s)"
