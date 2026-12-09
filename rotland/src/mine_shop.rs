//! Play-side mine entrance ore shop (MINE-6): stall props, proximity interact, UI bridge, save key.

use std::collections::HashMap;

use game::economy::{MineShopConfig, MineStock};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use rotland_ui::shop_ui::{MineShopAction, MineShopBuyRow, MineShopOreRow, MineShopView};
use world::WorldGenerator;
use world::mine::MineSite;

use crate::gunsmith_play::GunsmithWorld;
use crate::hud::Hud;
use crate::play::PlayState;

/// Save key for the mine entrance shop stock (`systems.extra`).
pub const SAVE_KEY: &str = "mine_shop";

// new: DECISIONS 2026-12-09 (box collider half-extents for clutter stall models without mesh colliders)
const TABLE_HALF_EXTENTS: [f32; 3] = [0.65, 0.45, 0.35];
const CRATES_HALF_EXTENTS: [f32; 3] = [0.82, 0.60, 0.32];
const SCENE_STAND_DISTANCE_M: f32 = 2.8;
const CLOSE_BUFFER_M: f32 = 0.5;

/// Runtime state for the ore shop stand on the mine entrance pad.
#[derive(Default)]
pub struct MineShopPlay {
    pub stock: Option<MineStock>,
    pub stand_pos: Option<Vec3>,
    stand_local: Vec3,
    stand_yaw_deg: f32,
    site: Option<MineSite>,
    pub map_pos: Option<Vec2>,
    pub map_label: String,
    pub interact_range: f32,
}

impl MineShopPlay {
    /// Loads `data/mine.json` `shop` config, restores saved stock, and computes the entrance pad spot.
    pub fn load(world_gen: Option<&WorldGenerator>, save: Option<&save::SaveFile>) -> Self {
        let cfg = match MineShopConfig::from_repo() {
            Ok(c) => c,
            Err(e) => {
                log::warn!("data/mine.json shop not loaded: {e}");
                return Self::default();
            }
        };
        let mut stock = cfg.mine_stock();
        if let Some(file) = save
            && let Some(v) = file.systems.extra.get(SAVE_KEY)
        {
            stock.from_save(v);
        }
        let stand_local = Vec3::from_array(cfg.stand_offset_m);
        let stand_yaw_deg = cfg.stand_yaw_deg;
        let interact_range = cfg.interact_range_m;
        let map_label = cfg.map_label.clone();

        let (site, stand_pos, map_pos) = match world_gen.and_then(|w| w.mine_placement().zip(Some(w))) {
            Some((placement, wg)) => {
                let w = placement.site.to_world(stand_local);
                let y = wg.height(w.x, w.z) + stand_local.y;
                let pos = Vec3::new(w.x, y, w.z);
                (Some(placement.site), Some(pos), Some(Vec2::new(pos.x, pos.z)))
            }
            None => (None, None, None),
        };

        Self {
            stock: Some(stock),
            stand_pos,
            stand_local,
            stand_yaw_deg,
            site,
            map_pos,
            map_label,
            interact_range,
        }
    }

    /// Queues the stall's prop models onto `gunsmith_world` and adds simple box colliders.
    pub fn spawn_scenery(
        &self,
        world_gen: &WorldGenerator,
        gunsmith_world: &mut GunsmithWorld,
        physics: &mut PhysicsWorld,
    ) {
        let (Some(stock), Some(site)) = (self.stock.as_ref(), self.site) else {
            return;
        };
        let stand_rad = self.stand_yaw_deg.to_radians();
        let (s, c) = stand_rad.sin_cos();
        let mut added_collider = false;
        for prop in &stock.config().props {
            let rx = prop.offset_m[0] * c + prop.offset_m[2] * s;
            let rz = -prop.offset_m[0] * s + prop.offset_m[2] * c;
            let local_pos = self.stand_local + Vec3::new(rx, prop.offset_m[1], rz);
            let w = site.to_world(local_pos);
            let y = world_gen.height(w.x, w.z) + local_pos.y;
            let pos = Vec3::new(w.x, y, w.z);
            let yaw = world_yaw_for_local_deg(&site, local_pos, self.stand_yaw_deg + prop.yaw_deg);
            gunsmith_world.queue_scenery(&prop.model, pos, yaw);

            if let Some(half) = stall_half_extents(&prop.model) {
                let box_pts = box_collider_points(half[0], half[1] * 2.0, half[2]);
                physics.add_static(&[box_pts], pos, yaw, 1.0);
                added_collider = true;
            }
        }
        if added_collider {
            physics.update_broad_phase();
        }
    }

    /// Saves remaining stock quantities into `systems.extra`.
    pub fn save_into(&self, extra: &mut HashMap<String, serde_json::Value>) {
        if let Some(stock) = &self.stock {
            extra.insert(SAVE_KEY.into(), stock.to_save());
        }
    }

    /// Map pin position and label for the big map UI.
    pub fn map_marker(&self) -> Option<(Vec2, &str)> {
        self.map_pos.map(|p| (p, self.map_label.as_str()))
    }

    /// Checks whether the player is within interact reach of the stall; returns `(prompt, dist)`.
    pub fn interact_prompt(&self, player: Vec3) -> Option<(String, f32)> {
        let stand = self.stand_pos?;
        let dist = stand.distance(player);
        if dist > self.interact_range {
            return None;
        }
        Some((format!("[E] {}", self.map_label), dist))
    }

    /// True if the player walked out of range while the shop UI was open.
    pub fn should_close(&self, player: Vec3) -> bool {
        self.stand_pos
            .is_some_and(|p| p.distance(player) > self.interact_range + CLOSE_BUFFER_M)
    }

    /// Player XZ and yaw on the flat entrance pad looking at the stall (for `mine_shop` scene).
    pub fn stand_pose_for_scene(&self) -> Option<(Vec2, f32)> {
        let site = self.site?;
        let stand_rad = self.stand_yaw_deg.to_radians();
        let local_fwd = Vec3::new(-stand_rad.sin(), 0.0, -stand_rad.cos());
        let local_left = Vec3::new(-local_fwd.z, 0.0, local_fwd.x);
        // Stand slightly toward the pad entrance so both the stall and the mine portal/mountain sit in frame.
        let player_local = self.stand_local + local_fwd * SCENE_STAND_DISTANCE_M + local_left * 1.1;
        let at = site.to_world(player_local);
        let look_at = site.to_world(self.stand_local + Vec3::new(0.6, 0.0, 0.0));
        let dir = look_at - at;
        let yaw = (-dir.x).atan2(-dir.z);
        Some((Vec2::new(at.x, at.z), yaw))
    }

    /// Builds the UI snapshot from current wallet, inventory, and shop stock.
    pub fn build_view(&self, play: &PlayState) -> MineShopView {
        let Some(stock) = &self.stock else {
            return MineShopView::default();
        };
        let cfg = stock.config();
        let ores = cfg
            .ordered_ores()
            .into_iter()
            .map(|(id, price_each)| {
                let def = play.items.get(id);
                MineShopOreRow {
                    item_id: id.to_string(),
                    name: def.map_or(id, |d| d.name.as_str()).to_string(),
                    color_hex: def.map_or("#888888", |d| d.color.as_str()).to_string(),
                    price_each,
                    count_in_bag: play.inventory.count(id),
                }
            })
            .collect();

        let buy_items = cfg
            .stock
            .iter()
            .map(|gear| {
                let def = play.items.get(&gear.id);
                let blocker = stock.buy_blocker(
                    &play.camp.wallet,
                    &play.inventory,
                    &gear.id,
                    &play.items,
                );
                MineShopBuyRow {
                    item_id: gear.id.clone(),
                    name: def.map_or(gear.id.as_str(), |d| d.name.as_str()).to_string(),
                    description: def.map_or("", |d| d.description.as_str()).to_string(),
                    color_hex: def.map_or("#888888", |d| d.color.as_str()).to_string(),
                    price: gear.price,
                    stock_qty: stock.qty(&gear.id),
                    blocker,
                }
            })
            .collect();

        let (total_ore_units, total_ore_dollars) = stock.bag_ores_value(&play.inventory);
        MineShopView {
            title: cfg.map_label.clone(),
            player_dollars: play.camp.wallet.dollars(),
            total_ore_units,
            total_ore_dollars,
            ores,
            buy_items,
        }
    }

    /// Applies one UI action to the player's wallet, bag, and shop stock. `None` means close.
    pub fn apply_action(
        &mut self,
        action: MineShopAction,
        play: &mut PlayState,
        hud: &mut Hud,
    ) -> Option<String> {
        let stock = self.stock.as_mut()?;
        let items = play.items.clone();
        let msg = match action {
            MineShopAction::Close => return None,
            MineShopAction::SellOre { item_id, count } => {
                let (sold, earned) = stock.sell_ore(
                    &mut play.camp.wallet,
                    &mut play.inventory,
                    &item_id,
                    count,
                );
                let name = items
                    .get(&item_id)
                    .map_or(item_id.as_str(), |d| d.name.as_str());
                if sold > 0 {
                    format!("Sold {sold} {name} (+${earned})")
                } else {
                    format!("No {name} to sell")
                }
            }
            MineShopAction::SellAllOres => {
                let (sold, earned) =
                    stock.sell_all_ores(&mut play.camp.wallet, &mut play.inventory);
                if sold > 0 {
                    format!("Sold {sold} ores (+${earned})")
                } else {
                    "No ores in bag".to_string()
                }
            }
            MineShopAction::Buy { item_id, count } => {
                let unit_price = stock.buy_price(&item_id).unwrap_or(0);
                let blocker = stock.buy_blocker(
                    &play.camp.wallet,
                    &play.inventory,
                    &item_id,
                    &items,
                );
                let got = stock.buy(
                    &mut play.camp.wallet,
                    &mut play.inventory,
                    &item_id,
                    count,
                    &items,
                );
                let name = items
                    .get(&item_id)
                    .map_or(item_id.as_str(), |d| d.name.as_str());
                if got > 0 {
                    hud.on_pickup(&item_id, got);
                    format!("Bought {got} {name} (-${})", unit_price * got as i32)
                } else {
                    blocker.map_or_else(|| "Can't buy that".to_string(), |b| b.to_string())
                }
            }
        };
        play.hotbar.on_inventory_changed(&play.inventory);
        Some(msg)
    }
}

fn world_yaw_for_local_deg(site: &MineSite, local_pos: Vec3, yaw_deg: f32) -> f32 {
    let rad = yaw_deg.to_radians();
    let local_fwd = Vec3::new(-rad.sin(), 0.0, -rad.cos());
    let a = site.to_world(local_pos);
    let b = site.to_world(local_pos + local_fwd);
    let d = b - a;
    (-d.x).atan2(-d.z)
}

fn stall_half_extents(model: &str) -> Option<[f32; 3]> {
    match model {
        "mine_table" => Some(TABLE_HALF_EXTENTS),
        "mine_crates_stack" => Some(CRATES_HALF_EXTENTS),
        _ => None,
    }
}

fn box_collider_points(hx: f32, hy: f32, hz: f32) -> Vec<[f32; 3]> {
    let mut pts = Vec::with_capacity(8);
    for &x in &[-hx, hx] {
        for &y in &[0.0, hy] {
            for &z in &[-hz, hz] {
                pts.push([x, y, z]);
            }
        }
    }
    pts
}
