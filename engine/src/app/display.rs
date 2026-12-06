use super::*;

/// Request from the game to change dynamic display settings (render scale and vsync).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayRequest {
    pub render_scale: f32,
    pub vsync: bool,
}

impl DisplayRequest {
    pub const fn new(render_scale: f32, vsync: bool) -> Self {
        Self {
            render_scale,
            vsync,
        }
    }
}

/// Detected changes to display settings to be applied by the engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayChange {
    pub new_scale: Option<f32>,
    pub new_vsync: Option<bool>,
}

impl DisplayChange {
}

/// Checks if the game requested display settings changes that differ from the current state,
/// respecting CLI argument overrides. CLI `--scale` and `--vsync` always win over game requests.
pub fn check_display_change(
    args: &EngineArgs,
    current_scale: f32,
    current_vsync: bool,
    req: Option<DisplayRequest>,
) -> Option<DisplayChange> {
    let req = req?;

    let cli_has_scale = args
        .all
        .iter()
        .any(|arg| arg == "--scale" || arg.starts_with("--scale="));
    let new_scale = if cli_has_scale {
        None
    } else {
        let clamped = req.render_scale.clamp(0.5, 1.0);
        if (clamped - current_scale).abs() > 0.001 {
            Some(clamped)
        } else {
            None
        }
    };

    let cli_has_vsync = args
        .all
        .iter()
        .any(|arg| arg == "--vsync" || arg.starts_with("--vsync="));
    let new_vsync = if cli_has_vsync {
        None
    } else if req.vsync != current_vsync {
        Some(req.vsync)
    } else {
        None
    };

    if new_scale.is_some() || new_vsync.is_some() {
        Some(DisplayChange {
            new_scale,
            new_vsync,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_change_none_when_no_request() {
        let args = EngineArgs::parse(vec![]);
        assert_eq!(check_display_change(&args, 1.0, false, None), None);
    }

    #[test]
    fn display_change_detects_scale_and_vsync_diff() {
        let args = EngineArgs::parse(vec![]);
        let req = Some(DisplayRequest {
            render_scale: 0.7,
            vsync: true,
        });
        let change = check_display_change(&args, 1.0, false, req);
        assert_eq!(
            change,
            Some(DisplayChange {
                new_scale: Some(0.7),
                new_vsync: Some(true),
            })
        );
    }

    #[test]
    fn display_change_detects_scale_only() {
        let args = EngineArgs::parse(vec![]);
        let req = Some(DisplayRequest {
            render_scale: 0.8,
            vsync: false,
        });
        let change = check_display_change(&args, 1.0, false, req);
        assert_eq!(
            change,
            Some(DisplayChange {
                new_scale: Some(0.8),
                new_vsync: None,
            })
        );
    }

    #[test]
    fn display_change_detects_vsync_only() {
        let args = EngineArgs::parse(vec![]);
        let req = Some(DisplayRequest {
            render_scale: 1.0,
            vsync: true,
        });
        let change = check_display_change(&args, 1.0, false, req);
        assert_eq!(
            change,
            Some(DisplayChange {
                new_scale: None,
                new_vsync: Some(true),
            })
        );
    }

    #[test]
    fn display_change_none_when_values_match() {
        let args = EngineArgs::parse(vec![]);
        let req = Some(DisplayRequest {
            render_scale: 0.75,
            vsync: true,
        });
        let change = check_display_change(&args, 0.75, true, req);
        assert_eq!(change, None);
    }

    #[test]
    fn display_change_clamps_render_scale() {
        let args = EngineArgs::parse(vec![]);
        let req_low = Some(DisplayRequest {
            render_scale: 0.2,
            vsync: false,
        });
        let change_low = check_display_change(&args, 1.0, false, req_low);
        assert_eq!(
            change_low,
            Some(DisplayChange {
                new_scale: Some(0.5),
                new_vsync: None,
            })
        );

        let req_high = Some(DisplayRequest {
            render_scale: 1.5,
            vsync: false,
        });
        let change_high = check_display_change(&args, 0.8, false, req_high);
        assert_eq!(
            change_high,
            Some(DisplayChange {
                new_scale: Some(1.0),
                new_vsync: None,
            })
        );
    }
}
