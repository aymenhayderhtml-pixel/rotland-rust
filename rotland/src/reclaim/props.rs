//! The outpost props of freed towns (V10 P3 RF): a trader stall and the waiting supply crates.

use std::sync::atomic::{AtomicBool, Ordering};

use glam::Vec3;

use crate::props::{Placed, PropLibrary};

use super::ReclaimPlay;

/// The model of the outpost trader stall (the rooftop camp's stall).
const STALL_MODEL: &str = "rooftop_trader_stall";
/// The model of a supply crate.
const CRATE_MODEL: &str = "crate_loot";

static MISSING_WARNED: AtomicBool = AtomicBool::new(false);

impl ReclaimPlay {
    /// Props at freed towns: a trader stall at each outpost and one crate per supply drop.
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
        for (_, at) in &self.outposts {
            let stall = *at + Vec3::new(cfg.outpost.trader_offset_m, 0.0, 0.0);
            push(library, device, pack, &mut out, STALL_MODEL, stall);
        }
        for drop in &self.supplies {
            push(library, device, pack, &mut out, CRATE_MODEL, drop.position);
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
                log::warn!("reclaim: model {id} is not in the pack; that outpost prop is not drawn");
            }
        }
    }
}
