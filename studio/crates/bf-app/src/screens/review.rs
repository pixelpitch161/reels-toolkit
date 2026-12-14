//! The review wall (UR3): three fights of one pair of the run side by side, picked with 1, 2 or 3. Drawn in Task 8
//! of the autopilot plan; until then a line says what will be here.

use egui::{RichText, TextureHandle, Ui};

use crate::state::{Action, ViewModel};
use crate::theme::{MUTED, body};

/// Draws the Review view into the workspace, with the wall's three players' pictures (`wall`) as the app has them.
pub fn show(ui: &mut Ui, _vm: &ViewModel, _wall: [Option<&TextureHandle>; 3], _out: &mut Vec<Action>) {
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.add_space(32.0);
        ui.label(RichText::new("Nothing waits for your pick.").font(body()).color(MUTED));
    });
}
