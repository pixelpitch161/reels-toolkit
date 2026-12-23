//! Stage Dive's setup sheet, opened by the Match row over the desk, in the app's own look. A scrim covers the rest of the
//! desk; a click on it is Done, except while a stage is being built. It has three pages (`SheetPage`):
//!
//! - the fight, here: on the left, top to bottom, the kind of fight and how many, the fighters, the stage, where they
//!   start and how the match stands ([`verdict`]); on the right the big map (`widgets::stage_map`), where a fighter is
//!   dragged square to square, or the roster while a fighter is being picked;
//! - the stage menu (`screens::stage_menu`);
//! - the stage builder (`screens::stage_builder`).
//!
//! Everything here pushes `Action::Match`; the state keeps the rules (`state::match_sheet`).

use bf_core::fightfile::{FREE_FOR_ALL, Game, TEAM};
use egui::accesskit::Role;
use egui::{
    Align, Area, Context, Id, Label, Layout, Order, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::model::desk::SheetPage;
use crate::model::draft::{Kind, Start, kind_name};
use crate::model::roster::RosterEntry;
use crate::model::stages::{StageChoice, liked};
use crate::screens::{stage_builder, stage_menu};
use crate::state::match_sheet::{MatchAction, StageAction};
use crate::state::{Action, AppState, ViewModel};
use crate::theme::{
    CONTROL_H, GROUND, HOVER, LINE, LINE_SOFT, MUTED, PANEL, RADIUS, RAISED, SELECTED, TEXT, TEXT_STRONG, body, rgb,
    section, small, strong,
};
use crate::widgets::buttons;
use crate::widgets::chips::roster_chip;
use crate::widgets::stage_map::{MapFighter, MapView, stage_map, thumb};
use crate::wording;

/// The sheet's largest size, and the room it leaves round it.
const SHEET_W: f32 = 1040.0;
const SHEET_H: f32 = 760.0;
const MARGIN: f32 = 24.0;
/// The controls' column, the padding and the gaps.
const CONTROLS_W: f32 = 380.0;
const PAD: f32 = 16.0;
pub(super) const GAP: f32 = 8.0;
/// The scrim over the desk: `GROUND` at 60 %, as the drawers'.
const SCRIM_ALPHA: f32 = 0.6;
/// The stage's small picture.
pub(super) const THUMB: egui::Vec2 = vec2(64.0, 72.0);
/// The band in a team's colour over its fighters.
const TEAM_BAND: f32 = 3.0;
/// The sheet's title, and its Done.
pub const TITLE: &str = "Set up the match";
pub const DONE: &str = "Done";
/// What a fighter greyed out in the roster says on hover, and the line over all of them.
pub const NO_MOVES: &str = "Not in Stage Dive yet: it has no Stage Dive moves.";
pub const GREYED: &str = "No Stage Dive moves yet";
/// While the app sets the match's dials.
pub const MAKING_FAIR: &str = "Making it fair";
/// By how many wins of 100 a side may be over its even share in a match that is called fair.
const FAIR_BY: i64 = 5;
/// A grey for a fighter the roster does not know.
const NOBODY: [u8; 3] = [0x80, 0x80, 0x80];

/// The sheet over the desk, in the middle of the window `full`.
pub fn show(ctx: &Context, vm: &ViewModel, full: Rect, out: &mut Vec<Action>) {
    let Some(sheet) = vm.desk.sheet.as_ref() else {
        return;
    };
    let w = SHEET_W.min(full.width() - 2.0 * MARGIN).max(0.0);
    let h = SHEET_H.min(full.height() - 2.0 * MARGIN).max(0.0);
    let rect = Rect::from_center_size(full.center(), vec2(w, h));
    Area::new(Id::unique("match sheet scrim"))
        .order(Order::Middle)
        .fixed_pos(full.min)
        .constrain(false)
        .show(ctx, |ui| {
            let response = ui.allocate_rect(full, Sense::click());
            ui.painter().rect_filled(full, 0.0, GROUND.gamma_multiply(SCRIM_ALPHA));
            // (a click beside the builder must not throw the stage away)
            if response.clicked() && !matches!(sheet.page, SheetPage::Builder(_)) {
                push(out, MatchAction::Done);
            }
        });
    Area::new(Id::unique("match sheet"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(rect);
            ui.interact(rect, Id::unique("match sheet ground"), Sense::click());
            let painter = ui.painter();
            painter.rect_filled(rect, RADIUS, PANEL);
            painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
            let inner = rect.shrink(PAD);
            match &sheet.page {
                SheetPage::Fight => fight(ui, vm, sheet.picking, inner, out),
                SheetPage::Stages(menu) => stage_menu::show(ui, vm, menu, inner, out),
                SheetPage::Builder(builder) => stage_builder::show(ui, vm, builder, inner, out),
            }
        });
}

pub(super) fn push(out: &mut Vec<Action>, action: MatchAction) {
    out.push(Action::Match(action));
}

/// A page's two parts side by side in `inner`: the controls' column, which scrolls when the sheet is short, and the room
/// right of it.
pub(super) fn two_parts(ui: &mut Ui, inner: Rect, controls: impl FnOnce(&mut Ui)) -> Rect {
    let split = (inner.min.x + CONTROLS_W).min(inner.max.x);
    let left = Rect::from_x_y_ranges(inner.min.x..=split, inner.y_range());
    ui.painter()
        .vline(split + PAD / 2.0, inner.y_range(), Stroke::new(1.0, LINE_SOFT));
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("match sheet controls")
            .max_rect(left)
            .layout(Layout::top_down(Align::Min)),
    );
    let area = ScrollArea::vertical()
        .id_salt("match sheet scroll")
        .auto_shrink([false, false]);
    buttons::scrolled(&mut c, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        controls(ui);
    });
    Rect::from_x_y_ranges((split + PAD).min(inner.max.x)..=inner.max.x, inner.y_range())
}

/// Read-only text.
pub(super) fn words(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).selectable(false).wrap());
}

/// A page's title with a button at the right; whether that was pressed.
pub(super) fn title(ui: &mut Ui, name: &str, button: impl FnOnce(&mut Ui) -> egui::Response) -> bool {
    ui.horizontal(|ui| {
        ui.set_min_height(CONTROL_H);
        words(ui, RichText::new(name).font(section()).color(TEXT_STRONG));
        let right = Layout::right_to_left(Align::Center);
        ui.with_layout(right, |ui| button(ui).clicked()).inner
    })
    .inner
}

/// A section's name over its controls.
pub(super) fn heading(ui: &mut Ui, name: &str) {
    ui.add_space(GAP / 2.0);
    words(ui, RichText::new(name).font(small()).color(MUTED));
}

/// A − and + pair round `value`, named `name`; `down` and `up` say whether a step is left that way. Returns whether one
/// more (`true`) or one less was asked for.
pub(super) fn stepper(ui: &mut Ui, name: &str, value: &str, down: bool, up: bool) -> Option<bool> {
    let mut step = None;
    ui.horizontal(|ui| {
        ui.set_min_height(CONTROL_H);
        ui.allocate_ui_with_layout(vec2(120.0, CONTROL_H), Layout::left_to_right(Align::Center), |ui| {
            ui.set_width(120.0);
            words(ui, RichText::new(name).font(body()).color(TEXT));
        });
        if !down {
            buttons::disabled(ui, "−", "As few as it goes");
        } else if buttons::boxed_named(ui, "−", &format!("{name}: one less")).clicked() {
            step = Some(false);
        }
        ui.allocate_ui_with_layout(
            vec2(20.0, CONTROL_H),
            Layout::centered_and_justified(egui::Direction::LeftToRight),
            |ui| words(ui, RichText::new(value).font(strong()).color(TEXT_STRONG)),
        );
        if !up {
            buttons::disabled(ui, "+", "As many as it goes");
        } else if buttons::boxed_named(ui, "+", &format!("{name}: one more")).clicked() {
            step = Some(true);
        }
    });
    step
}

/// The fight's page.
fn fight(ui: &mut Ui, vm: &ViewModel, picking: Option<usize>, inner: Rect, out: &mut Vec<Action>) {
    let right = two_parts(ui, inner, |ui| controls(ui, vm, picking, out));
    match picking {
        Some(spot) => {
            let mut c = ui.new_child(
                UiBuilder::new()
                    .id_salt("match sheet picker")
                    .max_rect(right)
                    .layout(Layout::top_down(Align::Min)),
            );
            picker(&mut c, vm, spot, out);
        }
        None => {
            let mut m = ui.new_child(UiBuilder::new().id_salt("match sheet map").max_rect(right));
            match map_of(vm) {
                Some(view) => {
                    if let Some(moved) = stage_map(&mut m, &view, right.size()) {
                        push(
                            out,
                            MatchAction::Move {
                                spot: moved.spot,
                                to: moved.to,
                            },
                        );
                    }
                }
                None => _ = ui.painter().rect_filled(right, RADIUS, GROUND),
            }
        }
    }
}

/// The start's name on its button.
fn start_name(start: Start) -> &'static str {
    match start {
        Start::Line => "Line",
        Start::Wall => "Wall",
        Start::Arrow => "Arrow",
        Start::Apart => "Apart",
        Start::Dice => "Dice",
        Start::Hand => "By hand",
    }
}

/// The controls' column.
fn controls(ui: &mut Ui, vm: &ViewModel, picking: Option<usize>, out: &mut Vec<Action>) {
    let d = &vm.draft.dive;
    let w = ui.available_width();
    if title(ui, TITLE, |ui| buttons::primary(ui, DONE)) {
        push(out, MatchAction::Done);
    }

    heading(ui, "Kind of fight");
    let options: Vec<(&str, Option<&str>)> = Kind::ALL.iter().map(|&k| (kind_name(k), None)).collect();
    let chosen = Kind::ALL.iter().position(|&k| k == d.kind);
    if let Some(i) = buttons::segmented(ui, "Kind of fight", &options, chosen, w)
        && Some(i) != chosen
    {
        push(out, MatchAction::SetKind(Kind::ALL[i]));
    }
    let n = d.counts()[0];
    match d.kind {
        Kind::Duel => {}
        Kind::Teams => {
            if let Some(more) = stepper(ui, "Fighters a side", &n.to_string(), n > TEAM.0, n < TEAM.1) {
                push(out, MatchAction::SetASide(if more { n + 1 } else { n - 1 } as u8));
            }
        }
        Kind::FreeForAll => {
            let n = d.heads();
            let (down, up) = (n > FREE_FOR_ALL.0, n < FREE_FOR_ALL.1);
            if let Some(more) = stepper(ui, "How many", &n.to_string(), down, up) {
                push(out, MatchAction::SetPlayers(if more { n + 1 } else { n - 1 } as u8));
            }
        }
    }

    heading(ui, "Fighters");
    fighters(ui, vm, picking, out);

    heading(ui, "Stage");
    stage_card(ui, vm, out);

    heading(ui, "Start");
    let starts: Vec<Start> = (Start::ALL.into_iter())
        .filter(|&s| s.fits(d.kind) && s != Start::Hand)
        .collect();
    let options: Vec<(&str, Option<&str>)> = starts.iter().map(|&s| (start_name(s), None)).collect();
    let chosen = starts.iter().position(|&s| s == d.start);
    if let Some(i) = buttons::segmented(ui, "Start", &options, chosen, w) {
        // the dice again rolls again; any other again puts back who was moved by hand
        push(out, MatchAction::SetStart(starts[i]));
    }
    let hint = match d.start {
        Start::Dice => "Press Dice again for another roll.",
        Start::Hand => "Moved by hand.",
        _ => "Drag a fighter on the map to move it.",
    };
    words(ui, RichText::new(hint).font(small()).color(MUTED));

    ui.add_space(GAP);
    verdict_line(ui, vm, out);
}

/// The fighters by their spots: the two teams beside each other, each under its colour, with a button that makes a mixed
/// one all its first fighter's instrument; everybody two to a row in a Free For All.
fn fighters(ui: &mut Ui, vm: &ViewModel, picking: Option<usize>, out: &mut Vec<Action>) {
    let d = &vm.draft.dive;
    let sides = d.lineup(&vm.draft.fighters);
    let half = ((ui.available_width() - GAP) / 2.0).floor();
    if d.kind == Kind::FreeForAll {
        let everyone: Vec<(usize, String)> = sides.concat().into_iter().enumerate().collect();
        for row in everyone.chunks(2) {
            ui.horizontal(|ui| {
                for (i, name) in row {
                    spot(ui, vm, *i, name, picking, half, out);
                }
            });
        }
        return;
    }
    ui.horizontal_top(|ui| {
        for (side, names) in sides.iter().enumerate() {
            ui.allocate_ui_with_layout(vec2(half, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(half);
                let (band, _) = ui.allocate_exact_size(vec2(half, TEAM_BAND), Sense::hover());
                let team = color(vm, &names[0]).unwrap_or(NOBODY);
                ui.painter().rect_filled(band, 1.0, rgb(team));
                for (i, name) in names.iter().enumerate() {
                    spot(ui, vm, d.first_of(side) + i, name, picking, half, out);
                }
                if !d.is_one(&vm.draft.fighters, side) {
                    let all = format!("All {}", wording::several(&names[0]));
                    let which = if side == 0 { "left" } else { "right" };
                    if buttons::boxed_named(ui, &all, &format!("{all} on the {which} team")).clicked() {
                        push(out, MatchAction::AllOne(side));
                    }
                }
            });
        }
    });
}

/// The colour of the roster's `name`.
fn color(vm: &ViewModel, name: &str) -> Option<[u8; 3]> {
    let entry = vm.roster.as_ref()?.fighters.iter().find(|f| f.name == name)?;
    Some(entry.color)
}

/// A fighter's shown name: the roster's, else the roster name in sentence case.
pub(super) fn shown(vm: &ViewModel, name: &str) -> String {
    (vm.roster.as_ref())
        .and_then(|r| r.fighters.iter().find(|f| f.name == name))
        .map_or_else(|| wording::display_name(name), |f| f.display.clone())
}

/// One spot of the match: its fighter's colour and name; a click opens the roster to put another one there, or closes it.
fn spot(ui: &mut Ui, vm: &ViewModel, i: usize, name: &str, picking: Option<usize>, width: f32, out: &mut Vec<Action>) {
    let on = picking == Some(i);
    let words = if name.is_empty() {
        "Pick one".to_string()
    } else {
        shown(vm, name)
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::click());
    let label = format!("Fighter {}: {words}", i + 1);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &label));
    let painter = ui.painter().with_clip_rect(rect);
    let fill = match (on, response.hovered()) {
        (true, _) => SELECTED,
        (false, true) => HOVER,
        (false, false) => RAISED,
    };
    painter.rect_filled(rect, RADIUS, fill);
    let line = Stroke::new(1.0, if on { TEXT } else { LINE });
    painter.rect_stroke(rect, RADIUS, line, StrokeKind::Inside);
    let bar = Rect::from_min_size(rect.min, vec2(4.0, rect.height()));
    painter.rect_filled(bar, 0.0, rgb(color(vm, name).unwrap_or(NOBODY)));
    let galley = painter.layout_no_wrap(words, body(), if on { TEXT_STRONG } else { TEXT });
    let at = pos2(rect.min.x + 12.0, rect.center().y - galley.size().y / 2.0).round();
    painter.galley(at, galley, TEXT);
    if response.has_focus() {
        buttons::widget_ring(ui, rect, f32::from(RADIUS));
    }
    if response.clicked() {
        push(out, MatchAction::Pick((!on).then_some(i)));
    }
}

/// The roster, to put somebody on spot `spot`: chips three to a row, and under them, greyed out, those without moves here.
fn picker(ui: &mut Ui, vm: &ViewModel, spot: usize, out: &mut Vec<Action>) {
    let Some(roster) = vm.roster.as_ref() else {
        return;
    };
    let now = (vm.draft.dive.everyone(&vm.draft.fighters).get(spot))
        .filter(|name| !name.is_empty())
        .map(|name| shown(vm, name));
    let name = now.map_or_else(
        || "Pick a fighter".to_string(),
        |now| format!("Pick a fighter for {now}'s spot"),
    );
    if title(ui, &name, |ui| buttons::boxed(ui, "Cancel")) {
        push(out, MatchAction::Pick(None));
    }
    let area = ScrollArea::vertical()
        .id_salt("match sheet roster")
        .auto_shrink([false, false]);
    let (here, not_yet): (Vec<_>, Vec<_>) = roster.fighters.iter().partition(|f| f.has_moves(Game::StageDive));
    buttons::scrolled(ui, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, 3.0);
        chips(ui, vm, spot, &here, out);
        if !not_yet.is_empty() {
            heading(ui, GREYED);
            chips(ui, vm, spot, &not_yet, out);
        }
    });
}

/// `fighters` as chips three to a row; a click puts one on spot `spot`. One that can't go there is greyed out and says
/// why.
fn chips(ui: &mut Ui, vm: &ViewModel, spot: usize, fighters: &[&RosterEntry], out: &mut Vec<Action>) {
    let width = ((ui.available_width() - 2.0 * GAP) / 3.0).floor();
    for row in fighters.chunks(3) {
        ui.horizontal(|ui| {
            for f in row {
                let why = if f.has_moves(Game::StageDive) {
                    AppState::spot_refused(vm, spot, &f.name)
                } else {
                    Some(NO_MOVES)
                };
                let scope = ui.add_enabled_ui(why.is_none(), |ui| {
                    roster_chip(ui, &f.display, f.color, None, None, f.available, width)
                });
                match why {
                    Some(why) => _ = scope.response.on_disabled_hover_text(why),
                    None if scope.inner.left || scope.inner.right => push(
                        out,
                        MatchAction::SetSpot {
                            spot,
                            name: f.name.clone(),
                        },
                    ),
                    None => {}
                }
            }
        });
    }
}

/// Whom `stage` helps the most, in words: "Likes Euphonium, Alto sax and Tuba".
pub(super) fn likes(stage: &StageChoice) -> Option<String> {
    let names: Vec<String> = liked(stage).iter().map(|key| wording::display_name(key)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    (!names.is_empty()).then(|| format!("Likes {}", wording::list(&names)))
}

/// The stage the fight is on: its picture, its name and whom it helps, the way to the stage menu and to the builder.
fn stage_card(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let d = &vm.draft.dive;
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(THUMB, Sense::hover());
        ui.painter().rect_filled(rect, RADIUS, GROUND);
        if let Ok(map) = d.map() {
            thumb(ui.painter(), rect.shrink(4.0), &map, true);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            words(ui, RichText::new(d.stage.name()).font(strong()).color(TEXT_STRONG));
            if let Some(likes) = likes(&d.stage) {
                words(ui, RichText::new(likes).font(small()).color(MUTED));
            }
            ui.horizontal(|ui| {
                if buttons::boxed_named(ui, "Change", "Change the stage").clicked() {
                    push(out, MatchAction::Stage(StageAction::Menu));
                }
                // a rolled stage is nobody's yet
                let kept = !matches!(&d.stage, StageChoice::Own(own) if vm.stages.get(&own.name).is_none());
                let (word, name) = if kept {
                    ("Edit", "Edit the stage")
                } else {
                    ("Keep it", "Keep this stage")
                };
                if buttons::boxed_named(ui, word, name).clicked() {
                    push(out, MatchAction::Stage(StageAction::Edit(None)));
                }
            });
        });
    });
}

/// How a match stands ([`verdict`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    /// One line.
    pub words: String,
    /// Whether something is wrong with it.
    pub wrong: bool,
    /// A ready stage where it works, when its own is what is wrong.
    pub offer: Option<StageChoice>,
}

/// How the draft's Stage Dive stands: what is wrong with it and a stage where it works; that the app is making it fair;
/// or how often who wins ("Fair · Flutes 48%"; a Free For All's least and most, "Fair · Tuba 22% to Flute 28%"; who wins
/// more often than that, as a stage may help a side a little, "Favourite: Flutes 60%").
pub fn verdict(vm: &ViewModel) -> Verdict {
    let found = vm.balance.dive.as_ref();
    let own = || vm.draft.dive.trouble(&vm.draft.fighters);
    let trouble = (vm.fight_problem.clone())
        .or_else(own)
        .or_else(|| found.and_then(|d| d.trouble.clone()));
    if let Some(words) = trouble {
        return Verdict {
            words,
            wrong: true,
            offer: found.and_then(|d| d.offer.clone()),
        };
    }
    let words = found.and_then(|d| shares_line(vm, &d.shares));
    Verdict {
        words: words.unwrap_or_else(|| MAKING_FAIR.to_string()),
        wrong: false,
        offer: None,
    }
}

/// `shares` in words, each side by its name; `None` when they are not the draft's sides.
fn shares_line(vm: &ViewModel, shares: &[f64]) -> Option<String> {
    let sides = vm.draft.dive.lineup(&vm.draft.fighters);
    if shares.is_empty() || shares.len() != sides.len() {
        return None;
    }
    let name = |i: usize| match sides[i].as_slice() {
        [one] => shown(vm, one),
        side => wording::side_name(side),
    };
    let pct = |i: usize| (shares[i] * 100.0).round() as i64;
    let first = |better: fn(f64, f64) -> bool| {
        (0..shares.len())
            .reduce(|a, b| if better(shares[b], shares[a]) { b } else { a })
            .unwrap_or(0)
    };
    let (least, most) = (first(|b, a| b < a), first(|b, a| b > a));
    if pct(most) > 100 / shares.len() as i64 + FAIR_BY {
        return Some(format!("Favourite: {} {}%", name(most), pct(most)));
    }
    if shares.len() == 2 {
        return Some(format!("Fair · {} {}%", name(0), pct(0)));
    }
    if pct(least) == pct(most) {
        return Some(format!("Fair · each {}%", pct(least)));
    }
    Some(format!(
        "Fair · {} {}% to {} {}%",
        name(least),
        pct(least),
        name(most),
        pct(most)
    ))
}

/// A stage's name in the middle of a sentence: "the pit", "Twin islands".
pub(super) fn in_words(stage: &StageChoice) -> String {
    let name = stage.name();
    name.strip_prefix("The ")
        .map_or_else(|| name.to_string(), |rest| format!("the {rest}"))
}

/// [`verdict`] as a line, with a button that takes the stage it offers.
pub fn verdict_line(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let v = verdict(vm);
    let color = if v.wrong { TEXT_STRONG } else { TEXT };
    words(ui, RichText::new(&v.words).font(body()).color(color));
    if let Some(stage) = v.offer
        && buttons::boxed(ui, &format!("Use {}", in_words(&stage))).clicked()
    {
        push(out, MatchAction::TakeOffer(stage));
    }
}

/// The map of the draft's match: everybody on its start square. `None` when the stage has no shape. A stage with no room
/// for them shows alone.
fn map_of(vm: &ViewModel) -> Option<MapView> {
    let d = &vm.draft.dive;
    let stage = d.map().ok()?;
    let sides = d.lineup(&vm.draft.fighters);
    let squares = d.places().unwrap_or_default();
    let fighters = (sides.concat().iter().zip(squares).enumerate())
        .map(|(i, (name, square))| {
            let lead = &sides[d.side_of(i)][0];
            MapFighter {
                name: if name.is_empty() {
                    "Pick one".to_string()
                } else {
                    shown(vm, name)
                },
                color: color(vm, name).unwrap_or(NOBODY),
                team: (d.kind == Kind::Teams).then(|| color(vm, lead).unwrap_or(NOBODY)),
                square,
            }
        })
        .collect();
    Some(MapView { stage, fighters })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::balance::DiveBalance;

    fn vm(shares: &[f64]) -> ViewModel {
        let mut vm = crate::fixtures::recipe::vm();
        vm.draft.game = Game::StageDive;
        vm.fight_problem = None;
        vm.balance.dive = Some(DiveBalance {
            pace: 1.0,
            shares: shares.to_vec(),
            fights: 100,
            ..DiveBalance::default()
        });
        vm
    }

    /// The line says who wins how often by the sides' names, then what is wrong, first of all what is wrong with the
    /// match itself.
    #[test]
    fn how_a_match_stands_in_words() {
        let line = |vm: &ViewModel| verdict(vm).words;
        let mut v = vm(&[0.48, 0.52]);
        assert_eq!(line(&v), "Fair · Flutes 48%");
        v.draft.dive.mates[0] = vec!["CLARINET".to_string()];
        assert_eq!(line(&v), "Fair · Flute's team 48%");
        v.draft.dive.kind = Kind::Duel;
        assert_eq!(line(&v), "Fair · Flute 48%");
        v.draft.dive.kind = Kind::FreeForAll;
        v.draft.dive.players = 3;
        v.draft.dive.others = vec!["CLARINET".to_string()];
        assert_eq!(line(&v), MAKING_FAIR, "the shares are another match's");
        // a stage may help a side a little: said as it is
        assert_eq!(line(&vm(&[0.40, 0.60])), "Favourite: Trombones 60%");
        let mut three = vm(&[0.36, 0.30, 0.34]);
        three.draft.dive = v.draft.dive.clone();
        assert_eq!(line(&three), "Fair · Trombone 30% to Flute 36%");
        three.balance.dive.as_mut().unwrap().shares = vec![1.0 / 3.0; 3];
        assert_eq!(line(&three), "Fair · each 33%");
        three.balance.dive.as_mut().unwrap().shares = vec![0.43, 0.25, 0.32];
        assert_eq!(line(&three), "Favourite: Flute 43%");

        let mut v = vm(&[0.48, 0.52]);
        v.balance.dive = None;
        assert_eq!(line(&v), MAKING_FAIR);
        v.balance.dive = Some(DiveBalance {
            trouble: Some("Not fair here: Flutes would win 80 of 100.".to_string()),
            offer: Some(StageChoice::of_key("field")),
            ..DiveBalance::default()
        });
        let got = verdict(&v);
        assert!(got.wrong && got.words.starts_with("Not fair here"));
        assert_eq!(in_words(&got.offer.unwrap()), "the big field");
        // four a side on the small club: said before the app has tested anything
        v.balance.dive = None;
        v.draft.dive.a_side = 4;
        v.draft.dive.stage = StageChoice::of_key("club");
        assert_eq!(line(&v), "This stage is too small for a 4 v 4.");
        v.fight_problem = Some("Pick a fighter for every spot.".to_string());
        assert_eq!(line(&v), "Pick a fighter for every spot.");
    }

    /// The map shows the match as set: everybody on a square of floor, in a mixed team everybody ringed in its first
    /// fighter's colour.
    #[test]
    fn the_map_is_the_match() {
        let mut v = vm(&[0.5, 0.5]);
        v.draft.dive.mates[0] = vec!["CLARINET".to_string()];
        v.draft.dive.stage = StageChoice::of_key("twin");
        v.draft.dive.settle(1);
        let view = map_of(&v).unwrap();
        assert_eq!(view.fighters.len(), 6);
        let names: Vec<&str> = view.fighters.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names[..4], ["Flute", "Clarinet", "Flute", "Trombone"]);
        let flute = view.fighters[0].color;
        assert_eq!(view.fighters[1].team, Some(flute));
        assert_ne!(view.fighters[1].color, flute);
        for (i, f) in view.fighters.iter().enumerate() {
            assert!(!view.may_go(i, f.square) && view.may_go((i + 1) % 6, f.square), "{f:?}");
        }
        v.draft.dive.kind = Kind::FreeForAll;
        v.draft.dive.settle(1);
        let view = map_of(&v).unwrap();
        assert!(view.fighters.iter().all(|f| f.team.is_none()));
        assert_eq!(
            (view.fighters[3].name.as_str(), view.fighters[3].color),
            ("Pick one", NOBODY)
        );
        // a stage that is gone has no map, and nothing breaks
        v.draft.dive.stage = StageChoice::of_key("volcano");
        assert_eq!(map_of(&v), None);
    }
}
