use std::sync::RwLock;

use crate::streaming::Streamer;

/// Base camp settlement model (`data/camp_layout.json` settlementModel).
const BASE_CAMP_MODEL: &str = "settlement";

/// Camp settlement model the camp chunk is built with; `None` = the base model. Set by `Streamer::set_camp_model` (R58-09).
static CAMP_MODEL: RwLock<Option<String>> = RwLock::new(None);

pub(super) fn camp_model_name() -> String {
    CAMP_MODEL
        .read()
        .ok()
        .and_then(|cur| cur.clone())
        .unwrap_or_else(|| BASE_CAMP_MODEL.to_string())
}

impl Streamer {
    /// Picks the camp settlement model (base or breached palisade). A change rebuilds the camp chunk.
    pub fn set_camp_model(&mut self, model: &str) {
        let changed = match CAMP_MODEL.write() {
            Ok(mut cur) => {
                let same = cur.as_deref().unwrap_or(BASE_CAMP_MODEL) == model;
                if !same {
                    *cur = Some(model.to_string());
                }
                !same
            }
            Err(_) => false,
        };
        if changed {
            let chunk = self.camp_chunk;
            self.reload_chunks(&[chunk]);
        }
    }
}
