use glam::Vec2;
use paths::repo_path;

use crate::lake::layout::LakeLayout;

use super::load_test_cfg;

#[test]
fn lake_water_mesh_no_open_edges_inside_lake() {
    let cfg = load_test_cfg();
    let camp = Vec2::ZERO;
    let city = Vec2::new(1500.0, 0.0);
    let layout = LakeLayout::generate(42, camp, Some(city), &cfg, |_| 10.0);

    let mesh = layout.build_water_mesh();
    assert!(!mesh.indices.is_empty());
    assert!(!mesh.vertices.is_empty());

    // Count how many triangles share each undirected edge.
    let mut edge_counts = std::collections::HashMap::new();
    for tri in &mesh.indices {
        let edges = [
            (tri[0].min(tri[1]), tri[0].max(tri[1])),
            (tri[1].min(tri[2]), tri[1].max(tri[2])),
            (tri[2].min(tri[0]), tri[2].max(tri[0])),
        ];
        for e in edges {
            *edge_counts.entry(e).or_insert(0usize) += 1;
        }
    }

    // Every edge must be shared by 1 or 2 triangles (manifold).
    // An edge with count == 1 is an open boundary edge: its endpoints MUST be on the shore line!
    for ((u, v), count) in edge_counts {
        assert!(count <= 2, "mesh non-manifold: edge ({u}, {v}) shared by {count} triangles");
        if count == 1 {
            let p_u = Vec2::new(mesh.vertices[u as usize].x, mesh.vertices[u as usize].z);
            let p_v = Vec2::new(mesh.vertices[v as usize].x, mesh.vertices[v as usize].z);
            let d_u = layout.shore_distance(p_u);
            let d_v = layout.shore_distance(p_v);

            assert!(
                d_u.abs() < 0.05,
                "open boundary vertex {u} must be on shore line, shore_dist was {d_u}"
            );
            assert!(
                d_v.abs() < 0.05,
                "open boundary vertex {v} must be on shore line, shore_dist was {d_v}"
            );
        }
    }
}

#[test]
fn lake_water_mesh_no_vertices_on_dry_land() {
    let cfg = load_test_cfg();
    let camp = Vec2::ZERO;
    let city = Vec2::new(1500.0, 0.0);
    let layout = LakeLayout::generate(42, camp, Some(city), &cfg, |_| 10.0);

    let mesh = layout.build_water_mesh();
    for (i, v) in mesh.vertices.iter().enumerate() {
        let p = Vec2::new(v.x, v.z);
        let d = layout.shore_distance(p);
        let depth = layout.depth_at(p);

        // Water vertex cannot be in dry land (beach/inland)
        assert!(
            d <= 0.05,
            "vertex {i} at {p} floats over land: shore_dist={d} > 0"
        );

        if depth <= 0.0 {
            // depth_at == 0 is ONLY allowed right on the shoreline
            assert!(
                d.abs() <= 0.05,
                "vertex {i} at {p} has depth <= 0 ({depth}) but is not on shore line: shore_dist={d}"
            );
        } else {
            // positive depth must be inside the water
            assert!(d < 0.0, "positive depth vertex must be in water: d={d}");
        }
    }
}

#[test]
fn lake_water_mesh_triangle_count() {
    let cfg = load_test_cfg();
    let camp = Vec2::ZERO;
    let city = Vec2::new(1500.0, 0.0);
    let layout = LakeLayout::generate(42, camp, Some(city), &cfg, |_| 10.0);

    let mesh = layout.build_water_mesh();
    let tris = mesh.triangle_count();
    assert!(
        tris < 20_000,
        "lake water mesh triangle count {tris} must be under 20k"
    );
    assert!(
        tris > 5_000,
        "lake water mesh triangle count {tris} must properly cover the lake"
    );
}

#[test]
fn lake_props_buoy_and_no_boat_prop_boat_world() {
    let data_dir = repo_path("data");
    let wgen = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let lake = wgen.lake().unwrap();

    let mut found_buoy = false;

    for dock in &lake.docks {
        let dir = dock.forward();
        let buoy_pos = dock.end + dir * 8.0;
        let dock_pos = dock.end;

        let buoy_coord = glam::IVec2::new(
            (buoy_pos.x / 64.0).floor() as i32,
            (buoy_pos.y / 64.0).floor() as i32,
        );
        let dock_coord = glam::IVec2::new(
            (dock_pos.x / 64.0).floor() as i32,
            (dock_pos.y / 64.0).floor() as i32,
        );

        let buoy_props = crate::lake::place::place_lake_props(&wgen, lake, buoy_coord);
        for p in buoy_props {
            if p.model == "buoy" {
                found_buoy = true;
                assert!(
                    (p.position.y - (lake.water_level - lake.config.buoy_draft)).abs() < 1e-4,
                    "buoy y ({}) must be below water level ({}) by buoyDraft ({})",
                    p.position.y,
                    lake.water_level,
                    lake.config.buoy_draft
                );
                assert!(p.position.y < lake.water_level);
            }
        }

        // The rowing boats are dynamic (rotland boat_world): no `rowboat` prop at a dock.
        let dock_props = crate::lake::place::place_lake_props(&wgen, lake, dock_coord);
        for p in dock_props {
            assert_ne!(p.model, "rowboat", "no moored rowboat prop may be placed at a dock");
        }
    }

    assert!(found_buoy, "must find placed buoy props");
}
