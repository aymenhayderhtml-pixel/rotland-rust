//! Applies the Graphics preset (Low / Medium / High, R54-01) every frame: shadows, streaming radius
//! and ground-clutter density. High is today's values, so the default look does not change.

use rotland_ui::graphics_presets::{self, GraphicsPreset, Preset};

use super::super::state::{RenderState, SessionState, UiState, WorldState};
use crate::streaming::StreamRadius;

/// The preset in use: the `--graphics=` test flag wins, then the saved setting, then High.
pub(super) fn resolve(flag: Option<Preset>, settings_name: Option<&str>) -> Preset {
    flag.or_else(|| settings_name.and_then(Preset::parse)).unwrap_or(Preset::High)
}

/// Graphics quality name for the simulation side (`low`, `medium`, `high`). R86.
pub(super) fn quality_name(ui: &UiState, session: &SessionState) -> &'static str {
    let settings_name = ui.menus.as_ref().map(|m| m.settings.graphics_preset.as_str());
    match resolve(session.test_flags.graphics, settings_name) {
        Preset::Low => "low",
        Preset::High => "high",
        _ => "medium",
    }
}

/// Pushes the active preset into the renderer, the streamer and the ground layer.
pub(super) fn apply(render: &mut RenderState, world: &mut WorldState, ui: &UiState, session: &SessionState) {
    let settings_name = ui.menus.as_ref().map(|m| m.settings.graphics_preset.as_str());
    let preset = resolve(session.test_flags.graphics, settings_name);
    let values: GraphicsPreset = graphics_presets::preset_values(preset, graphics_presets::cached());
    if let Some(renderer) = render.renderer.as_mut() {
        renderer.shadows.enabled = values.shadows;
        renderer.shadows.distance = values.shadow_distance;
    }
    if let Some(streamer) = world.streamer.as_mut() {
        streamer.set_radius(StreamRadius { load: values.load_radius, unload: values.unload_radius });
    }
    render.ground_detail.set_density_scale(values.ground_density);
    render.lamp_count = values.lamp_count;
    render.view = values.view_distance(); // V22-T3
    // R85: particle budget follows the preset (fewer particles on Low)
    render.particle_fx.set_quality(match preset {
        Preset::Low => "low",
        Preset::High => "high",
        _ => "medium",
    });
    // R74: glow follows the preset (off on Low); smooth edges follow the setting (on by default).
    let fxaa_on = ui.menus.as_ref().is_none_or(|m| m.settings.fxaa);
    let look = rotland_ui::post_look::cached();
    render.post_options = engine::render::post::PostOptions {
        glow: values.glow.then(|| look.glow()),
        fxaa: fxaa_on.then(|| look.fxaa()),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_preset_flag_overrides_setting() {
        assert_eq!(resolve(Some(Preset::Low), Some("high")), Preset::Low);
        assert_eq!(resolve(None, Some("low")), Preset::Low);
    }

    #[test]
    fn graphics_preset_missing_or_bad_name_is_high() {
        assert_eq!(resolve(None, None), Preset::High);
        assert_eq!(resolve(None, Some("ultra")), Preset::High);
    }

    #[test]
    fn graphics_preset_stream_radius_default_is_high() {
        assert_eq!(StreamRadius::default(), StreamRadius { load: 3, unload: 4 });
    }
}
