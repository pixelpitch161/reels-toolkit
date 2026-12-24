//! Autopilot (UR3, Task 8 of the autopilot plan): the plan, the run plan and the house rules before Start; each
//! pair's steps while the run goes; the summary once it ended. Pictures `AP_1` (plan), `AP_2` (run plan), `AP_3`
//! (running) and `AP_5` (summary) of the autopilot design.
//!
//! It draws from `vm.autopilot` (and the request list, the health book, the history and the roster for names) and
//! pushes `Action::Autopilot(..)` and `Action::Go(View::Review)`; the run itself is `state::autopilot`'s.
//!
//! Layout, inside the workspace: 20 at the top and 32 at the sides, in one scroll area. The plan: the request rows on
//! the left (55 % of the width; each pair's row has its Boxing / Bar Fight / Stage Dive switch, "Made as", before how
//! many ask; it does not turn to a game that has no moves for the pair), how far it may go, when it renders, Start and
//! Start by itself on the right; under both the run plan (a Bar Fight's team and cover in the Arena and Mood cells, a
//! Stage Dive's kind of fight and stage), its house rules and their table when open. Running: a header with the start
//! time, a progress bar, one row per pair with its four steps, then when it renders, Review and Stop the run. The
//! summary: one card per video, the things for you, the requests answered and the next run.

use chrono::{Local, NaiveDate, TimeZone as _, Timelike as _};
use egui::accesskit::Role;
use egui::{
    Align, Frame as Fill, Label, Layout, Margin, Rect, Response, RichText, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo, vec2,
};

use crate::model::View;
use crate::model::autopilot::{
    FIND_SEEDS_RANGE, FindLimits, MakeAs, MatchChip, PairShow, Phase, PostRule, Rule, Run, RunPair, SelfStart, Stage,
    Trust, When, card_key, clock_words, post_words,
};
use crate::model::draft::{
    DiveDraft, Kind, MOOD_NAMES, VENUE_NAMES, VENUES_SHOWN, game_name, game_prefix, game_tempo, mood_name, offered,
    venue_name,
};
use crate::model::health::{self, Health};
use crate::model::history::FightRecord;
use crate::model::requests::RequestKind;
use crate::model::stages::{MENU, StageChoice};
use crate::model::take::Frame;
use crate::state::autopilot::{AutopilotAction, Cell, CellKind, PlanView};
use crate::state::review::PairTakes;
use crate::state::{Action, ViewModel};
use crate::theme::{
    FAINT, GROUND, HOVER, LINE, LINE_SOFT, MUTED, RADIUS, RADIUS_ROW, RAISED, TEXT, TEXT_STRONG, VALUE_W, body,
    section, small, strong, title, value,
};
use crate::widgets::buttons;
use crate::widgets::chips::{fighter_bar, picture};
use crate::widgets::fields::{Unit, text_line, value_field};
use crate::widgets::icons::{self, Icon};
use crate::widgets::slider::bar_slider;
use crate::wording;
use bf_core::fightfile::{BALLS, Game, VENUE_MOODS, VENUES, venue_moods};

/// Why When the PC is idle cannot be chosen.
pub const NO_IDLE: &str = "This PC does not say when it is idle.";
/// Why Start waits.
pub const NOTHING_TICKED: &str = "Tick a request or add a pair first.";
/// Under the run plan, and under one with a Bar Fight in it.
pub const MENUS_NOTE: &str =
    "Every cell is a menu: a change is kept for this run only, unless you save it to the rules.";
pub const MENUS_NOTE_BAR: &str = "Every cell is a menu. A change is for this run only, unless you save it to the rules. \
                                  A Bar Fight has a team and a page where Boxing has an arena and a mood; Settings say \
                                  what they start with.";
/// Under one with a Stage Dive in it and no Bar Fight.
pub const MENUS_NOTE_DIVE: &str = "Every cell is a menu. A change is for this run only, unless you save it to the \
                                   rules. A Stage Dive has a kind of fight and a stage where Boxing has an arena and a \
                                   mood.";
/// Above the plan's rows: the switch that sets the game of them all.
pub const MAKE_THEM_AS: &str = "Make them as";
/// Under the house rules while the plan has a Bar Fight or a Stage Dive.
pub const RULES_ARE_BOXINGS: &str = "Arena and mood rules are for Boxing.";
/// Why a pair's mood cannot be chosen in the other arenas.
pub const NO_MOODS: &str = "Only the Main Event and its remaster have moods.";
/// Why Add pair waits.
pub const TYPE_TWO: &str = "Type two different fighters the app has.";

const PAD_X: f32 = 32.0;
const PAD_TOP: i8 = 20;
const GAP: f32 = 32.0;
const ROW_H: f32 = 50.0;
/// The room at a request row's right for how many ask, and the width of its Boxing / Bar Fight / Stage Dive switch.
const COUNT_W: f32 = 72.0;
const SWITCH_W: f32 = 222.0;
/// "Make them as"'s width: four of them.
const MAKE_AS_W: f32 = 346.0;
/// The covers a Bar Fight's cell offers.
const COVERS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const PLAN_ROW_H: f32 = 104.0;
const CARD_THUMB: egui::Vec2 = egui::Vec2::new(50.0, 89.0);
const CARD: egui::Vec2 = egui::Vec2::new(120.0, 213.0);

/// How far a run may go, in the spec's words: what the app does and what is left for you.
pub fn trust_lines(trust: Trust) -> (&'static str, &'static str) {
    match trust {
        Trust::FindIPick => (
            "Balances, searches and lines up three stories per pair; renders your picks at the run's time.",
            "Pick 1, 2 or 3 on the wall, then upload.",
        ),
        Trust::RenderBest => (
            "Also picks the best story itself (the one the desk's cards list first) and renders it.",
            "Watch the videos in the summary, then upload.",
        ),
        Trust::ReadyToPost => (
            "Also gives each video a posting day, one a day.",
            "Upload on the day and tick Uploaded.",
        ),
    }
}

/// When the renders run, in the spec's words.
pub fn when_line(when: &When) -> String {
    match *when {
        When::Now => "Picks render as soon as they are made, one at a time, as Add to queue does.".to_string(),
        When::Idle => "Renders start after 10 minutes with no mouse or keys anywhere on the PC. When you come back, \
            the video that is rendering finishes and the next one waits."
            .to_string(),
        When::Tonight { hour, minute } => format!("Renders start at {}.", clock_words(hour, minute)),
    }
}

/// The day `secs` (seconds since 1970 UTC) falls on, on this PC's clock.
pub fn day_at(secs: u64) -> NaiveDate {
    local(secs).map_or(NaiveDate::MIN, |t| t.date_naive())
}

/// The time of day `secs` falls on, on this PC's clock, in words ("9:12 PM").
pub fn clock_at(secs: u64) -> String {
    local(secs).map_or_else(String::new, |t| clock_words(t.hour() as u8, t.minute() as u8))
}

fn local(secs: u64) -> Option<chrono::DateTime<Local>> {
    Local.timestamp_opt(i64::try_from(secs).ok()?, 0).earliest()
}

/// An hour in words: "6 PM", "12 AM".
pub fn hour_words(hour: u8) -> String {
    let words = clock_words(hour, 0);
    words.replacen(":00", "", 1)
}

// ---------------------------------------------------------------------------------------------------------------
// Small pieces
// ---------------------------------------------------------------------------------------------------------------

fn plain(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

fn wrapped(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).selectable(false).wrap())
}

fn muted(ui: &mut Ui, words: impl Into<String>) -> Response {
    plain(ui, RichText::new(words.into()).font(small()).color(MUTED))
}

/// A heading and, after it, muted words.
fn heading(ui: &mut Ui, words: &str, after: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        plain(ui, RichText::new(words).font(title()).color(TEXT));
        if !after.is_empty() {
            muted(ui, after);
        }
    });
}

/// How wide `words` are in the small font.
fn words_width(ui: &Ui, words: &str) -> f32 {
    ui.painter().layout_no_wrap(words.to_owned(), small(), TEXT).size().x
}

/// How wide [`tag`] draws `words`.
fn tag_width(ui: &Ui, words: &str) -> f32 {
    words_width(ui, words) + 12.0
}

/// A small outlined word ("Rematch").
pub(crate) fn tag(ui: &mut Ui, words: &str) {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), small(), TEXT);
    let (rect, response) = ui.allocate_exact_size(vec2(tag_width(ui, words), 20.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
    ui.painter()
        .rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    ui.painter()
        .galley((rect.center() - galley.size() / 2.0).round(), galley, TEXT);
}

/// A box with a 1 px `LINE` border, `width` wide, around `add`.
fn boxed<R>(ui: &mut Ui, width: f32, margin: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    Fill::new()
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(RADIUS)
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.set_width((width - 2.0 * margin - 2.0).max(0.0));
            add(ui)
        })
        .inner
}

/// A fighter's colour (grey for one the roster lacks).
fn colour(vm: &ViewModel, name: &str) -> [u8; 3] {
    vm.roster
        .as_ref()
        .and_then(|r| r.fighters.iter().find(|f| f.name == name))
        .map_or([0x80; 3], |f| f.color)
}

/// A pair's two names, as every screen writes them.
pub fn pair_names(fighters: &[String; 2]) -> [String; 2] {
    fighters.clone().map(|n| wording::display_name(&n))
}

/// A plan row's title: its pair, or the request's own words while one of the two is not in the app.
fn row_title(row: &crate::model::autopilot::PlanRow) -> String {
    row.fighters.as_ref().map_or_else(|| row.fight.clone(), wording::pair)
}

/// The two fighters' bars around `title`.
fn barred_title(ui: &mut Ui, vm: &ViewModel, fighters: &[String; 2], title: &str, font: egui::FontId) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        fighter_bar(ui, colour(vm, &fighters[0]), 14.0);
        plain(ui, RichText::new(title).font(font).color(TEXT));
        fighter_bar(ui, colour(vm, &fighters[1]), 14.0);
    });
}

/// A run plan pair's title card, `size`, or a raised box while it has not come.
fn title_card(ui: &mut Ui, frame: Option<&Frame>, key: u64, size: egui::Vec2, name: &str) -> Response {
    match frame {
        Some(f) => picture(ui, &format!("plan card {key}"), f, size, name),
        None => {
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
            ui.painter().rect_filled(rect, RADIUS, RAISED);
            response
        }
    }
}

fn push(out: &mut Vec<Action>, action: AutopilotAction) {
    out.push(Action::Autopilot(action));
}

// ---------------------------------------------------------------------------------------------------------------
// The view
// ---------------------------------------------------------------------------------------------------------------

/// Draws the Autopilot view into the workspace: the plan before Start, the run while it goes, its summary once it
/// ended.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    ui.style_mut().interaction.selectable_labels = false;
    let area = ScrollArea::vertical().id_salt("autopilot").auto_shrink(false);
    buttons::scrolled(ui, area, |ui| {
        let margin = Margin {
            left: PAD_X as i8,
            right: PAD_X as i8,
            top: PAD_TOP,
            bottom: PAD_TOP,
        };
        Fill::new().inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            match vm.autopilot.book.run.as_ref() {
                None => plan(ui, vm, out),
                Some(run) if run.phase() == Phase::Ended => summary(ui, vm, run, out),
                Some(run) => running(ui, vm, run, out),
            }
        });
    });
}

// ---------------------------------------------------------------------------------------------------------------
// The plan
// ---------------------------------------------------------------------------------------------------------------

fn plan(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let width = ui.available_width();
    let left_w = ((width - GAP) * 0.55).floor();
    let right_w = width - GAP - left_w;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(left_w);
            requests_list(ui, vm, left_w, out);
        });
        ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(right_w);
            dial(ui, vm, right_w, out);
        });
    });
    ui.add_space(24.0);
    run_plan(ui, vm, width, out);
}

/// The request rows, the pairs added by hand and the row that adds one.
fn requests_list(ui: &mut Ui, vm: &ViewModel, width: f32, out: &mut Vec<Action>) {
    let plan = &vm.autopilot.plan;
    heading(
        ui,
        "Tonight's run",
        &format!(
            "{}, health from the last check",
            wording::plural(plan.rows.len() as u64, "open request", "open requests")
        ),
    );
    make_them_as(ui, plan.make_as, out);
    ui.add_space(4.0);
    let pairs = plan.pairs();
    let first_added = pairs.len() - plan.added.len().min(pairs.len());
    boxed(ui, width, 0.0, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let w = ui.available_width();
        for row in &plan.rows {
            request_row(ui, vm, plan, row, w, out);
        }
        for (k, fighters) in plan.added.iter().enumerate() {
            added_row(ui, vm, fighters, first_added + k, w, out);
        }
        add_row(ui, vm, w, out);
    });
}

/// "Make them as" with its four: the game of every row whose own switch was not turned.
fn make_them_as(ui: &mut Ui, now: MakeAs, out: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        muted(ui, MAKE_THEM_AS);
        let options = MakeAs::ALL.map(|m| (m.words(), None));
        let chosen = MakeAs::ALL.iter().position(|&m| m == now);
        if let Some(k) = buttons::segmented(ui, MAKE_THEM_AS, &options, chosen, MAKE_AS_W)
            && Some(k) != chosen
        {
            push(out, AutopilotAction::MakeAs(MakeAs::ALL[k]));
        }
    });
}

/// A line under a row, `LINE_SOFT`.
fn divider(ui: &mut Ui, rect: Rect) {
    ui.painter()
        .hline(rect.x_range(), rect.max.y - 0.5, Stroke::new(1.0, LINE_SOFT));
}

/// The switch of a pair's row in `inner` (the row less its sides), "Made as, {title}": the game its pair is made in. It
/// does not turn to a game that has no moves for the pair, and says why.
fn game_switch(
    ui: &mut Ui,
    vm: &ViewModel,
    inner: Rect,
    (fighters, game): (&[String; 2], Game),
    title: &str,
    out: &mut Vec<Action>,
) {
    let at = egui::pos2(
        inner.max.x - COUNT_W - 8.0 - SWITCH_W,
        inner.center().y - buttons::SEGMENT_H / 2.0,
    );
    let mut c = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(at, vec2(SWITCH_W, buttons::SEGMENT_H)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let games = offered(game);
    let why: Vec<_> = games.iter().map(|&g| vm.left_out(fighters, g)).collect();
    let options: Vec<_> = (games.iter().zip(&why))
        .map(|(&g, why)| (game_name(g), why.as_deref()))
        .collect();
    let chosen = games.iter().position(|&g| g == game);
    if let Some(k) = buttons::segmented(&mut c, &format!("Made as, {title}"), &options, chosen, SWITCH_W)
        && games[k] != game
    {
        push(
            out,
            AutopilotAction::SetGame {
                fighters: fighters.clone(),
                game: games[k],
            },
        );
    }
}

/// One request: its box (when it can be ticked), its fight and kind, its health in its game or why it is skipped,
/// the game it is made in (a pair the app has), and how many ask.
fn request_row(
    ui: &mut Ui,
    vm: &ViewModel,
    plan: &PlanView,
    row: &crate::model::autopilot::PlanRow,
    width: f32,
    out: &mut Vec<Action>,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    divider(ui, rect);
    let request = vm.requests.rows.get(row.index);
    let inner = rect.shrink2(vec2(14.0, 0.0));
    let ticked = plan.ticked.contains(&row.fight);
    let title = row_title(row);
    // the box, in the middle of the row's height
    let box_rect = Rect::from_min_size(inner.min, vec2(buttons::TICK_BOX, ROW_H));
    let mut c = ui.new_child(
        UiBuilder::new()
            .max_rect(box_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    if row.tickable && buttons::tick_box(&mut c, &format!("Tick {title}"), ticked).clicked() {
        push(
            out,
            AutopilotAction::Tick {
                fight: row.fight.clone(),
                on: !ticked,
            },
        );
    }
    if let Some(fighters) = &row.fighters {
        game_switch(ui, vm, inner, (fighters, row.game), &title, out);
    }
    // how many ask, on the right
    let count_rect = Rect::from_min_max(inner.max - vec2(COUNT_W, ROW_H), inner.max);
    let mut c = ui.new_child(
        UiBuilder::new()
            .max_rect(count_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    if let Some(r) = request {
        plain(
            &mut c,
            RichText::new(format!("{} asking", r.people)).font(value()).color(MUTED),
        );
    }
    // the fight and its kind, then its health or why it is skipped
    let words_rect = Rect::from_min_max(
        inner.min + vec2(buttons::TICK_BOX + 12.0, 0.0),
        inner.max - vec2(COUNT_W + 8.0 + SWITCH_W + 10.0, 0.0),
    );
    two_lines(
        ui,
        words_rect,
        |ui| {
            let colours = row.fighters.as_ref().map(|f| [colour(vm, &f[0]), colour(vm, &f[1])]);
            // the game the people ask for, whatever the row's switch says
            let asked = request.map(|r| r.asked_game()).filter(|&game| game != Game::Boxing);
            let kind = match request.map(|r| r.kind) {
                Some(RequestKind::Rematch) => Some("Rematch"),
                Some(RequestKind::New) => Some("New"),
                // (the list may be older than the app: a fighter that has come since is not missing)
                Some(RequestKind::NotInApp) if row.fighters.is_none() => Some("Not in the app yet"),
                _ => None,
            };
            let tags: Vec<&str> = asked.map(game_name).into_iter().chain(kind).collect();
            if let Some(c) = colours {
                fighter_bar(ui, c[0], 14.0);
            }
            let colour_text = if row.tickable { TEXT } else { MUTED };
            // (a long fight ends in an ellipsis before what stands after it)
            let after =
                colours.map_or(0.0, |_| 10.0) + tags.iter().map(|words| 6.0 + tag_width(ui, words)).sum::<f32>();
            ui.scope(|ui| {
                ui.set_max_width((ui.available_width() - after).max(0.0));
                plain(ui, RichText::new(&title).font(body()).color(colour_text));
            });
            if let Some(c) = colours {
                fighter_bar(ui, c[1], 14.0);
            }
            for words in tags {
                tag(ui, words);
            }
        },
        |ui| {
            let names = row.fighters.as_ref().map(pair_names).unwrap_or_default();
            let words = match (&row.health, &row.why) {
                (Health::Fair { .. } | Health::Unchecked | Health::Checking, _) | (_, None) => {
                    health::line(&row.health, [&names[0], &names[1]])
                }
                (_, Some(why)) => why.clone(),
            };
            muted(ui, words);
            const ANYWAY: &str = "· Tick it to make it anyway.";
            let fits = |ui: &Ui| words_width(ui, ANYWAY) <= ui.available_width();
            if matches!(row.health, Health::Uneven { .. }) && !ticked && fits(ui) {
                muted(ui, ANYWAY);
            }
        },
    );
}

/// A row's two lines in `rect`: the first (26 tall) from 5 below its top, the second (18 tall) under it.
fn two_lines(ui: &mut Ui, rect: Rect, first: impl FnOnce(&mut Ui), second: impl FnOnce(&mut Ui)) {
    let top = Rect::from_min_size(rect.min + vec2(0.0, 5.0), vec2(rect.width(), 22.0));
    let under = Rect::from_min_size(rect.min + vec2(0.0, 27.0), vec2(rect.width(), 18.0));
    for (r, add) in [
        (top, Box::new(first) as Box<dyn FnOnce(&mut Ui)>),
        (under, Box::new(second)),
    ] {
        let mut c = ui.new_child(
            UiBuilder::new()
                .max_rect(r)
                .layout(Layout::left_to_right(Align::Center)),
        );
        c.spacing_mut().item_spacing.x = 6.0;
        add(&mut c);
    }
}

/// A pair added by hand, with the game it is made in and Remove.
fn added_row(ui: &mut Ui, vm: &ViewModel, fighters: &[String; 2], at: usize, width: f32, out: &mut Vec<Action>) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    divider(ui, rect);
    let game = (vm.autopilot.plan.shows.get(at)).map_or(Game::Boxing, |show| show.game);
    game_switch(
        ui,
        vm,
        rect.shrink2(vec2(14.0, 0.0)),
        (fighters, game),
        &wording::pair(fighters),
        out,
    );
    let mut c = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(14.0, 7.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    c.spacing_mut().item_spacing.x = 12.0;
    c.add_space(buttons::TICK_BOX);
    let title = wording::pair(fighters);
    c.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if buttons::boxed_named(ui, "Remove", &format!("Remove {title}")).clicked() {
            push(out, AutopilotAction::RemovePair(at));
        }
    });
    let words = Rect::from_min_max(
        rect.min + vec2(14.0 + buttons::TICK_BOX + 12.0, 0.0),
        rect.max - vec2(14.0 + COUNT_W + 8.0 + SWITCH_W + 10.0, 0.0),
    );
    two_lines(
        ui,
        words,
        |ui| {
            fighter_bar(ui, colour(vm, &fighters[0]), 14.0);
            plain(ui, RichText::new(&title).font(body()).color(TEXT));
            fighter_bar(ui, colour(vm, &fighters[1]), 14.0);
        },
        |ui| {
            muted(ui, "Added by you");
        },
    );
}

/// The roster name a typed name means: its shown name or its roster name, any case.
fn fighter_named(vm: &ViewModel, typed: &str) -> Option<String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    let roster = vm.roster.as_ref()?;
    roster
        .fighters
        .iter()
        .find(|f| {
            f.display.eq_ignore_ascii_case(typed)
                || f.name.eq_ignore_ascii_case(typed)
                || wording::display_name(&f.name).eq_ignore_ascii_case(typed)
        })
        .map(|f| f.name.clone())
}

/// Two fighter fields and Add pair.
fn add_row(ui: &mut Ui, vm: &ViewModel, width: f32, out: &mut Vec<Action>) {
    let id = ui.make_persistent_id("autopilot add pair");
    let mut typed: [String; 2] = ui.data_mut(|d| d.get_temp(id)).unwrap_or_default();
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    let mut c = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(14.0, 7.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    c.spacing_mut().item_spacing.x = 8.0;
    muted(&mut c, "Add a pair yourself:");
    let field_w = ((c.available_width() - 140.0) / 2.0).clamp(80.0, 200.0);
    text_line(&mut c, "First fighter", &mut typed[0], "First fighter", field_w);
    muted(&mut c, "vs");
    text_line(&mut c, "Second fighter", &mut typed[1], "Second fighter", field_w);
    let pair = match (fighter_named(vm, &typed[0]), fighter_named(vm, &typed[1])) {
        (Some(a), Some(b)) if a != b => Some([a, b]),
        _ => None,
    };
    match pair {
        Some(pair) => {
            if buttons::boxed(&mut c, "Add pair").clicked() {
                push(out, AutopilotAction::AddPair(pair));
                typed = Default::default();
            }
        }
        None => {
            buttons::disabled(&mut c, "Add pair", TYPE_TWO);
        }
    }
    ui.data_mut(|d| d.insert_temp(id, typed));
}

/// How far it may go, when it renders, Start, Save as my usual run and Start by itself.
fn dial(ui: &mut Ui, vm: &ViewModel, width: f32, out: &mut Vec<Action>) {
    let plan = &vm.autopilot.plan;
    let book = &vm.autopilot.book;
    plain(ui, RichText::new("How far may it go").font(section()).color(TEXT));
    let group = UiBuilder::new()
        .accessibility_role(Role::RadioGroup)
        .accessibility_label("How far may it go");
    ui.scope_builder(group, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for trust in Trust::ALL {
            if trust_option(ui, trust, plan.trust == trust, width).clicked() && plan.trust != trust {
                push(out, AutopilotAction::SetTrust(trust));
            }
        }
    });
    ui.add_space(12.0);
    plain(ui, RichText::new("When it renders").font(section()).color(TEXT));
    let tonight = match plan.when {
        When::Tonight { hour, minute } => (hour, minute),
        _ => (2, 0),
    };
    let idle_why = (!vm.autopilot.idle_known).then_some(NO_IDLE);
    let tonight_words = When::Tonight {
        hour: tonight.0,
        minute: tonight.1,
    }
    .words();
    let options = [
        ("Now", None),
        ("When the PC is idle", idle_why),
        (tonight_words.as_str(), None),
    ];
    let chosen = match plan.when {
        When::Now => 0,
        When::Idle => 1,
        When::Tonight { .. } => 2,
    };
    ui.horizontal(|ui| {
        let seg_w = (width - 140.0).min(440.0);
        let picked = buttons::segmented(ui, "When it renders", &options, Some(chosen), seg_w);
        let when = match picked {
            Some(0) => Some(When::Now),
            Some(1) => Some(When::Idle),
            Some(2) => Some(When::Tonight {
                hour: tonight.0,
                minute: tonight.1,
            }),
            _ => None,
        };
        if let Some(when) = when
            && when != plan.when
        {
            push(out, AutopilotAction::SetWhen(when));
        }
        if let When::Tonight { hour, minute } = plan.when {
            let times = night_times(hour, minute);
            let words: Vec<String> = times.iter().map(|&(h, m)| clock_words(h, m)).collect();
            let at = times.iter().position(|&t| t == (hour, minute)).unwrap_or(0);
            if let Some(i) = buttons::dropdown(ui, "Tonight's time", &words, at, 100.0)
                && i != at
            {
                let (hour, minute) = times[i];
                push(out, AutopilotAction::SetWhen(When::Tonight { hour, minute }));
            }
        }
    });
    if !vm.autopilot.idle_known {
        muted(ui, NO_IDLE);
    }
    wrapped(ui, RichText::new(when_line(&plan.when)).font(small()).color(MUTED));
    wrapped(
        ui,
        RichText::new(
            "Finding fights starts when you press Start. The app stays open for the run and keeps the PC from \
             sleeping until the last render ends; the screen can still turn off.",
        )
        .font(small())
        .color(MUTED),
    );
    ui.add_space(12.0);
    finding(ui, vm, width, out);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if plan.pairs().is_empty() {
            buttons::disabled(ui, "Start the run", NOTHING_TICKED);
        } else if buttons::primary(ui, "Start the run").clicked() {
            push(out, AutopilotAction::Start);
        }
        if buttons::boxed(ui, "Save as my usual run").clicked() {
            push(out, AutopilotAction::SaveUsual);
        }
    });
    ui.add_space(8.0);
    plain(ui, RichText::new("Start by itself").font(section()).color(TEXT));
    let options: Vec<(&str, Option<&str>)> = SelfStart::ALL
        .iter()
        .map(|s| {
            let why = (*s == SelfStart::WhenIdle).then_some(idle_why).flatten();
            (s.words(), why)
        })
        .collect();
    let chosen = SelfStart::ALL.iter().position(|s| *s == book.usual.self_start);
    let seg_w = width.min(440.0);
    if let Some(i) = buttons::segmented(ui, "Start by itself", &options, chosen, seg_w)
        && Some(i) != chosen
    {
        push(out, AutopilotAction::SetSelfStart(SelfStart::ALL[i]));
    }
    let usual = &book.usual;
    wrapped(
        ui,
        RichText::new(format!(
            "At most once a day, as your usual run: {} · {} · the top {} fair requests{}.",
            usual.trust.words(),
            usual.when.words(),
            usual.count,
            usual.make_as.of_the_top()
        ))
        .font(small())
        .color(MUTED),
    );
}

/// How the find's numbers are written: whole numbers.
const WHOLE: Unit<'static> = Unit {
    prefix: "",
    suffix: "",
    decimals: 0,
};
/// What the "Finding" sliders do.
pub const FINDING_NOTE: &str = "Each pair's find checks this many seeds (a search the desk already made counts), \
     then lines up the best fights. More cores is faster; more seeds finds better fights but takes longer.";

/// A slider and its value field for a whole number in `range`, `width` wide; the number the person set, if they
/// changed it.
fn whole_slider(ui: &mut Ui, name: &str, current: u64, range: (u64, u64), step: u64, width: f32) -> Option<u64> {
    let range_f = (range.0 as f64, range.1 as f64);
    let slider_w = (width - VALUE_W - 8.0).max(60.0).floor();
    let mut wanted = None;
    ui.horizontal(|ui| {
        let mut on_slider = current as f64;
        let moved = bar_slider(ui, name, &mut on_slider, range_f, step as f64, slider_w);
        let mut in_field = current as f64;
        value_field(ui, &format!("{name} value"), &mut in_field, range_f, WHOLE, VALUE_W);
        let n = if moved.changed {
            Some(on_slider)
        } else {
            (in_field != current as f64).then_some(in_field)
        };
        wanted = n
            .map(|n| ((n.round().clamp(range_f.0, range_f.1) as u64) / step) * step)
            .map(|n| n.max(range.0))
            .filter(|&n| n != current);
    });
    wanted
}

/// "Finding": how many cores each find uses and how many seeds it checks before it picks (`SetFindLimits`).
fn finding(ui: &mut Ui, vm: &ViewModel, width: f32, out: &mut Vec<Action>) {
    let limits = vm.autopilot.book.find;
    let cores = vm.cores.max(1);
    plain(ui, RichText::new("Finding").font(section()).color(TEXT));
    let threads = limits.threads_for(vm.settings.workers, cores) as u64;
    let seeds = limits.seeds();
    let w = width.min(440.0);
    muted(ui, format!("Cores it may use (this PC has {cores})"));
    if let Some(n) = whole_slider(ui, "Cores", threads, (1, cores as u64), 1, w) {
        push(
            out,
            AutopilotAction::SetFindLimits(FindLimits {
                threads: n as usize,
                ..limits
            }),
        );
    }
    muted(ui, "Seeds to check before it picks");
    let (lo, hi, step) = FIND_SEEDS_RANGE;
    if let Some(n) = whole_slider(ui, "Seeds to check", seeds, (lo, hi), step, w) {
        push(out, AutopilotAction::SetFindLimits(FindLimits { seeds: n, ..limits }));
    }
    wrapped(ui, RichText::new(FINDING_NOTE).font(small()).color(MUTED));
}

/// The night's times Tonight offers: every half hour from 9:00 PM to 6:00 AM, and `hour`:`minute` when it is
/// another.
fn night_times(hour: u8, minute: u8) -> Vec<(u8, u8)> {
    let mut times: Vec<(u8, u8)> = (0..=18)
        .map(|k| {
            let h = (21 + k / 2) % 24;
            (h as u8, if k % 2 == 0 { 0 } else { 30 })
        })
        .collect();
    if !times.contains(&(hour, minute)) {
        times.insert(0, (hour, minute));
    }
    times
}

/// One of the dial's three settings: a box with its mark, its name, what the app does and what is left for you.
fn trust_option(ui: &mut Ui, trust: Trust, on: bool, width: f32) -> Response {
    let ground = ui.painter().add(Shape::Noop);
    let (does, left) = trust_lines(trust);
    let inner = Fill::new().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(width - 28.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (mark, _) = ui.allocate_exact_size(vec2(14.0, 18.0), Sense::hover());
            let c = mark.center();
            ui.painter()
                .circle_stroke(c, 6.5, Stroke::new(1.0, if on { TEXT } else { FAINT }));
            if on {
                ui.painter().circle_filled(c, 3.5, TEXT_STRONG);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                let colour = if on { TEXT_STRONG } else { TEXT };
                plain(ui, RichText::new(trust.words()).font(strong()).color(colour));
                wrapped(ui, RichText::new(does).font(small()).color(MUTED));
                wrapped(
                    ui,
                    RichText::new(format!("What is left for you: {left}"))
                        .font(small())
                        .color(TEXT),
                );
            });
        });
    });
    let rect = inner.response.rect;
    let response = ui.interact(rect, ui.scope_id().with(("trust", trust.words())), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, trust.words()));
    let painter = ui.painter();
    if on {
        // the words were drawn first: the selected fill goes under them
        let fill = Shape::rect_filled(rect, RADIUS_ROW, crate::theme::SELECTED);
        painter.set(ground, fill);
        painter.rect_stroke(rect, RADIUS_ROW, Stroke::new(1.5, TEXT), StrokeKind::Inside);
    } else {
        let fill = if response.hovered() { HOVER } else { GROUND };
        painter.set(ground, Shape::rect_filled(rect, RADIUS_ROW, fill));
        painter.rect_stroke(rect, RADIUS_ROW, Stroke::new(1.0, LINE), StrokeKind::Inside);
    }
    if response.has_focus() {
        buttons::widget_ring(ui, rect, f32::from(RADIUS_ROW));
    }
    response
}

// ---------------------------------------------------------------------------------------------------------------
// The run plan and the house rules
// ---------------------------------------------------------------------------------------------------------------

/// The house rules in one line.
pub fn rules_line(vm: &ViewModel) -> String {
    let rules = &vm.autopilot.book.rules;
    let arena = match &rules.arena {
        Rule::Auto => "Arena not used in the last 5 videos".to_string(),
        Rule::Fixed(v) => format!("Arena always {}", venue_name(v)),
    };
    let mood = match &rules.mood {
        Rule::Auto => "mood not used in the last 3".to_string(),
        Rule::Fixed(m) => format!("mood always {}", mood_name(m)),
    };
    let theme = match &rules.theme {
        Rule::Auto => "theme from the pair's recommended, not this week's".to_string(),
        Rule::Fixed(t) => format!("theme always {}", theme_name(vm, t)),
    };
    let intro = if vm.settings.rematch_text {
        "REMATCH intro on rematches"
    } else {
        "Settings' intro card"
    };
    let post = posting_words(rules.post);
    format!("{arena} · {mood} · {theme} · {intro} · {post}")
}

/// The posting rule in words: "Posting days one a day at 6 PM".
fn posting_words(rule: PostRule) -> String {
    let every = if rule.every >= 2 {
        "every other day"
    } else {
        "one a day"
    };
    format!("posting days {every} at {}", hour_words(rule.hour))
}

/// A theme's shown name (its id when the roster lacks it).
fn theme_name(vm: &ViewModel, id: &str) -> String {
    vm.roster
        .as_ref()
        .and_then(|r| r.themes.iter().find(|t| t.name == id))
        .map_or_else(|| id.to_string(), |t| t.display.clone())
}

/// The columns of the run plan, as shares of its width.
const COLUMNS: [f32; 7] = [0.22, 0.07, 0.17, 0.15, 0.15, 0.12, 0.12];

fn run_plan(ui: &mut Ui, vm: &ViewModel, width: f32, out: &mut Vec<Action>) {
    let plan = &vm.autopilot.plan;
    let pairs = plan.pairs();
    let [bar_fights, stage_dives] =
        [Game::BarFight, Game::StageDive].map(|game| plan.shows.iter().any(|show| show.game == game));
    heading(
        ui,
        "Run plan",
        &format!(
            "{} · from your house rules",
            wording::plural(pairs.len() as u64, "pair", "pairs")
        ),
    );
    // the house rules
    boxed(ui, width, 10.0, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            plain(ui, RichText::new("House rules").font(strong()).color(TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (label, open) = if plan.editing_rules {
                    ("Close rules", false)
                } else {
                    ("Edit rules", true)
                };
                if buttons::boxed(ui, label).clicked() {
                    push(out, AutopilotAction::EditRules(open));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    muted(ui, rules_line(vm));
                });
            });
        });
        if plan.editing_rules {
            ui.add_space(6.0);
            rules_table(ui, vm, out);
            if bar_fights || stage_dives {
                muted(ui, RULES_ARE_BOXINGS);
            }
        }
    });
    if pairs.is_empty() {
        muted(ui, NOTHING_TICKED);
        return;
    }
    let edges: Vec<f32> = COLUMNS
        .iter()
        .scan(0.0, |x, w| {
            let at = *x;
            *x += w * width;
            Some(at)
        })
        .collect();
    let col_w = |i: usize| COLUMNS[i] * width;
    boxed(ui, width, 0.0, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // the header
        let (head, _) = ui.allocate_exact_size(vec2(width - 2.0, 34.0), Sense::hover());
        divider(ui, head);
        let saves = [(3usize, CellKind::Arena), (4, CellKind::Mood), (5, CellKind::Theme)];
        // (two columns are a Bar Fight's team and page, or a Stage Dive's kind of fight and stage, once the plan has one)
        let [arena, mood] = match (bar_fights, stage_dives) {
            (false, false) => ["Arena", "Mood"],
            (true, false) => ["Arena or team", "Mood or page"],
            (false, true) => ["Arena or fight", "Mood or stage"],
            (true, true) => ["Arena, team or fight", "Mood, page or stage"],
        };
        for (i, word) in ["Pair", "Title card", arena, mood, "Theme", "Tempo", "Intro"]
            .iter()
            .enumerate()
        {
            let cell = Rect::from_min_size(head.min + vec2(edges[i] + 14.0, 0.0), vec2(col_w(i) - 14.0, 34.0));
            let mut c = ui.new_child(
                UiBuilder::new()
                    .max_rect(cell)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            c.spacing_mut().item_spacing.x = 6.0;
            muted(&mut c, *word);
            if let Some((_, kind)) = saves.iter().find(|(col, _)| *col == i + 1)
                && plan.edited.contains(kind)
            {
                let plural = match kind {
                    CellKind::Arena => "arenas",
                    CellKind::Mood => "moods",
                    CellKind::Theme => "themes",
                };
                if buttons::boxed_named(&mut c, "Save to the rules", &format!("Save {plural} to the rules")).clicked() {
                    push(out, AutopilotAction::SaveCell(*kind));
                }
            }
        }
        for (i, pair) in pairs.iter().enumerate() {
            let Some(show) = plan.shows.get(i) else {
                continue;
            };
            let kind = pair.request.and_then(|r| vm.requests.rows.get(r)).map(|r| r.kind);
            let (rect, _) = ui.allocate_exact_size(vec2(width - 2.0, PLAN_ROW_H), Sense::hover());
            if i + 1 < pairs.len() {
                divider(ui, rect);
            }
            let cell = |k: usize| {
                Rect::from_min_size(rect.min + vec2(edges[k] + 14.0, 0.0), vec2(col_w(k) - 20.0, PLAN_ROW_H))
            };
            let mut child = |k: usize| {
                ui.new_child(
                    UiBuilder::new()
                        .id_salt(("run plan", i, k))
                        .max_rect(cell(k))
                        .layout(Layout::left_to_right(Align::Center)),
                )
            };
            plan_row(vm, i, &pair.fighters, kind, show, &mut child, out);
        }
    });
    let note = match (bar_fights, stage_dives) {
        (true, _) => MENUS_NOTE_BAR,
        (false, true) => MENUS_NOTE_DIVE,
        (false, false) => MENUS_NOTE,
    };
    muted(ui, note);
}

/// One pair of the run plan, its cells drawn into the children `child(k)` makes for column `k`.
fn plan_row(
    vm: &ViewModel,
    i: usize,
    fighters: &[String; 2],
    kind: Option<RequestKind>,
    show: &PairShow,
    child: &mut dyn FnMut(usize) -> Ui,
    out: &mut Vec<Action>,
) {
    let title = wording::pair(fighters);
    let mut c = child(0);
    let r = c.max_rect();
    let lines = Rect::from_min_size(egui::pos2(r.min.x, r.center().y - 24.0), vec2(r.width(), 48.0));
    let words = match (kind, show.rematch) {
        (_, true) | (Some(RequestKind::Rematch), _) => "Rematch",
        (Some(_), false) => "New",
        (None, false) => "Added by you",
    };
    let words = match show.game {
        Game::Boxing => words.to_string(),
        Game::BarFight | Game::StageDive => format!("{words} · {}", game_name(show.game)),
    };
    two_lines(
        &mut c,
        lines,
        |ui| {
            fighter_bar(ui, colour(vm, &fighters[0]), 14.0);
            plain(ui, RichText::new(&title).font(body()).color(TEXT));
            fighter_bar(ui, colour(vm, &fighters[1]), 14.0);
        },
        |ui| {
            muted(ui, words);
        },
    );
    let mut c = child(1);
    let key = card_key(fighters, show);
    title_card(
        &mut c,
        vm.autopilot.cards.get(&key),
        key,
        CARD_THUMB,
        &format!("Title card of {title}"),
    );
    // a Bar Fight has its team and its page, and a Stage Dive its kind of fight and its stage, where boxing has these two
    match (show.game, &show.dive) {
        (Game::Boxing, _) => arena_and_mood(i, &title, show, child, out),
        (Game::BarFight, _) => team_and_page(i, &title, show, child, out),
        (Game::StageDive, Some(chip)) => {
            fight_kind(fighters, &title, chip, &mut child(2), out);
            fight_stage(vm, fighters, &title, chip, &mut child(3), out);
        }
        (Game::StageDive, None) => {
            for k in [2, 3] {
                plain(&mut child(k), RichText::new("—").font(body()).color(MUTED));
            }
        }
    }
    let mut c = child(4);
    let w = c.available_width().min(170.0);
    let mut ids: Vec<String> = vm
        .roster
        .as_ref()
        .map(|r| r.themes_for(fighters).iter().map(|t| t.name.clone()).collect())
        .unwrap_or_default();
    if !ids.contains(&show.theme) {
        ids.insert(0, show.theme.clone());
    }
    let names: Vec<String> = ids.iter().map(|t| theme_name(vm, t)).collect();
    let at = ids.iter().position(|t| *t == show.theme).unwrap_or(0);
    if let Some(k) = buttons::dropdown(&mut c, &format!("Theme for {title}"), &names, at, w)
        && k != at
    {
        push(
            out,
            AutopilotAction::SetCell {
                pair: i,
                cell: Cell::Theme(ids[k].clone()),
            },
        );
    }
    let mut c = child(5);
    // the row's own game's tempo (a Bar Fight's 25 bars are played at 26), a Bar Fight's as the desk writes it
    let bpm = game_tempo(show.game, show.bars);
    let tempo = match show.game {
        Game::Boxing | Game::StageDive => format!("{bpm:.2} bpm"),
        Game::BarFight => format!("{bpm:.0} bpm"),
    };
    plain(&mut c, RichText::new(tempo).font(value()).color(TEXT));
    let mut c = child(6);
    // (a Bar Fight's line-up card always says VS)
    if show.game == Game::Boxing && show.rematch && vm.settings.rematch_text {
        tag(&mut c, "REMATCH");
    } else {
        plain(&mut c, RichText::new("Standard").font(body()).color(MUTED));
    }
}

/// The kind of fight a Stage Dive pair's video is ("Teams 3 v 3"), to choose.
fn fight_kind(fighters: &[String; 2], title: &str, chip: &MatchChip, c: &mut Ui, out: &mut Vec<Action>) {
    let names: Vec<String> = Kind::ALL.iter().map(|&kind| of_kind(kind).words()).collect();
    let chosen = Kind::ALL.iter().position(|&k| k == chip.kind).unwrap_or(0);
    let w = c.available_width().min(200.0);
    if let Some(i) = buttons::dropdown(c, &format!("Kind of fight for {title}"), &names, chosen, w)
        && i != chosen
    {
        let fighters = fighters.clone();
        push(
            out,
            AutopilotAction::SetMatchKind {
                fighters,
                kind: Kind::ALL[i],
            },
        );
    }
}

/// A new match of `kind`, as the autopilot makes them.
fn of_kind(kind: Kind) -> DiveDraft {
    DiveDraft {
        kind,
        ..DiveDraft::default()
    }
}

/// The first line of a pair's stages: the app chooses.
const ANY_STAGE: &str = "Any stage that fits";

/// The stage a Stage Dive pair's video is on, to choose: any that fits (the one the app rolled shows as "Any: The pit"), a
/// ready one or one of the user's own; those too small for its fight are greyed out.
fn fight_stage(
    vm: &ViewModel,
    fighters: &[String; 2],
    title: &str,
    chip: &MatchChip,
    c: &mut Ui,
    out: &mut Vec<Action>,
) {
    let own = vm.stages.stages.iter().cloned().map(StageChoice::Own);
    let stages: Vec<StageChoice> = MENU
        .iter()
        .map(|&(key, _)| StageChoice::of_key(key))
        .chain(own)
        .collect();
    let heads = of_kind(chip.kind).heads();
    let items: Vec<(String, bool)> = std::iter::once((ANY_STAGE.to_string(), true))
        .chain(stages.iter().map(|s| (s.name().to_string(), s.takes(heads))))
        .collect();
    let (value, chosen) = if chip.any {
        (format!("Any: {}", chip.stage.name()), 0)
    } else {
        let at = stages.iter().position(|s| *s == chip.stage);
        (chip.stage.name().to_string(), at.map_or(usize::MAX, |i| i + 1))
    };
    let w = c.available_width().min(200.0);
    if let Some(i) = buttons::dropdown_greyed(c, &format!("Stage for {title}"), &value, &items, chosen, w)
        && i != chosen
    {
        let fighters = fighters.clone();
        let stage = i.checked_sub(1).map(|i| stages[i].clone());
        push(out, AutopilotAction::SetMatchStage { fighters, stage });
    }
}

/// A boxing pair's Arena and Mood menus, in the children `child(2)` and `child(3)` (the Mood held back outside the
/// Main Event).
fn arena_and_mood(i: usize, title: &str, show: &PairShow, child: &mut dyn FnMut(usize) -> Ui, out: &mut Vec<Action>) {
    let mut c = child(2);
    let w = c.available_width().min(200.0);
    let venues: Vec<String> = VENUES_SHOWN.iter().map(|i| VENUE_NAMES[*i].to_string()).collect();
    let at = VENUES_SHOWN.iter().position(|i| VENUES[*i] == show.venue).unwrap_or(1);
    if let Some(k) = buttons::dropdown(&mut c, &format!("Arena for {title}"), &venues, at, w)
        && k != at
    {
        push(
            out,
            AutopilotAction::SetCell {
                pair: i,
                cell: Cell::Arena(VENUES[VENUES_SHOWN[k]].to_string()),
            },
        );
    }
    let mut c = child(3);
    let w = c.available_width().min(170.0);
    let name = format!("Mood for {title}");
    let own = venue_moods(&show.venue);
    if !own.is_empty() {
        let moods: Vec<String> = own.iter().map(|m| mood_name(m)).collect();
        let at = own.iter().position(|m| *m == show.mood).unwrap_or(0);
        if let Some(k) = buttons::dropdown(&mut c, &name, &moods, at, w)
            && k != at
        {
            push(
                out,
                AutopilotAction::SetCell {
                    pair: i,
                    cell: Cell::Mood(own[k].to_string()),
                },
            );
        }
    } else {
        buttons::dropdown_disabled(&mut c, &name, &mood_name(&show.mood), w, NO_MOODS);
    }
}

/// A Bar Fight's Team and Cover menus, in the children `child(2)` and `child(3)`, where a boxing pair has its Arena and
/// Mood: its balls a side, and its page's cover in quarters (and what it has, when that is none of them).
fn team_and_page(i: usize, title: &str, show: &PairShow, child: &mut dyn FnMut(usize) -> Ui, out: &mut Vec<Action>) {
    let mut c = child(2);
    let w = c.available_width().min(200.0);
    let teams: Vec<u8> = (BALLS.0..=BALLS.1).collect();
    let words: Vec<String> = teams.iter().map(|n| format!("{n} a side")).collect();
    let at = teams.iter().position(|&n| n == show.bar.balls).unwrap_or(0);
    if let Some(k) = buttons::dropdown(&mut c, &format!("Team for {title}"), &words, at, w)
        && k != at
    {
        let cell = Cell::Team(teams[k]);
        push(out, AutopilotAction::SetCell { pair: i, cell });
    }
    let mut c = child(3);
    let w = c.available_width().min(170.0);
    let mut covers = COVERS.to_vec();
    if !covers.contains(&show.bar.cover) {
        covers.push(show.bar.cover);
        covers.sort_by(f64::total_cmp);
    }
    let words: Vec<String> = covers
        .iter()
        .map(|&c| format!("Cover {}", wording::percent(c)))
        .collect();
    let at = covers.iter().position(|&c| c == show.bar.cover).unwrap_or(0);
    if let Some(k) = buttons::dropdown(&mut c, &format!("Cover for {title}"), &words, at, w)
        && k != at
    {
        let cell = Cell::Cover(covers[k]);
        push(out, AutopilotAction::SetCell { pair: i, cell });
    }
}

/// The house rules table: each part of the show, its rule, and what it can be instead.
fn rules_table(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let rules = &vm.autopilot.book.rules;
    let label_w = 150.0;
    let row = |ui: &mut Ui, part: &str, add: &mut dyn FnMut(&mut Ui)| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (rect, _) = ui.allocate_exact_size(vec2(label_w, 26.0), Sense::hover());
            let mut c = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            plain(&mut c, RichText::new(part).font(strong()).color(TEXT));
            add(ui);
        });
    };
    let menu_w = 380.0;
    row(ui, "Arena", &mut |ui| {
        let mut options =
            vec!["Auto: one not used in your last 5 videos (Main Event when every arena was)".to_string()];
        options.extend(VENUES_SHOWN.iter().map(|i| VENUE_NAMES[*i].to_string()));
        let at = match &rules.arena {
            Rule::Auto => 0,
            Rule::Fixed(v) => VENUES_SHOWN.iter().position(|i| VENUES[*i] == v).map_or(0, |k| k + 1),
        };
        if let Some(k) = buttons::dropdown(ui, "Arena rule", &options, at, menu_w)
            && k != at
        {
            let rule = if k == 0 {
                Rule::Auto
            } else {
                Rule::Fixed(VENUES[VENUES_SHOWN[k - 1]].to_string())
            };
            push(
                out,
                AutopilotAction::SetRule {
                    kind: CellKind::Arena,
                    rule,
                },
            );
        }
    });
    row(ui, "Mood", &mut |ui| {
        let mut options = vec!["Auto: one the arena has, not used in your last 3 videos with a mood".to_string()];
        options.extend(MOOD_NAMES.iter().map(|s| s.to_string()));
        let at = match &rules.mood {
            Rule::Auto => 0,
            Rule::Fixed(m) => VENUE_MOODS.iter().position(|w| w == m).map_or(0, |k| k + 1),
        };
        if let Some(k) = buttons::dropdown(ui, "Mood rule", &options, at, menu_w)
            && k != at
        {
            let rule = if k == 0 {
                Rule::Auto
            } else {
                Rule::Fixed(VENUE_MOODS[k - 1].to_string())
            };
            push(
                out,
                AutopilotAction::SetRule {
                    kind: CellKind::Mood,
                    rule,
                },
            );
        }
    });
    row(ui, "Theme", &mut |ui| {
        let themes: Vec<(String, String)> = vm
            .roster
            .as_ref()
            .map(|r| r.themes.iter().map(|t| (t.name.clone(), t.display.clone())).collect())
            .unwrap_or_default();
        let mut options = vec!["Auto: the pair's best recommended theme not used in the last 7 days".to_string()];
        options.extend(themes.iter().map(|t| t.1.clone()));
        let at = match &rules.theme {
            Rule::Auto => 0,
            Rule::Fixed(t) => themes.iter().position(|w| w.0 == *t).map_or(0, |k| k + 1),
        };
        if let Some(k) = buttons::dropdown(ui, "Theme rule", &options, at, menu_w)
            && k != at
        {
            let rule = if k == 0 {
                Rule::Auto
            } else {
                Rule::Fixed(themes[k - 1].0.clone())
            };
            push(
                out,
                AutopilotAction::SetRule {
                    kind: CellKind::Theme,
                    rule,
                },
            );
        }
    });
    for (part, words) in [
        (
            "Tempo",
            "The theme's recommended tempo for the pair. Not a rule: it follows the theme.",
        ),
        (
            "Intro",
            "Settings' intro card, with REMATCH on rematches when that switch is on. Set in Settings, as today.",
        ),
        ("Captions", "Written by the app, as on the desk. Not a rule."),
    ] {
        row(ui, part, &mut |ui| {
            muted(ui, words);
        });
    }
    row(ui, "Posting day", &mut |ui| {
        let post = rules.post;
        let hours: Vec<String> = (0..24u8).map(hour_words).collect();
        let at = usize::from(post.hour.min(23));
        if let Some(k) = buttons::dropdown(ui, "Posting hour", &hours, at, 90.0)
            && k != at
        {
            push(
                out,
                AutopilotAction::SetPostRule(PostRule {
                    hour: k as u8,
                    every: post.every,
                }),
            );
        }
        let other = post.every >= 2;
        if buttons::switch(ui, "Every other day", other).clicked() {
            push(
                out,
                AutopilotAction::SetPostRule(PostRule {
                    hour: post.hour,
                    every: if other { 1 } else { 2 },
                }),
            );
        }
        muted(ui, "From today, skipping days that already have a video.");
    });
}

// ---------------------------------------------------------------------------------------------------------------
// Running
// ---------------------------------------------------------------------------------------------------------------

/// Where one of a pair's four steps is.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Done,
    Now,
    Todo,
}

/// A run pair's four steps (Balance, Search, Stories, Ready to watch), each with its words. Ready to watch is done
/// once the wall's takes of the pair have come (`takes`, from `vm.review.takes`) or the pair is past the wall.
fn steps(pair: &RunPair, takes: Option<&PairTakes>) -> Option<[(&'static str, Step, String); 4]> {
    let names = ["Balance", "Search", "Stories", "Ready to watch"];
    let todo = |k: usize| (names[k], Step::Todo, String::new());
    let found = pair.order.len();
    Some(match &pair.stage {
        Stage::Waiting => [todo(0), todo(1), todo(2), todo(3)],
        Stage::Balancing { done, total } => [
            (names[0], Step::Now, format!("{done} of {total}")),
            todo(1),
            todo(2),
            todo(3),
        ],
        Stage::Searching { fits, .. } => [
            (names[0], Step::Done, String::new()),
            (names[1], Step::Now, format!("{fits} fit")),
            todo(2),
            todo(3),
        ],
        Stage::NoFit { .. } | Stage::Failed { .. } => return None,
        Stage::OnWall | Stage::Skipped => [
            (names[0], Step::Done, String::new()),
            (names[1], Step::Done, format!("{found} fit")),
            (names[2], Step::Done, format!("{} picked", found.min(3))),
            match takes {
                Some(t) if t.come >= t.asked => (names[3], Step::Done, "done".to_string()),
                Some(_) => (names[3], Step::Now, "being made ready".to_string()),
                None => (names[3], Step::Todo, "waits its turn".to_string()),
            },
        ],
        _ => [
            (names[0], Step::Done, String::new()),
            (names[1], Step::Done, format!("{found} fit")),
            (names[2], Step::Done, format!("{} picked", found.min(3))),
            (names[3], Step::Done, "done".to_string()),
        ],
    })
}

/// A run pair's stage past its steps, in words; none while it is being found.
pub fn stage_words(stage: &Stage) -> Option<String> {
    Some(match stage {
        Stage::Waiting | Stage::Balancing { .. } | Stage::Searching { .. } => return None,
        Stage::OnWall => "On the wall".to_string(),
        Stage::Skipped => "Skipped for now".to_string(),
        Stage::Picked { seed } => format!("Picked seed {seed}"),
        Stage::Queued { .. } => "In the queue".to_string(),
        Stage::Rendering { .. } => "Rendering".to_string(),
        Stage::Done { .. } => "Done".to_string(),
        Stage::NoFit { reason } | Stage::Failed { reason } => reason.clone(),
    })
}

/// When the run's videos render, in words.
pub fn renders_words(when: &When) -> String {
    match *when {
        When::Now => "Renders now: each pick joins the queue at once.".to_string(),
        When::Idle => "Renders when the PC is idle: each video waits for 10 minutes with no mouse or keys.".to_string(),
        When::Tonight { hour, minute } => format!(
            "Renders tonight at {}: each video waits in the queue until then.",
            clock_words(hour, minute)
        ),
    }
}

fn found(pair: &RunPair) -> bool {
    !matches!(
        pair.stage,
        Stage::Waiting | Stage::Balancing { .. } | Stage::Searching { .. }
    )
}

fn running(ui: &mut Ui, vm: &ViewModel, run: &Run, out: &mut Vec<Action>) {
    let width = ui.available_width();
    let done = run.pairs.iter().filter(|p| found(p)).count();
    let total = run.pairs.len();
    heading(
        ui,
        "Running",
        &format!(
            "started {} · {done} of {} found",
            clock_at(run.started),
            wording::plural(total as u64, "pair", "pairs")
        ),
    );
    buttons::progress(
        ui,
        "Pairs found",
        if total == 0 { 0.0 } else { done as f32 / total as f32 },
        width,
    );
    ui.add_space(4.0);
    boxed(ui, width, 0.0, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let w = ui.available_width();
        for (i, pair) in run.pairs.iter().enumerate() {
            let title = wording::pair(&pair.fighters);
            let (rect, response) = ui.allocate_exact_size(vec2(w, ROW_H + 8.0), Sense::hover());
            if i + 1 < run.pairs.len() {
                divider(ui, rect);
            }
            let steps = steps(pair, vm.review.takes.get(&i));
            let stage = stage_words(&pair.stage);
            let mut said: Vec<String> = steps
                .iter()
                .flatten()
                .map(|(name, step, detail)| match (detail.is_empty(), step) {
                    (false, _) => format!("{name} {detail}"),
                    (true, Step::Done) => format!("{name} done"),
                    (true, Step::Now) => format!("{name} now"),
                    (true, Step::Todo) => format!("{name} to do"),
                })
                .collect();
            if steps.is_none()
                && let Some(s) = &stage
            {
                said.push(s.clone());
            }
            let mut name = format!("{}{title}: {}", game_prefix(pair.show.game), said.join(" · "));
            if steps.is_some()
                && let Some(s) = &stage
            {
                name = format!("{name} · {s}");
            }
            response.widget_info(|| WidgetInfo::labeled(Role::Row, true, &name));
            let inner = rect.shrink2(vec2(14.0, 0.0));
            let first_w = (inner.width() * 0.24).max(220.0);
            let mut c = ui.new_child(
                UiBuilder::new()
                    .id_salt(("running", i))
                    .max_rect(Rect::from_min_size(inner.min, vec2(first_w, inner.height())))
                    .layout(Layout::left_to_right(Align::Center)),
            );
            barred_title(&mut c, vm, &pair.fighters, &title, body());
            if pair.show.game != Game::Boxing {
                plain(
                    &mut c,
                    RichText::new(game_name(pair.show.game)).font(small()).color(MUTED),
                );
            }
            let step_w = ((inner.width() - first_w) / 5.0).floor();
            match &steps {
                Some(steps) => {
                    for (k, (name, step, detail)) in steps.iter().enumerate() {
                        let cell = Rect::from_min_size(
                            inner.min + vec2(first_w + k as f32 * step_w, 0.0),
                            vec2(step_w - 8.0, inner.height()),
                        );
                        let mut c = ui.new_child(
                            UiBuilder::new()
                                .id_salt(("step", i, k))
                                .max_rect(cell)
                                .layout(Layout::left_to_right(Align::Center)),
                        );
                        c.spacing_mut().item_spacing.x = 6.0;
                        let (icon, words) = match step {
                            Step::Done => (Icon::Done, TEXT),
                            Step::Now => (Icon::Now, TEXT),
                            Step::Todo => (Icon::Todo, FAINT),
                        };
                        let (r, _) = c.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        icons::paint(c.painter(), r, icon, words);
                        plain(&mut c, RichText::new(*name).font(body()).color(words));
                        if !detail.is_empty() {
                            muted(&mut c, detail.as_str());
                        }
                    }
                    if let Some(s) = &stage {
                        let cell = Rect::from_min_size(
                            inner.min + vec2(first_w + 4.0 * step_w, 0.0),
                            vec2(step_w, inner.height()),
                        );
                        let mut c = ui.new_child(
                            UiBuilder::new()
                                .id_salt(("stage", i))
                                .max_rect(cell)
                                .layout(Layout::left_to_right(Align::Center)),
                        );
                        plain(&mut c, RichText::new(s).font(strong()).color(TEXT));
                    }
                }
                None => {
                    let cell = Rect::from_min_max(inner.min + vec2(first_w, 0.0), inner.max);
                    let mut c = ui.new_child(
                        UiBuilder::new()
                            .id_salt(("reason", i))
                            .max_rect(cell)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    plain(
                        &mut c,
                        RichText::new(stage.unwrap_or_default()).font(body()).color(MUTED),
                    );
                }
            }
        }
    });
    ui.add_space(8.0);
    plain(ui, RichText::new(renders_words(&run.when)).font(body()).color(TEXT));
    if run.keeps_awake() {
        muted(
            ui,
            "The PC is kept awake while the run finds or renders; the screen can still turn off.",
        );
    }
    let picks = if run.trust.picks() {
        "The run picks the best story of each pair itself."
    } else {
        "Pick each pair's fight on the review wall while the rest are found."
    };
    muted(ui, picks);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let waiting = run.waiting();
        if waiting > 0 && super::desk::keyed(ui, "Review", Some(waiting), None, false).clicked() {
            out.push(Action::Go(View::Review));
        }
        if run.phase() == Phase::Finding && buttons::boxed(ui, "Stop the run").clicked() {
            push(out, AutopilotAction::Stop);
        }
    });
}

// ---------------------------------------------------------------------------------------------------------------
// The summary
// ---------------------------------------------------------------------------------------------------------------

/// The history's row for a run pair's video.
fn video_of<'a>(vm: &'a ViewModel, run: &Run, pair: &RunPair) -> Option<&'a FightRecord> {
    let rows = vm.history.newest_first();
    let folder = match &pair.stage {
        Stage::Done { folder, .. } => Some(folder),
        _ => None,
    };
    rows.iter()
        .find(|r| folder.is_some() && r.video.as_ref().and_then(|v| v.folder.as_ref()) == folder)
        .or_else(|| {
            rows.iter()
                .find(|r| r.fighters == pair.fighters && r.video.as_ref().is_some_and(|v| v.run == Some(run.id)))
        })
        .copied()
}

fn summary(ui: &mut Ui, vm: &ViewModel, run: &Run, out: &mut Vec<Action>) {
    let width = ui.available_width();
    let videos: Vec<usize> = (0..run.pairs.len())
        .filter(|&i| matches!(run.pairs[i].stage, Stage::Done { .. }))
        .collect();
    let failed: Vec<usize> = (0..run.pairs.len())
        .filter(|&i| matches!(run.pairs[i].stage, Stage::NoFit { .. } | Stage::Failed { .. }))
        .collect();
    let on_wall: Vec<usize> = (0..run.pairs.len())
        .filter(|&i| matches!(run.pairs[i].stage, Stage::OnWall | Stage::Skipped))
        .collect();
    let things = failed.len() + on_wall.len();
    heading(
        ui,
        "The run is done",
        &format!(
            "{} made, {} for you",
            wording::plural(videos.len() as u64, "video", "videos"),
            wording::plural(things as u64, "thing", "things")
        ),
    );
    let today = day_at(super::requests::now(ui.ctx()));
    let card_w = ((width - 2.0 * 16.0) / 3.0).floor();
    for chunk in videos.chunks(3) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for &i in chunk {
                ui.allocate_ui_with_layout(vec2(card_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    video_card(ui, vm, run, i, card_w, today, out);
                });
            }
        });
    }
    if things > 0 {
        ui.add_space(8.0);
        boxed(ui, width, 14.0, |ui| {
            plain(
                ui,
                RichText::new(format!("{} for you", wording::plural(things as u64, "thing", "things")))
                    .font(strong())
                    .color(TEXT),
            );
            for &i in &failed {
                let pair = &run.pairs[i];
                let title = wording::pair(&pair.fighters);
                ui.horizontal(|ui| {
                    plain(ui, RichText::new(&title).font(body()).color(TEXT));
                    let reason = stage_words(&pair.stage).unwrap_or_default();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if matches!(pair.stage, Stage::NoFit { .. }) && buttons::boxed(ui, "Make it anyway").clicked() {
                            push(out, AutopilotAction::Anyway(i));
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            muted(ui, reason);
                        });
                    });
                });
                if let Some((side, share)) = pair.uneven {
                    let names = pair_names(&pair.fighters);
                    muted(
                        ui,
                        format!(
                            "Uneven: {} wins {}% at best. Make it anyway finds it again with 1 lead change allowed.",
                            names[side.min(1)],
                            (share * 100.0).round()
                        ),
                    );
                }
            }
            for &i in &on_wall {
                let pair = &run.pairs[i];
                let title = wording::pair(&pair.fighters);
                ui.horizontal(|ui| {
                    plain(ui, RichText::new("Still on the wall").font(body()).color(TEXT));
                    muted(ui, title);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if buttons::boxed(ui, "Review").clicked() {
                            out.push(Action::Go(View::Review));
                        }
                    });
                });
            }
        });
    }
    ui.add_space(8.0);
    let third = ((width - 2.0 * 16.0) / 3.0).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.allocate_ui_with_layout(vec2(third * 2.0 + 16.0, 0.0), Layout::top_down(Align::Min), |ui| {
            boxed(ui, third * 2.0 + 16.0, 14.0, |ui| {
                plain(ui, RichText::new("Requests answered").font(strong()).color(TEXT));
                let mut any = false;
                for &i in &videos {
                    let pair = &run.pairs[i];
                    let Some(link) = &pair.request else {
                        continue;
                    };
                    any = true;
                    let posted = video_of(vm, run, pair).is_some_and(|r| r.uploaded);
                    let state = if posted { "Posted" } else { "Made" };
                    let words = format!(
                        "{} · {} · {state}",
                        wording::pair(&pair.fighters),
                        wording::plural(u64::from(link.people), "person", "people")
                    );
                    plain(ui, RichText::new(words).font(body()).color(TEXT));
                }
                let note = if any {
                    "Each is marked done when you tick its video Uploaded."
                } else {
                    "No video of this run answers a request."
                };
                muted(ui, note);
            });
        });
        ui.allocate_ui_with_layout(vec2(third, 0.0), Layout::top_down(Align::Min), |ui| {
            boxed(ui, third, 14.0, |ui| {
                plain(ui, RichText::new("Next run").font(strong()).color(TEXT));
                let usual = &vm.autopilot.book.usual;
                let words = match usual.self_start {
                    SelfStart::Off => "Nothing starts by itself.".to_string(),
                    s => format!(
                        "{}: the next {} fair requests, by your usual run.",
                        s.words(),
                        usual.count
                    ),
                };
                wrapped(ui, RichText::new(words).font(small()).color(MUTED));
                if let Some(line) = waiting_line(run.waiting()) {
                    wrapped(ui, RichText::new(line).font(small()).color(TEXT));
                }
                if buttons::boxed(ui, "Plan the next run").clicked() {
                    push(out, AutopilotAction::PlanNext);
                }
            });
        });
    });
}

/// What Plan the next run leaves out, when pairs still wait on the wall (picked or skipped not yet): "2 pairs still
/// wait on the wall. Planning the next run leaves them out."
fn waiting_line(waiting: usize) -> Option<String> {
    match waiting {
        0 => None,
        1 => Some("1 pair still waits on the wall. Planning the next run leaves it out.".to_string()),
        n => Some(format!(
            "{} still wait on the wall. Planning the next run leaves them out.",
            wording::plural(n as u64, "pair", "pairs")
        )),
    }
}

/// One video of the summary: its title card, title, story, what the checks fixed, Play and Show file, its day.
fn video_card(ui: &mut Ui, vm: &ViewModel, run: &Run, i: usize, width: f32, today: NaiveDate, out: &mut Vec<Action>) {
    let pair = &run.pairs[i];
    let title = wording::pair(&pair.fighters);
    let names = pair_names(&pair.fighters);
    let record = video_of(vm, run, pair);
    boxed(ui, width, 14.0, |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let key = card_key(&pair.fighters, &pair.show);
            let size = if width < 420.0 { CARD * 0.75 } else { CARD };
            title_card(
                ui,
                vm.autopilot.cards.get(&key),
                key,
                size,
                &format!("Title card of {title}"),
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                barred_title(ui, vm, &pair.fighters, &title, strong());
                if let Some(r) = record {
                    // (in a Stage Dive somebody else than the pair can win)
                    let winner = r.winner.as_ref().and_then(|w| {
                        let name = match pair.fighters.iter().position(|f| f == w) {
                            Some(k) => names[k].clone(),
                            None if r.game() == Game::StageDive => wording::display_name(w),
                            None => return None,
                        };
                        Some(match r.balls() {
                            1 => format!("{name} wins"),
                            balls => format!("{} win", wording::team(&name, balls)),
                        })
                    });
                    let hp = r.video.as_ref().and_then(|v| v.winner_hp);
                    let seed = r.seed.map(|s| format!("Seed {s}")).unwrap_or_default();
                    let mut story = format!("{}{seed}", game_prefix(r.game()));
                    if let (Some(wins), Some(hp)) = (winner, hp) {
                        story = format!("{story} · {wins} by {} HP", hp.max(0.0).round());
                    }
                    muted(ui, story);
                }
                let picked = if run.trust.picks() {
                    "Picked by the run: the best story"
                } else {
                    "Picked on the wall"
                };
                muted(ui, picked);
                if let Some(v) = record.and_then(|r| r.video.as_ref())
                    && !v.tags.is_empty()
                {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for t in &v.tags {
                            tag(ui, t);
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    icons::paint(ui.painter(), r, Icon::Done, TEXT);
                    plain(ui, RichText::new("All checks ran").font(small()).color(TEXT));
                });
                if pair.fixed.is_empty() {
                    muted(ui, "No fixes needed");
                }
                for f in &pair.fixed {
                    wrapped(ui, RichText::new(f).font(small()).color(MUTED));
                }
                if let Some(day) = pair
                    .post_day
                    .or_else(|| record.and_then(|r| r.video.as_ref()?.post_day))
                {
                    let words = post_words(day, vm.autopilot.book.rules.post.hour, today);
                    plain(ui, RichText::new(words).font(body()).color(TEXT));
                }
                ui.horizontal(|ui| {
                    if buttons::boxed(ui, "Play").clicked() {
                        push(out, AutopilotAction::PlayVideo(i));
                    }
                    if buttons::boxed(ui, "Show file").clicked() {
                        push(out, AutopilotAction::ShowVideo(i));
                    }
                });
            });
        });
    });
}
