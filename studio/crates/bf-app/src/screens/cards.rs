//! The fight cards (UM4, US12, US6, Task 10): frames, story tags, the pair's ribbon and a star.
//!
//! The header says "Fights", how many fit of how many were checked, "Stop search" while the search runs or "Keep
//! searching" once it was stopped ("Find fights" for the pair the app opened with, which waits), and
//! holds the tag chips ("All 60", "Comeback 9", ..., "Starred 2"); its line
//! wraps when they do not fit, and the cards start under it. The cards are two to a row when the panel is 640 wide
//! or more, else one. A card shows its three frames (grey boxes while they are drawn, none when they failed),
//! "{Winner} wins by {hp} HP · K.O. {m:ss.s}" (a Bar Fight's "Tubas win, 1 left · 6 HP": its strip shows the K.O. turn; a
//! Stage Dive's own words, "Flutes win with 2 left · K.O. 0:50.8"), its story tags (`story::telling`; each whole or not at
//! all) with its lead changes at the right, its ribbon on the pair's scale (a Bar Fight's or a Stage Dive's turn strip) as
//! wide as its frames, and a star; the tag chips are its game's (`story::tags_for`, a Bar Fight's only those that some
//! fight has). A click
//! selects it (its take loads, `SelectSeed`); Enter and S are the desk's keys (`screens::desk::keys`). Each frame the
//! panel pushes `CardsShown` with the seeds on screen when one of them has no pictures asked for yet, so only the
//! cards in view are drawn. Before the search starts the panel says what it waits for: the balance, the owner
//! (the pair the app opened with), or that the pair cannot fight, and why. After a change of a Bar Fight's page a line
//! under the header says that everything starts over, with "Undo" until a fight of the new page is picked.

use bf_core::fightfile::{BarSettings, Game};
use egui::accesskit::Role;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Color32, FontId, Label, Layout, Rect, Response, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::model::draft::{GAMES, Kind};
use crate::model::shortlist::SearchState;
use crate::model::story::{self, StoryTag, StoryView};
use crate::model::take::CardPics;
use crate::screens::match_sheet;
use crate::screens::requests::make_it_words;
use crate::state::{Action, ViewModel};
use crate::theme::{
    CONTROL_H, FAINT, GROUND, HOVER, LINE, LINE_SOFT, MUTED, PANEL, RADIUS, RAISED, SELECTED, TEXT, TEXT_STRONG, body,
    section, small, strong, value as mono,
};
use crate::widgets::buttons;
use crate::widgets::chips::picture;
use crate::widgets::{ribbon, turn_strip};
use crate::wording;

/// The panel's padding, the header's height and the gap between cards.
const PAD: f32 = 12.0;
const HEADER_H: f32 = 40.0;
/// The space above and below the header's lines (one line of buttons is 40 tall with it).
const HEADER_PAD_Y: f32 = 7.0;
const CARD_GAP: f32 = 10.0;
/// Two columns from this panel width.
pub const TWO_COLUMNS_FROM: f32 = 640.0;
/// A card's padding, the gap between its frames and between its lines.
const CARD_PAD: f32 = 8.0;
const FRAME_GAP: f32 = 4.0;
const LINE_GAP: f32 = 6.0;
/// A tag's height and padding, the gap between two and before the words at the line's right; the star's size.
const TAG_H: f32 = 20.0;
const TAG_PAD: f32 = 6.0;
const TAG_GAP: f32 = 4.0;
const FACTS_GAP: f32 = 8.0;
const STAR: f32 = 18.0;
/// The gap between a card's seed, its result and its star.
const WORDS_GAP: f32 = 8.0;
/// A card's lines under its frames: the result and the tags (a line is `CONTROL_H` tall), the ribbon and the gaps. With
/// less the card ends before its strip does.
const LINES_H: f32 = CONTROL_H + LINE_GAP + CONTROL_H + LINE_GAP + turn_strip::SMALL_H;

/// While the pair is balanced, before the search starts.
pub const BALANCING: &str = "Balancing, then the search starts";
/// While the pair the app opened with waits for the owner, and the header's button that starts its work.
pub const WAITING: &str = "Pick a fighter or a request, or find fights for this pair.";
pub const FIND_FIGHTS: &str = "Find fights";
/// The header's search button: while the search runs, and once it was stopped and could go on.
pub const STOP_SEARCH: &str = "Stop search";
pub const KEEP_SEARCHING: &str = "Keep searching";
/// After a change of a Bar Fight's page, and the button that puts the page before it back.
pub const NEW_PAGE: &str = "New page: balance and fights start over.";
pub const UNDO: &str = "Undo";
/// The heading of the fights outside the beat sheet.
pub const OUTSIDE: &str = "Outside the beat sheet";

/// How many columns of cards a panel `width` wide holds.
pub fn columns_for(width: f32) -> usize {
    if width >= TWO_COLUMNS_FROM { 2 } else { 1 }
}

/// A fight's result: "Flute wins by 4 HP · K.O. 0:50.8", or "No K.O." for a fight with none. A Bar Fight's says how many
/// balls the winners kept, "Tubas win, 1 left · 6 HP" (with one ball a side "Tuba wins by 162 HP"); its strip shows the
/// K.O. turn. A Stage Dive's are [`dive_result_parts`].
pub fn result_words(s: &StoryView, names: &[String; 2]) -> String {
    let (who, facts) = result_parts(s, names);
    format!("{who}{facts}")
}

/// [`result_words`] in two parts: the name, which gives way where the line is short, and what follows it, which does not.
pub(super) fn result_parts(s: &StoryView, names: &[String; 2]) -> (String, String) {
    if s.game == Game::StageDive
        && let Some(parts) = dive_result_parts(s)
    {
        return parts;
    }
    let (Some(w), Some(t)) = (s.winner.filter(|&w| w < 2), ko_time(s)) else {
        return (String::new(), "No K.O.".to_string());
    };
    let hp = hp_words(s);
    match (s.game, story::winners_left(s)) {
        (Game::BarFight, Some((balls, left))) if balls > 1 => {
            (wording::team(&names[w], balls), format!(" win, {left} left · {hp} HP"))
        }
        (Game::BarFight, _) => (names[w].clone(), format!(" wins by {hp} HP")),
        (Game::Boxing | Game::StageDive, _) => (names[w].clone(), format!(" wins by {hp} HP · K.O. {}", clock(t))),
    }
}

/// Who won, as the review wall's winner line says it: "Flute wins"; a Stage Dive's side, on whatever side it is: "Flutes
/// win", "Tuba wins". `None` without a winner.
pub fn winner_words(s: &StoryView, names: &[String; 2]) -> Option<String> {
    let w = s.winner?;
    if s.game == Game::StageDive
        && let Some(told) = &s.dive
    {
        return told.won_by(w);
    }
    names.get(w).map(|name| format!("{name} wins"))
}

/// A Stage Dive's result, in [`result_parts`]' two: a team with how many it has left ("Flutes win with 2 left · K.O.
/// 0:50.8"), a fighter of its own with its health left ("Tuba wins by 120 HP · K.O. 0:50.8"); "No K.O." without a winner.
/// `None` for a story without a Stage Dive's facts, which reads as boxing's.
fn dive_result_parts(s: &StoryView) -> Option<(String, String)> {
    let told = s.dive.as_ref()?;
    let (Some((side, won)), Some(t)) = (s.winner.and_then(|w| Some((w, told.won_by(w)?))), ko_time(s)) else {
        return Some((String::new(), "No K.O.".to_string()));
    };
    let how = match told.facts.kind {
        Kind::Teams => format!("with {} left", told.standing(side)),
        Kind::Duel | Kind::FreeForAll => format!("by {} HP", hp_words(s)),
    };
    // (its last word is the verb: "Flutes win", "Flute's team wins")
    let (who, wins) = won.rsplit_once(' ')?;
    Some((who.to_string(), format!(" {wins} {how} · K.O. {}", clock(t))))
}

/// The winner's shown HP, in words.
fn hp_words(s: &StoryView) -> u64 {
    s.winner_hp.max(0.0).round() as u64
}

/// The K.O.'s time, when there is a usable one.
fn ko_time(s: &StoryView) -> Option<f64> {
    s.t_ko.filter(|t| t.is_finite() && *t >= 0.0)
}

/// A time of the video: "0:50.8".
fn clock(t: f64) -> String {
    let tenths = (t * 10.0).round() as u64;
    let (m, s10) = (tenths / 600, tenths % 600);
    format!("{m}:{:02}.{}", s10 / 10, s10 % 10)
}

/// `name` and `facts` on one line `width` wide at most: a line too long cuts the name ("Sub-contrabass sa... win, 1 left").
pub(super) fn named_line(ui: &mut Ui, (name, facts): (&str, &str), width: f32, (font, colour): (FontId, Color32)) {
    let facts = ui.painter().layout_no_wrap(facts.to_owned(), font.clone(), colour);
    let mut job = LayoutJob::simple_singleline(name.to_owned(), font, colour);
    job.wrap = TextWrapping::truncate_at_width((width - facts.size().x).max(0.0));
    let name = ui.painter().layout_job(job);
    ui.spacing_mut().item_spacing.x = 0.0;
    ui.add(Label::new(name).selectable(false));
    ui.add(Label::new(facts).selectable(false));
}

/// The tag chips' words in `game`: the tag's own, for Boxing "Last-second" for the last-second swing.
fn chip_words(tag: StoryTag, game: Game) -> &'static str {
    match (tag, game) {
        (StoryTag::LastSecondSwing, Game::Boxing) => "Last-second",
        (other, _) => other.words(),
    }
}

/// The fights the cards show: those that fit the beat sheet that the tag filter and Starred let through, then,
/// with `show_outside`, those that do not.
fn shown(vm: &ViewModel) -> (Vec<&StoryView>, Vec<&StoryView>) {
    let pass = |s: &&StoryView| {
        vm.desk.tag.is_none_or(|t| story::tags(s).contains(&t))
            && (!vm.desk.starred_only || vm.desk.stars.contains(&s.seed))
    };
    let fits = vm.shortlist.rows.iter().filter(|s| s.fits).filter(pass).collect();
    let outside = if vm.filters.show_outside {
        vm.shortlist.rows.iter().filter(|s| !s.fits).filter(pass).collect()
    } else {
        Vec::new()
    };
    (fits, outside)
}

/// The right panel's fights (`RightPanel::Cards`).
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, PANEL);
    // the header's line wraps when its chips do not fit, and the cards start under however many lines it takes
    // (as `horizontal_wrapped` does: the first line's height is the room given, the lines after it grow below)
    let header = Rect::from_min_size(
        pos2(full.min.x + PAD, full.min.y + HEADER_PAD_Y),
        vec2(full.width() - 2.0 * PAD, HEADER_H - 2.0 * HEADER_PAD_Y),
    );
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("cards header")
            .max_rect(header)
            .layout(Layout::left_to_right(Align::Center).with_main_wrap(true)),
    );
    let all: Vec<&StoryView> = vm.shortlist.rows.iter().filter(|s| s.fits).collect();
    let rare = Rare {
        counts: story::tag_counts(vm.draft.game, &all),
        all: all.len(),
    };
    header_row(&mut c, vm, &rare, out);
    let header_bottom = (c.min_rect().max.y + HEADER_PAD_Y).max(full.min.y + HEADER_H);
    ui.painter()
        .hline(full.x_range(), header_bottom - 0.5, Stroke::new(1.0, LINE_SOFT));
    let mut top = header_bottom;
    if let Some(before) = vm.desk.page_before.filter(|_| vm.draft.game == Game::BarFight) {
        top += new_page_line(ui, pos2(full.min.x + PAD, top), header.width(), before, out);
    }
    let list = Rect::from_min_max(pos2(full.min.x, top), full.max);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("cards list")
            .max_rect(list)
            .layout(Layout::top_down(Align::Min)),
    );
    c.set_clip_rect(list.intersect(ui.clip_rect()));
    if let Some(problem) = vm.fight_problem.as_ref().filter(|_| vm.pair_has_no_moves()) {
        without_moves(&mut c, vm, list, problem, out);
        return;
    }
    let (fits, outside) = shown(vm);
    let before_the_search = vm.shortlist.state == SearchState::Idle && vm.shortlist.rows.is_empty();
    if vm.balance.running.is_some() || before_the_search {
        let words = match &vm.fight_problem {
            Some(problem) => problem,
            None if vm.waiting => WAITING,
            None => BALANCING,
        };
        let mut inner = c.new_child(UiBuilder::new().max_rect(list.shrink(PAD)));
        // a Stage Dive its stage does not do for says why, and offers one that does
        if vm.draft.game == Game::StageDive && !vm.waiting && match_sheet::verdict(vm).wrong {
            match_sheet::verdict_line(&mut inner, vm, out);
            return;
        }
        inner.add(Label::new(RichText::new(words).font(body()).color(MUTED)).selectable(false));
        return;
    }
    let columns = columns_for(list.width());
    let mut on_screen = Vec::new();
    let area = ScrollArea::vertical()
        .id_salt("cards scroll")
        .auto_shrink([false, false]);
    buttons::scrolled(&mut c, area, |ui| {
        let width = ui.available_width() - 2.0 * PAD;
        ui.add_space(PAD);
        if fits.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(PAD);
                let words = if vm.shortlist.rows.iter().any(|s| s.fits) {
                    "No fight here has this tag."
                } else {
                    "No fights fit the beat sheet yet."
                };
                ui.add(Label::new(RichText::new(words).font(body()).color(MUTED)).selectable(false));
            });
        }
        grid(ui, vm, &fits, &rare, (columns, width), &mut on_screen, out);
        if !outside.is_empty() {
            ui.add_space(CARD_GAP);
            ui.horizontal(|ui| {
                ui.add_space(PAD);
                ui.add(Label::new(RichText::new(OUTSIDE).font(section()).color(TEXT)).selectable(false));
            });
            ui.add_space(CARD_GAP);
            grid(ui, vm, &outside, &rare, (columns, width), &mut on_screen, out);
        }
        ui.add_space(PAD);
    });
    if on_screen.iter().any(|seed| !vm.pictures.cards.contains_key(seed)) {
        out.push(Action::CardsShown(on_screen));
    }
}

/// In the fights' place for a pair the game has no moves for: why (the one place on the screen that says it whole) and
/// the same two in the other game.
fn without_moves(ui: &mut Ui, vm: &ViewModel, list: Rect, problem: &str, out: &mut Vec<Action>) {
    let mut c = ui.new_child(
        UiBuilder::new()
            .max_rect(list.shrink(PAD))
            .layout(Layout::top_down(Align::Min)),
    );
    c.spacing_mut().item_spacing.y = 12.0;
    c.add(Label::new(RichText::new(problem).font(body()).color(TEXT)).selectable(false));
    let has_moves = |game: &Game| vm.no_moves(&vm.draft.fighters, *game).is_none();
    if let Some(game) = GAMES.into_iter().find(has_moves)
        && buttons::boxed(&mut c, make_it_words(game)).clicked()
    {
        out.push(Action::SetGame(game));
    }
}

/// What a change of a Bar Fight's page did, from `at` across `width`, with "Undo", which puts the page `before` it back;
/// gives its height. It stands while nothing was picked on the new page (`DeskView::page_before`).
fn new_page_line(ui: &mut Ui, at: egui::Pos2, width: f32, before: BarSettings, out: &mut Vec<Action>) -> f32 {
    let line = Rect::from_min_size(pos2(at.x, at.y + HEADER_PAD_Y), vec2(width, CONTROL_H));
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("new page")
            .max_rect(line)
            .layout(Layout::right_to_left(Align::Center)),
    );
    let back = format!(
        "Back to {} a side, cover {} and note heads {}",
        before.balls,
        wording::percent(before.cover),
        wording::percent(before.mix)
    );
    let undo = buttons::flat(&mut c, UNDO).on_hover_text(back);
    if undo.clicked() {
        out.push(Action::UndoPage);
    }
    c.with_layout(Layout::left_to_right(Align::Center), |ui| {
        let words = RichText::new(NEW_PAGE).font(body()).color(TEXT);
        ui.add(Label::new(words).selectable(false).truncate());
    });
    CONTROL_H + HEADER_PAD_Y
}

/// How rare each tag is among the pair's fights that fit: how many have it, and how many there are ([`story::telling`]).
struct Rare {
    counts: Vec<(StoryTag, usize)>,
    all: usize,
}

/// "Fights", the count, Stop search or Keep searching, and the tag chips with their numbers (`rare`); the line wraps in a
/// narrow panel.
fn header_row(ui: &mut Ui, vm: &ViewModel, rare: &Rare, out: &mut Vec<Action>) {
    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
    ui.add(Label::new(RichText::new("Fights").font(section()).color(TEXT)).selectable(false));
    if vm.pair_has_no_moves() {
        return;
    }
    let count = format!(
        "{} fit of {} checked",
        wording::thousands(u64::from(vm.shortlist.fits_total)),
        wording::thousands(vm.shortlist.checked)
    );
    ui.add(Label::new(RichText::new(count).font(small()).color(MUTED)).selectable(false));
    // stop a search that runs (on every core it may use), or let one that was stopped go on
    match vm.shortlist.state {
        SearchState::Idle if vm.waiting && vm.fight_problem.is_none() => {
            if buttons::boxed(ui, FIND_FIGHTS).clicked() {
                out.push(Action::SearchOn);
            }
        }
        SearchState::Searching => {
            if buttons::boxed(ui, STOP_SEARCH).clicked() {
                out.push(Action::StopSearch);
            }
        }
        SearchState::Stopped => {
            if buttons::boxed(ui, KEEP_SEARCHING).clicked() {
                out.push(Action::SearchOn);
            }
        }
        SearchState::Idle | SearchState::Full => {}
    }
    // (a Bar Fight's chips come with its fights)
    if rare.all == 0 && vm.draft.game == Game::BarFight {
        return;
    }
    ui.add_space(6.0);
    let all_on = vm.desk.tag.is_none() && !vm.desk.starred_only;
    if buttons::toggle(ui, &format!("All {}", rare.all), all_on).clicked() {
        out.push(Action::TagFilter(None));
        if vm.desk.starred_only {
            out.push(Action::StarredOnly(false));
        }
    }
    let game = vm.draft.game;
    for &(tag, n) in &rare.counts {
        let on = vm.desk.tag == Some(tag);
        if n == 0 && !on && game == Game::BarFight {
            continue;
        }
        if buttons::toggle(ui, &format!("{} {n}", chip_words(tag, game)), on).clicked() {
            out.push(Action::TagFilter(if on { None } else { Some(tag) }));
        }
    }
    let starred = vm
        .shortlist
        .rows
        .iter()
        .filter(|s| vm.desk.stars.contains(&s.seed))
        .count();
    let on = vm.desk.starred_only;
    if buttons::toggle(ui, &format!("Starred {starred}"), on).clicked() {
        out.push(Action::StarredOnly(!on));
    }
}

/// The cards of `rows`, `columns` to a row across `width`, noting the seeds of those on screen.
fn grid(
    ui: &mut Ui,
    vm: &ViewModel,
    rows: &[&StoryView],
    rare: &Rare,
    (columns, width): (usize, f32),
    on_screen: &mut Vec<u64>,
    out: &mut Vec<Action>,
) {
    let card_w = ((width - CARD_GAP * (columns as f32 - 1.0)) / columns as f32)
        .floor()
        .max(60.0);
    let frame_w = ((card_w - 2.0 * CARD_PAD - 2.0 * FRAME_GAP) / 3.0).floor();
    let frame_h = (frame_w * 16.0 / 9.0).round();
    let card_h = 2.0 * CARD_PAD + frame_h + LINE_GAP + LINES_H;
    for chunk in rows.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = CARD_GAP;
            ui.add_space(PAD - CARD_GAP);
            for s in chunk {
                let (rect, _) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::hover());
                if ui.is_rect_visible(rect) {
                    on_screen.push(s.seed);
                    card(ui, vm, s, rare, rect, vec2(frame_w, frame_h), out);
                }
            }
        });
        ui.add_space(CARD_GAP);
    }
}

/// One card in `rect`.
fn card(ui: &mut Ui, vm: &ViewModel, s: &StoryView, rare: &Rare, rect: Rect, frame: egui::Vec2, out: &mut Vec<Action>) {
    let names = vm.names();
    let chosen = vm.draft.seed == Some(s.seed);
    let response = ui.interact(rect, ui.scope_id().with(("card", s.seed)), Sense::click());
    let name = format!("Seed {}", s.seed);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &name));
    let painter = ui.painter().clone();
    let fill = if chosen {
        SELECTED
    } else if response.hovered() {
        HOVER
    } else {
        GROUND
    };
    painter.rect_filled(rect, RADIUS, fill);
    let ring = if chosen {
        Stroke::new(1.5, TEXT)
    } else {
        Stroke::new(1.0, LINE)
    };
    painter.rect_stroke(rect, RADIUS, ring, StrokeKind::Inside);
    let inner = rect.shrink(CARD_PAD);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt(("card body", s.seed))
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    c.set_clip_rect(rect.intersect(ui.clip_rect()));
    c.spacing_mut().item_spacing = vec2(FRAME_GAP, LINE_GAP);
    // the three frames
    c.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = FRAME_GAP;
        match vm.pictures.cards.get(&s.seed) {
            Some(CardPics::Ready(frames)) => {
                for (k, f) in frames.iter().take(3).enumerate() {
                    let key = format!("card {} {k} {}", s.seed, vm.pictures.r#gen);
                    picture(ui, &key, f, frame, &format!("Seed {} frame {}", s.seed, k + 1));
                }
            }
            Some(CardPics::Failed) => {
                ui.allocate_exact_size(frame, Sense::hover());
            }
            _ => {
                for _ in 0..3 {
                    let (r, _) = ui.allocate_exact_size(frame, Sense::hover());
                    ui.painter().rect_filled(r, RADIUS, RAISED);
                }
            }
        }
    });
    // the result, with the seed and the star
    c.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = WORDS_GAP;
        ui.add(Label::new(RichText::new(s.seed.to_string()).font(mono()).color(MUTED)).selectable(false));
        let (who, facts) = result_parts(s, &names);
        let room = ui.available_width() - STAR - WORDS_GAP;
        named_line(ui, (&who, &facts), room, (strong(), TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let starred = vm.desk.stars.contains(&s.seed);
            if star(ui, s.seed, starred).clicked() {
                out.push(Action::Star(s.seed));
            }
        });
    });
    // the tags and the lead changes
    let w = inner.width();
    let changes = wording::plural(u64::from(s.lead_changes), "lead change", "lead changes");
    tags_line(&mut c, w, &story::telling(s, &rare.counts, rare.all), &changes);
    // the pair's ribbon, or a Bar Fight's or a Stage Dive's turn strip
    match s.game {
        Game::Boxing => ribbon::small(&mut c, s, vm.colors(), w, vm.ribbon),
        Game::BarFight | Game::StageDive => {
            let colors = turn_strip::turn_colors(s, vm.colors(), vm.roster.as_ref());
            turn_strip::small(&mut c, s, &colors, &names, w, turn_strip::span_of(s))
        }
    };
    if response.clicked() && !chosen {
        out.push(Action::SelectSeed(s.seed));
    }
    if response.has_focus() {
        buttons::widget_ring(ui, rect, f32::from(RADIUS));
    }
}

/// A line `width` wide of a card or a review tile: `facts` ("7 lead changes") at its right, and from its left those of
/// `tags` that fit beside them, each whole or not at all. The line never grows: what comes under it is as wide as the card.
pub(super) fn tags_line(ui: &mut Ui, width: f32, tags: &[StoryTag], facts: &str) {
    let (line, _) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::hover());
    let mut right = ui.new_child(
        UiBuilder::new()
            .id_salt("facts")
            .max_rect(line)
            .layout(Layout::right_to_left(Align::Center)),
    );
    let facts = Label::new(RichText::new(facts).font(small()).color(MUTED)).selectable(false);
    let room = Rect::from_min_max(line.min, pos2(right.add(facts).rect.min.x - FACTS_GAP, line.max.y));
    let mut left = ui.new_child(
        UiBuilder::new()
            .id_salt("tags")
            .max_rect(room)
            .layout(Layout::left_to_right(Align::Center)),
    );
    left.spacing_mut().item_spacing.x = TAG_GAP;
    for tag in tags {
        let galley = left.painter().layout_no_wrap(tag.words().to_owned(), small(), TEXT);
        if left.cursor().min.x + galley.size().x + 2.0 * TAG_PAD <= room.max.x {
            tag_chip(&mut left, tag.words());
        }
    }
}

/// A story tag, outlined.
fn tag_chip(ui: &mut Ui, words: &str) {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), small(), TEXT);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 2.0 * TAG_PAD, TAG_H), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
    ui.painter()
        .rect_stroke(rect, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    let at = pos2(rect.min.x + TAG_PAD, rect.center().y - galley.size().y / 2.0).round();
    ui.painter().galley(at, galley, TEXT);
}

/// A card's star, named "Star seed {n}": filled while starred, an outline otherwise.
fn star(ui: &mut Ui, seed: u64, on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(STAR, STAR), Sense::click());
    let name = format!("Star seed {seed}");
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &name));
    let c = rect.center();
    let points: Vec<_> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { STAR / 2.0 - 1.0 } else { STAR / 5.0 };
            let a = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    let colour = if on {
        TEXT_STRONG
    } else if response.hovered() {
        TEXT
    } else {
        FAINT
    };
    if on {
        for i in 0..10 {
            ui.painter().add(Shape::convex_polygon(
                vec![c, points[i], points[(i + 1) % 10]],
                colour,
                Stroke::NONE,
            ));
        }
    } else {
        ui.painter().add(Shape::closed_line(points, Stroke::new(1.0, colour)));
    }
    if response.has_focus() {
        buttons::widget_ring(ui, rect, 2.0);
    }
    response
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, RawInput, Vec2};

    use super::*;

    #[test]
    fn a_result_reads_as_the_card_says() {
        let mut s = crate::seam::sample::stories().swap_remove(0);
        s.winner = Some(0);
        s.winner_hp = 4.2;
        s.t_ko = Some(50.84);
        let names = ["Flute".to_string(), "Tuba".to_string()];
        assert_eq!(result_words(&s, &names), "Flute wins by 4 HP · K.O. 0:50.8");
        s.t_ko = Some(61.0);
        assert_eq!(result_words(&s, &names), "Flute wins by 4 HP · K.O. 1:01.0");
        s.winner = None;
        assert_eq!(result_words(&s, &names), "No K.O.");
        assert_eq!((columns_for(670.0), columns_for(639.0)), (2, 1));
    }

    /// A Bar Fight's card says how many balls the winners kept; with one ball a side who won and by how much.
    #[test]
    fn a_bar_fights_result_counts_the_balls_left() {
        let mut s = crate::seam::sample::bar_story(890);
        let w = s.winner.expect("a winner");
        let mut names = ["Trumpet".to_string(), "Trumpet".to_string()];
        assert_eq!(result_words(&s, &names), "Trumpets win, 2 left · 412 HP");
        (s.turns[9].pops, s.winner_hp) = (1, 6.2);
        names[w] = "Tuba".to_string();
        assert_eq!(result_words(&s, &names), "Tubas win, 1 left · 6 HP");
        for m in &mut s.turns {
            (m.ball, m.pops) = (0, u8::from(m.ko));
        }
        s.winner_hp = 162.0;
        assert_eq!(result_words(&s, &names), "Tuba wins by 162 HP");
        s.winner = None;
        assert_eq!(result_words(&s, &names), "No K.O.");
    }

    /// The chips say the tag as the cards do; Boxing's keep their short word.
    #[test]
    fn a_chip_says_its_tag() {
        let swing = StoryTag::LastSecondSwing;
        assert_eq!(chip_words(swing, Game::BarFight), "Last-second swing");
        assert_eq!(chip_words(swing, Game::Boxing), "Last-second");
        assert_eq!(chip_words(StoryTag::Stomp, Game::BarFight), "Stomp");
    }

    /// What `draw` paints in a window `size` big.
    fn painted(size: Vec2, mut draw: impl FnMut(&mut Ui)) -> Vec<Shape> {
        let ctx = Context::default();
        crate::theme::install(&ctx);
        let mut shapes = Vec::new();
        // a few frames, so the fonts are loaded and the layout has settled
        for _ in 0..3 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                ..RawInput::default()
            };
            let mut full = ctx.run_ui(input, |ui| draw(ui));
            full.textures_delta.clear();
            shapes = full.shapes.into_iter().map(|s| s.shape).collect();
        }
        shapes
    }

    /// The words `shapes` paint, each with where it stands.
    fn words_of(shapes: &[Shape]) -> Vec<(String, Rect)> {
        let of = |s: &Shape| match s {
            Shape::Text(t) => Some((t.galley.text().to_string(), s.visual_bounding_rect())),
            _ => None,
        };
        shapes.iter().filter_map(of).collect()
    }

    /// A card's turn strip stands inside the card in a narrow and a wide panel, whatever its fight earned, and ends with the
    /// K.O. turn where the card's frames end.
    #[test]
    fn a_bar_fights_ko_turn_stands_inside_its_card() {
        let mut vm = crate::fixtures::recipe::cards();
        vm.draft.game = Game::BarFight;
        let plain = crate::seam::sample::bar_story(890);
        let mut much = plain.clone();
        much.lead_changes = 9;
        much.winner_hp = 6.0;
        much.turns[4].pops = 2;
        for s in [plain, much] {
            vm.shortlist.rows = vec![s];
            for panel in [300.0, 420.0, 640.0] {
                let shapes = painted(vec2(panel, 1400.0), |ui| show(ui, &vm, &mut Vec::new()));
                let filled = |colour: Color32| {
                    let of = move |s: &Shape| match s {
                        Shape::Rect(r) if r.fill == colour => Some(r.rect),
                        _ => None,
                    };
                    shapes.iter().filter_map(of).collect::<Vec<Rect>>()
                };
                let ko = filled(turn_strip::GOLD);
                assert_eq!(ko.len(), 1, "{panel}: {ko:?}");
                let cards = filled(GROUND);
                let card = (cards.iter().find(|c| c.width() > 200.0 && c.contains(ko[0].center())))
                    .unwrap_or_else(|| panic!("{panel}: no card round {:?} in {cards:?}", ko[0]));
                let inner = card.shrink(CARD_PAD);
                assert!(
                    inner.expand(0.5).contains_rect(ko[0]),
                    "{panel}: {:?} in {inner:?}",
                    ko[0]
                );
                assert!(inner.max.x - ko[0].max.x < 2.0, "{panel}: {:?} in {inner:?}", ko[0]);
            }
        }
    }

    /// The line of tags keeps its width whatever it holds: with no tag, one, two and all of them, as wide as in panels of
    /// 300, 420 and 640, nothing is drawn outside it, the lead changes are always there and no tag is cut.
    #[test]
    fn a_line_of_tags_never_grows() {
        let all = story::tags_for(Game::BarFight);
        for width in [252.0, 372.0, 290.0] {
            for n in [0, 1, 2, all.len()] {
                let mut line = Rect::NOTHING;
                let shapes = painted(vec2(900.0, 100.0), |ui| {
                    let drawn = ui.scope(|ui| tags_line(ui, width, &all[..n], "7 lead changes"));
                    line = drawn.response.rect;
                });
                assert!(line.width() <= width, "{width}, {n} tags: the line grew to {line:?}");
                let words = words_of(&shapes);
                assert!(words.iter().any(|(w, _)| w == "7 lead changes"), "{words:?}");
                assert!(words.len() > n.min(1), "{width}, {n} tags: {words:?}");
                for (w, at) in &words {
                    assert!(w == "7 lead changes" || all.iter().any(|t| t.words() == w), "{w}");
                    // (half a pixel for a letter's soft edge)
                    let side = line.x_range().expand(0.5);
                    assert!(
                        side.contains(at.min.x) && side.contains(at.max.x),
                        "{width}, {n} tags: {w} at {at:?}"
                    );
                }
            }
        }
    }

    /// A long name gives way on a short line; how the fight ended is whole.
    #[test]
    fn a_long_name_gives_way_to_the_facts() {
        let facts = " win, 1 left · 21 HP";
        for (width, whole) in [(200.0, false), (400.0, true)] {
            let shapes = painted(vec2(600.0, 60.0), |ui| {
                ui.horizontal(|ui| named_line(ui, ("Sub-contrabass saxes", facts), width, (strong(), TEXT)));
            });
            let words = words_of(&shapes);
            assert_eq!(words.len(), 2, "{words:?}");
            let line = words[0].1.union(words[1].1);
            assert!(line.width() <= width + 1.0, "{width}: {line:?}");
            assert_eq!(words[1].0, facts);
            let elided = shapes.iter().any(|s| matches!(s, Shape::Text(t) if t.galley.elided));
            assert_eq!(elided, !whole, "{width}: {words:?}");
        }
    }

    /// The sample Stage Dive with its facts changed.
    fn told(change: impl FnOnce(&mut story::Told)) -> StoryView {
        let mut s = crate::seam::sample::dive_story(7);
        let mut d = story::Told::clone(s.dive.as_ref().expect("facts"));
        change(&mut d);
        s.dive = Some(std::sync::Arc::new(d));
        s
    }

    /// A Stage Dive's card names its winners as its match does: a team with how many are left, a fighter of its own with
    /// its health.
    #[test]
    fn dive_result_words_read_as_the_card_says() {
        let names = ["Flute".to_string(), "Euphonium".to_string()];
        let mut s = crate::seam::sample::dive_story(7);
        s.t_ko = Some(50.84);
        assert_eq!(result_words(&s, &names), "Flutes win with 1 left · K.O. 0:50.8");
        // a mixed team that lost nobody
        let mut s = told(|d| {
            d.fighters[1].0 = "CLARINET".to_string();
            d.facts.fighters.iter_mut().for_each(|f| f.out = None);
        });
        s.t_ko = Some(50.84);
        assert_eq!(result_words(&s, &names), "Flute's team wins with 3 left · K.O. 0:50.8");
        // a one on one won by the right side, and a Free For All by its third fighter
        for (kind, fighters, w, words) in [
            (
                Kind::Duel,
                &["FLUTE", "EUPHONIUM"][..],
                1,
                "Euphonium wins by 120 HP · K.O. 0:50.8",
            ),
            (
                Kind::FreeForAll,
                &["FLUTE", "HARP", "TUBA"],
                2,
                "Tuba wins by 120 HP · K.O. 0:50.8",
            ),
            (
                Kind::FreeForAll,
                &["TUBA", "HARP", "TUBA"],
                2,
                "Tuba 2 wins by 120 HP · K.O. 0:50.8",
            ),
        ] {
            let mut s = told(|d| {
                d.facts.kind = kind;
                d.fighters = (0u8..)
                    .zip(fighters)
                    .map(|(side, name)| (name.to_string(), side))
                    .collect();
            });
            (s.winner, s.winner_hp, s.t_ko) = (Some(w), 120.3, Some(50.84));
            assert_eq!(result_words(&s, &names), words);
        }
        // no winner
        s.winner = None;
        s.t_ko = None;
        assert_eq!(result_words(&s, &names), "No K.O.");
    }

    /// The review wall's winner line names a Stage Dive's winners as its result words do.
    #[test]
    fn the_wall_names_stage_dive_winners() {
        let names = ["Flute".to_string(), "Euphonium".to_string()];
        let mut s = crate::seam::sample::dive_story(7);
        assert_eq!(winner_words(&s, &names).as_deref(), Some("Flutes win"));
        s.winner = Some(1);
        assert_eq!(winner_words(&s, &names).as_deref(), Some("Euphoniums win"));
        let mut s = told(|d| {
            d.facts.kind = Kind::FreeForAll;
            d.fighters = (0u8..)
                .zip(["FLUTE", "HARP", "TUBA"])
                .map(|(side, name)| (name.to_string(), side))
                .collect();
        });
        s.winner = Some(1);
        assert_eq!(winner_words(&s, &names).as_deref(), Some("Harp wins"));
        s.winner = None;
        assert_eq!(winner_words(&s, &names), None);
        // boxing's: the pair's name
        let mut s = crate::seam::sample::stories().swap_remove(0);
        s.winner = Some(1);
        assert_eq!(winner_words(&s, &names).as_deref(), Some("Euphonium wins"));
    }
}
