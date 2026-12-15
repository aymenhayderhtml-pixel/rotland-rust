//! Zombies must have a finite position.

use super::Ctx;

pub fn check(ctx: &Ctx) -> Vec<String> {
    let Some(zombies) = ctx.actors.zombies.as_ref() else { return Vec::new() };
    zombies
        .list
        .iter()
        .filter(|z| !z.position.is_finite())
        .take(5)
        .map(|z| format!("zombie {} ({}) has a NaN position", z.id, z.kind))
        .collect()
}
