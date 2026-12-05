//! Chunk order for the same picture every run (R71). `chunks_in_order` gives the loaded chunks sorted
//! by position (the render draws them in that order: equal depths then win the same way every run).
//! Scene runs (`--fixed-dt`) also wait for each frame's chunks (`collect_in_flight_sorted`), so the owner's
//! threaded loading in `streaming.rs` is left alone for play.

use std::time::Duration;

use super::{Built, LoadedChunk, Streamer};

/// A chunk that takes longer than this is treated as lost, so a stuck worker cannot hang a scene run.
const CHUNK_WAIT: Duration = Duration::from_secs(30); // new: DECISIONS 2026-12-05 (scene runs only)

impl Streamer {
    /// The loaded chunks, sorted by position (a HashMap's order changes from run to run).
    pub fn chunks_in_order(&self) -> Vec<&LoadedChunk> {
        let mut keys: Vec<_> = self.chunks.keys().copied().collect();
        keys.sort_by_key(|c| (c.x, c.y));
        keys.iter().filter_map(|c| self.chunks.get(c)).collect()
    }

    /// Waits for every chunk in flight and puts them into `out`, sorted by chunk coordinate.
    pub(super) fn collect_in_flight_sorted(&mut self, out: &mut Vec<Built>) {
        let waiting = self.in_flight.len();
        for _ in 0..waiting {
            match self.rx.recv_timeout(CHUNK_WAIT) {
                Ok(built) => out.push(built),
                Err(_) => break,
            }
        }
        out.sort_by_key(|b| (b.coord.x, b.coord.y));
    }
}
