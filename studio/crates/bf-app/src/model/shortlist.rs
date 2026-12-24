//! The seed shortlist and the filters it is shown through.

use bf_core::fightfile::Game;

use super::story::StoryView;

/// How a fight must end to pass the filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Finish {
    Any,
    Close,
    Comeback,
    /// Bar Fight only: the winners kept much of their HP.
    Stomp,
}

/// The shortlist's filters. The engine applies them; the interface only stores and shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterSpec {
    /// Only fights won by this fighter (0 or 1).
    pub winner: Option<usize>,
    /// Boxing's K.O. must land between these seconds ([`FilterSpec::ko_window`]).
    pub ko: (f64, f64),
    pub min_lead_changes: u32,
    pub finish: Finish,
    /// Only fights where this ability is used: the roster's own name ("FLUTTER TONGUE"), `AbilityLine::key`.
    pub ability: Option<String>,
    /// Also show fights that do not fit the beat sheet.
    pub show_outside: bool,
}

/// The seconds the K.O. of a fight of `game` lands between to fit its story, both included: the game's own.
pub fn ko_window(game: Game) -> (f64, f64) {
    match game {
        Game::Boxing | Game::StageDive => bf_core::turns::KO_WINDOW,
        Game::BarFight => bf_barfight::time::KO_WINDOW,
    }
}

impl Default for FilterSpec {
    /// Boxing's beat sheet's own wishes: a K.O. in its window ([`ko_window`]) and at least two lead changes.
    fn default() -> Self {
        FilterSpec {
            winner: None,
            ko: ko_window(Game::Boxing),
            min_lead_changes: 2,
            finish: Finish::Any,
            ability: None,
            show_outside: false,
        }
    }
}

impl FilterSpec {
    /// The seconds the K.O. of a fight of `game` must land between, both included: Boxing's as they are set. A Bar Fight's
    /// can only land on the turns of its own window, so that is it, whatever is set for Boxing.
    pub fn ko_window(&self, game: Game) -> (f64, f64) {
        match game {
            Game::Boxing | Game::StageDive => self.ko,
            Game::BarFight => ko_window(game),
        }
    }

    /// The lead changes a Bar Fight must have to fit while these filters are on: Bar Fight's beat sheet's own two,
    /// or one when the filters ask for fewer (the desk's "Also accept 1 lead change"); a Bar Fight with none never
    /// fits. So in a Bar Fight these filters choose the fights as well as show them: another number here is another
    /// search. Boxing's beat sheet is its own, whatever the filters say.
    pub fn bar_lead_changes(&self) -> u32 {
        self.min_lead_changes
            .clamp(1, bf_story::BarSheet::new().min_lead_changes)
    }
}

/// Where the background search is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SearchState {
    Idle,
    Searching,
    Stopped,
    Full,
}

/// The shortlist as the engine last reported it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shortlist {
    /// Already filtered and ranked, best first.
    pub rows: Vec<StoryView>,
    /// How many fights found so far fit the beat sheet.
    pub fits_total: u32,
    /// How many seeds have been fought.
    pub checked: u64,
    pub state: SearchState,
    /// Threads the search runs on.
    pub workers: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_default_to_the_beat_sheet() {
        assert_eq!(
            FilterSpec::default(),
            FilterSpec {
                winner: None,
                ko: (49.0, 53.0),
                min_lead_changes: 2,
                finish: Finish::Any,
                ability: None,
                show_outside: false,
            }
        );
    }

    #[test]
    fn each_game_has_its_ko_window() {
        let spec = FilterSpec {
            ko: (50.0, 51.0),
            ..FilterSpec::default()
        };
        assert_eq!(spec.ko_window(Game::Boxing), (50.0, 51.0));
        assert_eq!(spec.ko_window(Game::BarFight), bf_barfight::time::KO_WINDOW);
        // the window the screens name is the one the fights are judged by
        let [a, b, ..] = bf_content::roster() else {
            panic!("a roster");
        };
        let sheets = [
            (Game::Boxing, bf_story::BeatSheet::series([a, b]).t_ko),
            (Game::BarFight, bf_story::BarSheet::new().t_ko),
        ];
        for (game, t_ko) in sheets {
            assert_eq!(ko_window(game), t_ko, "{game:?}");
        }
    }

    #[test]
    fn a_bar_fight_fits_with_two_lead_changes_or_one() {
        let with = |min_lead_changes| FilterSpec {
            min_lead_changes,
            ..FilterSpec::default()
        };
        let rules: Vec<u32> = (0..5).map(|n| with(n).bar_lead_changes()).collect();
        assert_eq!(rules, [1, 1, 2, 2, 2]);
    }
}
