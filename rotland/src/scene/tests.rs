//! Tests for scene runs: argument expansion and the scene files in `data/scenes/`.
use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn ordinary_runs_pass_through_unchanged() {
    let raw = args(&["--scene=forest", "--hour=12", "--shot=/tmp/x.png"]);
    assert_eq!(prepare_args(&raw).expect("no scene file"), raw);
}

#[test]
fn a_scene_run_needs_a_scratch_save_folder_and_an_out_folder() {
    let out = std::env::temp_dir().join("rotland-scene-test-out");
    let out = out.display().to_string();
    let no_save = args(&["--scene=data/scenes/camp.json", &format!("--out={out}")]);
    assert!(prepare_args(&no_save).unwrap_err().contains("--save-dir"));
    let no_out = args(&["--scene=data/scenes/camp.json", "--save-dir=/tmp/r71-test-saves"]);
    assert!(prepare_args(&no_out).unwrap_err().contains("--out"));
}

#[test]
fn the_real_save_folders_are_refused() {
    let raw = args(&["--scene=data/scenes/camp.json", "--save-dir=/home/u/.local/share/rotland-rust", "--out=/tmp/o"]);
    assert!(prepare_args(&raw).unwrap_err().contains("real save folder"));
}

#[test]
fn a_scene_run_becomes_engine_options_and_keeps_the_caller_options() {
    let out = std::env::temp_dir().join("rotland-scene-test-out2");
    let out = out.display().to_string();
    let raw = args(&["--scene=data/scenes/forest.json", "--save-dir=/tmp/r71-test-saves", &format!("--out={out}"), "--size=640x360", "--no-picture"]);
    let (all, setup) = super::prepare(&raw).expect("valid scene run");
    assert_eq!(setup.game_mode.as_deref(), Some("forest"), "the forest scene sets the game mode");
    assert!(!all.iter().any(|a| a.starts_with("--scene=data") || a.starts_with("--out=") || a == "--no-picture"));
    assert!(all.contains(&"--save-dir=/tmp/r71-test-saves".to_string()));
    assert!(all.contains(&"--size=640x360".to_string()), "the caller's size wins");
    assert!(!all.iter().any(|a| a.starts_with("--shot")), "no picture with --no-picture");
    assert!(all.iter().any(|a| a.starts_with("--frames=")), "the scene's frames are used");
}

#[test]
fn caller_seconds_replace_the_scene_frames() {
    let raw = args(&["--scene=data/scenes/camp.json", "--save-dir=/tmp/r71-test-saves", "--out=/tmp/o", "--seconds=30", "--no-picture"]);
    let all = prepare_args(&raw).expect("valid");
    assert!(!all.iter().any(|a| a.starts_with("--frames=")));
    assert!(all.contains(&"--seconds=30".to_string()));
}

/// Every file in `data/scenes/` parses, its name is its id, and the ids are unique.
#[test]
fn every_scene_file_in_data_parses() {
    let dir = paths::repo_path("data/scenes");
    let mut ids = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("data/scenes exists") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("readable");
        let scene = file::SceneFile::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        assert_eq!(scene.id, stem, "file name must match the id");
        ids.push(scene.id);
    }
    assert!(ids.len() >= 24, "expected the golden and benchmark scenes, found {}", ids.len());
    ids.sort();
    let before = ids.len();
    ids.dedup();
    assert_eq!(before, ids.len(), "scene ids must be unique");
}

#[test]
fn the_golden_pictures_are_the_five_spots() {
    let cfg = golden::load_config().expect("config parses");
    for name in &cfg.pictures {
        let path = paths::repo_path(&format!("data/scenes/{}.json", name));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing scene {}", path.display()));
        let scene = file::SceneFile::parse(&text).expect("valid");
        assert_eq!(scene.picture.as_deref(), Some(format!("{name}.png").as_str()));
    }
}

#[test]
fn a_callers_option_beats_the_scene_file() {
    let raw = args(&["--scene=data/scenes/forest.json", "--save-dir=/tmp/r71-test-saves", "--out=/tmp/o", "--shot-frame=5", "--frames=9"]);
    let all = prepare_args(&raw).expect("valid");
    assert_eq!(all.iter().filter(|a| a.starts_with("--shot-frame=")).count(), 1);
    assert!(all.contains(&"--shot-frame=5".to_string()));
    let (_, setup) = super::prepare(&raw).expect("valid");
    assert_eq!(setup.game_mode.as_deref(), Some("forest"), "the game mode comes from the setup");
    assert!(!all.iter().any(|a| a.starts_with("--scene=forest")), "no game flag string for the mode");
    assert_eq!(all.iter().filter(|a| a.starts_with("--frames=")).count(), 1);
}

#[test]
fn every_scene_file_in_data_is_valid() {
    let dir = paths::repo_path("data/scenes");
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).expect("data/scenes") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read scene");
        if let Err(e) = super::file::SceneFile::parse(&text) {
            panic!("{}: {e}", path.display());
        }
        count += 1;
    }
    assert!(count >= 30, "expected the scene files, found {count}");
}
