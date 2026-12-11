#![allow(clippy::too_many_arguments)] // each frame step takes the state groups it touches as separate borrows
//! Application orchestration and frame pipeline modules.

pub mod bug_snapshot_glue;
pub mod free_fly_glue;
pub mod minimap;
mod minimap_cache;
mod minimap_draw;
mod minimap_metro;
pub(crate) mod minimap_noise;

pub mod anim_shot;
pub mod bench;
pub mod bench_v10_run; // V10 P7: 60 s flythrough benchmark glue
pub mod frame_actors;
mod frame_boats;
mod frame_actors_combat;
mod shield_hold;
mod frame_actors_move;
mod frame_camp_guards;
mod frame_camp_nights;
pub mod frame_audio;
pub mod frame_gore;
pub mod frame_camp;
pub mod frame_cars;
pub mod frame_guild;
mod frame_horses;
pub mod frame_input;
pub mod frame_water;
mod water_fill;
pub mod frame_sim;
mod frame_sim_actors;
mod frame_sim_player;
mod frame_sim_zombies;
pub mod frame_siege;
pub mod frame_team;
pub(crate) mod frame_pens;
mod frame_team_revive;
mod frame_recruit_revive;
mod frame_squad_keys;
mod frame_team_view;
pub mod frame_ui;
pub mod frame_warmth;
pub mod frame_fire; // new: R89 grass fire per frame
pub mod frame_wet; // new: R88 puddles and footprints
pub(crate) mod metro_flags;
mod metro_flags_r41;
mod metro_flags_r42;
mod metro_flags_r43;
mod metro_flags_r44;
mod metro_flags_r45;
mod metro_flags_r46a;
mod metro_flags_r46b;
mod metro_flags_r47;
#[cfg(test)]
#[path = "metro_flags_r44_tests.rs"]
mod metro_flags_r44_tests;

#[cfg(test)]
#[path = "metro_flags_r45_tests.rs"]
mod metro_flags_r45_tests;
#[cfg(test)]
#[path = "metro_flags_r46a_tests.rs"]
mod metro_flags_r46a_tests;
#[cfg(test)]
#[path = "metro_flags_r46b_tests.rs"]
mod metro_flags_r46b_tests;
#[cfg(test)]
#[path = "metro_flags_r47_tests.rs"]
mod metro_flags_r47_tests;
pub mod frame_world;
pub mod render_frame;
pub mod save_load;
#[cfg(test)]
pub mod spikes;
pub mod start_world;
pub mod startup;
pub mod test_flags;
pub mod state;
pub mod stats;

pub use state::*;
