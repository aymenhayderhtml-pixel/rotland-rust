# R96: Polish and long-file splits (shared rules)

Plan: `docs/PLAN_2.0.md` (R96 row). Round: `tasks/R96-round.md`. Rules: `AGENTS.md`, `tasks/LEAD.md`.
Gate: `tools/gate.sh --task tasks/<your task>.md` (full) and `--quick` (clippy only, this round has no `Test:` line).
There are NO new tests and NO new behaviour in R96. Every existing test must still pass.

## What R96 is
A pure move. Big files are cut into smaller modules. Nothing else changes: same logic, same names, same numbers, same data files, same output.

## Rules every helper follows
1. **Pure move.** Copy code exactly. Only changes allowed: `mod` lines, `use` lines, `pub(super)` / `pub(crate)` on items that the hub or a sibling now needs, and `super::` paths. No renames, no reformatting of logic, no new numbers, no new constants, no changed comments except to fix a path.
2. **Hub keeps the old path.** The original file (for example `engine/src/render/water.rs`) stays as the hub. It declares the new children with `mod x;` and keeps the public surface with `pub use x::{...};`. Callers outside the file must compile without any edit. Children go in a folder with the hub's name (`engine/src/render/water/`). This means NO parent `mod.rs` needs an edit.
3. **Files stay under 300 lines where practical, 400 at most.** One topic per child. Name children by topic, never `part2.rs` or `misc.rs`.
4. **Inline tests** (`#[cfg(test)] mod tests { ... }` inside the file) move with the code they test, into the child that holds that code. Tests in separate `*_tests.rs` files are not touched.
5. **Include paths change when a file moves into a folder.** `include_str!` and `include_bytes!` are relative to the file. Fix them (one more `../`) so they point at the same file. Same for `#[path = ...]`.
6. **Privacy.** A private item moved into a child needs `pub(super)` (or `pub(crate)` if the sibling is in another module) to be used by the hub. Do not widen anything to `pub` unless it was already `pub`.
7. **Single big functions.** If one function is longer than ~300 lines, cut its body into phase functions in a child file. Pass the locals as parameters or a small struct, do not change the order of calls or the order of reads and writes. If the borrow checker forces a real logic change, STOP and write the problem under `## Worker notes`. Do not change behaviour to make it compile.
8. **Scope.** Edit ONLY the files in your task's `Files:` line. The `Files:` line lists your hub files and your child folder. Shared files are lead-owned and you must NOT edit them: `engine/src/lib.rs`, `humanoid/src/lib.rs`, `physics/src/lib.rs`, `game_zombie/src/lib.rs`, `world/src/lib.rs`, `world/src/metro/mod.rs`, `engine/src/render/mod.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/test_flags/mod.rs`, `rotland/src/main.rs`, `rotland/src/streaming.rs`, any `Cargo.toml`, `game/tests/all/main.rs`, `AGENTS.md`, `CLAUDE.md`, `docs/`, `data/`. If a shared file must change, write the exact line under `## Worker notes`. Do not edit it.
9. **Lines to keep.** Do not touch `data/*.json`. Do not touch `tests/` folders or `*_tests.rs` or `tests.rs`.
10. **Run the gate.** While fixing, run `tools/gate.sh --task tasks/<your task>.md --quick` (clippy). Before committing, run the full `tools/gate.sh --task tasks/<your task>.md` until the last line is `GATE: PASS`. The full gate runs the whole test suite, so every existing test runs. Never run cargo or the game directly. Never set `CARGO_TARGET_DIR`.
11. **Start check.** `git log --oneline -1` must show `96f45f53` or later. If not: `git merge --ff-only main` on your own branch.
12. **Commit once** on your own branch in your own worktree, with `git add <your files>` (never `git add -A`). Commit message: `R96-<id>: <short>`. Never push. Never touch `main`. Never run `git commit` in the shared main checkout.
13. **Worker notes.** Fill `## Worker notes` in your task file: the list of new files, any shared line you needed (exact text), any item you could not move cleanly, and the line count of each new file (`wc -l`).
14. **Ask, do not guess.** If something is unclear, write the question under `## Worker notes`.
15. **Verify the move.** Before committing, compare the set of items: every `fn`, `struct`, `enum`, `impl`, `const` and `static` of the old file must exist exactly once in the hub or its children (`grep -rn` on the folder). Write the check result in Worker notes.

## Helper checklist (short)
- Read the code you move with `sed -n` ranges. Do not rewrite code.
- Keep public paths: any `pub` item of the old file is still reachable at the same path.
- Old file line count goes down; each child is under 400 lines (aim for 300).
- Gate: `--quick`, then full gate `GATE: PASS`, then one commit.

## Notes for the lead
- No file in this round changes the look or the logic, so no picture check and no FPS scene is needed for the merge. The owner's FPS check is `tools/owner_fps.sh` (job of the owner).
- `docs/CODEMAP.md` does not need edits in R96 (the lead may update the line counts later).
