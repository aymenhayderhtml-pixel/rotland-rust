use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::weapons::{WeaponDef, WeaponKind, WeaponScope};

/// Mount slot on a weapon. At most one attachment per slot can be active at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttachSlot {
    #[default]
    Optic,
    Muzzle,
    Magazine,
    Grip,
    Stock,
    /// Melee-only slot (nail wrap, serrated edge, grip tape).
    #[serde(rename = "melee_mod")]
    MeleeMod,
}

impl AttachSlot {
    /// All mount slots in stable order.
    pub const ALL: [Self; 6] = [
        Self::Optic,
        Self::Muzzle,
        Self::Magazine,
        Self::Grip,
        Self::Stock,
        Self::MeleeMod,
    ];

    /// Lowercase slot key used in JSON files (`data/attachments.json`, `data/weapon_mounts.json`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Optic => "optic",
            Self::Muzzle => "muzzle",
            Self::Magazine => "magazine",
            Self::Grip => "grip",
            Self::Stock => "stock",
            Self::MeleeMod => "melee_mod",
        }
    }
}

/// Stat modifiers applied by one attachment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AttachEffects {
    pub spread_mult: f32,
    pub kick_mult: f32,
    pub noise_mult: f32,
    pub mag_bonus: f32,
    pub reload_mult: f32,
    pub scope_fov: Option<f32>,
    /// Hip-fire-only spread multiplier (laser sight).
    pub hip_spread_mult: f32,
    /// Flat melee damage: added to a melee weapon, or to a gun's empty-gun bash (bayonet).
    pub melee_damage: f32,
    /// Chance (0..1) that a melee hit procs a bleeding wound (nail wrap).
    pub bleed_chance: f32,
    /// Swing speed multiplier for melee weapons: above 1 shortens windup and cooldown (grip tape).
    pub swing_speed: f32,
    /// Under-barrel light: a cone light while aiming (weapon light).
    pub weapon_light: bool,
}

impl Default for AttachEffects {
    fn default() -> Self {
        Self {
            spread_mult: 1.0,
            kick_mult: 1.0,
            noise_mult: 1.0,
            mag_bonus: 0.0,
            reload_mult: 1.0,
            scope_fov: None,
            hip_spread_mult: 1.0,
            melee_damage: 0.0,
            bleed_chance: 0.0,
            swing_speed: 1.0,
            weapon_light: false,
        }
    }
}

/// One weapon attachment loaded from `data/attachments.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AttachmentDef {
    /// The key in `data/attachments.json`. Filled in on load.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub slot: AttachSlot,
    /// Weapon ids (keys in `data/weapons.json`) this attachment fits on.
    pub fits: Vec<String>,
    pub model: String,
    pub price_scrap: u32,
    pub effects: AttachEffects,
}

impl AttachmentDef {
    /// Returns true if this attachment can be mounted on `weapon_id`.
    pub fn fits_weapon(&self, weapon_id: &str) -> bool {
        self.fits.iter().any(|w| w == weapon_id)
    }
}

#[derive(Debug)]
pub enum AttachmentLoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
    Validation(String),
}

impl std::fmt::Display for AttachmentLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "could not read attachments file: {e}"),
            Self::Parse(e) => write!(f, "could not parse attachments file: {e}"),
            Self::Validation(msg) => write!(f, "invalid attachment definition: {msg}"),
        }
    }
}

impl std::error::Error for AttachmentLoadError {}

/// Every attachment from `data/attachments.json`, keyed by id.
#[derive(Clone, Debug, Default)]
pub struct AttachmentRegistry {
    defs: BTreeMap<String, AttachmentDef>,
}

impl AttachmentRegistry {
    /// Loads `data/attachments.json` from the repo root via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, AttachmentLoadError> {
        let path = paths::repo_path("data/attachments.json");
        Self::load(&path)
    }

    /// Reads an attachments JSON file from `path`.
    pub fn load(path: &Path) -> Result<Self, AttachmentLoadError> {
        let text = std::fs::read_to_string(path).map_err(AttachmentLoadError::Io)?;
        Self::from_json(&text)
    }

    /// Parses attachments JSON text, assigns each entry's `id`, and validates numeric fields.
    pub fn from_json(text: &str) -> Result<Self, AttachmentLoadError> {
        let mut defs: BTreeMap<String, AttachmentDef> =
            serde_json::from_str(text).map_err(AttachmentLoadError::Parse)?;
        if defs.is_empty() {
            return Err(AttachmentLoadError::Validation(
                "attachments data is empty".to_string(),
            ));
        }

        for (id, def) in defs.iter_mut() {
            def.id = id.clone();
            validate_attachment(id, def)?;
        }

        Ok(Self { defs })
    }

    pub fn get(&self, id: &str) -> Option<&AttachmentDef> {
        self.defs.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.defs.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// Every attachment definition in id order.
    pub fn iter(&self) -> impl Iterator<Item = &AttachmentDef> {
        self.defs.values()
    }

    /// Every attachment that fits on `weapon_id`, in id order.
    pub fn for_weapon<'a>(&'a self, weapon_id: &'a str) -> impl Iterator<Item = &'a AttachmentDef> {
        self.defs
            .values()
            .filter(move |def| def.fits_weapon(weapon_id))
    }
}

fn validate_attachment(id: &str, def: &AttachmentDef) -> Result<(), AttachmentLoadError> {
    if def.name.is_empty() {
        return Err(AttachmentLoadError::Validation(format!(
            "attachment '{id}' has empty name"
        )));
    }
    let fx = &def.effects;
    for (field, val) in [
        ("spreadMult", fx.spread_mult),
        ("kickMult", fx.kick_mult),
        ("noiseMult", fx.noise_mult),
        ("reloadMult", fx.reload_mult),
        ("hipSpreadMult", fx.hip_spread_mult),
        ("swingSpeed", fx.swing_speed),
    ] {
        if !val.is_finite() || val <= 0.0 {
            return Err(AttachmentLoadError::Validation(format!(
                "attachment '{id}' has invalid {field} {val}"
            )));
        }
    }
    if !fx.mag_bonus.is_finite() || fx.mag_bonus < 0.0 {
        return Err(AttachmentLoadError::Validation(format!(
            "attachment '{id}' has invalid magBonus {}",
            fx.mag_bonus
        )));
    }
    if !fx.melee_damage.is_finite() || fx.melee_damage < 0.0 {
        return Err(AttachmentLoadError::Validation(format!(
            "attachment '{id}' has invalid meleeDamage {}",
            fx.melee_damage
        )));
    }
    if !fx.bleed_chance.is_finite() || !(0.0..=1.0).contains(&fx.bleed_chance) {
        return Err(AttachmentLoadError::Validation(format!(
            "attachment '{id}' has invalid bleedChance {}",
            fx.bleed_chance
        )));
    }
    if let Some(fov) = fx.scope_fov
        && (!fov.is_finite() || fov <= 0.0)
    {
        return Err(AttachmentLoadError::Validation(format!(
            "attachment '{id}' has invalid scopeFov {fov}"
        )));
    }
    Ok(())
}

/// Returns true if `attachment_id` exists in `reg` and fits `weapon_id`.
pub fn can_fit(attachment_id: &str, weapon_id: &str, reg: &AttachmentRegistry) -> bool {
    reg.get(attachment_id)
        .is_some_and(|def| def.fits_weapon(weapon_id))
}

fn collect_fitted_mods<'a>(
    weapon_id: &str,
    mods: &[String],
    reg: &'a AttachmentRegistry,
) -> Vec<&'a AttachmentDef> {
    let mut used_slots = BTreeSet::new();
    let mut result = Vec::new();
    for mod_id in mods {
        if let Some(def) = reg.get(mod_id)
            && def.fits_weapon(weapon_id)
            && used_slots.insert(def.slot)
        {
            result.push(def);
        }
    }
    result
}

/// Combined recoil/kick multiplier for `mods` fitted to `weapon_id`.
/// Unknown ids, wrong-weapon mods, and extra mods sharing a slot are ignored.
pub fn kick_mult(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 {
    collect_fitted_mods(weapon_id, mods, reg)
        .into_iter()
        .fold(1.0, |acc, def| acc * def.effects.kick_mult)
}

/// Sum of flat melee damage bonuses from fitted `mods` (bayonet, serrated edge).
pub fn melee_damage_bonus(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 {
    collect_fitted_mods(weapon_id, mods, reg)
        .into_iter()
        .map(|def| def.effects.melee_damage)
        .sum()
}

/// Total bleed chance (0..1) from fitted `mods` (nail wrap).
pub fn bleed_chance(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 {
    collect_fitted_mods(weapon_id, mods, reg)
        .into_iter()
        .map(|def| def.effects.bleed_chance)
        .sum::<f32>()
        .clamp(0.0, 1.0)
}

/// Swing speed multiplier from fitted `mods` (grip tape); 1.0 when none fit.
pub fn swing_speed_mult(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 {
    collect_fitted_mods(weapon_id, mods, reg)
        .into_iter()
        .fold(1.0, |acc, def| acc * def.effects.swing_speed)
}

/// True when a fitted mod turns on the under-barrel weapon light.
pub fn has_weapon_light(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> bool {
    collect_fitted_mods(weapon_id, mods, reg)
        .into_iter()
        .any(|def| def.effects.weapon_light)
}

/// Computes a weapon's effective stats with `mods` applied.
/// Pure: unknown ids, wrong-weapon mods, and duplicate slot entries are ignored.
pub fn effective_stats(base: &WeaponDef, mods: &[String], reg: &AttachmentRegistry) -> WeaponDef {
    let mut out = base.clone();
    let mut mag_bonus_sum = 0.0_f32;

    for def in collect_fitted_mods(&base.id, mods, reg) {
        let fx = &def.effects;
        out.noise_radius *= fx.noise_mult;
        out.reload_time *= fx.reload_mult;
        out.recoil_climb *= fx.kick_mult;
        mag_bonus_sum += fx.mag_bonus;
        // The laser only helps from the hip; aimed shots keep their own spread.
        out.spread_hip_deg *= fx.hip_spread_mult;

        if let Some(fov) = fx.scope_fov {
            // Magnified scopes tighten aimed spread and override zoom FOV without changing hip spread.
            let sensitivity = out.scope.as_ref().map_or(1.0, |s| s.sensitivity);
            out.scope = Some(WeaponScope { fov, sensitivity });
            out.spread_aim_deg *= fx.spread_mult;
        } else {
            out.spread_hip_deg *= fx.spread_mult;
            out.spread_aim_deg *= fx.spread_mult;
        }

        if base.kind == WeaponKind::Melee {
            // Serrated edge adds damage; grip tape shortens both windup and cooldown.
            out.damage += fx.melee_damage;
            if fx.swing_speed > 0.0 {
                out.windup /= fx.swing_speed;
                out.cooldown /= fx.swing_speed;
            }
        } else {
            // A bayonet turns the empty-gun bash into a stronger stab.
            out.bash_damage += fx.melee_damage;
        }
    }

    if base.magazine_size > 0 && mag_bonus_sum > 0.0 {
        out.magazine_size = ((base.magazine_size as f32) * (1.0 + mag_bonus_sum))
            .round()
            .max(1.0) as u32;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODS: &str = r#"{
      "bayonet":   { "name": "Bayonet", "slot": "muzzle", "fits": ["rifle"], "effects": { "meleeDamage": 35.0 } },
      "laser":     { "name": "Laser", "slot": "grip", "fits": ["rifle"], "effects": { "hipSpreadMult": 0.6 } },
      "light":     { "name": "Light", "slot": "grip", "fits": ["rifle"], "effects": { "weaponLight": true } },
      "nail_wrap": { "name": "Nail Wrap", "slot": "melee_mod", "fits": ["bat"], "effects": { "bleedChance": 0.3 } },
      "serrated":  { "name": "Serrated Edge", "slot": "melee_mod", "fits": ["bat"], "effects": { "meleeDamage": 8.0, "swingSpeed": 1.25 } }
    }"#;

    fn reg() -> AttachmentRegistry {
        AttachmentRegistry::from_json(MODS).expect("test attachments")
    }

    fn gun() -> WeaponDef {
        WeaponDef {
            id: "rifle".to_string(),
            kind: WeaponKind::Gun,
            damage: 75.0,
            bash_damage: 30.0,
            spread_hip_deg: 3.0,
            spread_aim_deg: 0.1,
            ..WeaponDef::default()
        }
    }

    fn melee() -> WeaponDef {
        WeaponDef {
            id: "bat".to_string(),
            kind: WeaponKind::Melee,
            damage: 25.0,
            windup: 0.15,
            cooldown: 0.6,
            ..WeaponDef::default()
        }
    }

    #[test]
    fn new_effects_default_to_identity() {
        let fx = AttachEffects::default();
        assert_eq!(fx.hip_spread_mult, 1.0);
        assert_eq!(fx.melee_damage, 0.0);
        assert_eq!(fx.bleed_chance, 0.0);
        assert_eq!(fx.swing_speed, 1.0);
        assert!(!fx.weapon_light);
    }

    #[test]
    fn bayonet_adds_bash_damage_and_laser_tightens_only_hip_spread() {
        let reg = reg();
        let base = gun();

        let bayonet = effective_stats(&base, &["bayonet".to_string()], &reg);
        assert!((bayonet.bash_damage - (base.bash_damage + 35.0)).abs() < 1e-5);
        assert_eq!(bayonet.damage, base.damage, "bayonet is a stab, not a bullet");
        assert!((melee_damage_bonus(&["bayonet".into()], "rifle", &reg) - 35.0).abs() < 1e-5);

        let laser = effective_stats(&base, &["laser".to_string()], &reg);
        assert!((laser.spread_hip_deg - base.spread_hip_deg * 0.6).abs() < 1e-5);
        assert!((laser.spread_aim_deg - base.spread_aim_deg).abs() < 1e-5);
    }

    #[test]
    fn melee_mods_add_damage_speed_and_bleed() {
        let reg = reg();
        let base = melee();

        // One melee_mod slot, so each mod is tested on its own.
        let serrated = effective_stats(&base, &["serrated".to_string()], &reg);
        assert!((serrated.damage - (base.damage + 8.0)).abs() < 1e-5);
        assert!((serrated.windup - base.windup / 1.25).abs() < 1e-5);
        assert!((serrated.cooldown - base.cooldown / 1.25).abs() < 1e-5);
        assert!((swing_speed_mult(&["serrated".into()], "bat", &reg) - 1.25).abs() < 1e-5);

        let nail = vec!["nail_wrap".to_string()];
        assert!((bleed_chance(&nail, "bat", &reg) - 0.3).abs() < 1e-5);
        assert_eq!(effective_stats(&base, &nail, &reg).damage, base.damage);
    }

    #[test]
    fn weapon_light_flag_and_melee_slot_parse() {
        let reg = reg();
        assert!(has_weapon_light(&["light".into()], "rifle", &reg));
        assert!(!has_weapon_light(&["laser".into()], "rifle", &reg));
        assert_eq!(reg.get("nail_wrap").expect("nail wrap").slot, AttachSlot::MeleeMod);
        assert_eq!(AttachSlot::MeleeMod.as_str(), "melee_mod");
        assert_eq!(AttachSlot::ALL.len(), 6);
    }
}
