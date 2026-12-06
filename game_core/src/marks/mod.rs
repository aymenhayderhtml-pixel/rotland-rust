//! Marks left on the world by shots (R85): a fixed ring of bullet holes, timed and capped by
//! `data/impact_marks.json`. Pure logic; the drawing is in `rotland/src/bullet_holes/`.

mod config;
mod holes;
mod ring;
#[cfg(test)]
mod tests;

pub use config::ImpactMarksConfig;
pub use holes::{BulletHole, BulletHoles};
pub use ring::Ring;
