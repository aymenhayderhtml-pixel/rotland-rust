//! The hillside rule for the mine site (MINE-2C): the mouth sits at the foot of a rise, the hill
//! behind it rises more, and the pad in front stays level enough to walk up to. Also the
//! packed-dirt border around the pad. Pure: the terrain answers come in through `SiteInputs`.

use glam::{Vec2, Vec3};

use super::config::MineConfig;
use super::site::{pad_points, pad_rect, MineSite, SiteInputs};

/// Natural ground height above the mouth at mine-local (`local_x`, 0, 0), in metres.
fn rise_at(site: &MineSite, inp: &SiteInputs, local_x: f32) -> f32 {
    let w = site.to_world(Vec3::new(local_x, 0.0, 0.0));
    (inp.natural)(w.x, w.z) - site.origin.y
}

/// How steep the face in front of the mouth is: the natural rise at `faceDepthM` into the hill.
pub fn face_rise(cfg: &MineConfig, site: &MineSite, inp: &SiteInputs) -> f32 {
    rise_at(site, inp, -cfg.site.face_depth_m)
}

/// The face rise when the site passes the hillside rule, else None. The face must rise
/// `faceRiseM`, the hill behind it `hillRiseM` (at `hillDepthM`), the near half of the pad must be
/// within `padMaxSlopeM` of the mouth height, and no pad point may be blocked.
pub fn hill_face(cfg: &MineConfig, site: &MineSite, inp: &SiteInputs) -> Option<f32> {
    let s = &cfg.site;
    let face = face_rise(cfg, site, inp);
    if face < s.face_rise_m || rise_at(site, inp, -s.hill_depth_m) < s.hill_rise_m {
        return None;
    }
    // The near half of the pad may differ from the mouth height by padMaxSlopeM (the pad is graded
    // to the mouth height; the far half only has to be clear of water and roads).
    let pad_ok = pad_points(cfg).into_iter().all(|l| {
        let w = site.to_world(Vec3::new(l.x, 0.0, l.y));
        let near = l.x <= s.pad_half_m[0];
        (!near || ((inp.natural)(w.x, w.z) - site.origin.y).abs() <= s.pad_max_slope_m) && !(inp.is_blocked)(w.x, w.z)
    });
    pad_ok.then_some(face)
}

/// True inside the pad and its packed-dirt border (the pad rectangle grown by `padBorderM`).
pub fn pad_border_contains(cfg: &MineConfig, site: &MineSite, wx: f32, wz: f32) -> bool {
    let l = site.to_local(Vec3::new(wx, 0.0, wz));
    let (centre, half) = pad_rect(cfg, cfg.site.pad_border_m);
    let d = (Vec2::new(l.x, l.z) - centre).abs();
    d.x <= half.x && d.y <= half.y
}
