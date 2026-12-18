//! A Stage Dive's Balance on the desk (Task 21b; design 8.4): how `Event::DiveBalanced` lands.
//!
//! The desk asks as for boxing (`kick`: `AutoBalance`, or `Measure` for a match to keep, such as an opened fight
//! file's); the engine tests the match and, under `AutoBalance`, may take BL2's step for an unfair squad. The answer
//! is the Balance row's (`BalanceView::dive`, in place of boxing's figures). A step that made the match fair is the
//! draft's match from then on: a new generation whose numbers these are (`refeed`, not tested again), so the setup
//! sheet's fairness line, tested on the same seeds, says the same. A match that isn't fair can't be made as Stage
//! Dive: nothing more starts in its generation (as after a balance that failed) and why is a notice. Fair, the
//! search starts (`kick`).

use bf_core::fightfile::Game;

use super::{AppState, Effect};
use crate::model::balance::DiveBalance;
use crate::model::{Gen, Notice};

impl AppState {
    /// `Event::DiveBalanced` of generation `generation`: taken when it is the current generation's Balance or
    /// measurement of a Stage Dive (see the module's notes).
    pub(super) fn dive_balanced(&mut self, generation: Gen, balance: DiveBalance, fx: &mut Vec<Effect>) {
        let asked = self.vm.balance.running.is_some() || self.measuring;
        if generation != self.generation || !asked || self.vm.draft.game != Game::StageDive {
            return;
        }
        self.vm.balance.running = None;
        self.measuring = false;
        if let Some(dive) = balance.step.clone() {
            // the step's match, whose numbers these are: a new generation, not tested again
            self.vm.draft.dive = dive;
            self.refeed(fx);
        }
        if !balance.fair {
            self.balance_failed = true;
            if let Some(why) = &balance.why {
                self.vm.notices.push(Notice {
                    text: format!("Can't make as Stage Dive: {why}."),
                });
            }
        }
        self.vm.balance.dive = Some(balance);
        self.kick(fx);
    }
}
