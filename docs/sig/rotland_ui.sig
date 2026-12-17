rotland_ui/src/bug_note.rs
pub enum NoteAction { None, Save, Cancel } // What the player did with the box this frame.
pub fn draw(ctx: &egui::Context, text: &mut String) -> NoteAction // Draws the box over the game. `text` is the note being typed.

rotland_ui/src/camp_ui/action.rs
pub enum CampAction { Buy, Sell, Deposit, DepositDollars, Withdraw, WithdrawDollars, Craft, CancelCraft, Accept, TurnIn, Abandon, AcceptDistress, AbandonDistress, StartUpgrade, CancelUpgrade, DoctorHeal, MechanicRepair, AssignCampJob, Close, Guild } // Action chosen by the player on a camp screen.
pub enum GuildCampAction { AcceptTask, AbandonTask, ClaimTask, HandIn, HireRecruit, DismissRecruit, SetRecruitOrder, BuyItem } // Guild action variants triggered by interactions on the Guild camp board screen.

rotland_ui/src/camp_ui/camp_jobs_panel.rs
pub fn draw_camp_jobs(ui: &mut egui::Ui, _state: &mut CampUiState, view: &CampView,) -> Option<CampAction> // Draws the worker list: one row per camp member with a button per job.

rotland_ui/src/camp_ui/draw.rs
pub mod guild
pub const PANEL_WIDTH: f32
pub const PANEL_HEIGHT: f32
pub fn draw(ctx: &egui::Context, screen: CampScreen, state: &mut CampUiState, view: &CampView,) -> Option<CampAction> // Central drawing function for the camp screens.

rotland_ui/src/camp_ui/draw_bank.rs
pub fn draw_bank(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> // Draws the Bank screen: Bag (store) on the left, Bank (take out) on the right, plus cash actions.

rotland_ui/src/camp_ui/draw_bounties.rs
pub fn draw_bounties(ui: &mut egui::Ui, _state: &mut CampUiState, view: &CampView) -> Option<CampAction> // Draws the Bounty Board screen: Offered bounties on the left, Active bounties on the right.

rotland_ui/src/camp_ui/draw_crafting.rs
pub fn draw_crafting(ui: &mut egui::Ui, _state: &mut CampUiState, view: &CampView) -> Option<CampAction> // Draws the Crafting screen: recipe list, ingredient status, and active craft progress bar.

rotland_ui/src/camp_ui/draw_shop.rs
pub fn draw_shop(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> // Draws the Trader Shop screen: Buy on the left, Sell on the right.
pub fn visible_trader_ids(order: &[String], visible: usize) -> &[String] // The stock kinds the camp trader lists: the first `visible` of its order (0 = list all).

rotland_ui/src/camp_ui/draw_upgrades.rs

rotland_ui/src/camp_ui/guild/layout.rs
pub struct GuildLayout { panel_width: f32, panel_height: f32, column_width: f32, body_height: f32, spacing: f32, is_compact: bool } // Computed dimensions and sizing for the three-column guild screen.
pub const MIN_PANEL_WIDTH: f32 // Minimum and maximum panel bounds.
pub const MAX_PANEL_WIDTH: f32
pub const MIN_PANEL_HEIGHT: f32
pub const MAX_PANEL_HEIGHT: f32
pub const COLUMN_SPACING: f32 // Column layout spacing.
pub const HEADER_MARGIN: f32
pub fn calc_guild_layout(viewport_size: Vec2) -> GuildLayout // Calculates responsive guild layout from the available viewport rect.

rotland_ui/src/camp_ui/guild/mod.rs
pub mod layout
pub mod recruits_ui
pub mod shop_ui
pub mod tasks_ui
pub const GUILD_COLUMNS: usize // Columns on the Guild screen: recruits and the shop. Tasks live on the Job Board (Field Contracts).
pub fn draw_guild(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView,) -> Option<CampAction> // Draws the complete Guild tab contents (rank banner, job board button, two columns).

rotland_ui/src/camp_ui/guild/recruits_ui.rs
pub fn role_badge(role: RecruitRole) -> (&'static str, Color32) // Formats role badge label and color.
pub fn state_label(state: RecruitState) -> &'static str // Formats state description for display.
pub fn draw_recruits_column(ui: &mut egui::Ui, guild: &GuildManager, player_dollars: i32, _state: &mut CampUiState, max_height: f32,) -> Option<GuildCampAction> // Draws the Recruits column with hired teammates and available candidates.

rotland_ui/src/camp_ui/guild/shop_ui.rs
pub fn draw_shop_column(ui: &mut egui::Ui, guild: &GuildManager, state: &mut CampUiState, view: &CampView, max_height: f32,) -> Option<GuildCampAction> // Draws the Guild Shop column with available stock and locked higher tiers.

rotland_ui/src/camp_ui/guild/tasks_ui.rs
pub fn format_task_goal(task: &GuildTask) -> String // Formats the goal description of a task.
pub fn format_task_reward(task: &GuildTask) -> String // Formats the reward description of a task.
pub fn draw_tasks_column(ui: &mut egui::Ui, guild: &GuildManager, inventory: Option<&Inventory>, _state: &mut CampUiState, max_height: f32,) -> Option<GuildCampAction> // Draws the Task Board column with active and offered tasks.

rotland_ui/src/camp_ui/jobs/mod.rs
pub fn field_list_height(screen_height: f32) -> f32 // Pure: the Field list height for a screen of the given height (R60-11).
pub fn draw_jobs(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> // Draws the Job Board: a tab row, then the active tab.

rotland_ui/src/camp_ui/jobs/radio_ui.rs
pub fn accepted_header(info: &DistressTabInfo) -> String // Header line: "Accepted N of M".
pub fn full_text(info: &DistressTabInfo) -> String // Text on the disabled Accept button when the board is full: "Full: N of M".
pub fn can_accept(info: &DistressTabInfo) -> bool // True when another call can still be accepted.
pub fn draw_radio(ui: &mut egui::Ui, _state: &mut CampUiState, info: &DistressTabInfo) -> Option<CampAction> // Draws the Radio Distress list. Returns Accept / Abandon actions.

rotland_ui/src/camp_ui/jobs/tabs.rs
pub enum JobTab { Quick, Field, Radio } // The three tabs of the Job Board screen.
JobTab::label(self) -> &'static str // Button label for the tab.
pub struct DistressRow { id: String, name: String, accepted: bool } // One radio distress call shown in the Radio tab.
pub struct DistressTabInfo { rows: Vec<DistressRow>, accepted: usize, max_accepted: usize } // Snapshot of the Radio tab, filled by the caller.

rotland_ui/src/camp_ui/mod.rs
pub mod jobs
pub mod upgrades

rotland_ui/src/camp_ui/screen.rs
pub enum CampScreen { Shop, Bank, Crafting, Bounties, Upgrades, Workers, Guild } // The active camp screen: Shop (trader), Bank, Crafting, Bounties, Upgrades (camp board), or Guild.
CampScreen::title(&self) -> &'static str // Human-readable title for the screen header.
CampScreen::tab_name(&self) -> &'static str // Tab name for tab switching buttons.
CampScreen::as_str(&self) -> &'static str

rotland_ui/src/camp_ui/state.rs
pub struct CampUiState { screen: CampScreen, requested_screen: Option<CampScreen>, selected_row: Option<String>, count: u32, status: String, job_tab: JobTab } // UI state persisting across frames for camp screens.
CampUiState::new(initial_screen: CampScreen) -> Self // Creates UI state initialized to the given screen.
CampUiState::screen(&self) -> CampScreen
CampUiState::set_screen(&mut self, screen: CampScreen) // Sets the active screen, resetting row selection and count stepper.
CampUiState::switch_tab(&mut self, screen: CampScreen) // Alias for `set_screen`.
CampUiState::selected_row(&self) -> Option<&str>
CampUiState::select_row(&mut self, id: impl Into<String>)
CampUiState::clear_selection(&mut self)
CampUiState::count(&self) -> u32
CampUiState::set_count(&mut self, count: u32)
CampUiState::step_up(&mut self, max: u32)
CampUiState::step_down(&mut self)
CampUiState::increment_count(&mut self, step: u32, max: u32)
CampUiState::decrement_count(&mut self, step: u32)
CampUiState::clamp_count(&mut self, min: u32, max: u32)
CampUiState::clamp_to_limits(&mut self, stock: u32, money_limit: u32, space_limit: u32) // Clamps count stepper to stock, money limit, and bag space limit.
CampUiState::clamp_buy(&mut self, stock: u32, dollars: i32, unit_price: i32, space: u32) // Clamps count for buying items: considers stock, dollars, price, and inventory room.
CampUiState::clamp_sell(&mut self, have: u32) // Clamps count for selling items: cannot sell more than the player has.
CampUiState::clamp_deposit(&mut self, have_in_bag: u32, bank_space: u32) // Clamps count for depositing items: cannot deposit more than in bag, nor more than bank can fit.
CampUiState::clamp_withdraw(&mut self, have_in_bank: u32, bag_space: u32) // Clamps count for withdrawing items: cannot withdraw more than in bank, nor more than bag can fit.
CampUiState::max_affordable(dollars: i32, unit_price: i32) -> u32 // Maximum units affordable with dollars at unit_price.
CampUiState::status(&self) -> &str
CampUiState::set_status(&mut self, msg: impl Into<String>)
CampUiState::clear_status(&mut self)

rotland_ui/src/camp_ui/upgrades/card.rs
pub fn draw_upgrade_card(ui: &mut egui::Ui, line: &UpgradeLineView, view: &CampView, state: &mut CampUiState, layout: &CardLayout, scale: f32,) -> Option<CampAction>

rotland_ui/src/camp_ui/upgrades/chrome.rs
pub const HEADER_H: f32
pub const FOOTER_H: f32
pub const TAB_WIDTH: f32
pub fn draw_header(ui: &mut egui::Ui, state: &mut CampUiState, cash: i32, width: f32, scale: f32,)
pub fn doctor_label(cash: i32) -> String // Doctor button label; the price comes from data/camp_upgrades.json.
pub fn mechanic_label(cash: i32) -> String // Mechanic button label; the price comes from data/camp_upgrades.json.
pub fn draw_footer(ui: &mut egui::Ui, view: &CampView, state: &mut CampUiState, width: f32, scale: f32,) -> Option<CampAction>

rotland_ui/src/camp_ui/upgrades/colors.rs
pub enum CostRowState { Enough, Short } // Affordability state of a single cash or material cost row.
pub fn cash_cost_state(have_cash: i32, need_cash: i32) -> CostRowState
pub fn item_cost_state(have: u32, need: u32) -> CostRowState
pub fn cost_row_color(state: CostRowState) -> Color32
pub fn format_hours(hours: f32) -> String // Formats in-game hours as e.g. `"3 h 20 min"`, `"2 h"`, `"30 min"`, or `"< 1 min"`.
pub fn format_building_banner(target_name: &str, hours_left: f32) -> String
pub fn format_cash_cost(have_cash: i32, need_cash: i32) -> String
pub fn format_item_cost(have: u32, need: u32) -> String
pub fn upgrade_progress_fraction(hours_left: f32, total_hours: f32) -> f32
pub fn wall_hp_fraction(wall_hp: f32, wall_hp_max: f32) -> f32
pub fn wall_hp_color(fraction: f32) -> Color32
pub fn format_wall_hp_label(wall_hp: f32, wall_hp_max: f32) -> String
pub fn refund_percent(refund_ratio: f32) -> u32
pub fn cancel_button_label(refund_ratio: f32) -> String
pub fn line_display_name(line: UpgradeLine) -> &'static str
pub fn current_summary_text(line: &UpgradeLineView) -> String
pub fn resolve_in_progress_name(prog: &UpgradeInProgressView, upgrades: &CampUpgradesView,) -> String
pub fn effective_cant_start_reason<'a>(next: &'a NextUpgradeView, in_progress: Option<&UpgradeInProgressView>, line: UpgradeLine,) -> Option<&'a str>

rotland_ui/src/camp_ui/upgrades/detail.rs
pub fn find_item_color(registry: Option<&game::ItemRegistry>, name: &str) -> Option<Color32>
pub fn draw_line_icon(painter: &egui::Painter, rect: Rect, line: UpgradeLine, color: Color32, scale: f32,)
pub fn draw_level_pips(ui: &mut egui::Ui, line: &UpgradeLineView, building_target: Option<u8>, width: f32, scale: f32,)
pub fn draw_bar(ui: &mut egui::Ui, size: Vec2, fraction: f32, fill_color: Color32, scale: f32,)
pub fn draw_cost_row(ui: &mut egui::Ui, label: &str, amount: &str, state: CostRowState, icon_color: Option<Color32>, width: f32, scale: f32,)

rotland_ui/src/camp_ui/upgrades/in_progress.rs
pub const CANCEL_CONFIRM_KEY: &str
pub fn draw_in_progress_body(ui: &mut egui::Ui, prog: &UpgradeInProgressView, upgrades: &CampUpgradesView, state: &mut CampUiState, width: f32, scale: f32,) -> Option<CampAction>

rotland_ui/src/camp_ui/upgrades/layout.rs
pub struct CardLayout { columns: usize, card_width: f32, card_height: f32, font_size: f32, rows: usize, gap: f32 } // Calculated responsive layout for the upgrade cards grid.
CardLayout::card_size(&self) -> Vec2
CardLayout::total_width(&self) -> f32
CardLayout::total_height(&self) -> f32
CardLayout::fits_in(&self, avail: Vec2) -> bool
pub fn card_layout(avail: Vec2) -> CardLayout // Computes card dimensions, column count, and font size purely from available space.
pub fn panel_dimensions(screen_rect: Rect, scale: f32) -> Vec2

rotland_ui/src/camp_ui/upgrades/mod.rs
pub fn draw_upgrades_screen(ctx: &egui::Context, state: &mut CampUiState, view: &CampView,) -> Option<CampAction> // Renders the Camp Board screen using the shared menu theme and responsive layout.

rotland_ui/src/camp_ui/view.rs
pub const DEFAULT_UPGRADE_REFUND_RATIO: f32 // Default refund fraction when cancelling an in-progress camp upgrade.
pub struct UpgradeCostItem { name: String, have: u32, need: u32 } // A single material requirement row for a camp upgrade level.
pub struct NextUpgradeView { name: String, description: String, cash_cost: i32, items: Vec<UpgradeCostItem>, build_hours: f32, cant_start_reason: Option<String> } // Details for the next buildable level of a camp upgrade line.
NextUpgradeView::can_start(&self) -> bool
pub struct UpgradeLineView { line: UpgradeLine, current_level: u8, max_level: u8, current_summary: String, next: Option<NextUpgradeView> } // Read-only snapshot for one column (upgrade line) on the Camp Board.
UpgradeLineView::is_max_level(&self) -> bool
pub struct UpgradeInProgressView { line: UpgradeLine, target_level: u8, target_name: String, hours_left: f32, total_hours: f32 } // Read-only snapshot for a camp upgrade currently under construction.
pub struct CampUpgradesView { lines: [UpgradeLineView; 5], in_progress: Option<UpgradeInProgressView>, wall_hp: f32, wall_hp_max: f32, player_cash: i32, refund_ratio: f32, has_doctor: bool, has_mechanic: bool, trader_slots: u32, trader_restock_mult: f32, doctor_heal_cash: i32, mechanic_repair_cash: i32, mechanic_repair_amount: f32 } // Plain snapshot filled by the caller for `CampScreen::Upgrades` (Camp Board).
CampUpgradesView::line(&self, line: UpgradeLine) -> Option<&UpgradeLineView>
pub struct CampJobWorker { id: String, name: String, role: String, job: Option<String>, morale: String } // One camp member row in the Workers panel (V10 B6).
pub struct CampJobChoice { id: String, name: String, desc: String, workers: u32, max: u32 } // One assignable job row in the Workers panel.
pub struct CampJobsView { workers: Vec<CampJobWorker>, jobs: Vec<CampJobChoice>, furnace_ore: u32, ingots: u32, farm_bonus: f32, repair_total: f32, guard_hours: u32 } // The camp workers snapshot for the Workers tab (V10 B6).
pub struct CampView<'a> { wallet: Option<&'a Wallet>, inventory: Option<&'a Inventory>, bank: Option<&'a Bank>, trader_stock: Option<&'a TraderStock>, crafting: Option<&'a CraftingSystem>, recipe_registry: Option<&'a RecipeRegistry>, bounty_manager: Option<&'a BountyManager>, item_registry: Option<&'a ItemRegistry>, economy_config: Option<&'a EconomyConfigData>, upgrades: Option<CampUpgradesView>, recipe_tier: u8, near_lit_campfire: bool, player_pos: Vec3, is_dead: bool, guild: Option<&'a GuildManager>, trader_visible: usize, distress: DistressTabInfo, camp_jobs: Option<CampJobsView> } // Read-only snapshot of game state provided to the camp screens for rendering.
CampView<'a>::new() -> Self
CampView<'a>::guild(&self) -> Option<&'a GuildManager>
CampView<'a>::player_dollars(&self) -> i32
CampView<'a>::bank_dollars(&self) -> i32
CampView<'a>::buy_rate(&self) -> f32
CampView<'a>::sell_rate(&self) -> f32
CampView<'a>::item_def<'s>(&'s self, id: &str) -> Option<&'s ItemDef>
CampView<'a>::item_name<'s>(&'s self, id: &'s str) -> &'s str

rotland_ui/src/color.rs
pub fn parse_hex_color(hex: &str) -> Color32 // Parses a 6-hex-digit color string ("#RRGGBB" or "RRGGBB") into egui Color32.

rotland_ui/src/display.rs
pub const DEFAULT_CAMERA_FOV: f32 // Godot's base camera field of view in degrees (CameraRig.cs DefaultZoom / fov default).
pub fn base_fov(settings: &Settings) -> f32 // Returns the player's configured base FOV in degrees, clamped to 60.0..=100.0 (Godot GameSettings).
pub fn apply_fov(camera_fov_from_rig: f32, settings: &Settings) -> f32 // Applies the player's FOV setting to the FOV computed by CameraRig.
pub fn display_request(settings: &Settings) -> DisplayRequest // Builds an engine `DisplayRequest` from game `Settings`.

rotland_ui/src/endgame_ui.rs
pub fn draw_ending(ctx: &egui::Context, title: &str, text: &str, stats: &[String], button: &str) -> bool // Draws the ending screen. Returns true when the player clicks "Keep playing".

rotland_ui/src/graphics_presets.rs
pub struct GraphicsPreset { shadows: bool, shadow_distance: f32, load_radius: i32, unload_radius: i32, render_scale: f32, ground_density: f32, glow: bool, lamp_count: usize, fog_begin: f32, fog_end: f32, lod_distance_scale: f32, detail_distance_scale: f32 } // The values one preset turns into, read by the game each frame.
pub struct ViewDistance { fog_begin: f32, fog_end: f32, lod_scale: f32, detail_scale: f32 } // The view distance values one preset gives the renderer each frame (V22-T3).
GraphicsPreset::view_distance(&self) -> ViewDistance // The view distance part of this preset. A zero or negative detail scale counts as 1.0 (today).
pub struct GraphicsPresetsData { low: GraphicsPreset, medium: GraphicsPreset, high: GraphicsPreset } // The three rows of `data/graphics_presets.json`.
pub enum Preset { Low, Medium, High } // The preset names shown in the Video tab.
Preset::parse(name: &str) -> Option<Preset> // Parses a preset name, ignoring case. Unknown names give `None`.
Preset::key(self) -> &'static str // The name saved in `settings.json`.
GraphicsPresetsData::from_repo() -> Result<Self, String> // Reads `data/graphics_presets.json` from the repo.
pub fn cached() -> &'static GraphicsPresetsData // The presets read once per run from the repo (falls back to the built-in values).
pub fn preset_values(p: Preset, cfg: &GraphicsPresetsData) -> GraphicsPreset // The values of one preset.

rotland_ui/src/gunsmith_ui/action.rs
pub enum GunsmithSlot { Optic, Muzzle, Magazine, Grip, Stock, MeleeMod } // The attachment slots supported by the gunsmith upgrade screen.
GunsmithSlot::label(self) -> &'static str
GunsmithSlot::as_str(self) -> &'static str
pub enum GunsmithAction { Buy, Sell, Repair, RepairAll, FitMod, RemoveMod, Close } // Action emitted by the gunsmith screen; caller applies it to game state.

rotland_ui/src/gunsmith_ui/draw_buy.rs
pub fn draw_buy(ui: &mut egui::Ui, state: &mut GunsmithUiState, view: &GunsmithView, layout: &GunsmithLayout, mut icons: Option<&mut IconCache>,) -> Option<GunsmithAction> // Draws the Buy tab grid and bottom selection bar.

rotland_ui/src/gunsmith_ui/draw_buy/card.rs

rotland_ui/src/gunsmith_ui/draw_repair.rs
pub fn draw_repair(ui: &mut egui::Ui, view: &GunsmithView, layout: &GunsmithLayout, mut icons: Option<&mut IconCache>,) -> Option<GunsmithAction> // Draws the Repair tab: "Repair all" bar and per-weapon condition & cost rows.

rotland_ui/src/gunsmith_ui/draw_sell.rs
pub fn draw_sell(ui: &mut egui::Ui, state: &mut GunsmithUiState, view: &GunsmithView, layout: &GunsmithLayout, mut icons: Option<&mut IconCache>,) -> Option<GunsmithAction> // Draws the Sell tab listing sellable bag items with the scrap payout for each.

rotland_ui/src/gunsmith_ui/draw_upgrade.rs
pub fn draw_upgrade(ui: &mut egui::Ui, state: &mut GunsmithUiState, view: &GunsmithView, layout: &GunsmithLayout, mut icons: Option<&mut IconCache>,) -> Option<GunsmithAction> // Draws the Upgrade tab: weapon list on the left, 5 slots + before/after stat bars on the right.

rotland_ui/src/gunsmith_ui/draw_upgrade/cards.rs

rotland_ui/src/gunsmith_ui/draw_upgrade/footer.rs

rotland_ui/src/gunsmith_ui/draw_upgrade/layout.rs

rotland_ui/src/gunsmith_ui/mod.rs
pub mod action
pub mod draw_buy
pub mod draw_repair
pub mod draw_sell
pub mod draw_upgrade
pub mod screen
pub struct GunsmithView { shop_title: String, subtitle: String, scrap_count: u32, buy_items: Vec<GunsmithBuyItem>, sell_items: Vec<GunsmithSellItem>, repair_items: Vec<GunsmithRepairItem>, upgrade_weapons: Vec<GunsmithUpgradeWeapon> } // Plain view-model snapshot passed into the Gunsmith UI each frame.
pub struct GunsmithBuyItem { item_id: String, name: String, category: String, price_scrap: u32, stock: u32, color_hex: String, locked_camp_tier: Option<u8>, blocker_reason: Option<String>, summary: String } // One item offered for sale by the gunsmith.
pub struct GunsmithSellItem { slot: usize, item_id: String, name: String, count: u32, scrap_each: u32, condition: Option<f32>, mod_count: usize, color_hex: String } // One item in the player's bag that can be sold for scrap.
pub struct GunsmithRepairItem { slot: usize, item_id: String, name: String, condition: f32, is_broken: bool, repair_cost_scrap: u32, color_hex: String } // One weapon in the player's bag listed on the Repair tab.
pub struct GunsmithWeaponStats { damage: f32, spread_deg: f32, kick: f32, mag_size: u32, noise_radius: f32, zoom_x: f32 } // Numeric stats used for before/after comparison bars on the Upgrade tab.
pub struct GunsmithFittedMod { id: String, name: String, summary: String } // A currently fitted attachment on a weapon slot.
pub struct GunsmithModOption { id: String, name: String, slot: GunsmithSlot, price_scrap: u32, owned_in_bag: bool, locked_reason: Option<String>, after_stats: GunsmithWeaponStats, summary: String } // An attachment option that can be fitted into a weapon slot.
pub struct GunsmithSlotState { slot: GunsmithSlot, supported: bool, fitted_mod: Option<GunsmithFittedMod>, options: Vec<GunsmithModOption> } // State of one attachment slot on a weapon.
pub struct GunsmithUpgradeWeapon { slot: usize, item_id: String, name: String, condition: f32, color_hex: String, base_stats: GunsmithWeaponStats, slots: [GunsmithSlotState; 6] } // One upgradable weapon in the player's bag.
pub fn draw(ctx: &egui::Context, state: &mut GunsmithUiState, view: &GunsmithView, icons: Option<&mut IconCache>,) -> Option<GunsmithAction> // Draws the Gunsmith screen centered over a dimmed backdrop.

rotland_ui/src/gunsmith_ui/screen.rs
pub enum GunsmithTab { Buy, Sell, Repair, Upgrade } // Active tab inside the Gunsmith screen.
GunsmithTab::label(self) -> &'static str
GunsmithTab::as_str(self) -> &'static str
GunsmithTab::parse_name(s: &str) -> Option<Self> // Parses a CLI/flag tab name such as `"buy"`, `"sell"`, `"repair"`, `"upgrade"`.
GunsmithTab::from_key(key: Key) -> Option<Self> // Maps number keys 1-4 to their corresponding gunsmith tab.
pub struct GunsmithUiState { tab: GunsmithTab, selected_buy: Option<String>, selected_sell_slot: Option<usize>, selected_upgrade_slot: Option<usize>, selected_attach_slot: GunsmithSlot, hovered_mod: Option<String>, buy_count: u32, sell_count: u32, status: String, last_panel_rect: Option<Rect> } // Persistent UI state across frames for the Gunsmith screen.
GunsmithUiState::new(initial_tab: GunsmithTab) -> Self
GunsmithUiState::tab(&self) -> GunsmithTab
GunsmithUiState::switch_tab(&mut self, tab: GunsmithTab) // Switches tabs, clearing transient selection state and status text if the tab changed.
GunsmithUiState::select_buy(&mut self, item_id: impl Into<String>)
GunsmithUiState::select_sell(&mut self, slot: usize)
GunsmithUiState::select_upgrade_weapon(&mut self, slot: usize)
GunsmithUiState::select_attach_slot(&mut self, slot: GunsmithSlot)
GunsmithUiState::step_up_buy(&mut self, max: u32)
GunsmithUiState::step_down_buy(&mut self)
GunsmithUiState::clamp_buy(&mut self, max: u32)
GunsmithUiState::step_up_sell(&mut self, max: u32)
GunsmithUiState::step_down_sell(&mut self)
GunsmithUiState::clamp_sell(&mut self, max: u32)
GunsmithUiState::status(&self) -> &str
GunsmithUiState::set_status(&mut self, msg: impl Into<String>)
GunsmithUiState::clear_status(&mut self)
GunsmithUiState::last_panel_rect(&self) -> Option<Rect>
pub struct GunsmithScreen { state: GunsmithUiState } // Stateful handle for the Gunsmith screen.
GunsmithScreen::new(initial_tab: GunsmithTab) -> Self
GunsmithScreen::handle_key(&mut self, key: Key) -> Option<GunsmithAction> // Processes keyboard shortcuts (`Esc` to close, `1`-`4` to switch tabs).
GunsmithScreen::draw(&mut self, ctx: &egui::Context, view: &GunsmithView, icons: Option<&mut IconCache>,) -> Option<GunsmithAction> // Draws the gunsmith screen and returns any triggered action.
pub struct GunsmithLayout { scale: f32, panel_width: f32, panel_height: f32, inner_width: f32, inner_height: f32, header_height: f32, footer_height: f32, body_height: f32, buy_columns: usize, buy_gap: f32, buy_card_width: f32, upgrade_left_width: f32, upgrade_right_width: f32, upgrade_gap: f32, upgrade_slots_height: f32, upgrade_stats_height: f32 } // Computed responsive layout dimensions for the Gunsmith screen.
GunsmithLayout::compute(screen_rect: Rect) -> Self // Computes all panel and sub-region bounds from `screen_rect` so nothing overflows.
GunsmithLayout::fits_in(&self, screen: Vec2) -> bool // Returns true if the panel fits strictly inside `screen` and sub-regions do not overflow.

rotland_ui/src/hub_ui/action.rs
pub enum DogCommand { OpenPack, Feed, ToggleStay, StorePack, TakePack, Close } // Dog-specific commands from the dog menu and dog pack screens.
pub enum HubAction { MoveSlot, UseItem, EquipItem, UnequipClothing, DropItem, SplitStack, AssignHotbar, Craft, CancelCraft, TrunkMove, DogCommand, BagTool, RenameDog, SetDifficulty, AcceptDistress, AbandonDistress, Map, PickPerk, Close } // Action chosen by the player on the hub or modal screens.

rotland_ui/src/hub_ui/bag_tools.rs
pub const LOADOUT_SLOTS: usize // How many loadout slots the bag screen shows.
pub enum BagTool { Sort, QuickStack, SaveLoadout, ApplyLoadout } // A button press on the bag toolbar.
pub struct Loadout { hotbar: Vec<Option<String>>, worn: Vec<(String, String)> } // One saved loadout: item ids for bag slots 0..HOTBAR_SIZE, and (slot id, item id) worn pairs.
pub struct BagLoadouts { slots: [Option<Loadout>; LOADOUT_SLOTS] } // The three loadout slots. Save key `loadouts` (see `to_save` / `from_save`).
BagLoadouts::get(&self, index: usize) -> Option<&Loadout> // The loadout in slot `index`, if one is saved.
BagLoadouts::save(&mut self, index: usize, loadout: Loadout) // Stores a loadout in slot `index`. Out-of-range indexes are ignored.
BagLoadouts::to_save(&self) -> serde_json::Value // JSON for the save file. Falls back to null if serializing fails.
BagLoadouts::from_save(value: &serde_json::Value) -> Self // Reads loadouts back from the save file; anything broken gives empty slots.
pub fn sort_bag(inv: &mut Inventory) // Sorts the bag by item category, then by display name, then by id. Empty slots go last.
pub fn quick_stack(bag: &mut Inventory, chest: &mut Inventory) -> u32 // Moves every bag stack whose item is already in `chest` into the chest, as far as it fits.
pub fn matches_search(query: &str, name: &str, item_id: &str) -> bool // True when the item matches the search text (case ignored, matches name or id).
pub fn capture(inv: &Inventory, worn: Vec<(String, String)>) -> Loadout // Captures the current hotbar slots (bag slots 0..HOTBAR_SIZE) and the given worn pairs.
pub fn apply_hotbar(loadout: &Loadout, inv: &mut Inventory) -> usize // Puts the saved hotbar items back into bag slots 0..HOTBAR_SIZE by swapping slots.
pub fn worn_plan(loadout: &Loadout, inv: &Inventory) -> Vec<(usize, ClothingSlot)> // The worn pairs of a loadout that are in the bag right now, as (bag slot, clothing layer).

rotland_ui/src/hub_ui/draw.rs
pub const PANEL_WIDTH: f32
pub const PANEL_HEIGHT: f32
pub fn draw(ctx: &egui::Context, state: &mut HubUiState, view: &HubView, icons: &mut crate::hud::IconCache,) -> Option<HubAction> // Central drawing function for the player hub and related modal screens.

rotland_ui/src/hub_ui/draw_bag.rs
pub const OVERWEIGHT_RATIO: f32
pub const OVERWEIGHT_COLOR: Color32
pub const NORMAL_WEIGHT_COLOR: Color32
pub const SLOT_SIZE: f32
pub const GRID_COLUMNS: usize
pub fn draw_bag(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView, icons: &mut crate::hud::IconCache,) -> Option<HubAction> // Draws the Bag tab: 6x4 slot grid, crafting list below, details panel on the right.

rotland_ui/src/hub_ui/draw_bag_details.rs
pub fn draw_details_panel(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView, icon_texture: Option<TextureId>,) -> Option<HubAction>

rotland_ui/src/hub_ui/draw_bag_toolbar.rs
pub fn draw_bag_toolbar(ui: &mut egui::Ui, state: &mut HubUiState) -> Option<HubAction> // Draws the toolbar row. Returns the button the player pressed, if any.

rotland_ui/src/hub_ui/draw_bounties.rs
pub enum HubJobAction { Accept, Abandon } // The actions a Jobs tab row can offer. Only Radio Distress allows any of them.
pub fn hub_tab_allows_action(tab: JobTab, action: HubJobAction) -> bool // Rights on the hub Jobs tab: Radio Distress accept and abandon only; Quick and Field are read-only.
pub fn draw_bounties(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the Jobs tab: a tab row, then the active tab. Returns an action only from Radio Distress.

rotland_ui/src/hub_ui/draw_crafting.rs
pub const SHORT_COLOR: Color32
pub const NORMAL_COUNT_COLOR: Color32
pub fn draw_crafting_subpanel(ui: &mut egui::Ui, view: &HubView) -> Option<HubAction> // Draws the crafting subpanel in the Bag screen, showing recipes, ingredients (have/need),

rotland_ui/src/hub_ui/draw_dog.rs
pub const DOG_MENU_WIDTH: f32
pub const DOG_MENU_HEIGHT: f32
pub const DOG_PACK_WIDTH: f32
pub const DOG_PACK_HEIGHT: f32
pub const DOG_DIALOG_WIDTH: f32
pub const DOG_DIALOG_HEIGHT: f32
pub fn draw_dog_menu(ctx: &egui::Context, _state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the DogMenu (quick interaction radial/dialog opened with E on dog).
pub fn draw_dog_pack(ctx: &egui::Context, _state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the DogPackScreen (storage between player bag and dog backpack).
pub fn draw_dog_name_dialog(ctx: &egui::Context, state: &mut HubUiState, _view: &HubView,) -> Option<HubAction> // Draws the DogNameDialog ("Name your puppy").

rotland_ui/src/hub_ui/draw_factions.rs
pub fn format_rep(rep: i32) -> String // The rep as text: "+25", "-10" or "0".
pub fn draw_factions(ui: &mut egui::Ui, view: &HubView) // Draws the four-faction rep list. Draws nothing when no faction data reached the view.

rotland_ui/src/hub_ui/draw_journal.rs
pub fn draw_journal(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView) // Draws the Journal tab: the page tabs, the unlocked entries and the selected entry's text.

rotland_ui/src/hub_ui/draw_overlays.rs
pub const TOAST_RIGHT_MARGIN: f32
pub const TOAST_BOTTOM_MARGIN: f32
pub const TOAST_LINE_HEIGHT: f32
pub fn draw_overlays(ctx: &egui::Context, state: &HubUiState) // Draws the Level Up announcement banner and XP toast stack on top of the game screen.

rotland_ui/src/hub_ui/draw_profile.rs
pub const PORTRAIT_WIDTH: f32
pub const PORTRAIT_HEIGHT: f32
pub const STAT_VALUE_WIDTH: f32
pub fn draw_profile(ui: &mut egui::Ui, _state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the Profile tab: portrait box on the left, lifetime stats and difficulty options on the right.

rotland_ui/src/hub_ui/draw_skills.rs
pub fn draw_skills(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the Skills tab: skill list, XP bars, book boosts, and perk tree.

rotland_ui/src/hub_ui/draw_trunk.rs
pub const TRUNK_PANEL_WIDTH: f32
pub const TRUNK_PANEL_HEIGHT: f32
pub fn draw_trunk(ctx: &egui::Context, state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the Car Trunk screen: player bag on the left, trunk inventory on the right.

rotland_ui/src/hub_ui/draw_wearing.rs
pub fn draw_wearing(ui: &mut egui::Ui, view: &HubView) -> Option<HubAction> // Draws the seven worn layers and the warmth they give. Returns an action when a

rotland_ui/src/hub_ui/item_text.rs
pub const ACTION_BTN_SIZE: egui::Vec2
pub fn action_button(ui: &mut Ui, text: impl Into<WidgetText>, enabled: bool) -> Response // Reusable action button helper for bag and details panels (Issue #10).
pub fn format_item_category(category: &str) -> String // Formats an item category with capitalized first letter.
pub fn format_item_weight(weight_each: f32, count: u32) -> String // Formats single-item and total stack weight.
pub fn format_trunk_row(name: &str, count: u32, blocker: Option<&str>) -> String // Formats an item row in the car trunk screen with optional blocker reason.
pub fn format_bank_row(name: &str, count: u32, is_full: bool, full_msg: &str) -> String // Formats an item row in the bank screen with optional full notice.
pub fn format_shop_row(name: &str, price: u32, count: u32) -> String // Formats a buy or sell row in the trader shop screen.
pub fn format_item_effects(effects: &ItemEffects) -> String // Formats survival effects (hunger, thirst, health) for food, drink, and medicine.
pub fn get_weapon_def(weapon_id: &str) -> Option<WeaponDef> // Lazily loads and caches the weapon registry from data/weapons.json.
pub fn format_weapon_stats(weapon: &WeaponDef, ammo_name: Option<&str>) -> Vec<String> // Formats weapon stats for the item details panel (Issue #11).
pub fn craft_blocker_reason(recipe: &RecipeDef, inventory: Option<&game::Inventory>, near_lit_campfire: bool, is_crafting: bool, is_dead: bool, item_name_fn: impl Fn(&str) -> String,) -> Option<String> // Explains why crafting is blocked, returning a tooltip string for disabled Craft buttons.

rotland_ui/src/hub_ui/mod.rs
pub mod bag_tools
pub mod item_text

rotland_ui/src/hub_ui/screen.rs
pub enum HubTab { Profile, Bag, Skills, Bounties, Map, Journal, Settings } // The tabs of the player hub, in tab-bar order (matches scripts/UI/HubTab.cs).
HubTab::tab_name(&self) -> &'static str // Tab label displayed in the top bar.
HubTab::title(&self) -> &'static str // Screen title in header.
HubTab::next(&self) -> Self // Next tab with wrapping.
HubTab::prev(&self) -> Self // Previous tab with wrapping.
pub enum HubScreen { Tab, Trunk, DogMenu, DogPack, DogNameDialog } // The currently active modal screen managed by the hub UI.
HubScreen::tab(&self) -> Option<HubTab>

rotland_ui/src/hub_ui/skills_tree.rs
pub fn draw_skills_tree(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView,) -> Option<HubAction> // Draws the Skills & Perks screen (skill list, XP bars, book boosts, and binary perk choices).
pub fn format_stat_name(stat: &str) -> &'static str // Converts a camelCase skill stat id into a readable label.

rotland_ui/src/hub_ui/state.rs
pub const LEVEL_UP_BANNER_DURATION: f32
pub const XP_TOAST_LIFETIME: f32
pub const XP_TOAST_MERGE_WINDOW: f32
pub struct LevelUpBannerState { text: String, time_left: f32 } // State for the big centered "LEVEL UP" announcement banner on HUD.
pub struct XpToast { skill_id: String, skill_name: String, amount: f32, age: f32 } // One line in the "+25 Combat XP" stack on the HUD.
pub struct HubUiState { screen: HubScreen, tab: HubTab, selected_slot: usize, dragged_slot: Option<usize>, split_count: u32, dog_name_input: String, status: String, level_up_banner: Option<LevelUpBannerState>, xp_toasts: Vec<XpToast>, pending_level_ups: Vec<String>, map_ui: crate::map_ui::MapUiState, job_tab: crate::camp_ui::JobTab, selected_skill: String, journal_category: game::journal::JournalCategory, journal_index: usize, bag_search: String, loadouts: super::bag_tools::BagLoadouts } // UI state persisting across frames for the hub and modal screens.
HubUiState::new(initial_screen: HubScreen) -> Self // Creates UI state initialized to the given screen.
HubUiState::screen(&self) -> HubScreen
HubUiState::set_screen(&mut self, screen: HubScreen)
HubUiState::tab(&self) -> HubTab
HubUiState::set_tab(&mut self, tab: HubTab) // Switches tab, resetting row selection and drag state.
HubUiState::next_tab(&mut self) // Cycles forward to the next tab (wraps around).
HubUiState::prev_tab(&mut self) // Cycles backward to the previous tab (wraps around).
HubUiState::selected_slot(&self) -> usize
HubUiState::select_slot(&mut self, slot: usize)
HubUiState::handle_slot_move(&mut self, from: usize, to: usize) // Updates selected slot index when items are moved or swapped.
HubUiState::is_dragging(&self) -> bool
HubUiState::dragged_slot(&self) -> Option<usize>
HubUiState::start_drag(&mut self, slot: usize)
HubUiState::drop_drag(&mut self, target_slot: usize) -> Option<(usize, usize)>
HubUiState::cancel_drag(&mut self)
HubUiState::split_count(&self) -> u32
HubUiState::set_split_count(&mut self, count: u32)
HubUiState::clamp_split_count(&mut self, max: u32)
HubUiState::step_split_up(&mut self, max: u32)
HubUiState::step_split_down(&mut self)
HubUiState::dog_name_input(&self) -> &str
HubUiState::set_dog_name_input(&mut self, name: impl Into<String>)
HubUiState::status(&self) -> &str
HubUiState::set_status(&mut self, msg: impl Into<String>)
HubUiState::clear_status(&mut self)
HubUiState::selected_skill(&self) -> &str
HubUiState::select_skill(&mut self, skill_id: impl Into<String>)
HubUiState::journal_category(&self) -> game::journal::JournalCategory // The journal page shown.
HubUiState::select_journal_category(&mut self, category: game::journal::JournalCategory) // Opens a journal page, resetting the selected entry.
HubUiState::select_journal_entry(&mut self, index: usize, len: usize) // Selects an entry, keeping the index inside `len` entries.
HubUiState::trigger_level_up(&mut self, skill_name: &str, level: u32) // Triggers the level up banner for a skill. Replaces any existing banner and restarts timer.
HubUiState::add_xp_toast(&mut self, skill_id: &str, skill_name: &str, amount: f32) // Adds an XP gain toast. Merges into recent toast for same skill within 1.0s.
HubUiState::update_overlays(&mut self, dt: f32) // Advances timers for active level up banner and toasts.

rotland_ui/src/hub_ui/view.rs
pub struct DogView<'a> { name: String, mode: String, hunger: f32, health: f32, max_health: f32, age: u32, has_food_in_bag: bool, pack_inventory: Option<&'a Inventory>, pack_max_weight: f32, pack_slots: usize } // Read-only snapshot of dog state provided to dog screens.
pub struct FactionRepView { name: String, rep: i32, tier: String, color: String } // One faction's standing shown by the hub reputation panel (V10 N1).
pub struct CarryView { total_kg: f32, limit_kg: f32, quick_slots: usize } // Carry numbers for the bag header (V10 S5).
pub struct HubView<'a> { inventory: Option<&'a Inventory>, hotbar: Option<&'a Hotbar>, item_registry: Option<&'a ItemRegistry>, crafting: Option<&'a CraftingSystem>, recipe_registry: Option<&'a RecipeRegistry>, skills: Option<&'a SkillSystem>, skill_registry: Option<&'a SkillRegistry>, bounty_manager: Option<&'a BountyManager>, wallet: Option<&'a Wallet>, bank: Option<&'a Bank>, difficulty_settings: Option<&'a DifficultySettings>, difficulty_config: Option<&'a DifficultyConfigData>, dog: Option<DogView<'a>>, dogs_lost: Option<u32>, days_survived: i32, play_time_seconds: f64, kills: u32, kills_by_type: Option<&'a HashMap<String, u32>>, headshots: u32, deaths: u32, distance_metres: f32, trunk_inventory: Option<&'a Inventory>, trunk_max_weight: f32, storage_title: &'a str, list_label: &'a str, near_lit_campfire: bool, is_dead: bool, player_pos: glam::Vec3, health: Option<(f32, f32)>, equipped_weapon: Option<&'a str>, map: Option<crate::map_ui::MapView<'a>>, distress: DistressTabInfo, guild: Option<&'a GuildManager>, factions: Vec<FactionRepView>, clothing: Option<&'a ClothingState>, clothing_cfg: Option<&'a ClothingConfig>, carry: Option<CarryView>, journal: Option<&'a game::journal::Journal> } // Read-only snapshot of game state provided to player hub screens for rendering.
HubView<'a>::new() -> Self
HubView<'a>::is_in_hand(&self, item_id: &str) -> bool // Returns true if the item is currently held in hand or selected in hotbar.
HubView<'a>::player_dollars(&self) -> i32
HubView<'a>::bank_dollars(&self) -> i32
HubView<'a>::item_def<'s>(&'s self, id: &str) -> Option<&'s ItemDef>
HubView<'a>::item_name<'s>(&'s self, id: &'s str) -> &'s str
HubView<'a>::format_play_time(seconds: f64) -> String // Formats play time as "Xh YYm", matching Godot HubProfilePage.FormatPlayTime.
HubView<'a>::format_distance(metres: f32) -> String // Formats distance as "X m" or "X.XX km", matching Godot HubProfilePage.FormatDistance.
HubView<'a>::format_by_type(kills: &HashMap<String, u32>) -> String // Formats kills by type as "Walker 9, Runner 3", descending by count, then name.
HubView<'a>::format_best_skill(skills: &SkillSystem, registry: &SkillRegistry) -> String // Formats the player's highest skill as "Combat, level 5" or "None".
HubView<'a>::format_dog(dog: Option<&DogView>) -> String // Formats the player's dog status as "Rex (64/80 HP), together 3 days" or "No dog".

rotland_ui/src/hud/ammo.rs
pub fn format_ammo_text(ammo: Option<(u32, u32)>, attack_key: &str) -> Option<String> // Formats the ammo string for display or testing.
pub fn draw_ammo(painter: &egui::Painter, screen: &Rect, ammo: Option<(u32, u32)>, attack_key: &str, scale: f32,) // Draws the ammo readout in the bottom-right corner.

rotland_ui/src/hud/boat_motor.rs
pub struct MotorHudInfo { fuel_litres: f32, fuel_fraction: f32, health: f32, max_health: f32, broken: bool } // Live motor boat state for the readout.
MotorHudInfo::no_fuel(&self) -> bool // No fuel left: the engine cannot run (paddling only).
pub struct MotorKeyNames { forward: String, back: String, left: String, right: String, interact: String, refuel: String, repair: String } // Key names for the notices, read from the player's key settings (movement, interact) and the
pub struct MotorNoticeFlags { no_fuel_shown: bool, broken_shown: bool } // Which notices are already on screen for the current event (kept by the HUD manager).
pub struct MotorNotice { text: String } // A notice to show now: its text (the caller shows it as a warning).
pub fn fuel_label(info: &MotorHudInfo) -> String // The fuel bar's text: "12.0 L" or "0.0 L".
pub fn hull_label(info: &MotorHudInfo) -> String // The hull bar's text: "60/100" (rounded up, as the car shows it).
pub fn alert_text(info: &MotorHudInfo) -> Option<&'static str> // The alert above the readout, when the engine cannot run. None while it runs.
pub fn motor_notices(info: &MotorHudInfo, flags: &mut MotorNoticeFlags, keys: &MotorKeyNames,) -> Vec<MotorNotice> // The notices for this frame. Each one is returned once, on the frame its event starts; its flag
pub fn draw_motor_hud(painter: &egui::Painter, screen: &Rect, time: f64, info: &MotorHudInfo, scale: f32,) // Draws the motor boat readout at the bottom-right, where the car dashboard sits.

rotland_ui/src/hud/boosts.rs
pub const MEAL_PILLS: usize // How many meal buff pills the HUD row can show (the default slot count in data/nutrition.json).
pub struct MealHud { buff: MealBuff, seconds: f32 } // One meal buff pill (V10 S3).
pub struct BoostsHudInfo { heal_seconds: f32, adrenaline_seconds: f32, nvg_on: bool, nvg_charge_frac: f32, meals: [Option<MealHud>; MEAL_PILLS] } // Live boosts, night-vision battery and meal buffs snapshot passed from gameplay into the HUD.
BoostsHudInfo::has_any(&self) -> bool
pub fn draw_boosts(painter: &egui::Painter, screen: &Rect, boosts: Option<&BoostsHudInfo>, scale: f32, config: &HudConfig,) // Draws active boost timers and night-vision battery bar beside the vitals stack.

rotland_ui/src/hud/boss_bar.rs
pub fn draw(ctx: &egui::Context, name: &str, frac: f32) // Draws the boss name with its health bar, centred at the top. `frac` is health from 0 to 1.

rotland_ui/src/hud/chase_meter.rs
pub struct ChaseMeterInfo { level: u8, heat_fraction: f32 } // Live chase snapshot passed from gameplay into the HUD.
ChaseMeterInfo::new(level: u8, heat_fraction: f32) -> Self
pub fn draw_chase_meter(painter: &egui::Painter, screen: &Rect, info: Option<&ChaseMeterInfo>, scale: f32,) // Draws the chase bar and its pips. `info` is None by day, which hides it.

rotland_ui/src/hud/clock.rs
pub fn draw_clock(painter: &egui::Painter, screen: &Rect, hour: f32, day: u32, season: Option<&str>, scale: f32,) // Draws the game clock "Day N · HH:MM · Season" in the top-right corner.

rotland_ui/src/hud/comfort.rs
pub struct ComfortHudInfo { score: u32, max_score: u32, rest_fraction: f32, buff_seconds: f32, buff_total_seconds: f32 } // Live comfort snapshot passed from gameplay into the HUD.
pub fn draw_comfort(painter: &egui::Painter, screen: &Rect, info: Option<&ComfortHudInfo>, scale: f32,) // Draws the comfort pill (at camp) and the Rested buff pill.

rotland_ui/src/hud/compass.rs
pub struct CampHudInfo { angle_deg: f32, distance_metres: f32 } // Information for camp indicator on the compass.
CampHudInfo::new(angle_deg: f32, distance_metres: f32) -> Self
pub struct WaypointHudInfo { angle_deg: f32, distance_metres: f32 } // Information for player waypoint diamond indicator on the compass.
WaypointHudInfo::new(angle_deg: f32, distance_metres: f32) -> Self
pub struct CompassPinHudInfo { angle_deg: f32, distance_metres: f32, rgb: [u8; 3], label: String } // Information for a custom map pin indicator on the compass.
CompassPinHudInfo::new(angle_deg: f32, distance_metres: f32, rgb: [u8
pub fn format_pin_compass_text(label: &str, distance_metres: f32) -> String // Formats a pin's compass readout (`"Label 120 m"` or `"120 m"` when unlabeled).
pub fn draw_compass(painter: &egui::Painter, screen: &Rect, yaw_rad: f32, in_safe_zone: bool, camp: Option<&CampHudInfo>, waypoint: Option<&WaypointHudInfo>, pins: &[CompassPinHudInfo], scale: f32,) // Draws the compass strip along the top-centre of the screen.
pub struct WarCompassMarker { angle_deg: f32, distance_metres: f32, is_lord: bool, label: String } // One war compass marker shown on the top-edge compass strip (burning territory or Horde Lord).
pub fn format_war_distance(distance_metres: f32) -> String // Formats a compact war distance readout (`"850 m"` or `"1.4 km"`).
pub fn draw_war_markers(ctx: &egui::Context, markers: &[WarCompassMarker]) // Draws small war markers (burning territories and nearest Horde Lord) on the top-edge compass.

rotland_ui/src/hud/config.rs
pub fn parse_hex_color(hex: &str) -> Color32 // Parses a hex color string (#rrggbb or #rrggbbaa) into an egui Color32.
pub fn color_with_alpha(color: Color32, alpha_mult: f32) -> Color32 // Applies an alpha multiplier [0.0, 1.0] to a Color32.
pub struct DamageDirectionConfig { fade_duration_s: f32, arc_radius_fraction: f32, arc_span_deg: f32, arc_thickness_px: f32, color: String, alpha: f32 }
DamageDirectionConfig::color32(&self, alpha_mult: f32) -> Color32
pub struct PickupPopupConfig { fade_duration_s: f32, max_visible: usize, width_px: f32, height_px: f32, font_size_px: f32, bg_color: String, text_color: String, corner_radius_px: f32 }
PickupPopupConfig::bg_color32(&self, alpha_mult: f32) -> Color32
PickupPopupConfig::text_color32(&self, alpha_mult: f32) -> Color32
pub struct NotificationConfig { duration_s: f32, max_queue: usize, height_px: f32, font_size_px: f32, info_color: String, warning_color: String, danger_color: String, horde_color: String, bg_color: String, corner_radius_px: f32 }
pub struct HordeEventsConfig { near_distance_m: f32, special_seen_distance_m: f32, camp_wall_radius_m: f32, horde_min_size: usize, cooldown_horde_near_s: f32, cooldown_special_seen_s: f32, cooldown_camp_attack_s: f32, cooldown_wave_s: f32, cooldown_phase_s: f32 }
pub struct HudBarsConfig { corner_radius_px: f32, bg_color: String, trail_color: String, trail_shrink_rate: f32, trail_delay_s: f32, low_health_threshold: f32, low_stamina_threshold: f32, low_food_threshold: f32, low_water_threshold: f32, pulse_speed: f32, health_color: String, stamina_color: String, food_color: String, water_color: String }
HudBarsConfig::bg_color32(&self) -> Color32
HudBarsConfig::trail_color32(&self) -> Color32
HudBarsConfig::health_color32(&self) -> Color32
HudBarsConfig::stamina_color32(&self) -> Color32
HudBarsConfig::food_color32(&self) -> Color32
HudBarsConfig::water_color32(&self) -> Color32
pub struct HudConfig { damage_direction: DamageDirectionConfig, pickup_popup: PickupPopupConfig, notifications: NotificationConfig, horde_events: HordeEventsConfig, bars: HudBarsConfig }
HudConfig::load_default() -> Self
HudConfig::load(path: &Path) -> Self

rotland_ui/src/hud/crosshair.rs
pub fn draw_crosshair(painter: &egui::Painter, center: Pos2, scale: f32) // Draws the center crosshair: central dot with four ticks (up, down, left, right).

rotland_ui/src/hud/damage.rs
pub struct DamageIndicator { attacker_pos: Vec3, spawn_time: f64, duration: f32 } // A single active damage direction indicator.
DamageIndicator::new(attacker_pos: Vec3, spawn_time: f64, duration: f32) -> Self
DamageIndicator::is_expired(&self, now: f64) -> bool // Whether this indicator has finished its fade duration.
DamageIndicator::alpha(&self, now: f64) -> f32 // Remaining alpha fraction [0.0, 1.0].
pub fn draw_damage_indicators(painter: &egui::Painter, screen: &Rect, indicators: &[DamageIndicator], player_pos: Vec3, camera_yaw: f32, now: f64, scale: f32, config: &HudConfig,) // Draws all active damage direction indicators around the screen edges.

rotland_ui/src/hud/death.rs
pub fn draw_death_overlay(painter: &egui::Painter, screen: &Rect, msg: Option<&str>, scale: f32) // Draws the death overlay with red "YOU DIED" text and death details.

rotland_ui/src/hud/downed.rs
pub struct DownedHudInfo { bleed_remaining: f32, bleed_total: f32, revive_fraction: f32, revive_by: ReviveBy, has_bandage: bool } // Snapshot of the player's downed timer and revive state for the HUD.
pub fn draw_downed_bar(painter: &egui::Painter, screen: &Rect, info: &DownedHudInfo, scale: f32) // Draws a centered downed panel with `"DOWNED 23 s"`, bleed bar, revive progress, and hint.

rotland_ui/src/hud/draw.rs
pub fn draw_hud(ctx: &egui::Context, s: &HudState, icons: &mut IconCache) // Draws the HUD overlay using egui painter with explicit IconCache.

rotland_ui/src/hud/events.rs
pub fn direction_word_from_angle(bearing_deg: f32) -> &'static str // Maps a bearing in degrees [0.0, 360.0) to an 8-direction name.
pub fn direction_word_to_target(from: Vec3, to: Vec3) -> &'static str // Computes the 8-direction word from observer `from` to world target `to` on flat ground (X/Z).
pub enum EventKind { HordeNear, SpecialSeen, CampAttack, WaveIncoming, PhaseChange } // Category of HUD event for cooldown rate limiting.
pub struct EventCooldowns { horde_near: f64, special_seen: f64, camp_attack: f64, wave_incoming: f64, phase_change: f64 } // Per-event-type cooldown timer tracker to avoid spamming notifications.
EventCooldowns::new() -> Self
EventCooldowns::last_trigger(&self, kind: EventKind) -> f64 // Last trigger timestamp for the given event kind.
EventCooldowns::can_trigger(&self, kind: EventKind, now: f64, cooldown_s: f32) -> bool // Whether enough time has elapsed since the last notification of this kind.
EventCooldowns::record_trigger(&mut self, kind: EventKind, now: f64) // Records a trigger timestamp for this event kind.
EventCooldowns::try_trigger(&mut self, kind: EventKind, now: f64, cooldown_s: f32) -> bool // Attempts to trigger an event notification. If cooled down, updates timer and returns true.
pub struct HordeIndicator { horde_pos: Vec3, spawn_time: f64, duration: f32 } // A screen-edge arrow indicator pointing toward an active nearby horde.
HordeIndicator::new(horde_pos: Vec3, spawn_time: f64, duration: f32) -> Self
HordeIndicator::is_expired(&self, now: f64) -> bool
HordeIndicator::alpha(&self, now: f64) -> f32
pub fn draw_horde_arrows(painter: &egui::Painter, screen: &Rect, indicators: &[HordeIndicator], player_pos: Vec3, camera_yaw: f32, now: f64, scale: f32, config: &HudConfig,) // Draws small screen-edge indicator arrows pointing toward nearby hordes.

rotland_ui/src/hud/fatigue.rs
pub fn draw_fatigue_bar(painter: &Painter, screen: &Rect, value: Option<f32>, scale: f32) // Draws the fatigue bar; `value` is fatigue 0..=1 (None hides it).

rotland_ui/src/hud/fps.rs
pub const RESERVED_MINIMAP_SIZE: f32 // Reserved size of future minimap in top-left corner.
pub fn draw_fps(painter: &egui::Painter, screen: &Rect, fps: f32, scale: f32) // Draws the FPS counter below the reserved minimap region.

rotland_ui/src/hud/hint.rs
pub fn draw_hint(ctx: &egui::Context, text: &str) // Draws the tip box at the left-middle of the screen: dark rounded panel with 18 px text.

rotland_ui/src/hud/horse.rs
pub struct HorseTrustHudInfo { trust: f32, feeds: u32, feeds_needed: u32 } // Trust of the wild horse the player is near: trust out of 100 and the feeds so far.
pub struct TamedHorseHudInfo { name: String, mode: String, health: String } // The tamed horse's name and what it does now ("Follow" or "Stay").
pub fn draw_horse_trust(painter: &egui::Painter, screen: &Rect, info: Option<&HorseTrustHudInfo>, scale: f32) // Trust bar above the hotbar, bottom centre: clear of the player (screen centre) and the toast line.
pub fn draw_tamed_horse(painter: &egui::Painter, screen: &Rect, info: Option<&TamedHorseHudInfo>, scale: f32) // The tamed horse's strip, above the dog strip (bottom left).

rotland_ui/src/hud/hotbar.rs
pub fn draw_hotbar(painter: &egui::Painter, ctx: &egui::Context, screen: &Rect, slots: &[HotbarSlot], item_ids: Option<&[Option<String>]>, conditions: Option<&[Option<f32>]>, icons: &mut IconCache, scale: f32,) // Draws the player hotbar at the bottom-centre of the screen.

rotland_ui/src/hud/key_bar.rs
pub fn draw_key_bar(painter: &egui::Painter, screen: &Rect, key_help: Option<&str>, lift: f32, scale: f32) // Draws the key help strip in the bottom-right corner; `lift` is px above the bottom edge of its text.

rotland_ui/src/hud/layout.rs
pub struct PanelRect { name: &'static str, rect: Rect } // One HUD panel: a short name and where it was drawn this frame.
pub fn begin_frame(screen: Rect) // Clears the list at the start of the HUD draw and stores the screen rectangle.
pub fn note(name: &'static str, rect: Rect) // Notes one panel drawn this frame.
pub fn panels() -> Vec<PanelRect> // The panels noted this frame (a copy).
pub fn screen() -> Option<Rect> // The screen rectangle of the last HUD frame, if any frame ran.
pub fn overlaps(list: &[PanelRect]) -> Vec<(&'static str, &'static str)> // Pairs of panel names whose rectangles overlap (a touching edge does not count).
pub fn off_screen(list: &[PanelRect], screen: Rect) -> Vec<&'static str> // Names of panels that stick out of the screen.

rotland_ui/src/hud/manager.rs
pub struct Hud { damage_indicators: Vec<DamageIndicator>, pickup_popups: Vec<PickupPopup>, notifications: HudNotifications, vitals_trail: VitalsTrailState, config: HudConfig, player_pos: glam::Vec3, camera_yaw: f32, last_time: f64, car_out_of_fuel_notified: bool, motor_notices: super::boat_motor::MotorNoticeFlags, horde_indicators: Vec<HordeIndicator>, cooldowns: EventCooldowns } // The main HUD manager containing persistent UI state, transient effects, and notifications.
Hud::new() -> Self
Hud::on_damage(&mut self, from: glam::Vec3) // Triggered when the player takes damage from an attacker at world position `from`.
Hud::on_damage_at(&mut self, from: glam::Vec3, now: f64) // Triggered when the player takes damage from an attacker at world position `from` at timestamp `now`.
Hud::on_pickup(&mut self, item: &str, count: u32) // Triggered when the player picks up items: stacks above the hotbar and merges repeats.
Hud::on_pickup_at(&mut self, item: &str, count: u32, now: f64) // Triggered when the player picks up items at a specific timestamp.
Hud::on_horde_near(&mut self, horde_pos: glam::Vec3) // Triggered when a horde comes near: adds a screen-edge arrow pointing to the horde.
Hud::notify(&mut self, text: impl Into<String>, kind: NotificationKind) // Triggered when an event notification should be displayed (Info, Warning, Danger, Horde).
Hud::update(&mut self, dt: f32, now: f64, player_pos: glam::Vec3, camera_yaw: f32) // Ticks transient HUD effects, cleans up expired elements, and updates smooth vital trails.
Hud::update_vitals(&mut self, health: f32, stamina: f32, food_frac: Option<f32>, water_frac: Option<f32>, dt: f32,) // Updates vital bar trails from live vitals data.
Hud::populate_state(&self, state: &mut HudState) // Attaches persistent HUD state onto `HudState` before drawing.
Hud::draw(&mut self, ctx: &egui::Context, s: &HudState, icons: &mut IconCache, now: f64) // Draws the complete HUD using this instance's persistent effects and state.

rotland_ui/src/hud/medical.rs
pub struct ConditionChip { label: String, severity: f32, color: [u8; 3] } // One active condition chip.
ConditionChip::new(label: impl Into<String>, severity: f32, color: [u8
pub struct MedicalHudInfo { chips: Vec<ConditionChip> } // All condition chips shown this frame.
MedicalHudInfo::new(chips: Vec<ConditionChip>) -> Self
MedicalHudInfo::is_empty(&self) -> bool
pub fn medical_row_origin(screen: &Rect, scale: f32) -> Pos2 // Top-left corner of the medical row: right of the vitals bars, above the boost pills.
pub fn chip_width(label: &str, scale: f32) -> f32 // Width of one chip: a dot plus the label.
pub fn draw_medical_row(painter: &egui::Painter, screen: &Rect, medical: Option<&MedicalHudInfo>, scale: f32, config: &HudConfig,) // Draws the condition chips in one small row. Nothing when there is no condition.

rotland_ui/src/hud/mod.rs
pub mod ammo
pub mod boat_motor
pub mod boosts
pub mod boss_bar
pub mod chase_meter
pub mod clock
pub mod comfort
pub mod compass
pub mod config
pub mod crosshair
pub mod damage
pub mod death
pub mod downed
pub mod events
pub mod fps
pub mod horse
pub mod hint
pub mod hotbar
pub mod key_bar
pub mod layout
pub mod medical
pub mod notification
pub mod pickup
pub mod region_banner
pub mod safe_zone
pub mod scope
pub mod stealth
pub mod text
pub mod train
pub mod vehicle
pub mod vitals
pub mod fatigue
pub mod warmth
pub mod weight
pub mod world_event
pub mod icons

rotland_ui/src/hud/notification.rs
pub enum NotificationKind { Info, Warning, Danger, Horde } // Kind of notification event.
pub struct HudNotification { text: String, kind: NotificationKind, spawn_time: f64, duration: f32 } // A single active event notification.
HudNotification::new(text: impl Into<String>, kind: NotificationKind, spawn_time: f64, duration: f32) -> Self
HudNotification::alpha(&self, now: f64) -> f32 // Remaining alpha fraction [0.0, 1.0].
HudNotification::is_expired(&self, now: f64) -> bool // Whether the notification has expired.
pub struct HudNotifications { items: Vec<HudNotification> } // Small queue of notifications displayed at top center under the compass.
HudNotifications::new() -> Self
HudNotifications::push(&mut self, text: impl Into<String>, kind: NotificationKind) // Pushes a new notification with default duration (4.0s).
HudNotifications::push_at(&mut self, text: impl Into<String>, kind: NotificationKind, now: f64) // Pushes a new notification with timestamp and duration.
HudNotifications::push_with_duration(&mut self, text: impl Into<String>, kind: NotificationKind, now: f64, duration: f32,) // Pushes a new notification with explicit duration.
HudNotifications::update(&mut self, now: f64) // Removes expired notifications.
HudNotifications::len(&self) -> usize // Returns the number of currently active notifications.
HudNotifications::is_empty(&self) -> bool // Returns true if there are no active notifications.
pub fn notification_color(kind: NotificationKind, config: &HudConfig) -> engine::egui::Color32 // Returns the primary color for a notification kind from config.
pub fn draw_notifications(painter: &egui::Painter, screen: &Rect, notifications: &[HudNotification], now: f64, scale: f32, config: &HudConfig,) // Draws active notifications in a column top-center under the compass.

rotland_ui/src/hud/pickup.rs
pub struct PickupPopup { item_id: String, label: String, count: u32, spawn_time: f64, duration: f32 } // A single active pickup popup message.
PickupPopup::new(item_id: impl Into<String>, label: impl Into<String>, count: u32, spawn_time: f64, duration: f32) -> Self
PickupPopup::alpha(&self, now: f64) -> f32 // Returns remaining alpha fraction [0.0, 1.0].
PickupPopup::is_expired(&self, now: f64) -> bool // Whether the popup has faded out.
pub fn format_pickup_label(item_id: &str) -> String // Helper function to convert snake_case or raw ID to Title Case words.
pub fn push_or_merge_pickup(queue: &mut Vec<PickupPopup>, item_id: &str, label_opt: Option<&str>, count: u32, now: f64, duration: f32, max_visible: usize,) // Adds or merges an item pickup into a queue of popups.
pub fn draw_pickup_popups(painter: &egui::Painter, ctx: &egui::Context, screen: &Rect, popups: &[PickupPopup], icons: &mut IconCache, now: f64, scale: f32, config: &HudConfig,) // Draws the pickup popups stacked on the right side above the hotbar.

rotland_ui/src/hud/region_banner.rs
pub struct RegionBannerInfo { title: String, subtitle: Option<String>, alpha: f32 } // Display payload for the region entry banner.
pub fn draw_region_banner(painter: &egui::Painter, screen: &Rect, banner: Option<&RegionBannerInfo>, scale: f32,) // Draws the region entry banner at the top-centre of the screen when active.

rotland_ui/src/hud/safe_zone.rs
pub fn draw_safe_zone(painter: &egui::Painter, screen: &Rect, in_safe_zone: bool, scale: f32) // Draws the "Safe zone" label below the compass when inside a safe zone.

rotland_ui/src/hud/scope.rs
pub fn draw_scope_overlay(painter: &egui::Painter, screen: &Rect) // Draws the rifle scope overlay across the whole screen.

rotland_ui/src/hud/state.rs
pub struct HotbarSlot { label: String, count: u32, selected: bool } // One slot in the player hotbar (1..6).
pub struct KeyLabels { attack: String, key_help: Option<String> } // Dynamic key binding labels used by the HUD.
pub struct HudState { health: f32, max_health: f32, stamina: f32, max_stamina: f32, hour: f32, day: u32, season: Option<String>, heading_yaw: f32, hotbar: Vec<HotbarSlot>, ammo: Option<(u32, u32)>, fps: f32, food: Option<(f32, bool)>, water: Option<(f32, bool)>, fatigue: Option<f32>, warmth: Option<super::warmth::WarmthHudInfo>, message: Option<String>, dead: bool, held: HeldKind, dog: Option<DogHudInfo>, horse_trust: Option<super::horse::HorseTrustHudInfo>, tamed_horse: Option<super::horse::TamedHorseHudInfo>, in_safe_zone: bool, region_banner: Option<super::region_banner::RegionBannerInfo>, hub_open: bool, camp: Option<CampHudInfo>, waypoint: Option<WaypointHudInfo>, pins: Vec<CompassPinHudInfo>, scoped: bool, key_labels: KeyLabels, hotbar_item_ids: Option<Vec<Option<String>>>, hotbar_conditions: Option<Vec<Option<f32>>>, vehicle: Option<VehicleHudInfo>, motor_boat: Option<super::boat_motor::MotorHudInfo>, damage_indicators: Option<Vec<DamageIndicator>>, pickup_popups: Option<Vec<PickupPopup>>, notifications: Option<Vec<HudNotification>>, vitals_trail: Option<VitalsTrailState>, player_pos: Option<glam::Vec3>, horde_indicators: Option<Vec<HordeIndicator>>, downed: Option<DownedHudInfo>, boosts: Option<super::boosts::BoostsHudInfo>, comfort: Option<super::comfort::ComfortHudInfo>, medical: Option<super::medical::MedicalHudInfo>, mega_herd_warning: Option<String>, world_event: Option<super::world_event::WorldEventBannerInfo>, stealth: Option<super::stealth::StealthHudInfo>, weight: Option<WeightHudInfo>, chase_meter: Option<super::chase_meter::ChaseMeterInfo> } // The entire HUD state passed in from the game rules each frame.

rotland_ui/src/hud/stealth.rs
pub struct StealthHudInfo { visibility: f32, noise_radius_m: f32 } // Live stealth snapshot passed from gameplay into the HUD.
StealthHudInfo::new(visibility: f32, noise_radius_m: f32) -> Self
pub fn draw_stealth(painter: &egui::Painter, screen: &Rect, info: Option<&StealthHudInfo>, time: f64, scale: f32,) // Draws the eye with the visibility value and the noise rings.

rotland_ui/src/hud/text.rs
pub fn draw_outline_text(painter: &egui::Painter, pos: Pos2, anchor: Align2, text: &str, font_id: FontId, color: Color32,) // Draws text with a 1px dark drop-shadow outline for high contrast against any game background.
pub fn text_rect(painter: &egui::Painter, pos: Pos2, anchor: Align2, text: &str, font_id: FontId) -> egui::Rect // The rectangle a `draw_outline_text` call with these arguments covers (for `hud::layout`).

rotland_ui/src/hud/train.rs
pub struct TrainPickerHud { station: String, stops: Vec<String> } // The stop picker after pressing E at a station.
pub struct TrainHud { picker: Option<TrainPickerHud>, status: Option<String>, block: Option<String> } // Everything the train HUD shows this frame.
pub fn draw_train_hud(ctx: &egui::Context, hud: &TrainHud) // Draws the picker panel, or the short ride/block lines.

rotland_ui/src/hud/vehicle.rs
pub struct VehicleHudInfo { speed_kmh: f32, forward_speed: f32, rpm: f32, fuel_litres: f32, fuel_fraction: f32, health: f32, max_health: f32, lights_on: bool, handbrake: bool, is_wrecked: bool, is_empty: bool, is_flipped: bool, camera_label: &'static str } // Live driving state for the dashboard.
pub fn gear_label(info: &VehicleHudInfo) -> &'static str // The gear badge text: R/P/N/1-4.
pub fn draw_vehicle_hud(painter: &egui::Painter, screen: &Rect, time: f64, info: &VehicleHudInfo, scale: f32,) // Draws the driving dashboard card at the bottom-right, above the key help bar.

rotland_ui/src/hud/vehicle/bay_screen.rs
pub struct BayRow { id: String, name: String, state: String, fraction: Option<f32>, hint: String, enabled: bool } // One row in the bay: a wear part or an armor piece.
pub struct VehicleBayView { title: String, hull: String, fuel: String, rows: Vec<BayRow>, footer: String, status: String } // Everything the vehicle bay draws.
pub enum VehicleBayAction { Use, Close } // What the bay returned this frame.
pub struct VehicleBayUiState { selected: usize, status: String } // Picked row and the last status line, kept while the bay is open.
VehicleBayUiState::new() -> Self
VehicleBayUiState::clamp(&mut self, rows: usize) // Keeps the picked row inside a list that may have shrunk.
pub fn draw_vehicle_bay(ctx: &egui::Context, state: &mut VehicleBayUiState, view: &VehicleBayView,) -> Option<VehicleBayAction> // Draws the centred vehicle bay. Returns `Some` when the player acts or closes it.

rotland_ui/src/hud/vehicle/helpers.rs

rotland_ui/src/hud/vehicle/parts_panel.rs
pub struct PartRow { name: String, fraction: f32, state: String, item: String, patch_item: Option<String>, can_replace: bool } // One part row on the inspect panel.
pub struct PartsPanelInfo { title: String, rows: Vec<PartRow>, selected: usize, footer: String } // Everything the hood inspect panel draws.
pub fn part_colour(fraction: f32) -> Color32 // Bar colour: red when broken, orange when low, green when fine.
pub fn draw_parts_panel(painter: &egui::Painter, screen: &Rect, info: &PartsPanelInfo, scale: f32) // Draws the centred inspect panel.

rotland_ui/src/hud/vitals.rs
pub struct DogHudInfo { name: String, health: f32, max_health: f32, level: u32, specialty: &'static str } // Live information for pet dog HUD strip.
DogHudInfo::new(name: String, health: f32, max_health: f32) -> Self
DogHudInfo::with_training(mut self, level: u32, specialty: &'static str) -> Self // V10 N4: adds the dog's level and specialty to the strip.
pub struct VitalsTrailState { health_trail: f32, stamina_trail: f32, food_trail: f32, water_trail: f32, initialized: bool } // Persistent state for smooth "recent damage" trails on vital bars.
VitalsTrailState::new() -> Self
VitalsTrailState::update(&mut self, health: f32, stamina: f32, food_frac: Option<f32>, water_frac: Option<f32>, dt: f32, config: &HudBarsConfig,) // Updates vital bar trails toward current values using delta time.
pub fn draw_need_bars_polished(painter: &egui::Painter, screen: &Rect, time: f64, food: Option<(f32, bool)>, water: Option<(f32, bool)>, trail: Option<&VitalsTrailState>, scale: f32, config: &HudConfig,) // Draws polished food and water need bars with rounded ends, darker back, recent damage trail, and low pulse.
pub fn draw_dog_hud(painter: &egui::Painter, screen: &Rect, time: f64, dog: Option<&DogHudInfo>, scale: f32,) // Draws the pet dog's HUD strip above the needs bars, only when a dog is owned.

rotland_ui/src/hud/vitals/polished.rs
pub fn draw_vital_bars_polished(painter: &egui::Painter, screen: &Rect, health: f32, max_health: f32, stamina: f32, max_stamina: f32, trail: Option<&VitalsTrailState>, time: f64, scale: f32, config: &HudConfig,) // Draws polished player health and stamina bars with rounded ends, darker back, recent damage trail, and low pulse.

rotland_ui/src/hud/warmth.rs
pub enum WarmthHudState { Freezing, Cold, Comfy, Hot, Overheated } // Temperature band mirrored for HUD rendering without coupling UI to simulation crates.
pub struct WarmthHudInfo { value: f32, state: WarmthHudState, biome_tier: u8 } // Live body warmth snapshot passed from gameplay into the HUD.
WarmthHudInfo::new(value: f32, state: WarmthHudState, biome_tier: u8) -> Self
WarmthHudInfo::should_show(&self) -> bool // Shows the warmth bar whenever outside the core lands or not comfortable.
pub fn draw_warmth_bar(painter: &egui::Painter, screen: &Rect, time: f64, warmth: Option<&WarmthHudInfo>, scale: f32, config: &HudConfig,) // Draws the body warmth bar in the vitals stack (matching Food/Water style).

rotland_ui/src/hud/weight.rs
pub struct WeightHudInfo { total_kg: f32, limit_kg: f32, level: u8 } // Live carry weight snapshot passed from gameplay into the HUD.
WeightHudInfo::new(total_kg: f32, limit_kg: f32, level: u8) -> Self
WeightHudInfo::is_heavy(&self) -> bool // True while over the carry limit (the HUD line shows only then).
WeightHudInfo::label(&self) -> String // The weight text, e.g. "12.4 / 30 kg".
pub fn weight_text(total_kg: f32, limit_kg: f32) -> String // "12.4 / 30 kg": one decimal for the total, the limit without a needless ".0".
pub fn draw_weight(painter: &egui::Painter, screen: &Rect, info: Option<&WeightHudInfo>, scale: f32,) // Draws the weight pill (with a little weight dot) while the player is heavy.

rotland_ui/src/hud/world_event.rs
pub struct WorldEventBannerInfo { title: String, line: String, alpha: f32 } // Display payload for the world-event banner.
pub fn draw_world_event_banner(painter: &egui::Painter, screen: &Rect, banner: Option<&WorldEventBannerInfo>, scale: f32,) // Draws the world-event banner when one is active.

rotland_ui/src/icons.rs
pub struct IconCache { textures: HashMap<String, Option<TextureHandle>> } // Reusable cache for item icon textures in egui.
IconCache::new() -> Self // Creates an empty icon cache.
IconCache::icon(&mut self, ctx: &Context, item_id: &str) -> Option<TextureId> // Returns the egui `TextureId` for the given item id, loading and caching it on first request.
IconCache::icon_or_label(&mut self, ctx: &Context, item_id: Option<&str>, label: &str,) -> Option<TextureId> // Retrieves an icon for an explicit item id or falls back to resolving by item label/name.
IconCache::clear(&mut self) // Clears all cached texture handles.
pub fn label_to_item_id(label: &str) -> String // Maps short item names/labels (e.g. from `items.json` or `HotbarSlot::label`)

rotland_ui/src/keys_ui.rs
pub struct KeysUiState { waiting: Option<String>, conflict: Option<(String, String, u32)> } // UI state for the key rebinding panel.
KeysUiState::begin_rebind(&mut self, action: &str) // Puts the UI into waiting mode for `action`.
KeysUiState::cancel(&mut self) // Cancels any active rebind wait or conflict dialog.
KeysUiState::is_waiting(&self) -> bool // Returns true if currently waiting for a key press.
pub fn draw_keys(ui: &mut egui::Ui, bindings: &mut KeyBindings, state: &mut KeysUiState, pressed_key: Option<KeyCode>,) -> bool // Renders the key rebinding controls panel into an egui UI.

rotland_ui/src/lib.rs
pub mod camp_ui
pub mod endgame_ui
pub mod story_panel
pub mod bug_note
pub mod color
pub mod display
pub mod gunsmith_ui
pub mod graphics_presets
pub mod hub_ui
pub mod hud
pub mod post_look
pub mod stars
pub mod upscale_look
pub mod wind
pub mod keys_ui
pub mod map_ui
pub mod menus
pub mod metro_ui
pub mod orders_ui
pub mod region_ui
pub mod settings
pub mod shop_ui

rotland_ui/src/map_ui/action.rs
pub enum MapAction { AddMarker, RemoveMarker, AddPin, RemovePin, SetPlaceLooted, ToggleLayer, Close } // Actions returned from the map screen when buttons are pressed or mouse clicks occur.

rotland_ui/src/map_ui/draw.rs
pub fn map_height_for_screen(screen_height: f32) -> f32 // Pure: the map page height for a screen of the given height, in points (R60-11 fix 2).
pub fn draw_map(ui: &mut egui::Ui, state: &mut MapUiState, view: &MapView<'_>,) -> Option<MapAction> // Central drawing function for the full-screen map UI.

rotland_ui/src/map_ui/draw/helpers.rs

rotland_ui/src/map_ui/draw_city.rs
pub struct MapStreetsConfig { street_color: Color32, road_color: Color32, blocked_color: Color32, street_min_px: f32 } // Visual styling configuration for city streets and camp road on the big map.
MapStreetsConfig::load_default() -> Self
MapStreetsConfig::load(path: &std::path::Path) -> Self
pub fn draw_city_and_road(painter: &egui::Painter, state: &MapUiState, view: &MapView<'_>, rect: Rect, view_size: Vec2,) // Draws city streets, camp road, blocked street crosses, city/district labels, outer towns, and trailheads.

rotland_ui/src/map_ui/draw_city/streets.rs

rotland_ui/src/map_ui/draw_icons.rs
pub fn draw_camp_icon(painter: &egui::Painter, at: Pos2)
pub fn draw_camp_warning(painter: &egui::Painter, at: Pos2, text: &str)
pub fn camp_label_rect(painter: &egui::Painter, at: Pos2) -> Rect // Screen rect of the "Camp" word drawn by `draw_camp_icon` at `at`.
pub fn pen_label_rect(painter: &egui::Painter, at: Pos2, other: Pos2, name: &str) -> Rect // Screen rect of the pen name that `draw_pen_label` draws (same side rule).
pub fn draw_pen_label(painter: &egui::Painter, at: Pos2, other: Pos2, name: &str) // The name of a camp pen ("Stable" or "Kennel") beside its centre `at`. The label goes on the side
pub fn draw_building_icon(painter: &egui::Painter, at: Pos2, letter: &str, dim: bool)
pub fn draw_bounty_icon(painter: &egui::Painter, at: Pos2)
pub fn draw_mega_herd_icon(painter: &egui::Painter, at: Pos2, label: &str)
pub fn draw_car_icon(painter: &egui::Painter, at: Pos2)
pub fn draw_death_icon(painter: &egui::Painter, at: Pos2)
pub fn death_label_rect(painter: &egui::Painter, at: Pos2) -> Rect // Screen rect of the "Death" word that `draw_death_label` draws beside the skull at `at`.
pub fn draw_death_label(painter: &egui::Painter, at: Pos2) // The "Death" word beside the skull (v3.1 J3: placed by the greedy label pass, not by the icon).
pub fn mine_shop_label_rect(painter: &egui::Painter, at: Pos2, label: &str) -> Rect // Screen rect of the mine shop name drawn under its icon at `at` (see `draw_mine_shop_icon`).
pub fn draw_waypoint_icon(painter: &egui::Painter, at: Pos2)
pub fn draw_player_icon(painter: &egui::Painter, at: Pos2, yaw_rad: f32)
pub fn draw_town_icon(painter: &egui::Painter, at: Pos2, name: &str)
pub fn draw_signpost_icon(painter: &egui::Painter, at: Pos2)
pub fn draw_train_icon(painter: &egui::Painter, at: Pos2, name: &str) // R101: a station on the big map (a small rail square with the stop name).
pub fn draw_mine_shop_icon(painter: &egui::Painter, at: Pos2, label: &str) // MINE-6: ore shop at the mine entrance on the big map (gold square with "M" + label).

rotland_ui/src/map_ui/draw_lake.rs
pub struct MapLakeConfig { lake_name: String, water_color: Color32, shore_color: Color32, shore_width: f32, dock_color: Color32, dock_width: f32, village_lot_color: Color32, village_lot_outline: Color32, fishing_spot_color: Color32, fishing_spot_radius: f32, label_color: Color32, label_size: f32 } // Visual styling configuration for the lake on the big map.
MapLakeConfig::load_default() -> Self
MapLakeConfig::load(path: &Path) -> Self

rotland_ui/src/map_ui/draw_lake/render.rs
pub fn draw_lake(painter: &egui::Painter, state: &MapUiState, view: &MapView<'_>, rect: Rect, view_size: Vec2,) // Draws the lake polygon, shore outline, docks, boats, village lots, fishing spots, and label on the big map.

rotland_ui/src/map_ui/mod.rs

rotland_ui/src/map_ui/pins.rs
pub const PIN_HIT_PIXELS: f32 // Pixel hit radius when clicking a custom pin to remove it.
pub const PLACE_HIT_PIXELS: f32 // Pixel hit radius when clicking a discovered building or town to mark it looted.
pub struct NearbyPlaceTarget { id: String, name: String, is_looted: bool } // Nearby discovered building or town under the cursor, offered for quick "Mark Looted" toggling.
pub struct PinDraft { world_pos: Vec2, color: game::PinColor, label: String, nearby_place: Option<NearbyPlaceTarget>, just_opened: bool } // Active right-click pin-placement popup draft held in `MapUiState`.
PinDraft::new(world_pos: Vec2, color: game::PinColor, nearby_place: Option<NearbyPlaceTarget>,) -> Self
pub fn building_display_name(building_type: &str) -> &'static str // Human-readable building name for map tooltips and looted-place labels.
pub fn is_building_looted(building: &game::MapBuilding, pins: &game::MapPinsState) -> bool // Returns whether a discovered building counts as looted (from crates or manual mark).
pub fn hit_test_pin(pins: &[game::MapPin], local_screen: Vec2, centre: Vec2, scale: f32, view_size: Vec2, hit_px: f32,) -> Option<u64> // Returns the nearest custom pin id within `hit_px` of `local_screen`, if any.
pub fn hit_test_place(view: &MapView<'_>, local_screen: Vec2, centre: Vec2, scale: f32, view_size: Vec2, hit_px: f32,) -> Option<NearbyPlaceTarget> // Returns the nearest discovered building or town within `hit_px` of `local_screen`.

rotland_ui/src/map_ui/pins_draw.rs
pub fn draw_town_marker(painter: &egui::Painter, at: Pos2, name: &str, looted: bool) // Draws a town icon, dimming it and adding "(Looted)" when marked looted.
pub fn draw_pin_icon(painter: &egui::Painter, at: Pos2, color: game::PinColor, label: &str,) // Draws a custom player pin (teardrop head + stem + short label) at screen position `at`.
pub fn draw_trader_icon(painter: &egui::Painter, at: Pos2, label: &str) // Draws a trader marker on the big map.
pub fn draw_mine_icon(painter: &egui::Painter, at: Pos2) // Draws the mine entrance marker on the big map.

rotland_ui/src/map_ui/state.rs
pub struct MapUiState { centre: Vec2, zoom_index: usize, texture: Option<egui::TextureHandle>, texture_bounds: Option<(Vec2, Vec2)>, cached_version: u64, streets_cfg: MapStreetsConfig, lake_cfg: MapLakeConfig, metro_cfg: MetroMapConfig, trader_stall_offset: Vec2, last_pin_color: game::PinColor, pin_draft: Option<PinDraft>, last_popup_rect: Option<egui::Rect> } // Persistent interactive state of the map view.
MapUiState::new() -> Self
MapUiState::scale(&self) -> f32 // Screen pixels per metre at current zoom level.
MapUiState::zoom(&mut self, direction: i32) // Zooms in (+1) or out (-1), clamped to the available scales.
MapUiState::pan(&mut self, screen_delta: egui::Vec2) // Pans the map by screen pixel delta.
MapUiState::centre_on(&mut self, world: Vec2) // Centres the camera on a specific world XZ coordinate.
MapUiState::centre_on_player(&mut self, player_pos: Option<Vec2>) -> bool // Centres on the player's position if present.
MapUiState::explored_fingerprint(explore: &game::MapExplore) -> u64 // Computes a lightweight fingerprint of explored chunks to detect changes.
MapUiState::ensure_texture(&mut self, ctx: &egui::Context, generator: Option<&world::WorldGenerator>, explore: &game::MapExplore,) // Rebuilds the tile texture if the explored chunks have changed.

rotland_ui/src/map_ui/view.rs
pub struct MapView<'a> { player_pos: Option<Vec2>, player_yaw: f32, map_state: &'a game::MapState, map_pins: &'a game::MapPinsState, generator: Option<&'a world::WorldGenerator>, camps: &'a [Vec2], pen_marks: &'a [(Vec2, &'static str)], boats: &'a [(Vec2, f32)], motor_marker: Option<Vec2>, horse: Option<(Vec2, f32)>, bounties: &'a [game::BountyDef], camp_warning: Option<&'a str>, job_pins: &'a [game::MapMarker], job_notes: &'a [String], mega_herds: &'a [(Vec2, String)], mine_shop: Option<(Vec2, &'a str)> } // Read-only snapshot of the world and player state used by the map renderer.

rotland_ui/src/menus.rs
pub mod menus_draw
pub mod new_game
pub mod theme
pub enum SlotState { Empty, Damaged, Filled } // State of a save slot file.
pub struct SlotSummary { state: SlotState, day: i32, play_time_s: f32, difficulty: String, saved_at: String } // Metadata summary of one save slot shown in the SlotPicker cards.
pub enum SlotMode { Continue, NewGame } // How the slot picker was opened from the main menu.
pub enum Screen { Main, SlotPicker, NewGameSetup, Settings, Paused, None } // The currently active menu screen.
pub enum MenuAction { NewGame, Continue, DeleteSlot, Resume, SaveAndQuitToMenu, Quit, SettingsChanged } // Actions chosen by the player in the menus.
pub struct Menus { screen: Screen, settings: Settings, pending_delete: Option<u8>, save_path: Option<PathBuf>, keys: game::KeyBindings, keys_ui: crate::keys_ui::KeysUiState, new_game: new_game::NewGameSetupState, pressed_key: Option<winit::keyboard::KeyCode> } // Menu state machine controlling current screen, settings, and slot selection.
Menus::new(settings: Settings) -> Self // Creates menus starting on the Main menu.
Menus::in_game(settings: Settings) -> Self // Creates menus for gameplay (starts closed: Screen::None).
Menus::set_save_path(&mut self, path: PathBuf)
Menus::screen(&self) -> &Screen
Menus::set_screen(&mut self, screen: Screen)
Menus::is_open(&self) -> bool // True while any menu is open (screen is not Screen::None).
Menus::wants_cursor(&self) -> bool // True when the mouse cursor should be free and visible.
Menus::on_escape(&mut self) // Handles Escape key transitions:
Menus::any_slot_filled(slots: &[SlotSummary // Returns true if at least one save slot is filled.
Menus::press_continue(&mut self, slots: &[SlotSummary // Opens SlotPicker if any save slot is filled, returning true if transitioned.
Menus::press_new_game(&mut self) // Opens SlotPicker in NewGame mode.
Menus::press_settings(&mut self) // Opens Settings, recording the current screen as the return destination.
Menus::press_back(&mut self) // Returns from Settings to the previous screen and persists settings to disk.
Menus::request_delete_slot(&mut self, slot: u8) // Opens delete confirmation dialog for the given slot.
Menus::confirm_delete(&mut self) -> Option<MenuAction> // Confirms slot deletion, returning `MenuAction::DeleteSlot`.
Menus::cancel_delete(&mut self) // Cancels slot deletion dialog.
Menus::is_confirm_delete_open(&self) -> bool // True while the delete confirmation dialog is visible.
Menus::save_settings(&self) -> bool // Saves settings to the configured save path (never panics).
Menus::ui(&mut self, ctx: &egui::Context, slots: &[SlotSummary // Draws the current screen using egui and returns any action picked by the player.

rotland_ui/src/menus/menus_draw.rs
pub fn draw(menus: &mut Menus, ctx: &egui::Context, slots: &[SlotSummary // Main drawing entry point.

rotland_ui/src/menus/menus_draw/menus_draw_settings.rs
pub fn draw_settings(menus: &mut Menus, ui: &mut egui::Ui, screen_height: f32, scale: f32,) -> Option<MenuAction>

rotland_ui/src/menus/menus_draw/menus_draw_settings/audio.rs

rotland_ui/src/menus/menus_draw/menus_draw_settings/controls.rs

rotland_ui/src/menus/menus_draw/menus_draw_settings/gameplay.rs

rotland_ui/src/menus/menus_draw/menus_draw_settings/row.rs

rotland_ui/src/menus/menus_draw/menus_draw_settings/video.rs

rotland_ui/src/menus/menus_draw/menus_draw_slots.rs
pub fn format_play_time(seconds: f32) -> String // Formats play time seconds as "h:mm".
pub fn format_saved_at(saved_at: &str) -> String // Formats saved_at timestamp string cleanly.
pub fn draw_slot_picker(menus: &mut Menus, ui: &mut egui::Ui, slots: &[SlotSummary
pub fn draw_delete_confirm(menus: &mut Menus, ctx: &egui::Context, slot: u8, scale: f32,) -> Option<MenuAction>

rotland_ui/src/menus/menus_draw/menus_draw_slots/card.rs

rotland_ui/src/menus/new_game/draw.rs
pub fn draw_setup(menus: &mut Menus, ui: &mut egui::Ui, slot: u8, scale: f32,) -> Option<MenuAction> // Draws the setup screen and returns the start action when the player presses Start.

rotland_ui/src/menus/new_game/mod.rs
pub mod draw
pub struct NewGameSetupState { slot: u8, setup: NewGameSetup, professions: Option<ProfessionsData>, traits: Option<TraitsData>, difficulty: Option<game::DifficultyConfigData>, error: Option<String>, boons: Vec<game::endgame::BoonDef>, picked_boon: Option<String>, boons_loaded: bool } // State of the setup screen, kept in `Menus` between frames.
NewGameSetupState::open(&mut self, slot: u8) // Opens the screen for a slot, loading the data and starting on the first profession.
NewGameSetupState::ensure_data(&mut self) // Loads the data files once (a missing file is shown on the screen, not a crash).
NewGameSetupState::points_left(&self) -> i32 // Points left for traits (0 until the data is loaded).
NewGameSetupState::max_traits(&self) -> usize // How many traits may be picked (3 until the data is loaded).
NewGameSetupState::can_toggle(&self, id: &str) -> bool // True when the trait may be picked or dropped now.
NewGameSetupState::toggle_trait(&mut self, id: &str) -> bool // Picks or drops a trait.
NewGameSetupState::set_boons(&mut self, boons: Vec<game::endgame::BoonDef>) // Fills the legacy boon picker once per opening; the first offer is picked by default.
NewGameSetupState::can_start(&self) -> bool // True when the setup is complete enough to start a world.

rotland_ui/src/menus/theme.rs

rotland_ui/src/menus/theme/paint.rs
pub fn panel_frame(scale: f32, border_color: Color32) -> Frame // Standard dark charcoal panel frame with subtle border and scaled padding.
pub fn paint_top_accent(ui: &egui::Ui, rect: Rect, color: Color32, scale: f32) // Paints a crisp 3px accent stripe along the top edge of a panel rect.
pub fn paint_divider(ui: &mut egui::Ui, width: f32, scale: f32) // Draws a thin horizontal separator rule across `width`.
pub fn paint_left_gradient(painter: &egui::Painter, rect: Rect) // Paints a smooth dark charcoal gradient over the left half of `rect`, leaving the right half clear.

rotland_ui/src/menus/theme/palette.rs
pub const PANEL_BG: Color32
pub const CARD_BG: Color32
pub const CARD_EMPTY_BG: Color32
pub const BORDER: Color32
pub const DIVIDER: Color32
pub const ACCENT: Color32
pub const ACCENT_HOVER: Color32
pub const ACCENT_SUBTLE: Color32
pub const TEXT_PRIMARY: Color32
pub const TEXT_MUTED: Color32
pub const TEXT_DISABLED: Color32
pub const SAFE: Color32
pub const SAFE_HOVER: Color32
pub const DANGER: Color32
pub const DANGER_HOVER: Color32
pub const PAUSE_DIM: Color32
pub const SETTINGS_DIM: Color32
pub const MODAL_DIM: Color32
pub const CORNER_PANEL: f32
pub const CORNER_CONTROL: f32
pub const BTN_HEIGHT: f32
pub const BTN_HEIGHT_COMPACT: f32
pub const FONT_TITLE: f32
pub const FONT_HEADING: f32
pub const FONT_SUBHEADING: f32
pub const FONT_BUTTON: f32
pub const FONT_BODY: f32
pub const FONT_HELP: f32

rotland_ui/src/menus/theme/scale.rs
pub fn ui_scale(screen_height: f32) -> f32 // Computes a responsive UI scale factor from screen height (1.0 at 720p, ~1.5 at 1080p, 1.85 at 1440p).
pub fn radius(base: f32, scale: f32) -> CornerRadius // Scales a corner radius and clamps it to `u8`.
pub fn margin(base: f32, scale: f32) -> Margin // Scales a uniform margin and clamps it to `i8`.

rotland_ui/src/menus/theme/style.rs
pub fn with_menu_style<R>(ctx: &egui::Context, scale: f32, f: impl FnOnce() -> R) -> R // Applies the menu `Style` to `ctx` only for the duration of `f`, restoring the previous style afterward.

rotland_ui/src/menus/theme/widgets.rs
pub enum ButtonTone { Default, Primary, Safe, Danger } // Semantic color tone for [`menu_button`].
pub fn menu_button(ui: &mut egui::Ui, label: &str, size: Vec2, scale: f32, tone: ButtonTone, enabled: bool,) -> Response // Wide, left-aligned menu button with a colored left accent bar on hover/focus.
pub fn tab_button(ui: &mut egui::Ui, label: &str, width: f32, scale: f32, selected: bool,) -> Response // Top tab button for the Settings screen with a bottom rust-orange indicator when active.
pub fn status_badge(ui: &mut egui::Ui, label: &str, color: Color32, scale: f32) // Compact pill status badge (e.g., ACTIVE / EMPTY / DAMAGED on save cards).

rotland_ui/src/metro_ui/draw_map.rs

rotland_ui/src/metro_ui/draw_map/config.rs
pub struct MetroMapConfig { outline_color: Color32, street_color: Color32, label_size: f32, label_color: Color32, rooftop: RooftopMapLabels, r45: R45MapLabels, r46a: R46aMapLabels } // Colours and label size from `data/map.json` (`metro_*` keys).
MetroMapConfig::load(json: &str) -> Self // Reads the `metro_*` keys of a `data/map.json` text. Missing or bad keys keep their defaults.
MetroMapConfig::load_default() -> Self // Reads `data/map.json` from the repo; a missing file gives the defaults.

rotland_ui/src/metro_ui/draw_map/draw.rs
pub fn draw_metro_map(painter: &egui::Painter, state: &MapUiState, explore: &game::MapExplore, layout: &MetroLayout, metro: Option<&MetroWorld>, cfg: &MetroMapConfig, rect: Rect, view_size: Vec2,) // Draws New Halden on the big map: outline, explored streets and the label, once discovered.

rotland_ui/src/metro_ui/draw_map/labels.rs
pub struct R45MapLabels { park: String, stadium: String } // Labels for the R45 park and stadium centres, from `park.json` / `stadium.json` (`mapLabel`).
pub fn r45_label_for(at: Vec2, park: Option<Vec2>, stadium: Option<Vec2>, labels: &R45MapLabels,) -> Option<&str> // The R45 label for the mark at `at`: the park label at the park centre, the stadium label at
pub struct R46aMapLabels { subway: String } // The subway label, from `data/subway.json` (`mapLabel`). Empty = no label.
pub fn r46a_label_for<'a>(at: Vec2, centres: &[Vec2], labels: &'a R46aMapLabels) -> Option<&'a str> // The R46a subway label for the mark at `at`: the label when `at` is a station centre (one of
pub struct RooftopMapLabels { safe_house: String, rooftop_camp: String } // Labels for the two R44 rooftop towers, from `data/safe_house.json` (`mapLabel`).
pub fn rooftop_label_for(tower: usize, safe: Option<usize>, camp: Option<usize>, labels: &RooftopMapLabels,) -> Option<&str> // The label for `tower`, when it is the safe house tower or the rooftop camp tower.

rotland_ui/src/metro_ui/draw_map_tunnels.rs
pub struct R46bMapLines { segments: Vec<(Vec2, Vec2)> } // The tunnel lines of the map, as world XZ segments (one per tunnel).
R46bMapLines::from_layout(layout: &MetroLayout) -> Self // The lines of the New Halden subway tunnels, from the station layout.
pub fn r46b_tunnel_segments(stations: &[SubwayStation], tunnels: &[SubwayTunnel]) -> Vec<(Vec2, Vec2)> // One segment per tunnel, from the centre of its `from` station to the centre of its `to`
pub fn clip_segment(a: Vec2, b: Vec2, min: Vec2, max: Vec2) -> Option<(Vec2, Vec2)> // Liang-Barsky clip of the segment `a`-`b` to the box `[min, max]`. None when no part of it is
pub fn draw_tunnel_lines(painter: &egui::Painter, lines: &R46bMapLines, to_screen: &impl Fn(Vec2) -> Pos2, rect: Rect, cfg: &MetroMapConfig,) // Draws the tunnel lines. `to_screen` maps world XZ to screen points; each line is clipped to the

rotland_ui/src/metro_ui/haze.rs
pub struct MetroHazeConfig { color: Vec3, fog_start: f32, fog_end: f32, blend_m: f32, skyline_fog_start: f32, skyline_fog_end: f32 } // Haze values from `data/sky.json` `metro_haze`.
MetroHazeConfig::load(json: &str) -> Self // Reads `metro_haze` from a `data/sky.json` text. Missing or bad keys keep their defaults.
MetroHazeConfig::load_default() -> Self // Reads `data/sky.json` from the repo; a missing file gives the defaults.
pub fn city_signed_distance(p: Vec2, site: &MetroSite) -> f32 // Signed distance from world point `p` to the city square: negative inside.
pub fn haze_weight(signed_dist: f32, blend_m: f32) -> f32 // Haze strength: 1.0 inside or on the city edge, smooth fall-off to 0.0 at `blend_m` outside.
pub fn blend_fog(base_color: Vec3, base_begin: f32, base_end: f32, cfg: &MetroHazeConfig, weight: f32,) -> (Vec3, f32, f32) // Blends the base fog toward the haze by `weight`: colour, begin and end all lerp.
pub fn skyline_fog(cfg: &MetroHazeConfig, base_color: Vec3) -> (Vec3, f32, f32) // Fog for the far skyline: capped haze colour with the skyline begin and end distances.

rotland_ui/src/metro_ui/minimap.rs
pub struct MinimapStreet { a: Vec2, b: Vec2, width_px: f32, avenue: bool } // Width of a street in minimap pixels, before the minimap scale.
pub fn minimap_streets(layout: &MetroLayout, player_xz: Vec2, radius_m: f32, radius_px: f32, street_min_px: f32,) -> Vec<MinimapStreet> // Streets that reach the minimap disc around `player_xz` (world XZ), with their pixel offsets.

rotland_ui/src/metro_ui/mod.rs
pub mod draw_map
pub mod draw_map_tunnels
pub mod haze
pub mod minimap
pub mod outline

rotland_ui/src/metro_ui/outline.rs
pub fn site_corners(site: &MetroSite) -> [Vec2 // The four world-space corners of the city square.
pub fn discovered(site: &MetroSite, explore: &game::MapExplore) -> bool // True once any sample point over the square is revealed on the explore map.
pub fn streets_on_map<'a>(layout: &'a MetroLayout, explore: &game::MapExplore,) -> Vec<&'a MetroStreet> // The streets whose midpoint cell is revealed (so only explored streets are drawn).

rotland_ui/src/orders_ui.rs
pub const WHEEL_RADIUS: f32 // Radius of the label ring.
pub const WHEEL_INNER_RADIUS: f32 // Radius of the empty middle.
pub const WHEEL_PAD: f32 // Extra space drawn around the ring for the background.
pub fn slot_center(center: Pos2, radius: f32, slot: usize, slots: usize) -> Pos2 // Centre of a slot on the ring: slot 0 at the top, clockwise.
pub fn draw_order_wheel(ctx: &egui::Context, hovered: Option<usize>) // Draws the wheel in the middle of the screen with the hovered slot lit.

rotland_ui/src/post_look.rs
pub struct Exposure { filmic: f32, aces: f32, agx: f32 } // Exposure per curve (each curve is set so 0.18 grey lands near the same brightness).
pub struct GlowData { threshold: f32, strength: f32 } // Glow: the bright cut (linear light) and how much is added.
pub struct FxaaData { edge_threshold: f32, edge_relative: f32, blend: f32 } // Edge filter: absolute and relative contrast needed to act, and how much is blended.
pub struct PostLookData { curve: String, exposure: Exposure, glow: GlowData, fxaa: FxaaData } // The whole of `data/post_look.json`.
PostLookData::from_repo() -> Result<Self, String> // Reads `data/post_look.json` from the repo.
PostLookData::curve(&self) -> Curve // The curve named in the file. An unknown name is logged and AgX is used.
PostLookData::exposure_for(&self, curve: Curve) -> f32 // The exposure of `curve`.
PostLookData::glow(&self) -> Glow
PostLookData::fxaa(&self) -> FxaaUniform
pub fn cached() -> &'static PostLookData // The look read once per run (falls back to the built-in values).

rotland_ui/src/region_ui/factions.rs

rotland_ui/src/region_ui/map.rs

rotland_ui/src/region_ui/mod.rs
pub fn draw(ctx: &egui::Context, cfg: &RegionConfig, state: &RegionState, ui_state: &mut RegionUiState, player_xz: [f32 // Draws the full-screen REGION MAP overlay when open, returning close/order requests.

rotland_ui/src/region_ui/panel.rs

rotland_ui/src/region_ui/state.rs
pub struct FactionColor { id: String, name: String, rgb: [u8; 3] } // Display metadata and swatch color for one faction from `data/factions.json`.
pub struct LeaderOption { id: String, label: String } // One camp survivor that can be assigned as a holding leader.
pub struct WarLogEntry { day: i32, text: String } // One region event entry shown in the War log tab.
pub enum RegionTab { Territory, Factions, WarLog } // Active right-hand panel tab on the region map screen.
pub struct RegionUiOut { close: bool, order: Option<RegionOrder> } // Output returned each frame by `region_ui::draw` for the game layer to apply.
pub struct RegionUiState { selected: Option<String>, caravan_target: Option<String>, squad_target: Option<String>, squad_size: Option<u32>, tab: RegionTab, order_error: Option<(String, String)>, centres: Vec<(String, [i32; 2])> } // Persistent UI state for the full-screen region map while open.
RegionUiState::set_error(&mut self, territory: &str, message: String) // Records an order failure message for `territory`.
RegionUiState::clear_error(&mut self) // Clears any visible order failure message.
pub fn owner_color(owner: &str, factions: &[FactionColor]) -> Color32 // Circle fill color for a territory owner id.
pub fn owner_label(owner: &str, factions: &[FactionColor]) -> String // Human-readable display label for a territory owner id.
pub fn map_bounds(cfg: &RegionConfig) -> ([f32 // World-space bounding box `(min_xz, max_xz)` covering all territory centers.
pub fn fit_scale(bounds: ([f32 // Uniform pixels-per-metre scale that fits `bounds` inside `rect` with `pad` pixels on each edge.
pub fn world_to_canvas(world: [f32 // Maps world `[x, z]` onto screen pixels inside `rect`, centered with uniform scale.
pub fn territory_screen_radius(def: &TerritoryDef, px_per_metre: f32) -> f32 // Screen pixel radius for one territory circle.
pub fn hit_test_territory(territories: &[TerritoryDef], pointer: Pos2, bounds: ([f32 // Finds the clicked territory; prefers smaller overlapping circles (e.g. mall inside city).

rotland_ui/src/region_ui/war_log.rs

rotland_ui/src/settings.rs
pub const MIN_SENSITIVITY: f32
pub const MAX_SENSITIVITY: f32
pub const MIN_FOV: f32
pub const MAX_FOV: f32
pub const MIN_RENDER_SCALE: f32
pub const MAX_RENDER_SCALE: f32
pub struct Settings { mouse_sensitivity: f32, invert_y: bool, field_of_view: f32, render_scale: f32, vsync: bool, fxaa: bool, gore: String, master_volume: f32, music_volume: f32, sfx_volume: f32, show_fps: bool, show_minimap: bool, graphics_preset: String, key_bindings: std::collections::HashMap<String, u32> } // Player settings saved to `<data_dir>/rotland-rust/settings.json`.
Settings::gore_limbs(&self) -> bool // Keeps every value within its valid range so manual edits cannot break gameplay.
Settings::clamp(&mut self)
Settings::apply_preset(&mut self, p: Preset, cfg: &GraphicsPresetsData) // Writes the render scale of `p` into the settings (R54-01). Nothing else changes.
Settings::load<P: AsRef<Path>>(path: P) -> Self // Loads settings from `path`. Missing or invalid JSON falls back to default settings without panicking.
Settings::save<P: AsRef<Path>>(&self, path: P) -> bool // Saves settings as JSON to `path`. Returns true on success or false on failure.
pub fn settings_path() -> PathBuf // Returns `<data_dir>/rotland-rust/settings.json` where `data_dir` is `$XDG_DATA_HOME` or `~/.local/share`.

rotland_ui/src/shop_ui/mine_shop.rs
pub enum MineShopAction { SellOre, SellAllOres, Buy, Close } // Action produced by the mine shop screen; caller applies it to game state.
pub struct MineShopOreRow { item_id: String, name: String, color_hex: String, price_each: i32, count_in_bag: u32 } // One ore row in the "Sell ores" column.
pub struct MineShopBuyRow { item_id: String, name: String, description: String, color_hex: String, price: i32, stock_qty: u32, blocker: Option<BuyBlocker> } // One gear row in the "Buy" column.
pub struct MineShopView { title: String, player_dollars: i32, total_ore_units: u32, total_ore_dollars: i32, ores: Vec<MineShopOreRow>, buy_items: Vec<MineShopBuyRow> } // Read-only snapshot passed to [`draw_mine_shop`].
pub struct MineShopUiState { status: String } // Persistent UI state for the mine shop screen.
MineShopUiState::set_status(&mut self, msg: impl Into<String>)
MineShopUiState::status(&self) -> &str
pub fn draw_mine_shop(ctx: &egui::Context, state: &mut MineShopUiState, view: &MineShopView, mut icons: Option<&mut IconCache>,) -> Option<MineShopAction> // Draws the centered mine entrance shop screen. Escape or Close returns `MineShopAction::Close`.

rotland_ui/src/shop_ui/mod.rs
pub mod mine_shop

rotland_ui/src/stars.rs
pub struct StarsData { sun_fade_start: f32, sun_fade_end: f32, cloud_hide: f32, density: f32, chance: f32, radius: f32, brightness: f32, tint: [f32; 3] } // The whole of `data/stars.json`.
StarsData::from_repo() -> Result<Self, String> // Reads `data/stars.json` from the repo.
StarsData::visibility(&self, sun_height: f32, cloud_cover: f32) -> f32 // Star visibility 0..1: night (from the sun's height) times the part of the sky the clouds leave.
StarsData::uniforms(&self, visibility: f32) -> ([f32 // The sky uniform values for stars: `stars` = [visibility, density, chance, radius],
pub fn cached() -> &'static StarsData // The star numbers read once per run (falls back to the built-in values).

rotland_ui/src/story_panel.rs
pub struct StoryPanel { open: bool, title: String, text: String, choices: Vec<(String, String)> } // What the panel shows: an open note page, or the ending with its choice buttons.
StoryPanel::show_note(&mut self, title: &str, text: &str) // Opens a note page (closes any ending choice).
StoryPanel::show_ending(&mut self, title: &str, text: &str, choices: Vec<(String, String)>) // Opens the ending page with its choice buttons.
StoryPanel::is_open(&self) -> bool
StoryPanel::close(&mut self)
pub fn draw(ctx: &egui::Context, panel: &mut StoryPanel) -> Option<String> // Draws the open panel. Returns the id of the ending button the player clicked or picked with

rotland_ui/src/upscale_look.rs
pub struct UpscaleData { sharpness_stops: f32 }
UpscaleData::from_repo() -> Result<Self, String> // Reads `data/upscale.json` from the repo.
pub fn sharpness_stops() -> f32 // The sharpness read once per run.

rotland_ui/src/wind.rs
pub struct WindData { sway_m: f32, per_wind_mps_m: f32, max_sway_m: f32, period_s: f32, phase_per_m: f32, full_height_m: f32, swaying_prefixes: Vec<String> } // The whole of `data/wind.json`.
WindData::from_repo() -> Result<Self, String> // Reads `data/wind.json` from the repo.
WindData::sways(&self, id: &str) -> bool // True when a prop with this id sways in the wind.
WindData::amplitude(&self, wind_speed: f32) -> f32 // Sway amplitude (metres) for a weather wind speed (m/s), capped at `max_sway_m`.
WindData::uniforms(&self, time: f32, wind: [f32 // The two uniform vec4s the shaders read (`wind`, `wind2`) for this frame.
pub fn cached() -> &'static WindData // The wind look read once per run (falls back to the built-in values).
