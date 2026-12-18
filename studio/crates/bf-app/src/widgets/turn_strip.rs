//! The turn strip (design 8.4, the phase 9 sketch's LN2): a Bar Fight read left to right like the match, over the
//! 61 s of the video, where a boxing fight shows its lead ribbon. One block per turn, from its aim to its end (two
//! bars), in the shooter's colour and as tall as the damage it did: a quarter of the strip at least, the whole of it
//! from 225 shown HP (`min(1, 0.25 + damage / 300)` of the strip's height less 6), standing 2 above its bottom. The
//! K.O. turn's block is gold. A turn whose shot only hit cover is a 4 tall outline at the bottom; a turn its side lost
//! (nobody shot) has nothing. A special puts a star at the top of its block (gold for LV2 and LV3, orange for the
//! low special), and each ball a turn popped a white ring, stacked up from the bottom of the block.
//!
//! A Stage Dive's reads the same way (design 8.5, LN2): a block per turn in the mover's colour, from its start to its
//! end (a bar each side of its one, the bar from the story's facts), as tall as the squares its play moved the others
//! (`min(1, 0.25 + squares / 6)`), a star for each special, a white ▼ for each fighter its play sent off (where Bar
//! Fight has its rings), the K.O. turn gold, and a gap for a one on one's round card (a turn with no play).
//!
//! It is 61 tall on the timeline's Story lane (drawn there with [`paint`], where the timeline's scrub owns the input)
//! and 28 tall on a fight card and a review tile ([`small`], which takes no input), with smaller stars and rings.
//!
//! As the ribbon, it never panics and never paints outside its rect, whatever story it is handed: a turn whose time
//! is not a finite number above zero is left out, a damage that is not a finite number counts as none, a block that
//! falls outside the video is left out and one that crosses its end is cut there; a rect that cannot be used draws
//! nothing. Inside a disabled parent the small strip draws everything `FAINT` at full strength.

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

use bf_core::fightfile::Game;

use crate::model::roster::Roster;
use crate::model::story::{StoryView, turn_bar};
use crate::theme::{FAINT, MUTED, RAISED, TEXT_STRONG, rgb};
use crate::widgets::ribbon::{DUR, x_of};

/// The colour of a Free For All's fighter the roster does not know.
const NO_COLOR: [u8; 3] = [0x80, 0x80, 0x80];
/// The K.O. turn's gold, and the low special's star.
pub const GOLD: Color32 = Color32::from_rgb(0xec, 0xbe, 0x54);
pub const LOW: Color32 = Color32::from_rgb(0xff, 0x9a, 0x6a);
/// The K.O. window, in seconds.
const KO_WINDOW: (f32, f32) = (49.0, 53.0);
/// The small strip's height.
const SMALL_H: f32 = 28.0;
/// How far a block stands above the strip's bottom, and the room above its tallest.
const BOTTOM: f32 = 2.0;
const ROOM: f32 = 6.0;
/// A cover-only turn's outline: its height.
const OUTLINE_H: f32 = 4.0;
/// The share of the room the smallest block fills, and the damage that adds the whole room to it.
const LEAST: f32 = 0.25;
const DAMAGE_FULL: f32 = 300.0;
/// The squares a Stage Dive's play moves the others that add the whole room to its block.
const SQUARES_FULL: f32 = 6.0;
/// The gap left at each side of a block.
const GAP: f32 = 1.0;
/// Where the star's middle sits below the strip's top; where the first ring's middle sits above the strip's bottom,
/// and how far apart the rings are stacked.
const STAR_Y: f32 = 6.0;
const RING_Y: f32 = 10.0;
const RING_STEP: f32 = 9.0;
/// The rings' line width.
const RING_W: f32 = 1.5;

/// The sizes of a strip's marks: [`Size::Small`] on the cards and the review tiles, [`Size::Lane`] on the timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Lane,
}

impl Size {
    /// A star's outer radius and a ring's radius.
    fn radii(self) -> (f32, f32) {
        match self {
            Size::Small => (4.0, 3.2),
            Size::Lane => (5.0, 4.0),
        }
    }
}

/// What the strip draws for one turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// The block, or a cover-only turn's outline.
    pub rect: Rect,
    /// The block's fill: the shooter's colour, or gold for the K.O. turn. None for a cover-only turn's outline.
    pub fill: Option<Color32>,
    /// A special's star: its middle and its colour.
    pub star: Option<(Pos2, Color32)>,
    /// The middle of each pop's ring, from the bottom up.
    pub rings: Vec<Pos2>,
    /// A Stage Dive's: the middle of each dive's ▼, from the bottom up (it has no rings).
    pub dives: Vec<Pos2>,
}

/// Whether a strip can be drawn in `rect`: finite, with a finite width and height above zero.
fn usable(rect: Rect) -> bool {
    let size = rect.size();
    rect.is_finite() && size.x.is_finite() && size.y.is_finite() && size.x > 0.0 && size.y > 0.0
}

/// The blocks of `story`'s turns in `rect`, in turn order, each side in its colour in `colors` (by side: left then
/// right, a Free For All's every fighter; a side past the last takes the last). Empty for a story with no turns
/// (boxing) or a rect that cannot be used; every block's rect lies inside `rect`.
pub fn blocks(story: &StoryView, rect: Rect, colors: &[Color32], size: Size) -> Vec<Block> {
    if !usable(rect) {
        return Vec::new();
    }
    let (_, ring_r) = size.radii();
    let x = |t: f32| x_of(t, rect.min.x, rect.width());
    let bottom = rect.max.y - BOTTOM;
    let room = (rect.height() - ROOM).max(0.0);
    let mut out = Vec::with_capacity(story.turns.len());
    // a Stage Dive's turns are two of its bars each, numbered on the clock with no mark for a turn with no play: a
    // story without facts (or with a bar that is no length) has no blocks
    let dive_bar = story
        .dive
        .as_ref()
        .map(|d| d.bar as f32)
        .filter(|b| b.is_finite() && *b > 0.0);
    let full = if story.game == Game::StageDive {
        SQUARES_FULL
    } else {
        DAMAGE_FULL
    };
    for (i, m) in story.turns.iter().enumerate() {
        let t = m.t as f32;
        if m.lost || !t.is_finite() || t <= 0.0 {
            continue;
        }
        // from a bar before its first hit (its aim) to a bar after (its end); a Stage Dive's bar only from its facts
        let bar = if story.game == Game::StageDive {
            dive_bar
        } else {
            turn_bar(i, m.t)
        };
        let Some(bar) = bar else {
            continue;
        };
        let (from, to) = ((t - bar).max(0.0), (t + bar).min(DUR));
        if from >= DUR || to <= from {
            continue;
        }
        let (left, right) = (x(from) + GAP, (x(to) - GAP).max(x(from) + GAP + 1.0));
        let (left, right) = (left.clamp(rect.min.x, rect.max.x), right.clamp(rect.min.x, rect.max.x));
        let middle = (left + right) / 2.0;
        let (rect_of, fill) = if m.cover_only {
            let top = (bottom - OUTLINE_H).max(rect.min.y);
            (Rect::from_x_y_ranges(left..=right, top..=bottom), None)
        } else {
            let damage = if m.damage.is_finite() {
                m.damage.max(0.0) as f32
            } else {
                0.0
            };
            let share = (LEAST + damage / full).min(1.0);
            let top = (bottom - share * room).max(rect.min.y);
            let side = usize::from(m.side).min(colors.len().saturating_sub(1));
            let colour = if m.ko {
                GOLD
            } else {
                colors.get(side).copied().unwrap_or(MUTED)
            };
            (Rect::from_x_y_ranges(left..=right, top..=bottom), Some(colour))
        };
        let star = m.special.as_ref().map(|(level, _)| {
            let colour = if *level == 0 { LOW } else { GOLD };
            (pos2(middle, rect.min.y + STAR_Y), colour)
        });
        // stacked up from the bottom, squeezed where more than fit
        let pops = usize::from(m.pops);
        let lowest = rect.max.y - RING_Y;
        let highest = rect.min.y + ring_r + 1.0;
        let step = if pops > 1 {
            RING_STEP.min(((lowest - highest) / (pops - 1) as f32).max(0.0))
        } else {
            RING_STEP
        };
        let marks: Vec<Pos2> = (0..pops).map(|k| pos2(middle, lowest - k as f32 * step)).collect();
        let (rings, dives) = if story.game == Game::StageDive {
            (Vec::new(), marks)
        } else {
            (marks, Vec::new())
        };
        out.push(Block {
            rect: rect_of.intersect(rect),
            fill,
            star,
            rings,
            dives,
        });
    }
    out
}

/// A filled five-pointed star of outer radius `r` round `c`, its first point up.
fn star(c: Pos2, r: f32, colour: Color32) -> Vec<Shape> {
    let points: Vec<Pos2> = (0..10)
        .map(|i| {
            let q = if i % 2 == 0 { r } else { r * 0.45 };
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            pos2(c.x + q * a.cos(), c.y + q * a.sin())
        })
        .collect();
    // a fan of triangles from the middle: the star is not convex
    (0..10)
        .map(|i| Shape::convex_polygon(vec![c, points[i], points[(i + 1) % 10]], colour, Stroke::NONE))
        .collect()
}

/// A filled ▼ of half-width `r` round `c`.
fn dive_mark(c: Pos2, r: f32, colour: Color32) -> Shape {
    let points = vec![
        pos2(c.x - r, c.y - r * 0.8),
        pos2(c.x + r, c.y - r * 0.8),
        pos2(c.x, c.y + r),
    ];
    Shape::convex_polygon(points, colour, Stroke::NONE)
}

/// Draws the strip of `story` in `rect` with `painter`: the K.O. window when `ko_window` (the timeline's), then the
/// blocks with their stars and rings (a Stage Dive's ▼s), the sides in the fighters' `colors` (by side, as
/// [`side_colors`] gives them). Nothing is drawn outside `rect`, and nothing at all when `rect` cannot be used.
pub fn paint(painter: &Painter, rect: Rect, story: &StoryView, colors: &[[u8; 3]], ko_window: bool) {
    let colors: Vec<Color32> = colors.iter().map(|&c| rgb(c)).collect();
    paint_in(painter, rect, story, &colors, None, ko_window, Size::Lane);
}

/// The colour of each side of `story`, by side: `two` (the pair's, left then right) for the first two, and for a
/// Stage Dive's third side on (a Free For All's) its fighter's colour in `roster` (grey for one the roster does not
/// know).
pub fn side_colors(story: &StoryView, two: [[u8; 3]; 2], roster: Option<&Roster>) -> Vec<[u8; 3]> {
    let mut colors = two.to_vec();
    if story.game == Game::StageDive
        && let Some(d) = &story.dive
    {
        colors.extend(d.keys.iter().skip(2).map(|key| {
            roster
                .and_then(|r| r.fighters.iter().find(|f| &f.name == key))
                .map_or(NO_COLOR, |f| f.color)
        }));
    }
    colors
}

/// [`paint`] with the colours given; `all` draws every mark in one colour (a disabled strip).
fn paint_in(
    painter: &Painter,
    rect: Rect,
    story: &StoryView,
    colors: &[Color32],
    all: Option<Color32>,
    ko_window: bool,
    size: Size,
) {
    if !usable(rect) {
        return;
    }
    let painter = painter.with_clip_rect(rect);
    if ko_window {
        let x = |t: f32| x_of(t, rect.min.x, rect.width()).round();
        let window = Rect::from_x_y_ranges(x(KO_WINDOW.0)..=x(KO_WINDOW.1), rect.y_range());
        painter.rect_filled(window.intersect(rect), 0.0, RAISED);
    }
    let (star_r, ring_r) = size.radii();
    for b in blocks(story, rect, colors, size) {
        match b.fill {
            Some(fill) => painter.rect_filled(b.rect, 1.0, all.unwrap_or(fill)),
            None => painter.rect_stroke(
                b.rect,
                1.0,
                Stroke::new(1.0, all.unwrap_or(MUTED)),
                egui::StrokeKind::Inside,
            ),
        };
        if let Some((c, colour)) = b.star {
            painter.extend(star(c, star_r, all.unwrap_or(colour)));
        }
        for c in b.rings {
            painter.circle_stroke(c, ring_r, Stroke::new(RING_W, all.unwrap_or(TEXT_STRONG)));
        }
        for c in b.dives {
            painter.add(dive_mark(c, ring_r, all.unwrap_or(TEXT_STRONG)));
        }
    }
}

/// The small strip of a fight card or a review tile: `width` wide (a width that is not a finite number above zero
/// takes no room) and 28 tall, with no K.O. window. It takes no input. Inside a disabled parent it draws everything
/// `FAINT`.
pub fn small(ui: &mut Ui, story: &StoryView, colors: &[[u8; 3]], width: f32) -> Response {
    let width = if width.is_finite() { width.max(0.0) } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(width, SMALL_H), Sense::hover());
    if ui.is_rect_visible(rect) {
        let mut painter = ui.painter().clone();
        let all = if ui.is_enabled() {
            None
        } else {
            // Drawn FAINT here, at full strength, not faded by egui.
            painter.set_opacity(1.0);
            Some(FAINT)
        };
        let colors: Vec<Color32> = colors.iter().map(|&c| rgb(c)).collect();
        paint_in(&painter, rect, story, &colors, all, false, Size::Small);
    }
    response
}

#[cfg(test)]
mod tests {
    use bf_story::TurnMark;

    use super::*;

    const LEFT: Color32 = Color32::from_rgb(0xf0, 0xc0, 0x40);
    const RIGHT: Color32 = Color32::from_rgb(0x40, 0x80, 0xf0);

    fn turn(n: u32, side: u8, damage: f64) -> TurnMark {
        TurnMark {
            t: 4.0 * f64::from(n),
            side,
            ball: 0,
            damage,
            friendly: 0.0,
            pops: 0,
            own_pops: 0,
            special: None,
            ko: false,
            cover_only: false,
            through_hole: false,
            lost: false,
        }
    }

    /// Five turns of a Bar Fight whose bars are 2 s long: the left side's plain shot (90 shown HP), the right side's
    /// shot that only hit cover, the left side's LV2 special popping a ball (300 HP), a turn the right side lost, and
    /// the left side's K.O.: its low special popping two balls (150 HP).
    fn story() -> StoryView {
        let mut turns = vec![
            turn(1, 0, 90.0),
            turn(2, 1, 0.0),
            turn(3, 0, 300.0),
            turn(4, 1, 0.0),
            turn(5, 0, 150.0),
        ];
        turns[1].cover_only = true;
        turns[2].special = Some((2, "Drum roll".to_string()));
        turns[2].pops = 1;
        turns[3].lost = true;
        turns[4].special = Some((0, "Last gasp".to_string()));
        turns[4].pops = 2;
        turns[4].ko = true;
        StoryView {
            seed: 7,
            winner: Some(0),
            t_ko: Some(20.0),
            winner_hp: 412.0,
            lead_changes: 0,
            score: 1.0,
            fits: false,
            misses: Vec::new(),
            t_fight: 2.0,
            lead: Vec::new(),
            firsts: Vec::new(),
            hp_x: 10.0,
            lc_t: Vec::new(),
            game: Game::BarFight,
            turns,
            dive: None,
        }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-3
    }

    #[test]
    fn turn_strip_blocks() {
        // 610 wide: 10 px a second; 61 tall: the blocks stand on 59 and fill up to 55 of it
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        let b = blocks(&story(), rect, &[LEFT, RIGHT], Size::Lane);
        assert_eq!(b.len(), 4, "the lost turn has no block: {b:?}");

        // turn 1, 2 s to 6 s: the left side's colour, 0.25 + 90 / 300 of the room
        assert_eq!(b[0].fill, Some(LEFT));
        assert!(
            near(b[0].rect.min.x, 21.0) && near(b[0].rect.max.x, 59.0),
            "{:?}",
            b[0].rect
        );
        assert!(
            near(b[0].rect.max.y, 59.0) && near(b[0].rect.height(), 0.55 * 55.0),
            "{:?}",
            b[0].rect
        );
        assert_eq!((b[0].star, b[0].rings.len()), (None, 0));

        // turn 2 only hit cover: an outline 4 tall at the bottom
        assert_eq!(b[1].fill, None);
        assert!(
            near(b[1].rect.min.y, 55.0) && near(b[1].rect.max.y, 59.0),
            "{:?}",
            b[1].rect
        );
        assert!(
            near(b[1].rect.min.x, 61.0) && near(b[1].rect.max.x, 99.0),
            "{:?}",
            b[1].rect
        );

        // turn 3: the whole room (300 HP), a gold star at the top for its LV2, one ring
        assert_eq!(b[2].fill, Some(LEFT));
        assert!(near(b[2].rect.min.y, 4.0), "{:?}", b[2].rect);
        let middle = 120.0;
        assert_eq!(b[2].star, Some((pos2(middle, 6.0), GOLD)));
        assert_eq!(b[2].rings, [pos2(middle, 51.0)]);

        // turn 5, the K.O.: gold, the low special's orange star, two rings stacked 9 apart
        let middle = 200.0;
        assert_eq!(b[3].fill, Some(GOLD));
        assert_eq!(b[3].star, Some((pos2(middle, 6.0), LOW)));
        assert_eq!(b[3].rings, [pos2(middle, 51.0), pos2(middle, 42.0)]);

        // every block inside the strip
        assert!(b.iter().all(|b| rect.contains_rect(b.rect)));
    }

    #[test]
    fn the_small_strip_squeezes_its_rings() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(305.0, SMALL_H));
        let mut s = story();
        s.turns[4].pops = 4;
        let b = blocks(&s, rect, &[LEFT, RIGHT], Size::Small);
        let rings = &b[3].rings;
        assert_eq!(rings.len(), 4);
        assert!(near(rings[0].y, 38.0), "{rings:?}");
        // the highest ring stays inside: its middle a ring's radius and 1 below the top
        assert!(near(rings[3].y, 20.0 + 3.2 + 1.0), "{rings:?}");
        assert!(b.iter().all(|b| rect.contains_rect(b.rect)));
    }

    #[test]
    fn what_cannot_be_drawn_is_left_out() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        // boxing has no turns
        let boxing = StoryView {
            game: Game::Boxing,
            turns: Vec::new(),
            ..story()
        };
        assert!(blocks(&boxing, rect, &[LEFT, RIGHT], Size::Lane).is_empty());
        // a turn whose time is not a number, and one after the video's end
        let mut s = story();
        s.turns[0].t = f64::NAN;
        s.turns[2].damage = f64::INFINITY;
        s.turns[4].t = 99.0;
        let b = blocks(&s, rect, &[LEFT, RIGHT], Size::Lane);
        assert_eq!(b.len(), 2, "{b:?}");
        assert!(
            near(b[1].rect.height(), 0.25 * 55.0),
            "a damage that is no number counts as none"
        );
        // a rect that cannot be used
        for bad in [
            Rect::NOTHING,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 61.0)),
            Rect::from_min_max(pos2(f32::NAN, 0.0), pos2(10.0, 10.0)),
        ] {
            assert!(blocks(&story(), bad, &[LEFT, RIGHT], Size::Lane).is_empty(), "{bad:?}");
        }
    }

    #[test]
    fn turn_strip_dives() {
        // a one on one, bars 2 s long: turn 1 (a push of 3 squares sending the TUBA off), turn 2 a turn with no play
        // (no mark), turn 3 the round card, turn 4 the TUBA's LV2 moving nobody, turn 5 the K.O.: the FLUTE's LOW
        // sending two off
        let mut dive = crate::seam::sample::dive_story(7);
        dive.dive.as_mut().expect("facts").bar = 2.0;
        let mut turns = vec![turn(1, 0, 3.0), turn(3, 1, 0.0), turn(4, 1, 0.0), turn(5, 0, 0.0)];
        turns[0].pops = 1;
        turns[1].lost = true;
        turns[2].special = Some((2, "Oompah".to_string()));
        turns[3].special = Some((0, "Whistle".to_string()));
        turns[3].pops = 2;
        turns[3].ko = true;
        let s = StoryView { turns, ..dive };
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        let b = blocks(&s, rect, &[LEFT, RIGHT], Size::Lane);
        assert_eq!(b.len(), 3, "the round card is a gap: {b:?}");

        // turn 1, 2 s to 6 s: the mover's colour, 0.25 + 3 / 6 of the room, a ▼ and no ring
        assert_eq!(b[0].fill, Some(LEFT));
        assert!(
            near(b[0].rect.min.x, 21.0) && near(b[0].rect.max.x, 59.0),
            "{:?}",
            b[0].rect
        );
        assert!(near(b[0].rect.height(), 0.75 * 55.0), "{:?}", b[0].rect);
        assert_eq!(
            (b[0].dives.as_slice(), b[0].rings.len()),
            ([pos2(40.0, 51.0)].as_slice(), 0)
        );

        // turn 4, 14 s to 18 s (the bar from the facts, not from its place in the marks): a star, no ▼
        assert_eq!(b[1].fill, Some(RIGHT));
        assert!(
            near(b[1].rect.min.x, 141.0) && near(b[1].rect.max.x, 179.0),
            "{:?}",
            b[1].rect
        );
        assert!(near(b[1].rect.height(), 0.25 * 55.0), "{:?}", b[1].rect);
        assert_eq!(b[1].star, Some((pos2(160.0, 6.0), GOLD)));
        assert!(b[1].dives.is_empty());

        // turn 5, the K.O.: gold, the LOW's orange star, two ▼s stacked 9 apart
        assert_eq!(b[2].fill, Some(GOLD));
        assert_eq!(b[2].star, Some((pos2(200.0, 6.0), LOW)));
        assert_eq!(b[2].dives, [pos2(200.0, 51.0), pos2(200.0, 42.0)]);
        assert!(b.iter().all(|b| rect.contains_rect(b.rect) && b.rings.is_empty()));
    }

    #[test]
    fn a_free_for_alls_blocks_take_each_movers_colour() {
        // a Free For All of three (bars 2 s long): the FLUTE, the TUBA and the CELLO each move once
        let mut dive = crate::seam::sample::dive_story(7);
        let facts = dive.dive.as_mut().expect("facts");
        facts.bar = 2.0;
        facts.kind = bf_stagedive::lineup::Kind::FreeForAll;
        facts.keys = ["FLUTE", "TUBA", "CELLO"].map(String::from).to_vec();
        let s = StoryView {
            turns: vec![turn(1, 0, 1.0), turn(2, 1, 1.0), turn(3, 2, 1.0)],
            ..dive
        };
        let roster = crate::seam::sample::roster();
        let colour = |name: &str| roster.fighters.iter().find(|f| f.name == name).unwrap().color;
        let two = [colour("FLUTE"), colour("TUBA")];

        // the third fighter's block is in its own colour, not the right fighter's
        let colors = side_colors(&s, two, Some(&roster));
        assert_eq!(colors, [two[0], two[1], colour("CELLO")]);
        let colors: Vec<Color32> = colors.iter().map(|&c| rgb(c)).collect();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        let fills: Vec<_> = blocks(&s, rect, &colors, Size::Lane).iter().map(|b| b.fill).collect();
        assert_eq!(fills, [Some(colors[0]), Some(colors[1]), Some(colors[2])]);
        assert_ne!(colors[2], colors[1]);
        // a fighter the roster does not know is grey
        assert_eq!(side_colors(&s, two, None)[2], NO_COLOR);

        // boxing's and Bar Fight's strips keep the pair's two colours
        assert_eq!(side_colors(&story(), two, Some(&roster)), two);
        // a Stage Dive of two sides too
        let squads = crate::seam::sample::dive_story(7);
        assert_eq!(side_colors(&squads, two, Some(&roster)), two);
    }

    #[test]
    fn a_stage_dive_without_facts_has_no_blocks() {
        let dive = crate::seam::sample::dive_story(7);
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        assert!(!blocks(&dive, rect, &[LEFT, RIGHT], Size::Lane).is_empty());
        // no facts: no dive bar, so no block (not Bar Fight's index-based bar)
        let bare = StoryView {
            dive: None,
            ..dive.clone()
        };
        assert!(blocks(&bare, rect, &[LEFT, RIGHT], Size::Lane).is_empty());
        // nor a bar that is no length
        let mut no_bar = dive;
        no_bar.dive.as_mut().expect("facts").bar = 0.0;
        assert!(blocks(&no_bar, rect, &[LEFT, RIGHT], Size::Lane).is_empty());
    }
}
