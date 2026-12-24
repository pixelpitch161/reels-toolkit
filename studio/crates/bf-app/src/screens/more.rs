//! A recipe row's full controls in the right panel (Task 10), with "Back to fights" at the top.
//!
//! Balance: today's Balance controls (the win split, the handicap fields, Auto-balance, the series handicap, the
//! numbers and the K.O. times). Fighters: today's Seeds filters (winner, K.O. window, lead changes, finish, ability,
//! fights outside the beat sheet). Music: today's fine tuning (theme, key, chord loop, arrangement, parts, each
//! fighter's tuning and pins). Caption: the output folder (its problem in words, with "Create folder" when it is
//! missing), the file names and the encoding. Each is today's piece, drawn in a page that scrolls when the panel is
//! shorter than it.

use egui::{Align, Label, Layout, Rect, RichText, ScrollArea, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::model::desk::RecipeRow;
use crate::model::library::FolderState;
use crate::screens::{balance, music, render, seeds, settings};
use crate::state::queue_run::folder_words;
use crate::state::{Action, ViewModel};
use crate::theme::{CONTROL_H, LINE_SOFT, MUTED, PANEL, TEXT, TEXT_STRONG, body, section, small};
use crate::widgets::buttons;

/// The button that makes a missing output folder (here and at the recipe's foot).
pub const CREATE_FOLDER: &str = "Create folder";
/// The top bar's height and the panel's padding.
const TOP_H: f32 = 40.0;
const PAD: f32 = 12.0;
/// The least height each page is drawn at; a shorter panel scrolls it.
const BALANCE_MIN_H: f32 = 600.0;
const FILTERS_MIN_H: f32 = 520.0;
/// The widest the filters and the music controls are drawn.
const FILTERS_W: f32 = 320.0;
const MUSIC_W: f32 = 420.0;

/// The panel's title for `row`'s full controls.
pub fn title(row: RecipeRow) -> &'static str {
    match row {
        RecipeRow::Balance => "Balance: every control",
        RecipeRow::Fighters => "Which fights: the filters",
        RecipeRow::Music => "Music: fine tuning",
        RecipeRow::Caption => "Where it saves",
        RecipeRow::Mode | RecipeRow::Request | RecipeRow::Show | RecipeRow::Page | RecipeRow::Match => {
            "Nothing more here"
        }
    }
}

/// The right panel while `row`'s full controls are open (`RightPanel::More(row)`).
pub fn show(ui: &mut Ui, vm: &ViewModel, row: RecipeRow, out: &mut Vec<Action>) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, PANEL);
    let top = Rect::from_min_size(full.min, vec2(full.width(), TOP_H));
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("more top")
            .max_rect(top.shrink2(vec2(PAD, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    c.spacing_mut().item_spacing.x = 10.0;
    if buttons::boxed(&mut c, "Back to fights").clicked() {
        out.push(Action::BackToFights);
    }
    c.add(Label::new(RichText::new(title(row)).font(section()).color(TEXT)).selectable(false));
    ui.painter()
        .hline(full.x_range(), top.max.y - 0.5, Stroke::new(1.0, LINE_SOFT));
    let body_rect = Rect::from_min_max(pos2(full.min.x, top.max.y), full.max);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt(("more body", row.name()))
            .max_rect(body_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    c.set_clip_rect(body_rect.intersect(ui.clip_rect()));
    match row {
        RecipeRow::Balance => page(&mut c, "more balance", f32::INFINITY, BALANCE_MIN_H, |ui| {
            balance::controls(ui, vm, out)
        }),
        RecipeRow::Fighters => page(&mut c, "more filters", FILTERS_W, FILTERS_MIN_H, |ui| {
            seeds::filters_column(ui, vm, out)
        }),
        RecipeRow::Music => {
            let w = MUSIC_W.min(body_rect.width());
            let rect = Rect::from_min_size(body_rect.min, vec2(w, body_rect.height()));
            let mut m = c.new_child(UiBuilder::new().id_salt("more music").max_rect(rect));
            music::controls_column(&mut m, vm, out);
        }
        RecipeRow::Caption => caption(&mut c, vm, out),
        RecipeRow::Mode | RecipeRow::Request | RecipeRow::Show | RecipeRow::Page | RecipeRow::Match => {
            let mut inner = c.new_child(UiBuilder::new().max_rect(body_rect.shrink(PAD)));
            inner.add(
                Label::new(
                    RichText::new("Everything for this section is in the recipe.")
                        .font(body())
                        .color(MUTED),
                )
                .selectable(false),
            );
        }
    }
}

/// `add` drawn in a rect at most `max_w` wide and at least `min_h` tall, scrolled when the panel is shorter.
fn page(ui: &mut Ui, salt: &str, max_w: f32, min_h: f32, add: impl FnOnce(&mut Ui)) {
    let h = min_h.max(ui.max_rect().height());
    let area = ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]);
    buttons::scrolled(ui, area, |ui| {
        // (what the scroll bar leaves, when there is one)
        let room = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(room, h), egui::Sense::hover());
        let rect = Rect::from_min_size(rect.min, vec2(max_w.min(room), h));
        let mut c = ui.new_child(UiBuilder::new().id_salt((salt, "page")).max_rect(rect));
        add(&mut c);
    });
}

/// The output folder (with "Change folder"; when it cannot be used, why, and "Create folder" when it is missing), the
/// files a video saves, and the encoding.
fn caption(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let inner = ui.max_rect().shrink(PAD);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("more caption")
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    c.spacing_mut().item_spacing = vec2(8.0, 8.0);
    c.allocate_ui_with_layout(
        vec2(inner.width(), CONTROL_H),
        Layout::left_to_right(Align::Center),
        |ui| render::saves_to(ui, vm, out),
    );
    // the folder's problem, as the Render screen said it beside "Add to queue": "Create folder" when it is missing
    if let Some(words) = folder_words(vm) {
        c.add(
            Label::new(RichText::new(words).font(body()).color(TEXT_STRONG))
                .selectable(false)
                .wrap(),
        );
        if vm.folder == FolderState::Missing && buttons::boxed(&mut c, CREATE_FOLDER).clicked() {
            out.push(Action::CreateFolder);
        }
    }
    for line in render::saved_files(vm) {
        c.add(
            Label::new(RichText::new(line).font(small()).color(MUTED))
                .selectable(false)
                .wrap(),
        );
    }
    c.add_space(8.0);
    c.add(Label::new(RichText::new("Video encoding").font(body()).color(MUTED)).selectable(false));
    settings::encoding(&mut c, vm, out);
}
