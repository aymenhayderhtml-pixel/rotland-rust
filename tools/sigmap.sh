#!/usr/bin/env bash
# Make the engine map: docs/sig/<crate>.sig + docs/sig/INDEX.md (see tools/sigmap.py).
# usage: tools/sigmap.sh [--out <folder>]
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"
exec python3 -I tools/sigmap.py "$@"
