//! F1 zombie views (R78): the body circle of each zombie near the player, the flow-field arrows around it,
//! and the LOD band (near = thought every frame, far = thought on a timer). Read-only; only filled while a
//! view is switched on in the F1 panel. Range and grid: `ARROW_RANGE`, `ARROW_STEP` below.

use game::horde_tactics::RouteRole;
use game::influence::InfluenceKind;
use glam::{Vec2, Vec3};

use super::Zombies;

/// Cells weaker than this are not drawn (the maps are faint far from their source).
pub const INFLUENCE_SHOW: f32 = 0.02; // new: DECISIONS 2026-12-06 (F1 influence cell threshold)

/// Zombies and arrows are drawn only this close to the player (metres).
pub const VIEW_RANGE: f32 = 40.0; // new: DECISIONS 2026-12-06 (F1 debug view range)
/// R81: wider range for F1 LOD dots so both near (green) and far (orange) zombies show.
const LOD_VIEW_RANGE: f32 = 100.0; // new: DECISIONS 2026-12-06 (F1 LOD view shows near+far band)
/// Arrow grid: spacing in metres and how many cells each way from the player.
pub const ARROW_STEP: f32 = 4.0; // new: DECISIONS 2026-12-06 (F1 debug view grid)
pub const ARROW_CELLS: i32 = 5; // new: DECISIONS 2026-12-06 (F1 debug view grid)

/// Which views are on (from the F1 panel).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewFlags {
    pub colliders: bool,
    pub flow: bool,
    pub lod: bool,
    /// R79: the scent, noise and kill-zone maps as coloured cells.
    pub influence: bool,
    /// R80: wandering mega-herd routes and positions.
    pub herd_routes: bool,
    /// R83: attacker target walls, flanking waypoints, weak-wall targets, and pile spots.
    pub tactics: bool,
}

impl ViewFlags {
    pub fn any(&self) -> bool {
        self.colliders
            || self.flow
            || self.lod
            || self.influence
            || self.herd_routes
            || self.tactics
    }
}

/// One drawn cell of an influence map: where (ground, metres), which map and how strong (0..).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfluenceDot {
    pub pos: Vec3,
    pub kind: InfluenceKind,
    pub value: f32,
}

/// One zombie to draw: where, whether it is in the far (throttled) band, and its body radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZombieDot {
    pub pos: Vec3,
    pub far: bool,
    pub radius: f32,
}

/// Route role colour selector for the R83 F1 tactics debug view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TacticRouteKind {
    Main,
    Flank,
    WeakWall,
    Climb,
}

/// One attacker route polyline (`from -> waypoint? -> to`) for the R83 F1 tactics debug view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TacticRouteLine {
    pub from: Vec3,
    pub waypoint: Option<Vec3>,
    pub to: Vec3,
    pub kind: TacticRouteKind,
}

/// The filled view data for one frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZombieViews {
    pub dots: Vec<ZombieDot>,
    /// (start, direction) on the ground plane; drawn short.
    pub arrows: Vec<(Vec3, Vec3)>,
    /// R79: influence map cells near the player.
    pub influence: Vec<InfluenceDot>,
    /// R80: wandering mega-herd route segments `(start, end)`.
    pub herd_routes: Vec<(Vec3, Vec3)>,
    /// R80: wandering mega-herd markers `(pos, size, lured)`.
    pub herd_markers: Vec<(Vec3, u32, bool)>,
    /// R83: attacker target walls and corner waypoints.
    pub tactic_routes: Vec<TacticRouteLine>,
    /// R83: weakest camp wall marker.
    pub weakest_wall: Option<Vec3>,
    /// R83: pile-up spots `(pos, base_count, climber_count)`.
    pub pile_spots: Vec<(Vec3, usize, usize)>,
}

impl ZombieViews {
    pub fn clear(&mut self) {
        self.dots.clear();
        self.arrows.clear();
        self.influence.clear();
        self.herd_routes.clear();
        self.herd_markers.clear();
        self.tactic_routes.clear();
        self.weakest_wall = None;
        self.pile_spots.clear();
    }
}

impl Zombies {
    /// Fills `out` for this frame. Clears it first; nothing is computed when every view is off.
    pub fn fill_debug_views(&self, player: Vec3, flags: ViewFlags, body_radius: f32, out: &mut ZombieViews) {
        out.clear();
        if !flags.any() {
            return;
        }
        if flags.colliders || flags.lod {
            let max_range = if flags.lod { LOD_VIEW_RANGE } else { VIEW_RANGE };
            for z in &self.list {
                let offset = Vec3::new(z.position.x - player.x, 0.0, z.position.z - player.z);
                if z.health.is_dead() || offset.length() > max_range {
                    continue;
                }
                out.dots.push(ZombieDot {
                    pos: z.position,
                    far: z.is_far,
                    radius: body_radius,
                });
            }
        }
        if flags.influence {
            self.fill_influence(player, out);
        }
        if flags.flow {
            let step = ARROW_STEP;
            for ix in -ARROW_CELLS..=ARROW_CELLS {
                for iz in -ARROW_CELLS..=ARROW_CELLS {
                    let p = Vec3::new(player.x + ix as f32 * step, player.y, player.z + iz as f32 * step);
                    if let Some(d) = self.flow.direction(p) {
                        out.arrows.push((p, d * step * 0.4));
                    }
                }
            }
        }
        if flags.tactics {
            self.fill_tactics(out);
        }
    }

    fn fill_tactics(&self, out: &mut ZombieViews) {
        out.weakest_wall = self.weakest_wall_spot;
        for s in &self.pile_spots {
            out.pile_spots.push((s.pos, s.base_count, s.climber_count));
        }
        for z in &self.list {
            if z.health.is_dead() {
                continue;
            }
            if let Some(ov) = self.pile_overrides.get(&z.id) {
                out.tactic_routes.push(TacticRouteLine {
                    from: z.position,
                    waypoint: None,
                    to: ov.position + Vec3::Y * 0.5,
                    kind: TacticRouteKind::Climb,
                });
                continue;
            }
            if let Some(route) = self.siege_routes.get(&z.id) {
                let kind = match route.role {
                    RouteRole::Main => TacticRouteKind::Main,
                    RouteRole::Flank => TacticRouteKind::Flank,
                    RouteRole::WeakWall => TacticRouteKind::WeakWall,
                };
                out.tactic_routes.push(TacticRouteLine {
                    from: z.position,
                    waypoint: route.waypoint,
                    to: route.wall_spot,
                    kind,
                });
            }
        }
    }
}

impl Zombies {
    /// The three influence grids, every cell above `INFLUENCE_SHOW` within `VIEW_RANGE` of the player.
    fn fill_influence(&self, player: Vec3, out: &mut ZombieViews) {
        for kind in [InfluenceKind::Scent, InfluenceKind::Noise, InfluenceKind::KillZone] {
            let grid = self.influence.grid(kind);
            let n = grid.cells_per_side();
            for iz in 0..n {
                for ix in 0..n {
                    let value = grid.value(ix, iz);
                    let c: Vec2 = grid.cell_centre(ix, iz);
                    let offset = Vec2::new(c.x - player.x, c.y - player.z);
                    if value >= INFLUENCE_SHOW && offset.length() <= VIEW_RANGE {
                        out.influence.push(InfluenceDot {
                            pos: Vec3::new(c.x, player.y, c.y),
                            kind,
                            value,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_off_means_nothing_is_filled() {
        let flags = ViewFlags::default();
        assert!(!flags.any());
    }

    #[test]
    fn any_view_on_is_detected() {
        assert!(ViewFlags { flow: true, ..Default::default() }.any());
        assert!(ViewFlags { lod: true, ..Default::default() }.any());
        assert!(ViewFlags { influence: true, ..Default::default() }.any());
        assert!(ViewFlags { herd_routes: true, ..Default::default() }.any());
        assert!(ViewFlags { tactics: true, ..Default::default() }.any());
    }
}
