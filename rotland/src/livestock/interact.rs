//! The E actions for livestock in the world (V10 Q-B): take the animal from a caught snare,
//! put lured followers in a pen, or lure a wild animal with food in hand. Runs once per frame.

use crate::app::frame_pens::{pen_box, pen_places};
use crate::app::state::{PlaySide, WorldState};
use game::livestock::lure_in_range;
use glam::{Vec2, Vec3};

/// Reach to a caught snare, metres.
const SNARE_REACH_M: f32 = 2.5;

/// The E prompt for this frame. `consumed` means the E press was used up by it.
pub struct LivestockPrompt {
    pub text: String,
    pub dist: f32,
    pub consumed: bool,
}

enum Act {
    Collect(usize),
    Pen,
    Lure(usize),
}

/// Moves the wild animals, spawns them once, and returns the E prompt (and does the E action).
pub fn world_frame(dt: f32, world: &WorldState, play: &mut PlaySide, ppos: Vec3, pressed: bool) -> Option<LivestockPrompt> {
    let p2 = Vec2::new(ppos.x, ppos.z);
    let centres: Vec<Vec2> = world
        .world_gen
        .as_ref()
        .map_or_else(Vec::new, |g| g.settlements().iter().map(|s| Vec2::new(s.center.x, s.center.z)).collect());
    let held = play.play.as_ref().and_then(|p| p.hotbar.selected_item().map(str::to_string));
    let livestock = &mut play.livestock;
    livestock.ensure_ready();
    livestock.spawn_wild_once(&centres);
    livestock.step_wild(dt, p2);

    // Priority: snare, then pen, then lure.
    let mut best: Option<(Act, String, f32)> = None;
    let snare = livestock
        .snare_spots()
        .into_iter()
        .filter(|(_, at, caught)| *caught && at.distance(p2) <= SNARE_REACH_M)
        .min_by(|a, b| a.1.distance(p2).total_cmp(&b.1.distance(p2)));
    if let Some((idx, at, _)) = snare {
        best = Some((Act::Collect(idx), "E: take the animal from the snare".to_string(), at.distance(p2)));
    }
    if best.is_none()
        && livestock.wild().iter().any(|a| a.following)
        && let Some((a, b)) = pen_places(world)
        && (pen_box(&a).contains(ppos) || pen_box(&b).contains(ppos))
    {
        best = Some((Act::Pen, "E: put the followers in the pen".to_string(), 0.0));
    }
    if best.is_none()
        && let Some(food) = held.as_deref()
    {
        let range = livestock.lure_range_m();
        let pick = livestock
            .wild()
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                !a.following && lure_in_range(a.pos.distance(p2), range) && livestock.wild_takes_feed(&a.species, food)
            })
            .min_by(|a, b| a.1.pos.distance(p2).total_cmp(&b.1.pos.distance(p2)));
        if let Some((idx, a)) = pick {
            let text = format!("E: lure the {} with {}", a.species, food);
            best = Some((Act::Lure(idx), text, a.pos.distance(p2)));
        }
    }

    let (act, text, dist) = best?;
    let consumed = pressed;
    if pressed {
        let ps = play.play.as_mut();
        match act {
            Act::Collect(idx) => {
                if livestock.collect_snare(idx) {
                    let item = livestock.catch_item();
                    if let Some(p) = ps {
                        p.inventory.add(&item, 1);
                        p.show_toast(format!("Snare caught an animal: {item} in the bag"));
                    }
                }
            }
            Act::Pen => {
                let mut moved = Vec::new();
                livestock.wild_mut().retain(|a| {
                    if a.following {
                        moved.push(a.species.clone());
                        false
                    } else {
                        true
                    }
                });
                let n = moved.iter().filter(|sp| livestock.add_animal(sp)).count();
                if let Some(p) = ps {
                    p.show_toast(format!("{n} animal(s) went into the pen"));
                }
            }
            Act::Lure(idx) => {
                if let Some(a) = livestock.wild_mut().get_mut(idx) {
                    a.following = true;
                }
                if let Some(p) = ps {
                    p.show_toast(text.clone());
                }
            }
        }
    }
    Some(LivestockPrompt { text, dist, consumed })
}
