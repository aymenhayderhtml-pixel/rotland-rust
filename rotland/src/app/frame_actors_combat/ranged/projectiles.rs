use super::phases::Ctx;
use super::super::*;

/// Steps live projectiles and applies their hit events.
pub(super) fn step_projectiles(ctx: &mut Ctx) {
    if let (Some(c), Some(z)) = (ctx.actors.combat.as_mut(), ctx.actors.zombies.as_mut())
        && !c.projectiles.is_empty()
    {
        let _projectile_draws = crate::combat::projectiles_view::projectile_instances(&c.projectiles);
        let animal_bonus = ctx
            .play
            .play
            .as_ref()
            .map_or(0.0, |pl| pl.camp.skills.get_bonus("animalDamage"));
        let mut prey = wildlife::Prey {
            zombies: z,
            animals: ctx.actors.wildlife.as_mut().map(|w| &mut w.sim),
            animal_bonus,
            horses: ctx.actors.horses.as_mut(),
            raiders: ctx.play.raiders.as_mut(),
            nests: Some(&mut ctx.play.nests),
        };
        let targets = prey.gun_targets();
        let events = c.projectiles.step(ctx.dt, |from, to| {
            game::projectiles::raycast_projectile(from, to, &targets, &ctx.world.physics)
        });
        for ev in events {
            match ev {
                game::projectiles::ProjectileEvent::HitZombie {
                    id,
                    damage,
                    headshot,
                } => {
                    c.hits += 1;
                    let dir = ctx.render.camera.forward();
                    let knockback = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero() * 2.0;
                    let dmg_info = game::DamageInfo {
                        amount: damage,
                        source: Some(1),
                        hit_point: ctx.player_pos,
                        direction: dir,
                        damage_type: "projectile".to_string(),
                        headshot,
                        leg_hit: false,
                    };
                    if prey.hit(id, dmg_info, knockback) {
                        c.kills += 1;
                    }
                    if let Some(a) = ctx.audio.as_mut() {
                        a.event("meleeHit", Some(ctx.player_pos));
                    }
                }
                game::projectiles::ProjectileEvent::HitWorld { point, pickup } => {
                    if let Some(item_id) = pickup
                        && let Some(play_state) = ctx.play.play.as_mut()
                    {
                        play_state.drop_on_ground(&item_id, 1, point);
                    }
                }
                game::projectiles::ProjectileEvent::Expired => {}
            }
        }
    }
}
