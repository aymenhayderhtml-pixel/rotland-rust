use super::*;

/// The state of one scripted run.
#[derive(Clone, Debug)]
pub struct TameRun {
    pub kind: RunKind,
    pub elapsed: f32,
    pub phase: RunPhase,
    pub wild_id: u64,
    pub wild_uid: u64,
    pub food_start: u32,
    pub food_left: u32,
    pub tame_secs: Option<f32>,
    pub trust: f32,
    pub feeds: u32,
    pub follow_m: f32,
    pub last_horse: Option<Vec3>,
    pub walk_dir: Vec2,
    pub twin_gone: bool,
    /// Largest measured player speed while approaching crouched (m/s), and the window's start.
    pub max_speed: f32,
    pub speed_sample: Option<(f32, Vec3)>,
    /// Home run: the waypoints (the gate, then the camp centre), the camp, its clear zone, and the
    /// tamed horse's teleports when the run began.
    pub waypoints: Vec<Vec2>,
    pub camp: Vec2,
    pub clear_m: f32,
    pub teleports_at_start: u32,
    pub teleports: u32,
    pub home_secs: Option<f32>,
    pub home_gap: f32,
    /// `Some(reason)` when the run failed; `Some("")` when it passed.
    pub fail: Option<String>,
    pub reported: bool,
}

impl TameRun {
    pub fn new(wild_id: u64, wild_uid: u64, food_start: u32) -> Self {
        Self {
            kind: RunKind::Tame,
            elapsed: 0.0,
            phase: RunPhase::Approach,
            wild_id,
            wild_uid,
            food_start,
            food_left: food_start,
            tame_secs: None,
            trust: 0.0,
            feeds: 0,
            follow_m: 0.0,
            last_horse: None,
            walk_dir: Vec2::ZERO,
            twin_gone: false,
            max_speed: 0.0,
            speed_sample: None,
            waypoints: Vec::new(),
            camp: Vec2::ZERO,
            clear_m: 0.0,
            teleports_at_start: 0,
            teleports: 0,
            home_secs: None,
            home_gap: f32::INFINITY,
            fail: None,
            reported: false,
        }
    }

    /// The home run: the tamed horse is already with the player; the gate and the camp centre are
    /// the waypoints, and the clear zone is the pass area.
    pub fn home(waypoints: Vec<Vec2>, camp: Vec2, clear_m: f32, teleports: u32) -> Self {
        let mut run = Self::new(0, 0, 0);
        run.kind = RunKind::Home;
        run.phase = RunPhase::Home;
        run.waypoints = waypoints;
        run.camp = camp;
        run.clear_m = clear_m;
        run.teleports_at_start = teleports;
        run
    }
}
