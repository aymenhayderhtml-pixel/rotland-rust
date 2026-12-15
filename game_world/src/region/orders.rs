//! Leader orders the player gives from the region map (v3 W2). Skeleton by Claude 2026-12-15;
//! W2-HOLDINGS fills `apply_order`.

use super::config::RegionConfig;
use super::state::{Caravan, RegionState};

#[derive(Clone, Debug, PartialEq)]
pub enum RegionOrder {
    /// Set a player holding's work focus ("balanced", "food", "defence", "scavenge").
    SetFocus { territory: String, focus: String },
    /// Put a camp survivor in charge of a player holding (None removes the leader).
    SetLeader { territory: String, survivor: Option<String> },
    /// Move food from one player holding to another (arrives next day).
    SendCaravan { from: String, to: String, food: f32 },
    /// v3 W3: send `size` people from a player holding on a mission ("attack", "defend", "scout") to `to`.
    SendSquad { from: String, to: String, size: u32, mission: String },
    /// v3 W3: diplomacy with a rival faction: "truce", "trade", "tribute" (pay the open demand), "war".
    Diplomacy { faction: String, action: String },
}

impl RegionState {
    /// Applies one order; Err holds a short reason the map screen can show.
    pub fn apply_order(&mut self, _cfg: &RegionConfig, order: &RegionOrder) -> Result<(), String> {
        match order {
            RegionOrder::SetFocus { territory, focus } => {
                if !matches!(focus.as_str(), "balanced" | "food" | "defence" | "scavenge") {
                    return Err("unknown focus".into());
                }
                let t = self
                    .territories
                    .iter_mut()
                    .find(|t| &t.id == territory)
                    .ok_or_else(|| "unknown place".to_string())?;
                if t.owner != "player" {
                    return Err("not your holding".into());
                }
                t.focus = focus.clone();
                Ok(())
            }
            RegionOrder::SetLeader { territory, survivor } => {
                let t = self
                    .territories
                    .iter_mut()
                    .find(|t| &t.id == territory)
                    .ok_or_else(|| "unknown place".to_string())?;
                if t.owner != "player" {
                    return Err("not your holding".into());
                }
                t.leader = survivor.clone();
                Ok(())
            }
            RegionOrder::SendCaravan { from, to, food } => {
                if from == to {
                    return Err("same holding".into());
                }
                if !food.is_finite() || *food <= 0.0 {
                    return Err("nothing to send".into());
                }
                let from_t = self
                    .territories
                    .iter()
                    .find(|t| &t.id == from)
                    .ok_or_else(|| "unknown place".to_string())?;
                if from_t.owner != "player" {
                    return Err("not your holding".into());
                }
                let to_t = self
                    .territories
                    .iter()
                    .find(|t| &t.id == to)
                    .ok_or_else(|| "unknown place".to_string())?;
                if to_t.owner != "player" {
                    return Err("not your holding".into());
                }
                if from_t.food + 1e-4 < *food {
                    return Err("not enough food".into());
                }
                let from_t = self
                    .territories
                    .iter_mut()
                    .find(|t| &t.id == from)
                    .ok_or_else(|| "unknown place".to_string())?;
                from_t.food = (from_t.food - *food).max(0.0);
                self.caravans.push(Caravan { from: from.clone(), to: to.clone(), food: *food });
                Ok(())
            }
            // Skeleton by Claude 2026-12-15: W3-SQUADS and W3-RIVALS replace these two arms.
            RegionOrder::SendSquad { from, to, size, mission } => {
                super::squads::send_squad(self, _cfg, from, to, *size, mission)
            }
            RegionOrder::Diplomacy { faction, action } => {
                super::rivals::apply_diplomacy(self, _cfg, faction, action)
            }
        }
    }
}
