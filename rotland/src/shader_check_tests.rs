//! R70-03: every `.wgsl` file in the repo must parse and validate with naga 30, the same
//! front end and validator that wgpu 30 runs when it creates a shader module.
//! Pure checks: no GPU device is created.

use std::path::{Path, PathBuf};

// new: DECISIONS 2026-12-05 (the five shaders listed in docs/LOCKED_AFTER_R61.md / R70-common)
const KNOWN_FILES: [&str; 6] = [
    "engine/src/render/lit.wgsl",
    "engine/src/render/sky.wgsl",
    "engine/src/render/water.wgsl",
    "engine/src/render/weather.wgsl",
    "engine/src/render/post.wgsl",
    "rotland/src/boat_lid.wgsl",
];

/// Folders the walk never enters (build output, saved assets, golden files, the old Neon folder).
const SKIPPED_DIRS: [&str; 4] = ["target", "assets", "golden", "neon"];

/// naga_oil syntax, forbidden by docs/LOCKED_AFTER_R61.md.
const FORBIDDEN_PREFIXES: [&str; 3] = ["#import", "#define", "#ifdef"];

/// Every `.wgsl` file under the repo root, sorted, as absolute paths.
fn wgsl_files() -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(&paths::repo_root(), &mut out);
    out.sort();
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name.starts_with('.') || SKIPPED_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(&path, out);
        } else if name.ends_with(".wgsl") {
            out.push(path);
        }
    }
}

/// Parses and validates one WGSL source the way wgpu 30 does. Returns the error text on failure.
fn check_source(src: &str) -> Result<(), String> {
    if let Some(line) = src.lines().find(|l| {
        let t = l.trim_start();
        FORBIDDEN_PREFIXES.iter().any(|p| t.starts_with(p))
    }) {
        return Err(format!("naga_oil directive not allowed: {}", line.trim()));
    }
    let options = naga::front::wgsl::Options::new();
    let mut frontend = naga::front::wgsl::Frontend::new_with_options(options);
    let module = frontend
        .parse(src)
        .map_err(|e| e.emit_to_string(src))?;
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::default(),
    )
    .validate(&module)
    .map_err(|e| e.emit_to_string(src))?;
    Ok(())
}

#[test]
fn shader_check_all_repo_wgsl_files_validate() {
    let files = wgsl_files();
    assert!(
        files.len() >= KNOWN_FILES.len(),
        "found only {} .wgsl files, expected at least {}",
        files.len(),
        KNOWN_FILES.len()
    );
    let mut failures = Vec::new();
    for file in &files {
        let src = match std::fs::read_to_string(file) {
            Ok(s) => s,
            Err(e) => {
                failures.push(format!("{}: cannot read: {e}", file.display()));
                continue;
            }
        };
        if let Err(msg) = check_source(&src) {
            failures.push(format!("{}:\n{msg}", file.display()));
        }
    }
    assert!(
        failures.is_empty(),
        "{} shader(s) failed naga validation:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

#[test]
fn shader_check_known_files_are_listed() {
    let root = paths::repo_root();
    let files = wgsl_files();
    for known in KNOWN_FILES {
        let expected = root.join(known);
        assert!(
            files.contains(&expected),
            "{} not found by the walk",
            expected.display()
        );
    }
}

#[test]
fn shader_check_accepts_a_small_valid_shader() {
    let src = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }";
    assert_eq!(check_source(src), Ok(()));
}

#[test]
fn shader_check_rejects_broken_shader() {
    // syntax error
    assert!(check_source("fn main( {").is_err());
    // type error at module scope (float literal into i32)
    assert!(check_source("var<private> x: i32 = 1.0;").is_err());
    // naga_oil import line
    assert!(check_source("#import foo\n@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(0.0); }").is_err());
}
