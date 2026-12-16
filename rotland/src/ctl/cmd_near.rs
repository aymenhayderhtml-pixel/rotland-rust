//! `near [r] [kind]`: the nearest things within `r` metres of the player, one short line each.
//! Kinds: zombie, bike, car, horse (tamed and wild), boat (rowing and motor), metro (street entrances),
//! tree, crate, ladder, door (camp wall doors).

use glam::Vec3;

use super::commands::Ctx;

/// Most lines one `near` reply gives.
const MAX_LINES: usize = 20;

/// One thing the player can name: its kind, the id `goto` takes, and where it stands.
pub(super) struct Thing {
    pub kind: &'static str,
    pub id: String,
    pub at: Vec3,
}

/// Every thing that is loaded now (no distance limit): vehicles, zombies, and the props of the
/// loaded chunks (trees not felled yet, crates, ladder feet) plus the camp's wall doors.
pub(super) fn things(ctx: &Ctx) -> Vec<Thing> {
    let mut out = Vec::new();
    if let Some(zombies) = ctx.actors.zombies.as_ref() {
        for z in zombies.list.iter().filter(|z| !z.health.is_dead()) {
            out.push(Thing { kind: "zombie", id: format!("{}:{}", z.kind, z.id), at: z.position });
        }
    }
    if let Some(bikes) = ctx.actors.bikes.as_ref() {
        for b in bikes.live() {
            out.push(Thing { kind: "bike", id: b.id.clone(), at: b.position() });
        }
    }
    if let Some(cars) = ctx.actors.cars.as_ref() {
        for c in cars.live_cars() {
            out.push(Thing { kind: "car", id: c.id.clone(), at: c.body.position });
        }
    }
    if let Some(boats) = ctx.actors.boats.as_ref() {
        for (id, p) in boats.all_spots() {
            let at = Vec3::new(p.x, ctx.world.height(p.x, p.y), p.y);
            out.push(Thing { kind: "boat", id, at });
        }
    }
    for station in ctx.play.subway.stations() {
        for (i, e) in station.entrances.iter().enumerate() {
            let at = Vec3::new(e.x, station.ground_y, e.y);
            out.push(Thing { kind: "metro", id: format!("metro_{}_{i}", station.id), at });
        }
    }
    if let Some(view) = ctx.actors.horses.as_ref() {
        if let Some(t) = view.sim.tamed.as_ref() {
            out.push(Thing { kind: "horse", id: format!("tamed:{}", t.name), at: t.position });
        }
        for h in view.sim.herds.horses().filter(|h| !h.is_dead()) {
            out.push(Thing { kind: "horse", id: format!("wild:{}", h.id), at: h.position });
        }
    }
    if let Some(st) = ctx.world.streamer.as_ref() {
        for (c, chunk) in st.chunks.iter() {
            for spot in &chunk.crates {
                let p = spot.position;
                out.push(Thing { kind: "crate", id: format!("crate_{:.0}_{:.0}", p.x, p.z), at: p });
            }
            for rail in &chunk.ladders {
                let p = rail.foot;
                out.push(Thing { kind: "ladder", id: format!("ladder_{:.0}_{:.0}", p.x, p.z), at: p });
            }
            for t in &chunk.trees {
                if ctx.world.trees.is_prop_felled(*c, t.index) {
                    continue;
                }
                out.push(Thing { kind: "tree", id: game::tree_id(*c, t.index), at: t.position });
            }
        }
    }
    for part in ctx.play.build_mode.base.parts.iter().filter(|p| p.part == "wall_door") {
        out.push(Thing { kind: "door", id: format!("door_{}", part.id), at: part.position });
    }
    out
}

/// Nearest things within `radius` m: `OK near <n> (r <radius> m)` then `kind id dist height`.
pub fn near(ctx: &Ctx, radius: f32, kind: Option<&str>) -> String {
    let p: Vec3 = ctx.actors.player;
    let mut found: Vec<(f32, String)> = things(ctx)
        .into_iter()
        .filter(|t| kind.is_none_or(|k| k == t.kind))
        .filter_map(|t| {
            let dist = p.distance(t.at);
            if dist > radius {
                return None;
            }
            let height = t.at.y - ctx.world.height(t.at.x, t.at.z);
            Some((dist, format!("{} {} {dist:.1} m h {height:.1} m", t.kind, t.id)))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    if found.is_empty() {
        return format!("OK near 0 (r {radius:.0} m)");
    }
    let lines: Vec<String> = found.into_iter().take(MAX_LINES).map(|(_, l)| l).collect();
    format!("OK near {} (r {radius:.0} m)\n{}", lines.len(), lines.join("\n"))
}
