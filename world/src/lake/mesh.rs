use std::collections::HashMap;

use glam::{Vec2, Vec3};

use crate::lake::layout::LakeLayout;

/// A watertight water surface triangle mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct LakeWaterMesh {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<[u32; 3]>,
}

impl LakeWaterMesh {
    pub fn triangle_count(&self) -> usize {
        self.indices.len()
    }

    /// Converts the indexed mesh into a non-indexed triangle list of 3D vertices.
    pub fn to_triangle_list(&self) -> Vec<Vec3> {
        let mut list = Vec::with_capacity(self.indices.len() * 3);
        for tri in &self.indices {
            list.push(self.vertices[tri[0] as usize]);
            list.push(self.vertices[tri[1] as usize]);
            list.push(self.vertices[tri[2] as usize]);
        }
        list
    }
}

/// Finds the point along the line segment between `p0` and `p1` where shore_distance is 0.
fn find_shore_crossing(lake: &LakeLayout, p0: Vec2, p1: Vec2) -> Vec2 {
    let d0 = lake.shore_distance(p0);
    let mut t_wet = if d0 < 0.0 { 0.0f32 } else { 1.0f32 };
    let mut t_dry = if d0 < 0.0 { 1.0f32 } else { 0.0f32 };

    // 10 bisection iterations to pin the shoreline crossing within centimeters
    for _ in 0..10 {
        let t_mid = 0.5 * (t_wet + t_dry);
        let p_mid = p0 + t_mid * (p1 - p0);
        if lake.shore_distance(p_mid) < 0.0 {
            t_wet = t_mid;
        } else {
            t_dry = t_mid;
        }
    }
    let t = 0.5 * (t_wet + t_dry);
    p0 + t * (p1 - p0)
}

/// Builds one water mesh, sharing vertices between neighbouring grid cells.
struct MeshBuilder<'a> {
    lake: &'a LakeLayout,
    min: Vec2,
    cell_size: f32,
    cols: i32,
    dists: Vec<f32>,
    vertices: Vec<Vec3>,
    indices: Vec<[u32; 3]>,
    node_indices: HashMap<(i32, i32), u32>,
    h_crossings: HashMap<(i32, i32), u32>,
    v_crossings: HashMap<(i32, i32), u32>,
}

impl MeshBuilder<'_> {
    fn node_pos(&self, i: i32, j: i32) -> Vec2 {
        Vec2::new(
            self.min.x + i as f32 * self.cell_size,
            self.min.y + j as f32 * self.cell_size,
        )
    }

    fn node_dist(&self, i: i32, j: i32) -> f32 {
        self.dists[(j * (self.cols + 1) + i) as usize]
    }

    /// Vertex index of a grid node, shared between cells.
    fn node_vertex(&mut self, i: i32, j: i32) -> u32 {
        if let Some(&idx) = self.node_indices.get(&(i, j)) {
            return idx;
        }
        let p = self.node_pos(i, j);
        let idx = self.vertices.len() as u32;
        self.vertices
            .push(Vec3::new(p.x, self.lake.water_level, p.y));
        self.node_indices.insert((i, j), idx);
        idx
    }

    /// Vertex index of the shoreline crossing on a horizontal cell edge.
    fn h_crossing(&mut self, i: i32, j: i32) -> u32 {
        if let Some(&idx) = self.h_crossings.get(&(i, j)) {
            return idx;
        }
        let p0 = self.node_pos(i, j);
        let p1 = self.node_pos(i + 1, j);
        let pt = find_shore_crossing(self.lake, p0, p1);
        let idx = self.vertices.len() as u32;
        self.vertices
            .push(Vec3::new(pt.x, self.lake.water_level, pt.y));
        self.h_crossings.insert((i, j), idx);
        idx
    }

    /// Vertex index of the shoreline crossing on a vertical cell edge.
    fn v_crossing(&mut self, i: i32, j: i32) -> u32 {
        if let Some(&idx) = self.v_crossings.get(&(i, j)) {
            return idx;
        }
        let p0 = self.node_pos(i, j);
        let p1 = self.node_pos(i, j + 1);
        let pt = find_shore_crossing(self.lake, p0, p1);
        let idx = self.vertices.len() as u32;
        self.vertices
            .push(Vec3::new(pt.x, self.lake.water_level, pt.y));
        self.v_crossings.insert((i, j), idx);
        idx
    }

    /// Triangulates one grid cell, clipped to the shoreline.
    fn cell(&mut self, i: i32, j: i32) {
        let d0 = self.node_dist(i, j);
        let d1 = self.node_dist(i, j + 1);
        let d2 = self.node_dist(i + 1, j + 1);
        let d3 = self.node_dist(i + 1, j);

        let w0 = d0 < 0.0;
        let w1 = d1 < 0.0;
        let w2 = d2 < 0.0;
        let w3 = d3 < 0.0;

        if !w0 && !w1 && !w2 && !w3 {
            return;
        }

        if w0 && w1 && w2 && w3 {
            self.full_cell(i, j);
            return;
        }

        // Diagonal saddle cases
        if w0 && w2 && !w1 && !w3 {
            self.saddle_02(i, j);
            return;
        }

        if w1 && w3 && !w0 && !w2 {
            self.saddle_13(i, j);
            return;
        }

        self.perimeter(i, j, [w0, w1, w2, w3]);
    }

    /// A cell fully under water: two triangles between its four corners.
    fn full_cell(&mut self, i: i32, j: i32) {
        let v0 = self.node_vertex(i, j);
        let v1 = self.node_vertex(i, j + 1);
        let v2 = self.node_vertex(i + 1, j + 1);
        let v3 = self.node_vertex(i + 1, j);
        self.indices.push([v0, v1, v2]);
        self.indices.push([v0, v2, v3]);
    }

    /// Saddle case with corners 0 and 2 wet.
    fn saddle_02(&mut self, i: i32, j: i32) {
        let v0 = self.node_vertex(i, j);
        let e0 = self.v_crossing(i, j);
        let e3 = self.h_crossing(i, j);
        self.indices.push([v0, e0, e3]);

        let v2 = self.node_vertex(i + 1, j + 1);
        let e2 = self.v_crossing(i + 1, j);
        let e1 = self.h_crossing(i, j + 1);
        self.indices.push([v2, e2, e1]);
    }

    /// Saddle case with corners 1 and 3 wet.
    fn saddle_13(&mut self, i: i32, j: i32) {
        let v1 = self.node_vertex(i, j + 1);
        let e1 = self.h_crossing(i, j + 1);
        let e0 = self.v_crossing(i, j);
        self.indices.push([v1, e1, e0]);

        let v3 = self.node_vertex(i + 1, j);
        let e3 = self.h_crossing(i, j);
        let e2 = self.v_crossing(i + 1, j);
        self.indices.push([v3, e3, e2]);
    }

    /// Marching perimeter walk in counter-clockwise order, fanned into triangles.
    fn perimeter(&mut self, i: i32, j: i32, wet: [bool; 4]) {
        let [w0, w1, w2, w3] = wet;
        let mut poly = Vec::new();

        if w0 {
            poly.push(self.node_vertex(i, j));
        }
        if w0 != w1 {
            poly.push(self.v_crossing(i, j));
        }

        if w1 {
            poly.push(self.node_vertex(i, j + 1));
        }
        if w1 != w2 {
            poly.push(self.h_crossing(i, j + 1));
        }

        if w2 {
            poly.push(self.node_vertex(i + 1, j + 1));
        }
        if w2 != w3 {
            poly.push(self.v_crossing(i + 1, j));
        }

        if w3 {
            poly.push(self.node_vertex(i + 1, j));
        }
        if w3 != w0 {
            poly.push(self.h_crossing(i, j));
        }

        poly.dedup();
        if poly.len() > 1 && poly.first() == poly.last() {
            poly.pop();
        }

        if poly.len() >= 3 {
            let root = poly[0];
            for k in 1..(poly.len() - 1) {
                self.indices.push([root, poly[k], poly[k + 1]]);
            }
        }
    }

    fn finish(self) -> LakeWaterMesh {
        LakeWaterMesh {
            vertices: self.vertices,
            indices: self.indices,
        }
    }
}

/// Generates a watertight water mesh clipped smoothly to the lake shoreline.
pub fn build_lake_water_mesh(lake: &LakeLayout) -> LakeWaterMesh {
    let (min, max) = lake.water_bounds();
    let cell_size = lake.config.water_grid_cell;
    let cols = ((max.x - min.x) / cell_size).ceil() as i32;
    let rows = ((max.y - min.y) / cell_size).ceil() as i32;

    let total_nodes = ((cols + 1) * (rows + 1)) as usize;
    let mut dists = Vec::with_capacity(total_nodes);
    for j in 0..=rows {
        for i in 0..=cols {
            dists.push(lake.shore_distance(Vec2::new(
                min.x + i as f32 * cell_size,
                min.y + j as f32 * cell_size,
            )));
        }
    }

    let mut builder = MeshBuilder {
        lake,
        min,
        cell_size,
        cols,
        dists,
        vertices: Vec::new(),
        indices: Vec::new(),
        node_indices: HashMap::new(),
        h_crossings: HashMap::new(),
        v_crossings: HashMap::new(),
    };

    for j in 0..rows {
        for i in 0..cols {
            builder.cell(i, j);
        }
    }

    builder.finish()
}
