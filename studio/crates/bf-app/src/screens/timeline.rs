//! The story timeline (interface reference, section 4): the transport row and the lanes under it.
//!
//! The transport row (30 tall under the panel's 1 px top line, padded 10 at each side, a 1 px `LINE_SOFT` below):
//! the play or pause button, the time ("0:31.40 / 1:01.00"), what the sound is doing when it cannot be heard yet, a
//! spacer, then "Highlights" (H) and "Theatre" (F) with their key caps, "Loop" and "Safe zone"; with Highlights on
//! it says "Highlights: {n} moments, {s} of {ko}". Under it the story, 149 tall: a 120 wide column naming the four
//! lanes, then the lanes, 0 to 61 s left to right: Highlights (the take's highlight moments as bars), the left
//! fighter's first use of each ability (in a Bar Fight every special it fired), Who leads (the ribbon on the pair's scale,
//! `vm.ribbon`; in a Bar Fight or a Stage Dive, Turns: its turn strip, whose turns read in words under the pointer) and
//! the right fighter's, with the 1 px playhead across them all. A Stage Dive can have eight fighters, so its two lanes are
//! Specials (everybody's, in their colours) and Out (who went out). Before a seed is picked the story holds one line
//! saying so and the controls are disabled. While a Bar Fight's pick is drawn its lanes are there already, read off its
//! card, and the row says "Drawing seed {n}".
//!
//! The lanes are one control, "Story timeline" (a slider whose value is the playhead's time in seconds). Pressing on
//! it pushes `ScrubTo` at once and again whenever the time under the pointer changes while it is held; `ScrubEnd`
//! is pushed once when the scrub ends, which is when the button is released (wherever the pointer is then, inside
//! the window or out of it, since a drag keeps the pointer), when the window loses the keyboard focus mid-drag (no
//! release may ever arrive then; the button must be pressed again to scrub again), or when the lanes stop being
//! there (the take was cleared). Times are kept inside the take, 0 to 61 s (`ribbon::t_of`). Only the pointer
//! scrubs: Enter or a screen reader's click on the focused lanes does nothing. Inside a disabled parent the lanes
//! take no input and the keys are left alone.
//!
//! The keys (section 7): Space pushes `PlayPause`, the left and right arrows `Step(-1)` and `Step(1)`, each taken
//! from the widgets so nothing else acts on it too. They do nothing while the transport is not enabled, and nothing
//! while a control other than the story timeline has the keyboard: a text field types them, a button or switch is
//! pressed by Space, and a slider or value field moves by the arrows, so taking them there would do two things at
//! once.
//!
//! While the Music row is open the music lanes of the take follow, in a list that scrolls, each named by a button:
//! clicking a lane's name plays that lane alone (`TransportAction::Solo`), clicking it again plays the mix; the
//! buttons are off while the take has only its mix (`TakeView::lanes_alone`). In Theatre only the transport row is
//! drawn.
//!
//! Nothing here clones the view model or grows with the fight: the story is read where it is, and only its ability
//! marks (a handful) and the ribbon's points are drawn.

use std::borrow::Cow;

use bf_core::fightfile::Game;
use bf_dive::record::Play;
use bf_story::TurnMark;
use bf_story::stage_dive::Mark;
use egui::{
    Align, Color32, Context, EventFilter, Id, Key, Label, Layout, Modifiers, PointerButton, Rect, Response, RichText,
    Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::model::desk::RecipeRow;
use crate::model::story::{AbilityMark, StoryView, highlights};
use crate::model::take::{Lane, SoundState, TransportAction, TransportView};
use crate::model::{FPS, NF};
use crate::preview::clock::{TOTAL, timecode};
use crate::screens::desk::keyed;
use crate::screens::music::clip_x;
use crate::state::{Action, ViewModel};
use crate::theme::{
    BAND_CLIP, FAINT, HAIRLINE, HOVER, LANE_NAME_W, LINE_SOFT, MUTED, ON_LIGHT, RADIUS, TEXT, TEXT_STRONG, TRANSPORT_H,
    body, large_fill, rgb, small, timecode as timecode_font,
};
use crate::widgets::buttons::{self, focus_ring};
use crate::widgets::icons::{self, Icon};
use crate::widgets::ribbon::{self, DUR};
use crate::widgets::turn_strip;
use crate::wording::{self, NO_DEVICE};

/// The line the story holds before a seed is picked.
pub const EMPTY: &str = "The fight's story appears here once you pick a seed.";
/// What the transport says while the sound is being built.
pub const BUILDING: &str = "Building the sound";
/// What hovering a transport control says before there is a take to play.
pub const NO_TAKE: &str = "Pick a seed first.";
/// What hovering a music lane's name says: it plays the lane alone, or the mix again.
pub const PLAY_ALONE: &str = "Click to hear this lane alone";
pub const PLAY_MIX: &str = "Click to hear the whole mix again";
/// Over a lane's name when the take has only its mix (a fight picked again after another one).
pub const MIX_ONLY: &str = "Only the newest fight's lanes can be heard alone. This one has its whole mix.";

/// Side padding of the transport row and of the lane names.
const PAD_X: f32 = 10.0;

/// One mark of the two lanes beside the ribbon: when, its words and its colour.
type LaneMark<'a> = (f32, Cow<'a, str>, Color32);

/// What a lane of the story shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LaneKind {
    /// The take's highlight moments.
    Highlights,
    /// A fighter's first use of each ability (0 left, 1 right).
    Moves(usize),
    /// The lead ribbon; a Bar Fight's or a Stage Dive's turn strip.
    Leads,
}

/// The moves the fighters' lanes name: the first use of each ability; in a Bar Fight every special, at its turn.
fn marks(story: &StoryView) -> Cow<'_, [AbilityMark]> {
    let special = |m: &TurnMark| {
        let (_, name) = m.special.as_ref()?;
        Some(AbilityMark {
            t: m.t as f32,
            who: usize::from(m.side),
            name: wording::move_name(name),
        })
    };
    match story.game {
        Game::Boxing | Game::StageDive => Cow::Borrowed(&story.firsts),
        Game::BarFight => story.turns.iter().filter_map(special).collect(),
    }
}

/// The desk's four lanes (149 tall, the 180 timeline less its transport row): Highlights, the left fighter's
/// abilities, Who leads, the right fighter's abilities.
const DESK_LANES: [(LaneKind, f32); 4] = [
    (LaneKind::Highlights, 28.0),
    (LaneKind::Moves(0), 30.0),
    (LaneKind::Leads, 61.0),
    (LaneKind::Moves(1), 30.0),
];
/// The story lanes' height on the desk.
pub const DESK_STORY_H: f32 = 149.0;
/// A music lane's height on the desk.
const MUSIC_LANE_H: f32 = 20.0;
/// A highlight bar: 8 tall in the middle of its lane, at least 2 wide.
const BAR_H: f32 = 8.0;
const BAR_MIN_W: f32 = 2.0;
/// An ability mark: 2 wide, 14 tall in the middle of its lane, its name 5 after it.
const MARK_W: f32 = 2.0;
const MARK_H: f32 = 14.0;
const NAME_GAP: f32 = 5.0;
/// The room kept between an ability's name and the next mark in its lane.
const NAME_ROOM: f32 = 4.0;
/// Room kept inside the lanes for the focus ring (2 px of gap, then 2 px of ring), so no clip cuts it off.
const RING_ROOM: f32 = 4.0;

/// Where a scrub of the lanes stands, kept between frames.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Scrub {
    Idle,
    /// The button is held on the lanes; the last time sent.
    Held(f32),
    /// The scrub was ended without a release (the window lost the keyboard focus); nothing happens until the
    /// button is let go.
    Ended,
}

/// Draws it into `ui` from `vm`, pushing what the owner does to `out`.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let full = ui.max_rect();
    let scrub_id = ui.make_persistent_id("story timeline");
    if ui.is_enabled() {
        keys(ui.ctx(), &vm.transport, scrub_id, out);
    }

    let top = full.min.y + 1.0;
    let row = Rect::from_min_max(pos2(full.min.x, top), pos2(full.max.x, top + TRANSPORT_H));
    transport_row(ui, vm, row, out);
    ui.painter()
        .hline(row.x_range(), row.max.y - 0.5, Stroke::new(1.0, LINE_SOFT));

    if vm.desk.theatre {
        end_unseen_scrub(ui.ctx(), scrub_id, out);
        return;
    }
    let music_open = vm.desk.open == Some(RecipeRow::Music);
    let story_bottom = if music_open {
        (row.max.y + DESK_STORY_H).min(full.max.y)
    } else {
        full.max.y
    };
    let story_rect = Rect::from_min_max(pos2(full.min.x, row.max.y), pos2(full.max.x, story_bottom));
    if music_open {
        let music_rect = Rect::from_min_max(pos2(full.min.x, story_bottom), full.max);
        music_lanes(ui, vm, music_rect, out);
    }
    let scrubbed = match vm.take.story.as_ref().or_else(|| picked(vm)) {
        Some(story) => {
            story_lanes(ui, vm, story, story_rect, &DESK_LANES, scrub_id, out);
            true
        }
        None => {
            centred_line(ui, story_rect, EMPTY);
            false
        }
    };
    if !scrubbed {
        // The lanes are gone (or never came): a scrub that was going on ends here.
        end_unseen_scrub(ui.ctx(), scrub_id, out);
    }
}

/// The Bar Fight that was picked and is being drawn: its story as its card has it.
fn picked(vm: &ViewModel) -> Option<&StoryView> {
    let picked = |s: &&StoryView| s.game == Game::BarFight && Some(s.seed) == vm.draft.seed;
    vm.shortlist.rows.iter().find(picked).filter(|_| vm.take.loading)
}

/// Space and the arrows, taken from the widgets when they are the transport's (see the module's notes).
fn keys(ctx: &Context, transport: &TransportView, scrub_id: Id, out: &mut Vec<Action>) {
    if !transport.enabled || ctx.text_edit_focused() {
        return;
    }
    if ctx.memory(|m| m.focused()).is_some_and(|id| id != scrub_id) {
        return;
    }
    ctx.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::Space) {
            out.push(Action::Transport(TransportAction::PlayPause));
        }
        for (key, by) in [(Key::ArrowLeft, -1), (Key::ArrowRight, 1)] {
            for _ in 0..input.count_and_consume_key(Modifiers::NONE, key) {
                out.push(Action::Transport(TransportAction::Step(by)));
            }
        }
    });
}

/// The frame the transport shows: the playhead's, kept inside the video; 0 when nothing can be played.
fn shown_frame(transport: &TransportView) -> u32 {
    if transport.enabled {
        transport.frame.min(NF - 1)
    } else {
        0
    }
}

/// What the transport says while Highlights play: "Highlights: {n} moments, {s} of {ko}", the moments' length and
/// the K.O.'s time in seconds with one decimal. `None` while they are off or the take has none.
pub fn highlights_line(vm: &ViewModel) -> Option<String> {
    if !vm.transport.highlights {
        return None;
    }
    let story = vm.take.story.as_ref()?;
    let moments = highlights(story);
    if moments.is_empty() {
        return None;
    }
    let length: f32 = moments.iter().map(|(a, b)| b - a).sum();
    let ko = story.t_ko.unwrap_or(f64::from(DUR));
    Some(format!(
        "Highlights: {}, {} of {}",
        wording::plural(moments.len() as u64, "moment", "moments"),
        wording::seconds(f64::from(length)),
        wording::seconds(ko)
    ))
}

/// The transport row in `row`: play or pause, the time, then the Highlights line or the sound's state on the left;
/// "Highlights", "Theatre", "Loop" and "Safe zone" on the right.
fn transport_row(ui: &mut Ui, vm: &ViewModel, row: Rect, out: &mut Vec<Action>) {
    let t = &vm.transport;
    let inner = row.shrink2(vec2(PAD_X, 0.0));
    let layout = Layout::left_to_right(Align::Center);
    ui.scope_builder(UiBuilder::new().max_rect(inner).layout(layout), |ui| {
        let (icon, name) = if t.playing {
            (Icon::Pause, "Pause")
        } else {
            (Icon::Play, "Play")
        };
        if icons::icon_button(ui, icon, name, t.enabled).clicked() {
            out.push(Action::Transport(TransportAction::PlayPause));
        }
        let time = format!("{} / {TOTAL}", timecode(shown_frame(t)));
        let colour = if t.enabled { TEXT } else { MUTED };
        plain(ui, RichText::new(time).font(timecode_font()).color(colour));
        let highlights_words = highlights_line(vm);
        let sound = match t.sound {
            SoundState::Building => Some(BUILDING),
            SoundState::NoDevice => Some(NO_DEVICE),
            SoundState::None | SoundState::Ready => None,
        }
        .map(str::to_string);
        let drawing = picked(vm).map(|s| format!("Drawing seed {}", s.seed));
        let line = highlights_words.or(sound).or(drawing);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if t.enabled {
                if buttons::toggle(ui, "Safe zone", t.safe_zone).clicked() {
                    out.push(Action::Transport(TransportAction::SetSafeZone(!t.safe_zone)));
                }
                if buttons::toggle(ui, "Loop", t.looping).clicked() {
                    out.push(Action::Transport(TransportAction::SetLoop(!t.looping)));
                }
            } else {
                buttons::disabled(ui, "Safe zone", NO_TAKE);
                buttons::disabled(ui, "Loop", NO_TAKE);
            }
            ui.add_space(6.0);
            if keyed(ui, "Theatre", None, Some("F"), vm.desk.theatre).clicked() {
                out.push(Action::Theatre(!vm.desk.theatre));
            }
            let moments = vm.take.story.as_ref().is_some_and(|s| !highlights(s).is_empty());
            if t.enabled && moments {
                if keyed(ui, "Highlights", None, Some("H"), t.highlights).clicked() {
                    out.push(Action::ToggleHighlights);
                }
            } else {
                buttons::disabled(ui, "Highlights", NO_TAKE);
            }
            ui.spacing_mut().item_spacing.x = 8.0;
            // What the sound is doing takes what is left between the time and the buttons, cut short if it must be.
            if let Some(line) = line {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let text = RichText::new(line).font(small()).color(MUTED);
                    ui.add(Label::new(text).selectable(false).truncate());
                });
            }
        });
    });
}

/// The story of a take in `rect`: the lane names, the lanes (one control), the highlight bars, the ability marks,
/// the ribbon, and the playhead over them all. `kinds`
/// gives the lanes top to bottom with their heights.
#[allow(clippy::too_many_arguments)]
fn story_lanes(
    ui: &mut Ui,
    vm: &ViewModel,
    story: &StoryView,
    rect: Rect,
    kinds: &[(LaneKind, f32)],
    scrub_id: Id,
    out: &mut Vec<Action>,
) {
    let names_right = rect.min.x + LANE_NAME_W;
    let lanes = Rect::from_min_max(pos2(names_right, rect.min.y), rect.max);
    let lane = |kind: LaneKind| {
        let i = kinds.iter().position(|(k, _)| *k == kind)?;
        let y0 = rect.min.y + kinds[..i].iter().map(|(_, h)| h).sum::<f32>();
        Some((y0, y0 + kinds[i].1))
    };

    // The control first, so the words drawn over it take no input from it.
    // Inside a disabled parent it takes no input and says so.
    let enabled = vm.transport.enabled && ui.is_enabled();
    let response = scrub(ui, lanes, scrub_id, enabled, out);
    let seconds = f64::from(shown_frame(&vm.transport)) / f64::from(FPS);
    response.widget_info(|| WidgetInfo::slider(enabled, seconds, "Story timeline"));

    // The lane names.
    let painter = ui.painter().clone();
    painter.vline(names_right - 0.5, rect.y_range(), Stroke::new(1.0, LINE_SOFT));
    let names = vm.names();
    // (a Stage Dive can have eight fighters: its two lanes are everybody's specials, and who went out)
    let told = story.dive.as_deref();
    for &(kind, _) in kinds {
        let name = match kind {
            LaneKind::Highlights => "Highlights",
            LaneKind::Moves(0) if told.is_some() => "Specials",
            LaneKind::Moves(_) if told.is_some() => "Out",
            LaneKind::Moves(k) => names[k].as_str(),
            LaneKind::Leads => match story.game {
                Game::Boxing => "Who leads",
                Game::BarFight | Game::StageDive => "Turns",
            },
        };
        if let Some((y0, y1)) = lane(kind) {
            let cell = Rect::from_min_max(pos2(rect.min.x + PAD_X, y0), pos2(names_right - PAD_X, y1));
            words(ui, cell, RichText::new(name).font(small()).color(MUTED));
        }
    }

    let x_of = |t: f32| ribbon::x_of(t, lanes.min.x, lanes.width());
    // The highlight moments: `TEXT` bars while they play, `FAINT` otherwise (colour is the fighters' alone).
    if let Some((y0, y1)) = lane(LaneKind::Highlights) {
        let colour = if vm.transport.highlights { TEXT } else { FAINT };
        let top = ((y0 + y1 - BAR_H) / 2.0).round();
        for (a, b) in highlights(story) {
            let x0 = x_of(a).round();
            let x1 = x_of(b).round().max(x0 + BAR_MIN_W);
            painter.rect_filled(Rect::from_x_y_ranges(x0..=x1, top..=top + BAR_H), 0.0, colour);
        }
    }

    // The ribbon (a Bar Fight's or a Stage Dive's turn strip), then each fighter's first use of each ability (every one of
    // a Bar Fight's); a Stage Dive's every special, and everybody who went out.
    let colors = vm.colors();
    let (r0, r1) = lane(LaneKind::Leads).unwrap_or((rect.min.y, rect.min.y));
    let ribbon_rect = Rect::from_x_y_ranges(lanes.x_range(), r0..=r1);
    let turn_colors = turn_strip::turn_colors(story, colors, vm.roster.as_ref());
    match story.game {
        Game::Boxing => ribbon::paint(&painter, ribbon_rect, story, colors, true, vm.ribbon),
        Game::BarFight | Game::StageDive => turn_strip::paint(&painter, ribbon_rect, story, &turn_colors),
    }
    let pairs = marks(story);
    let marks: [Vec<LaneMark<'_>>; 2] = match told {
        Some(told) => {
            let color = |f: usize| turn_colors.get(f).map_or(MUTED, |&c| rgb(c));
            let special = |m: &&Mark| matches!(m.play, Play::Move(slot) if slot.special());
            let specials = (told.marks.iter().filter(special)).map(|m| {
                (
                    m.t as f32,
                    m.name.map(wording::display_name).unwrap_or_default().into(),
                    color(m.who),
                )
            });
            let outs = (told.marks.iter())
                .flat_map(|m| m.outs.iter().map(|&f| (m.t as f32, f)))
                .map(|(t, f)| (t, told.name_of(f).into(), color(f)));
            [specials.collect(), outs.collect()]
        }
        None => [0, 1].map(|who| {
            let its = pairs.iter().filter(|m| m.who == who);
            its.map(|m| (m.t, m.name.as_str().into(), rgb(colors[who]))).collect()
        }),
    };
    for (who, marks) in marks.iter().enumerate() {
        let Some((y0, y1)) = lane(LaneKind::Moves(who)) else {
            continue;
        };
        let inside = |t: f32| t.is_finite() && (0.0..=DUR).contains(&t);
        for (t, name, colour) in marks.iter().filter(|m| inside(m.0)) {
            let x = x_of(*t).round().min(lanes.max.x - MARK_W);
            let mark_top = (y0 + (y1 - y0 - MARK_H) / 2.0).round();
            painter.rect_filled(
                Rect::from_min_size(pos2(x, mark_top), vec2(MARK_W, MARK_H)),
                0.0,
                *colour,
            );
            // The name runs up to the next mark in the same lane, or to the end of the lanes.
            let next = (marks.iter().map(|m| m.0))
                .filter(|&other| inside(other) && other > *t)
                .map(|other| x_of(other).round() - NAME_ROOM)
                .fold(lanes.max.x - NAME_ROOM, f32::min);
            let name_left = x + MARK_W + NAME_GAP;
            if next > name_left {
                let cell = Rect::from_min_max(pos2(name_left, y0), pos2(next, y1));
                words(ui, cell, RichText::new(name.as_ref()).font(small()).color(*colour));
            }
        }
    }

    // The playhead, over everything in the lanes.
    let x = x_of(seconds as f32).floor().clamp(lanes.min.x, lanes.max.x - 1.0);
    painter.rect_filled(Rect::from_x_y_ranges(x..=x + 1.0, rect.y_range()), 0.0, TEXT_STRONG);
    if response.has_focus() {
        focus_ring(&painter, lanes.shrink(RING_ROOM));
    }
    // The turn under the pointer, in words.
    let turn = (response.hover_pos())
        .filter(|p| ribbon_rect.contains(*p))
        .and_then(|p| turn_strip::words_at(story, ribbon_rect, (0.0, DUR), p.x, &names));
    if let Some(turn) = turn {
        response.on_hover_text_at_pointer(turn);
    }
}

/// The music lanes of the take in `rect` (while the Music row is open): one row per lane in a list that
/// scrolls, its name a button that plays the lane alone, or the mix again when it is the one heard alone; its clips
/// as on the Music screen. "Building the sound" until the sound is built; nothing before a seed is picked.
fn music_lanes(ui: &mut Ui, vm: &ViewModel, rect: Rect, out: &mut Vec<Action>) {
    ui.painter()
        .hline(rect.x_range(), rect.min.y + 0.5, Stroke::new(1.0, LINE_SOFT));
    let inner = Rect::from_min_max(pos2(rect.min.x, rect.min.y + 1.0), rect.max);
    let Some(music) = &vm.take.music else {
        if vm.take.story.is_some() {
            centred_line(ui, inner, BUILDING);
        }
        return;
    };
    let mut child = ui.new_child(UiBuilder::new().id_salt("desk music lanes").max_rect(inner));
    let area = egui::ScrollArea::vertical()
        .id_salt("desk music lanes scroll")
        .auto_shrink([false, false]);
    buttons::scrolled(&mut child, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for (i, lane) in music.lanes.iter().enumerate() {
            music_lane(ui, vm, lane, i, out);
        }
    });
}

/// One music lane, `MUSIC_LANE_H` tall across `ui`: its name as a button, then its clips.
fn music_lane(ui: &mut Ui, vm: &ViewModel, lane: &Lane, i: usize, out: &mut Vec<Action>) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), MUSIC_LANE_H), Sense::hover());
    let names_right = row.min.x + LANE_NAME_W;
    let painter = ui.painter().clone();
    painter.hline(row.x_range(), row.max.y - 0.5, Stroke::new(1.0, HAIRLINE));
    painter.vline(names_right - 0.5, row.y_range(), Stroke::new(1.0, LINE_SOFT));

    let alone = vm.transport.solo.as_deref() == Some(lane.name.as_str());
    let cell = Rect::from_min_max(
        pos2(row.min.x + PAD_X / 2.0, row.min.y + 1.0),
        pos2(names_right - PAD_X / 2.0, row.max.y - 1.0),
    );
    let enabled = vm.transport.enabled && vm.take.lanes_alone && ui.is_enabled();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let response = ui.interact(cell, ui.scope_id().with(("music lane", i)), sense);
    response.widget_info(|| WidgetInfo::selected(egui::accesskit::Role::Button, enabled, alone, &lane.name));
    let (fill, colour) = if alone {
        (Some(TEXT), ON_LIGHT)
    } else if response.hovered() && enabled {
        (Some(HOVER), TEXT)
    } else {
        (None, MUTED)
    };
    if let Some(fill) = fill {
        painter.rect_filled(cell, RADIUS, fill);
    }
    let text = Rect::from_min_max(pos2(cell.min.x + PAD_X / 2.0, cell.min.y), cell.max);
    words(ui, text, RichText::new(&lane.name).font(small()).color(colour));
    if response.has_focus() {
        focus_ring(&painter, cell);
    }
    let response = response.on_hover_text(if !vm.take.lanes_alone {
        MIX_ONLY
    } else if alone {
        PLAY_MIX
    } else {
        PLAY_ALONE
    });
    if response.clicked() {
        let solo = if alone { None } else { Some(lane.name.clone()) };
        out.push(Action::Transport(TransportAction::Solo(solo)));
    }

    let left = names_right;
    let width = (row.max.x - left).max(0.0);
    let (fill, edge) = match lane.color {
        Some(color) => (large_fill(color), rgb(color)),
        None => (BAND_CLIP, MUTED),
    };
    let clips =
        painter.with_clip_rect(Rect::from_x_y_ranges(left..=row.max.x, row.y_range()).intersect(ui.clip_rect()));
    for &(start, end) in &lane.clips {
        let Some((x0, x1)) = clip_x(start, end, left, width) else {
            continue;
        };
        let top = row.min.y + 3.0;
        clips.rect_filled(Rect::from_x_y_ranges(x0..=x1, top..=row.max.y - 3.0), 0.0, fill);
        clips.rect_filled(Rect::from_x_y_ranges(x0..=x1, top..=top + 1.0), 0.0, edge);
    }
}

/// The lanes as one control: scrubbing with the pointer (see the module's notes), and the arrows kept on it while it
/// has the keyboard.
fn scrub(ui: &mut Ui, lanes: Rect, id: Id, enabled: bool, out: &mut Vec<Action>) -> Response {
    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let response = ui.interact(lanes, id, sense);
    let state_id = id.with("scrub");
    let was = ui.data(|d| d.get_temp::<Scrub>(state_id)).unwrap_or(Scrub::Idle);
    if response.has_focus() {
        // The arrows step the playhead while the lanes have the keyboard; without this egui would also move the
        // focus to a neighbouring control on the same press.
        let filter = EventFilter {
            horizontal_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
    }
    let window_lost =
        ui.input(|i| !i.focused || i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(false))));
    let down = enabled && response.is_pointer_button_down_on();
    // Only the pointer's own click or release counts: Enter (or a screen reader's click) on the focused lanes also
    // makes `clicked()` true, at whatever stale place the pointer last was.
    let released = enabled && (response.clicked_by(PointerButton::Primary) || response.drag_stopped());
    let at = response
        .interact_pointer_pos()
        .map(|p| ribbon::t_of(p.x, lanes.min.x, lanes.width()));
    let send = |out: &mut Vec<Action>, a| out.push(Action::Transport(a));

    let next = match was {
        // Ended without a release: wait for the button to come up.
        Scrub::Ended => {
            if down {
                Scrub::Ended
            } else {
                Scrub::Idle
            }
        }
        _ if window_lost => {
            if matches!(was, Scrub::Held(_)) {
                send(out, TransportAction::ScrubEnd);
            }
            if down { Scrub::Ended } else { Scrub::Idle }
        }
        _ => match (down, released, at) {
            (true, _, Some(t)) => {
                if was != Scrub::Held(t) {
                    send(out, TransportAction::ScrubTo(t));
                }
                Scrub::Held(t)
            }
            (false, true, Some(t)) => {
                // The release (or a press and release in one frame): the last place, then the end.
                if was != Scrub::Held(t) {
                    send(out, TransportAction::ScrubTo(t));
                }
                send(out, TransportAction::ScrubEnd);
                Scrub::Idle
            }
            _ => {
                if matches!(was, Scrub::Held(_)) {
                    send(out, TransportAction::ScrubEnd);
                }
                Scrub::Idle
            }
        },
    };
    if next != was {
        ui.data_mut(|d| d.insert_temp(state_id, next));
    }
    response
}

/// A scrub still held when the lanes are not drawn ends now.
fn end_unseen_scrub(ctx: &Context, scrub_id: Id, out: &mut Vec<Action>) {
    let state_id = scrub_id.with("scrub");
    let was = ctx.data(|d| d.get_temp::<Scrub>(state_id));
    if let Some(was) = was.filter(|&s| s != Scrub::Idle) {
        if matches!(was, Scrub::Held(_)) {
            out.push(Action::Transport(TransportAction::ScrubEnd));
        }
        ctx.data_mut(|d| d.insert_temp(state_id, Scrub::Idle));
    }
}

/// One line of words in `cell`, from its left edge and in the middle of its height, cut short with an ellipsis when
/// it does not fit.
fn words(ui: &mut Ui, cell: Rect, text: RichText) {
    let layout = Layout::left_to_right(Align::Center);
    ui.scope_builder(UiBuilder::new().max_rect(cell).layout(layout), |ui| {
        ui.add(Label::new(text).selectable(false).truncate());
    });
}

/// One centred body `MUTED` line in `rect`.
fn centred_line(ui: &mut Ui, rect: Rect, line: &str) {
    let layout = Layout::centered_and_justified(egui::Direction::LeftToRight);
    let inner = rect.shrink2(vec2(PAD_X, 0.0));
    ui.scope_builder(UiBuilder::new().max_rect(inner).layout(layout), |ui| {
        let text = RichText::new(line).font(body()).color(MUTED);
        ui.add(Label::new(text).selectable(false).truncate());
    });
}

/// Text that is read, not clicked or selected.
fn plain(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).selectable(false));
}
