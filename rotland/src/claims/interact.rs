//! The safehouse prompts at a claim: bed (sleep and save), chest (storage) and flag
//! (board up with E, take a board off with Shift+E). Boarding reuses the breaching job
//! and the numbers from data/breaching.json.

use game::claims::{BoardRules, ClaimsConfig};
use game::items::{Hotbar, Inventory};
use glam::Vec3;

use super::{ClaimEffect, ClaimPrompt, ClaimsPlay};

/// What the player stands in front of at a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Flag,
    Chest,
    Bed,
}

impl ClaimsPlay {
    /// Shows the nearest safehouse prompt and handles E (or Shift+E for boards).
    #[allow(clippy::too_many_arguments)]
    pub fn interact_tick(
        &mut self,
        dt: f32,
        player: Vec3,
        pressed: bool,
        shift: bool,
        boards: BoardRules,
        inventory: &mut Inventory,
        hotbar: &mut Hotbar,
    ) -> Option<ClaimPrompt> {
        let cfg = self.cfg.clone()?;
        let (id, spot, distance) = self.nearest_spot(player, &cfg)?;
        // Walking away from the flag cancels a half-done boarding.
        if self.job.is_some_and(|job| job.part_id != id || spot != Spot::Flag) {
            self.job = None;
        }
        match spot {
            Spot::Chest => Some(ClaimPrompt {
                text: cfg.prompts.storage.clone(),
                distance,
                effect: pressed.then_some(ClaimEffect::OpenStorage),
                consumed: pressed,
            }),
            Spot::Bed => Some(ClaimPrompt {
                text: cfg.prompts.sleep.clone(),
                distance,
                effect: pressed.then_some(ClaimEffect::Slept { hour: cfg.sleep_hour }),
                consumed: pressed,
            }),
            Spot::Flag => self.flag_tick(dt, id, distance, pressed, shift, boards, &cfg, inventory, hotbar),
        }
    }

    /// The nearest claim spot in reach: (claim id, spot, distance).
    fn nearest_spot(&self, player: Vec3, cfg: &ClaimsConfig) -> Option<(u32, Spot, f32)> {
        let mut best: Option<(u32, Spot, f32)> = None;
        for claim in self.state.list() {
            let at = claim.position();
            let spots = [
                (Spot::Flag, at),
                (Spot::Chest, at + Vec3::new(cfg.chest_offset_m, 0.0, 0.0)),
                (Spot::Bed, at - Vec3::new(cfg.bed_offset_m, 0.0, 0.0)),
            ];
            for (spot, pos) in spots {
                let d = pos.distance(player);
                if d <= cfg.interact_range_m && best.is_none_or(|b| d < b.2) {
                    best = Some((claim.id, spot, d));
                }
            }
        }
        best
    }

    /// The flag: boarding progress, board up, or take a board off.
    #[allow(clippy::too_many_arguments)]
    fn flag_tick(
        &mut self,
        dt: f32,
        id: u32,
        distance: f32,
        pressed: bool,
        shift: bool,
        boards: BoardRules,
        cfg: &ClaimsConfig,
        inventory: &mut Inventory,
        hotbar: &mut Hotbar,
    ) -> Option<ClaimPrompt> {
        // A boarding job runs to its end while the player stands at the flag.
        if let Some(mut job) = self.job {
            if !job.advance(dt) {
                self.job = Some(job);
                return Some(ClaimPrompt {
                    text: Self::fill(&cfg.prompts.boarding, &[("percent", job.percent().to_string())]),
                    distance,
                    effect: None,
                    consumed: true,
                });
            }
            self.job = None;
            let wood = inventory.count("wood");
            if wood >= boards.board_wood && self.state.add_board(id, boards.max_boards) {
                inventory.remove("wood", boards.board_wood);
                hotbar.on_inventory_changed(inventory);
            }
            let count = self.state.get(id).map_or(0, |c| c.boards);
            return Some(ClaimPrompt {
                text: Self::fill(
                    &cfg.prompts.boarded,
                    &[("boards", count.to_string()), ("max", boards.max_boards.to_string())],
                ),
                distance,
                effect: None,
                consumed: true,
            });
        }
        let count = self.state.get(id)?.boards;
        if shift && count > 0 {
            let text = Self::fill(
                &cfg.prompts.unboard_hint,
                &[("boards", count.to_string()), ("max", boards.max_boards.to_string())],
            );
            if pressed {
                self.state.remove_board(id);
                inventory.add("wood", boards.board_wood);
                hotbar.on_inventory_changed(inventory);
                return Some(ClaimPrompt {
                    text: cfg.prompts.unboarded.clone(),
                    distance,
                    effect: None,
                    consumed: true,
                });
            }
            return Some(ClaimPrompt { text, distance, effect: None, consumed: false });
        }
        if count < boards.max_boards {
            let wood = inventory.count("wood");
            if wood < boards.board_wood {
                return Some(ClaimPrompt {
                    text: Self::fill(
                        &cfg.prompts.need_wood,
                        &[("cost", boards.board_wood.to_string()), ("wood", wood.to_string())],
                    ),
                    distance,
                    effect: None,
                    consumed: false,
                });
            }
            if pressed {
                self.job = Some(game::building::breach::BoardingJob::start(id, boards.board_seconds));
            }
            return Some(ClaimPrompt {
                text: Self::fill(
                    &cfg.prompts.board,
                    &[
                        ("boards", count.to_string()),
                        ("max", boards.max_boards.to_string()),
                        ("cost", boards.board_wood.to_string()),
                    ],
                ),
                distance,
                effect: None,
                consumed: pressed,
            });
        }
        Some(ClaimPrompt {
            text: Self::fill(
                &cfg.prompts.boarded,
                &[("boards", count.to_string()), ("max", boards.max_boards.to_string())],
            ),
            distance,
            effect: None,
            consumed: false,
        })
    }
}
