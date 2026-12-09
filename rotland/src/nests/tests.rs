//! Wiring tests for the plague nests.

use super::FIRST_NEST_ID;

#[test]
fn nest_target_ids_do_not_meet_other_targets() {
    // Prey dispatches by id ranges, so the nest range must start above every other one.
    let other_first_ids = [
        crate::wildlife::FIRST_ANIMAL_ID,
        crate::horse_view::FIRST_HORSE_ID,
        game::raiders::FIRST_RAIDER_ID,
        crate::zombies::FIRST_ID,
    ];
    for id in other_first_ids {
        assert!(FIRST_NEST_ID > id, "nest ids ({FIRST_NEST_ID}) must start above {id}");
    }
}
