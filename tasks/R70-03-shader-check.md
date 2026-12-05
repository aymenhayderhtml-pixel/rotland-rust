# R70-03: WGSL shader check (naga, same rules as wgpu 30)

Wave 1. Read first: `tasks/R70-common.md` (Verified facts: Shaders; Shared names 03), `engine/src/render/lit.rs:145-160` (how a shader is created), `wgpu-core-30.0.2/src/device/resource.rs:2370-2460` in `~/.cargo/registry/src/*/` (parse with `naga::front::wgsl::Frontend`, validate with `ValidationFlags::all()`), `~/.cargo/registry/src/*/naga-30.0.2/Cargo.toml` (feature names: the WGSL input feature), `rotland/Cargo.toml` (dev-dependencies).

Test: shader_check_

Files: rotland/src/shader_check_tests.rs (NEW), tasks/R70-03-shader-check.md

Lead-only lines (write them in Worker notes; add them only to run the gate, then revert, and revert `Cargo.lock`): `rotland/Cargo.toml` `[dev-dependencies]`: `naga = { version = "=30.0.2", features = ["<the WGSL input feature>"] }` (the exact version pins to the one wgpu 30 uses). `rotland/src/main.rs`: `#[cfg(test)] mod shader_check_tests;`.

## Goal
One test that parses and validates every `.wgsl` file in the repo with naga, the same way wgpu 30 does, and a second test that proves a broken shader fails.

## Do
1. `rotland/src/shader_check_tests.rs` (NEW, `#[cfg(test)]`, under 200 lines):
   - `fn wgsl_files() -> Vec<PathBuf>`: walk `paths::repo_root()` recursively, skipping folders named `target`, `.git`, `assets`, `golden`, `neon`, and any name starting with `.`. Collect files ending `.wgsl`. Sort. (Use `paths::repo_root()`, never `env!("CARGO_MANIFEST_DIR")`.)
   - `fn check_source(src: &str) -> Result<(), String>`: `naga::front::wgsl::Frontend::new()` (or with options as wgpu does), `parse(src)`, then `naga::valid::Validator::new(ValidationFlags::all(), Capabilities::default())`, `validate(&module)`. Errors are formatted to one `String` (use `ShaderError` / `Display`; do not panic inside the checker). Also reject any line starting with `#import`, `#define` or `#ifdef` (naga_oil syntax, forbidden by `docs/LOCKED_AFTER_R61.md`).
   - Test `shader_check_all_repo_wgsl_files_validate`: every file from `wgsl_files()` passes `check_source`. Also assert the file count is at least 5 (the known files: `engine/src/render/{lit,sky,water,weather}.wgsl`, `rotland/src/boat_lid.wgsl`), so the walk cannot silently find nothing. Failure message lists every bad file with its error.
   - Test `shader_check_known_files_are_listed`: the five known paths appear in `wgsl_files()` (relative to repo root).
   - Test `shader_check_accepts_a_small_valid_shader`: a tiny vertex+fragment WGSL string (`@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }`) passes.
   - Test `shader_check_rejects_broken_shader`: three broken strings all return `Err`: a syntax error (`fn main( {`), a type mismatch (`var x: i32 = 1.0;` at module scope, or an equivalent that naga rejects; check with the real naga and keep the one that fails), and an `#import` line.
   - Test `shader_check_rejects_unknown_entry_type`? Only if it is a real failure in naga 30; otherwise skip (say so in Worker notes).
2. Templating: all five shaders are used as whole files (`include_str!`), so there is no concatenation to mirror. If you find any `ShaderSource` built from `format!` or `concat!` or `replace(`, handle it the same way (check the final text) and say so in Worker notes.
3. The engine shader files are NOT edited. If a real file fails validation, STOP and write the error under Worker notes (do not change the shader; the owner decides with the lead).

## Do not
- Do not edit any `.wgsl` file, any engine or render code, or `Cargo.toml` (lead lines only).
- Do not create the GPU device or run the game.
- No numbers in Rust except the count `5` (give it the tag `// new: DECISIONS 2026-12-05 (the five shaders listed in docs/LOCKED_AFTER_R61.md / R70-common)`).

## Worker notes
- (fill: naga feature name used, lead lines exact, `Cargo.lock` reverted?, the shaders checked, any failure)

## Gate report
