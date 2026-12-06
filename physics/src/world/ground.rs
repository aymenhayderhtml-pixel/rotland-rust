use super::*;

impl PhysicsWorld {
    /// Add collision for one ground chunk using a trimesh matching the exact rendered triangles.
    ///
    /// The triangles are split `a-b-c` / `b-d-c` per 2m cell, exactly matching
    /// `world::WorldGenerator::build_chunk_ground`.
    pub fn add_ground_chunk(&mut self, coord: IVec2, heights: &[f32]) -> ColliderHandle {
        let handle = self.add_ground_chunk_deferred(coord, heights);
        self.update_broad_phase();
        handle
    }

    /// Add collision for one ground chunk without refreshing the broad-phase yet.
    /// Caller must call `update_broad_phase()` before running queries.
    pub fn add_ground_chunk_deferred(&mut self, coord: IVec2, heights: &[f32]) -> ColliderHandle {
        assert_eq!(
            heights.len(),
            CHUNK_SAMPLES * CHUNK_SAMPLES,
            "heights slice must have {} samples",
            CHUNK_SAMPLES * CHUNK_SAMPLES
        );

        let n = CHUNK_SAMPLES;
        let cells = CHUNK_CELLS;
        let ox = coord.x as f32 * CHUNK_SIZE;
        let oz = coord.y as f32 * CHUNK_SIZE;

        let mut vertices = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                let idx = j * n + i;
                let x = ox + i as f32 * CHUNK_CELL;
                let y = heights[idx];
                let z = oz + j as f32 * CHUNK_CELL;
                vertices.push(Vector::new(x, y, z));
            }
        }

        let mut indices = Vec::with_capacity(cells * cells * 2);
        for j in 0..cells {
            for i in 0..cells {
                let a = (j * n + i) as u32;
                let (b, c, d) = (a + 1, a + n as u32, a + n as u32 + 1);
                indices.push([a, b, c]);
                indices.push([b, d, c]);
            }
        }

        let shape = SharedShape::trimesh(vertices, indices)
            .expect("ground trimesh must be valid");

        let collider = ColliderBuilder::new(shape)
            .collision_groups(world_collision_groups())
            .build();

        self.raw.insert_collider(collider, None)
    }

    /// Like `add_ground_chunk_deferred`, but skips the two triangles of every cut cell.
    ///
    /// `holes` has one entry per cell (`CHUNK_CELLS * CHUNK_CELLS`, row-major `j * CHUNK_CELLS + i`);
    /// `true` means no ground there (a subway shaft). Vertices are the same as the plain version.
    pub fn add_ground_chunk_with_holes_deferred(
        &mut self,
        coord: IVec2,
        heights: &[f32],
        holes: &[bool],
    ) -> ColliderHandle {
        assert_eq!(
            heights.len(),
            CHUNK_SAMPLES * CHUNK_SAMPLES,
            "heights slice must have {} samples",
            CHUNK_SAMPLES * CHUNK_SAMPLES
        );
        assert_eq!(
            holes.len(),
            CHUNK_CELLS * CHUNK_CELLS,
            "holes slice must have {} cells",
            CHUNK_CELLS * CHUNK_CELLS
        );

        let n = CHUNK_SAMPLES;
        let cells = CHUNK_CELLS;
        let ox = coord.x as f32 * CHUNK_SIZE;
        let oz = coord.y as f32 * CHUNK_SIZE;

        let mut vertices = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                let x = ox + i as f32 * CHUNK_CELL;
                let y = heights[j * n + i];
                let z = oz + j as f32 * CHUNK_CELL;
                vertices.push(Vector::new(x, y, z));
            }
        }

        let mut indices = Vec::with_capacity(cells * cells * 2);
        for j in 0..cells {
            for i in 0..cells {
                if holes[j * cells + i] {
                    continue;
                }
                let a = (j * n + i) as u32;
                let (b, c, d) = (a + 1, a + n as u32, a + n as u32 + 1);
                indices.push([a, b, c]);
                indices.push([b, d, c]);
            }
        }

        let shape = SharedShape::trimesh(vertices, indices)
            .expect("ground trimesh must be valid");

        let collider = ColliderBuilder::new(shape)
            .collision_groups(world_collision_groups())
            .build();

        self.raw.insert_collider(collider, None)
    }
}
