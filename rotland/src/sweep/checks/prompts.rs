//! A prompt on screen must have text.

use super::Ctx;

pub fn check(ctx: &Ctx) -> Vec<String> {
    match ctx.play.hint_text.as_deref() {
        Some(text) if text.trim().is_empty() => vec!["prompt with empty text".to_string()],
        _ => Vec::new(),
    }
}
