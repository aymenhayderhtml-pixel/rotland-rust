//! `act [frames]`: presses the use key (E) for the thing the player faces, if the game shows a prompt.

use super::cmd_move;
use super::commands::Ctx;

/// `OK act <prompt>` when the game offers something to use now (the key is queued), else `ERR nothing to use`.
pub fn act(ctx: &mut Ctx, frames: u32) -> String {
    // The prompt from the last frame: commands run before the frame's update.
    let prompt = ctx.play.play.as_ref().map(|p| p.prompt_text().to_string()).unwrap_or_default();
    if prompt.is_empty() {
        return "ERR nothing to use".to_string();
    }
    let _ = cmd_move::press("e", frames);
    format!("OK act {prompt}")
}
