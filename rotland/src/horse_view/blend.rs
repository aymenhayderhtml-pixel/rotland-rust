//! Smooth clip changes for the horses (R51-06a). When a horse's clip changes, it blends from the pose
//! on screen into the new clip, so the head doesn't jump (graze has the head at the ground, idle has
//! it up). Pure logic on the engine's rig: no GPU, so the tests run headless.

use engine::anim::Rig;
use glam::{Quat, Vec3};
use pack::Clip;

use super::clips::clip_time;

/// One joint's local transform: translation, rotation, scale.
pub type Local = (Vec3, Quat, Vec3);

// new: DECISIONS 2026-12-01 (normal clip change blends over a quarter second: smooth, not floaty)
pub const BLEND_SECONDS: f32 = 0.25;
// new: DECISIONS 2026-12-01 (rear and hurt are quick reactions, so they blend in 0.10 s)
pub const REACT_BLEND_SECONDS: f32 = 0.10;
// new: DECISIONS 2026-12-01 (die settles a little slower: 0.15 s)
pub const DIE_BLEND_SECONDS: f32 = 0.15;

/// How long the blend into `clip` lasts.
pub fn blend_seconds(clip: &str) -> f32 {
    match clip {
        "rear" | "hurt" => REACT_BLEND_SECONDS,
        "die" => DIE_BLEND_SECONDS,
        _ => BLEND_SECONDS,
    }
}

/// Smoothstep: starts and ends slowly. `t` is clamped to 0..1.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One joint: lerp translation and scale, slerp rotation the short way round. `w` 0 = `a`, 1 = `b`.
fn blend_one(a: &Local, b: &Local, w: f32) -> Local {
    let mut rot_b = b.1;
    if a.1.dot(rot_b) < 0.0 {
        rot_b = -rot_b;
    }
    (a.0.lerp(b.0, w), a.1.slerp(rot_b, w).normalize(), a.2.lerp(b.2, w))
}

/// Blends `from` into `to` by `w` (after easing is applied by the caller) into `out`.
pub fn blend_into(from: &[Local], to: &[Local], w: f32, out: &mut Vec<Local>) {
    out.clear();
    out.extend(from.iter().zip(to).map(|(a, b)| blend_one(a, b, w)));
}

/// What one horse is showing: its clip and clock, and the pose it is blending away from.
#[derive(Clone, Copy, Debug)]
pub struct Pose<'a> {
    pub clip: &'a str,
    pub clock: f32,
    pub phase: f32,
    pub from: Option<&'a [Local]>,
    pub elapsed: f32,
    pub seconds: f32,
}

/// The clip to play: `name` if the model has it, else `idle`, else `None`.
fn find_clip<'a>(clips: &'a [Clip], name: &str) -> Option<&'a Clip> {
    clips
        .iter()
        .find(|c| c.name == name)
        .or_else(|| clips.iter().find(|c| c.name == "idle"))
}

/// The clip's own local pose at `clock` (the rest pose when the model has no usable clip).
fn target_local(rig: &Rig, clips: &[Clip], name: &str, clock: f32, phase: f32, out: &mut Vec<Local>) {
    out.clear();
    match find_clip(clips, name) {
        Some(clip) => {
            out.resize(rig.joint_count(), (Vec3::ZERO, Quat::IDENTITY, Vec3::ONE));
            rig.local_pose_into(clip, clip_time(&clip.name, clock, clip.duration, phase), out);
        }
        None => out.extend_from_slice(rig.rest_pose()),
    }
}

/// The local pose a horse shows now: its clip, or the blend from the pose it was showing.
/// `scratch` is a reusable buffer, so no allocation once it has grown.
pub fn drawn_local(rig: &Rig, clips: &[Clip], p: Pose<'_>, scratch: &mut Vec<Local>, out: &mut Vec<Local>) {
    target_local(rig, clips, p.clip, p.clock, p.phase, scratch);
    match p.from {
        Some(from) => {
            let t = if p.seconds > 0.0 { p.elapsed / p.seconds } else { 1.0 };
            blend_into(from, scratch, ease(t), out);
        }
        None => {
            out.clear();
            out.extend_from_slice(scratch);
        }
    }
}

/// One horse's blend state between frames.
#[derive(Clone, Debug)]
pub struct ClipBlend {
    pub clip: String,
    pub clock: f32,
    pub phase: f32,
    /// The pose the blend starts from. None once the blend has finished (or never started).
    pub from: Option<Vec<Local>>,
    pub elapsed: f32,
    pub seconds: f32,
}

impl ClipBlend {
    pub fn pose(&self) -> Pose<'_> {
        Pose {
            clip: &self.clip,
            clock: self.clock,
            phase: self.phase,
            from: self.from.as_deref(),
            elapsed: self.elapsed,
            seconds: self.seconds,
        }
    }

    /// A horse that has just appeared: no blend.
    fn settled(clip: &str, clock: f32, phase: f32) -> Self {
        Self { clip: clip.to_string(), clock, phase, from: None, elapsed: 0.0, seconds: blend_seconds(clip) }
    }

    /// Moves the clock on and ends the blend when its time is up (the `from` pose is dropped then).
    fn advance(&mut self, dt: f32, clock: f32, phase: f32) {
        self.clock = clock;
        self.phase = phase;
        if self.from.is_some() {
            self.elapsed += dt;
            if self.elapsed >= self.seconds {
                self.from = None;
            }
        }
    }
}

/// This frame's blend state for one horse. A changed clip starts a blend from the pose on screen
/// (the previous state's pose, which already includes any blend still running), so nothing jumps.
pub fn step_blend(prev: Option<ClipBlend>, rig: &Rig, clips: &[Clip], clip: &str, clock: f32, phase: f32, dt: f32) -> ClipBlend {
    match prev {
        None => ClipBlend::settled(clip, clock, phase),
        Some(mut b) if b.clip == clip => {
            b.advance(dt, clock, phase);
            b
        }
        Some(b) => {
            let mut from = Vec::new();
            let mut scratch = Vec::new();
            drawn_local(rig, clips, b.pose(), &mut scratch, &mut from);
            ClipBlend {
                clip: clip.to_string(),
                clock,
                phase,
                from: Some(from),
                elapsed: 0.0,
                seconds: blend_seconds(clip),
            }
        }
    }
}
