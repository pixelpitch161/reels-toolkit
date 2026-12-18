//! What the desk shows open (UR1): the recipe's open row, the drawer, the right panel, Theatre, and the fight
//! cards' stars and tag filter.

use std::collections::BTreeSet;

use bf_core::fightfile::Game;

use crate::model::story::StoryTag;

/// The recipe's sections. Each game shows seven of them, top to bottom ([`RecipeRow::rows`]): the Mode row first,
/// then, in a Bar Fight, the Page row in place of Show, and in a Stage Dive the Match row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecipeRow {
    /// The game: Boxing, Bar Fight or Stage Dive.
    Mode,
    Request,
    Fighters,
    /// The arena and this video's show choices (boxing).
    Show,
    /// The page a Bar Fight is fought on: its cover and mix.
    Page,
    /// A Stage Dive's match, summed up; a click opens the setup sheet over the desk ([`MatchSheet`]).
    Match,
    Balance,
    Music,
    Caption,
}

impl RecipeRow {
    /// The rows the recipe shows for `game`, in its order (design 8.1): the Mode row first; a Bar Fight's Page row
    /// in place of boxing's Show, and a Stage Dive's Match row there (Stage Dive has one look).
    pub fn rows(game: Game) -> &'static [RecipeRow] {
        use RecipeRow::{Balance, Caption, Fighters, Match, Mode, Music, Page, Request, Show};
        match game {
            Game::Boxing => &[Mode, Request, Fighters, Show, Balance, Music, Caption],
            Game::BarFight => &[Mode, Request, Fighters, Page, Balance, Music, Caption],
            Game::StageDive => &[Mode, Request, Fighters, Match, Balance, Music, Caption],
        }
    }

    /// The row's name, as the recipe shows it.
    pub fn name(self) -> &'static str {
        match self {
            RecipeRow::Mode => "Mode",
            RecipeRow::Request => "Request",
            RecipeRow::Fighters => "Fighters",
            RecipeRow::Show => "Show",
            RecipeRow::Page => "Page",
            RecipeRow::Match => "Match",
            RecipeRow::Balance => "Balance",
            RecipeRow::Music => "Music",
            RecipeRow::Caption => "Caption",
        }
    }
}

/// The drawers that open over the right panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drawer {
    Requests,
    ToPost,
    Queue,
}

/// What the right panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RightPanel {
    /// The fight cards.
    #[default]
    Cards,
    /// The roster, to put a fighter in corner `side` (the Fighters row's find field).
    Roster { side: usize },
    /// A recipe row's full controls.
    More(RecipeRow),
}

/// What the desk shows open, in `ViewModel.desk`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeskView {
    /// The recipe row that is open; one at a time.
    pub open: Option<RecipeRow>,
    pub drawer: Option<Drawer>,
    pub right: RightPanel,
    /// The stage takes the window between the toolbar and the timeline.
    pub theatre: bool,
    /// The starred fights' seeds; forgotten when the fighters change.
    pub stars: BTreeSet<u64>,
    /// The fight cards show only this story tag's fights; forgotten when the fighters change.
    pub tag: Option<StoryTag>,
    /// The fight cards show only the starred fights; forgotten when the fighters change.
    pub starred_only: bool,
    /// The Fighters row's find field.
    pub find: String,
    /// A Stage Dive's setup sheet, while it is open over the desk.
    pub sheet: Option<MatchSheet>,
}

/// A Stage Dive's setup sheet (design 8.2), open over the desk: what it shows beyond the draft's match.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MatchSheet {
    /// The extra place whose fighter the picker is choosing, if it is open.
    pub picking: Option<usize>,
    /// The fairness line's test fights of the match as set: each side's share of the wins in side order (a Free For
    /// All's fighter by fighter), or why they could not be fought, in words; `None` while they are asked for.
    pub tested: Option<Result<Vec<f64>, String>>,
    /// Why the auto fill could not fill the places, in words; gone at the next ask.
    pub fill_problem: Option<String>,
}
