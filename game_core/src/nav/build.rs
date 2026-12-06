//! Recast tile voxelization via `rerecast` and conversion into `landmass` `ValidNavigationMesh`.

use landmass::{NavigationMesh, ValidNavigationMesh};
use rerecast::{Aabb3d, ConfigBuilder, HeightfieldBuilder, PolygonNavmesh};

use super::config::{tile_bounds, NavConfig, NavTileCoord, RotlandCoords};
use super::geometry::NavInputMesh;

/// Result of building a single navmesh tile (suitable for returning from a background worker).
pub struct BuiltNavTile {
    pub coord: NavTileCoord,
    pub revision: u64,
    pub mesh: Option<ValidNavigationMesh<RotlandCoords>>,
}

/// Rasterizes one tile into a `rerecast::PolygonNavmesh` and validates it for `landmass`.
pub fn build_tile_navmesh(
    coord: NavTileCoord,
    cfg: &NavConfig,
    input: &NavInputMesh,
) -> Option<ValidNavigationMesh<RotlandCoords>> {
    if input.triangles.is_empty() {
        return None;
    }

    let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, cfg);
    let max_y = compute_tile_max_y(cfg, &input.vertices);
    let min_y = cfg.min_height_m;
    if max_y <= min_y + cfg.cell_height_m {
        return None;
    }

    let mut rc = ConfigBuilder {
        agent_radius: cfg.agent_radius_m,
        cell_size_fraction: cfg.agent_radius_m / cfg.cell_size_m,
        cell_height_fraction: cfg.agent_radius_m / cfg.cell_height_m,
        agent_height: cfg.agent_height_m,
        walkable_climb: cfg.walkable_climb_m,
        walkable_slope_angle: cfg.walkable_slope_deg.to_radians(),
        min_region_size: cfg.min_region_size,
        merge_region_size: cfg.merge_region_size,
        edge_max_len_factor: cfg.edge_max_len_factor,
        max_simplification_error: cfg.max_simplification_error,
        max_vertices_per_polygon: cfg.max_vertices_per_polygon,
        tile_size: cfg.tile_voxels(),
        tiling: true,
        aabb: Aabb3d {
            min: [min_x, min_y, min_z].into(),
            max: [max_x, max_y, max_z].into(),
        },
        ..Default::default()
    }
    .build();

    let border_m = rc.border_size as f32 * rc.cell_size;
    let grid_min_x = min_x - border_m;
    let grid_min_z = min_z - border_m;
    rc.aabb = Aabb3d {
        min: [grid_min_x, min_y, grid_min_z].into(),
        max: [
            grid_min_x + rc.width as f32 * rc.cell_size,
            max_y,
            grid_min_z + rc.height as f32 * rc.cell_size,
        ]
        .into(),
    };

    let trimesh = input.to_rerecast_trimesh(rc.walkable_slope_angle);
    let mut hf = HeightfieldBuilder {
        aabb: rc.aabb,
        cell_size: rc.cell_size,
        cell_height: rc.cell_height,
    }
    .build()
    .ok()?;
    hf.populate_from_trimesh(trimesh, rc.walkable_height, rc.walkable_climb)
        .ok()?;

    let mut chf = hf.into_compact(rc.walkable_height, rc.walkable_climb).ok()?;
    chf.erode_walkable_area(rc.walkable_radius);
    chf.build_distance_field();
    chf.build_regions(rc.border_size, rc.min_region_area, rc.merge_region_area).ok()?;

    let contours = chf.build_contours(rc.max_simplification_error, rc.max_edge_len, rc.contour_flags);
    let poly_mesh = contours.into_polygon_mesh(rc.max_vertices_per_polygon).ok()?;
    polygon_mesh_to_landmass(&poly_mesh)
}

fn compute_tile_max_y(cfg: &NavConfig, vertices: &[[f32; 3]]) -> f32 {
    let mut peak = cfg.min_height_m + cfg.cell_height_m * 4.0;
    for v in vertices {
        if v[1] > peak {
            peak = v[1];
        }
    }
    // Headroom above highest geometry ensures open ceiling spans cleanly exceed `agent_height_m`.
    let padded = peak + cfg.agent_height_m + 1.0;
    padded.min(cfg.max_height_m)
}

fn polygon_mesh_to_landmass(poly_mesh: &PolygonNavmesh) -> Option<ValidNavigationMesh<RotlandCoords>> {
    if poly_mesh.polygon_count() == 0 || poly_mesh.vertices.is_empty() {
        return None;
    }

    let orig = poly_mesh.aabb.min;
    let cs = poly_mesh.cell_size;
    let ch = poly_mesh.cell_height;
    let vertices: Vec<[f32; 3]> = poly_mesh
        .vertices
        .iter()
        .map(|v| [orig.x + v.x as f32 * cs, orig.y + v.y as f32 * ch, orig.z + v.z as f32 * cs])
        .collect();

    let mut polygons = Vec::with_capacity(poly_mesh.polygon_count());
    for poly in poly_mesh.polygons() {
        let indices: Vec<usize> = poly.map(|idx| idx as usize).collect();
        if indices.len() >= 3 {
            polygons.push(indices);
        }
    }
    if polygons.is_empty() {
        return None;
    }

    let polygon_type_indices = vec![0; polygons.len()];
    NavigationMesh {
        vertices,
        polygons,
        polygon_type_indices,
        height_mesh: None,
    }
    .validate()
    .ok()
}
