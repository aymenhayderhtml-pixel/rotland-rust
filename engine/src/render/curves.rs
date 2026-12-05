//! Tone curves (R74): the three looks the post pass can use, as CPU copies for the unit tests.
//! The GPU runs the real code in `post.wgsl`; these copies must give the same numbers.
//! Which curve is used comes from `data/post_look.json` (`curve`), not from this file.
//!
//! - `filmic`: today's Godot 4 curve (white = 1), kept for comparison.
//! - `aces`: ACES "fitted" (Stephen Hill's RRT+ODT fit and colour matrices, written here from the
//!   published formulas).
//! - `agx`: AgX, maths only (no look-up table): inset matrix, log2 encode, 6th-order sigmoid,
//!   outset matrix. Formulas from Troy Sobotka's AgX description; constants as in the public
//!   approximations. The inverse matrix is computed here, not typed in.

/// The look chosen in `data/post_look.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Filmic,
    Aces,
    Agx,
}

impl Curve {
    /// Parses the name in the data file (`filmic`, `aces`, `agx`), ignoring case.
    pub fn parse(name: &str) -> Option<Curve> {
        match name.trim().to_ascii_lowercase().as_str() {
            "filmic" => Some(Curve::Filmic),
            "aces" => Some(Curve::Aces),
            "agx" => Some(Curve::Agx),
            _ => None,
        }
    }

    /// The number the shader switches on (`post.look.x`).
    pub fn index(self) -> f32 {
        match self {
            Curve::Filmic => 0.0,
            Curve::Aces => 1.0,
            Curve::Agx => 2.0,
        }
    }

    /// The name used in the data file and the F1 panel.
    pub fn key(self) -> &'static str {
        match self {
            Curve::Filmic => "filmic",
            Curve::Aces => "aces",
            Curve::Agx => "agx",
        }
    }
}

/// The filmic shoulder value at `c` before normalising (Godot 4 `tonemap_filmic`).
fn filmic_curve(c: f32) -> f32 {
    let (a, b, cc, d, e, f) = (0.22 * 4.0, 0.30 * 2.0, 0.10, 0.20, 0.01, 0.30);
    ((c * (a * c + cc * b) + d * e) / (c * (a * c + b) + d * f)) - e / f
}

/// CPU copy of the shader's `filmic` with white = 1 (linear in, linear out, before the sRGB step).
pub fn filmic(c: f32) -> f32 {
    filmic_curve(c) / filmic_curve(1.0)
}

/// Row-major 3x3 matrix times a vector.
pub fn mul3(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Inverse of a row-major 3x3 matrix, or `None` when it is singular.
pub fn inverse3(m: &[[f32; 3]; 3]) -> Option<[[f32; 3]; 3]> {
    let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    let c01 = m[1][2] * m[2][0] - m[1][0] * m[2][2];
    let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
    let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    Some([
        [c00 * inv, (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv, (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv],
        [c01 * inv, (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv, (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv],
        [c02 * inv, (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv, (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv],
    ])
}

/// ACES input colour matrix (linear sRGB -> the fit's working space).
pub const ACES_IN: [[f32; 3]; 3] = [[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]];
/// ACES output colour matrix (back to linear sRGB).
pub const ACES_OUT: [[f32; 3]; 3] = [[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]];

/// The fitted red-modifier / tone curve of ACES (RRT + ODT in one rational function).
fn rrt_odt_fit(v: f32) -> f32 {
    (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.432951) + 0.238081)
}

/// ACES fitted on one colour: input matrix, exposure, fitted curve, output matrix, clamp to 0..1.
pub fn aces_fitted(rgb: [f32; 3], exposure: f32) -> [f32; 3] {
    let v = mul3(&ACES_IN, [rgb[0] * exposure, rgb[1] * exposure, rgb[2] * exposure]);
    let mapped = [rrt_odt_fit(v[0].max(0.0)), rrt_odt_fit(v[1].max(0.0)), rrt_odt_fit(v[2].max(0.0))];
    let out = mul3(&ACES_OUT, mapped);
    [out[0].clamp(0.0, 1.0), out[1].clamp(0.0, 1.0), out[2].clamp(0.0, 1.0)]
}

/// AgX inset matrix (linear sRGB -> AgX working space). Its inverse is the outset matrix.
pub const AGX_INSET: [[f32; 3]; 3] = [
    [0.856_627, 0.095_121_24, 0.048_251_6],
    [0.137_319, 0.761_242, 0.101_439_04],
    [0.111_898_2, 0.076_799_42, 0.811_302_4],
];
/// log2 exposure range AgX maps onto 0..1 (from the AgX description).
pub const AGX_MIN_EV: f32 = -12.47393;
pub const AGX_MAX_EV: f32 = 4.026069;

/// AgX outset matrix: the inverse of the inset, computed here (falls back to identity if singular).
pub fn agx_outset() -> [[f32; 3]; 3] {
    inverse3(&AGX_INSET).unwrap_or([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
}

/// The 6th-order sigmoid that maps the 0..1 log value to a display value (AgX polynomial).
pub fn agx_sigmoid(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232
}

/// AgX on one colour: inset, log2 encode to 0..1, sigmoid, outset, clamp, then the power 2.2 that
/// turns the display-encoded sigmoid value into linear light (the target encodes sRGB again).
pub fn agx(rgb: [f32; 3], exposure: f32) -> [f32; 3] {
    let v = mul3(&AGX_INSET, [rgb[0] * exposure, rgb[1] * exposure, rgb[2] * exposure]);
    let encode = |c: f32| {
        let log = c.max(1e-10).log2();
        agx_sigmoid(((log - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV)).clamp(0.0, 1.0))
    };
    let out = mul3(&agx_outset(), [encode(v[0]), encode(v[1]), encode(v[2])]);
    let lin = |c: f32| c.clamp(0.0, 1.0).powf(2.2);
    [lin(out[0]), lin(out[1]), lin(out[2])]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filmic_is_zero_at_zero_and_one_at_white() {
        assert!(filmic(0.0).abs() < 1e-6);
        assert!((filmic(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn filmic_matches_a_known_mid_grey() {
        // Today's curve lifts mid grey (0.18) to about 0.306; this pins it so a change shows up.
        let v = filmic(0.18);
        assert!((v - 0.3059).abs() < 0.001, "mid grey moved: {}", v);
    }

    #[test]
    fn filmic_is_not_capped_at_one() {
        // The 8-bit target clamps: 4.0 maps to about 1.44 (today's look).
        assert!((filmic(4.0) - 1.4395).abs() < 0.01, "bright value moved: {}", filmic(4.0));
    }

    #[test]
    fn curve_names_parse_and_round_trip() {
        for c in [Curve::Filmic, Curve::Aces, Curve::Agx] {
            assert_eq!(Curve::parse(c.key()), Some(c));
        }
        assert_eq!(Curve::parse("AgX"), Some(Curve::Agx));
        assert_eq!(Curve::parse("reinhard"), None);
        assert_eq!(Curve::Filmic.index(), 0.0);
        assert_eq!(Curve::Agx.index(), 2.0);
    }

    #[test]
    fn inverse3_undoes_a_matrix() {
        let inv = inverse3(&AGX_INSET).expect("inset matrix is invertible");
        let v = [0.3, 0.5, 0.7];
        let back = mul3(&inv, mul3(&AGX_INSET, v));
        for i in 0..3 {
            assert!((back[i] - v[i]).abs() < 1e-5, "channel {i}: {}", back[i]);
        }
        assert!(inverse3(&[[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 0.0, 1.0]]).is_none());
    }

    #[test]
    fn aces_black_stays_black_and_output_is_in_range() {
        let black = aces_fitted([0.0, 0.0, 0.0], 1.0);
        assert!(black.iter().all(|c| c.abs() < 1e-3), "black moved: {black:?}");
        for i in 0..=40 {
            let x = i as f32 * 0.25;
            for c in aces_fitted([x, x * 0.5, x * 0.2], 1.0) {
                assert!((0.0..=1.0).contains(&c), "out of range at {x}: {c}");
            }
        }
    }

    #[test]
    fn aces_rises_with_light() {
        let mut last = -1.0;
        for i in 0..=40 {
            let v = aces_fitted([i as f32 * 0.1; 3], 1.0)[1];
            assert!(v >= last - 1e-6, "aces fell at step {i}");
            last = v;
        }
    }

    #[test]
    fn agx_rises_with_light_and_stays_in_range() {
        let mut last = -1.0;
        for i in 0..=40 {
            let v = agx([i as f32 * 0.1; 3], 1.0)[0];
            assert!(v >= last - 1e-6, "agx fell at step {i}");
            assert!((0.0..=1.0).contains(&v));
            last = v;
        }
    }

    #[test]
    fn agx_mid_grey_is_about_a_fifth_of_light() {
        // 0.18 grey lands near 0.21 linear (sigmoid 0.497 in display values); pinned on purpose.
        let g = agx([0.18, 0.18, 0.18], 1.0)[0];
        assert!((g - 0.2145).abs() < 0.005, "mid grey moved: {g}");
    }

    #[test]
    fn agx_keeps_a_grey_grey() {
        // Neutral input stays neutral (the matrices are close to identity on grey).
        let g = agx([0.18, 0.18, 0.18], 1.0);
        assert!((g[0] - g[1]).abs() < 0.01 && (g[1] - g[2]).abs() < 0.01, "grey tinted: {g:?}");
    }
}
