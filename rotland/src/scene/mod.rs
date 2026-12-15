//! Scene runs (R71): `rotland --scene=data/scenes/<name>.json --save-dir=<scratch> --out=<folder>`.
//!
//! The scene file is turned into the normal engine options before the game starts, so a scene run is
//! an ordinary muted run. Also here: the picture check (`--golden-check`) and the benchmark summary
//! (`--bench-summary`). Both exit without opening a window.

pub mod bench;
pub mod bot;
pub mod file;
pub mod golden;
pub mod picture;
pub mod setup;
pub mod steps;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::OnceLock;

use file::SceneFile;
use setup::SceneSetup;

/// The setup of the scene this process runs (R72). Set once by `main`; empty for ordinary runs.
static ACTIVE: OnceLock<SceneSetup> = OnceLock::new();

/// Makes `setup` the active scene setup. Only the first call counts.
pub fn set_active(setup: SceneSetup) {
    let _ = ACTIVE.set(setup);
}

/// The active scene's setup, or the empty setup when this is not a scene run.
/// The scene's fixed camera pose, if the scene file has one (R73).
pub fn active_camera() -> Option<setup::CameraPose> {
    ACTIVE.get().and_then(|s| s.camera.clone())
}

pub fn active() -> SceneSetup {
    ACTIVE.get().cloned().unwrap_or_default()
}

/// Folders a scene run must never write into (the owner's real saves).
const REAL_SAVE_MARKERS: [&str; 2] = [".local/share/rotland-rust", ".local/share/godot"];

/// Finds the value of `--key=value` in the raw arguments.
pub(crate) fn value_of<'a>(raw: &'a [String], key: &str) -> Option<&'a str> {
    let prefix = format!("{key}=");
    raw.iter().find_map(|a| a.strip_prefix(prefix.as_str()))
}

/// Resolves a scene path: as given, or relative to the repo root.
fn scene_path(given: &str) -> PathBuf {
    let direct = PathBuf::from(given);
    if direct.exists() { direct } else { paths::repo_path(given) }
}

/// Turns `--scene=<file>.json` into engine options. Other arguments pass through unchanged.
/// A scene run needs `--save-dir=<scratch folder>` and `--out=<folder>`.
#[cfg(test)]
pub fn prepare_args(raw: &[String]) -> Result<Vec<String>, String> {
    prepare(raw).map(|(args, _)| args)
}

/// Like `prepare_args`, and also returns the scene's `setup` (empty when there is no scene file).
pub fn prepare(raw: &[String]) -> Result<(Vec<String>, SceneSetup), String> {
    let Some(given) = value_of(raw, "--scene").filter(|v| v.ends_with(".json")) else {
        return Ok((raw.to_vec(), SceneSetup::default()));
    };
    let save_dir = value_of(raw, "--save-dir").ok_or("a scene run needs --save-dir=<scratch folder>")?;
    if REAL_SAVE_MARKERS.iter().any(|m| save_dir.contains(m)) {
        return Err(format!("--save-dir={save_dir} is a real save folder; use a scratch folder"));
    }
    let out = value_of(raw, "--out").ok_or("a scene run needs --out=<folder>")?;
    let path = scene_path(given);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let scene = SceneFile::parse(&text)?;
    std::fs::create_dir_all(out).map_err(|e| format!("cannot create {out}: {e}"))?;
    bot::arm(&scene.steps, &scene.id, out);

    let no_picture = raw.iter().any(|a| a == "--no-picture");
    let own_length = raw.iter().any(|a| a.starts_with("--frames=") || a.starts_with("--seconds="));
    if scene.frames.is_none() && !own_length {
        return Err(format!("scene {} has no frames: give --seconds=<n> (benchmarks)", scene.id));
    }
    let mut args: Vec<String> = raw
        .iter()
        .filter(|a| !a.starts_with("--scene=") && !a.starts_with("--out=") && a.as_str() != "--no-picture")
        .cloned()
        .collect();
    // A caller's option (for example --size or --frames) always beats the scene file's
    // (--scene is left out: the forest scene's own --scene=forest is a game flag, not the scene file)
    let given: Vec<&str> = raw
        .iter()
        .filter(|a| !a.starts_with("--scene="))
        .map(|a| a.split('=').next().unwrap_or(""))
        .collect();
    args.extend(
        scene
            .engine_args(out, !no_picture, !own_length)
            .into_iter()
            .filter(|a| !given.contains(&a.split('=').next().unwrap_or(""))),
    );
    Ok((args, scene.setup))
}

/// Runs a checking mode and returns its exit code, or `None` when this is an ordinary game run.
pub fn cli_mode(raw: &[String]) -> Option<i32> {
    if raw.iter().any(|a| a == "--golden-check") {
        return Some(golden::run_cli(raw));
    }
    if value_of(raw, "--bench-summary").is_some() {
        return Some(bench::run_cli(raw));
    }
    None
}
