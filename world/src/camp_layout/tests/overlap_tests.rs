use glam::Vec3;

use crate::camp_layout::buildings::camp_gunsmith_prop_with_config;
use crate::camp_layout::{camp_upgrade_props_with_config, CampLayoutConfigData, CampLevels};
use crate::settlement::SettlementSite;

#[test]
fn camp_layout_nothing_overlaps() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let levels = CampLevels {
        walls: 3,
        guards: 3,
        workshop: 3,
        traders: 3,
        gunsmith: 3,
    };
    let cfg = CampLayoutConfigData::load_default();
    let mut props = camp_upgrade_props_with_config(&site, levels, &cfg);
    props.push(camp_gunsmith_prop_with_config(&site, &cfg));

    struct Box2D {
        name: &'static str,
        min_x: f32,
        max_x: f32,
        min_z: f32,
        max_z: f32,
    }
    impl Box2D {
        fn overlaps(&self, other: &Box2D) -> bool {
            !(self.max_x <= other.min_x
                || self.min_x >= other.max_x
                || self.max_z <= other.min_z
                || self.min_z >= other.max_z)
        }
    }

    let existing = vec![
        Box2D { name: "trader_stall", min_x: -11.0, max_x: -6.0, min_z: -9.5, max_z: -5.5 },
        Box2D { name: "bank_shack", min_x: 5.8, max_x: 10.2, min_z: -9.5, max_z: -5.5 },
        Box2D { name: "guard_platform_1", min_x: -8.8, max_x: -5.8, min_z: -19.3, max_z: -16.2 },
        Box2D { name: "guard_platform_2", min_x: 5.8, max_x: 8.8, min_z: -19.3, max_z: -16.2 },
        Box2D { name: "tent_1", min_x: -14.3, max_x: -11.7, min_z: 6.4, max_z: 9.6 },
        Box2D { name: "tent_2", min_x: 10.7, max_x: 13.3, min_z: 6.4, max_z: 9.6 },
        Box2D { name: "campfire", min_x: -1.6, max_x: 1.6, min_z: -1.6, max_z: 1.6 },
        Box2D { name: "water_barrel", min_x: -5.0, max_x: -4.0, min_z: 2.0, max_z: 3.0 },
        Box2D { name: "crates_east", min_x: 7.8, max_x: 10.4, min_z: -3.6, max_z: -1.4 },
        Box2D { name: "flagpole", min_x: -0.5, max_x: 0.5, min_z: 14.5, max_z: 15.5 },
        Box2D { name: "woodpile", min_x: -19.0, max_x: -17.0, min_z: -0.5, max_z: 3.5 },
        Box2D { name: "gate_lane", min_x: -3.0, max_x: 3.0, min_z: -19.0, max_z: -2.0 },
    ];

    let mut upgrade_boxes = Vec::new();
    // The canopy roof may cover the bench and the press; only its four solid posts must stay clear.
    let mut canopy_posts: Vec<Box2D> = Vec::new();
    for p in &props {
        if p.model == "camp_gunsmith_canopy" {
            // Canopy yaw is PI, so the post set is symmetric: posts at +-1.45 m (x) and +-1.05 m (z).
            for sx in [-1.45f32, 1.45] {
                for sz in [-1.05f32, 1.05] {
                    let (x, z) = (p.position.x + sx, p.position.z + sz);
                    canopy_posts.push(Box2D {
                        name: "canopy_post",
                        min_x: x - 0.09,
                        max_x: x + 0.09,
                        min_z: z - 0.09,
                        max_z: z + 0.09,
                    });
                }
            }
            continue;
        }
        let (hw, hd) = match p.model.as_str() {
            "camp_workshop_3" => (3.0, 2.0),
            "camp_workshop_2" => (1.5, 1.25),
            "camp_workshop_1" => (1.3, 1.0),
            "camp_doctor" => (2.5, 2.0),
            "camp_mechanic" => (3.5, 2.5),
            "gunsmith_bench" => (1.25, 0.75),
            "camp_tower_wood" | "camp_tower_metal" => (1.5, 1.5),
            "camp_floodlight" => (1.0, 1.0),
            "camp_trader_stall" => (1.6, 1.0),
            "camp_gunsmith_press" => (0.6, 0.5),
            "camp_gunsmith_rack" => (0.9, 0.45),
            "camp_gunsmith_canopy" => (1.6, 1.2),
            _ => continue,
        };
        // A yawed box is wider on the other axis: a rack turned 90 degrees is 0.45 m across x, 0.9 m across z.
        let (ex, ez) = (
            p.yaw.cos().abs() * hw + p.yaw.sin().abs() * hd,
            p.yaw.sin().abs() * hw + p.yaw.cos().abs() * hd,
        );
        let b = Box2D {
            name: "upgrade",
            min_x: p.position.x - ex,
            max_x: p.position.x + ex,
            min_z: p.position.z - ez,
            max_z: p.position.z + ez,
        };

        assert!(b.min_x > -20.0 && b.max_x < 20.0, "{}: exceeds wall X", p.model);
        assert!(b.min_z > -20.0 && b.max_z < 20.0, "{}: exceeds wall Z", p.model);

        for ex in &existing {
            assert!(
                !b.overlaps(ex),
                "{} at ({}, {}) overlaps existing {}",
                p.model, p.position.x, p.position.z, ex.name
            );
        }

        upgrade_boxes.push((p.model.clone(), b));
    }

    for i in 0..upgrade_boxes.len() {
        for j in (i + 1)..upgrade_boxes.len() {
            let (m1, b1) = &upgrade_boxes[i];
            let (m2, b2) = &upgrade_boxes[j];
            assert!(
                !b1.overlaps(b2),
                "upgrade {} overlaps upgrade {}",
                m1, m2
            );
        }
    }

    // Canopy posts may not touch the props, the parts, or the gunsmith NPC (npc_gunsmith at
    // local (-12.3, -7.2), game_camp/src/camp/npc.rs, radius 0.4 m).
    let npc = Box2D { name: "gunsmith_npc", min_x: -12.7, max_x: -11.9, min_z: -7.6, max_z: -6.8 };
    assert!(!canopy_posts.is_empty(), "canopy posts missing at gunsmith level 3");
    for post in &canopy_posts {
        assert!(!post.overlaps(&npc), "canopy post overlaps the gunsmith NPC");
        for ex in &existing {
            assert!(!post.overlaps(ex), "canopy post overlaps existing {}", ex.name);
        }
        for (m, b) in &upgrade_boxes {
            assert!(!post.overlaps(b), "canopy post overlaps {m}");
        }
    }
}
