//! Episodes (Task 15), in place of Matchups and the Library: every fight made in one list with one Uploaded column,
//! its filters and search, and a side panel for the selected fight.
//!
//! Layout, in the window between the toolbar and the status bar: a bar 48 tall (the search "Search episodes", the
//! chips "All {n}", "Not uploaded {n}", "Asked for {n}", "This week {n}", a divider, and the game chips "Any game",
//! "Boxing {n}", "Bar Fight {n}" and "Stage Dive {n}"; one of each group is on, and each count is what a click on its
//! chip lists); with Stage Dive on, a line (40 tall) of its kinds of fight under it ("Kind of fight": "One on one",
//! "Teams", "Free For All"); the column names, the rows (48 tall: cover, pair, Mode (a Stage Dive's match under its
//! name), winner and HP left, seed, arena · theme (a Bar Fight's theme only), made, asked, the Uploaded tick) and a line
//! on how to reopen, with the note that the episodes from before the app are here too where it has the room; the side
//! panel (360 wide) at the right: cover, title, seed and date, the tick, Fight, Story, a Bar Fight's Game, Page and K.O.,
//! Show, Asked by, Video, and Reopen (Enter), Rematch, Post, Show file, Delete (asked once).
//!
//! Double-click or Enter reopens the selected fight (never while a text field has the keyboard, nor while another
//! control has the focus, nor when it cannot be reopened); right-click gives Rematch, Post, Show file and Delete.
//! Reopen and Post are held back, saying why when hovered, when the fight cannot be reopened or is not in To post.
//! While the output folder is missing or cannot be read, a line under the bar says so, with "Change folder" and
//! "Look again" (as the Library's header offered them).

use egui::scroll_area::ScrollBarVisibility;
use egui::{
    Align, Key, Label, Layout, Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2, vec2,
};

use bf_core::fightfile::{BarSettings, Game};

use super::requests::{key_cap, now};
use crate::model::bar;
use crate::model::draft::{GAMES, Kind, OFFERED, game_name, kind_name};
use crate::model::episodes::{EpisodeFilter, EpisodeRow, episodes, listed};
use crate::model::history::FightRecord;
use crate::state::episodes::{why_not_post, why_not_reopen};
use crate::state::{Action, ViewModel};
use crate::store::library::local_date;
use crate::theme::{HOVER, LINE, LINE_SOFT, MUTED, RADIUS_ROW, SELECTED, TEXT, TEXT_STRONG, body, section, small};
use crate::widgets::buttons;
use crate::widgets::chips::{fighter_bar, picture};
use crate::widgets::fields::text_line;
use crate::wording;

/// The search field's accessible name and hint.
pub const SEARCH: &str = "Search episodes";
pub const SEARCH_HINT: &str = "Find a fighter, seed or @handle";
/// The line under the list, and the note beside it.
pub const OLD_ONES: &str = "The 27 episodes from before the app are here too";
pub const HOW: &str =
    "Double-click a row to reopen it on the desk; right-click it to rematch, post, show its file or delete it.";
/// The side panel with nothing selected.
pub const PICK_ONE: &str = "Pick a fight to see its story, its show and who asked.";
/// A filter or search with no rows.
pub const NONE_HERE: &str = "No fights here.";
/// The Bar Fight chip with no rows and nothing typed in the find field.
pub const NO_BAR_FIGHT: &str = "No Bar Fight here yet.";
/// The chip for the videos of both games.
pub const ANY_GAME: &str = "Any game";
/// What to do while the output folder is missing or cannot be read.
pub const FOLDER_ADVICE: &str = "Choose another folder.";
pub use crate::state::episodes::{NO_FIGHT_FILE, POST_NO_ROW, POST_NOT_ON_DISK, POST_UPLOADED, REOPEN_NOT_ON_DISK};

const PAD: f32 = 16.0;
const BAR_H: f32 = 48.0;
/// The find field's width, and the narrowest it gets beside the chips of a small window.
const SEARCH_W: (f32, f32) = (230.0, 120.0);
/// Between two chips, and the room of the divider between their groups.
const CHIP_GAP: f32 = 8.0;
const DIVIDER_W: f32 = 9.0;
/// The line under the bar while the output folder has a problem.
const PROBLEM_H: f32 = 36.0;
/// The line of Stage Dive's match chips under the bar, while its game chip is on.
const MATCHES_H: f32 = 40.0;
/// The words before the match chips.
pub const MATCHES: &str = "Kind of fight";
const COLUMNS_H: f32 = 28.0;
const HOW_H: f32 = 30.0;
/// A row's height.
pub const ROW_H: f32 = 48.0;
const SIDE_W: f32 = 360.0;
const COVER_THUMB: egui::Vec2 = egui::Vec2::new(27.0, 48.0);
const COVER: egui::Vec2 = egui::Vec2::new(90.0, 160.0);
/// The columns: cover, Fight, Mode, Winner, Seed, Arena · theme, Made, Asked; Uploaded takes the rest. Mode's room
/// comes out of Fight, Arena · theme, Made and Asked, so Uploaded starts where it did before Mode (810 in), and its
/// name and tick still fit the list at the smallest window. Mode is wide enough for the longest match words whole
/// ("Free For All of 6"; a Stage Dive has no arena, so Arena · theme gave it the room).
const COLUMNS: [(&str, f32); 9] = [
    ("", 40.0),
    ("Fight", 200.0),
    ("Mode", 100.0),
    ("Winner", 140.0),
    ("Seed", 60.0),
    ("Arena · theme", 120.0),
    ("Made", 90.0),
    ("Asked", 60.0),
    ("Uploaded", 70.0),
];
/// A fighter the roster does not know.
const UNKNOWN: [u8; 3] = [0x80, 0x80, 0x80];

/// A fighter's colour: the roster's, else the compiled-in roster's, else grey.
pub(crate) fn colour_of(vm: &ViewModel, name: &str) -> [u8; 3] {
    vm.roster
        .as_ref()
        .and_then(|r| r.fighters.iter().find(|f| f.name == name).map(|f| f.color))
        .or_else(|| bf_content::roster().iter().find(|f| f.name == name).map(|f| f.color))
        .unwrap_or(UNKNOWN)
}

/// "Flute vs Trombone, seed 2210" (without the seed when it is not known).
pub(crate) fn fight_words(fighters: &[String; 2], seed: Option<u64>) -> String {
    let versus = wording::versus(fighters);
    match seed {
        Some(seed) => format!("{versus}, seed {seed}"),
        None => versus,
    }
}

/// An arena as shown ("Main Event, Purple"; "Concert Hall").
fn arena_words(venue: &str, mood: Option<&str>) -> String {
    let at = |list: &[&str], all: &[&str], word: &str| {
        all.iter()
            .position(|v| *v == word)
            .and_then(|i| list.get(i).map(|s| s.to_string()))
            .unwrap_or_else(|| wording::display_name(word).replace('_', " "))
    };
    let arena = at(&crate::model::draft::VENUE_NAMES, &bf_core::fightfile::VENUES, venue);
    match mood {
        Some(m) => format!(
            "{arena}, {}",
            at(&crate::model::draft::MOOD_NAMES, &bf_core::fightfile::VENUE_MOODS, m)
        ),
        None => arena,
    }
}

/// A theme as shown ("Big top").
fn theme_words(vm: &ViewModel, theme: &str) -> String {
    vm.roster
        .as_ref()
        .and_then(|r| r.themes.iter().find(|t| t.name == theme).map(|t| t.display.clone()))
        .unwrap_or_else(|| wording::display_name(theme).replace('_', " "))
}

/// "Main Event, Purple · Big top", from what is known; a Bar Fight has no arena: "Big top"; a Stage Dive its stage: "The
/// pit · Big top".
fn show_words(vm: &ViewModel, row: &EpisodeRow, record: Option<&FightRecord>) -> String {
    let mood = record.and_then(|f| f.video.as_ref()).and_then(|v| v.mood.clone());
    let venue = row.venue.as_deref().filter(|_| row.game == Game::Boxing);
    let stage = (row.dive.as_ref()).filter(|d| row.game == Game::StageDive && !d.stage.is_empty());
    let parts: Vec<String> = [
        venue.map(|v| arena_words(v, mood.as_deref())),
        stage.map(|d| d.stage.clone()),
        row.theme.as_deref().map(|t| theme_words(vm, t)),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        "—".to_string()
    } else {
        parts.join(" · ")
    }
}

/// A Bar Fight's page: "cover 95%, note heads 50%".
fn page_words(page: BarSettings) -> String {
    format!(
        "cover {}, note heads {}",
        wording::percent(page.cover),
        wording::percent(page.mix)
    )
}

/// A time of the video in minutes and seconds: "0:50.8".
fn clock(t: f64) -> String {
    let t = t.max(0.0);
    let minutes = (t / 60.0).floor();
    format!("{}:{:04.1}", minutes as u64, t - minutes * 60.0)
}

fn plain(ui: &mut Ui, text: RichText) -> egui::Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

fn wrapped(ui: &mut Ui, text: RichText) -> egui::Response {
    ui.add(Label::new(text).selectable(false).wrap())
}

/// A cell `width` wide holding `add`, left to right, centred in its height.
fn cell(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    let height = ui.available_height();
    ui.allocate_ui_with_layout(vec2(width, height), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(width);
        ui.set_max_width(width);
        ui.spacing_mut().item_spacing.x = 6.0;
        add(ui);
    });
}

/// The Episodes view.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let area = ui.max_rect();
    let now = now(ui.ctx());
    let rows = episodes(&vm.history, &vm.library.entries);
    let view = &vm.episodes;
    let shown = listed(&rows, view.filter, view.mode(), &view.search, &vm.history, now);
    let selected = view.selected.as_ref().and_then(|k| rows.iter().find(|r| &r.key() == k));

    // Enter reopens the selected fight; never from a text field or another focused control
    if let Some(row) = selected
        && why_not_reopen(vm, row).is_none()
        && !ui.ctx().text_edit_focused()
        && ui.ctx().memory(|m| m.focused()).is_none()
        && ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
    {
        out.push(Action::ReopenEpisode(row.key()));
    }

    let painter = ui.painter().clone();
    let side = Rect::from_x_y_ranges(area.max.x - SIDE_W..=area.max.x, area.y_range());
    let main = Rect::from_x_y_ranges(area.min.x..=side.min.x, area.y_range());
    painter.vline(side.min.x, area.y_range(), Stroke::new(1.0, LINE_SOFT));

    // the bar
    let bar = Rect::from_min_size(main.min, vec2(main.width(), BAR_H)).shrink2(vec2(PAD, 0.0));
    let mut top = ui.new_child(
        UiBuilder::new()
            .id_salt("episodes bar")
            .max_rect(bar)
            .layout(Layout::left_to_right(Align::Center)),
    );
    top.spacing_mut().item_spacing.x = CHIP_GAP;
    // each group's counts stand under what the other group has on: a click on a chip lists as many as it says
    let count = |filter: EpisodeFilter, game: Option<Game>| {
        rows.iter()
            .filter(|r| filter.keeps(r, now) && game.is_none_or(|g| r.game == g))
            .count()
    };
    let filters = EpisodeFilter::ALL.map(|f| (f, format!("{} {}", f.words(), count(f, view.game))));
    let mut games = vec![(None, ANY_GAME.to_string())];
    // a game the app does not offer yet only when it has a video
    let known = (GAMES.into_iter()).filter(|g| OFFERED.contains(g) || rows.iter().any(|r| r.game == *g));
    games.extend(known.map(|g| (Some(g), format!("{} {}", game_name(g), count(view.filter, Some(g))))));
    let chips_w: f32 = (filters.iter().map(|(_, words)| words))
        .chain(games.iter().map(|(_, words)| words))
        .map(|words| buttons::width(&top, words) + CHIP_GAP)
        .sum();
    let search_w = (bar.width() - chips_w - DIVIDER_W - CHIP_GAP).clamp(SEARCH_W.1, SEARCH_W.0);
    let mut search = view.search.clone();
    if text_line(&mut top, SEARCH, &mut search, SEARCH_HINT, search_w).changed() {
        out.push(Action::EpisodeSearch(search));
    }
    for (filter, words) in filters {
        if buttons::toggle(&mut top, &words, view.filter == filter).clicked() && view.filter != filter {
            out.push(Action::FilterEpisodes(filter));
        }
    }
    let (divider, _) = top.allocate_exact_size(vec2(DIVIDER_W, 20.0), Sense::hover());
    painter.vline(divider.center().x, divider.y_range(), Stroke::new(1.0, LINE));
    for (game, words) in games {
        if buttons::toggle(&mut top, &words, view.game == game).clicked() && view.game != game {
            out.push(Action::FilterEpisodeGame(game));
        }
    }
    painter.hline(main.x_range(), main.min.y + BAR_H, Stroke::new(1.0, LINE_SOFT));
    let mut head_h = BAR_H;

    // with Stage Dive on, its match chips on a line of their own (the bar has no room for them at 1440 wide): one
    // kind's videos, or (clicked again) every kind's
    if view.game == Some(Game::StageDive) {
        let line = Rect::from_min_size(pos2(main.min.x, main.min.y + head_h), vec2(main.width(), MATCHES_H))
            .shrink2(vec2(PAD, 0.0));
        let mut strip = ui.new_child(
            UiBuilder::new()
                .id_salt("episodes match chips")
                .max_rect(line)
                .layout(Layout::left_to_right(Align::Center)),
        );
        strip.spacing_mut().item_spacing.x = 8.0;
        plain(&mut strip, RichText::new(MATCHES).font(small()).color(MUTED));
        for kind in Kind::ALL {
            let on = view.kind == Some(kind);
            if buttons::toggle(&mut strip, kind_name(kind), on).clicked() {
                out.push(Action::FilterEpisodeKind((!on).then_some(kind)));
            }
        }
        head_h += MATCHES_H;
        painter.hline(main.x_range(), main.min.y + head_h, Stroke::new(1.0, LINE_SOFT));
    }

    // the output folder's problem, with the way out
    if let Some(problem) = &vm.library.problem {
        let line = Rect::from_min_size(pos2(main.min.x, main.min.y + head_h), vec2(main.width(), PROBLEM_H))
            .shrink2(vec2(PAD, 0.0));
        let mut strip = ui.new_child(
            UiBuilder::new()
                .id_salt("episodes folder problem")
                .max_rect(line)
                .layout(Layout::right_to_left(Align::Center)),
        );
        strip.spacing_mut().item_spacing.x = 8.0;
        if buttons::boxed(&mut strip, "Look again").clicked() {
            out.push(Action::RefreshLibrary);
        }
        if buttons::boxed(&mut strip, "Change folder").clicked() {
            out.push(Action::ChangeFolder);
        }
        strip.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            plain(ui, RichText::new(problem).font(body()).color(TEXT));
            plain(ui, RichText::new(FOLDER_ADVICE).font(small()).color(MUTED));
        });
        head_h += PROBLEM_H;
        painter.hline(main.x_range(), main.min.y + head_h, Stroke::new(1.0, LINE_SOFT));
    }

    // the column names
    let names = Rect::from_min_size(pos2(main.min.x, main.min.y + head_h), vec2(main.width(), COLUMNS_H))
        .shrink2(vec2(PAD + 10.0, 0.0));
    let mut heads = ui.new_child(
        UiBuilder::new()
            .id_salt("episodes columns")
            .max_rect(names)
            .layout(Layout::left_to_right(Align::Center)),
    );
    heads.spacing_mut().item_spacing.x = 0.0;
    for (name, width) in COLUMNS {
        cell(&mut heads, width, |ui| {
            plain(ui, RichText::new(name).font(small()).color(MUTED));
        });
    }

    // the rows
    let list = Rect::from_x_y_ranges(
        main.min.x + PAD..=main.max.x - PAD,
        names.max.y..=(main.max.y - HOW_H).max(names.max.y),
    );
    let mut list_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("episodes list")
            .max_rect(list)
            .layout(Layout::top_down(Align::Min)),
    );
    if shown.is_empty() {
        list_ui.add_space(12.0);
        let words = match view.game {
            Some(Game::BarFight) if view.search.trim().is_empty() => NO_BAR_FIGHT,
            _ => NONE_HERE,
        };
        plain(&mut list_ui, RichText::new(words).font(body()).color(MUTED));
    } else {
        list_ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical()
            .id_salt("episodes rows")
            .auto_shrink(false)
            .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
            .show_rows(&mut list_ui, ROW_H + 1.0, shown.len(), |ui, range| {
                for row in &shown[range] {
                    episode_row(ui, vm, row, selected.is_some_and(|s| s.key() == row.key()), out);
                }
            });
    }
    let how = Rect::from_x_y_ranges(main.min.x + PAD..=main.max.x - PAD, list.max.y..=main.max.y);
    let mut how_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("episodes how")
            .max_rect(how)
            .layout(Layout::left_to_right(Align::Center)),
    );
    plain(&mut how_ui, RichText::new(HOW).font(small()).color(MUTED));
    let note_w = how_ui
        .painter()
        .layout_no_wrap(OLD_ONES.to_owned(), small(), MUTED)
        .size()
        .x;
    if note_w + PAD <= how_ui.available_width() {
        how_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            plain(ui, RichText::new(OLD_ONES).font(small()).color(MUTED));
        });
    }

    // the side panel
    let mut side_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("episodes side")
            .max_rect(side.shrink(PAD))
            .layout(Layout::top_down(Align::Min)),
    );
    ScrollArea::vertical()
        .id_salt("episodes side scroll")
        .auto_shrink(false)
        .show(&mut side_ui, |ui| match selected {
            Some(row) => side_panel(ui, vm, row, out),
            None => {
                wrapped(ui, RichText::new(PICK_ONE).font(body()).color(MUTED));
            }
        });
}

/// One row of the list.
fn episode_row(ui: &mut Ui, vm: &ViewModel, row: &EpisodeRow, chosen: bool, out: &mut Vec<Action>) {
    let key = row.key();
    let words = fight_words(&row.fighters, row.seed);
    let date = local_date(row.made);
    let width = ui.available_width() - buttons::SCROLL_BAR_ROOM;
    ui.push_id(format!("{key:?}"), |ui| {
        let ground = ui.painter().add(egui::Shape::Noop);
        let (rect, response) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::click());
        let name = format!("{words}, {date}");
        response.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, chosen, &name));
        if chosen {
            ui.painter()
                .set(ground, egui::Shape::rect_filled(rect, RADIUS_ROW, SELECTED));
        } else if response.hovered() {
            ui.painter()
                .set(ground, egui::Shape::rect_filled(rect, RADIUS_ROW, HOVER));
        }
        let line = Rect::from_min_size(rect.left_bottom(), vec2(rect.width(), 1.0));
        ui.allocate_rect(line, Sense::hover());
        ui.painter().rect_filled(line, 0.0, LINE_SOFT);

        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect.shrink2(vec2(10.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let cells = &mut child;
        cells.style_mut().interaction.selectable_labels = false;
        cells.spacing_mut().item_spacing.x = 0.0;
        let colour = if chosen { TEXT_STRONG } else { TEXT };
        let [cover_w, fight_w, mode_w, winner_w, seed_w, show_w, made_w, asked_w, _] = COLUMNS.map(|(_, w)| w);
        let mut ticked = None;
        cell(cells, cover_w, |ui| {
            if let Some(frame) = row.folder.as_ref().and_then(|f| vm.library.covers.get(f)) {
                picture(ui, &format!("episode cover {key:?}"), frame, COVER_THUMB, "Cover");
            }
        });
        cell(cells, fight_w, |ui| {
            fighter_bar(ui, colour_of(vm, &row.fighters[0]), 14.0);
            plain(
                ui,
                RichText::new(wording::display_name(&row.fighters[0]))
                    .font(body())
                    .color(colour),
            );
            plain(ui, RichText::new("vs").font(body()).color(MUTED));
            fighter_bar(ui, colour_of(vm, &row.fighters[1]), 14.0);
            plain(
                ui,
                RichText::new(wording::display_name(&row.fighters[1]))
                    .font(body())
                    .color(colour),
            );
        });
        // a Stage Dive's match under its game: "Stage Dive", "Teams 3 v 3"
        cell(cells, mode_w, |ui| match &row.dive {
            Some(dive) if row.game == Game::StageDive => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    plain(ui, RichText::new(game_name(row.game)).font(small()).color(MUTED));
                    plain(ui, RichText::new(dive.words()).font(small()).color(MUTED));
                });
            }
            _ => {
                plain(ui, RichText::new(game_name(row.game)).font(small()).color(MUTED));
            }
        });
        cell(cells, winner_w, |ui| match &row.winner {
            Some(w) => {
                fighter_bar(ui, colour_of(vm, w), 14.0);
                plain(ui, RichText::new(wording::display_name(w)).font(body()).color(colour));
                if let Some(hp) = row.winner_hp {
                    plain(
                        ui,
                        RichText::new(format!("{} HP", hp.round() as i64))
                            .font(small())
                            .color(MUTED),
                    );
                }
            }
            None => {
                plain(ui, RichText::new("—").font(body()).color(MUTED));
            }
        });
        cell(cells, seed_w, |ui| {
            let seed = row.seed.map_or_else(|| "—".to_string(), |s| s.to_string());
            plain(ui, RichText::new(seed).font(body()).color(colour));
        });
        let record = row.id.and_then(|id| vm.history.fight(id));
        cell(cells, show_w, |ui| {
            plain(
                ui,
                RichText::new(show_words(vm, row, record)).font(small()).color(MUTED),
            );
        });
        cell(cells, made_w, |ui| {
            plain(ui, RichText::new(&date).font(body()).color(colour));
        });
        cell(cells, asked_w, |ui| {
            if let Some(n) = row.asked {
                plain(ui, RichText::new(format!("{n} asked")).font(small()).color(MUTED));
            }
        });
        if buttons::tick_box(cells, &format!("Uploaded, {words}"), row.uploaded).clicked() {
            ticked = Some(!row.uploaded);
        }

        if let Some(uploaded) = ticked {
            out.push(Action::TickEpisode {
                key: key.clone(),
                uploaded,
            });
        } else if response.double_clicked() && why_not_reopen(vm, row).is_none() {
            out.push(Action::ReopenEpisode(key.clone()));
        } else if response.clicked() && !chosen {
            out.push(Action::SelectEpisode(key.clone()));
        }
        response.context_menu(|ui| {
            if !chosen {
                out.push(Action::SelectEpisode(key.clone()));
            }
            menu(ui, vm, row, out);
        });
    });
}

/// Whether the row's video is on disk, as the Library found it: only then is there a file to show.
fn on_disk(vm: &ViewModel, row: &EpisodeRow) -> bool {
    row.folder
        .as_ref()
        .is_some_and(|f| vm.library.entries.iter().any(|e| &e.folder == f))
}

/// The right-click menu: Rematch, Post, Show file and Delete.
fn menu(ui: &mut Ui, vm: &ViewModel, row: &EpisodeRow, out: &mut Vec<Action>) {
    let key = row.key();
    if ui.button("Rematch").clicked() {
        out.push(Action::RematchEpisode(key.clone()));
        ui.close();
    }
    match (row.id, why_not_post(vm, row)) {
        (Some(id), None) => {
            if ui.button("Post").clicked() {
                out.push(Action::PostEpisode(id));
                ui.close();
            }
        }
        (_, why) => {
            ui.add_enabled(false, egui::Button::new("Post"))
                .on_disabled_hover_text(why.unwrap_or_default());
        }
    }
    if on_disk(vm, row) && ui.button("Show file").clicked() {
        out.push(Action::ShowEpisodeFile(key.clone()));
        ui.close();
    }
    if ui.button("Delete").clicked() {
        out.push(Action::AskDeleteEpisode);
        ui.close();
    }
}

/// One "name  value" line of the side panel.
fn fact(ui: &mut Ui, name: &str, value: &str) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(80.0, 18.0), Layout::left_to_right(Align::Min), |ui| {
            ui.set_min_width(80.0);
            plain(ui, RichText::new(name).font(small()).color(MUTED));
        });
        wrapped(ui, RichText::new(value).font(body()).color(TEXT));
    });
}

/// The side panel of the selected row.
fn side_panel(ui: &mut Ui, vm: &ViewModel, row: &EpisodeRow, out: &mut Vec<Action>) {
    ui.style_mut().interaction.selectable_labels = false;
    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
    let key = row.key();
    let record = row.id.and_then(|id| vm.history.fight(id));
    let video = record.and_then(|f| f.video.as_ref());
    ui.horizontal_top(|ui| {
        if let Some(frame) = row.folder.as_ref().and_then(|f| vm.library.covers.get(f)) {
            picture(ui, &format!("episode side cover {key:?}"), frame, COVER, "Cover");
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            plain(ui, RichText::new(&row.title).font(section()).color(TEXT));
            let seed = row.seed.map(|s| format!("Seed {s} · ")).unwrap_or_default();
            plain(
                ui,
                RichText::new(format!("{seed}made {}", local_date(row.made)))
                    .font(small())
                    .color(MUTED),
            );
            ui.horizontal(|ui| {
                let words = fight_words(&row.fighters, row.seed);
                if buttons::tick_box(ui, &format!("Uploaded, {words}"), row.uploaded).clicked() {
                    out.push(Action::TickEpisode {
                        key: key.clone(),
                        uploaded: !row.uploaded,
                    });
                }
                plain(ui, RichText::new("Uploaded").font(body()).color(TEXT));
            });
        });
    });
    // the story; a Bar Fight's winner is a team, and its K.O. has a line of its own
    let page = record.and_then(FightRecord::page);
    let balls = record.map_or(1, FightRecord::balls);
    let t_ko = video.and_then(|v| v.t_ko);
    let mut story = Vec::new();
    if let Some(w) = &row.winner {
        let team = wording::team(w, balls);
        let win = if balls > 1 { "win" } else { "wins" };
        story.push(match row.winner_hp {
            Some(hp) => format!("{team} {win} by {} HP", hp.round() as i64),
            None => format!("{team} {win}"),
        });
    }
    if let (Some(t), Game::Boxing) = (t_ko, row.game) {
        story.push(format!("K.O. {}", clock(t)));
    }
    if let Some(n) = video.and_then(|v| v.lead_changes) {
        story.push(wording::plural(u64::from(n), "lead change", "lead changes"));
    }
    fact(
        ui,
        "Fight",
        &if story.is_empty() {
            "—".to_string()
        } else {
            story.join(" · ")
        },
    );
    let tags = video.map(|v| v.tags.join(", ")).filter(|t| !t.is_empty());
    fact(ui, "Story", tags.as_deref().unwrap_or("—"));
    if row.game == Game::BarFight {
        let name = game_name(row.game);
        // (a folder the history has no row for says its game only)
        fact(
            ui,
            "Game",
            &record.map_or_else(|| name.to_string(), |_| format!("{name}, {balls} a side")),
        );
        if let Some(page) = page {
            fact(ui, "Page", &page_words(page));
        }
        let tempo = record.and_then(|f| f.details.as_ref()).map(|d| d.tempo_bpm);
        if let (Some(t), Some(bpm)) = (t_ko, tempo) {
            fact(
                ui,
                "K.O.",
                &format!("turn {}, at {}", bar::turn_of(bpm, t), bar::clock(t)),
            );
        }
    }
    let mut show = show_words(vm, row, record);
    // (a Bar Fight's line-up card always says VS, so its rematch shows no REMATCH)
    if let (Some(seed), Some(_), Game::Boxing) = (row.seed, row.id, row.game)
        && vm
            .history
            .is_rematch(&row.fighters, seed, record.and_then(|f| f.details.as_ref()))
    {
        show.push_str(" · REMATCH");
    }
    fact(ui, "Show", &show);
    let asked = video.and_then(|v| v.request.as_ref()).map(|r| {
        let people = wording::plural(u64::from(r.people), "person", "people");
        if r.handles.is_empty() {
            people
        } else {
            format!("{people} · {}", r.handles.join(", "))
        }
    });
    fact(ui, "Asked by", asked.as_deref().unwrap_or("Nobody asked"));
    let folder = row
        .folder
        .as_ref()
        .and_then(|f| f.file_name())
        .map_or_else(|| "Not on disk".to_string(), |n| n.to_string_lossy().into_owned());
    fact(ui, "Video", &folder);
    ui.add_space(4.0);

    if vm.episodes.asking_delete {
        let what = if row.folder.is_some() {
            " and its video folder"
        } else {
            ""
        };
        wrapped(
            ui,
            RichText::new(format!(
                "Delete {}{what}? This cannot be undone.",
                fight_words(&row.fighters, row.seed)
            ))
            .font(body())
            .color(TEXT),
        );
        ui.horizontal(|ui| {
            if buttons::primary(ui, "Delete").clicked() {
                out.push(Action::DeleteEpisode(key.clone()));
            }
            if buttons::boxed(ui, "Keep it").clicked() {
                out.push(Action::KeepEpisode);
            }
        });
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        match why_not_reopen(vm, row) {
            None => {
                if buttons::boxed(ui, "Reopen").clicked() {
                    out.push(Action::ReopenEpisode(key.clone()));
                }
                key_cap(ui, "Enter");
            }
            Some(why) => {
                buttons::disabled(ui, "Reopen", &why);
            }
        }
        if buttons::boxed(ui, "Rematch").clicked() {
            out.push(Action::RematchEpisode(key.clone()));
        }
        match (row.id, why_not_post(vm, row)) {
            (Some(id), None) => {
                if buttons::boxed(ui, "Post").clicked() {
                    out.push(Action::PostEpisode(id));
                }
            }
            (_, why) => {
                buttons::disabled(ui, "Post", why.unwrap_or_default());
            }
        }
        if on_disk(vm, row) && buttons::boxed(ui, "Show file").clicked() {
            out.push(Action::ShowEpisodeFile(key.clone()));
        }
        if buttons::boxed(ui, "Delete").clicked() {
            out.push(Action::AskDeleteEpisode);
        }
    });
}

#[cfg(test)]
mod tests {
    use egui::{Context, RawInput};

    use super::super::requests::set_now;
    use super::*;
    use crate::fixtures::drawers;
    use crate::model::draft::match_words;

    /// The app's fonts, ready to measure and draw with.
    fn context() -> Context {
        let ctx = Context::default();
        crate::theme::install(&ctx);
        ctx.enable_accesskit();
        ctx
    }

    /// Episodes drawn in a region `size` big: each named thing's words and its left and right edges.
    fn drawn(ctx: &Context, vm: &ViewModel, size: (f32, f32)) -> Vec<(String, f32, f32, f32)> {
        let mut update = None;
        // a few frames, so the fonts are loaded and the layout has settled
        for _ in 0..3 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(size.0, size.1))),
                ..RawInput::default()
            };
            let mut full = ctx.run_ui(input, |ui| show(ui, vm, &mut Vec::new()));
            full.textures_delta.clear();
            update = full.platform_output.accesskit_update.take();
        }
        let nodes = update.expect("an accesskit update").nodes;
        (nodes.into_iter())
            .filter_map(|(_, n)| {
                let words = n.label().or(n.value())?.to_string();
                let b = n.bounds()?;
                Some((words, b.x0 as f32, b.x1 as f32, b.y0 as f32))
            })
            .collect()
    }

    /// Every game's name and every match's words (each head count the setup sheet allows) fit the Mode column
    /// whole, with room before the next column.
    #[test]
    fn the_mode_words_fit_their_column() {
        let ctx = context();
        drawn(&ctx, &drawers::episodes().0, (1440.0, 836.0));
        let mode_w = COLUMNS.iter().find(|(name, _)| *name == "Mode").unwrap().1;
        let mut words: Vec<String> = GAMES.iter().map(|g| game_name(*g).to_string()).collect();
        for kind in Kind::ALL {
            for left in 1..=4 {
                for right in 1..=4 {
                    words.push(match_words(kind, &[left, right]));
                }
            }
            for heads in 3..=6 {
                words.push(match_words(kind, &vec![1; heads]));
            }
        }
        assert!(words.contains(&"Free For All of 6".to_string()));
        for w in words {
            let width = ctx.fonts_mut(|f| f.layout_no_wrap(w.clone(), small(), MUTED)).size().x;
            assert!(width + 8.0 <= mode_w, "{w:?} is {width:.1} wide, Mode {mode_w}");
        }
    }

    /// With Stage Dive's game chip on, its four match chips are drawn whole under the bar, inside the list's width,
    /// at the reference window (1440 wide) and the smallest (1280); the bar's own controls still fit it.
    /// The state chips count the game's videos, and the fixtures have no Stage Dive.
    #[test]
    fn the_match_chips_fit_at_1440_and_1280() {
        let (mut vm, _) = drawers::episodes();
        vm.episodes.game = Some(Game::StageDive);
        for size in [(1440.0, 836.0), (1280.0, 736.0)] {
            let right = size.0 - SIDE_W - PAD;
            let ctx = context();
            set_now(&ctx, drawers::NOW);
            let nodes = drawn(&ctx, &vm, size);
            let find = |words: &str| {
                (nodes.iter().find(|n| n.0 == words)).unwrap_or_else(|| panic!("{words:?} at {size:?}: {nodes:?}"))
            };
            let bar: Vec<&str> = [
                "Search episodes",
                "All 0",
                "This week 0",
                "Any game",
                "Boxing 31",
                "Bar Fight 0",
                "Stage Dive 0",
            ]
            .into();
            let chips = Kind::ALL.map(kind_name);
            for words in bar.into_iter().chain(chips).chain([MATCHES]) {
                let (x0, x1) = (find(words).1, find(words).2);
                assert!(
                    x0 < x1 && x1 <= right,
                    "{words:?} at {size:?}: {x0}..{x1}, the list ends at {right}"
                );
            }
            // the match chips sit on their own line, under the bar
            for chip in chips {
                assert!(find(chip).3 > BAR_H, "{chip:?} at {size:?}");
            }
        }
    }
}
