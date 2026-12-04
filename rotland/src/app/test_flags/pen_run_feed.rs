//! R59-08: feeds the scripted `--pen-run=horse|dog` check once per frame. Reads the camp night, the
//! animal's place (in its pen or not) and its health. It changes no game state. The judge is `pen_run.rs`.

use super::pen_run::PenRun;
use super::squad_flags::PenAnimal;
use crate::app::frame_pens::{pen_box, pen_places};
use crate::app::state::{ActorsState, PlaySide, WorldState};
use world::camp_layout::PenPlace;

/// A bite inside the pen: the health went down since the last frame while the animal stood in its pen.
pub fn pen_bite_seen(last_hp: Option<f32>, hp: f32, inside: bool) -> bool {
    inside && last_hp.is_some_and(|prev| hp < prev)
}

/// The animal's `(inside its pen, health, max health)`, or None when there is no such animal yet.
fn animal_state(
    animal: PenAnimal,
    actors: &ActorsState,
    stable: &PenPlace,
    kennel: &PenPlace,
) -> Option<(bool, f32, f32)> {
    match animal {
        PenAnimal::Dog => {
            let dog = actors.dogs.as_ref()?.sim.dog()?;
            let max = dog.health().max();
            Some((pen_box(kennel).contains(dog.position()), dog.health().current(), max))
        }
        PenAnimal::Horse => {
            let hv = actors.horses.as_ref()?;
            let tamed = hv.sim.tamed.as_ref()?;
            let max = hv.sim.danger_cfg.max_health;
            Some((pen_box(stable).contains(tamed.position), hv.sim.danger.hp_fraction() * max, max))
        }
    }
}

/// One frame of the pen run: steps `run` with this frame's state. Does nothing without a camp.
pub fn feed(run: &mut PenRun, dt: f32, world: &WorldState, actors: &ActorsState, play: &PlaySide) {
    let Some((stable, kennel)) = pen_places(world) else {
        return;
    };
    let attack = play.play.as_ref().is_some_and(|p| p.camp.nights.attack_active());
    let Some((inside, hp, max)) = animal_state(run.animal, actors, &stable, &kennel) else {
        return;
    };
    let bitten = pen_bite_seen(run.last_hp, hp, inside);
    run.step(dt, attack, inside, bitten, hp, max);
    run.last_hp = Some(hp);
}

#[cfg(test)]
mod tests {
    use super::pen_bite_seen;

    #[test]
    fn pen_feed_bite_counts_only_inside_and_only_a_drop() {
        assert!(pen_bite_seen(Some(10.0), 9.0, true));
        assert!(!pen_bite_seen(Some(10.0), 9.0, false), "a bite outside the pen is not counted here");
        assert!(!pen_bite_seen(Some(10.0), 11.0, true), "healing is not a bite");
        assert!(!pen_bite_seen(None, 9.0, true), "no earlier frame, no drop");
    }
}
