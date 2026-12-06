//! Picks which animation clip a model plays for a wanted clip name (R93).

use std::collections::HashMap;

/// The clip to play for `wanted`: the clip itself if the model has it, else the species'
/// `clipFallbacks` entry if the model has that, else `idle`. None when the model has no clip at all.
pub fn resolve_clip<'a>(
    wanted: &'a str,
    fallbacks: &'a HashMap<String, String>,
    has: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    if has(wanted) {
        return Some(wanted);
    }
    if let Some(alt) = fallbacks.get(wanted)
        && has(alt)
    {
        return Some(alt.as_str());
    }
    has("idle").then_some("idle")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r93_resolve_clip_prefers_clip_then_fallback_then_idle() {
        let mut fb = HashMap::new();
        fb.insert("charge".to_string(), "run".to_string());
        let has = |n: &str| matches!(n, "idle" | "run" | "walk");
        assert_eq!(resolve_clip("walk", &fb, has), Some("walk"));
        assert_eq!(resolve_clip("charge", &fb, has), Some("run"));
        assert_eq!(resolve_clip("alert", &fb, has), Some("idle"));
        assert_eq!(resolve_clip("alert", &fb, |n| n == "run"), None);
    }
}
