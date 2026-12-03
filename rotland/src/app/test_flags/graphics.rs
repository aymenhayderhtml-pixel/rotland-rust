//! `--graphics=low|medium|high` (R54-01): the Graphics preset for this run only. Settings are never saved by it.

use rotland_ui::graphics_presets::{self, Preset};

use crate::app::state::UiState;

/// Parses `--graphics=`. Unknown names are logged and ignored.
pub fn parse_graphics_flag(raw: Option<&str>) -> Option<Preset> {
    let raw = raw?;
    let parsed = Preset::parse(raw);
    if parsed.is_none() {
        log::warn!("--graphics: unknown preset '{raw}' (expected low|medium|high), ignored");
    }
    parsed
}

/// Sets the render scale of the flag's preset in memory for this run (the menu's saved value stays on disk).
pub fn apply_graphics_flag(ui: &mut UiState, flag: Option<Preset>) {
    if let (Some(preset), Some(menus)) = (flag, ui.menus.as_mut()) {
        menus.settings.apply_preset(preset, graphics_presets::cached());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_preset_flag_low_parses() {
        assert_eq!(parse_graphics_flag(Some("low")), Some(Preset::Low));
        assert_eq!(parse_graphics_flag(Some("HIGH")), Some(Preset::High));
        assert_eq!(parse_graphics_flag(None), None);
    }

    #[test]
    fn graphics_preset_flag_bogus_is_ignored() {
        assert_eq!(parse_graphics_flag(Some("bogus")), None);
    }
}
