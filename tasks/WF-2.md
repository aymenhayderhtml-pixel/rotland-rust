# WF-2: token-saving tools part 2 (bash/python only)

Files: tools/ai_errors.py, tools/gate.sh, tools/lead_packet.sh, tools/shrink_shot.py, tools/README_TOOLS.md

1. `tools/ai_errors.py`: reads cargo `--message-format=json` lines on stdin (or runs a given cargo command) and prints
   only real errors (then warnings if no errors): max 5, one line each `file:line:col [CODE] message | source line`,
   skipping duplicate follow-on errors in the same file after the first 3. Prints `OK: 0 errors` when clean.
   Make `tools/gate.sh --wave` use it so clippy/compile failures show this short list instead of raw output
   (keep test failure output short too: only failing test names + first 3 lines of each panic message, max 40 lines).
2. `tools/lead_packet.sh`: one compact review packet (< 120 lines) for the lead after a wave: `git diff --stat | tail`,
   changed files per crate count, `tools/sigmap.sh` then `git diff -U0 docs/sig/ | head -60`, added lines with
   `unwrap(`/`expect(`/`panic!`/`todo!`/`unsafe` (max 20), all `data/*.json` parse check, and the last lines of the
   latest gate report if any. No cargo build in it.
   Plus two cheat detectors: (a) TEST-TAMPER: print every REMOVED line (`git diff -U0`, lines starting `-`) inside test
   files (`*_tests.rs`, `tests/`, `game/tests/all/`) or that contain `#[test]`/`assert`, max 30; (b) SCOPE: if a wave
   file is given (`tools/lead_packet.sh tasks/V10-W1.md`), collect every path listed on `Files:` lines of its job
   sections and print changed files (`git diff --name-only` + untracked) that are not in any job's list.
3. `tools/shrink_shot.py in.png out.png [maxw]`: downscale a screenshot to max width (default 960) with Pillow, keep
   PNG/JPEG by extension; also `--sheet a.png b.png ... -o sheet.png` to put up to 6 shrunk shots in a grid.
Document all three in tools/README_TOOLS.md (short). Test each by running it (for ai_errors use a saved sample from
`tools/cargo.sh check --message-format=json` on a tiny scratch crate in your scratch dir, or feed a handmade JSON line).
Don't touch Rust source. Never pkill -f, never git add/commit. Foreground commands only.
Reply with the 4-line report from AGENTS.md.

#### Notes
STATUS: DONE
FILES: tools/ai_errors.py, tools/gate.sh, tools/lead_packet.sh, tools/shrink_shot.py, tools/README_TOOLS.md
TRY: tests only
NOTES: - tested by running each tool: ai_errors on handmade cargo JSON (dedupe, 3-per-file cap, warnings fallback), lead_packet on tasks/V10-W1.md (70 lines), shrink_shot on generated PNG/JPEG shots and a 6-shot sheet; no cargo or gate run (wave job, shared checkout)
- tools/gate.sh now always prints the short list (not only with --wave); the scope detector ignores docs/sig and the packet's own wave file

