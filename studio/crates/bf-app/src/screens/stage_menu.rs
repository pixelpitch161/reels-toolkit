//! The setup sheet's stage menu: a small picture, a name and a line for each ready stage, Surprise me and the way to the
//! stage builder beside them, then the user's own stages with Edit, Rename and Delete. A click on a stage puts the fight
//! on it. One that is too small for the fight is greyed out and says so. "Surprise me for every new fight" is the switch
//! at the top.

use egui::accesskit::Role;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Color32, Layout, Painter, Rect, Response, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};

use super::match_sheet::{GAP, THUMB, heading, likes, push, words};
use crate::model::desk::StageMenu;
use crate::model::draft::DiveDraft;
use crate::model::stages::{MENU, OwnStage, StageChoice};
use crate::state::match_sheet::{MatchAction, StageAction};
use crate::state::{Action, ViewModel};
use crate::theme::{
    CONTROL_H, FAINT, GROUND, HOVER, LINE, MUTED, RADIUS, RAISED, TEXT, TEXT_STRONG, section, small, strong,
};
use crate::widgets::buttons;
use crate::widgets::chips::paint_selected;
use crate::widgets::fields::text_line;
use crate::widgets::stage_map::thumb;

/// The page's title, its way back and its switch.
pub const TITLE: &str = "Pick a stage";
pub const BACK: &str = "Back";
pub const EVERY: &str = "Surprise me for every new fight";
/// The two cards beside the ready stages, with their lines.
pub const SURPRISE: (&str, &str) = ("Surprise me", "A stage nobody has seen");
pub const BUILD: (&str, &str) = ("Build your own", "Paint it square by square");
/// Over the user's stages.
pub const YOURS: &str = "Your stages";
/// The cards to a row: the ready stages', and the user's own, which have buttons.
const COLUMNS: usize = 4;
const OWN_COLUMNS: usize = 3;
/// A card's height and its padding.
const CARD_H: f32 = 84.0;
const CARD_PAD: f32 = 6.0;

/// The page, in `inner`.
pub fn show(ui: &mut Ui, vm: &ViewModel, menu: &StageMenu, inner: Rect, out: &mut Vec<Action>) {
    let mut page = ui.new_child(
        UiBuilder::new()
            .id_salt("stage menu")
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut page;
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    let stage = |action: StageAction| MatchAction::Stage(action);
    ui.horizontal(|ui| {
        ui.set_min_height(CONTROL_H);
        words(ui, RichText::new(TITLE).font(section()).color(TEXT_STRONG));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if buttons::boxed(ui, BACK).clicked() {
                push(out, MatchAction::Back);
            }
            ui.add_space(GAP);
            let on = vm.stages.surprise;
            // (a switch in a line from the right needs its width given)
            ui.allocate_ui_with_layout(vec2(250.0, CONTROL_H), Layout::left_to_right(Align::Center), |ui| {
                if buttons::switch(ui, EVERY, on).clicked() {
                    push(out, stage(StageAction::SurpriseEvery(!on)));
                }
            });
        });
    });
    let area = ScrollArea::vertical()
        .id_salt("stage menu scroll")
        .auto_shrink([false, false]);
    buttons::scrolled(ui, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        let width = |ui: &Ui, n: usize| ((ui.available_width() - (n - 1) as f32 * GAP) / n as f32).floor();
        let w = width(ui, COLUMNS);
        // the ready stages, then the two cards that make a new one
        let cards: Vec<Option<usize>> = (0..MENU.len()).map(Some).chain([None, None]).collect();
        for (r, row) in cards.chunks(COLUMNS).enumerate() {
            ui.horizontal(|ui| {
                for (c, card) in row.iter().enumerate() {
                    match card {
                        Some(i) => ready(ui, vm, *i, w, out),
                        None if r * COLUMNS + c == MENU.len() => {
                            if new_one(ui, SURPRISE, "?", w).clicked() {
                                push(out, stage(StageAction::Surprise));
                            }
                        }
                        None => {
                            if new_one(ui, BUILD, "+", w).clicked() {
                                push(out, stage(StageAction::New));
                            }
                        }
                    }
                }
            });
        }
        if vm.stages.stages.is_empty() {
            return;
        }
        heading(ui, YOURS);
        let w = width(ui, OWN_COLUMNS);
        for row in vm.stages.stages.chunks(OWN_COLUMNS) {
            ui.horizontal(|ui| {
                for own in row {
                    yours(ui, vm, menu, own, w, out);
                }
            });
        }
    });
}

/// A card's ground and its picture's: `chosen` in the selected look, `on` when it can be picked. Returns the room for its
/// words.
fn ground(ui: &Ui, response: &Response, chosen: bool, on: bool) -> (Painter, Rect, Rect) {
    let rect = response.rect;
    let painter = ui.painter().with_clip_rect(rect.expand(1.0));
    if chosen {
        paint_selected(&painter, rect, RADIUS, on);
    } else {
        let fill = if on && response.hovered() { HOVER } else { RAISED };
        painter.rect_filled(rect, RADIUS, fill);
        painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    }
    let picture = Rect::from_min_size(rect.min + vec2(CARD_PAD, CARD_PAD), THUMB);
    painter.rect_filled(picture, RADIUS, GROUND);
    if response.has_focus() {
        buttons::widget_ring(ui, rect, f32::from(RADIUS));
    }
    let text = Rect::from_min_max(
        pos2(picture.max.x + 10.0, picture.min.y),
        rect.max - vec2(CARD_PAD, CARD_PAD),
    );
    (painter, picture, text)
}

/// Paints a card's words in `rect`: its name, its line and, for a stage that helps one of the fighters, that.
fn card_words(painter: &Painter, rect: Rect, name: &str, line: &str, helps: Option<&str>, on: bool) {
    let mut job = LayoutJob::default();
    job.wrap.max_width = rect.width();
    let color = |c: Color32| if on { c } else { FAINT };
    let mut add = |words: &str, font, c: Color32, lead: f32| {
        let format = TextFormat {
            line_height: Some(lead),
            ..TextFormat::simple(font, color(c))
        };
        job.append(words, 0.0, format);
    };
    add(name, strong(), TEXT, 19.0);
    add(&format!("\n{line}"), small(), MUTED, 16.0);
    if let Some(helps) = helps {
        add(&format!("\n{helps}"), small(), TEXT, 16.0);
    }
    painter.galley(rect.min, painter.layout_job(job), TEXT);
}

/// The match as it would be on `stage`, for the words about it.
fn on(vm: &ViewModel, stage: &StageChoice) -> DiveDraft {
    DiveDraft {
        stage: stage.clone(),
        ..vm.draft.dive.clone()
    }
}

/// The card of the ready stage `MENU[i]`.
fn ready(ui: &mut Ui, vm: &ViewModel, i: usize, width: f32, out: &mut Vec<Action>) {
    let (key, line) = MENU[i];
    let stage = StageChoice::of_key(key);
    let there = on(vm, &stage);
    let fits = stage.takes(there.heads());
    let chosen = vm.draft.dive.stage == stage;
    let sense = if fits { Sense::click() } else { Sense::hover() };
    let (_, response) = ui.allocate_exact_size(vec2(width, CARD_H), sense);
    response.widget_info(|| WidgetInfo::selected(Role::Button, fits, chosen, stage.name()));
    let (painter, picture, text) = ground(ui, &response, chosen, fits);
    if let Ok(map) = there.map() {
        thumb(&painter, picture.shrink(4.0), &map, fits);
    }
    let small_for = format!("Too small for {}", there.fight_words());
    let helps = there.liked(&vm.draft.fighters).map(|who| format!("Likes {who}"));
    let (line, helps) = if fits {
        (line, helps.as_deref())
    } else {
        (small_for.as_str(), None)
    };
    card_words(&painter, text, stage.name(), line, helps, fits);
    if response.clicked() {
        push(out, MatchAction::Stage(StageAction::Use(stage.clone())));
    }
    if fits && let Some(likes) = likes(&stage) {
        response.on_hover_text(likes);
    }
}

/// A card that makes a new stage, with a large `mark` for its picture.
fn new_one(ui: &mut Ui, (name, line): (&str, &str), mark: &str, width: f32) -> Response {
    let (_, response) = ui.allocate_exact_size(vec2(width, CARD_H), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let (painter, picture, text) = ground(ui, &response, false, true);
    painter.text(
        picture.center(),
        egui::Align2::CENTER_CENTER,
        mark,
        egui::FontId::new(30.0, crate::theme::fonts::semibold()),
        MUTED,
    );
    card_words(&painter, text, name, line, None, true);
    response
}

/// The card of one of the user's stages: a click puts the fight on it; Edit, Rename and Delete beside its picture, and in
/// their place the new name while it is renamed or the question while it is deleted.
fn yours(ui: &mut Ui, vm: &ViewModel, menu: &StageMenu, own: &OwnStage, width: f32, out: &mut Vec<Action>) {
    let stage = StageChoice::Own(own.clone());
    let there = on(vm, &stage);
    let fits = stage.takes(there.heads());
    let chosen = vm.draft.dive.stage == stage;
    let sense = if fits { Sense::click() } else { Sense::hover() };
    let (_, response) = ui.allocate_exact_size(vec2(width, CARD_H), sense);
    response.widget_info(|| WidgetInfo::selected(Role::Button, fits, chosen, &own.name));
    let (painter, picture, text) = ground(ui, &response, chosen, fits);
    if let Ok(map) = there.map() {
        thumb(&painter, picture.shrink(4.0), &map, fits);
    }
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt(("own stage", &own.name))
            .max_rect(text)
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut c;
    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
    let mut act = |action: StageAction| push(out, MatchAction::Stage(action));
    if let Some((_, typed)) = menu.renaming.as_ref().filter(|(name, _)| *name == own.name) {
        let mut new = typed.clone();
        let name = format!("New name for {}", own.name);
        let field = text_line(ui, &name, &mut new, "Its name", text.width());
        if field.changed() {
            act(StageAction::Rename(Some((own.name.clone(), new.clone()))));
        }
        let why = vm.stages.refused(&new, Some(&own.name));
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            let save = match why {
                Some(why) => buttons::disabled(ui, "Save", why),
                None => buttons::primary(ui, "Save"),
            };
            if why.is_none() && (save.clicked() || enter) {
                act(StageAction::TakeName);
            }
            if buttons::boxed(ui, "Cancel").clicked() {
                act(StageAction::Rename(None));
            }
        });
        return;
    }
    let asked = menu.deleting.as_ref() == Some(&own.name);
    let line = if asked {
        format!("Delete {}?", own.name)
    } else {
        own.name.clone()
    };
    let color = if fits || asked { TEXT } else { FAINT };
    ui.add(
        egui::Label::new(RichText::new(line).font(strong()).color(color))
            .selectable(false)
            .truncate(),
    );
    if asked {
        ui.horizontal(|ui| {
            if buttons::primary(ui, "Delete").clicked() {
                act(StageAction::Delete(own.name.clone()));
            }
            if buttons::boxed(ui, "Keep").clicked() {
                act(StageAction::AskDelete(None));
            }
        });
        return;
    }
    if !fits {
        let why = format!("Too small for {}", there.fight_words());
        ui.add(
            egui::Label::new(RichText::new(why).font(small()).color(FAINT))
                .selectable(false)
                .truncate(),
        );
    } else {
        ui.add(egui::Label::new(RichText::new(size_words(own)).font(small()).color(MUTED)).selectable(false));
    }
    ui.horizontal(|ui| {
        let named = |word: &str| format!("{word} {}", own.name);
        if buttons::boxed_named(ui, "Edit", &named("Edit")).clicked() {
            act(StageAction::Edit(Some(own.name.clone())));
        }
        if buttons::boxed_named(ui, "Rename", &named("Rename")).clicked() {
            act(StageAction::Rename(Some((own.name.clone(), own.name.clone()))));
        }
        if buttons::boxed_named(ui, "Delete", &named("Delete")).clicked() {
            act(StageAction::AskDelete(Some(own.name.clone())));
        }
    });
}

/// How large one of the user's stages is: "28 squares".
fn size_words(own: &OwnStage) -> String {
    let squares = own.map().map_or(0, |map| map.squares().len());
    crate::wording::plural(squares as u64, "square", "squares")
}
