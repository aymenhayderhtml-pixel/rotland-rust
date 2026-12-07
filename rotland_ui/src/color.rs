//! Shared color parsing helpers for `rotland_ui`.

use engine::egui::Color32;

/// Parses a 6-hex-digit color string ("#RRGGBB" or "RRGGBB") into egui Color32.
pub fn parse_hex_color(hex: &str) -> Color32 {
    let s = hex.trim_start_matches('#');
    if s.len() == 6
        && let Ok(r) = u8::from_str_radix(&s[0..2], 16)
        && let Ok(g) = u8::from_str_radix(&s[2..4], 16)
        && let Ok(b) = u8::from_str_radix(&s[4..6], 16)
    {
        Color32::from_rgb(r, g, b)
    } else {
        Color32::from_rgb(120, 120, 120)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_color_reads_six_digits_and_defaults() {
        assert_eq!(parse_hex_color("#8a5a2b"), Color32::from_rgb(0x8a, 0x5a, 0x2b));
        assert_eq!(parse_hex_color("8A5A2B"), Color32::from_rgb(0x8a, 0x5a, 0x2b));
        assert_eq!(parse_hex_color("xyz"), Color32::from_rgb(120, 120, 120));
        assert_eq!(parse_hex_color("#12345"), Color32::from_rgb(120, 120, 120));
        assert_eq!(parse_hex_color("#zzzzzz"), Color32::from_rgb(120, 120, 120));
    }
}
