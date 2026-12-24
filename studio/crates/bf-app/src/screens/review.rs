//! The review wall (UR3, Task 8 of the autopilot plan; picture `AP_4` of the autopilot design): three fights of one
//! pair of the run side by side, each looping its highlights, picked with 1, 2 or 3.
//!
//! Layout, inside the workspace: a header (the pair, "Bar Fight" where that is its game, which fights of how many, which
//! pair of the run, its health or the share an uneven pair was made at, and the next pair's state on the right); three
//! tiles side by side, each with its key, winner and HP left, its video at 9:16, its story tags (`story::telling`; each
//! whole or not at all) with its lead changes and K.O. (a Bar Fight's K.O. turn) at the right, its lead curve (a Bar
//! Fight's or a Stage Dive's turn strip, all three on one scale) as wide as the tile's inside, and "Pick n"; nothing of a
//! tile is drawn outside it. Under them the key strip. The heard tile is marked by a
//! 1.5 px `TEXT` outline, never by a colour; the pointer moving onto a tile pushes `Listen(i)` (only then, so Left
//! and Right move the sound off a pointer that rests on a tile).
//!
//! It draws from `vm.review` and the run's pair (`vm.autopilot.book.run`), with the app's three wall pictures
//! (`wall`); a tile without one is a raised box. It pushes `Action::Wall(..)`; the keys are the desk frame's.

use bf_core::fightfile::Game;
use egui::accesskit::Role;
use egui::{
    Align, Label, Layout, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};

use super::autopilot::pair_names;
use super::cards::{named_line, result_parts, tags_line, winner_words};
use super::requests::key_cap;
use crate::model::View;
use crate::model::autopilot::{Run, RunPair, Stage};
use crate::model::draft::game_prefix;
use crate::model::health;
use crate::model::story::{self, StoryView};
use crate::state::review::{WallAction, WallSlot};
use crate::state::{Action, ViewModel};
use crate::theme::{
    CONTROL_H, GROUND, LINE, MUTED, RADIUS, RADIUS_ROW, RAISED, TEXT, TEXT_STRONG, body, small, strong, title,
};
use crate::widgets::buttons;
use crate::widgets::chips::fighter_bar;
use crate::widgets::ribbon::{self, RibbonScale};
use crate::widgets::turn_strip;
use crate::wording;

/// What an empty wall says.
pub const NOTHING: &str = "Nothing waits for your pick.";
/// The key strip's right side.
pub const SOUND_NOTE: &str = "Sound follows the pointer";
/// Why Three more is off: every fight that fits the pair is on the wall.
pub const NO_MORE: &str = "Every fight that fits this pair is already on the wall.";

const PAD_X: f32 = 32.0;
const PAD_TOP: f32 = 20.0;
const HEADER_H: f32 = 64.0;
const STRIP_H: f32 = 44.0;
const TILE_GAP: f32 = 16.0;
const TILE_PAD: f32 = 14.0;
/// Between a tile's lines.
const LINE_GAP: f32 = 8.0;
/// A tile's story: the tags line and the curve, with the gap under each.
const STORY_H: f32 = CONTROL_H + LINE_GAP + turn_strip::SMALL_H + LINE_GAP;
/// Under the video: its gap, the story, Pick.
const BELOW_H: f32 = LINE_GAP + STORY_H + 28.0;
/// Above the video: the key and the winner.
const ABOVE_H: f32 = 30.0 + 10.0;

fn plain(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).selectable(false).truncate())
}

fn push(out: &mut Vec<Action>, action: WallAction) {
    out.push(Action::Wall(action));
}

/// Draws the Review view into the workspace, with the wall's three players' pictures (`wall`) as the app has them.
pub fn show(ui: &mut Ui, vm: &ViewModel, wall: [Option<&TextureHandle>; 3], out: &mut Vec<Action>) {
    ui.style_mut().interaction.selectable_labels = false;
    let full = ui.max_rect();
    let run = vm.autopilot.book.run.as_ref();
    let pair = vm.review.pair.and_then(|i| Some((i, run?.pairs.get(i)?)));
    let (Some(run), Some((at, pair))) = (run, pair) else {
        let mut c = ui.new_child(
            UiBuilder::new()
                .max_rect(full.shrink2(vec2(PAD_X, PAD_TOP)))
                .layout(Layout::top_down(Align::Min)),
        );
        c.spacing_mut().item_spacing.y = 8.0;
        plain(&mut c, RichText::new(NOTHING).font(body()).color(MUTED));
        if buttons::boxed(&mut c, "Open Autopilot").clicked() {
            out.push(Action::Go(View::Autopilot));
        }
        return;
    };
    let names = pair_names(&pair.fighters);
    let inner = Rect::from_min_max(
        pos2(full.min.x + PAD_X, full.min.y + PAD_TOP),
        pos2(full.max.x - PAD_X, full.max.y),
    );
    // the header
    let head = Rect::from_min_size(inner.min, vec2(inner.width(), HEADER_H));
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("wall header")
            .max_rect(head)
            .layout(Layout::top_down(Align::Min)),
    );
    c.spacing_mut().item_spacing.y = 6.0;
    c.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        plain(
            ui,
            RichText::new(wording::pair(&pair.fighters)).font(title()).color(TEXT),
        );
        let first = pair.shown + 1;
        let last = pair.shown + vm.review.slots.len().max(1);
        let game = game_prefix(pair.show.game);
        let words = format!(
            "{game}Fights {first} to {last} of {} · pair {} of {}",
            pair.order.len(),
            at + 1,
            run.pairs.len()
        );
        plain(ui, RichText::new(words).font(small()).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            plain(ui, RichText::new(next_words(run, at)).font(body()).color(TEXT));
        });
    });
    let health_words = match pair.uneven {
        Some((side, share)) => format!(
            "Uneven · {} wins {}%. You ticked it, so it was made at that share.",
            names[side.min(1)],
            (share * 100.0).round()
        ),
        None => (pair.request.as_ref())
            .and_then(|link| vm.requests.rows.iter().find(|r| r.fight == link.fight))
            .map(|row| {
                health::line(
                    &vm.health_on(row, pair.show.game, pair.show.bar),
                    [&names[0], &names[1]],
                )
            })
            .unwrap_or_else(|| "Added by you, not checked".to_string()),
    };
    plain(&mut c, RichText::new(health_words).font(small()).color(MUTED));
    // the tiles
    let tiles = Rect::from_min_max(pos2(inner.min.x, head.max.y), pos2(inner.max.x, inner.max.y - STRIP_H));
    let tile_w = ((tiles.width() - 2.0 * TILE_GAP) / 3.0).floor();
    let colours = [0, 1].map(|k| {
        vm.roster
            .as_ref()
            .and_then(|r| r.fighters.iter().find(|f| f.name == pair.fighters[k]))
            .map_or([0x80; 3], |f| f.color)
    });
    let stories: Vec<_> = vm.review.slots.iter().filter_map(|s| s.story.clone()).collect();
    let scale = RibbonScale::of(&stories);
    let span = turn_strip::shared_span(stories.iter());
    let rects: Vec<Rect> = (0..vm.review.slots.len().min(3))
        .map(|i| {
            Rect::from_min_size(
                pos2(tiles.min.x + i as f32 * (tile_w + TILE_GAP), tiles.min.y),
                vec2(tile_w, tiles.height() - 12.0),
            )
        })
        .collect();
    // The sound moves to a tile when the pointer moves onto it, not every frame it rests there: the wall repaints
    // all the time, and Left and Right must be able to move the sound away from a resting pointer.
    let over = rects.iter().position(|r| ui.rect_contains_pointer(*r));
    let id = egui::Id::unique("bf-app review wall tile under the pointer");
    let before = ui.data(|d| d.get_temp::<Option<usize>>(id)).flatten();
    ui.data_mut(|d| d.insert_temp(id, over));
    if let Some(i) = over
        && over != before
        && i != vm.review.heard
    {
        push(out, WallAction::Listen(i));
    }
    for (i, (slot, rect)) in vm.review.slots.iter().zip(rects).enumerate() {
        tile(ui, vm, &names, colours, (scale, span), i, slot, rect, wall[i], out);
    }
    // the key strip
    let strip = Rect::from_min_max(pos2(inner.min.x, inner.max.y - STRIP_H), inner.max);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt("wall keys")
            .max_rect(strip)
            .layout(Layout::left_to_right(Align::Center)),
    );
    c.spacing_mut().item_spacing.x = 4.0;
    for key in ["1", "2", "3"] {
        key_cap(&mut c, key);
    }
    plain(&mut c, RichText::new("pick").font(small()).color(MUTED));
    c.add_space(12.0);
    key_cap(&mut c, "Left");
    key_cap(&mut c, "Right");
    plain(&mut c, RichText::new("move the sound").font(small()).color(MUTED));
    c.add_space(12.0);
    let review = &vm.review;
    // With three fits or fewer, there is nothing more to show.
    let more = if pair.order.len() > 3 {
        super::desk::keyed(&mut c, "Three more", None, Some("M"), false)
    } else {
        super::desk::keyed_off(&mut c, "Three more", Some("M"), NO_MORE)
    };
    if more.clicked() {
        push(out, WallAction::More);
    }
    for (word, key, on, action) in [
        ("Highlights", "H", review.highlights, WallAction::Highlights),
        ("Skip this pair", "X", false, WallAction::Skip),
        ("Pause all", "Space", review.paused, WallAction::PauseAll),
    ] {
        if super::desk::keyed(&mut c, word, None, Some(key), on).clicked() {
            push(out, action);
        }
    }
    c.with_layout(Layout::right_to_left(Align::Center), |ui| {
        plain(ui, RichText::new(SOUND_NOTE).font(small()).color(MUTED));
    });
}

/// The next pair to pick after the pair at `at`, in words.
fn next_words(run: &Run, at: usize) -> String {
    let later = run
        .pairs
        .iter()
        .enumerate()
        .skip(at + 1)
        .chain(run.pairs.iter().enumerate().take(at));
    let title = |p: &RunPair| wording::pair(&p.fighters);
    for (_, p) in later {
        match p.stage {
            Stage::OnWall | Stage::Skipped => return format!("Next: {} · ready", title(p)),
            Stage::Waiting | Stage::Balancing { .. } | Stage::Searching { .. } => {
                return format!("Next: {} · being found", title(p));
            }
            _ => {}
        }
    }
    "This is the last pair to pick".to_string()
}

/// "12 HP left": what the winner has left at the K.O., as the video's health bars show it (`winner_hp` is in shown
/// HP already).
fn hp_left(s: &StoryView) -> String {
    format!("{} HP left", s.winner_hp.max(0.0).round())
}

/// A tile's K.O.: "K.O. 50.8 s", a Bar Fight's "K.O. turn 13", or "no K.O.".
fn ko_words(s: &StoryView) -> String {
    match (s.t_ko.filter(|t| t.is_finite()), s.game, story::ko_turn(s)) {
        (None, ..) => "no K.O.".to_string(),
        (Some(_), Game::BarFight, Some(n)) => format!("K.O. turn {n}"),
        (Some(t), ..) => format!("K.O. {t:.1} s"),
    }
}

/// One fight of the wall in `rect`.
#[expect(clippy::too_many_arguments, reason = "one tile's parts, each read once")]
fn tile(
    ui: &mut Ui,
    vm: &ViewModel,
    names: &[String; 2],
    colours: [[u8; 3]; 2],
    (scale, span): (RibbonScale, Option<(f32, f32)>),
    i: usize,
    slot: &WallSlot,
    rect: Rect,
    picture: Option<&TextureHandle>,
    out: &mut Vec<Action>,
) {
    let heard = vm.review.heard == i;
    let n = i + 1;
    let response = ui.interact(rect, ui.scope_id().with(("wall tile", i)), Sense::hover());
    let name = format!("Fight {n}");
    response.widget_info(|| WidgetInfo::selected(Role::Group, true, heard, &name));
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS_ROW, GROUND);
    let ring = if heard {
        Stroke::new(1.5, TEXT)
    } else {
        Stroke::new(1.0, LINE)
    };
    painter.rect_stroke(rect, RADIUS_ROW, ring, StrokeKind::Inside);
    let inner = rect.shrink(TILE_PAD);
    let mut c = ui.new_child(
        UiBuilder::new()
            .id_salt(("wall tile body", i))
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    c.set_clip_rect(rect.intersect(ui.clip_rect()));
    c.spacing_mut().item_spacing = vec2(8.0, LINE_GAP);
    let story = slot.story.as_ref();
    // the key and the winner
    c.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let galley = ui.painter().layout_no_wrap(n.to_string(), body(), TEXT);
        let (cap, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
        ui.painter()
            .rect_stroke(cap, RADIUS, Stroke::new(1.0, TEXT), StrokeKind::Inside);
        ui.painter()
            .galley((cap.center() - galley.size() / 2.0).round(), galley, TEXT);
        // a Stage Dive's winners as its result words name them, in their side's colour
        let won = story.and_then(|s| Some((s.winner?, winner_words(s, names)?, s)));
        match won {
            Some((w, _, s)) if s.game == Game::BarFight => {
                fighter_bar(ui, colours[w.min(1)], 16.0);
                let (who, facts) = result_parts(s, names);
                let room = ui.available_width();
                named_line(ui, (&who, &facts), room, (strong(), TEXT_STRONG));
            }
            Some((w, words, s)) => {
                let colour = turn_strip::side_color(s, w, colours, vm.roster.as_ref());
                fighter_bar(ui, colour, 16.0);
                plain(ui, RichText::new(words).font(strong()).color(TEXT_STRONG));
                plain(ui, RichText::new(hp_left(s)).font(small()).color(MUTED));
            }
            None => {
                let words = if slot.problem.is_some() {
                    "This fight could not be made ready"
                } else if story.is_some() {
                    "No K.O."
                } else {
                    "Making it ready"
                };
                plain(ui, RichText::new(words).font(body()).color(MUTED));
            }
        }
    });
    // the video at 9:16
    let room_h = (inner.height() - ABOVE_H - BELOW_H).max(40.0);
    let video_h = room_h.min(inner.width() * 16.0 / 9.0);
    let video_w = (video_h * 9.0 / 16.0).round();
    let (row, _) = c.allocate_exact_size(vec2(inner.width(), video_h), Sense::hover());
    let video = Rect::from_center_size(row.center(), vec2(video_w, video_h));
    let shown = c.interact(video, c.scope_id().with(("wall video", i)), Sense::hover());
    let video_name = format!("Fight {n} video");
    shown.widget_info(|| WidgetInfo::labeled(Role::Image, true, &video_name));
    match picture {
        Some(t) => {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            c.painter().image(t.id(), video, uv, egui::Color32::WHITE);
        }
        None => {
            c.painter().rect_filled(video, RADIUS, RAISED);
        }
    }
    if let Some(problem) = &slot.problem {
        let galley = c
            .painter()
            .layout(problem.clone(), small(), MUTED, video.width() - 16.0);
        c.painter().galley(video.center() - galley.size() / 2.0, galley, MUTED);
    }
    // the tags, lead changes and K.O.
    if let Some(s) = story {
        let w = inner.width();
        let changes = wording::plural(u64::from(s.lead_changes), "lead change", "lead changes");
        let facts = format!("{changes} · {}", ko_words(s));
        tags_line(&mut c, w, &story::telling(s, &[], 0), &facts);
        // the lead curve, or a Bar Fight's or a Stage Dive's turn strip
        match s.game {
            Game::Boxing => ribbon::small(&mut c, s, colours, w, scale),
            Game::BarFight | Game::StageDive => {
                let colours = turn_strip::turn_colors(s, colours, vm.roster.as_ref());
                turn_strip::small(&mut c, s, &colours, names, w, span)
            }
        };
    } else {
        c.add_space(STORY_H);
    }
    c.horizontal(|ui| {
        if story.is_some() {
            if buttons::boxed(ui, &format!("Pick {n}")).clicked() {
                push(out, WallAction::Pick(i));
            }
        } else {
            buttons::disabled(ui, &format!("Pick {n}"), "Its fight is being made ready.");
        }
        if heard {
            plain(ui, RichText::new("Heard").font(small()).color(MUTED));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A story's HP are the ones a person sees already (ten for one of the engine's under the fight rework).
    #[test]
    fn the_hp_left_are_the_videos() {
        let story = |winner_hp, hp_x| StoryView {
            winner_hp,
            hp_x,
            ..crate::seam::sample::story(890)
        };
        assert_eq!(hp_left(&story(4.0, 10.0)), "4 HP left");
        assert_eq!(hp_left(&story(38.0, 1.0)), "38 HP left");
        assert_eq!(hp_left(&story(-0.4, 10.0)), "0 HP left");
    }

    /// A tile's K.O. is its time, or a Bar Fight's K.O. turn.
    #[test]
    fn a_tile_names_the_ko() {
        let boxing = crate::seam::sample::story(890);
        let t = boxing.t_ko.expect("a K.O.");
        assert_eq!(ko_words(&boxing), format!("K.O. {t:.1} s"));
        assert_eq!(ko_words(&crate::seam::sample::bar_story(890)), "K.O. turn 13");
        let none = StoryView {
            t_ko: None,
            ..crate::seam::sample::bar_story(890)
        };
        assert_eq!(ko_words(&none), "no K.O.");
    }
}
