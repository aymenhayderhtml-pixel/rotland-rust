//! Pixel helpers for the world map image.

pub(crate) fn mix_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 * (1.0 - t) + b as f32 * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

pub(crate) fn set_pixel(rgb: &mut [u8], idx: usize, color: [u8; 3]) {
    let off = idx * 3;
    rgb[off..off + 3].copy_from_slice(&color);
}

pub(crate) fn blend_pixel(rgb: &mut [u8], idx: usize, overlay: [u8; 3], alpha: f32) {
    let off = idx * 3;
    rgb[off] = mix_u8(rgb[off], overlay[0], alpha);
    rgb[off + 1] = mix_u8(rgb[off + 1], overlay[1], alpha);
    rgb[off + 2] = mix_u8(rgb[off + 2], overlay[2], alpha);
}
