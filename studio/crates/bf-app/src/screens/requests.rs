//! The Requests drawer (UR2.1, UF1, UF24, Task 12).
//!
//! Layout, inside the drawer's body (810 wide): a header 52 tall, padded 16 at the sides ("Requests", "Updated
//! {time ago}", Refresh at the right), the problem line under it when the last fetch failed, then the search field
//! ("Search requests") and the four filter chips with their counts, then the rows in a scroll area. A row is 46
//! tall: the pair as fighter bars and names, the game it asks for ("Bar Fight", "Stage Dive"; nothing for boxing), New
//! or Rematch, Made when a video of it waits to be ticked, and at the right "{n} asked · last {date}"; under it the
//! health line in that game. A request naming two teams or three or more fighters (Task 23a) shows its fight as written in
//! place of the pair. The open row grows to show each ask as "@handle (YT): words" with the pick, the rematch line (for a
//! Stage Dive request that cannot start, why), and its buttons: the game it asks for ("Make this Bar Fight", "Make this
//! fight") with the Enter cap, and the others beside it ("Make it Boxing", "Make it a Bar Fight"), which a request for
//! teams, a Free For All or a stage has not. A game without moves for the pair is off, and says who is left out.
//!
//! The drawer pushes `RequestSearch`, `FilterRequests`, `SelectRequest`, `RefreshRequests`, `StartRequest` (the first
//! button) and `StartRequestIn` (the other). Enter is the desk's key (`desk::keys`). A row is also a drag source:
//! dropped on the desk ([`take_dropped_request`]) it starts.

use bf_core::fightfile::Game;
use chrono::{Datelike, NaiveDate};
use egui::scroll_area::ScrollBarVisibility;
use egui::{
    Align, Context, CursorIcon, DragAndDrop, Id, Label, Layout, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, vec2,
};

use crate::model::draft::{GAMES, game_name};
use crate::model::health::line;
use crate::model::requests::{
    Answers, AskedKind, Pair, RequestKind, RequestRow, RequestState, dive_refusal, split_fight,
};
use crate::state::requests::{RequestFilter, ago};
use crate::state::{Action, ViewModel};
use crate::theme::{
    FAINT, HOVER, LINE, LINE_SOFT, MUTED, RADIUS, RADIUS_ROW, TEXT, TEXT_STRONG, body, section, small, strong,
};
use crate::widgets::buttons;
use crate::widgets::chips::fighter_bar;
use crate::widgets::fields::text_line;
use crate::wording;

/// The search field's accessible name, and its hint.
pub const SEARCH: &str = "Search requests";
pub const SEARCH_HINT: &str = "Find a fighter or @handle";
/// Why a request whose fighters are not both in the app cannot be made.
pub const CANT_START: &str = "Not both fighters are in the app yet.";

const PAD: f32 = 16.0;
const HEADER_H: f32 = 52.0;
const ROW_H: f32 = 46.0;
const ROW_GAP: f32 = 4.0;
const ROW_PAD: f32 = 12.0;
const SEARCH_W: f32 = 230.0;
const GAP: f32 = 8.0;
/// A fighter the roster does not know.
const UNKNOWN: [u8; 3] = [0x80, 0x80, 0x80];

/// A request row being dragged: its index in `RequestsView::rows`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RequestDrag(usize);

/// The key under which a test's "now" is kept.
fn now_id() -> Id {
    Id::unique("bf-app requests now")
}

/// Sets the time the drawers count "how long ago" from (seconds since 1970 UTC), for tests; the PC's clock
/// otherwise.
pub fn set_now(ctx: &Context, secs: u64) {
    ctx.data_mut(|d| d.insert_temp(now_id(), secs));
}

/// The time the drawers count from: a test's, else the PC's clock.
pub(crate) fn now(ctx: &Context) -> u64 {
    ctx.data(|d| d.get_temp::<u64>(now_id()))
        .unwrap_or_else(|| crate::state::requests::Clock::system().now())
}

/// The open row's first button: the video in the game the request asks for.
pub fn make_words(game: Game) -> &'static str {
    match game {
        Game::Boxing => "Make this fight",
        Game::BarFight => "Make this Bar Fight",
        Game::StageDive => "Make this Stage Dive",
    }
}

/// The button beside it, and the way out of a game the pair has no moves for: the same two fighters in another game.
pub fn make_it_words(game: Game) -> &'static str {
    match game {
        Game::Boxing => "Make it Boxing",
        Game::BarFight => "Make it a Bar Fight",
        Game::StageDive => "Make it a Stage Dive",
    }
}

/// The filter chips' words.
fn filter_words(filter: RequestFilter) -> &'static str {
    match filter {
        RequestFilter::CanMake => "In the app",
        RequestFilter::NotInApp => "Not in the app yet",
        RequestFilter::OtherIdeas => "Other ideas",
        RequestFilter::Done => "Done",
    }
}

/// "2026-12-08" as "Tue 8 Dec"; any other text as it is.
pub fn short_date(iso: &str) -> String {
    match NaiveDate::parse_from_str(iso.trim(), "%Y-%m-%d") {
        Ok(d) => format!("{} {} {}", d.format("%a"), d.day(), d.format("%b")),
        Err(_) => iso.trim().to_string(),
    }
}

/// A fighter's colour: the roster's, else grey.
fn colour_of(vm: &ViewModel, name: &str) -> [u8; 3] {
    vm.roster
        .as_ref()
        .and_then(|r| r.fighters.iter().find(|f| f.name == name).map(|f| f.color))
        .unwrap_or(UNKNOWN)
}

/// A fighter's shown name: the roster's, else its name in sentence case.
fn shown(vm: &ViewModel, name: &str) -> String {
    vm.roster
        .as_ref()
        .and_then(|r| r.fighters.iter().find(|f| f.name == name).map(|f| f.display.clone()))
        .unwrap_or_else(|| wording::display_name(name))
}

/// The two sides of a row as drawn: each name with its colour.
fn sides(vm: &ViewModel, row: &RequestRow) -> Option<[(String, [u8; 3]); 2]> {
    match &row.pair {
        Pair::Fighters(pair) => Some(pair.clone().map(|n| (shown(vm, &n), colour_of(vm, &n)))),
        Pair::Missing(_) => split_fight(&row.fight).map(|(a, b)| {
            let side = |half: String| match crate::model::requests::roster_name(&half, vm.roster.as_ref()?) {
                Some(n) => Some((shown(vm, &n), colour_of(vm, &n))),
                None => Some((half, UNKNOWN)),
            };
            [side(a).unwrap_or_default(), side(b).unwrap_or_default()]
        }),
    }
}

/// The health line of a row ("Fair · Flute 47% / Tuba 53%"), which names a Bar Fight ("Bar Fight: Fair · Trumpet 50% /
/// Tuba 50%"): the same two can be fair in one game and not in the other.
fn health_words(vm: &ViewModel, row: &RequestRow) -> String {
    let names = sides(vm, row).map_or_else(|| [String::new(), String::new()], |s| s.map(|(n, _)| n));
    let words = line(&vm.health_of(row), [&names[0], &names[1]]);
    match row.asked_game() {
        Game::Boxing => words,
        game => format!("{}: {words}", game_name(game)),
    }
}

/// How the last video of the row's pair ended, from the history: "Last time: Tuba won, seed 890.", which names a game that
/// was not boxing, and a Bar Fight's side as the team it is: "Last time, Bar Fight: Tubas won, seed 1966." `None` when the
/// pair was never made.
fn last_time(vm: &ViewModel, row: &RequestRow) -> Option<String> {
    let Pair::Fighters(pair) = &row.pair else {
        return None;
    };
    let flipped = [pair[1].clone(), pair[0].clone()];
    let last = vm
        .history
        .newest_first()
        .into_iter()
        .find(|f| &f.fighters == pair || f.fighters == flipped)?;
    let seed = last.seed.map(|s| format!(", seed {s}")).unwrap_or_default();
    let when = match last.game() {
        Game::Boxing => "Last time".to_string(),
        game => format!("Last time, {}", game_name(game)),
    };
    Some(match &last.winner {
        Some(w) => format!("{when}: {} won{seed}.", wording::team(&shown(vm, w), last.balls())),
        None => format!("{when}: no winner known{seed}."),
    })
}

/// An ask in words: "@handle (YT): words · picks Tuba".
fn ask_words(vm: &ViewModel, row: &RequestRow, ask: &crate::model::requests::Ask) -> String {
    let mut text = match (ask.handle.is_empty(), ask.platform.is_empty()) {
        (false, false) => format!("{} ({}): {}", ask.handle, ask.platform, ask.said.trim()),
        (false, true) => format!("{}: {}", ask.handle, ask.said.trim()),
        (true, false) => format!("({}): {}", ask.platform, ask.said.trim()),
        (true, true) => ask.said.trim().to_string(),
    };
    if let (Some(side), Some(names)) = (ask.pick, sides(vm, row))
        && let Some((name, _)) = names.get(side)
    {
        // a pick of a mixed team is everybody in it
        let mates: &[String] = match &row.extra.fight {
            AskedKind::Teams { mates, .. } => &mates[side],
            _ => &[],
        };
        let team: Vec<String> = std::iter::once(name.clone())
            .chain(mates.iter().map(|mate| shown(vm, mate)))
            .collect();
        let team: Vec<&str> = team.iter().map(String::as_str).collect();
        text.push_str(&format!(" · picks {}", wording::list(&team)));
    }
    text
}

/// Text that is read, not clicked, on one line, cut with an ellipsis when it does not fit.
fn plain(ui: &mut Ui, text: RichText) -> egui::Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

/// A small boxed word ("New", "Rematch", "Made"): `small` `MUTED` in a 1 px `LINE` box.
fn tag(ui: &mut Ui, word: &str) {
    let galley = ui.painter().layout_no_wrap(word.to_owned(), small(), MUTED);
    let size = vec2(galley.size().x + 12.0, 18.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, word));
    let painter = ui.painter();
    painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    painter.galley(rect.center() - galley.size() / 2.0, galley, MUTED);
}

/// A key's cap beside a button ("Enter"): `small` `FAINT` in a 1 px `LINE` box. Decoration only.
pub(crate) fn key_cap(ui: &mut Ui, key: &str) {
    let galley = ui.painter().layout_no_wrap(key.to_owned(), small(), FAINT);
    let size = vec2(galley.size().x + 10.0, 18.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    painter.galley(rect.center() - galley.size() / 2.0, galley, FAINT);
}

/// The Requests drawer's contents, inside the drawer the desk frame draws.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let area = ui.max_rect();
    let now = now(ui.ctx());
    let view = &vm.requests;
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt("requests drawer")
            .max_rect(area.shrink2(vec2(PAD, 0.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut child;
    ui.spacing_mut().item_spacing = vec2(GAP, 0.0);

    // the header
    let width = ui.available_width();
    ui.allocate_ui_with_layout(vec2(width, HEADER_H), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(vec2(width, HEADER_H));
        ui.spacing_mut().item_spacing.x = 12.0;
        plain(ui, RichText::new("Requests").font(section()).color(TEXT));
        let updated = match view.fetched {
            Some(at) => format!("Updated {}", ago(at, now)),
            None => "Not fetched yet".to_string(),
        };
        plain(ui, RichText::new(updated).font(small()).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if buttons::boxed(ui, "Refresh").clicked() {
                out.push(Action::RefreshRequests);
            }
        });
    });
    if let Some(problem) = &view.problem {
        let text = match view.fetched {
            Some(at) => format!("{problem} The list shown was fetched {}.", ago(at, now)),
            None => problem.clone(),
        };
        ui.add(
            Label::new(RichText::new(text).font(small()).color(TEXT))
                .wrap()
                .selectable(false),
        );
        ui.add_space(10.0);
    }

    // the search and the filters
    ui.allocate_ui_with_layout(vec2(width, buttons_h()), Layout::left_to_right(Align::Center), |ui| {
        let mut search = view.search.clone();
        if text_line(ui, SEARCH, &mut search, SEARCH_HINT, SEARCH_W).changed() {
            out.push(Action::RequestSearch(search));
        }
        for (filter, count) in RequestFilter::ALL.into_iter().zip(view.counts(&vm.history)) {
            let words = format!("{} {count}", filter_words(filter));
            if buttons::toggle(ui, &words, view.filter == filter).clicked() && view.filter != filter {
                out.push(Action::FilterRequests(filter));
            }
        }
    });
    ui.add_space(12.0);
    let line_y = ui.cursor().min.y;
    ui.painter().hline(area.x_range(), line_y, Stroke::new(1.0, LINE_SOFT));
    ui.add_space(8.0);

    let answers = Answers::of(&vm.history);
    let listed = view.listed(&vm.history);
    let room = ui.available_rect_before_wrap();
    if listed.is_empty() {
        let words = if view.search.trim().is_empty() {
            "No requests here.".to_string()
        } else {
            format!("No request matches \"{}\".", view.search.trim())
        };
        plain(ui, RichText::new(words).font(body()).color(MUTED));
        return;
    }
    let footer = (view.skipped > 0).then(|| {
        format!(
            "{} of the list could not be read.",
            wording::plural(view.skipped as u64, "row", "rows")
        )
    });
    let list_h = room.height() - if footer.is_some() { 30.0 } else { 0.0 };
    ui.allocate_ui_with_layout(vec2(width, list_h.max(0.0)), Layout::top_down(Align::Min), |ui| {
        ScrollArea::vertical()
            .id_salt("requests rows")
            .auto_shrink(false)
            .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, ROW_GAP);
                for i in listed {
                    request_row(ui, vm, &answers, i, out);
                }
            });
    });
    if let Some(words) = footer {
        ui.add_space(8.0);
        plain(ui, RichText::new(words).font(small()).color(MUTED));
    }
}

fn buttons_h() -> f32 {
    crate::theme::CONTROL_H
}

/// One row: its 46-tall head (clicked to open, dragged to start) and, when open, its asks and button.
fn request_row(ui: &mut Ui, vm: &ViewModel, answers: &Answers<'_>, i: usize, out: &mut Vec<Action>) {
    let row = &vm.requests.rows[i];
    let open = vm.requests.selected == Some(i);
    let width = ui.available_width() - crate::widgets::buttons::SCROLL_BAR_ROOM;
    ui.push_id(("request", i), |ui| {
        let top = ui.cursor().min;
        // the row's ground, painted under everything laid out after it
        let ground = ui.painter().add(egui::Shape::Noop);
        let (head, response) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::click_and_drag());
        let name = format!("{}, {} asked", row.fight, row.people);
        response.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, open, &name));
        response.dnd_set_drag_payload(RequestDrag(i));
        if response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if response.clicked() && !open {
            out.push(Action::SelectRequest(i));
        }
        // the open part, laid out under the head
        let mut bottom = head.max.y;
        if open {
            let inside = Rect::from_min_max(
                egui::pos2(head.min.x + ROW_PAD, head.max.y),
                egui::pos2(head.max.x - ROW_PAD, ui.max_rect().max.y.max(head.max.y + 1.0)),
            );
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt("open request")
                    .max_rect(inside)
                    .layout(Layout::top_down(Align::Min)),
            );
            open_part(&mut child, vm, row, i, out);
            bottom = child.min_rect().max.y + 10.0;
        }
        let whole = Rect::from_min_max(top, egui::pos2(head.max.x, bottom));
        let painter = ui.painter();
        if open {
            let fill = egui::Shape::rect_filled(whole, RADIUS_ROW, crate::theme::SELECTED);
            painter.set(ground, fill);
            painter.rect_stroke(whole, RADIUS_ROW, Stroke::new(1.5, TEXT), StrokeKind::Inside);
        } else if response.hovered() {
            painter.set(ground, egui::Shape::rect_filled(whole, RADIUS_ROW, HOVER));
        }
        // the head's words, on top of the ground; a row scrolled out of sight needs none
        if ui.is_rect_visible(head) {
            let mut words = ui.new_child(
                UiBuilder::new()
                    .id_salt("request head")
                    .max_rect(head.shrink2(vec2(ROW_PAD, 5.0)))
                    .layout(Layout::top_down(Align::Min)),
            );
            head_words(&mut words, vm, answers, row, open);
        }
        if bottom > head.max.y {
            ui.allocate_rect(
                Rect::from_min_max(egui::pos2(head.min.x, head.max.y), egui::pos2(head.max.x, bottom)),
                Sense::hover(),
            );
        }
        if response.has_focus() {
            crate::widgets::buttons::focus_ring(ui.painter(), head);
        }
    });
}

/// The head's two lines: the pair, its kind and state, the count and date; then the health line.
fn head_words(ui: &mut Ui, vm: &ViewModel, answers: &Answers<'_>, row: &RequestRow, open: bool) {
    ui.style_mut().interaction.selectable_labels = false;
    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
    let w = ui.available_width();
    let name_colour = if open { TEXT_STRONG } else { TEXT };
    let name_font = if open { strong() } else { body() };
    ui.allocate_ui_with_layout(vec2(w, 18.0), Layout::left_to_right(Align::Center), |ui| {
        let right = format!("{} asked · last {}", u64::from(row.people), short_date(&row.last_asked));
        let right_w = ui
            .painter()
            .layout_no_wrap(right.clone(), small(), MUTED)
            .size()
            .x
            .ceil();
        let left_w = (w - right_w - 12.0).max(0.0);
        ui.allocate_ui_with_layout(vec2(left_w, 18.0), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_width(left_w);
            match sides(vm, row).filter(|_| row.extra.is_none()) {
                Some([(a, ca), (b, cb)]) => {
                    fighter_bar(ui, ca, 14.0);
                    plain(ui, RichText::new(a).font(name_font.clone()).color(name_colour));
                    plain(ui, RichText::new("vs").font(body()).color(MUTED));
                    fighter_bar(ui, cb, 14.0);
                    plain(ui, RichText::new(b).font(name_font).color(name_colour));
                }
                None => {
                    plain(ui, RichText::new(&row.fight).font(name_font).color(name_colour));
                }
            }
            ui.add_space(4.0);
            match row.asked_game() {
                Game::Boxing => {}
                game => tag(ui, game_name(game)),
            }
            match row.kind {
                RequestKind::Rematch => tag(ui, "Rematch"),
                RequestKind::New => tag(ui, "New"),
                RequestKind::NotInApp | RequestKind::OtherIdea => {}
            }
            match answers.state_of(row) {
                RequestState::Open => {}
                RequestState::Made { .. } => tag(ui, "Made"),
                RequestState::Done { .. } => tag(ui, "Done"),
            }
        });
        plain(ui, RichText::new(right).font(small()).color(MUTED));
    });
    plain(ui, RichText::new(health_words(vm, row)).font(small()).color(MUTED));
}

/// The open row's asks, rematch line and buttons.
fn open_part(ui: &mut Ui, vm: &ViewModel, row: &RequestRow, i: usize, out: &mut Vec<Action>) {
    ui.style_mut().interaction.selectable_labels = false;
    ui.spacing_mut().item_spacing = vec2(GAP, 6.0);
    ui.add_space(4.0);
    for ask in &row.asks {
        ui.add(
            Label::new(RichText::new(ask_words(vm, row, ask)).font(body()).color(TEXT))
                .wrap()
                .selectable(false),
        );
    }
    let w = ui.available_width();
    ui.allocate_ui_with_layout(
        vec2(w, crate::theme::CONTROL_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            // the buttons first, from the right, and the words in the room they leave
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                make_buttons(ui, vm, row, i, out);
                let words = dive_refusal(row, vm.roster.as_ref()).or_else(|| last_time(vm, row));
                if let Some(words) = words {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        plain(ui, RichText::new(words).font(small()).color(MUTED));
                    });
                }
            });
        },
    );
}

/// The open row's buttons, from the right: the pair in the other games, flat, then the Enter cap and the filled one, the
/// game it asks for. One that cannot be made is off and says why: the pair is not in the app, or who has no moves in it. A
/// request for teams, a Free For All or a stage has the filled one alone, off with what is wrong with it.
fn make_buttons(ui: &mut Ui, vm: &ViewModel, row: &RequestRow, i: usize, out: &mut Vec<Action>) {
    let asked = row.asked_game();
    let pair = match &row.pair {
        Pair::Fighters(pair) if pair[0] != pair[1] => Some(pair),
        _ => None,
    };
    let plain_pair = row.extra.is_none();
    if let Some(pair) = pair.filter(|_| plain_pair) {
        for game in GAMES.into_iter().filter(|&game| game != asked) {
            match vm.left_out(pair, game) {
                Some(why) => {
                    buttons::disabled(ui, make_it_words(game), &why);
                }
                None if buttons::flat(ui, make_it_words(game)).clicked() => {
                    out.push(Action::StartRequestIn(i, game));
                }
                None => {}
            }
        }
    }
    key_cap(ui, "Enter");
    let why = match pair {
        None => Some(CANT_START.to_string()),
        Some(pair) if plain_pair => vm.left_out(pair, asked),
        Some(_) => dive_refusal(row, vm.roster.as_ref()),
    };
    match why {
        Some(why) => {
            buttons::disabled(ui, make_words(asked), &why);
        }
        None if buttons::primary(ui, make_words(asked)).clicked() => out.push(Action::StartRequest(i)),
        None => {}
    }
}

/// Takes a request row dropped inside `rect` (the recipe column): pushes `StartRequest` for it. While a row is
/// dragged over `rect`, `rect` is ringed. Call it once a frame, after the drawer is drawn.
pub fn take_dropped_request(ui: &mut Ui, rect: Rect, out: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    let Some(payload) = DragAndDrop::payload::<RequestDrag>(&ctx) else {
        return;
    };
    let (released, at, hover) = ctx.input(|i| {
        (
            i.pointer.any_released(),
            i.pointer.interact_pos(),
            i.pointer.latest_pos(),
        )
    });
    if released {
        if at.is_some_and(|p| rect.contains(p)) {
            DragAndDrop::clear_payload(&ctx);
            out.push(Action::StartRequest(payload.0));
        }
    } else if hover.is_some_and(|p| rect.contains(p)) {
        ui.painter()
            .rect_stroke(rect.shrink(2.0), RADIUS, Stroke::new(1.5, TEXT), StrokeKind::Inside);
    }
}
