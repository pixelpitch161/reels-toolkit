//! The Queue drawer (Task 14): the render queue as today, in a drawer. The queue's list and its controls (pause and
//! resume, a job's cancel, remove, requeue and open folder, a waiting job's drag) are the Render screen's own, on
//! the left; the check list of the selected job, else the one rendering, is on the right, its lines wrapping
//! instead of ending in "…" (US1).

use egui::{Rect, Ui, UiBuilder};

use crate::screens::render::{CHECKS_W, checks, queue};
use crate::state::{Action, ViewModel};
use crate::theme::LINE_SOFT;

/// The Queue drawer's contents, inside the drawer the desk frame draws.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let full = ui.max_rect();
    let split = (full.max.x - CHECKS_W).max(full.min.x);
    let left = Rect::from_x_y_ranges(full.min.x..=split, full.y_range());
    let right = Rect::from_x_y_ranges(split..=full.max.x, full.y_range());
    let mut column = ui.new_child(UiBuilder::new().id_salt("queue drawer list").max_rect(left));
    queue(&mut column, vm, left, out);
    ui.painter().rect_filled(
        Rect::from_x_y_ranges(split..=split + 1.0, full.y_range()),
        0.0,
        LINE_SOFT,
    );
    let mut column = ui.new_child(UiBuilder::new().id_salt("queue drawer checks").max_rect(right));
    checks(&mut column, vm, right, true);
}
