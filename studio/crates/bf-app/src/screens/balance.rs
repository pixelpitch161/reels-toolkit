//! The Balance row's More panel: one column 780 wide, centred, 28 above and below, at least 12 at its sides, 22 between
//! its four blocks. The
//! recipe's Balance row shows the first block too (`win_split`).
//!
//! 1. The win split: who wins how often, a bar split at the left fighter's share with marks at 40 and 60 %, and
//!    under it whether that is in range: "In range" between the marks, or "Flute wins too often" under the half it speaks
//!    of. While a balance runs the bar is a progress bar; with no numbers and nothing
//!    running it is a line saying what to do.
//! 2. The damage handicap: "Reset both to ×1.00", "Auto-balance" (or "Stop balancing" while one runs) and a slider
//!    and value field for each fighter. The sliders run from 0.05 to 3.00 in steps of 0.01 (a handicap above 3 pins
//!    the knob at the end); the value fields take 0.05 to 12.00. While a balance runs both rows and the reset wait.
//! 3. Four numbers: the typical K.O. (a Bar Fight's is a turn), lead changes, fights with no K.O. by 58 s (in a Bar
//!    Fight by its last turn), the share that fits the beat sheet.
//! 4. When the K.O. lands: 28 bars for the seconds 30 to 57, those inside the beat sheet's window lighter; in a Bar
//!    Fight which turn lands it, one bar a turn and one for the fights with none. The chart is 120 tall and gives up
//!    height, down to 60, when the panel is short.
//!
//! It is a pure function of the view model: it keeps nothing of its own beyond egui's widget memory (a value field
//! remembers that it was changed while it had the keyboard, so letting go of it releases the change once).

use egui::accesskit::Role;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Color32, FontId, Label, Layout, Painter, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};

use bf_barfight::time::{clock_of, ko_turns};
use bf_core::fightfile::Game;

use crate::model::balance::BalanceStats;
use crate::model::bar;
use crate::model::draft::Draft;
use crate::model::shortlist::ko_window;
use crate::state::{Action, ViewModel};
use crate::theme::{
    BAR_DIM, CONTROL_H, FAINT, LINE, LINE_SOFT, MUTED, RADIUS, TEXT, TEXT_STRONG, VALUE_W, body, large_fill, rgb,
    section, small, title, value,
};
use crate::widgets::buttons;
use crate::widgets::chips::fighter_bar;
use crate::widgets::fields::{self, Unit};
use crate::widgets::slider::bar_slider;
use crate::wording;

/// The win split bar's accessible name.
pub const WIN_SPLIT: &str = "Win split";
/// The histogram's accessible name.
pub const HISTOGRAM: &str = "K.O. times, second by second";
/// The progress bar's accessible name while a balance runs.
pub const PROGRESS: &str = "Balance progress";
/// What a number reads when there is none.
pub const NO_VALUE: &str = "–";
/// In place of the bar with no numbers and nothing running.
pub const NOT_MEASURED: &str = "Not measured yet. Auto-balance finds the handicap for you.";
/// In place of the bar in a Bar Fight while its first numbers are on their way: 3,000 fights are played for them, as
/// Boxing's confirmation plays (`bf_story::BalanceOpts`).
pub const MEASURING: &str = "Measuring 3,000 fights";
/// Under the two rows, in Boxing and in a Bar Fight.
pub const NOTE: &str =
    "Damage is the only thing you can change here. Reach, timing and abilities stay exactly as each fighter was built.";
pub const BAR_NOTE: &str = "Damage is all you can change here. Every fighter keeps its shot and its three specials.";
/// The turn chart's accessible name.
pub const TURN_CHART: &str = "K.O.s, turn by turn";
/// What hovering the reset says while a balance runs.
pub const WAIT: &str = "Wait for the balance run to finish, or stop it.";
/// The reset button's label.
const RESET: &str = "Reset both to ×1.00";
/// The button that goes back to a kit pair's own handicap.
pub const USE_SERIES: &str = "Use the series' handicap";

/// The line under the handicap rows for a kit pair: "The series' handicap for this match-up: ×0.86 and ×1.00."
pub fn series_words(series: [f64; 2]) -> String {
    format!(
        "The series' handicap for this match-up: {} and {}.",
        wording::times(series[0]),
        wording::times(series[1])
    )
}

/// The column's width and the padding above and below it.
const COLUMN_W: f32 = 780.0;
const PAD_Y: f32 = 28.0;
/// The least room at the column's sides: a narrow panel's divider and scroll bar stay clear of the words.
const PAD_X: f32 = 12.0;
/// The gap between blocks.
const BLOCK_GAP: f32 = 22.0;
/// Heights: a line of `section` or `body`, of `small`, and of `title`.
const LINE_H: f32 = 18.0;
const SMALL_H: f32 = 16.0;
const TITLE_H: f32 = 24.0;
/// The win split: the gap under its row and under the bar, the bar, how far the marks reach past it.
const SPLIT_GAP: f32 = 8.0;
const BAR_H: f32 = 30.0;
const MARK_REACH: f32 = 4.0;
/// The bar's top edge in each fighter's full colour.
const EDGE_H: f32 = 2.0;
/// The win range's ends, as `BalanceStats::in_range()` has them, and where the bar marks them.
const WIN_RANGE: (f64, f64) = (0.40, 0.60);
const LOW: f32 = WIN_RANGE.0 as f32;
const HIGH: f32 = WIN_RANGE.1 as f32;
/// The handicap block: the padding under its top line, the gap between its rows, the fighter bar, the label column.
const HANDICAP_PAD: f32 = 16.0;
const ROW_GAP: f32 = 6.0;
const FIGHTER_BAR_H: f32 = 18.0;
const NAME_W: f32 = 120.0;
/// The gap between a label, its slider and its value; the gap between two small controls.
const GAP: f32 = 8.0;
const SMALL_GAP: f32 = 4.0;
/// The sliders' range and step, and the value fields' range.
const SLIDER_RANGE: (f64, f64) = (0.05, 3.0);
const SLIDER_STEP: f64 = 0.01;
const FIELD_RANGE: (f64, f64) = (0.05, 12.0);
/// The four numbers' box: cell padding (x, y), and room for a note of up to two lines (a quarter of 780 is too
/// narrow for "Most land between 44.2 and 56.9 s" on one).
const CELL_PAD: (f32, f32) = (12.0, 10.0);
const NOTE_ROWS: usize = 2;
const BOX_H: f32 = 2.0 * CELL_PAD.1 + SMALL_H + TITLE_H + NOTE_ROWS as f32 * SMALL_H;
/// The histogram: its tallest and shortest, the gap between bars, the first second and the bar count, the gap under
/// the title row and above the labels.
const HIST_MAX: f32 = 120.0;
const HIST_MIN: f32 = 60.0;
const HIST_GAP: f32 = 2.0;
const FIRST_SECOND: u32 = 30;
const BARS: usize = 28;
const AXIS_GAP: f32 = 4.0;

/// Each block's height, the histogram's excepted.
pub(crate) const SPLIT_BLOCK: f32 = LINE_H + SPLIT_GAP + BAR_H + SPLIT_GAP + SMALL_H;
const HANDICAP_BLOCK: f32 = 1.0 + HANDICAP_PAD + 3.0 * CONTROL_H + 2.0 * ROW_GAP + SMALL_H;
const KO_BLOCK_REST: f32 = LINE_H + SPLIT_GAP + 1.0 + AXIS_GAP + SMALL_H;
/// The series' handicap row under the note, on the desk's More: it has a row of its own, clear of the numbers (US1).
const SERIES_ROW: f32 = ROW_GAP + CONTROL_H;
/// Everything in the column but the histogram.
const FIXED_H: f32 = 2.0 * PAD_Y + SPLIT_BLOCK + HANDICAP_BLOCK + BOX_H + KO_BLOCK_REST + 3.0 * BLOCK_GAP;

/// The full controls, in one column: the win split, the handicap, the numbers and the K.O. times.
pub(crate) fn controls(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let area = ui.max_rect();
    let w = COLUMN_W.min(area.width() - 2.0 * PAD_X).max(0.0).floor();
    let left = (area.center().x - w / 2.0).round();
    // A kit pair's series line gets a row of its own in the handicap block, clear of the numbers (US1).
    let series = vm.series_handicap().is_some();
    let series_h = if series { SERIES_ROW } else { 0.0 };
    let hist_h = (area.height() - FIXED_H - series_h).clamp(HIST_MIN, HIST_MAX).floor();
    let column = Rect::from_min_max(
        pos2(left, area.min.y + PAD_Y),
        pos2(left + w, (area.max.y - PAD_Y).max(area.min.y + PAD_Y)),
    );
    let mut col = ui.new_child(UiBuilder::new().max_rect(column).layout(Layout::top_down(Align::Min)));
    col.spacing_mut().item_spacing = vec2(GAP, 0.0);
    let col = &mut col;
    let stats = vm.balance.stats.as_ref();

    win_split(&mut block(col, "win split", w, SPLIT_BLOCK), vm, w);
    col.add_space(BLOCK_GAP);
    handicap(&mut block(col, "handicap", w, HANDICAP_BLOCK + series_h), vm, w, out);
    col.add_space(BLOCK_GAP);
    let cells = match vm.draft.game {
        Game::Boxing | Game::StageDive => numbers(stats),
        Game::BarFight => bar_numbers(&vm.draft, stats),
    };
    number_box(&mut block(col, "numbers", w, BOX_H), cells, w);
    col.add_space(BLOCK_GAP);
    let ko = &mut block(col, "ko times", w, KO_BLOCK_REST + hist_h);
    match vm.draft.game {
        Game::Boxing | Game::StageDive => ko_times(ko, stats, w, hist_h),
        Game::BarFight => ko_by_turn_chart(ko, &vm.draft, stats, w, hist_h),
    }
}

/// The next `h` of the column, `w` wide, as a top-down `Ui` whose ids come from `salt` alone, so what one block
/// shows (numbers or none, a run or none) never changes the ids of the controls in another, and a drag goes on
/// when the numbers above it change.
fn block(col: &mut Ui, salt: &str, w: f32, h: f32) -> Ui {
    let rect = take(col, w, h);
    let id = col.scope_id().with(("balance", salt));
    let mut block = col.new_child(
        UiBuilder::new()
            .scope_id(id)
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    block.spacing_mut().item_spacing = vec2(GAP, 0.0);
    block
}

/// "About 1 fight in {n}" with n the fit rate's inverse, rounded; "None in this sample" for 0; the "no value"
/// wording for a rate that is not a finite number of at least 0.
pub fn one_in(fit_rate: f64) -> String {
    if !fit_rate.is_finite() || fit_rate < 0.0 {
        return NO_VALUE.to_string();
    }
    if fit_rate == 0.0 {
        return "None in this sample".to_string();
    }
    let n = (1.0 / fit_rate).round().clamp(1.0, 1e15) as u64;
    format!("About 1 fight in {}", wording::thousands(n))
}

/// Whether `x` can be shown: a finite number of at least 0 (widget rule 9).
fn usable(x: f64) -> bool {
    x.is_finite() && x >= 0.0
}

/// `x` written by `write`, or the "no value" wording.
fn shown(x: f64, write: impl Fn(f64) -> String) -> String {
    if usable(x) { write(x) } else { NO_VALUE.to_string() }
}

/// A share as a percentage, or the "no value" wording for one that is not between 0 and 1.
fn share(x: f64) -> String {
    if usable(x) && x <= 1.0 {
        wording::percent(x)
    } else {
        NO_VALUE.to_string()
    }
}

/// The left fighter's share of wins, when it is a usable share.
fn left_share(stats: &BalanceStats) -> Option<f64> {
    (usable(stats.win_share) && stats.win_share <= 1.0).then_some(stats.win_share)
}

/// A child of `ui` filling `rect`, laid out with `layout`, with no gaps between its items.
fn child(ui: &mut Ui, rect: Rect, layout: Layout) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.spacing_mut().item_spacing = vec2(GAP, 0.0);
    child
}

/// Text that is read, not clicked or selected, cut short with an ellipsis when it does not fit.
fn text(ui: &mut Ui, words: impl Into<String>, font: FontId, colour: Color32) -> Response {
    ui.add(
        Label::new(RichText::new(words).font(font).color(colour))
            .selectable(false)
            .truncate(),
    )
}

/// `words` in `rect` with `align` (left, centre or right), one line, cut short when it does not fit.
fn text_in(ui: &mut Ui, rect: Rect, align: Align, words: impl Into<String>, font: FontId, colour: Color32) {
    let mut cell = child(ui, rect, Layout::top_down(align));
    text(&mut cell, words, font, colour);
}

/// The width of `words` in `font`.
fn width_of(ui: &Ui, words: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(words.to_owned(), font, TEXT).size().x
}

/// Takes the next `h` of the column, `w` wide.
fn take(ui: &mut Ui, w: f32, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
}

/// A rectangle from `x0` to `x1` and `y0` to `y1`, its edges on whole points.
fn span(x0: f32, x1: f32, y0: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0.round(), y0.round()), pos2(x1.round(), y1.round()))
}

// ---------------------------------------------------------------------------------------------------------------
// 1. The win split
// ---------------------------------------------------------------------------------------------------------------

pub(crate) fn win_split(ui: &mut Ui, vm: &ViewModel, w: f32) {
    let [left_name, right_name] = vm.names();
    let stats = vm.balance.stats.as_ref();
    let shares = stats.and_then(left_share);
    let (left_words, right_words) = match shares {
        // Both from the left share rounded once, so the two always add up to 100.
        Some(s) => {
            let left = (s * 100.0).round();
            (
                format!("{left_name} wins {}", wording::percent(left / 100.0)),
                format!("{right_name} wins {}", wording::percent((100.0 - left) / 100.0)),
            )
        }
        None => (
            format!("{left_name} wins {NO_VALUE}"),
            format!("{right_name} wins {NO_VALUE}"),
        ),
    };

    // The row: the left share, the fights in the middle, the right share.
    let row = take(ui, w, LINE_H);
    let centre = row.center().x;
    text_in(
        ui,
        span(row.min.x, centre, row.min.y, row.max.y),
        Align::Min,
        left_words.clone(),
        section(),
        TEXT,
    );
    text_in(
        ui,
        span(centre, row.max.x, row.min.y, row.max.y),
        Align::Max,
        right_words.clone(),
        section(),
        TEXT,
    );
    if let Some(stats) = stats {
        let room = (centre - row.min.x - width_of(ui, &left_words, section()))
            .min(row.max.x - centre - width_of(ui, &right_words, section()))
            - GAP;
        // as much of it as stands there whole: the recipe's narrow row has no room for the end of it
        let fights = wording::plural(u64::from(stats.fights), "fight", "fights");
        let whole = [format!("{fights}, on seeds the search never uses"), fights];
        if let Some(words) = whole
            .into_iter()
            .find(|words| width_of(ui, words, small()) <= 2.0 * room)
        {
            text_in(
                ui,
                span(centre - room, centre + room, row.min.y, row.max.y),
                Align::Center,
                words,
                small(),
                MUTED,
            );
        }
    }
    ui.add_space(SPLIT_GAP);

    let (bar, bar_response) = ui.allocate_exact_size(vec2(w, BAR_H), Sense::hover());
    ui.add_space(SPLIT_GAP);
    let under = take(ui, w, SMALL_H);
    let at = |share: f32| (bar.min.x + share * bar.width()).round();

    if let Some((done, total)) = vm.balance.running {
        let mut cell = child(ui, bar, Layout::top_down(Align::Min));
        cell.add_space(((BAR_H - 4.0) / 2.0).floor());
        let progress = if total > 0 {
            done.min(total) as f32 / total as f32
        } else {
            0.0
        };
        buttons::progress(&mut cell, PROGRESS, progress, w);
        let words = if total > 0 {
            format!("Trying handicaps, step {done} of {total}")
        } else {
            "Trying handicaps".to_string()
        };
        text_in(ui, under, Align::Center, words, small(), TEXT);
        return;
    }
    let (Some(stats), Some(left_share)) = (stats, shares) else {
        let mut cell = child(ui, bar, Layout::top_down(Align::Center));
        cell.add_space(((BAR_H - LINE_H) / 2.0).floor());
        let words = match vm.draft.game {
            Game::BarFight if vm.balance.measuring => MEASURING,
            _ => NOT_MEASURED,
        };
        text(&mut cell, words, body(), MUTED);
        return;
    };

    // The bar, named for a screen reader (the shares themselves are the row's labels above it).
    bar_response.widget_info(|| WidgetInfo::labeled(Role::Image, true, WIN_SPLIT));
    if ui.is_rect_visible(bar) {
        let painter = ui.painter();
        let colours = vm.colors();
        let split = at(left_share as f32);
        let parts = [
            span(bar.min.x, split, bar.min.y, bar.max.y),
            span(split, bar.max.x, bar.min.y, bar.max.y),
        ];
        for (part, colour) in parts.into_iter().zip(colours) {
            if part.width() > 0.0 {
                painter.rect_filled(part, 0.0, large_fill(colour));
                let edge = Rect::from_min_max(part.min, pos2(part.max.x, part.min.y + EDGE_H));
                painter.rect_filled(edge, 0.0, rgb(colour));
            }
        }
        for mark in [LOW, HIGH] {
            let x = at(mark);
            let line = span(x, x + 1.0, bar.min.y - MARK_REACH, bar.max.y + MARK_REACH);
            painter.rect_filled(line, 0.0, TEXT_STRONG);
        }
    }

    // Under it: the two ends of the range on their marks, and the verdict: in range between them, else under the half it
    // speaks of (`in_range()` decides; outside it the left fighter is above 60 % or the right one is).
    let beside = width_of(ui, "40%", small()) / 2.0 + SMALL_GAP;
    let (low, high) = (at(LOW), at(HIGH));
    // the verdict, its place, a wider place over its half's mark, and how it stands there
    let (words, place, wider, align) = if stats.in_range() {
        let between = (low + beside, high - beside);
        ("In range".to_string(), between, None, Align::Center)
    } else if left_share > WIN_RANGE.1 {
        let words = format!("{left_name} wins too often");
        let over = (bar.min.x, high - beside);
        (words, (bar.min.x, low - beside), Some((LOW, over)), Align::Min)
    } else {
        let words = format!("{right_name} wins too often");
        let over = (low + beside, bar.max.x);
        (words, (high + beside, bar.max.x), Some((HIGH, over)), Align::Max)
    };
    // whole or not at all: the recipe's narrow row says it in the line above
    let needs = width_of(ui, &words, small());
    let fits = |(from, to): (f32, f32)| needs <= to - from;
    let (place, hidden) = match wider {
        _ if fits(place) => (Some(place), None),
        Some((mark, over)) if fits(over) => (Some(over), Some(mark)),
        _ => (None, None),
    };
    for (mark, words) in [(LOW, "40%"), (HIGH, "60%")] {
        if hidden != Some(mark) {
            let x = at(mark);
            let rect = span(x - beside, x + beside, under.min.y, under.max.y);
            text_in(ui, rect, Align::Center, words, small(), MUTED);
        }
    }
    if let Some((from, to)) = place {
        text_in(
            ui,
            span(from, to, under.min.y, under.max.y),
            align,
            words,
            small(),
            TEXT,
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------
// 2. The damage handicap
// ---------------------------------------------------------------------------------------------------------------

fn handicap(ui: &mut Ui, vm: &ViewModel, w: f32, out: &mut Vec<Action>) {
    let running = vm.balance.running.is_some();
    let line = take(ui, w, 1.0);
    ui.painter()
        .hline(line.x_range(), line.min.y + 0.5, Stroke::new(1.0, LINE_SOFT));
    ui.add_space(HANDICAP_PAD);

    // The heading, then the reset and the balance button at the right.
    let row = take(ui, w, CONTROL_H);
    let balance_label = if running { "Stop balancing" } else { "Auto-balance" };
    let buttons_w = buttons::width(ui, RESET) + SMALL_GAP + buttons::width(ui, balance_label);
    let heading_rect = span(row.min.x, row.max.x - buttons_w - GAP, row.min.y, row.max.y);
    let mut heading = child(ui, heading_rect, Layout::left_to_right(Align::Center));
    text(&mut heading, "Damage handicap", section(), TEXT);
    let mut actions = child(
        ui,
        span(row.max.x - buttons_w, row.max.x, row.min.y, row.max.y),
        Layout::left_to_right(Align::Center),
    );
    actions.spacing_mut().item_spacing.x = SMALL_GAP;
    if running {
        buttons::disabled(&mut actions, RESET, WAIT);
        if buttons::boxed(&mut actions, "Stop balancing").clicked() {
            out.push(Action::StopBalance);
        }
    } else {
        if buttons::boxed(&mut actions, RESET).clicked() {
            out.push(Action::ResetHandicap);
        }
        match &vm.fight_problem {
            Some(problem) => {
                buttons::disabled(&mut actions, "Auto-balance", problem);
            }
            None => {
                if buttons::primary(&mut actions, "Auto-balance").clicked() {
                    out.push(Action::AutoBalance);
                }
            }
        }
    }

    let names = vm.names();
    let colours = vm.colors();
    ui.add_space(ROW_GAP);
    // The two setting rows touch, 26 tall each.
    for side in 0..2 {
        let row = take(ui, w, CONTROL_H);
        // Each row's ids come from its side alone, whatever the buttons above it are showing.
        let builder = UiBuilder::new()
            .scope_id(ui.scope_id().with(("handicap row", side)))
            .max_rect(row)
            .layout(Layout::left_to_right(Align::Center));
        let mut cells = ui.new_child(if running { builder.disabled() } else { builder });
        cells.spacing_mut().item_spacing = vec2(GAP, 0.0);
        handicap_row(
            &mut cells,
            side,
            &names[side],
            colours[side],
            vm.draft.handicap[side],
            out,
        );
    }
    ui.add_space(ROW_GAP);
    let note = take(ui, w, SMALL_H);
    let words = match vm.draft.game {
        Game::Boxing | Game::StageDive => NOTE,
        Game::BarFight => BAR_NOTE,
    };
    text_in(ui, note, Align::Min, words, small(), MUTED);
    // a kit pair: its series handicap, and the way back to it
    if let Some(series) = vm.series_handicap() {
        ui.add_space(ROW_GAP);
        let row = take(ui, w, CONTROL_H);
        let back = vm.draft.handicap != series && !running;
        let button = if back { buttons::width(ui, USE_SERIES) } else { 0.0 };
        let words = span(row.min.x, row.max.x - button - GAP, row.min.y, row.max.y);
        text_in(ui, words, Align::Min, series_words(series), small(), MUTED);
        if back {
            let mut cell = child(
                ui,
                span(row.max.x - button, row.max.x, row.min.y, row.max.y),
                Layout::left_to_right(Align::Center),
            );
            if buttons::boxed(&mut cell, USE_SERIES).clicked() {
                out.push(Action::UseSeriesHandicap);
            }
        }
    }
}

/// One fighter's row: its bar, "{Name} damage", a slider and a value field, in a `ui` that is disabled while a
/// balance runs.
fn handicap_row(ui: &mut Ui, side: usize, name: &str, colour: [u8; 3], handicap: f64, out: &mut Vec<Action>) {
    fighter_bar(ui, colour, FIGHTER_BAR_H);
    let label = format!("{name} damage");
    let (cell, _) = ui.allocate_exact_size(vec2(NAME_W, CONTROL_H), Sense::hover());
    // The label is painted, not a widget: the slider carries the name, so a screen reader hears it once.
    let mut painter = ui.painter().clone();
    painter.set_opacity(1.0);
    paint_line(&painter, cell, &label, if ui.is_enabled() { MUTED } else { FAINT });

    let slider_w = ui.available_width() - VALUE_W - GAP;
    let mut moved = handicap;
    let slider = bar_slider(ui, &label, &mut moved, SLIDER_RANGE, SLIDER_STEP, slider_w);
    if slider.changed || slider.released {
        out.push(Action::SetHandicap {
            side,
            value: moved,
            released: slider.released,
        });
    }

    let mut typed = handicap;
    let unit = Unit {
        prefix: "×",
        suffix: "",
        decimals: 2,
    };
    let field = fields::value_field(ui, &format!("{label} value"), &mut typed, FIELD_RANGE, unit, VALUE_W);
    // A change while the field is dragged or has the keyboard waits; letting go of it releases it, once.
    let pending = field.id.with("changed while held");
    let held = field.dragged() || field.has_focus();
    let mut was_pending = ui.data(|d| d.get_temp::<bool>(pending)).unwrap_or(false);
    if typed.to_bits() != handicap.to_bits() {
        out.push(Action::SetHandicap {
            side,
            value: typed,
            released: !held,
        });
        was_pending = held;
    } else if was_pending && !held {
        out.push(Action::SetHandicap {
            side,
            value: typed,
            released: true,
        });
        was_pending = false;
    }
    ui.data_mut(|d| d.insert_temp(pending, was_pending));
}

/// `words` on one line at the left of `rect`, in its middle, in body `colour`, ending in an ellipsis when it does
/// not fit.
fn paint_line(painter: &Painter, rect: Rect, words: &str, colour: Color32) {
    let mut job = LayoutJob::simple_singleline(words.to_owned(), body(), colour);
    job.wrap = TextWrapping {
        max_width: rect.width(),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = painter.layout_job(job);
    let at = pos2(rect.min.x, rect.center().y - galley.size().y / 2.0).round();
    painter.with_clip_rect(rect).galley(at, galley, colour);
}

// ---------------------------------------------------------------------------------------------------------------
// 3. The four numbers
// ---------------------------------------------------------------------------------------------------------------

/// The box's four numbers: what each is, the number, and the note under it.
type Numbers = [(&'static str, String, String); 4];

/// Boxing's four numbers.
fn numbers(stats: Option<&BalanceStats>) -> Numbers {
    match stats {
        Some(s) => {
            // Both ends written by `wording::seconds`, the unit said once; ends that cannot be shown, or that are the
            // wrong way round, read as no value.
            let range = if usable(s.ko_p10) && usable(s.ko_p90) && s.ko_p10 <= s.ko_p90 {
                let low = wording::seconds(s.ko_p10);
                let low = low.strip_suffix(" s").unwrap_or(&low);
                format!("Most land between {low} and {}", wording::seconds(s.ko_p90))
            } else {
                NO_VALUE.to_string()
            };
            [
                ("Typical K.O.", shown(s.ko_median, wording::seconds), range),
                (
                    "Lead changes",
                    shown(s.lead_changes_mean, |x| format!("{x:.1}")),
                    "On average per fight".to_string(),
                ),
                (
                    "No K.O. by 58 s",
                    share(s.no_ko_share),
                    "These never reach the shortlist".to_string(),
                ),
                ("Fit the beat sheet", share(s.fit_rate), one_in(s.fit_rate)),
            ]
        }
        None => [
            ("Typical K.O.", NO_VALUE.to_string(), String::new()),
            ("Lead changes", NO_VALUE.to_string(), "On average per fight".to_string()),
            (
                "No K.O. by 58 s",
                NO_VALUE.to_string(),
                "These never reach the shortlist".to_string(),
            ),
            ("Fit the beat sheet", NO_VALUE.to_string(), String::new()),
        ],
    }
}

/// A Bar Fight's four numbers: its K.O. in turns, among the fights that have one.
fn bar_numbers(draft: &Draft, stats: Option<&BalanceStats>) -> Numbers {
    let turns = ko_by_turn(draft, stats);
    let most = match (turn_by(&turns, 0.1), turn_by(&turns, 0.9)) {
        (Some(from), Some(to)) if from == to => format!("Most fall on turn {to}"),
        (Some(from), Some(to)) => format!("Most fall on turns {from} to {to}"),
        _ => String::new(),
    };
    [
        (
            "Typical K.O.",
            turn_by(&turns, 0.5).map_or_else(|| NO_VALUE.to_string(), |n| format!("Turn {n}")),
            most,
        ),
        (
            "Lead changes",
            stats.map_or_else(
                || NO_VALUE.to_string(),
                |s| shown(s.lead_changes_mean, |x| format!("{x:.1}")),
            ),
            "On average per fight".to_string(),
        ),
        (
            "No K.O.",
            stats.map_or_else(|| NO_VALUE.to_string(), |s| share(s.no_ko_share)),
            "The turns run out. Not listed.".to_string(),
        ),
        (
            "Fit the beat sheet",
            stats.map_or_else(|| NO_VALUE.to_string(), |s| share(s.fit_rate)),
            stats.map_or_else(String::new, |s| one_in(s.fit_rate)),
        ),
    ]
}

/// How many of a Bar Fight's measured fights each turn lands the K.O. of, from the first turn counted to the last one
/// played: read from the seconds the engine counts them in (0:30 to 0:58), as a turn is two bars, over 3 s, long.
fn ko_by_turn(draft: &Draft, stats: Option<&BalanceStats>) -> Vec<(u32, u32)> {
    let bpm = draft.tempo_bpm();
    // (the middle of a second stands for it)
    let turn = |i: usize| bar::turn_of(bpm, f64::from(FIRST_SECOND) + i as f64 + 0.5);
    let mut turns: Vec<(u32, u32)> = (turn(0)..=clock_of(draft.game_bars()).max_turns())
        .map(|n| (n, 0))
        .collect();
    for (i, count) in stats.map_or(&[][..], |s| &s.ko_hist[..]).iter().enumerate() {
        if let Some((_, fights)) = turns.iter_mut().find(|(n, _)| *n == turn(i)) {
            *fights += count;
        }
    }
    turns
}

/// The turn by which `share` of the K.O.s in `turns` had landed; none without any.
fn turn_by(turns: &[(u32, u32)], share: f64) -> Option<u32> {
    let all: u32 = turns.iter().map(|(_, fights)| fights).sum();
    let mut landed = 0;
    turns
        .iter()
        .find(|(_, fights)| {
            landed += fights;
            all > 0 && f64::from(landed) >= share * f64::from(all)
        })
        .map(|(n, _)| *n)
}

/// The box of the four numbers.
fn number_box(ui: &mut Ui, cells: Numbers, w: f32) {
    let frame = take(ui, w, BOX_H);
    let cell_w = w / cells.len() as f32;
    let painter = ui.painter().clone();
    for (i, (heading, number, note)) in cells.into_iter().enumerate() {
        let x0 = frame.min.x + i as f32 * cell_w;
        let cell = span(x0, x0 + cell_w, frame.min.y, frame.max.y);
        if i > 0 {
            painter.vline(cell.min.x + 0.5, frame.y_range(), Stroke::new(1.0, LINE_SOFT));
        }
        let inner = cell.shrink2(vec2(CELL_PAD.0, CELL_PAD.1));
        let mut content = child(ui, inner, Layout::top_down(Align::Min));
        line_of(&mut content, heading, small(), MUTED, SMALL_H);
        line_of(&mut content, number, title(), TEXT, TITLE_H);
        if !note.is_empty() {
            // Up to two lines, the second ending in an ellipsis if even that is too short.
            let mut job = LayoutJob::simple(note, small(), MUTED, inner.width());
            job.wrap.max_rows = NOTE_ROWS;
            job.wrap.overflow_character = Some('…');
            content.add(Label::new(job).selectable(false).wrap());
        }
    }
    painter.rect_stroke(frame, RADIUS, Stroke::new(1.0, LINE_SOFT), StrokeKind::Inside);
}

/// One line of `words` taking exactly `h` of a top-down `ui`.
fn line_of(ui: &mut Ui, words: impl Into<String>, font: FontId, colour: Color32, h: f32) {
    let w = ui.available_width();
    let rect = take(ui, w, h);
    let mut cell = child(ui, rect, Layout::left_to_right(Align::Center));
    text(&mut cell, words, font, colour);
}

// ---------------------------------------------------------------------------------------------------------------
// 4. When the K.O. lands
// ---------------------------------------------------------------------------------------------------------------

/// Boxing's chart: one bar a second, those whole seconds inside the beat sheet's window lighter.
fn ko_times(ui: &mut Ui, stats: Option<&BalanceStats>, w: f32, hist_h: f32) {
    let (from, to) = ko_window(Game::Boxing);
    let row = take(ui, w, LINE_H);
    let mut heading = child(ui, row, Layout::left_to_right(Align::Center));
    text(&mut heading, "When the K.O. lands", section(), TEXT);
    heading.add_space(2.0);
    text(
        &mut heading,
        format!("Lighter bars are inside the beat sheet's window, {from} to {to} s"),
        small(),
        MUTED,
    );
    ui.add_space(SPLIT_GAP);

    let (rect, response) = ui.allocate_exact_size(vec2(w, hist_h), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, HISTOGRAM));
    let line = take(ui, w, 1.0);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.hline(line.x_range(), line.min.y + 0.5, Stroke::new(1.0, LINE));
        let counts: Vec<u32> = (0..BARS)
            .map(|i| stats.and_then(|s| s.ko_hist.get(i).copied()).unwrap_or(0))
            .collect();
        let most = counts.iter().copied().max().unwrap_or(0);
        let bar_w = (w - (BARS as f32 - 1.0) * HIST_GAP) / BARS as f32;
        if most > 0 {
            for (i, &count) in counts.iter().enumerate() {
                // A second with any K.O. at all shows at least 1 px.
                if count == 0 {
                    continue;
                }
                let height = (count as f32 / most as f32 * hist_h).round().max(1.0);
                let x0 = rect.min.x + i as f32 * (bar_w + HIST_GAP);
                let second = f64::from(FIRST_SECOND + i as u32);
                let light = second >= from && second + 1.0 <= to;
                let colour = if light { TEXT } else { BAR_DIM };
                painter.rect_filled(span(x0, x0 + bar_w, rect.max.y - height, rect.max.y), 0.0, colour);
            }
        }
    }
    ui.add_space(AXIS_GAP);

    // Five labels spread evenly under it: the first at its left edge, the last at its right.
    let axis = take(ui, w, SMALL_H);
    let labels = ["30 s", "37 s", "44 s", "51 s", "58 s"];
    let step = w / (labels.len() - 1) as f32;
    for (i, words) in labels.into_iter().enumerate() {
        let x = axis.min.x + i as f32 * step;
        let (rect, align) = match i {
            0 => (span(x, x + step / 2.0, axis.min.y, axis.max.y), Align::Min),
            4 => (span(x - step / 2.0, x, axis.min.y, axis.max.y), Align::Max),
            _ => (
                span(x - step / 2.0, x + step / 2.0, axis.min.y, axis.max.y),
                Align::Center,
            ),
        };
        text_in(ui, rect, align, words, value(), MUTED);
    }
}

/// A Bar Fight's chart: one bar for each turn, those that can land the K.O. in the game's window lighter, and one for the
/// fights with none.
fn ko_by_turn_chart(ui: &mut Ui, draft: &Draft, stats: Option<&BalanceStats>, w: f32, hist_h: f32) {
    let row = take(ui, w, LINE_H);
    let mut heading = child(ui, row, Layout::left_to_right(Align::Center));
    text(&mut heading, "Which turn lands the K.O.", section(), TEXT);
    heading.add_space(2.0);
    let light = ko_turns(&clock_of(draft.game_bars()));
    let window = bar::window_words();
    let words = if light.len() == 1 {
        format!("The light bar lands between {window}.")
    } else {
        format!("The light bars land between {window}.")
    };
    text(&mut heading, words, small(), MUTED);
    ui.add_space(SPLIT_GAP);

    let mut bars: Vec<(String, u32, bool)> = (ko_by_turn(draft, stats).into_iter())
        .map(|(n, fights)| (n.to_string(), fights, light.contains(&n)))
        .collect();
    let none = stats.map_or(0.0, |s| s.no_ko_share.clamp(0.0, 1.0) * f64::from(s.fights));
    bars.push(("None".to_string(), none.round() as u32, false));

    let (rect, response) = ui.allocate_exact_size(vec2(w, hist_h), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, TURN_CHART));
    let line = take(ui, w, 1.0);
    ui.painter()
        .hline(line.x_range(), line.min.y + 0.5, Stroke::new(1.0, LINE));
    ui.add_space(AXIS_GAP);
    let axis = take(ui, w, SMALL_H);
    let most = bars.iter().map(|(_, fights, _)| *fights).max().unwrap_or(0);
    let step = w / bars.len() as f32;
    for (i, (name, fights, light)) in bars.into_iter().enumerate() {
        let x0 = rect.min.x + i as f32 * step;
        if fights > 0 {
            // (a turn with any K.O. at all shows at least 1 px)
            let height = (fights as f32 / most as f32 * hist_h).round().max(1.0);
            let bar = span(x0 + HIST_GAP, x0 + step - HIST_GAP, rect.max.y - height, rect.max.y);
            ui.painter().rect_filled(bar, 0.0, if light { TEXT } else { BAR_DIM });
        }
        let under = span(x0, x0 + step, axis.min.y, axis.max.y);
        text_in(
            ui,
            under,
            Align::Center,
            name,
            value(),
            if light { TEXT } else { MUTED },
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------
// 5. The way on
// ---------------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// A Bar Fight at 35 bars (17 turns, the K.O. on turn 14 or 15, at 0:49 or 0:52): its numbers count turns, and only
    /// the fights with a K.O.
    #[test]
    fn a_bar_fights_kos_are_counted_in_turns() {
        let mut draft = crate::fixtures::base::vm().draft;
        draft.game = Game::BarFight;
        draft.bars = 35;
        let mut stats = crate::seam::sample::stats();
        stats.ko_hist = vec![0; BARS];
        // turn 13 lands at 0:45.3, turn 14 at 0:48.8 and turn 15 at 0:52.3
        for (second, fights) in [(45, 5), (48, 30), (52, 60)] {
            stats.ko_hist[(second - FIRST_SECOND) as usize] = fights;
        }
        stats.no_ko_share = 0.05;
        let turns = ko_by_turn(&draft, Some(&stats));
        assert_eq!(turns.last(), Some(&(17, 0)), "the last turn played");
        let landed: Vec<(u32, u32)> = turns.into_iter().filter(|(_, n)| *n > 0).collect();
        assert_eq!(landed, [(13, 5), (14, 30), (15, 60)]);
        let words = |stats| bar_numbers(&draft, stats).map(|(_, number, note)| (number, note));
        let [typical, _, no_ko, _] = words(Some(&stats));
        assert_eq!(
            typical,
            ("Turn 15".to_string(), "Most fall on turns 14 to 15".to_string())
        );
        assert_eq!(no_ko.0, "5%");
        // nothing measured yet
        assert_eq!(words(None)[0], (NO_VALUE.to_string(), String::new()));
    }
}
