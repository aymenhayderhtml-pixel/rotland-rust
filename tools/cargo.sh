#!/usr/bin/env bash
# Runs a cargo command through flint (faster Rust builds, MIT, github.com/Ataraxy-Labs/flint; see docs/DECISIONS.md
# 2026-12-08) when it is installed in ~/.flint, else plain cargo. ROTLAND_NO_FLINT=1 forces plain cargo.
#   tools/cargo.sh build --profile play     tools/cargo.sh test     tools/cargo.sh clippy --all-targets
FLINT="${FLINT_BIN:-$HOME/.flint/bin/flint}"
if [ "${ROTLAND_NO_FLINT:-}" != "1" ] && [ -x "$FLINT" ]; then
  exec "$FLINT" "$@"
fi
exec cargo "$@"
