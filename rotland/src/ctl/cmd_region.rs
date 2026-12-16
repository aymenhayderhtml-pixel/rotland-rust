//! `region`: one line per territory with its live numbers, for checking region orders.

use super::commands::Ctx;

/// `OK region <n> territories, day <d>` then `id owner pop food defence horde threat focus` per line.
pub fn region(ctx: &Ctx) -> String {
    let state = ctx.play.region_play.state();
    let mut out = format!("OK region {} territories, day {}", state.territories.len(), state.day);
    let play = &ctx.play.region_play;
    for t in &state.territories {
        out.push_str(&format!(
            "\n{} {} pop {} food {:.0} defence {:.0} horde {:.0} threat {:.2} focus {}",
            t.id, t.owner, t.population, t.food, t.defence, t.horde, t.threat, t.focus
        ));
        // Screen centre (1920x1080) only while the map is drawn: aim `click` at it.
        if play.view_open
            && let Some((_, [sx, sy])) = play.ui.centres.iter().find(|(id, _)| *id == t.id)
        {
            out.push_str(&format!(" at {sx} {sy}"));
        }
    }
    out
}
