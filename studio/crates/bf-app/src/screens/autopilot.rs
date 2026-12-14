//! Autopilot (UR3): the plan, the run plan and the house rules, the run as it goes, and its summary. Drawn in Task
//! 8 of the autopilot plan; until then a line says what will be here.

use egui::{RichText, Ui};

use crate::state::{Action, ViewModel};
use crate::theme::{MUTED, body};

/// Draws the Autopilot view into the workspace.
pub fn show(ui: &mut Ui, _vm: &ViewModel, _out: &mut Vec<Action>) {
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.add_space(32.0);
        ui.label(
            RichText::new("The autopilot's plan shows here.")
                .font(body())
                .color(MUTED),
        );
    });
}
