//! A recipe row's full controls in the right panel (Task 10), with "Back to fights".

use egui::Ui;

use crate::model::desk::RecipeRow;
use crate::state::{Action, ViewModel};

/// The right panel while `row`'s full controls are open (`RightPanel::More(row)`). Task 10 draws them.
pub fn show(_ui: &mut Ui, _vm: &ViewModel, _row: RecipeRow, _out: &mut Vec<Action>) {}
