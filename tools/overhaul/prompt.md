# Rotland code overhaul: {title}

You are a senior Rust engineer. **Rotland** is a solo, offline, 3D open-world zombie
survival game with its own wgpu engine (Rust 2024, cargo workspace, glam 0.34, egui 0.37).
It runs on a laptop with slow integrated graphics.

Redesign the feature below. You get all of its code at once, so look at it as a whole:
do not just tidy one file at a time.

## Goal 1: make it as small and simple as you can
- Find the same idea written several times (screens, rows, buttons, buy/sell checks,
  price rules, config loading, error texts) and build one shared part for it.
- Delete unused code, pass-through wrappers, needless layers, copies of state and types
  that only carry data from one place to another.
- Use plain data tables, iterators and `match` where they remove repeated code.
- Move settings to the data files only when this makes code + data smaller in total.
- Smaller means **fewer ideas and less code to read**. Never squeeze code: use normal
  `rustfmt` style, clear names, no clever one-liners, and no macros just to save lines.
- There is no target number. Stop when a cut would remove behaviour or make the code
  harder to understand. Never remove a feature to make the code smaller.

## Goal 2: make it better
- **Structure:** game rules stay in `game_camp` (no drawing), screens in `rotland_ui`
  (no rules), and `rotland` only connects them. Each rule lives in exactly one place.
  Each file has one topic and about 300 lines at most. Do not add crates or dependencies.
- **Clear:** good names and short functions, with early returns instead of deep nesting.
  Keep useful comments that explain *why*, and remove ones that repeat the code.
- **Safe:** use types that make wrong states impossible where that makes the code simpler.
  Do not add new panics.
- **Fast:** avoid needless clones, allocations, file reads and repeated searches,
  above all in code that runs every frame.

## The game must work exactly the same
- Same rules, prices, limits, rounding, random number order, order of checks, keys,
  messages, on-screen text, layout, colours and sounds.
- Same numbers. Keep every source comment (`// godot:`, `// data:`, `// new:`, `// moved:`)
  next to its number when you move it.
- Same saves: do not change any struct or enum that uses `Serialize` or `Deserialize`
  (its name, fields, field types, order or serde attributes). You may move it to
  another file if its old path still works.
- Data files: keep every existing key and value. You may only add keys.
- Every name under "Names used by other code" must keep its path, signature, public
  fields, enum variants and needed trait implementations. Everything else in this
  feature is yours to change.
- Tests are locked. Do not write, change or delete tests, and keep every `#[cfg(test)]` line.
- Use only code and APIs shown here, plus the standard library and crates that the same
  crate already uses. Do not guess. If you need something you cannot see, keep the
  current code for that part and say so in NOTES.
- Do not add `unsafe`, `#[allow(...)]`, file writes, network code, `todo!`, placeholders
  or "rest unchanged" comments. The code must pass
  `cargo clippy --all-targets -- -D warnings`.

**Bugs and gameplay ideas:** do not change these in the code. If you find a bug, or a way
to make this feature better for the player, put it under IMPROVEMENTS with the file, the
problem and your exact fix. We do those afterwards, one at a time, with tests.

## How to answer
Before you write, work out the new design and check every caller against it. Then answer
in parts. **Each part has at most about 2,500 lines of code**, and only whole files. Use as
few parts as you can. After each part, stop and wait until I say `next`.

Start part 1 with a short plan (15 lines at most). Then, for each file you change or add,
write the **complete** file, never a diff or a piece of it:

=== FILE: <path> ===
```rust
<complete file>
```
=== END ===

Use ```json for data files. The code fences are required.
For a file you remove, write `=== DELETE: <path> ===`.
For a file you do not change, write `=== KEEP: <path> ===` and do not print it.
Each file under "Files to redesign" must appear **exactly once in all parts together**, as
FILE, DELETE or KEEP. Data files only need a FILE block if you change them.
You may add new `.rs` files only under:
{new_under}

End every part with this exact line (k = this part, n = total parts):

=== PART k OF n DONE ===

Put these two blocks in the last part, just before its final line:

=== NOTES ===
```text
<what is simpler now, what you could not see, and what could be risky>
```
=== END ===

=== IMPROVEMENTS ===
```text
<numbered list: BUG or IDEA, the file, the problem, the exact fix>
```
=== END ===
