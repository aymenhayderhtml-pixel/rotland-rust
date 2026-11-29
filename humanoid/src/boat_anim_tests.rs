use crate::boat_anim::BOAT_ROW_CLIP;

#[test]
fn clip_name_exists_in_blender_poses_boat() {
    let path = paths::repo_path("tools/blender/characters/poses_boat.py");
    let text = std::fs::read_to_string(&path).expect("read poses_boat.py");
    let double_q = format!("\"{BOAT_ROW_CLIP}\"");
    let single_q = format!("'{BOAT_ROW_CLIP}'");
    assert!(
        text.contains(&double_q) || text.contains(&single_q),
        "missing clip {BOAT_ROW_CLIP} in poses_boat.py"
    );
}

#[test]
fn boat_row_is_a_two_second_loop_in_poses_boat() {
    let path = paths::repo_path("tools/blender/characters/poses_boat.py");
    let text = std::fs::read_to_string(&path).expect("read poses_boat.py");
    assert!(text.contains("\"loop\": True"), "poses_boat.py has no looping clip");
    assert!(text.contains("\"length\": 2.0"), "boat_row must be 2.0 s");
}
