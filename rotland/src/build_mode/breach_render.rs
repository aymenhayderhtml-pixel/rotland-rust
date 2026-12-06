//! R84 visuals on base parts: boards nailed over a window or door, and loose or bent boards on a
//! damaged one. Boards reuse the plank model, scaled and turned into place (sizes in
//! `data/breaching.json`, "visual"). Boards sit inside the part's own collider, so no extra collider.

use std::f32::consts::FRAC_PI_2;

use game::building::breach::{damage_state, max_hp, BoardVisual, BreachConfig, DamageState};
use game::building::{BaseState, BuildConfig};
use glam::{Mat4, Vec3};

use crate::props::{Placed, PropLibrary};

/// The plank model used for boards.
const PLANK_MODEL: &str = "roof_plank_4";

/// Matrix for one plank at height `y` above the part's base: turned to the wall's yaw (its length
/// runs along the wall), tilted by `tilt` around its own length, and scaled to board size.
fn plank_matrix(pos: Vec3, yaw: f32, y: f32, tilt: f32, v: &BoardVisual) -> Mat4 {
    let [w, h, l] = v.plank_size;
    let scale = Vec3::new(
        v.board_thickness_m / w.max(f32::MIN_POSITIVE),
        v.board_height_m / h.max(f32::MIN_POSITIVE),
        v.board_length_m / l.max(f32::MIN_POSITIVE),
    );
    Mat4::from_translation(pos + Vec3::Y * y)
        * Mat4::from_rotation_y(yaw + FRAC_PI_2)
        * Mat4::from_rotation_z(tilt)
        * Mat4::from_scale(scale)
}

/// Adds the planks of every breakable base part to `out`: one flat board per board layer, and above
/// them a loose board when cracked or two bent boards when badly damaged.
pub fn push_breach_planks(
    base: &BaseState,
    build: &BuildConfig,
    cfg: &BreachConfig,
    device: &wgpu::Device,
    pack: &pack::ModelPack,
    library: &mut PropLibrary,
    out: &mut Vec<Placed>,
) {
    let Some(slot) = library.get(device, pack, PLANK_MODEL, true) else {
        return;
    };
    let v = &cfg.visual;
    for part in &base.parts {
        if cfg.kind_mult(&part.part).is_none() {
            continue;
        }
        let def_hp = build.get(&part.part).map_or(0.0, |d| d.hp);
        let state = damage_state(part.hp, max_hp(def_hp, part.boards, cfg), cfg);
        // Boards are stacked flat; damage planks sit above them, tilted
        let mut planks: Vec<(f32, f32)> = (0..part.boards)
            .map(|i| (v.board_base_y + v.board_step_y * i as f32, 0.0))
            .collect();
        let above = v.board_base_y + v.board_step_y * part.boards as f32;
        match state {
            DamageState::Cracked => planks.push((above, v.crack_tilt)),
            DamageState::Bent => {
                planks.push((above, v.bent_tilt));
                planks.push((above + v.board_step_y, -v.bent_tilt));
            }
            DamageState::Intact | DamageState::Broken => {}
        }
        for (y, tilt) in planks {
            out.push(Placed {
                model: slot,
                matrix: plank_matrix(part.position, part.yaw, y, tilt, v),
                centre: part.position + Vec3::Y * y,
            });
        }
    }
}
