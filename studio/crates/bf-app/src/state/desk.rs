//! The desk's own actions (UR1): which recipe row is open (one at a time, and only a row the draft's game shows), the
//! drawers (a drawer's key toggles it), the right panel (the fight cards or a row's More), Theatre, the stars and the
//! tag filter. None of them starts fight work; opening To post looks for the videos on disk. A drawer opened from
//! Episodes or Settings opens on the desk. `Escape` closes the drawer, else leaves Theatre, else closes More (with
//! Stage Dive's setup sheet open, it is the sheet's Done). The Match row opens the setup sheet (`match_sheet.rs`); a
//! drawer closes it as Done.
//! Stars and the tag filter are forgotten when the fighters change (`begin_generation`), and a row the new game does
//! not show is closed when the game changes.

use super::match_sheet::MatchAction;
use super::{Action, AppState, Effect};
use crate::model::View;
use crate::model::desk::{Drawer, RecipeRow, RightPanel};

impl AppState {
    /// One of the desk's own actions; any other action is left alone.
    pub(super) fn desk_action(&mut self, action: Action, fx: &mut Vec<Effect>) {
        // A drawer belongs to the desk: opened from Episodes or Settings, the desk shows first, with the drawer open
        // (not toggled shut, if it was left open there).
        let elsewhere = self.vm.view != View::Desk;
        if elsewhere && matches!(action, Action::OpenDrawer(_)) {
            self.go(View::Desk, fx);
        }
        if action == Action::OpenRow(Some(RecipeRow::Match)) {
            // the Match row opens the setup sheet over the desk, not under its line
            self.match_action(MatchAction::Open, fx);
            return;
        }
        if matches!(action, Action::OpenDrawer(_)) && self.vm.desk.sheet.is_some() {
            // a drawer is the desk's: the setup sheet over it closes as Done, and the drawer opens
            self.match_action(MatchAction::Done, fx);
        }
        if action == Action::Escape && self.vm.desk.sheet.is_some() {
            self.match_action(MatchAction::Back, fx);
            return;
        }
        let game = self.vm.draft.game;
        let desk = &mut self.vm.desk;
        match action {
            Action::OpenRow(row) => desk.open = row.filter(|row| RecipeRow::rows(game).contains(row)),
            Action::OpenDrawer(drawer) => {
                desk.drawer = if elsewhere {
                    Some(drawer)
                } else {
                    toggled(desk.drawer, drawer)
                };
                // To post lists the videos on disk: they are looked for each time it opens, as the Library did.
                if desk.drawer == Some(Drawer::ToPost) {
                    self.scan_library(fx);
                }
            }
            Action::CloseDrawer => desk.drawer = None,
            Action::More(row) => desk.right = RightPanel::More(row),
            Action::BackToFights => desk.right = RightPanel::Cards,
            Action::Theatre(on) => desk.theatre = on,
            Action::Star(seed) => star(&mut desk.stars, seed),
            Action::StarSelected => {
                if let Some(seed) = self.vm.draft.seed {
                    star(&mut self.vm.desk.stars, seed);
                }
            }
            Action::TagFilter(tag) => desk.tag = tag,
            Action::StarredOnly(on) => desk.starred_only = on,
            Action::Escape => {
                if desk.drawer.is_some() {
                    desk.drawer = None;
                } else if desk.theatre {
                    desk.theatre = false;
                } else if matches!(desk.right, RightPanel::More(_)) {
                    desk.right = RightPanel::Cards;
                }
            }
            _ => {}
        }
    }

    /// The fighters changed: the stars and the tag filter were the other pair's.
    pub(super) fn forget_stars(&mut self) {
        let desk = &mut self.vm.desk;
        desk.stars.clear();
        desk.tag = None;
        desk.starred_only = false;
    }

    /// A new match-up: the recipe's open row is closed when the draft's game does not show it (boxing's Show, a Bar
    /// Fight's Page); the rows both games show stay open. The setup sheet closes with Stage Dive's Match row.
    pub(super) fn close_hidden_row(&mut self) {
        let rows = RecipeRow::rows(self.vm.draft.game);
        let desk = &mut self.vm.desk;
        desk.open = desk.open.filter(|row| rows.contains(row));
        if !rows.contains(&RecipeRow::Match) {
            desk.sheet = None;
        }
    }
}

/// The drawer after `pressed`'s key: closed when it was the one open, else `pressed`.
fn toggled(open: Option<Drawer>, pressed: Drawer) -> Option<Drawer> {
    if open == Some(pressed) { None } else { Some(pressed) }
}

/// Stars `seed`, or takes its star off.
fn star(stars: &mut std::collections::BTreeSet<u64>, seed: u64) {
    if !stars.remove(&seed) {
        stars.insert(seed);
    }
}
