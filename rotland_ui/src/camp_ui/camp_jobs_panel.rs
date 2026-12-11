//! The Workers tab: give camp members a job (V10 B6).

use engine::egui::{self, RichText, vec2};

use crate::camp_ui::action::CampAction;
use crate::camp_ui::state::CampUiState;
use crate::camp_ui::view::CampView;
use crate::menus::theme::{self, ButtonTone};

const NAME_W: f32 = 120.0;
const NONE_W: f32 = 60.0;
const JOB_W: f32 = 96.0;
const ROW_H: f32 = 28.0;

/// Draws the worker list: one row per camp member with a button per job.
pub fn draw_camp_jobs(
    ui: &mut egui::Ui,
    _state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    let Some(jobs) = view.camp_jobs.as_ref() else {
        ui.label(
            RichText::new("Camp workers unavailable.")
                .size(theme::FONT_BODY)
                .color(theme::TEXT_MUTED),
        );
        return None;
    };

    let mut action = None;
    ui.label(
        RichText::new("Camp workers")
            .size(theme::FONT_SUBHEADING)
            .color(theme::TEXT_PRIMARY)
            .strong(),
    );
    ui.label(
        RichText::new("Give a member a job: they walk to the spot and their work pays out every game hour.")
            .size(theme::FONT_HELP)
            .color(theme::TEXT_MUTED),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "Furnace ore {}   Ingots {}   Farm bonus +{:.1}   Wall repair {:.0} hp   Guard hours {}",
            jobs.furnace_ore, jobs.ingots, jobs.farm_bonus, jobs.repair_total, jobs.guard_hours,
        ))
        .size(theme::FONT_BODY)
        .color(theme::SAFE_HOVER),
    );
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);

    for worker in &jobs.workers {
        ui.horizontal(|ui| {
            ui.add_sized(
                vec2(NAME_W, ROW_H),
                egui::Label::new(
                    RichText::new(worker.name.as_str())
                        .size(theme::FONT_BODY)
                        .color(theme::TEXT_PRIMARY)
                        .strong(),
                ),
            );
            if theme::menu_button(ui, "None", vec2(NONE_W, ROW_H), 1.0, ButtonTone::Default, true)
                .clicked()
            {
                action = Some(CampAction::AssignCampJob {
                    worker: worker.id.clone(),
                    job: None,
                });
            }
            for job in &jobs.jobs {
                let selected = worker.job.as_deref() == Some(job.id.as_str());
                let enabled = selected || job.workers < job.max;
                let tone = if selected { ButtonTone::Primary } else { ButtonTone::Default };
                let label = format!("{} {}/{}", job.name, job.workers, job.max);
                let response =
                    theme::menu_button(ui, &label, vec2(JOB_W, ROW_H), 1.0, tone, enabled);
                if response.clicked() {
                    action = Some(CampAction::AssignCampJob {
                        worker: worker.id.clone(),
                        job: Some(job.id.clone()),
                    });
                }
                if !job.desc.is_empty() {
                    response.on_hover_text(job.desc.as_str());
                }
            }
        });
        if !worker.morale.is_empty() {
            ui.label(
                RichText::new(worker.morale.as_str())
                    .size(theme::FONT_HELP)
                    .color(theme::TEXT_MUTED),
            );
        }
        ui.add_space(4.0);
    }

    action
}
