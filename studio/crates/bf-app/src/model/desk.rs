//! What the desk shows open (UR1): the recipe's open row, the drawer, the right panel, Theatre, and the fight
//! cards' stars and tag filter.

use std::collections::BTreeSet;

use bf_core::fightfile::Game;

use crate::model::story::StoryTag;

/// The recipe's sections. Each game shows seven of them, top to bottom ([`RecipeRow::rows`]): the Mode row first,
/// then, in a Bar Fight, the Page row in place of Show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecipeRow {
    /// The game: Boxing or Bar Fight.
    Mode,
    Request,
    Fighters,
    /// The arena and this video's show choices (boxing).
    Show,
    /// The page a Bar Fight is fought on: its cover and mix.
    Page,
    Balance,
    Music,
    Caption,
}

impl RecipeRow {
    /// The rows the recipe shows for `game`, in its order (design 8.1): the Mode row first; a Bar Fight's Page row
    /// in place of boxing's Show, and neither for a Stage Dive.
    pub fn rows(game: Game) -> &'static [RecipeRow] {
        use RecipeRow::{Balance, Caption, Fighters, Mode, Music, Page, Request, Show};
        match game {
            Game::Boxing => &[Mode, Request, Fighters, Show, Balance, Music, Caption],
            Game::BarFight => &[Mode, Request, Fighters, Page, Balance, Music, Caption],
            // neither boxing's Show nor Bar Fight's Page; its Match row comes in their place (plan Task 22)
            Game::StageDive => &[Mode, Request, Fighters, Balance, Music, Caption],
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
}
