//! Hired teammates in the world (R23-N5): they walk with the player, guard the camp and fight. Each frame this
//! keeps the squad in step with the guild, moves and fights them, lets zombies hit back, and draws the party
//! panel and name tags. The pure rules live in game::guild::companion.

use std::collections::HashMap;

use game::guild::companion::{
    CompanionConfig, CompanionContext, CompanionDraw, CompanionEvent, CompanionSquad,
    CompanionTarget, CompanionWorld,
};
use game::guild::companion::order_keys::order_label;
use game::guild::GuildRecruit;
use game::{plan_npc_anim, DamageInfo, NpcAnimInput, NpcAnimRole, NpcAnimTrack, TeamAnimConfig};
use glam::{Vec2, Vec3};
use physics::{CharacterMover, PhysicsWorld};

pub use super::frame_team_view::draw_hud;
use super::state::PlaySide;
use crate::companion_model::{model_for_role, CompanionModels};
use crate::hud::{Hud, NotificationKind};
use crate::zombies::Zombies;

mod update;

/// Same capsule the dogs walk with (new: DECISIONS 2026-11-23, copied from game/src/dogs/manager.rs).
pub(crate) const BODY_RADIUS: f32 = 0.3; // new: DECISIONS 2026-11-23
pub(crate) const BODY_HEIGHT: f32 = 0.8; // new: DECISIONS 2026-11-23
/// Shortest zombie attack cooldown used to turn a hit into damage per second.
const MIN_ATTACK_COOLDOWN: f32 = 0.1; // new: DECISIONS 2026-11-23

/// Active reviver tracking while the player is downed.
pub(super) struct ReviverState {
    pub(super) id: String,
    pub(super) position: Vec3,
    pub(super) yaw: f32,
}

/// One teammate as drawn this frame: the runtime snapshot plus its model, role, and motion.
pub struct TeamFigure {
    pub draw: CompanionDraw,
    pub model: &'static str,
    pub order_label: &'static str,
    pub anim_role: NpcAnimRole,
    pub velocity: Vec3,
    pub just_hit: bool,
    pub reviving: bool,
    pub distance_to_player: f32,
}

/// Reused buffers and the guild key the squad was last synced with (kept in PlaySide, so frames do not allocate).
#[derive(Default)]
pub struct TeamScratch {
    /// Hired recruits and camp point the squad was last synced with.
    key: Option<(Vec<GuildRecruit>, Vec3)>,
    targets: Vec<CompanionTarget>,
    names: Vec<(String, Vec3)>,
    events: Vec<CompanionEvent>,
    pub(super) prev_positions: HashMap<String, Vec3>,
    prev_health: HashMap<String, f32>,
    anim_tracks: HashMap<String, NpcAnimTrack>,
    /// Teammates drawn this frame, filled by `update`.
    pub figures: Vec<TeamFigure>,
    /// Selected Follow teammate walking to / reviving the downed player.
    pub(super) reviver: Option<ReviverState>,
    /// True once the selected Follow teammate has reached the downed player and is reviving.
    pub reviving_player: bool,
    /// R59: the downed recruit the player is holding E on, with seconds held so far.
    pub recruit_revive: Option<(String, f32)>,
    /// R91: world context passed into smart companion AI each frame.
    pub player_health_frac: f32,
    pub is_night: bool,
    pub is_storm: bool,
    pub is_rain: bool,
}

impl TeamScratch {
    /// Forgets the synced state so the next frame rebuilds the squad from the guild.
    pub fn reset(&mut self) {
        self.key = None;
        self.prev_positions.clear();
        self.prev_health.clear();
        self.anim_tracks.clear();
        self.figures.clear();
        self.reviver = None;
        self.reviving_player = false;
    }

    /// Re-syncs the squad only when the hired recruits (or their orders) or the camp point changed.
    fn sync_if_changed(&mut self, squad: &mut CompanionSquad, hired: &[GuildRecruit], camp: Vec3) {
        let same = self
            .key
            .as_ref()
            .is_some_and(|(h, c)| h.as_slice() == hired && *c == camp);
        if !same {
            squad.sync(hired, camp);
            self.key = Some((hired.to_vec(), camp));
        }
    }
}

/// What the teammates need to know about the world this frame.
pub struct TeamFrame {
    pub dt: f32,
    pub player: Vec3,
    pub player_yaw: f32,
    pub camp: Option<Vec3>,
    pub player_downed: bool,
    pub teammate_range: f32,
}

/// Loads the teammate tuning. A failure logs a warning and turns the feature off (never a crash).
pub fn load_squad() -> Option<CompanionSquad> {
    match CompanionConfig::from_repo() {
        Ok(cfg) => Some(CompanionSquad::new(cfg)),
        Err(e) => {
            log::warn!("data/companions.json not loaded, teammates off: {e}");
            None
        }
    }
}

/// The first settlement's centre: where teammates guard and wait.
pub fn camp_point(world_gen: Option<&world::WorldGenerator>) -> Option<Vec3> {
    world_gen.and_then(|g| g.settlements().first().map(|s| s.center))
}

/// A new world or a loaded save: a fresh squad, synced from the guild (with saved health) on the next frame.
pub fn reset(side: &mut PlaySide) {
    side.companions = load_squad();
    side.team.reset();
}

/// Before a save: copies each teammate's health onto its recruit. `saved_health` never returns 0.
pub fn write_health_back(side: &mut PlaySide) {
    let (Some(squad), Some(pl)) = (side.companions.as_ref(), side.play.as_mut()) else {
        return;
    };
    for recruit in pl.camp.guild.manager_mut().recruits_mut().hired.iter_mut() {
        if let Some(hp) = squad.saved_health(&recruit.id) {
            recruit.health = hp;
        }
    }
}

/// Morning rollover: downed teammates get back up at camp with part of their health.
pub fn on_morning(
    companions: &mut Option<CompanionSquad>,
    team: &mut TeamScratch,
    camp: Option<Vec3>,
    hud: &mut Hud,
) {
    let (Some(squad), Some(camp)) = (companions.as_mut(), camp) else {
        return;
    };
    squad.on_morning(camp, &mut team.events);
    for ev in team.events.drain(..) {
        announce(ev, hud);
    }
}

/// Once a frame from the simulation: sync with the guild, move and fight, zombies hit back, and animate.
pub fn update(
    frame: &TeamFrame,
    z: &mut Zombies,
    physics: &PhysicsWorld,
    nav: &dyn game::nav::NavQuery,
    side: &mut PlaySide,
    hud: &mut Hud,
    models: Option<&mut CompanionModels>,
) {
    let PlaySide { play: play_state, companions, team, .. } = side;
    let (Some(squad), Some(pl), Some(camp)) = (companions.as_mut(), play_state.as_mut(), frame.camp) else {
        team.figures.clear();
        team.reviver = None;
        team.reviving_player = false;
        return;
    };
    let hired = pl.camp.guild.manager().recruits().hired();
    team.sync_if_changed(squad, hired, camp);
    squad.set_guard_anchor(pl.camp.nights.guard_anchor());

    let mover = CharacterMover::new(BODY_RADIUS, BODY_HEIGHT);
    let dt = frame.dt;
    update::tick_squad(squad, z, frame, camp, team, nav, physics);
    update::apply_zombie_attacks(squad, z, team, frame.dt);
    update::announce_events(z, team, hud, &mut pl.camp.factions, &pl.camp.factions_config);

    let anim_cfg = TeamAnimConfig::load_shared();
    update::update_figures(squad, hired, frame, team, anim_cfg);
    super::frame_team_revive::step_player_revive(frame, hired, &mover, physics, anim_cfg, team);
    team.prev_positions.retain(|id, _| team.figures.iter().any(|f| f.draw.id == *id));
    team.prev_health.retain(|id, _| team.figures.iter().any(|f| f.draw.id == *id));
    team.anim_tracks.retain(|id, _| team.figures.iter().any(|f| f.draw.id == *id));
    if let Some(m) = models {
        m.advance(dt, &team.figures);
    }
}

/// Ground and wall check for one teammate step: slides along walls, then sits on the ground below it.
pub(crate) fn move_teammate(
    mover: &CharacterMover,
    physics: &PhysicsWorld,
    from: Vec3,
    step: Vec3,
    dt: f32,
) -> Vec3 {
    let moved = if dt > 0.0 {
        mover.move_and_slide(physics, from, step / dt, dt).position
    } else {
        from
    };
    match physics.ground_height(moved.x, moved.z) {
        Some(y) => Vec3::new(moved.x, y, moved.z),
        None => moved,
    }
}

/// Tells the player about teammates going down or getting back up.
fn announce(ev: CompanionEvent, hud: &mut Hud) {
    match ev {
        CompanionEvent::Downed { companion } => {
            hud.notify(format!("{companion} is down until morning"), NotificationKind::Warning);
        }
        CompanionEvent::Recovered { companion } => {
            hud.notify(format!("{companion} is back on their feet"), NotificationKind::Info);
        }
        CompanionEvent::Hit { .. } => {}
        CompanionEvent::Revived { .. } => {}
        CompanionEvent::Spoke { .. } => {}
    }
}

pub(super) fn planar_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}
