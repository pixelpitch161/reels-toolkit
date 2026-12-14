//! What the desk shows open (UR1): the recipe's open row, the drawer, the right panel, Theatre, and the fight
//! cards' stars and tag filter.

use std::collections::BTreeSet;

use crate::model::story::StoryTag;

/// The recipe's six sections, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecipeRow {
    Request,
    Fighters,
    Show,
    Balance,
    Music,
    Caption,
}

impl RecipeRow {
    /// Every row, in the recipe's order.
    pub const ALL: [RecipeRow; 6] = [
        RecipeRow::Request,
        RecipeRow::Fighters,
        RecipeRow::Show,
        RecipeRow::Balance,
        RecipeRow::Music,
        RecipeRow::Caption,
    ];

    /// The row's name, as the recipe shows it.
    pub fn name(self) -> &'static str {
        match self {
            RecipeRow::Request => "Request",
            RecipeRow::Fighters => "Fighters",
            RecipeRow::Show => "Show",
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
