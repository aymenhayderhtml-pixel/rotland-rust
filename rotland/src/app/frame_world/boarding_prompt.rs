//! R84 boarding and repair at base doors, windows and barricades: the E prompt, the timed boarding
//! job (progress shown in the prompt), E on a damaged part to repair with wood, and Shift+E to take
//! a board off. Texts and numbers come from `data/breaching.json`.

use engine::Input;
use game::building::{BaseState, breach::{
    board_up, fill, max_hp, remove_board, repair_with_wood, BoardingJob, BreachConfig, BreachError,
}};
use glam::{Vec2, Vec3};
use winit::keyboard::KeyCode;

use super::super::state::{PlaySide, UiState};
use super::focus::Focus;

/// The breakable base part (door, window, barricade) in reach and in front of the player.
fn part_in_front(base: &BaseState, cfg: &BreachConfig, ppos: Vec3, facing: Vec3) -> Option<(u32, String)> {
    let facing_xz = Vec2::new(facing.x, facing.z).normalize_or_zero();
    let mut best: Option<(f32, u32, String)> = None;
    for part in &base.parts {
        if cfg.kind_mult(&part.part).is_none() {
            continue;
        }
        let to = Vec2::new(part.position.x - ppos.x, part.position.z - ppos.z);
        let dist = to.length();
        if dist <= 0.0 || dist > cfg.reach_m || facing_xz.dot(to / dist) < cfg.facing_dot {
            continue;
        }
        if best.as_ref().is_none_or(|b| dist < b.0) {
            best = Some((dist, part.id, part.part.clone()));
        }
    }
    best.map(|(_, id, kind)| (id, kind))
}

/// Runs the breaching step for this frame. The settings are taken out of `play` while it runs.
pub(super) fn boarding_block(dt: f32, input: &Input, play: &mut PlaySide, ui: &mut UiState, focus: &mut Focus) {
    let Some(cfg) = play.breach.cfg.take() else {
        return;
    };
    if !ui.screen_open() {
        if play.breach.job.is_some() {
            progress_job(dt, &cfg, play, ui, focus);
        } else {
            target_step(input, &cfg, play, ui, focus);
        }
    }
    play.breach.cfg = Some(cfg);
}

/// Advances the boarding job; cancels it when the player walks away from the part.
fn progress_job(dt: f32, cfg: &BreachConfig, play: &mut PlaySide, ui: &mut UiState, focus: &Focus) {
    let Some(mut job) = play.breach.job else {
        return;
    };
    let Some(part) = play.build_mode.base.get(job.part_id) else {
        play.breach.job = None;
        return;
    };
    let name = cfg.part_name(&part.part).to_string();
    let far = Vec2::new(part.position.x - focus.ppos.x, part.position.z - focus.ppos.z).length() > cfg.reach_m;
    if far {
        play.breach.job = None;
        return;
    }
    ui.e_used = true;
    if !job.advance(dt) {
        play.breach.job = Some(job);
        if let Some(ps) = play.play.as_mut() {
            ps.set_prompt(fill(cfg.text("boarding"), &[("part", name), ("percent", job.percent().to_string())]));
        }
        return;
    }
    play.breach.job = None;
    let Some(ps) = play.play.as_mut() else {
        return;
    };
    let wood = ps.inventory.count("wood");
    match board_up(&mut play.build_mode.base, &play.build_mode.config, cfg, job.part_id, wood) {
        Ok(out) => {
            ps.inventory.remove("wood", out.wood_used);
            ps.hotbar.on_inventory_changed(&ps.inventory);
            let max = cfg.max_boards;
            ps.show_toast(fill(
                cfg.text("boarded"),
                &[("part", name), ("boards", out.boards.to_string()), ("max", max.to_string())],
            ));
        }
        Err(_) => ps.show_toast(fill(cfg.text("needWood"), &[("part", name), ("cost", cfg.board_wood.to_string()), ("wood", wood.to_string())])),
    }
}

/// Shows the prompt for the breakable part in front and acts on E (board, repair) or Shift+E (unboard).
fn target_step(input: &Input, cfg: &BreachConfig, play: &mut PlaySide, ui: &mut UiState, focus: &Focus) {
    let Some(ps) = play.play.as_mut() else {
        return;
    };
    if ui.e_used
        || ps.picked_up
        || focus.npc.is_some()
        || focus.shopkeeper.is_some()
        || focus.car_prompt.is_some()
        || focus.corpse_prompt.is_some()
        || ps.has_prompt()
    {
        return;
    }
    let Some((id, kind)) = part_in_front(&play.build_mode.base, cfg, focus.ppos, focus.facing) else {
        return;
    };
    let Some(part) = play.build_mode.base.get(id) else {
        return;
    };
    let (boards, door_open, hp) = (part.boards, part.door_open, part.hp);
    let max = max_hp(part.max_hp(&play.build_mode.config), boards, cfg);
    let name = cfg.part_name(&kind).to_string();
    let wood = ps.inventory.count("wood");
    let shift = input.held(KeyCode::ShiftLeft);
    let pressed = focus.pressed;
    let counts = |boards: u32| vec![("part", name.clone()), ("boards", boards.to_string()), ("max", cfg.max_boards.to_string())];

    // v3.1 J3: E on a door with no boards opens or closes it; Shift+E boards it up (below)
    if kind == "wall_door" && boards == 0 && !shift {
        ps.set_prompt(if door_open { "[E] Close the door  ([Shift+E] Board it up)" } else { "[E] Open the door  ([Shift+E] Board it up)" }.to_string());
        if pressed {
            ui.e_used = true;
            let open = play.build_mode.base.toggle_door(id);
            ps.show_toast(if open { "Door opened" } else { "Door closed" }.to_string());
        }
        return;
    }

    if cfg.is_boardable(&kind) && boards < cfg.max_boards {
        if shift && boards > 0 {
            ps.set_prompt(fill(cfg.text("unboardHint"), &counts(boards)));
            if pressed {
                ui.e_used = true;
                if remove_board(&mut play.build_mode.base, &play.build_mode.config, cfg, id).is_some() {
                    ps.inventory.add("wood", cfg.board_wood);
                    ps.hotbar.on_inventory_changed(&ps.inventory);
                    let left = play.build_mode.base.get(id).map_or(0, |p| p.boards);
                    ps.show_toast(fill(cfg.text("unboarded"), &counts(left)));
                }
            }
            return;
        }
        if door_open {
            ps.set_prompt(cfg.text("doorOpen").to_string());
        } else if wood < cfg.board_wood {
            let mut c = counts(boards);
            c.push(("cost", cfg.board_wood.to_string()));
            c.push(("wood", wood.to_string()));
            ps.set_prompt(fill(cfg.text("needWood"), &c));
        } else {
            let mut c = counts(boards);
            c.push(("wood", wood.to_string()));
            ps.set_prompt(fill(cfg.text("board"), &c));
            if pressed {
                ui.e_used = true;
                play.breach.job = Some(BoardingJob::start(id, cfg.board_seconds));
            }
        }
        return;
    }
    if hp >= max {
        return;
    }
    let repair_text = |wood: u32| {
        let c = vec![("part", name.clone()), ("hp", format!("{hp:.0}")), ("max", format!("{max:.0}")), ("wood", wood.to_string())];
        if wood > 0 { fill(cfg.text("repair"), &c) } else { fill(cfg.text("repairNeedWood"), &c) }
    };
    ps.set_prompt(repair_text(wood));
    if pressed {
        ui.e_used = true;
        match repair_with_wood(&mut play.build_mode.base, &play.build_mode.config, cfg, id, wood) {
            Ok(out) => {
                ps.inventory.remove("wood", out.wood_used);
                ps.hotbar.on_inventory_changed(&ps.inventory);
                let now = play.build_mode.base.get(id).map_or(hp, |p| p.hp);
                ps.show_toast(fill(
                    cfg.text("repaired"),
                    &[("part", name.clone()), ("hp", format!("{:.0}", now - hp))],
                ));
            }
            Err(BreachError::NeedWood { .. }) => ps.set_prompt(repair_text(0)),
            Err(_) => {}
        }
    }
}
