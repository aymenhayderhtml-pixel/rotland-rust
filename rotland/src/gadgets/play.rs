//! The gadget runtime (V10 W6 C4): using the items, throwing on the grenade arc, placing
//! traps and C4, and the per-frame step. Rules are in `game_world::gadgets`.

use engine::Input;
use engine::render::SpotLight;
use game::gadgets::{GadgetKindDef, Gadgets, GadgetsConfigData};
use glam::Vec3;
use winit::event::MouseButton;

use crate::app::state::{ActorsState, PlaySide, RenderState, WorldState};

/// How many points the throw preview has.
const ARC_STEPS: usize = 24;
/// Seconds between two preview points.
const ARC_STEP_DT: f32 = 0.08;

/// The gadget runtime: the pure gadget state, the loaded numbers, the throw aim and the lights.
#[derive(Default)]
pub struct GadgetsPlay {
    pub gadgets: Gadgets,
    /// Flare lights of this frame (filled by the gadget step).
    pub lights: Vec<SpotLight>,
    /// Aiming a throw with the left mouse button held.
    pub aiming: bool,
    pub arc_points: Vec<Vec3>,
    /// The gadget numbers, read once from data/gadgets.json.
    pub(crate) cfg: Option<GadgetsConfigData>,
    /// A throwable waiting for its arc and release.
    pending_throw: Option<String>,
    /// A bear trap or C4 waiting to be put on the ground.
    pending_place: Option<String>,
    /// The detonator was used this frame.
    pending_detonate: bool,
    /// True while a smoke cloud covers the player (set by the gadget step).
    pub(crate) smoke_on_player: bool,
}

impl GadgetsPlay {
    /// The gadget numbers, read once from data/gadgets.json.
    pub fn config(&mut self) -> Option<&GadgetsConfigData> {
        if self.cfg.is_none() {
            match GadgetsConfigData::from_repo() {
                Ok(cfg) => self.cfg = Some(cfg),
                Err(e) => {
                    log::warn!("gadgets: {e}; no gadgets");
                    return None;
                }
            }
        }
        self.cfg.as_ref()
    }

    /// An item was used from the bag or hotbar. Starts a throw, a placement or a detonation.
    /// Returns a message for the player, if any.
    pub fn begin_use(&mut self, item: &str, inventory: &mut game::Inventory) -> Option<String> {
        let cfg = self.config()?.clone();
        let (kind, def) = cfg.kind_for_item(item)?;
        let (kind, def) = (kind.to_string(), def.clone());
        match def.effect {
            game::gadgets::GadgetEffect::Smoke
            | game::gadgets::GadgetEffect::Flare
            | game::gadgets::GadgetEffect::Decoy => {
                if !inventory.has(item, 1) {
                    return None;
                }
                self.pending_throw = Some(kind);
                Some(format!(
                    "{}: hold left mouse to aim, release to throw",
                    def.name
                ))
            }
            game::gadgets::GadgetEffect::BearTrap | game::gadgets::GadgetEffect::C4 => {
                if !inventory.has(item, 1) {
                    return None;
                }
                self.pending_place = Some(kind);
                Some(format!("{} ready", def.name))
            }
            game::gadgets::GadgetEffect::Detonator => {
                self.pending_detonate = true;
                Some(if self.gadgets.has_c4() {
                    "Detonating C4!".to_string()
                } else {
                    "No C4 placed".to_string()
                })
            }
        }
    }

    /// How much the smoke hides the player this frame (0 = blind in smoke, 1 = clear).
    pub fn sight_factor(&self) -> f32 {
        if self.smoke_on_player { 0.0 } else { 1.0 }
    }

    /// Steps the gadgets: places, throws, flies and applies the effects.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        input: &Input,
        dt: f32,
        render: &mut RenderState,
        world: &WorldState,
        actors: &mut ActorsState,
        play: &mut PlaySide,
        audio: &mut Option<audio::Audio>,
    ) {
        let Some(cfg) = self.config().cloned() else {
            return;
        };
        self.place_pending(&cfg, world, actors, play);
        if self.pending_detonate {
            self.pending_detonate = false;
            let events = self.gadgets.detonate_all(&cfg);
            for event in events {
                self.apply_event(event, render, world, actors, audio);
            }
        }
        self.aim_and_throw(&cfg, input, render, actors, play, audio);
        self.step_flying(&cfg, dt, world);
        self.tick_effects(&cfg, dt, render, world, actors, audio);
    }

    /// Puts a waiting bear trap or C4 charge on the ground in front of the player.
    fn place_pending(
        &mut self,
        cfg: &GadgetsConfigData,
        world: &WorldState,
        actors: &ActorsState,
        play: &mut PlaySide,
    ) {
        let Some(kind) = self.pending_place.take() else {
            return;
        };
        let Some(def) = cfg.kinds.get(&kind).cloned() else {
            return;
        };
        let Some(p) = actors.player_ctrl.as_ref() else {
            return;
        };
        let facing = game::yaw_forward(p.yaw);
        let spot = p.position + facing * 1.6;
        let ground = world
            .physics
            .raycast(spot + Vec3::Y * 3.0, Vec3::NEG_Y, 6.0)
            .map_or(spot, |h| h.point + Vec3::Y * 0.02);
        let removed = play.play.as_mut().is_some_and(|pl| {
            let ok = pl.inventory.remove(&def.item, 1);
            if ok {
                pl.hotbar.on_inventory_changed(&pl.inventory);
            }
            ok
        });
        if !removed {
            return;
        }
        self.gadgets.activate(&kind, &def, ground, p.yaw);
        if let Some(play_state) = play.play.as_mut() {
            play_state.show_toast(format!("{} placed", def.name));
        }
    }

    /// Aims a throwable with the left mouse button and throws it on release (the grenade arc).
    fn aim_and_throw(
        &mut self,
        cfg: &GadgetsConfigData,
        input: &Input,
        render: &RenderState,
        actors: &ActorsState,
        play: &mut PlaySide,
        audio: &mut Option<audio::Audio>,
    ) {
        let Some(kind) = self.pending_throw.clone() else {
            self.aiming = false;
            self.arc_points.clear();
            return;
        };
        let Some(def): Option<GadgetKindDef> = cfg.kinds.get(&kind).cloned() else {
            self.pending_throw = None;
            return;
        };
        let count = play
            .play
            .as_ref()
            .map_or(0, |pl| pl.inventory.count(&def.item));
        if count == 0 {
            self.pending_throw = None;
            self.aiming = false;
            self.arc_points.clear();
            return;
        }
        let origin = render.camera.position + render.camera.forward() * 0.6;
        let vel = render.camera.forward().normalize_or_zero() * cfg.throw_speed;
        if input.mouse_held(MouseButton::Left) {
            self.aiming = true;
            self.arc_points = game::grenade::compute_arc_points(
                origin,
                vel,
                cfg.gravity,
                ARC_STEPS,
                ARC_STEP_DT,
            );
            return;
        }
        if !self.aiming {
            return;
        }
        self.aiming = false;
        self.arc_points.clear();
        let removed = play.play.as_mut().is_some_and(|pl| {
            let ok = pl.inventory.remove(&def.item, 1);
            if ok {
                pl.hotbar.on_inventory_changed(&pl.inventory);
            }
            ok
        });
        if !removed {
            return;
        }
        self.gadgets.throw(
            &kind,
            game::grenade::ActiveGrenade {
                position: origin,
                velocity: vel,
                fuse_remaining: def.fuse_s,
                bounced: false,
            },
        );
        self.pending_throw = None;
        if let (Some(a), Some(p)) = (audio.as_mut(), actors.player_ctrl.as_ref()) {
            a.event("throw", Some(p.position));
        }
    }

    /// Steps the thrown gadgets and lands the ones whose fuse ended.
    fn step_flying(&mut self, cfg: &GadgetsConfigData, dt: f32, world: &WorldState) {
        self.gadgets.step_throws(cfg, dt, |orig, dir, dist| {
            world.physics.raycast(orig, dir, dist).map(|h| (h.point, h.normal))
        });
    }
}
