//! The recipe (Task 9): the six one-line sections, one open at a time.

use egui::Ui;

use crate::state::{Action, ViewModel};

/// The recipe column: the six rows of `RecipeRow`, one open at a time, and "Add to queue" at its foot. Task 9 draws
/// it; until then the desk shows the column empty.
pub fn show(_ui: &mut Ui, _vm: &ViewModel, _out: &mut Vec<Action>) {}

/// The right panel while Fighters' find field is in use (`RightPanel::Roster { side }`): the roster as the find field
/// filters it, for corner `side`. Task 9 draws it.
pub fn roster(_ui: &mut Ui, _vm: &ViewModel, _side: usize, _out: &mut Vec<Action>) {}
