//! The numbers and the verdict of the `--horse=ride` run (R52-07a, R52-07c). Test only.

/// The numbers the run reports.
#[derive(Clone, Debug, PartialEq)]
pub struct RideStats {
    pub teleports: u32,
    pub building_frames: u32,
    pub water_frames: u32,
    pub min_stamina: f32,
    pub dismounted: bool,
    pub reached: bool,
}

impl Default for RideStats {
    fn default() -> Self {
        Self { teleports: 0, building_frames: 0, water_frames: 0, min_stamina: 100.0, dismounted: false, reached: false }
    }
}

/// The verdict on a finished run: `Err` names the first rule that failed.
pub fn verdict(s: &RideStats, seconds: f32, limit_s: f32, fail: Option<&str>) -> Result<(), String> {
    if let Some(why) = fail {
        return Err(why.to_string());
    }
    if !s.reached {
        return Err(format!("did not reach the town centre within {limit_s:.0} s"));
    }
    if seconds > limit_s {
        return Err(format!("took {seconds:.1} s, limit {limit_s:.0} s"));
    }
    if s.teleports > 0 {
        return Err(format!("the horse teleported {} time(s)", s.teleports));
    }
    if s.building_frames > 0 {
        return Err(format!("the horse was in a building for {} frame(s)", s.building_frames));
    }
    if s.water_frames > 0 {
        return Err(format!("the horse was in water for {} frame(s)", s.water_frames));
    }
    if s.min_stamina < 0.0 {
        return Err("stamina went below 0".to_string());
    }
    if !s.dismounted {
        return Err("the rider did not get off".to_string());
    }
    Ok(())
}
