use paths::repo_path;

use crate::lake::config::LakeConfig;

mod layout;
mod mesh_and_props;
mod world_placement;

fn load_test_cfg() -> LakeConfig {
    let path = repo_path("data/lake.json");
    LakeConfig::load_from_file(&path).expect("Failed to load data/lake.json")
}
