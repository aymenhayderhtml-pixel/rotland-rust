//! Start state of the R46a `--metro=subway*` flags: the hour and the flashlight. The poses are in
//! `metro_flags_r46a`.

use crate::app::metro_flags::MetroSpot;
use crate::app::metro_flags_r46a::{is_subway_spot, spot_flashlight, spot_hour};
use crate::app::state::{PlaySide, RenderState, SessionState};

/// Applies the subway spot state after the pose is set: the flashlight on or off, and the hour
/// (the clock is frozen there, like the other spots). Other spots are left alone.
pub(super) fn apply_subway_flags(play: &mut PlaySide, render: &mut RenderState, session: &SessionState) {
    let Some(spot) = session.test_flags.metro.as_deref().and_then(MetroSpot::parse) else {
        return;
    };
    if !is_subway_spot(spot) {
        return;
    }
    render.flashlight_on = spot_flashlight(spot);
    if !play.clock_frozen {
        let hour = spot_hour(spot);
        play.hour = hour;
        play.clock.set_time(hour);
        play.clock_frozen = true;
    }
}
