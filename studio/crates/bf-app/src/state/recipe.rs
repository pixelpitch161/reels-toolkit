//! The recipe's own state (Task 9): this video's show choices, the corner the Fighters section is changing and its
//! find field, how the pair stands (its health), and a rematch's look (US21).
//!
//! None of these starts work: the show choices only draw the card again, and the find field and the corner only
//! change what the right panel shows.

use bf_core::fightfile::Game;

use super::{Action, AppState, Effect, ViewModel};
use crate::model::desk::RightPanel;
use crate::model::draft::{Draft, ShowChoices, venue_name};
use crate::model::health::{self, Health};
use crate::model::history::FightRecord;

impl ViewModel {
    /// This video's show choices: the draft's own, else Settings' (the defaults).
    pub fn show_choices(&self) -> ShowChoices {
        self.draft.show.unwrap_or_else(|| ShowChoices::of(&self.settings))
    }

    /// How the draft's pair stands: Can't make, and who is left out, when the draft's game has no moves for it (or for
    /// who is in a Stage Dive's places); Checking while it balances, the judgement of its balance numbers once it has
    /// them, else the health check's of the pair (in either order) in the draft's game for this version, else Not
    /// checked yet. A Stage Dive stands by its own Balance only (Task 21b): fair, or Can't make with why; Not checked
    /// yet before it.
    pub fn pair_health(&self) -> Health {
        if let Some(reason) = self.left_out(&self.draft.everyone_in(self.draft.game), self.draft.game) {
            return Health::CantMake { reason };
        }
        if self.balance.running.is_some() {
            return Health::Checking;
        }
        if self.draft.game == Game::StageDive {
            return match &self.balance.dive {
                Some(d) if d.fair => health::fair_dive(&d.shares),
                Some(d) => Health::CantMake {
                    reason: d.why.clone().unwrap_or_default(),
                },
                None => Health::Unchecked,
            };
        }
        let (book, game) = (&self.health.book, self.draft.game);
        if let Some(stats) = &self.balance.stats {
            return health::judge(stats, game);
        }
        let [a, b] = self.draft.fighters.clone();
        let flipped = [b.clone(), a.clone()];
        if let Some(row) = book.get_in(&self.draft.fighters, game, &self.health.version) {
            return match &row.failed {
                Some(reason) => Health::CantMake { reason: reason.clone() },
                None => health::judge(&row.stats, game),
            };
        }
        if let Some(row) = book.get_in(&flipped, game, &self.health.version) {
            // the check's left is this draft's right
            return match &row.failed {
                Some(reason) => Health::CantMake { reason: reason.clone() },
                None => match health::judge(&row.stats, game) {
                    Health::Fair { left_share } => Health::Fair {
                        left_share: 1.0 - left_share,
                    },
                    Health::Uneven { side, share } => Health::Uneven { side: 1 - side, share },
                    other => other,
                },
            };
        }
        Health::Unchecked
    }

    /// The pair's newest fight in the draft's game ticked as uploaded (either sides), if any: a rematch's last time.
    pub fn last_uploaded(&self) -> Option<&FightRecord> {
        let pair = &self.draft.fighters;
        last_uploaded_of(&self.history, pair, self.draft.game)
    }

    /// "Last time: Flute won, in Colosseum" while the pair has an uploaded fight in the draft's game; the arena is
    /// left out for a fight made before the desk kept it and for a Bar Fight, and "nobody won" stands for a fight with
    /// no K.O.
    pub fn last_time(&self) -> Option<String> {
        let row = self.last_uploaded()?;
        let winner = match &row.winner {
            Some(name) => {
                let shown = self
                    .roster
                    .as_ref()
                    .and_then(|r| r.fighters.iter().find(|f| &f.name == name))
                    .map_or_else(|| crate::wording::display_name(name), |f| f.display.clone());
                format!("{shown} won")
            }
            None => "nobody won".to_string(),
        };
        Some(match &row.video {
            Some(video) if row.game() == Game::Boxing => {
                format!("Last time: {winner}, in {}", venue_name(&video.venue))
            }
            _ => format!("Last time: {winner}"),
        })
    }
}

/// The newest uploaded fight of `pair` (either sides) in `game` in `history`: a rematch is the same pair in the same
/// game.
fn last_uploaded_of<'a>(
    history: &'a crate::model::history::History,
    pair: &[String; 2],
    game: Game,
) -> Option<&'a FightRecord> {
    history
        .fights
        .iter()
        .filter(|row| {
            row.uploaded
                && row.game() == game
                && (row.fighters == *pair || (row.fighters[0] == pair[1] && row.fighters[1] == pair[0]))
        })
        .max_by(|a, b| a.made.cmp(&b.made).then(a.id.cmp(&b.id)))
}

impl AppState {
    /// One of the recipe's own actions; any other action is left alone.
    pub(super) fn recipe_action(&mut self, action: Action, fx: &mut Vec<Effect>) {
        match action {
            Action::SetShow(choices) => {
                let choices = ShowChoices {
                    number_size: crate::model::fit_number_size(choices.number_size),
                    ..choices
                };
                if choices != self.vm.show_choices() || self.vm.draft.show.is_none() {
                    let before = self.vm.show_choices();
                    self.vm.draft.show = Some(choices);
                    // the card shows REMATCH, the opening and the numbers: drawn again, nothing balanced or searched
                    if before != choices {
                        self.redraw_card(fx);
                    }
                }
            }
            Action::SetFind(text) => self.vm.desk.find = text,
            Action::ChangeCorner(side) => {
                self.vm.desk.find.clear();
                self.vm.desk.right = match side {
                    Some(side) if side < 2 => RightPanel::Roster { side },
                    _ => RightPanel::Cards,
                };
            }
            _ => {}
        }
    }

    /// A new pair's draft `d` takes a new video's show choices (Settings'), and, when the pair has a fight ticked
    /// as uploaded, that fight's arena, mood and theme with REMATCH on (US21).
    pub(super) fn rematch_look(&self, d: &mut Draft) {
        d.show = None;
        let Some(row) = last_uploaded_of(&self.vm.history, &d.fighters, d.game) else {
            return;
        };
        if let Some(video) = &row.video
            && bf_core::fightfile::VENUES.contains(&video.venue.as_str())
        {
            d.venue = video.venue.clone();
            if let Some(mood) = video
                .mood
                .as_ref()
                .filter(|m| bf_core::fightfile::VENUE_MOODS.contains(&m.as_str()))
            {
                d.venue_mood = mood.clone();
            }
        }
        let theme = row
            .details
            .as_ref()
            .and_then(|details| self.vm.roster.as_ref()?.themes.iter().find(|t| t.name == details.theme));
        if let Some(theme) = theme
            && theme.name != d.theme
        {
            d.theme = theme.name.clone();
            d.bars = d.bars.max(theme.bars.0).min(theme.bars.1);
            d.chord_loop = 0;
        }
        d.show = Some(ShowChoices {
            rematch_text: true,
            ..ShowChoices::of(&self.vm.settings)
        });
    }
}
