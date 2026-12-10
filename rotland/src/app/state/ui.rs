//! Menus, HUD, and UI state.

use crate::{camp_ui, hub_ui, menus};

use super::player::KeyMap;

/// Menus, camp screens, player hub, HUD toasts, and key state.
#[derive(Default)]
pub struct UiState {
    pub menus: Option<menus::Menus>,
    pub camp_ui: Option<camp_ui::CampUiState>,
    pub hub: Option<hub_ui::HubUiState>,
    pub overlays: Option<hub_ui::HubUiState>,
    pub gunsmith: Option<crate::gunsmith_play::GunsmithSession>,
    pub mine_shop: Option<rotland_ui::shop_ui::MineShopUiState>,
    /// V10 P1 PE: the vehicle bay next to a parked car (key Y).
    pub vehicle_bay: Option<crate::vehicle_bay::play::VehicleBayPlay>,
    pub keys: KeyMap,
    pub cursor_captured: bool,
    pub e_used: bool,
    /// Right mouse held this frame (aiming); the HUD shows the scope picture with a scoped gun.
    pub right_held: bool,
    /// Item pictures for the hotbar and bag, loaded once (R10-04).
    pub icons: crate::hud::IconCache,
    /// HUD mini-map config and cached local terrain tiles.
    pub minimap: crate::app::minimap::MinimapState,
    /// F1 developer panel (R12-03).
    pub dev_panel: crate::dev_panel::DevPanelState,
    /// Persistent HUD manager for transient effects, directional damage, pickup popups, notifications, and vitals trails.
    pub hud: crate::hud::Hud,
}

impl UiState {
    /// A camp screen or the hub is open: the mouse is free and the player's hands are busy.
    pub fn screen_open(&self) -> bool {
        self.camp_ui.is_some()
            || self.hub.is_some()
            || self.gunsmith.is_some()
            || self.mine_shop.is_some()
            || self.vehicle_bay.is_some()
            || self.dev_panel.open
    }
}
