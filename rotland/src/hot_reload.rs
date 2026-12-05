//! Hot reload on one key (R73, F6): re-checks every `data/*.json` file and rebuilds the post
//! shader from disk. A broken file is logged and the last good copy is kept; nothing crashes.
//! Numbers that the game reads once at start still need a new game or scene (see the round notes).

use std::collections::BTreeMap;
use std::path::Path;

/// The last good text of each data file, by file name.
#[derive(Default, Debug, Clone)]
pub struct DataStore {
    good: BTreeMap<String, serde_json::Value>,
}

/// What one pass over the data folder found.
#[derive(Debug, Default, PartialEq)]
pub struct DataReport {
    /// Files that parsed (now the current copy).
    pub ok: Vec<String>,
    /// Files that did not parse, with the reason; the old copy stays.
    pub broken: Vec<(String, String)>,
}

impl DataStore {
    /// Offers new text for one file. Good text replaces the old copy; bad text leaves it alone.
    pub fn offer(&mut self, name: &str, text: &str) -> Result<(), String> {
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        self.good.insert(name.to_string(), value);
        Ok(())
    }

    pub fn current(&self, name: &str) -> Option<&serde_json::Value> {
        self.good.get(name)
    }
}

/// Reads every `.json` file in `dir` and offers it to the store.
pub fn check_data_dir(store: &mut DataStore, dir: &Path) -> DataReport {
    let mut report = DataReport::default();
    let Ok(entries) = std::fs::read_dir(dir) else {
        report.broken.push((dir.display().to_string(), "folder cannot be read".to_string()));
        return report;
    };
    let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string();
        let result = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| store.offer(&name, &text));
        match result {
            Ok(()) => report.ok.push(name),
            Err(why) => report.broken.push((name, why)),
        }
    }
    report
}

/// Runs the reload (from the render step, which has the GPU): data files, then the post shader.
/// Returns the one-line message for the F1 panel.
pub fn run(store: &mut DataStore, post: Option<&mut engine::render::post::PostPass>, device: &wgpu::Device) -> String {
    let report = check_data_dir(store, &paths::repo_path("data"));
    for (name, why) in &report.broken {
        log::error!("hot reload: data/{name} is broken, the old copy stays: {why}");
    }
    let shader = match (post, std::fs::read_to_string(paths::repo_path("engine/src/render/post.wgsl"))) {
        (Some(pass), Ok(text)) => match pass.reload(device, &text) {
            Ok(()) => "shader reloaded".to_string(),
            Err(why) => {
                log::error!("hot reload: post.wgsl does not compile, the old shader stays: {why}");
                "shader has an error (old one kept, see log)".to_string()
            }
        },
        (None, _) => "no post pass".to_string(),
        (_, Err(e)) => {
            log::error!("hot reload: cannot read post.wgsl: {e}");
            "shader file missing (see log)".to_string()
        }
    };
    format!("Hot reload: {} data files ok, {} broken (old copy kept), {}", report.ok.len(), report.broken.len(), shader)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rotland-r73-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp folder");
        dir
    }

    #[test]
    fn a_broken_file_keeps_the_old_copy() {
        let mut store = DataStore::default();
        store.offer("a.json", r#"{"speed": 5}"#).expect("good text");
        assert!(store.offer("a.json", "{ speed: ").is_err());
        assert_eq!(store.current("a.json").expect("kept")["speed"], 5);
    }

    #[test]
    fn a_good_new_copy_replaces_the_old_one() {
        let mut store = DataStore::default();
        store.offer("a.json", r#"{"speed": 5}"#).expect("first");
        store.offer("a.json", r#"{"speed": 9}"#).expect("second");
        assert_eq!(store.current("a.json").expect("current")["speed"], 9);
    }

    #[test]
    fn folder_check_splits_good_and_broken_and_skips_other_files() {
        let dir = temp_dir("split");
        std::fs::write(dir.join("good.json"), r#"[1, 2]"#).expect("write");
        std::fs::write(dir.join("bad.json"), "not json").expect("write");
        std::fs::write(dir.join("notes.txt"), "ignored").expect("write");
        let mut store = DataStore::default();
        let report = check_data_dir(&mut store, &dir);
        assert_eq!(report.ok, vec!["good.json".to_string()]);
        assert_eq!(report.broken.len(), 1);
        assert_eq!(report.broken[0].0, "bad.json");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_real_data_folder_has_no_broken_json() {
        let mut store = DataStore::default();
        let report = check_data_dir(&mut store, &paths::repo_path("data"));
        assert!(report.broken.is_empty(), "broken data files: {:?}", report.broken);
        assert!(report.ok.len() > 50, "expected many data files, got {}", report.ok.len());
    }
}
