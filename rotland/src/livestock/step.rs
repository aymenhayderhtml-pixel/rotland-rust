//! The per-frame livestock step (V10 Z7): loads the numbers once, runs the game hours since the
//! last frame through the snares and the pen, and puts the products in the bag.

use crate::app::state::PlaySide;

/// Steps the livestock. Wired in `app/frame_sim.rs`.
pub fn step(play: &mut PlaySide) {
    let now = play.clock.elapsed_hours;
    let livestock = &mut play.livestock;
    livestock.ensure_ready();
    let hours = livestock.hours_since(now);
    if hours > 0.0 {
        livestock.advance_hours(hours as f32);
    }
    let products = livestock.take_products();
    let catches = livestock.take_catches();
    if products.is_empty() && catches == 0 {
        return;
    }
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    for (item, count) in products {
        // Eggs and milk go in the bag; what does not fit is said out loud, not lost silently.
        let left = play_state.inventory.add(&item, count);
        let text = if left == 0 {
            format!("Pen made {count} {item}")
        } else {
            format!("Pen made {count} {item}, bag full ({left} left in the pen)")
        };
        play_state.show_toast(text);
    }
    if catches > 0 {
        play_state.show_toast(format!("Snare caught {catches} rabbit(s)"));
    }
}
