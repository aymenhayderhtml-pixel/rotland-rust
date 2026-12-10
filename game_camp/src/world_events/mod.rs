//! V10 W6 W5: curveball world events.
//!
//! Every few game days one random event runs for one or two days: acid rain, a fuel drought,
//! a mega herd crossing the map, a trader boom or aggressive nights. The rules here are pure:
//! the config from `data/world_events.json`, the effect numbers and the small state machine
//! that rolls and ends events. `rotland/` wires the effects into the game and saves the state.

mod config;
mod effects;
mod state;

pub use config::{EventDef, WorldEventsConfig, WorldEventsLoadError};
pub use effects::EventEffects;
pub use state::{ActiveEvent, EventChange, WorldEventsState, WORLD_EVENTS_SAVE_ID};
