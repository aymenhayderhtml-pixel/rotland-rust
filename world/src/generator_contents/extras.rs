//! Safe house, rooftop camp and climb extras for a chunk.

use std::sync::atomic::{AtomicBool, Ordering};

use glam::{IVec2, Vec3};

use crate::generator::WorldGenerator;
use crate::metro::safehouse::{RooftopNpc, safe_house_layout};
use crate::metro::{ClimbBox, ClimbLadder};
use crate::scatter::PropInstance;

/// Whether the safe house rope ladder is lowered (R44). Chunks built after the call use it;
/// the play side reloads the chunks around the roof when it changes.
static SAFEHOUSE_LADDER_DOWN: AtomicBool = AtomicBool::new(false);

impl WorldGenerator {
    /// Sets the safe house rope ladder state for chunks built from now on (R44).
    pub fn set_safehouse_ladder_down(down: bool) {
        SAFEHOUSE_LADDER_DOWN.store(down, Ordering::Relaxed);
    }

    /// The safe house props (shack, bed, chest, sign, rope) and the rooftop camp props and people
    /// for one chunk (R44). The people are also returned, for the trader's [E] prompt.
    pub fn metro_safehouse_extras(&self, coord: IVec2) -> (Vec<PropInstance>, Vec<RooftopNpc>) {
        let Some(metro) = self.metro_world() else {
            return (Vec::new(), Vec::new());
        };
        let Some(layout) = safe_house_layout() else {
            return (Vec::new(), Vec::new());
        };
        let chunk = (coord.x, coord.y);
        let hfn = &|x: f32, z: f32| self.height(x, z);
        let down = SAFEHOUSE_LADDER_DOWN.load(Ordering::Relaxed);
        let mut props = crate::metro::safehouse::safehouse_in_chunk(metro, layout, chunk, hfn, down).props;
        let (camp, npcs) = crate::metro::safehouse::rooftop_camp_in_chunk(metro, layout, chunk);
        props.extend(camp.props);
        // The rooftop people are not props: the play side draws them as animated figures (camp_npcs).
        (props, npcs)
    }

    /// The home camp's travel point (R44-05): the camp's respawn point. No prop is placed here
    /// (a sign would change the camp chunk that the city tests compare).
    pub fn home_sign_pos(&self) -> Option<Vec3> {
        let site = self.settlements().first()?;
        Some(site.respawn_point(self.config()))
    }

    /// Extra ladders and box colliders for New Halden's climbable towers and rooftop bridges.
    pub fn metro_climb_extras(&self, coord: IVec2) -> (Vec<ClimbLadder>, Vec<ClimbBox>) {
        let Some(metro) = self.metro_world() else {
            return (Vec::new(), Vec::new());
        };
        let chunk = (coord.x, coord.y);
        let hfn = &|x: f32, z: f32| self.height(x, z);
        let climb = crate::metro::climb_in_chunk(metro, chunk, hfn);
        let rooftops = crate::metro::rooftops_in_chunk(metro, chunk);
        let mut ladders = climb.ladders;
        ladders.extend(rooftops.ladders);
        let mut boxes = climb.boxes;
        boxes.extend(rooftops.boxes);
        (ladders, boxes)
    }
}
