//! Stage Dive's Match row and its setup sheet (Task 22; design 8.2 and 8.3): the kind of match, how many, who fills
//! the extra places, the stage, the start and the drag on the stage map, the fairness line and Done.
//!
//! What the sheet changes feeds the fight (`DiveDraft::settings`), so `settle` begins a new generation for it as for
//! any other change. While the sheet is open nothing starts by itself but the fairness line's test fights
//! (`Command::TestMatch`, once per generation once the fighters are described: `test_match`); Done closes the sheet
//! and `kick` starts Balance, then Find fights, for the match as set. An auto fill asks the engine for the places
//! (`Command::FillPlaces`) when it is chosen and when the kind or the head count changes under it, and again for the
//! new generation when any other change lands while it is outstanding (`ask_fill_again`); its answer fills the
//! unlocked places of the generation and the fill it was asked for, unless the owner went back to By hand. The sheet
//! belongs to the desk: leaving the desk or opening a drawer is Done. A change of kind, head count or stage starts
//! the fighters from the start chosen again (the dice rolled again, squares moved by hand dropped back to their
//! start), as the squares were for the old line-up.

use bf_core::fightfile::{FREE_FOR_ALL, Game, SQUAD};

use super::{AppState, Effect};
use crate::model::desk::MatchSheet;
use crate::model::draft::{DiveDraft, Fill, Kind, Place, StartChoice};
use crate::seam::Command;

/// What the owner does on the setup sheet.
#[derive(Clone, Debug, PartialEq)]
pub enum MatchAction {
    /// The Match row: the sheet opens over the desk (a Stage Dive only).
    Open,
    /// Done (or Escape, or a click beside the sheet): the sheet closes, and Balance and Find fights run again for
    /// the match as set.
    Done,
    /// Kind: 1 v 1, Squads, Pairs, Free for all.
    SetKind(Kind),
    /// How many: a squad side's count (2 to 4; the other side keeps within one of it).
    SetCount { side: usize, count: u8 },
    /// How many: a Free For All's players (3 to 6).
    SetPlayers(u8),
    /// The picker opens for an extra place, or (`None`) closes.
    Pick(Option<usize>),
    /// An extra place takes a fighter (a roster name with Stage Dive moves); under an auto fill it is locked.
    SetPlace { place: usize, name: String },
    /// A place's lock: kept when an auto fill fills the others.
    Lock { place: usize, locked: bool },
    /// Who fills the extra places: by hand, or an auto option (asked of the engine).
    SetFill(Fill),
    /// Stage: back to Auto, the size for the head count.
    StageAuto,
    /// Stage's − (-1) and + (+1): 5 by 5 to 8 by 8.
    StageStep(i8),
    /// Start: a preset or the dice (the dice again is a new roll).
    SetStart(StartChoice),
    /// The stage map's drag: fighter `fighter` (in line-up order) to square `to`.
    Move { fighter: usize, to: [u8; 2] },
}

/// The stage sizes Stage's − and + go between (`bf_core::fightfile::DIVE_STAGE`).
const STAGE: (u8, u8) = bf_core::fightfile::DIVE_STAGE;

impl AppState {
    /// One of the sheet's actions. Only a Stage Dive has the sheet, and only Open works while it is closed.
    pub(super) fn match_action(&mut self, action: MatchAction, fx: &mut Vec<Effect>) {
        if self.vm.draft.game != Game::StageDive {
            return;
        }
        if action == MatchAction::Open {
            self.open_sheet();
            return;
        }
        let Some(mut sheet) = self.vm.desk.sheet.take() else {
            return;
        };
        let roll = self.next_roll();
        let mut d = self.vm.draft.dive.clone();
        let mut ask_fill = false;
        match action {
            MatchAction::Open => {}
            // the sheet stays closed; `settle` (at the end of `dispatch`) kicks Balance and Find fights
            MatchAction::Done => return,
            MatchAction::SetKind(kind) => {
                if kind != d.kind {
                    d.kind = kind;
                    reshaped(&mut d, roll);
                    sheet.picking = None;
                    ask_fill = true;
                }
            }
            MatchAction::SetCount { side, count } => {
                if side < 2 {
                    let (lo, hi) = (SQUAD.0 as u8, SQUAD.1 as u8);
                    let mut counts = d.counts;
                    counts[side] = count.clamp(lo, hi);
                    let set = counts[side];
                    counts[1 - side] = counts[1 - side].clamp(set.saturating_sub(1).max(lo), (set + 1).min(hi));
                    if counts != d.counts {
                        d.counts = counts;
                        reshaped(&mut d, roll);
                        sheet.picking = None;
                    }
                }
            }
            MatchAction::SetPlayers(n) => {
                let n = n.clamp(FREE_FOR_ALL.0 as u8, FREE_FOR_ALL.1 as u8);
                if n != d.players {
                    d.players = n;
                    reshaped(&mut d, roll);
                    sheet.picking = None;
                    ask_fill = true;
                }
            }
            MatchAction::Pick(place) => sheet.picking = place.filter(|&p| p < d.place_count()),
            MatchAction::SetPlace { place, name } => {
                if place < d.place_count() && self.offered(&name) {
                    if d.places.len() < d.place_count() {
                        d.places.resize(d.place_count(), Place::default());
                    }
                    let locked = d.places[place].locked || d.fill != Fill::Hand;
                    d.places[place] = Place {
                        name: Some(name),
                        locked,
                    };
                    sheet.picking = None;
                }
            }
            MatchAction::Lock { place, locked } => {
                if place < d.place_count() {
                    if d.places.len() < d.place_count() {
                        d.places.resize(d.place_count(), Place::default());
                    }
                    d.places[place].locked = locked;
                }
            }
            MatchAction::SetFill(fill) => {
                d.fill = fill;
                ask_fill = true;
            }
            MatchAction::StageAuto => {
                if d.stage.is_some() {
                    d.stage = None;
                    reshaped(&mut d, roll);
                }
            }
            MatchAction::StageStep(step) => {
                let side = (i16::from(d.stage_side()) + i16::from(step)).clamp(i16::from(STAGE.0), i16::from(STAGE.1));
                let side = Some(side as u8);
                if side != d.stage {
                    let was = d.stage_side();
                    d.stage = side;
                    if d.stage_side() != was {
                        reshaped(&mut d, roll);
                    }
                }
            }
            MatchAction::SetStart(choice) => d.start_from(choice, roll),
            MatchAction::Move { fighter, to } => {
                d.move_fighter(fighter, to);
            }
        }
        self.vm.desk.sheet = Some(sheet);
        self.vm.draft.dive = d;
        if ask_fill {
            // asked again below (or, by hand, not at all): an outstanding ask is not asked again by `kick`
            self.fill_asked = None;
        }
        self.settle(fx);
        let d = &self.vm.draft.dive;
        if ask_fill && d.fill != Fill::Hand && d.place_count() > 0 {
            self.ask_fill(fx);
        }
    }

    /// The sheet opens, its fairness line to be tested again; the pair the app opened with stops waiting, as the
    /// owner is working on its fight.
    fn open_sheet(&mut self) {
        if self.vm.desk.sheet.is_none() {
            self.vm.desk.sheet = Some(MatchSheet::default());
            self.match_tested = None;
        }
        self.vm.waiting = false;
    }

    /// Whether a place may take `name`: a fighter of the roster that is in the app and has Stage Dive moves.
    pub(crate) fn offered(&self, name: &str) -> bool {
        (self.vm.roster.as_ref())
            .is_some_and(|r| (r.fighters.iter()).any(|f| f.name == name && f.available && f.has_moves(Game::StageDive)))
    }

    /// The next roll of the dice's seed: the music seed and how many times the dice were rolled.
    pub(super) fn next_roll(&mut self) -> u64 {
        self.dice_rolls += 1;
        self.vm.draft.music_seed ^ self.dice_rolls.wrapping_mul(0x9e37_79b9_7f4a_7c15)
    }

    /// Asks the engine to fill the places by the draft's auto fill, for this generation. Nobody is looked for beside a
    /// corner whose fighter has no Stage Dive moves: the sheet says so, and the ask stands until the corner has another
    /// (`ask_fill_again`).
    fn ask_fill(&mut self, fx: &mut Vec<Effect>) {
        if self.fed.is_none() {
            return;
        }
        let problem = self.vm.no_moves(&self.vm.draft.fighters, Game::StageDive);
        let waits = problem.is_some();
        if let Some(sheet) = self.vm.desk.sheet.as_mut() {
            sheet.fill_problem = problem;
        }
        self.fill_asked = Some((self.generation, self.vm.draft.dive.fill));
        if waits {
            return;
        }
        fx.push(Effect::Send(Command::FillPlaces {
            r#gen: self.generation,
            draft: self.vm.draft.clone(),
        }));
    }

    /// An auto fill asked for an earlier generation and not yet answered (its answer will be dropped as stale) is
    /// asked again for this one, so a change made while it runs does not lose it; once the draft has no auto fill
    /// (by hand, or not a Stage Dive) it is forgotten. Called from `kick`.
    pub(super) fn ask_fill_again(&mut self, fx: &mut Vec<Effect>) {
        let Some((asked, _)) = self.fill_asked else {
            return;
        };
        if asked == self.generation {
            return;
        }
        let d = &self.vm.draft.dive;
        if self.vm.draft.game == Game::StageDive && d.fill != Fill::Hand && d.place_count() > 0 {
            self.ask_fill(fx);
        } else {
            self.fill_asked = None;
        }
    }

    /// While the sheet is open, `kick`'s only work: the fairness line's test fights of the match as set, once per
    /// generation, once its fighters are described with no problem.
    pub(super) fn test_match(&mut self, fx: &mut Vec<Effect>) {
        if !self.can_ask() || !self.fighters_known || self.match_tested == Some(self.generation) {
            return;
        }
        self.match_tested = Some(self.generation);
        if let Some(sheet) = self.vm.desk.sheet.as_mut() {
            sheet.tested = None;
        }
        fx.push(Effect::Send(Command::TestMatch {
            r#gen: self.generation,
            draft: self.vm.draft.clone(),
        }));
    }

    /// The engine's places for auto fill `fill` of generation `generation`: the unlocked places the kind uses take
    /// them (a name the app does not offer is left out); words when it could not fill them. Only the answer to the
    /// outstanding ask, of the current generation and of the fill asked last (switching between the two auto fills
    /// keeps the generation), while the draft still has an auto fill (not after By hand).
    pub(super) fn on_places_filled(
        &mut self,
        generation: crate::model::Gen,
        fill: Fill,
        places: Result<Vec<String>, String>,
    ) {
        let current = generation == self.generation && self.fill_asked == Some((generation, fill));
        if !current || self.vm.draft.game != Game::StageDive || self.vm.draft.dive.fill == Fill::Hand {
            return;
        }
        self.fill_asked = None;
        match places {
            Ok(names) => {
                let mut d = self.vm.draft.dive.clone();
                let count = d.place_count();
                if d.places.len() < count {
                    d.places.resize(count, Place::default());
                }
                for (i, name) in names.into_iter().enumerate().take(count) {
                    if !d.places[i].locked && self.offered(&name) {
                        d.places[i].name = Some(name);
                    }
                }
                self.vm.draft.dive = d;
            }
            Err(words) => {
                if let Some(sheet) = self.vm.desk.sheet.as_mut() {
                    sheet.fill_problem = Some(words);
                }
            }
        }
    }

    /// The fairness line's test fights of generation `generation`, while the sheet is open.
    pub(super) fn on_match_tested(&mut self, generation: crate::model::Gen, shares: Result<Vec<f64>, String>) {
        if generation != self.generation {
            return;
        }
        if let Some(sheet) = self.vm.desk.sheet.as_mut() {
            sheet.tested = Some(shares);
        }
    }
}

/// The kind, a head count or the stage changed: the fighters start again from the start chosen (the kind's own when
/// it has not that one, ruling 9), the dice rolled again from `roll`, squares moved by hand back at their start.
pub(super) fn reshaped(d: &mut DiveDraft, roll: u64) {
    let choice = d.choice().unwrap_or(StartChoice::of_kind(d.kind)[0]);
    d.start_from(choice, roll);
}
