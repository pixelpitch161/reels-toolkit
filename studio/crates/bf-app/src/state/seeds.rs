//! The search, its filters, the chosen seed and its take.

use bf_core::fightfile::Game;

use super::{AppState, Effect, TakeView};
use crate::model::desk::RecipeRow;
use crate::model::shortlist::{FilterSpec, SearchState};
use crate::seam::Command;
use crate::widgets::ribbon::RibbonScale;

/// The K.O. filter's bounds, in seconds.
const KO: (f64, f64) = (30.0, 58.0);

impl AppState {
    /// Starts (or goes on with) the search for the current generation.
    pub(super) fn start_search(&mut self, fx: &mut Vec<Effect>) {
        if !self.can_ask() {
            return;
        }
        self.vm.shortlist.state = SearchState::Searching;
        self.vm.shortlist.workers = self.vm.settings.workers;
        fx.push(Effect::Send(Command::StartSearch {
            r#gen: self.generation,
            draft: self.vm.draft.clone(),
            filters: self.vm.filters.clone(),
        }));
    }

    /// The pair's ribbon scale, from the first shortlist that holds 20 fits (US6); kept from then on.
    pub(super) fn fix_ribbon(&mut self) {
        if self.ribbon_fixed {
            return;
        }
        let fits: Vec<_> = self.vm.shortlist.rows.iter().filter(|r| r.fits).cloned().collect();
        if let Some(scale) = RibbonScale::from_fits(&fits) {
            self.vm.ribbon = scale;
            self.ribbon_fixed = true;
        }
    }

    /// "Keep searching": only when no search is running (one already asked for, or a full shortlist, stays). "Find
    /// fights" for the pair the app opened with: its work starts as a picked pair's does, its numbers first (`kick`).
    pub(super) fn search_on(&mut self, fx: &mut Vec<Effect>) {
        if std::mem::take(&mut self.vm.waiting) {
            return;
        }
        if matches!(self.vm.shortlist.state, SearchState::Stopped | SearchState::Idle) {
            self.start_search(fx);
        }
    }

    pub(super) fn stop_search(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.shortlist.state == SearchState::Searching {
            self.vm.shortlist.state = SearchState::Stopped;
            fx.push(Effect::Send(Command::StopSearch));
        }
    }

    /// Stores the filters, the K.O. bounds kept inside 30 to 58 s and in order, and has the engine apply them. In a
    /// Bar Fight, filters that change the lead changes its fits need (`FilterSpec::bar_lead_changes`, "Also accept 1
    /// lead change") have the engine search again, so a search that had ended is searching again.
    pub(super) fn set_filters(&mut self, mut filters: FilterSpec, fx: &mut Vec<Effect>) {
        let old = self.vm.filters.ko;
        let keep = |v: f64, was: f64| if v.is_finite() { v.clamp(KO.0, KO.1) } else { was };
        let (a, b) = (keep(filters.ko.0, old.0), keep(filters.ko.1, old.1));
        filters.ko = (a.min(b), a.max(b));
        let again = self.vm.draft.game == Game::BarFight
            && filters.bar_lead_changes() != self.vm.filters.bar_lead_changes()
            && matches!(self.vm.shortlist.state, SearchState::Stopped | SearchState::Full);
        self.vm.filters = filters;
        if self.fed.is_some() {
            fx.push(Effect::Send(Command::SetFilters {
                r#gen: self.generation,
                filters: self.vm.filters.clone(),
            }));
            if again {
                self.vm.shortlist.state = SearchState::Searching;
            }
        }
    }

    pub(super) fn select_seed(&mut self, seed: u64, fx: &mut Vec<Effect>) {
        if !self.can_ask() {
            return;
        }
        self.vm.draft.seed = Some(seed);
        // a fight of the new page is picked: it stays (`kept.rs`)
        self.vm.desk.page_before = None;
        self.ask_take(fx);
    }

    /// Asks for the take of the draft's seed as it stands; answers for any earlier take are late from now on.
    pub(crate) fn ask_take(&mut self, fx: &mut Vec<Effect>) {
        if !self.can_ask() || self.vm.draft.seed.is_none() {
            return;
        }
        self.last_take += 1;
        self.wanted = Some(self.last_take);
        self.vm.take = TakeView {
            loading: true,
            ..TakeView::default()
        };
        self.retake = false;
        let (rematch, intro) = self.card_facts();
        fx.push(Effect::Send(Command::LoadTake {
            take: self.last_take,
            draft: self.vm.draft.clone(),
            rematch,
            intro,
            number_size: crate::model::number_scale(self.vm.show_choices().number_size),
        }));
    }

    /// Goes on to Music with the chosen seed (the recipe's Music row opens), only when its fight has a winner.
    pub(super) fn use_seed(&mut self) {
        if self.vm.take.story.as_ref().is_some_and(|s| s.winner.is_some()) {
            self.vm.desk.open = Some(RecipeRow::Music);
        }
    }
}
