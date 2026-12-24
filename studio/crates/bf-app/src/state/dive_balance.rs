//! A Stage Dive's Balance on the desk: how `Event::DiveBalanced` lands.
//!
//! The desk asks for it as for boxing's (`kick`), by itself whenever the fighters, the stage, the start or the tempo
//! change: `AutoBalance` for a match whose dials are not set, `Measure` for one that has them (an opened fight file's).
//! The two dials it found are the draft's from then on (`refeed` keeps them there): they are no part of what feeds the
//! fight, so no new generation begins. Where they can't make the match fair or end it on time, nothing more starts in its
//! generation (as after a balance that failed), and the desk says why with a stage where it works
//! (`DiveBalance::trouble`, `DiveBalance::offer`). Otherwise the search starts (`kick`).

use bf_core::fightfile::Game;

use super::{AppState, Effect};
use crate::model::Gen;
use crate::model::balance::DiveBalance;

impl AppState {
    /// `Event::DiveBalanced` of generation `generation`: taken when it is the current generation's Balance or
    /// measurement of a Stage Dive (see the module's notes).
    pub(super) fn dive_balanced(&mut self, generation: Gen, balance: DiveBalance, fx: &mut Vec<Effect>) {
        let asked = self.vm.balance.running.is_some() || self.vm.balance.measuring;
        if generation != self.generation || !asked || self.vm.draft.game != Game::StageDive {
            return;
        }
        self.vm.balance.running = None;
        self.vm.balance.measuring = false;
        self.balance_failed = balance.trouble.is_some();
        self.vm.balance.dive = Some(balance);
        self.settle(fx);
    }
}
