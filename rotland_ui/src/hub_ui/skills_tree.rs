//! egui 0.37 skill tree screen: 10 skills on the left, XP progress, book boosts, and 5-level perk picks on the right.

use engine::egui::{
    self, vec2, Color32, CornerRadius, Frame, Margin, ProgressBar, RichText, ScrollArea, Sense,
    Stroke,
};
use game::{PerkDef, PerkTier, SkillDef, SkillSystem};

use super::action::HubAction;
use super::state::HubUiState;
use super::view::HubView;

const LEFT_COL_WIDTH: f32 = 285.0;
const RIGHT_COL_MIN_WIDTH: f32 = 300.0;
const RIGHT_COL_WIDTH: f32 = 580.0;
const BODY_MAX_HEIGHT: f32 = 430.0;
const PERK_CARD_WIDTH: f32 = 256.0;

/// Draws the Skills & Perks screen (skill list, XP bars, book boosts, and binary perk choices).
pub fn draw_skills_tree(
    ui: &mut egui::Ui,
    state: &mut HubUiState,
    view: &HubView,
) -> Option<HubAction> {
    let mut action = None;

    ui.horizontal(|ui| {
        ui.label(RichText::new("Skills & Perks").size(20.0).strong().color(Color32::WHITE));
        if let Some(skills) = view.skills {
            let pending = skills.total_pending_perks();
            if pending > 0 {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("{pending} perk pick{} available!", if pending == 1 { "" } else { "s" }))
                        .size(13.0)
                        .strong()
                        .color(Color32::from_rgb(255, 214, 92)),
                );
            }
        }
    });
    ui.add_space(6.0);

    let (Some(skills), Some(registry)) = (view.skills, view.skill_registry) else {
        ui.label(
            RichText::new("Skill definitions unavailable.")
                .size(14.0)
                .color(Color32::GRAY),
        );
        return None;
    };

    let all = registry.all();
    if all.is_empty() {
        return None;
    }

    if !registry.contains(state.selected_skill()) {
        state.select_skill(all[0].id.clone());
    }
    let selected_id = state.selected_skill().to_string();

    // v3.1 J3: the right column takes what the panel has left (the panel shrinks on small windows)
    let right_w = (ui.available_width() - LEFT_COL_WIDTH - 10.0).clamp(RIGHT_COL_MIN_WIDTH, RIGHT_COL_WIDTH);
    ui.horizontal_top(|ui| {
        // Left column: scrollable list of all skills
        // top-down: allocate_ui would inherit the row's left-to-right layout (cards ran sideways)
        ui.allocate_ui_with_layout(vec2(LEFT_COL_WIDTH, BODY_MAX_HEIGHT), egui::Layout::top_down(egui::Align::Min), |ui| {
            ScrollArea::vertical()
                .id_salt("hub_skills_list_scroll")
                .max_height(BODY_MAX_HEIGHT)
                .show(ui, |ui| {
                    for def in all {
                        let is_selected = def.id == selected_id;
                        if draw_skill_row(ui, def, skills, is_selected) {
                            state.select_skill(def.id.clone());
                        }
                        ui.add_space(4.0);
                    }
                });
        });

        ui.add_space(10.0);

        // Right column: selected skill details + 5-level perk tree
        if let Some(def) = registry.get(&selected_id) {
            ui.allocate_ui_with_layout(vec2(right_w, BODY_MAX_HEIGHT), egui::Layout::top_down(egui::Align::Min), |ui| {
                ScrollArea::vertical()
                    .id_salt("hub_skills_tree_scroll")
                    .max_height(BODY_MAX_HEIGHT)
                    .show(ui, |ui| {
                        action = draw_skill_detail(ui, def, skills, right_w);
                    });
            });
        }
    });

    action
}

/// Draws one selectable skill card in the left list. Returns true when clicked.
fn draw_skill_row(
    ui: &mut egui::Ui,
    def: &SkillDef,
    skills: &SkillSystem,
    is_selected: bool,
) -> bool {
    let level = skills.get_level(&def.id);
    let xp = skills.get_xp(&def.id);
    let to_next = skills.get_xp_to_next(&def.id);
    let is_max = level >= def.max_level || to_next == 0;
    let pending = skills.pending_perk_count(&def.id);
    let boost = skills.xp_boost(&def.id);

    let bg = if is_selected {
        Color32::from_rgb(38, 46, 54)
    } else {
        Color32::from_rgb(26, 28, 32)
    };
    let border = if is_selected {
        Color32::from_rgb(143, 194, 74)
    } else if pending > 0 {
        Color32::from_rgb(220, 178, 70)
    } else {
        Color32::from_rgb(45, 48, 55)
    };

    let resp = Frame::NONE
        .fill(bg)
        .inner_margin(Margin::same(8))
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(if is_selected { 1.5 } else { 1.0 }, border))
        .show(ui, |ui| {
            ui.set_width(LEFT_COL_WIDTH - 24.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&def.name).size(14.0).strong().color(Color32::WHITE));
                ui.label(
                    RichText::new(format!("Lv {level}"))
                        .size(13.0)
                        .strong()
                        .color(Color32::from_rgb(255, 230, 102)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if pending > 0 {
                        ui.label(
                            RichText::new(format!("+{pending} Perk"))
                                .size(11.0)
                                .strong()
                                .color(Color32::from_rgb(255, 214, 92)),
                        );
                    }
                    if boost > 0.0 {
                        ui.label(
                            RichText::new(format!("+{:.0}%XP", boost * 100.0))
                                .size(11.0)
                                .color(Color32::from_rgb(120, 215, 160)),
                        );
                    }
                });
            });
            ui.add_space(3.0);
            let progress = if is_max {
                1.0
            } else {
                (xp / (to_next as f32).max(1.0)).clamp(0.0, 1.0)
            };
            ui.add(
                ProgressBar::new(progress)
                    .desired_width(LEFT_COL_WIDTH - 26.0)
                    .desired_height(8.0)
                    .fill(Color32::from_rgb(143, 194, 74)),
            );
        });

    resp.response.interact(Sense::click()).clicked()
}

/// Draws the selected skill's XP summary, passive bonuses, and 4 milestone perk tiers.
fn draw_skill_detail(
    ui: &mut egui::Ui,
    def: &SkillDef,
    skills: &SkillSystem,
    right_w: f32,
) -> Option<HubAction> {
    let mut action = None;
    let level = skills.get_level(&def.id);
    let xp = skills.get_xp(&def.id);
    let to_next = skills.get_xp_to_next(&def.id);
    let is_max = level >= def.max_level || to_next == 0;
    let boost = skills.xp_boost(&def.id);

    Frame::NONE
        .fill(Color32::from_rgb(28, 32, 38))
        .inner_margin(Margin::same(10))
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(1.0, Color32::from_rgb(55, 62, 72)))
        .show(ui, |ui| {
            ui.set_width(right_w - 28.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&def.name).size(18.0).strong().color(Color32::WHITE));
                ui.label(
                    RichText::new(format!("Level {level} / {}", def.max_level))
                        .size(14.0)
                        .strong()
                        .color(Color32::from_rgb(255, 230, 102)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let xp_label = if is_max {
                        "MAX LEVEL".to_string()
                    } else {
                        format!("{:.0} / {to_next} XP", xp.floor())
                    };
                    ui.label(
                        RichText::new(xp_label)
                            .size(13.0)
                            .color(Color32::from_rgb(185, 190, 196)),
                    );
                });
            });

            ui.add_space(4.0);
            let progress = if is_max {
                1.0
            } else {
                (xp / (to_next as f32).max(1.0)).clamp(0.0, 1.0)
            };
            ui.add(
                ProgressBar::new(progress)
                    .desired_width(right_w - 30.0)
                    .desired_height(12.0)
                    .fill(Color32::from_rgb(143, 194, 74)),
            );

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if boost > 0.0 {
                    ui.label(
                        RichText::new(format!("Book Boost: +{:.0}% XP", boost * 100.0))
                            .size(12.0)
                            .strong()
                            .color(Color32::from_rgb(120, 215, 160)),
                    );
                    ui.add_space(10.0);
                }
                let mut stats: Vec<(&String, &f32)> = def.bonus_per_level.iter().collect();
                stats.sort_by(|a, b| a.0.cmp(b.0));
                for (stat, _) in stats {
                    let total = skills.get_bonus(stat);
                    ui.label(
                        RichText::new(format!("{}: +{:.0}%", format_stat_name(stat), total * 100.0))
                            .size(12.0)
                            .color(Color32::from_rgb(190, 210, 225)),
                    );
                    ui.add_space(8.0);
                }
            });
        });

    ui.add_space(8.0);
    ui.label(
        RichText::new("Perk Tree (Choose 1 of 2 every 5 levels)")
            .size(14.0)
            .strong()
            .color(Color32::from_rgb(220, 225, 230)),
    );
    ui.add_space(4.0);

    let tiers = skills.perks().tiers_for(&def.id);
    if tiers.is_empty() {
        ui.label(RichText::new("No perks defined for this skill.").size(13.0).color(Color32::GRAY));
    } else {
        for tier in tiers {
            if let Some(act) = draw_perk_tier(ui, &def.id, level, tier, skills) {
                action = Some(act);
            }
            ui.add_space(6.0);
        }
    }

    action
}

/// Draws one 5-level perk tier row with two side-by-side perk choices.
fn draw_perk_tier(
    ui: &mut egui::Ui,
    skill_id: &str,
    skill_level: u32,
    tier: &PerkTier,
    skills: &SkillSystem,
) -> Option<HubAction> {
    let mut action = None;
    let unlocked = skill_level >= tier.level;
    let picked = skills.picked_perk(skill_id, tier.level);

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Level {}", tier.level))
                .size(13.0)
                .strong()
                .color(if unlocked {
                    Color32::from_rgb(255, 230, 102)
                } else {
                    Color32::GRAY
                }),
        );
        let status = if picked.is_some() {
            ("Chosen", Color32::from_rgb(143, 194, 74))
        } else if unlocked {
            ("Available — Pick one", Color32::from_rgb(255, 214, 92))
        } else {
            ("Locked", Color32::from_rgb(130, 135, 142))
        };
        ui.label(RichText::new(status.0).size(12.0).color(status.1));
    });

    ui.add_space(2.0);
    // v3.1 J3: two cards share the row width (card = content + 16 px frame margin, 6 px gap)
    let card_w = ((ui.available_width() - 12.0) / 2.0 - 16.0).clamp(160.0, PERK_CARD_WIDTH);
    ui.horizontal(|ui| {
        for choice in &tier.choices {
            if draw_perk_card(ui, choice, unlocked, picked, card_w) {
                action = Some(HubAction::PickPerk {
                    skill_id: skill_id.to_string(),
                    tier: tier.level,
                    perk_id: choice.id.clone(),
                });
            }
            ui.add_space(6.0);
        }
    });

    action
}

/// Draws one perk choice card. Returns true if the player clicked "Pick".
fn draw_perk_card(
    ui: &mut egui::Ui,
    perk: &PerkDef,
    unlocked: bool,
    picked: Option<&str>,
    card_w: f32,
) -> bool {
    let mut clicked = false;
    let is_picked = picked == Some(perk.id.as_str());
    let can_pick = unlocked && picked.is_none();

    let (fill, stroke_col, title_col) = if is_picked {
        (
            Color32::from_rgb(32, 48, 34),
            Color32::from_rgb(143, 194, 74),
            Color32::from_rgb(190, 240, 140),
        )
    } else if can_pick {
        (
            Color32::from_rgb(38, 36, 26),
            Color32::from_rgb(230, 185, 70),
            Color32::WHITE,
        )
    } else {
        (
            Color32::from_rgb(24, 26, 30),
            Color32::from_rgb(50, 54, 62),
            Color32::from_rgb(145, 150, 158),
        )
    };

    Frame::NONE
        .fill(fill)
        .inner_margin(Margin::same(8))
        .corner_radius(CornerRadius::same(5))
        .stroke(Stroke::new(if is_picked || can_pick { 1.5 } else { 1.0 }, stroke_col))
        .show(ui, |ui| {
            ui.set_width(card_w);
            ui.set_min_height(64.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&perk.name).size(13.0).strong().color(title_col));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if is_picked {
                        ui.label(
                            RichText::new("ACTIVE")
                                .size(11.0)
                                .strong()
                                .color(Color32::from_rgb(143, 194, 74)),
                        );
                    } else if can_pick && ui.button("Pick").clicked() {
                        clicked = true;
                    }
                });
            });
            ui.add_space(2.0);
            ui.label(
                RichText::new(&perk.description)
                    .size(12.0)
                    .color(if unlocked {
                        Color32::from_rgb(200, 205, 212)
                    } else {
                        Color32::from_rgb(120, 125, 132)
                    }),
            );
        });

    clicked
}

/// Converts a camelCase skill stat id into a readable label.
pub fn format_stat_name(stat: &str) -> &'static str {
    match stat {
        "meleeDamage" => "Melee Damage",
        "gunDamage" => "Gun Damage",
        "animalDamage" => "Animal Damage",
        "animalStealth" => "Animal Stealth",
        "foodValue" => "Food Value",
        "staminaMax" => "Max Stamina",
        "moveSpeed" => "Move Speed",
        "cropGrowth" => "Crop Growth",
        "cropYield" => "Crop Yield",
        "healBonus" => "Medical Healing",
        "buildDurability" => "Build Durability",
        "stealthReduce" => "Stealth Cover",
        "vehicleRepair" => "Vehicle Repair",
        "rewardBonus" => "Job Rewards",
        _ => "Bonus",
    }
}
