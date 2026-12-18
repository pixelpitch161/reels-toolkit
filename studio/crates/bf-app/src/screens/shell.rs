//! What the frame shares between the views (interface reference, section 4): the update's window duties, the
//! toolbar's "Update" button and the notice strip. The desk frame (`screens::desk`) places them.

use egui::{Align, Label, Layout, Response, RichText, Ui, ViewportCommand};

use crate::state::upkeep::{CHECKING, CLOSING, NOT_INSTALLED};
use crate::state::{Action, ViewModel};
use crate::theme::{TEXT, body};
use crate::update::{UpdateState, UpdateView};
use crate::widgets::buttons;

/// How often the window repaints while a new version is being built, so its time goes on.
const BUILD_TICK: std::time::Duration = std::time::Duration::from_secs(1);

/// What the update needs of the window, done by whichever toolbar is drawn: a repaint each second while a new
/// version is being built, and closing the window once the upkeep says the app should close with nothing to say.
pub(crate) fn window_duties(ui: &Ui, vm: &ViewModel) {
    if matches!(vm.update.state, UpdateState::Building { .. }) {
        ui.ctx().request_repaint_after(BUILD_TICK);
    }
    if vm.update.close.as_ref().is_some_and(Vec::is_empty) {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
}

/// What hovering the disabled "Update" button says, when it is disabled: once the app is to close (after a removal,
/// say), while the app looks for a newer version, and in a copy that was not installed.
pub fn update_why(view: &UpdateView) -> Option<&'static str> {
    if view.close.is_some() {
        return Some(CLOSING);
    }
    match view.state {
        UpdateState::NotInstalled => Some(NOT_INSTALLED),
        UpdateState::Checking => Some(CHECKING),
        _ => None,
    }
}

/// The toolbar's "Update" by the update's view: drawn disabled exactly as before updates worked, with its hover
/// text, while the app looks, in a copy that was not installed and once the app is to close; the primary look when a
/// version is ready to be built or to restart into; a box button otherwise (up to date, building, failed). A click
/// goes to Settings, where the "Updates" row is.
pub(crate) fn update(ui: &mut Ui, view: &UpdateView) -> Response {
    if let Some(why) = update_why(view) {
        return buttons::disabled(ui, "Update", why);
    }
    match view.state {
        UpdateState::Available { .. } | UpdateState::Ready { .. } => buttons::primary(ui, "Update"),
        _ => buttons::boxed(ui, "Update"),
    }
}

/// The notice strip: the newest notice in body `TEXT` (cut short with an ellipsis when it does not fit, the whole
/// of it on hover), and a box button "Dismiss" that removes it. Nothing when there is no notice.
pub fn notice(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let Some(newest) = vm.notices.len().checked_sub(1) else {
        return;
    };
    ui.horizontal_centered(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if buttons::boxed(ui, "Dismiss").clicked() {
                out.push(Action::Dismiss(newest));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let text = RichText::new(&vm.notices[newest].text).font(body()).color(TEXT);
                ui.add(Label::new(text).selectable(false).truncate());
            });
        });
    });
}
