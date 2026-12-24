//! The recipe (Task 9): the game's seven one-line sections (`RecipeRow::rows`), one open at a time, and "Add to queue"
//! at the foot.
//!
//! A closed row is one line, 38 tall: a chevron, the row's name (76 wide) and its summary right-aligned, cut with
//! "…". The open row shows its controls under its line; they reuse the step screens' pieces (the request fields,
//! the tempo, the theme picker, the win split). The column scrolls when an open row does not fit; "Add to queue"
//! stays at its foot, with why it waits in words over it while it cannot add (the foot grows by those lines). The
//! roster the Fighters section's find field filters is drawn in the right panel by [`roster`].
//!
//! The Mode row, first, switches the game (design 8.1); a Bar Fight's Fighters row adds Balls a side, and its Page
//! row, where boxing has Show, holds the page preview and the Cover and Note heads sliders (design 8.2). A Stage Dive's
//! Match row stands there instead and sums the match up; its click opens the setup sheet over the desk
//! (`screens::match_sheet`).

use egui::accesskit::Role;
use egui::{
    Align, Color32, Id, Key, Label, Layout, Rect, Response, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use bf_core::fightfile::{BALLS, BarSettings, Game};

use crate::model::Platform;
use crate::model::desk::{RecipeRow, RightPanel};
use crate::model::draft::{ShowChoices, VENUE_NAMES, VENUES_SHOWN, game_name, mood_in, mood_name, offered, venue_name};
use crate::model::health::{self, Health};
use crate::model::library::FolderState;
use crate::model::roster::{Roster, RosterEntry, Section};
use crate::model::shortlist::FilterSpec;
use crate::screens::{balance, match_sheet, matchup, more, seeds, settings};
use crate::state::queue_run::why_not_add;
use crate::state::{Action, ViewModel};
use crate::theme::{
    CONTROL_H, FAINT, GROUND, HOVER, LINE, LINE_SOFT, MUTED, RADIUS, RAISED, RECIPE_ROW_H, SELECTED, TEXT, TEXT_STRONG,
    body, rgb, section, small, strong,
};
use crate::widgets::buttons;
use crate::widgets::chips::{picture, roster_chip};
use crate::widgets::fields::{Unit, text_line, value_field};
use crate::widgets::slider::bar_slider;
use crate::wording;

/// The column's padding at the sides, and above and below an open row's controls.
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 8.0;
/// A row's name column, and where it starts (after the chevron).
const NAME_W: f32 = 76.0;
const NAME_X: f32 = 30.0;
const CHEVRON: f32 = 8.0;
/// The gap between an open row's controls.
const GAP: f32 = 6.0;
/// A field's label column in the Request section.
const FIELD_LABEL_W: f32 = 96.0;
/// The same in the Page row, whose longest label is "Damage numbers".
const PAGE_LABEL_W: f32 = 108.0;
/// The asks list's tallest.
const ASKS_MAX_H: f32 = 150.0;
/// The arena pictures: seven to a row, 4 apart, 9:16.
const ARENAS_PER_ROW: usize = 7;
const PIC_GAP: f32 = 4.0;
/// A caption box's lines.
const CAPTION_ROWS: usize = 2;
/// The foot: padded 14, one control tall.
const FOOT_H: f32 = CONTROL_H + 2.0 * PAD_X;
/// The roster panel's padding and the gap between chips.
const ROSTER_PAD: f32 = 16.0;
const CHIP_GAP: f32 = 6.0;
const CHIP_MIN_W: f32 = 150.0;
/// The space above a section's name in the roster, after the chips of the section before it.
const SECTION_GAP: f32 = 10.0;
/// The line under the roster's list, with the gap over it: the list ends this far above the panel's foot.
const LIST_FOOT_H: f32 = 22.0;

/// "Add to queue"'s key cap.
pub const ADD_KEYS: &str = "Ctrl+Enter";
/// The two ways out of a pair that will not work (US23).
pub const ANYWAY: &str = "Make it anyway";
pub const ONE_LEAD_CHANGE: &str = "Also accept 1 lead change";
/// The Fighters section's find field.
pub const FIND: &str = "Find a fighter";
/// The label over the pair's own rules in the Fighters section, shown only when the pair has some.
pub const PAIR_RULES: &str = "Pair rules";
/// What stands under this video's own size of the damage numbers and frame rate.
pub const FOR_THIS_VIDEO: &str = "For this video. Settings keep the defaults.";
/// The Mode row's switch between the games, and what it says under it.
pub const GAME: &str = "Game";
pub const MODE_LINE: &str = "Each game keeps its own balance, fights and stars.";
/// A Bar Fight's team size, in the Fighters section.
pub const BALLS_A_SIDE: &str = "Balls a side";
/// The Page section's sliders, and the words at their ends (design 8.2): how much cover the page has, and how much of it
/// is note heads (the fight file's `mix`).
pub const COVER: &str = "Cover";
pub const MIX: &str = "Note heads";
const COVER_ENDS: [&str; 2] = ["A few notes", "Lots"];
const MIX_ENDS: [&str; 2] = ["All big notes", "All note heads"];
/// The Page section's sliders move in twentieths.
const SHARE_STEP: f64 = 0.05;
/// The room of a slider's value at its right ("100%").
const SHARE_VALUE_W: f32 = 44.0;
/// The page preview's name, for a screen reader.
pub const PAGE_PREVIEW: &str = "The page before the first turn";
/// The page preview's height for its width.
const PAGE_ASPECT: f32 = (bf_barfight::page::PAGE_H / bf_barfight::page::PAGE_W) as f32;

/// The recipe column: the draft's game's rows (`RecipeRow::rows`), one open at a time, and "Add to queue" at its foot.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    note_find_focus(ui, vm);
    let full = ui.max_rect();
    // why "Add to queue" waits, in words over it: the foot grows by the words' lines
    let why = why_not_add(vm);
    let words_w = (full.width() - 2.0 * PAD_X).max(0.0);
    let why_h = why.as_ref().map_or(0.0, |w| {
        ui.painter().layout(w.clone(), body(), TEXT_STRONG, words_w).size().y + GAP
    });
    let foot = Rect::from_min_max(
        pos2(full.min.x, (full.max.y - FOOT_H - why_h).max(full.min.y)),
        full.max,
    );
    let rows = Rect::from_min_max(full.min, pos2(full.max.x, foot.min.y));
    let mut column = ui.new_child(
        UiBuilder::new()
            .id_salt("recipe rows")
            .max_rect(rows)
            .layout(Layout::top_down(Align::Min)),
    );
    column.set_clip_rect(rows.intersect(ui.clip_rect()));
    // The pictures (the arenas, the page) are as wide as an open row's controls with the scroll bar showing, whether
    // it shows or not: a picture that grew when the bar went away could make the rows overflow again, and the bar
    // would come and go every frame.
    let pictures_w = (rows.width() - buttons::SCROLL_BAR_ROOM - 2.0 * PAD_X).max(0.0);
    let area = ScrollArea::vertical()
        .id_salt("recipe scroll")
        .auto_shrink([false, false]);
    buttons::scrolled(&mut column, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, 0.0);
        for &row in RecipeRow::rows(vm.draft.game) {
            let open = vm.desk.open == Some(row);
            header(ui, vm, row, open, out);
            if open {
                let inner = ui.available_width() - 2.0 * PAD_X;
                ui.add_space(PAD_Y);
                ui.horizontal(|ui| {
                    ui.add_space(PAD_X);
                    ui.vertical(|ui| {
                        ui.set_width(inner.max(0.0));
                        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                        body_of(ui, vm, row, pictures_w, out);
                    });
                });
                ui.add_space(PAD_Y);
            }
            line(ui);
        }
    });
    ui.painter()
        .hline(foot.x_range(), foot.min.y + 0.5, Stroke::new(1.0, LINE_SOFT));
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("recipe foot")
            .max_rect(foot.shrink(PAD_X))
            .layout(Layout::top_down(Align::Min)),
    );
    add_to_queue(&mut c, vm, why, out);
}

/// A row's summary when closed.
pub fn summary(vm: &ViewModel, row: RecipeRow) -> String {
    match row {
        RecipeRow::Mode => game_name(vm.draft.game).to_string(),
        RecipeRow::Request => {
            let handles = vm.draft.request.handles();
            let mut words = match handles.len() {
                0 => "Nobody".to_string(),
                1 | 2 => handles.join(", "),
                n => format!("{}, {} +{}", handles[0], handles[1], n - 2),
            };
            if let Some(n) = vm.draft.request.count.filter(|_| !handles.is_empty()) {
                words.push_str(&format!(" · {} asked", wording::thousands(u64::from(n))));
            }
            words
        }
        RecipeRow::Fighters => {
            let pair = wording::versus(&vm.names());
            match vm.draft.game {
                Game::Boxing => pair,
                Game::BarFight => format!("{pair} · {} a side", vm.draft.bar.balls),
                Game::StageDive => dive_sides(vm),
            }
        }
        RecipeRow::Show => {
            let d = &vm.draft;
            let mut parts = vec![venue_name(&d.venue)];
            parts.extend(mood_in(&d.venue, &d.venue_mood).map(|m| mood_name(&m)));
            if vm.show_choices().rematch_text && vm.history.has_uploaded(&d.fighters, d.game, d.dive_kind()) {
                parts.push("REMATCH".to_string());
            }
            parts.join(" · ")
        }
        RecipeRow::Page => {
            let bar = vm.draft.bar;
            format!(
                "Cover {} · Note heads {}",
                wording::percent(bar.cover),
                wording::percent(bar.mix)
            )
        }
        RecipeRow::Match => vm.draft.dive.summary(&vm.draft.fighters),
        RecipeRow::Balance if vm.draft.game == Game::StageDive => match_sheet::verdict(vm).words,
        RecipeRow::Balance => match vm.balance.running {
            Some((_, 0)) => "Balancing".to_string(),
            Some((done, total)) => format!("Balancing {done} of {total}"),
            // (the open row says who the game leaves out)
            None if vm.pair_has_no_moves() => "Can't make".to_string(),
            None => health_line(vm),
        },
        RecipeRow::Music => {
            let theme = vm.theme().map_or_else(|| vm.draft.theme.clone(), |t| t.display.clone());
            // (a Bar Fight counts its turns in bars: the whole number is what its rows and the plan say)
            match vm.draft.game {
                Game::Boxing | Game::StageDive => format!("{theme} · {:.2} bpm", vm.draft.tempo_bpm()),
                Game::BarFight => format!("{theme} · {:.0} bpm", vm.draft.tempo_bpm()),
            }
        }
        RecipeRow::Caption => {
            let c = &vm.draft.captions;
            if vm.draft.captions_edited {
                "Captions edited".to_string()
            } else {
                let ready = [&c.instagram, &c.tiktok, &c.shorts]
                    .iter()
                    .filter(|t| !t.trim().is_empty())
                    .count() as u64;
                match ready {
                    0 => "No captions yet".to_string(),
                    n => format!("{} ready", wording::plural(n, "caption", "captions")),
                }
            }
        }
    }
}

/// Who fights whom in a Stage Dive: "Flutes vs Trombones", "Flute's team vs Tuba's team"; a Free For All's first two and
/// how many more, "Flute vs Trombone +2".
fn dive_sides(vm: &ViewModel) -> String {
    let sides = vm.draft.dive.lineup(&vm.draft.fighters);
    let name = |i: usize| sides.get(i).map(|side| wording::side_name(side)).unwrap_or_default();
    let more = match sides.len() {
        0..=2 => String::new(),
        n => format!(" +{}", n - 2),
    };
    format!("{} vs {}{more}", name(0), name(1))
}

/// In the health's place while the pair was only checked with other balls a side or on another page.
pub const NOT_THIS_PAGE: &str = "Not measured for this page yet";

/// The pair's health in one line ("Fair · Flute 47% / Trombone 53%"); a Stage Dive's is the setup sheet's own
/// ([`match_sheet::verdict`]).
fn health_line(vm: &ViewModel) -> String {
    let h = vm.pair_health();
    if h == Health::Unchecked && vm.measured_elsewhere() {
        return NOT_THIS_PAGE.to_string();
    }
    let names = vm.names();
    health::line(&h, [names[0].as_str(), names[1].as_str()])
}

/// A 1 px line across the column.
fn line(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, LINE_SOFT);
}

/// Read-only text, cut with "…".
fn plain(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

/// Read-only text that wraps.
fn wrapped(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).selectable(false).wrap())
}

/// A row's line: the chevron, the name and the summary; a click opens it, or closes it when open.
fn header(ui: &mut Ui, vm: &ViewModel, row: RecipeRow, open: bool, out: &mut Vec<Action>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), RECIPE_ROW_H), Sense::hover());
    let id = ui.scope_id().with(("recipe row", row.name()));
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, open, row.name()));
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 0.0, HOVER);
    }
    // the chevron: right when closed, down when open
    let c = pos2(rect.min.x + PAD_X + CHEVRON / 2.0, rect.center().y);
    let h = CHEVRON / 2.0;
    let points = if open {
        vec![
            pos2(c.x - h, c.y - h / 2.0),
            pos2(c.x + h, c.y - h / 2.0),
            pos2(c.x, c.y + h / 2.0),
        ]
    } else {
        vec![
            pos2(c.x - h / 2.0, c.y - h),
            pos2(c.x + h / 2.0, c.y),
            pos2(c.x - h / 2.0, c.y + h),
        ]
    };
    painter.add(Shape::convex_polygon(points, MUTED, Stroke::NONE));
    let name = Rect::from_x_y_ranges(rect.min.x + NAME_X..=rect.min.x + NAME_X + NAME_W, rect.y_range());
    // painted, so the row's one node is its button
    let galley = painter.layout_no_wrap(row.name().to_owned(), strong(), TEXT);
    painter.galley(
        pos2(name.min.x, name.center().y - galley.size().y / 2.0).round(),
        galley,
        TEXT,
    );
    let words = Rect::from_x_y_ranges(
        name.max.x + GAP..=(rect.max.x - PAD_X).max(name.max.x + GAP),
        rect.y_range(),
    );
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt(("summary", row.name()))
            .max_rect(words)
            .layout(Layout::right_to_left(Align::Center)),
    );
    plain(&mut c, RichText::new(summary(vm, row)).font(body()).color(MUTED));
    if response.clicked() {
        out.push(Action::OpenRow(if open { None } else { Some(row) }));
    }
    if response.has_focus() {
        buttons::widget_ring(ui, rect.shrink(2.0), 0.0);
    }
}

/// The open row's controls; its pictures at most `pictures_w` wide.
fn body_of(ui: &mut Ui, vm: &ViewModel, row: RecipeRow, pictures_w: f32, out: &mut Vec<Action>) {
    match row {
        RecipeRow::Mode => mode(ui, vm, out),
        RecipeRow::Request => request(ui, vm, out),
        RecipeRow::Fighters => fighters(ui, vm, out),
        RecipeRow::Show => show_section(ui, vm, pictures_w, out),
        RecipeRow::Page => page_section(ui, vm, pictures_w, out),
        // its click opens the setup sheet over the desk (`screens::match_sheet`), never controls under its line
        RecipeRow::Match => {}
        RecipeRow::Balance => balance_section(ui, vm, out),
        RecipeRow::Music => music(ui, vm, out),
        RecipeRow::Caption => captions(ui, vm, out),
    }
    // (there is nothing to balance for a pair that cannot fight)
    let nothing = row == RecipeRow::Balance && vm.pair_has_no_moves();
    if has_more(row) && !nothing && buttons::flat(ui, "More").clicked() {
        out.push(Action::More(row));
    }
}

/// Whether the row has more controls than the recipe shows (the right panel's More).
fn has_more(row: RecipeRow) -> bool {
    match row {
        RecipeRow::Fighters | RecipeRow::Balance | RecipeRow::Music | RecipeRow::Caption => true,
        RecipeRow::Mode | RecipeRow::Request | RecipeRow::Show | RecipeRow::Page | RecipeRow::Match => false,
    }
}

/// A row of a label (`FIELD_LABEL_W` wide) and what `add` lays out after it.
fn field_row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui, f32)) {
    labelled(ui, (label, FIELD_LABEL_W), add);
}

/// A row of a label with its width and what `add` lays out after it.
fn labelled(ui: &mut Ui, (label, label_w): (&str, f32), add: impl FnOnce(&mut Ui, f32)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), CONTROL_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            ui.allocate_ui_with_layout(vec2(label_w, CONTROL_H), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(label_w);
                plain(ui, RichText::new(label).font(body()).color(MUTED));
            });
            let w = ui.available_width();
            add(ui, w);
        },
    );
}

// ---------------------------------------------------------------------------------------------------------------
// Mode
// ---------------------------------------------------------------------------------------------------------------

/// The game, a switch between the games the app offers (`offered`), and what a flip does: each game keeps what was found
/// in it for the pair (`AppState::set_game`); or who another game leaves out, as there is nothing to find there.
fn mode(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let games = offered(vm.draft.game);
    let options: Vec<(&str, Option<&str>)> = games.iter().map(|&game| (game_name(game), None)).collect();
    let chosen = games.iter().position(|&game| game == vm.draft.game);
    let w = ui.available_width();
    if let Some(i) = buttons::segmented(ui, GAME, &options, chosen, w)
        && Some(i) != chosen
    {
        out.push(Action::SetGame(games[i]));
    }
    let left_out =
        (games.iter().filter(|&&game| game != vm.draft.game)).find_map(|&game| vm.left_out(&vm.draft.fighters, game));
    let words = left_out.unwrap_or_else(|| MODE_LINE.to_string());
    wrapped(ui, RichText::new(words).font(small()).color(MUTED));
}

// ---------------------------------------------------------------------------------------------------------------
// Request
// ---------------------------------------------------------------------------------------------------------------

/// Who asked, each ask as "@handle (YT): words" (a click puts its words in the opening), then the request fields. A Bar
/// Fight that is a rematch says so first (boxing's says it in Show).
fn request(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let d = &vm.draft;
    if d.game == Game::BarFight
        && let Some(words) = vm.last_time()
    {
        wrapped(ui, RichText::new(words).font(body()).color(TEXT));
    }
    let row = d
        .request
        .fight
        .as_ref()
        .and_then(|fight| vm.requests.rows.iter().find(|r| &r.fight == fight));
    if let Some(row) = row.filter(|r| !r.asks.is_empty()) {
        plain(ui, RichText::new("Who asked").font(small()).color(MUTED));
        let area = ScrollArea::vertical()
            .id_salt("recipe asks")
            .max_height(ASKS_MAX_H)
            .auto_shrink([false, true]);
        buttons::scrolled(ui, area, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for ask in &row.asks {
                let handle = if ask.handle.starts_with('@') {
                    ask.handle.clone()
                } else {
                    format!("@{}", ask.handle)
                };
                let words = format!("{handle} ({}): {}", ask.platform, ask.said);
                let chosen = ask.said.trim() == d.request.comment.trim();
                let colour = if chosen { TEXT_STRONG } else { TEXT };
                let r = ui
                    .add(
                        Label::new(RichText::new(words).font(body()).color(colour))
                            .selectable(false)
                            .sense(Sense::click())
                            .wrap(),
                    )
                    .on_hover_text("Put these words in the opening");
                if r.clicked() && !chosen {
                    out.push(Action::SetRequestComment(ask.said.clone()));
                    if ask.pick.is_some() {
                        out.push(Action::SetRequestPick(ask.pick));
                    }
                }
            }
        });
    }
    field_row(ui, "Asked by", |ui, w| matchup::request_by(ui, d, w, out));
    field_row(ui, "In the opening", |ui, w| matchup::request_comment(ui, d, w, out));
    field_row(ui, "Pick", |ui, w| matchup::request_pick(ui, d, w, out));
    field_row(ui, "People", |ui, w| matchup::request_count(ui, d, w, out));
}

// ---------------------------------------------------------------------------------------------------------------
// Fighters
// ---------------------------------------------------------------------------------------------------------------

/// The corner being changed: the roster panel's, else the right.
fn changing(vm: &ViewModel) -> Option<usize> {
    match vm.desk.right {
        RightPanel::Roster { side } => Some(side),
        _ => None,
    }
}

/// Where the Fighters row stood last frame (open, and the corner being changed), kept in egui's memory.
fn find_state_id() -> Id {
    Id::unique("recipe find state")
}

/// Whether the find field takes the keyboard this frame, kept in egui's memory for `fighters`.
fn find_focus_id() -> Id {
    Id::unique("recipe find focus now")
}

/// The find field takes the keyboard once each time the Fighters row opens and each time a corner is chosen to
/// change, so typing a name never reaches the desk's letter keys; between those moments it leaves the keyboard where
/// the owner puts it.
fn note_find_focus(ui: &Ui, vm: &ViewModel) {
    let now = (vm.desk.open == Some(RecipeRow::Fighters), changing(vm));
    let before = ui.data(|d| d.get_temp::<(bool, Option<usize>)>(find_state_id()));
    let focus = now != before.unwrap_or_default() && now.0 && (!before.is_some_and(|b| b.0) || now.1.is_some());
    ui.data_mut(|d| {
        d.insert_temp(find_state_id(), now);
        d.insert_temp(find_focus_id(), focus);
    });
}

/// The two corners (a click changes one: the roster fills the right panel), Swap, the find field and, when the pair
/// will not work, what to do about it.
fn fighters(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let names = vm.names();
    for (side, name) in names.iter().enumerate() {
        corner(ui, vm, side, name, out);
    }
    ui.horizontal(|ui| {
        if buttons::boxed(ui, "Swap").clicked() {
            out.push(Action::SwapSides);
        }
        let mut text = vm.desk.find.clone();
        let w = ui.available_width();
        let response = text_line(ui, FIND, &mut text, "Type a name", w);
        if ui.data(|d| d.get_temp::<bool>(find_focus_id()).unwrap_or(false)) {
            response.request_focus();
        }
        let side = changing(vm).unwrap_or(1);
        if response.changed() {
            if changing(vm).is_none() {
                out.push(Action::ChangeCorner(Some(side)));
            }
            out.push(Action::SetFind(text.clone()));
        }
        // (Enter with nothing typed picks nobody: every fighter matches nothing)
        if response.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && !text.trim().is_empty()
            && let Some(first) = vm
                .roster
                .as_ref()
                .and_then(|r| find_fighters(r, vm.draft.game, &text).into_iter().find(|f| f.available))
        {
            out.push(Action::PickFighter {
                side,
                name: first.name.clone(),
            });
            out.push(Action::ChangeCorner(None));
        }
    });
    match vm.draft.game {
        // Balls a side is Bar Fight's; a Stage Dive's head counts are its Match row's (plan Task 22)
        Game::Boxing | Game::StageDive => {}
        Game::BarFight => balls_a_side(ui, vm, out),
    }
    // The pair's own rules (what the Match-up screen listed), only when it has some.
    if !vm.pair_rules.is_empty() {
        wrapped(ui, RichText::new(PAIR_RULES).font(body()).color(MUTED));
        for rule in &vm.pair_rules {
            wrapped(ui, RichText::new(rule).font(body()).color(TEXT));
        }
    }
    if vm.draft.game == Game::StageDive && vm.fight_problem.is_none() && match_sheet::verdict(vm).wrong {
        match_sheet::verdict_line(ui, vm, out);
    } else if let Some(words) = will_not_work(vm) {
        wrapped(ui, RichText::new(words).font(body()).color(TEXT_STRONG));
        ui.horizontal_wrapped(|ui| {
            if buttons::boxed(ui, ANYWAY).clicked() {
                out.push(Action::SetFilters(FilterSpec {
                    show_outside: true,
                    ..vm.filters.clone()
                }));
            }
            if buttons::boxed(ui, ONE_LEAD_CHANGE).clicked() {
                out.push(Action::SetFilters(FilterSpec {
                    min_lead_changes: 1,
                    ..vm.filters.clone()
                }));
            }
        });
    }
}

/// A Bar Fight's Balls a side (design 8.2): 1 to 4, the same each side. A change is a new fight: Balance and Find
/// fights run again for it.
fn balls_a_side(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let now = vm.draft.bar;
    let counts: Vec<u8> = (BALLS.0..=BALLS.1).collect();
    let labels: Vec<String> = counts.iter().map(u8::to_string).collect();
    let options: Vec<(&str, Option<&str>)> = labels.iter().map(|label| (label.as_str(), None)).collect();
    let chosen = counts.iter().position(|&n| n == now.balls);
    field_row(ui, BALLS_A_SIDE, |ui, w| {
        if let Some(i) = buttons::segmented(ui, BALLS_A_SIDE, &options, chosen, w.min(180.0))
            && Some(i) != chosen
        {
            out.push(Action::SetBarSettings {
                bar: BarSettings {
                    balls: counts[i],
                    ..now
                },
                released: true,
            });
        }
    });
}

/// When the pair will not work (US23), why, in one line: its health is Uneven or Can't make, or a finished search
/// found no fit. Nothing for a pair the draft's game has no moves for: no fight of it can be made anyway, and the desk
/// says so with the ways out (`ViewModel::no_moves`); nor for a Stage Dive its stage does not do for, which has a line
/// of its own (`match_sheet::verdict`).
pub fn will_not_work(vm: &ViewModel) -> Option<String> {
    if vm.pair_has_no_moves() {
        return None;
    }
    let h = vm.pair_health();
    if vm.draft.game != Game::StageDive && matches!(h, Health::Uneven { .. } | Health::CantMake { .. }) {
        return Some(format!("{}. The fights may not fit the story.", health_line(vm)));
    }
    seeds::finds_no_fit(vm).then(|| {
        format!(
            "No fight fits the story in {} checked.",
            wording::thousands(vm.shortlist.checked)
        )
    })
}

/// One corner's line: its colour, "Left corner" or "Right corner", the name, and "Change"; inverted while it is
/// the corner being changed.
fn corner(ui: &mut Ui, vm: &ViewModel, side: usize, name: &str, out: &mut Vec<Action>) {
    let which = if side == 0 { "left" } else { "right" };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), CONTROL_H), Sense::click());
    let label = format!("Change the {which} corner");
    let on = changing(vm) == Some(side);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &label));
    let painter = ui.painter();
    let fill = if on {
        SELECTED
    } else if response.hovered() {
        HOVER
    } else {
        RAISED
    };
    painter.rect_filled(rect, RADIUS, fill);
    painter.rect_stroke(
        rect,
        RADIUS,
        Stroke::new(1.0, if on { TEXT } else { LINE }),
        StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(4.0, rect.height())),
        0.0,
        rgb(vm.colors()[side]),
    );
    let text = |x: f32, words: &str, font, colour: Color32, right: bool| {
        let galley = painter.layout_no_wrap(words.to_owned(), font, colour);
        let x = if right { x - galley.size().x } else { x };
        painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0).round(), galley, colour);
    };
    text(
        rect.min.x + 12.0,
        if side == 0 { "Left" } else { "Right" },
        small(),
        MUTED,
        false,
    );
    text(rect.min.x + 52.0, name, strong(), TEXT_STRONG, false);
    text(rect.max.x - 10.0, "Change", small(), MUTED, true);
    if response.clicked() {
        out.push(Action::ChangeCorner(if on { None } else { Some(side) }));
    }
    if response.has_focus() {
        buttons::widget_ring(ui, rect, f32::from(RADIUS));
    }
}

/// The fighters of `game`'s list that `text` finds, best first: those whose shown name starts with it, then those whose
/// shown name holds it, then those whose roster name does, then those of a section whose name does; in the roster's
/// order within each. Empty text finds the whole list: every fighter the game has moves for.
pub fn find_fighters<'a>(roster: &'a Roster, game: Game, text: &str) -> Vec<&'a RosterEntry> {
    let listed = roster.fighters.iter().filter(|f| f.has_moves(game));
    matches(listed, text)
}

/// Those of `fighters` that `text` finds, best first ([`find_fighters`]).
fn matches<'a>(fighters: impl IntoIterator<Item = &'a RosterEntry>, text: &str) -> Vec<&'a RosterEntry> {
    let t = text.trim().to_lowercase();
    if t.is_empty() {
        return fighters.into_iter().collect();
    }
    let rank = |f: &RosterEntry| {
        let shown = f.display.to_lowercase();
        if shown.starts_with(&t) {
            Some(0)
        } else if shown.contains(&t) {
            Some(1)
        } else if f.name.to_lowercase().contains(&t) {
            Some(2)
        } else if matchup::section_name(f.section).to_lowercase().contains(&t) {
            Some(3)
        } else {
            None
        }
    };
    let mut found: Vec<(u8, &RosterEntry)> = (fighters.into_iter()).filter_map(|f| rank(f).map(|r| (r, f))).collect();
    found.sort_by_key(|(r, _)| *r);
    found.into_iter().map(|(_, f)| f).collect()
}

/// What the roster panel says over its list: how to find a fighter, or how many of `game`'s fighters `text` finds; when
/// it finds only fighters that `game` has no moves for, who they are ("Cornet is Boxing only for now.").
fn head_words(roster: &Roster, game: Game, text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return "Type a name in Fighters to find one. Enter takes the first.".to_string();
    }
    match find_fighters(roster, game, t).len() {
        0 => wording::left_out_by_name(&matches(roster.left_out(game), t), game)
            .unwrap_or_else(|| format!("No fighter matches \u{201c}{t}\u{201d}")),
        n => format!(
            "{} for \u{201c}{t}\u{201d}",
            wording::plural(n as u64, "match", "matches")
        ),
    }
}

/// The quiet line at the list's foot: how many fighters `game` has no moves for ("10 fighters are Boxing only for
/// now."). `None` while it leaves nobody out, and with an empty list, as the line over it says why it is empty.
fn foot_words(roster: &Roster, game: Game, text: &str) -> Option<String> {
    let left_out = wording::left_out_by_number(&roster.left_out(game), game)?;
    (!find_fighters(roster, game, text).is_empty()).then_some(left_out)
}

/// The right panel while the Fighters section changes corner `side`: "Back to fights", what is being looked for,
/// and the roster as the find field filters it, best match first: the fighters the draft's game has moves for, and at
/// the foot how many it leaves out. A chip's click puts that fighter in the corner.
pub fn roster(ui: &mut Ui, vm: &ViewModel, side: usize, out: &mut Vec<Action>) {
    let Some(roster) = vm.roster.as_ref() else {
        return;
    };
    let inner = ui.max_rect().shrink(ROSTER_PAD);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("recipe roster")
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut c;
    ui.spacing_mut().item_spacing = vec2(CHIP_GAP, GAP);
    let which = if side == 0 { "left" } else { "right" };
    ui.horizontal(|ui| {
        if buttons::boxed(ui, "Back to fights").clicked() {
            out.push(Action::ChangeCorner(None));
        }
        plain(
            ui,
            RichText::new(format!("The {which} corner")).font(section()).color(TEXT),
        );
    });
    let found = find_fighters(roster, vm.draft.game, &vm.desk.find);
    let words = head_words(roster, vm.draft.game, &vm.desk.find);
    plain(ui, RichText::new(words).font(small()).color(MUTED));
    let width = ui.available_width();
    let columns = (((width + CHIP_GAP) / (CHIP_MIN_W + CHIP_GAP)).floor() as usize).clamp(1, 4);
    let chip_w = ((width - CHIP_GAP * (columns as f32 - 1.0)) / columns as f32).floor();
    let counts = vm.history.uploaded_counts(&vm.draft.fighters[1 - side.min(1)]);
    // With nothing typed the roster is shown as the Match-up screen showed it: one block per section of the band
    // (woodwinds, brass, strings, keys and electronics, percussion), then Misc under its name, in score order within each.
    // A name typed shows the matches best first, without the sections.
    let sectioned = vm.desk.find.trim().is_empty();
    let foot = foot_words(roster, vm.draft.game, &vm.desk.find);
    let foot_h = if foot.is_some() { LIST_FOOT_H } else { 0.0 };
    let area = ScrollArea::vertical()
        .id_salt("recipe roster scroll")
        .auto_shrink([false, false])
        .max_height((ui.available_height() - foot_h).max(0.0));
    buttons::scrolled(ui, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(CHIP_GAP, 3.0);
        if !sectioned {
            chip_rows(ui, vm, &found, side, columns, chip_w, &counts, out);
            return;
        }
        for (i, (section, fighters)) in roster_sections(&found).into_iter().enumerate() {
            if i > 0 {
                ui.add_space(SECTION_GAP);
            }
            plain(
                ui,
                RichText::new(matchup::section_name(section)).font(small()).color(MUTED),
            );
            chip_rows(ui, vm, &fighters, side, columns, chip_w, &counts, out);
        }
    });
    if let Some(words) = foot {
        plain(ui, RichText::new(words).font(small()).color(MUTED));
    }
}

/// The sections in the order the roster shows them.
const SECTIONS: [Section; 6] = [
    Section::Woodwinds,
    Section::Brass,
    Section::Strings,
    Section::Keys,
    Section::Percussion,
    Section::Misc,
];

/// `fighters` grouped by section in the roster's section order, each group in the order given; a section with no
/// fighter is left out.
pub fn roster_sections<'a>(fighters: &[&'a RosterEntry]) -> Vec<(Section, Vec<&'a RosterEntry>)> {
    SECTIONS
        .iter()
        .map(|&s| {
            (
                s,
                fighters.iter().copied().filter(|f| f.section == s).collect::<Vec<_>>(),
            )
        })
        .filter(|(_, f)| !f.is_empty())
        .collect()
}

/// `fighters` as rows of `columns` chips `chip_w` wide; a chip's click puts that fighter in corner `side`.
#[allow(clippy::too_many_arguments)]
fn chip_rows(
    ui: &mut Ui,
    vm: &ViewModel,
    fighters: &[&RosterEntry],
    side: usize,
    columns: usize,
    chip_w: f32,
    counts: &std::collections::BTreeMap<String, u32>,
    out: &mut Vec<Action>,
) {
    for chunk in fighters.chunks(columns) {
        ui.horizontal(|ui| {
            for f in chunk {
                let corner = vm.draft.fighters.iter().position(|n| n == &f.name);
                let got = roster_chip(
                    ui,
                    &f.display,
                    f.color,
                    corner,
                    counts.get(&f.name).copied(),
                    f.available,
                    chip_w,
                );
                if got.left || got.right {
                    out.push(Action::PickFighter {
                        side,
                        name: f.name.clone(),
                    });
                    out.push(Action::ChangeCorner(None));
                }
            }
        });
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Show
// ---------------------------------------------------------------------------------------------------------------

/// The arena as pictures of this pair, the moods of the chosen one as pictures (their rows at most `pictures_w` wide), a
/// rematch's last time, and this video's show choices: REMATCH, the intro switches, the damage numbers and the frame
/// rate.
fn show_section(ui: &mut Ui, vm: &ViewModel, pictures_w: f32, out: &mut Vec<Action>) {
    use bf_core::fightfile::{VENUES, venue_moods};
    if vm.pictures.arenas.len() < crate::engine::frames::PREVIEWS {
        out.push(Action::PreviewsWanted);
    }
    let d = &vm.draft;
    let width = ui.available_width().min(pictures_w);
    let pic_w = ((width - PIC_GAP * (ARENAS_PER_ROW as f32 - 1.0)) / ARENAS_PER_ROW as f32).floor();
    let pic = vec2(pic_w, (pic_w * 16.0 / 9.0).round());
    plain(ui, RichText::new("Arena").font(small()).color(MUTED));
    let arenas = VENUES_SHOWN.map(|i| (i, mood_in(VENUES[i], &d.venue_mood)));
    for chunk in arenas.chunks(ARENAS_PER_ROW) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = PIC_GAP;
            for (i, mood) in chunk {
                let key = (VENUES[*i].to_string(), mood.clone());
                let on = d.venue == VENUES[*i];
                if arena_button(ui, vm, &key, VENUE_NAMES[*i], on, pic).clicked() && !on {
                    out.push(Action::SetVenue(VENUES[*i].to_string()));
                }
            }
        });
    }
    let moods = venue_moods(&d.venue);
    if !moods.is_empty() {
        plain(ui, RichText::new("Mood").font(small()).color(MUTED));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = PIC_GAP;
            for mood in moods {
                let key = (d.venue.clone(), Some(mood.to_string()));
                let on = d.venue_mood == *mood;
                if arena_button(ui, vm, &key, &mood_name(mood), on, pic).clicked() && !on {
                    out.push(Action::SetVenueMood(mood.to_string()));
                }
            }
        });
    }
    if let Some(words) = vm.last_time() {
        wrapped(ui, RichText::new(words).font(body()).color(TEXT));
    }
    show_choices(ui, vm, out);
}

/// One arena's picture as a button named `name`: the preview, or a grey box while it is drawn; ringed when chosen.
fn arena_button(
    ui: &mut Ui,
    vm: &ViewModel,
    key: &(String, Option<String>),
    name: &str,
    on: bool,
    size: egui::Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, name));
    let response = response.on_hover_text(name);
    match vm.pictures.arenas.get(key) {
        Some(frame) => {
            let mut c = ui.new_child(UiBuilder::new().id_salt(("arena", name)).max_rect(rect));
            let texture_key = format!("arena {} {:?}", key.0, key.1);
            picture(&mut c, &texture_key, frame, size, "");
        }
        None => {
            ui.painter().rect_filled(rect, RADIUS, RAISED);
        }
    }
    let ring = if on {
        Stroke::new(2.0, TEXT_STRONG)
    } else if response.hovered() {
        Stroke::new(1.0, TEXT)
    } else {
        Stroke::new(1.0, LINE)
    };
    ui.painter().rect_stroke(rect, RADIUS, ring, StrokeKind::Inside);
    if response.has_focus() {
        buttons::widget_ring(ui, rect, f32::from(RADIUS));
    }
    response
}

/// This video's show choices; each change pushes `SetShow` with it changed.
fn show_choices(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let now = vm.show_choices();
    let mut push = |c: ShowChoices| {
        if c != now {
            out.push(Action::SetShow(c));
        }
    };
    let width = ui.available_width();
    if buttons::wrapped_switch(ui, settings::REMATCH_SWITCH, now.rematch_text, width).clicked() {
        push(ShowChoices {
            rematch_text: !now.rematch_text,
            ..now
        });
    }
    ui.horizontal_wrapped(|ui| {
        let card = now.intro;
        let on = [card.together, card.question, card.records];
        for (k, label) in settings::INTRO_SWITCHES.iter().enumerate() {
            if buttons::switch(ui, label, on[k]).clicked() {
                let mut intro = card;
                match k {
                    0 => intro.together = !intro.together,
                    1 => intro.question = !intro.question,
                    _ => intro.records = !intro.records,
                }
                push(ShowChoices { intro, ..now });
            }
        }
    });
    video_settings(ui, FIELD_LABEL_W, now, &mut push);
}

/// This video's choices that both games have (the Show row's last two, and the Page row's): the size of the damage
/// numbers and the frame rate, from `now`, each change given to `push`, and the line that says whose they are.
fn video_settings(ui: &mut Ui, label_w: f32, now: ShowChoices, push: &mut impl FnMut(ShowChoices)) {
    labelled(ui, ("Damage numbers", label_w), |ui, w| {
        let (lo, hi, step) = crate::model::NUMBER_SIZE_PCT;
        let range = (f64::from(lo), f64::from(hi));
        let field_w = 62.0;
        let mut on_slider = f64::from(now.number_size);
        let moved = bar_slider(
            ui,
            "Damage numbers",
            &mut on_slider,
            range,
            f64::from(step),
            (w - field_w - GAP).max(40.0),
        );
        let mut in_field = f64::from(now.number_size);
        let percent = Unit {
            prefix: "",
            suffix: "%",
            decimals: 0,
        };
        value_field(ui, "Damage numbers value", &mut in_field, range, percent, field_w);
        let wanted = if moved.changed {
            Some(on_slider)
        } else {
            (in_field != f64::from(now.number_size)).then_some(in_field)
        };
        if let Some(n) = wanted {
            push(ShowChoices {
                number_size: crate::model::fit_number_size(n.round().clamp(range.0, range.1) as u32),
                ..now
            });
        }
    });
    labelled(ui, ("Frame rate", label_w), |ui, w| {
        use crate::model::FrameRate;
        let options: Vec<(&str, Option<&str>)> = FrameRate::ALL.iter().map(|c| (c.label(), None)).collect();
        let chosen = FrameRate::ALL.iter().position(|c| *c == now.frame_rate);
        if let Some(i) = buttons::segmented(ui, "Frame rate", &options, chosen, w.min(180.0))
            && Some(i) != chosen
        {
            push(ShowChoices {
                frame_rate: FrameRate::ALL[i],
                ..now
            });
        }
    });
    plain(ui, RichText::new(FOR_THIS_VIDEO).font(small()).color(MUTED));
}

// ---------------------------------------------------------------------------------------------------------------
// Page
// ---------------------------------------------------------------------------------------------------------------

/// A Bar Fight's page (design 8.2): the page the fight is fought on before its first turn, at most `pictures_w` wide (a
/// grey box until the first comes), and under it the two sliders, each with its value and its ends in words. The preview
/// follows a drag: each step is a new fight whose page is drawn again, and the page on screen stays until a newer one
/// comes. Balance and Find fights run again when a slider is let go. The page wanted is the chosen fight's, else the
/// one asked for first (`AppState::page_wanted`). Under them what Boxing has in its Show row for this video.
fn page_section(ui: &mut Ui, vm: &ViewModel, pictures_w: f32, out: &mut Vec<Action>) {
    if !vm.pictures.page_is_current(vm.draft.seed) {
        out.push(Action::PageWanted);
    }
    let width = ui.available_width().min(pictures_w);
    let size = vec2(width, (width * PAGE_ASPECT).round());
    match &vm.pictures.page {
        Some(page) => {
            picture(ui, "recipe page", &page.frame, size, PAGE_PREVIEW);
        }
        None => {
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, PAGE_PREVIEW));
            ui.painter().rect_filled(rect, RADIUS, RAISED);
        }
    }
    let bar = vm.draft.bar;
    share_slider(
        ui,
        COVER,
        bar.cover,
        COVER_ENDS,
        |cover| BarSettings { cover, ..bar },
        out,
    );
    share_slider(ui, MIX, bar.mix, MIX_ENDS, |mix| BarSettings { mix, ..bar }, out);
    let now = vm.show_choices();
    video_settings(ui, PAGE_LABEL_W, now, &mut |c| {
        if c != now {
            out.push(Action::SetShow(c));
        }
    });
}

/// One of the Page section's sliders, named `name`: a share from 0 to 1 in twentieths with its value beside it, and the
/// words for its two `ends` under the slider. Each move pushes the settings `with` makes of it, held until it is let go.
fn share_slider(
    ui: &mut Ui,
    name: &str,
    share: f64,
    ends: [&str; 2],
    with: impl Fn(f64) -> BarSettings,
    out: &mut Vec<Action>,
) {
    labelled(ui, (name, PAGE_LABEL_W), |ui, w| {
        let mut moved = share;
        let slider = bar_slider(ui, name, &mut moved, (0.0, 1.0), SHARE_STEP, w - SHARE_VALUE_W);
        if slider.changed || slider.released {
            out.push(Action::SetBarSettings {
                bar: with(moved),
                released: slider.released,
            });
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            plain(ui, RichText::new(wording::percent(share)).font(body()).color(TEXT));
        });
    });
    ui.horizontal(|ui| {
        ui.add_space(PAGE_LABEL_W);
        // under the slider's two ends; in a narrow column the second goes on under the value rather than be cut
        let width = |words: &str| {
            let galley = ui.painter().layout_no_wrap(words.to_owned(), small(), MUTED);
            galley.size().x
        };
        let spare = ui.available_width() - width(ends[0]) - width(ends[1]) - 2.0 * GAP;
        plain(ui, RichText::new(ends[0]).font(small()).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(SHARE_VALUE_W.min(spare).max(0.0));
            plain(ui, RichText::new(ends[1]).font(small()).color(MUTED));
        });
    });
}

// ---------------------------------------------------------------------------------------------------------------
// Balance, Music and Caption
// ---------------------------------------------------------------------------------------------------------------

/// The health line and the win split; for a pair that cannot fight in this game only the line, which says why. A Stage
/// Dive has no win split: its line says who wins how often, or what is wrong, with a stage where it works.
fn balance_section(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    if vm.draft.game == Game::StageDive {
        match_sheet::verdict_line(ui, vm, out);
        return;
    }
    let words = match vm.balance.running {
        Some((done, total)) if total > 0 => format!("Balancing {done} of {total}"),
        Some(_) => "Balancing".to_string(),
        None => health_line(vm),
    };
    wrapped(ui, RichText::new(words).font(body()).color(TEXT));
    if vm.pair_has_no_moves() {
        return;
    }
    let w = ui.available_width();
    ui.allocate_ui_with_layout(vec2(w, balance::SPLIT_BLOCK), Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
        balance::win_split(ui, vm, w);
    });
}

/// The theme (the one place it is set), the tempo, "Re-roll music" and the levels line.
fn music(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let Some(roster) = vm.roster.as_ref() else {
        return;
    };
    field_row(ui, "Theme", |ui, w| {
        if let Some(picked) =
            crate::screens::theme_picker::theme_picker(ui, roster, &vm.draft.fighters, &vm.draft.theme, w)
        {
            out.push(Action::SetTheme(picked));
        }
    });
    let (range, suggested) = matchup::tempo_range(vm, roster);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, 0.0);
        matchup::tempo_controls(ui, &vm.draft, range, suggested, FIELD_LABEL_W, out);
    });
    ui.horizontal(|ui| {
        if buttons::boxed(ui, "Re-roll music").clicked() {
            out.push(Action::RerollMusic);
        }
        plain(
            ui,
            RichText::new(format!("Music take {:04}", vm.draft.music_seed))
                .font(small())
                .color(MUTED),
        );
    });
    let words = vm
        .levels_words()
        .unwrap_or_else(|| "Levels: checked once a fight is picked".to_string());
    wrapped(ui, RichText::new(words).font(body()).color(TEXT));
}

/// The platform's name as the captions show it.
fn platform_name(p: Platform) -> &'static str {
    match p {
        Platform::Instagram => "Instagram",
        Platform::TikTok => "TikTok",
        Platform::Shorts => "Shorts",
    }
}

/// The three captions, each editable, each with Copy (US2).
fn captions(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let c = &vm.draft.captions;
    for (platform, text) in [
        (Platform::Instagram, &c.instagram),
        (Platform::TikTok, &c.tiktok),
        (Platform::Shorts, &c.shorts),
    ] {
        let name = platform_name(platform);
        ui.horizontal(|ui| {
            plain(ui, RichText::new(name).font(small()).color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if buttons::boxed_named(ui, "Copy", &format!("Copy the {name} caption")).clicked() {
                    ui.ctx().copy_text(text.clone());
                }
            });
        });
        let mut edited = text.clone();
        let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, wrap_width: f32| {
            let shown = crate::screens::render::drawable(ui, buffer.as_str());
            let mut job = egui::text::LayoutJob::simple(shown, body(), TEXT, wrap_width);
            job.wrap = egui::text::TextWrapping::wrap_at_width(wrap_width);
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let response = ui.add(
            TextEdit::multiline(&mut edited)
                .layouter(&mut layouter)
                .id_salt(("recipe caption", name))
                .desired_rows(CAPTION_ROWS)
                .desired_width(f32::INFINITY)
                .background_color(GROUND)
                .text_color(TEXT),
        );
        let response = response.accessible_name(format!("Caption for {name}"));
        if response.changed() {
            out.push(Action::SetCaption { platform, text: edited });
        }
    }
}

/// "Add to queue" and its key cap. While the fight cannot be queued it is disabled, and `why` stands over it in
/// words (and on hover); with the output folder missing, "Create folder" stands beside it, as on the Render screen.
fn add_to_queue(ui: &mut Ui, vm: &ViewModel, why: Option<String>, out: &mut Vec<Action>) {
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    if let Some(words) = &why {
        wrapped(ui, RichText::new(words).font(body()).color(TEXT_STRONG));
    }
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), CONTROL_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            match &why {
                None => {
                    if buttons::primary(ui, "Add to queue").clicked() {
                        out.push(Action::AddToQueue);
                    }
                }
                Some(why) => {
                    buttons::disabled(ui, "Add to queue", why);
                    if vm.folder == FolderState::Missing && buttons::boxed(ui, more::CREATE_FOLDER).clicked() {
                        out.push(Action::CreateFolder);
                    }
                }
            }
            let cap = ui.painter().layout_no_wrap(ADD_KEYS.to_owned(), small(), MUTED);
            let (rect, _) = ui.allocate_exact_size(cap.size() + vec2(10.0, 6.0), Sense::hover());
            ui.painter()
                .rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
            ui.painter().galley(rect.min + vec2(5.0, 3.0), cap, FAINT);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::draft::GAMES;

    #[test]
    fn the_find_field_ranks_shown_names_first() {
        let r = crate::seam::sample::roster();
        let names = |t: &str| -> Vec<String> {
            (find_fighters(&r, Game::Boxing, t).iter().map(|f| f.display.clone())).collect()
        };
        assert_eq!(names("tub").first().map(String::as_str), Some("Tuba"));
        assert_eq!(names("").len(), r.fighters.len());
        assert!(names("zzz").is_empty());
        // a section's name finds its fighters, after any name match
        let brass = names("brass");
        assert!(!brass.is_empty());
    }

    /// With nothing typed the roster panel groups the fighters as the Match-up screen did: the five sections in
    /// order, score order within each, every fighter once; a fighter added to the roster lands in its section.
    #[test]
    fn the_roster_is_grouped_by_section() {
        let r = crate::engine::content::roster();
        let all = find_fighters(&r, Game::Boxing, "");
        let groups = roster_sections(&all);
        let order: Vec<Section> = groups.iter().map(|(s, _)| *s).collect();
        assert_eq!(order, SECTIONS.to_vec());
        let flat: Vec<&str> = groups
            .iter()
            .flat_map(|(_, f)| f.iter().map(|f| f.name.as_str()))
            .collect();
        let shown: Vec<&str> = r.fighters.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(flat, shown, "every fighter once, in score order");
        for (section, fighters) in &groups {
            assert!(fighters.iter().all(|f| f.section == *section));
        }
        let names = |s: Section| -> Vec<&str> {
            groups
                .iter()
                .find(|(g, _)| *g == s)
                .map(|(_, f)| f.iter().map(|f| f.name.as_str()).collect())
                .unwrap_or_default()
        };
        assert_eq!(names(Section::Woodwinds).first(), Some(&"FLUTE"));
        assert_eq!(names(Section::Brass).first(), Some(&"TRUMPET"));
        assert!(names(Section::Keys).contains(&"PIANO"));
        assert!(names(Section::Percussion).contains(&"SNARE DRUM"));
        assert_eq!(names(Section::Misc), ["VOICE"]);
    }

    /// The list holds only the fighters the draft's game has moves for: in its sections (one with nobody left is not
    /// shown), and in what the find field finds. A line at its foot says how many are left out. In Boxing, and while
    /// nobody is left out, the panel is as it was, with no such line.
    #[test]
    fn the_list_is_the_games_own() {
        let mut r = crate::seam::sample::roster();
        for game in GAMES {
            assert_eq!(find_fighters(&r, game, "").len(), r.fighters.len(), "{game:?}");
            assert_eq!(foot_words(&r, game, ""), None, "{game:?}: nobody is left out");
        }
        let drums: Vec<String> = (r.fighters.iter())
            .filter(|f| f.section == Section::Percussion)
            .map(|f| f.name.clone())
            .collect();
        let mut new: Vec<&str> = drums.iter().map(String::as_str).collect();
        new.extend(["TUBA", "OBOE"]);
        crate::seam::sample::boxing_only(&mut r, &new);
        let bar = find_fighters(&r, Game::BarFight, "");
        assert_eq!(bar.len(), r.fighters.len() - new.len());
        assert!(!bar.iter().any(|f| new.contains(&f.name.as_str())));
        let shown: Vec<Section> = roster_sections(&bar).iter().map(|(s, _)| *s).collect();
        assert!(!shown.contains(&Section::Percussion), "{shown:?}: nobody is left in it");
        assert!(shown.contains(&Section::Brass) && shown.contains(&Section::Woodwinds));
        let foot = format!("{} fighters are Boxing only for now.", new.len());
        assert_eq!(foot_words(&r, Game::BarFight, ""), Some(foot.clone()));
        assert_eq!(find_fighters(&r, Game::Boxing, "").len(), r.fighters.len());
        assert_eq!(foot_words(&r, Game::Boxing, ""), None);
        // found by name: only those the game has moves for, and the foot's line stays while the list has some
        let names = |found: Vec<&RosterEntry>| found.iter().map(|f| f.name.clone()).collect::<Vec<_>>();
        assert!(names(find_fighters(&r, Game::Boxing, "tub")).contains(&"TUBA".to_string()));
        assert!(names(find_fighters(&r, Game::BarFight, "tub")).is_empty());
        assert!(!names(find_fighters(&r, Game::BarFight, "brass")).contains(&"TUBA".to_string()));
        assert_eq!(foot_words(&r, Game::BarFight, "brass"), Some(foot));
    }

    /// When the text finds only fighters the game has no moves for, the panel says who they are, best match first, in
    /// place of an empty list with no reason, and once: no foot line then. A name nobody has is still no match.
    #[test]
    fn a_name_found_only_among_those_left_out_is_said() {
        let mut r = crate::seam::sample::roster();
        crate::seam::sample::boxing_only(&mut r, &["TUBA", "OBOE", "BASSOON"]);
        let words = |game, t: &str| head_words(&r, game, t);
        assert_eq!(words(Game::BarFight, " tuba "), "Tuba is Boxing only for now.");
        assert_eq!(words(Game::BarFight, "bassoo"), "Bassoon is Boxing only for now.");
        assert_eq!(foot_words(&r, Game::BarFight, "tuba"), None, "said once");
        assert_eq!(words(Game::Boxing, "tuba"), "1 match for \u{201c}tuba\u{201d}");
        assert_eq!(words(Game::BarFight, "zzz"), "No fighter matches \u{201c}zzz\u{201d}");
        assert_eq!(foot_words(&r, Game::BarFight, "zzz"), None);
        // with one found that has moves, the list is not empty: its count, and the foot's line
        assert!(words(Game::BarFight, "bass").ends_with("for \u{201c}bass\u{201d}"));
        assert_eq!(
            foot_words(&r, Game::BarFight, "bass").as_deref(),
            Some("3 fighters are Boxing only for now.")
        );
        // nothing typed: how to find one, as always
        assert_eq!(words(Game::BarFight, ""), words(Game::Boxing, ""));
    }

    #[test]
    fn summaries_follow_the_draft() {
        let mut vm = crate::fixtures::recipe::vm();
        assert_eq!(summary(&vm, RecipeRow::Request), "Nobody");
        vm.draft.request.by = "@a @b".to_string();
        vm.draft.request.count = Some(2);
        assert_eq!(summary(&vm, RecipeRow::Request), "@a, @b · 2 asked");
        assert_eq!(summary(&vm, RecipeRow::Fighters), "Flute vs Trombone");
        assert_eq!(summary(&vm, RecipeRow::Show), "Main Event · Purple");
        vm.draft.venue = "colosseum".to_string();
        assert_eq!(summary(&vm, RecipeRow::Show), "Colosseum");
        assert_eq!(summary(&vm, RecipeRow::Mode), "Boxing");
        // a Bar Fight: its name, its team size and its page
        vm.draft.game = Game::BarFight;
        vm.draft.bar = BarSettings {
            balls: 2,
            cover: 0.25,
            mix: 0.8,
        };
        assert_eq!(summary(&vm, RecipeRow::Mode), "Bar Fight");
        assert_eq!(summary(&vm, RecipeRow::Fighters), "Flute vs Trombone · 2 a side");
        assert_eq!(summary(&vm, RecipeRow::Page), "Cover 25% · Note heads 80%");
    }

    /// A Stage Dive's rows sum its match up in a line each: who fights whom, and the kind of fight, its stage and whom
    /// that likes.
    #[test]
    fn a_stage_dive_in_two_lines() {
        use crate::model::draft::Kind;
        use crate::model::stages::StageChoice;

        let mut vm = crate::fixtures::recipe::vm();
        vm.draft.game = Game::StageDive;
        let lines = |vm: &ViewModel| [RecipeRow::Fighters, RecipeRow::Match].map(|row| summary(vm, row));
        assert_eq!(lines(&vm)[0], "Flutes vs Trombones");
        assert!(lines(&vm)[1].starts_with("Teams 3 v 3 · The plain square"));
        let field = StageChoice::of_key("field");
        let liked = crate::model::stages::liked(&field)[0];
        vm.draft.fighters[1] = liked.to_string();
        vm.draft.dive.mates[0] = vec!["CLARINET".to_string()];
        vm.draft.dive.stage = field;
        assert_eq!(
            lines(&vm),
            [
                format!("Flute's team vs {}", wording::several(liked)),
                format!("Teams 3 v 3 · The big field · likes {}", wording::display_name(liked)),
            ]
        );
        vm.draft.fighters[1] = "EUPHONIUM".to_string();
        vm.draft.dive.kind = Kind::FreeForAll;
        vm.draft.dive.stage = StageChoice::of_key("corners");
        assert_eq!(lines(&vm)[0], "Flute vs Euphonium +2");
        assert!(lines(&vm)[1].starts_with("Free For All of 4 · Four corners"));
        vm.draft.dive.kind = Kind::Duel;
        assert_eq!(lines(&vm)[0], "Flute vs Euphonium");
        assert!(lines(&vm)[1].starts_with("One on one · Four corners"));
    }

    /// Only the rows with more controls than the recipe shows offer More; the Mode and Page rows show all of theirs.
    #[test]
    fn more_is_offered_where_there_is_more() {
        let with_more: Vec<RecipeRow> = [RecipeRow::rows(Game::Boxing), RecipeRow::rows(Game::BarFight)]
            .concat()
            .into_iter()
            .filter(|&row| has_more(row))
            .collect();
        use RecipeRow::{Balance, Caption, Fighters, Music};
        assert_eq!(
            with_more,
            [Fighters, Balance, Music, Caption, Fighters, Balance, Music, Caption]
        );
        for row in [RecipeRow::Mode, RecipeRow::Page] {
            assert_eq!(more::title(row), "Nothing more here");
        }
    }
}
