//! E at the bunker hatch or the sewer manhole goes down into the inside world, and E at the inside
//! entry spot goes back up (V10 P1 PB). Same shape as the radio tower climb: one teleport, no GPU
//! work, because the hatch and manhole are already streamed when the player stands by them.

use engine::Input;
use glam::{Vec2, Vec3};

use crate::app::state::{ActorsState, UiState, WorldState};
use crate::bunker::BunkerSpot;
use crate::inside_world::{bunker as bunker_entry, sewers as sewers_entry};
use crate::sewers::SewerSpot;

/// Where E takes the player: ground x/z, yaw, and the floor probe point of an inside spot.
struct Dest {
    xz: Vec2,
    yaw: f32,
    probe: Option<Vec3>,
    /// True when the destination is inside a world (bunker hall or sewer junction).
    underground: bool,
}

/// The E destination for the player at ground point `here`, if they stand by an entry spot.
fn target(world: &WorldState, here: Vec2) -> Option<Dest> {
    if let Some(b) = world.bunker.as_ref() {
        if let Some(hall) = b.spot_pose(BunkerSpot::Hall)
            && bunker_entry::within_entry_range(here, hall.xz)
        {
            let hatch = b.spot_pose(BunkerSpot::Hatch)?;
            return Some(Dest { xz: hatch.xz, yaw: hatch.yaw, probe: None, underground: false });
        }
        if let Some(hatch) = b.spot_pose(BunkerSpot::Hatch)
            && bunker_entry::within_entry_range(here, hatch.xz)
        {
            let hall = b.spot_pose(BunkerSpot::Hall)?;
            return Some(Dest { xz: hall.xz, yaw: hall.yaw, probe: hall.probe, underground: true });
        }
    }
    if let Some(s) = world.sewers.as_ref() {
        if let Some(junction) = s.spot_pose(SewerSpot::Junction)
            && sewers_entry::within_entry_range(here, junction.xz)
        {
            let manhole = s.spot_pose(SewerSpot::Manhole)?;
            return Some(Dest { xz: manhole.xz, yaw: manhole.yaw, probe: None, underground: false });
        }
        if let Some(manhole) = s.spot_pose(SewerSpot::Manhole)
            && sewers_entry::within_entry_range(here, manhole.xz)
        {
            let junction = s.spot_pose(SewerSpot::Junction)?;
            return Some(Dest { xz: junction.xz, yaw: junction.yaw, probe: junction.probe, underground: true });
        }
    }
    None
}

/// The floor height at an inside destination: its solids are synced first, then the floor is
/// found by a ray down from the probe point. Falls back to the probe height.
fn underground_floor(world: &mut WorldState, probe: Vec3) -> f32 {
    if let Some(b) = world.bunker.as_mut() {
        b.sync_solid(&mut world.physics, probe);
        if let Some(y) = b.floor_under(&world.physics, probe) {
            return y;
        }
    }
    if let Some(s) = world.sewers.as_mut() {
        s.sync_solid(&mut world.physics, probe);
        if let Some(y) = s.floor_under(&world.physics, probe) {
            return y;
        }
    }
    probe.y
}

/// Steps E at the bunker hatch / sewer manhole. Runs after the other E prompts, so a press that
/// another prompt used (`ui.e_used`) does nothing here.
pub fn entry_block(input: &Input, world: &mut WorldState, actors: &mut ActorsState, ui: &mut UiState) {
    if ui.screen_open() || ui.e_used || !input.pressed(ui.keys.interact) {
        return;
    }
    let Some(ppos) = actors.player_ctrl.as_ref().map(|p| p.position) else {
        return;
    };
    let Some(dest) = target(world, Vec2::new(ppos.x, ppos.z)) else {
        return;
    };
    let y = if dest.underground {
        let probe = dest.probe.unwrap_or(Vec3::new(dest.xz.x, ppos.y, dest.xz.y));
        underground_floor(world, probe)
    } else {
        world.physics.ground_height(dest.xz.x, dest.xz.y).unwrap_or_else(|| world.height(dest.xz.x, dest.xz.y))
    };
    let at = Vec3::new(dest.xz.x, y, dest.xz.y);
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = at;
        p.yaw = dest.yaw;
        p.velocity = Vec3::ZERO;
        p.knock = Vec3::ZERO;
    }
    actors.player = at;
    ui.e_used = true;
}
