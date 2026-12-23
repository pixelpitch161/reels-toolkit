//! The director.

use bf_dive::record::Match;

use super::cue::{Cues, Extras};
use super::geo::Geo;
use crate::camera::V3;

/// What the picture plays of the fight `m` on the stage `geo`.
pub fn direct(m: &Match, _geo: &Geo, _rings: &[V3]) -> Cues {
    Cues {
        clock: m.clock,
        fighters: m.fighters.clone(),
        acts: Vec::new(),
        extras: Extras::default(),
        outs: Vec::new(),
        winner: m.winner,
        late: Vec::new(),
    }
}
