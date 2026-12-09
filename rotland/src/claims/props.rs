//! The claim flag and its storage chest, drawn as props while claimed.

use std::sync::atomic::{AtomicBool, Ordering};

use glam::Vec3;

use crate::props::{Placed, PropLibrary};

use super::ClaimsPlay;

/// The model of the claim flag pole.
const FLAG_MODEL: &str = "flag_pole_wall";
/// The model of the safehouse storage chest.
const CHEST_MODEL: &str = "safehouse_chest";
/// The model of the safehouse bed.
const BED_MODEL: &str = "safehouse_bed";

static MISSING_WARNED: AtomicBool = AtomicBool::new(false);

impl ClaimsPlay {
    /// Placed props for every claim: a flag pole at the flag, a chest beside it and a bed.
    pub fn placed(
        &self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) -> Vec<Placed> {
        let Some(cfg) = self.cfg.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for claim in self.state.list() {
            let at = claim.position();
            push(library, device, pack, &mut out, FLAG_MODEL, at);
            push(
                library,
                device,
                pack,
                &mut out,
                CHEST_MODEL,
                at + Vec3::new(cfg.chest_offset_m, 0.0, 0.0),
            );
            push(
                library,
                device,
                pack,
                &mut out,
                BED_MODEL,
                at - Vec3::new(cfg.bed_offset_m, 0.0, 0.0),
            );
        }
        out
    }
}

/// Adds one prop at `at`; a model missing from the pack is skipped (warned once).
fn push(
    library: &mut PropLibrary,
    device: &wgpu::Device,
    pack: &pack::ModelPack,
    out: &mut Vec<Placed>,
    id: &str,
    at: Vec3,
) {
    match library.get(device, pack, id, false) {
        Some(slot) => out.push(library.place(slot, at, 0.0, 1.0)),
        None => {
            if !MISSING_WARNED.swap(true, Ordering::Relaxed) {
                log::warn!("claims: model {id} is not in the pack; that safehouse prop is not drawn");
            }
        }
    }
}
