//! The turn strip (design 8.4, the phase 9 sketch's LN2): a Bar Fight read left to right like the match, over the
//! 61 s of the video, where a boxing fight shows its lead ribbon. One block per turn, from its aim to its end (two
//! bars), in the shooter's colour and as tall as the damage it did: a quarter of the strip at least, the whole of it
//! from 225 shown HP (`min(1, 0.25 + damage / 300)` of the strip's height less 6), standing 2 above its bottom. The
//! K.O. turn's block is gold. A turn whose shot only hit cover is a 4 tall outline at the bottom; a turn its side lost
//! (nobody shot) has nothing. A special puts a star at the top of its block (gold for LV2 and LV3, orange for the
//! low special), and each ball a turn popped a white ring, stacked up from the bottom of the block.
//!
//! A Stage Dive's turns are a bar long and read the same way: a block per turn in the mover's colour (every fighter has
//! its own), as tall as the health its attack took (`min(1, 0.25 + health / 500)`), a star over it for a special, a white
//! ▼ for each fighter that went out (where Bar Fight has its rings) and the K.O. turn gold; a turn that hit nobody is the
//! outline. On the timeline a dot in the colour of each fighter it hit stands at the foot of the block.
//!
//! It is 61 tall on the timeline's Story lane (drawn there with [`paint`], where the timeline's scrub owns the input)
//! and 28 tall on a fight card and a review tile ([`small`], which takes no input), with smaller stars and rings. There a
//! Bar Fight's turns fill the whole width, from the first one's aim to the end of the K.O. turn: nothing comes after it, and
//! on the 61 s of the video a sixth of a narrow card would stand empty.
//!
//! As the ribbon, it never panics and never paints outside its rect, whatever story it is handed: a turn whose time
//! is not a finite number above zero is left out, a damage that is not a finite number counts as none, a block that
//! falls outside the video is left out and one that crosses its end is cut there; a rect that cannot be used draws
//! nothing. Inside a disabled parent the small strip draws everything `FAINT` at full strength.

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

use bf_core::fightfile::Game;
use bf_dive::kit::Slot;
use bf_dive::record::Play;
use bf_story::TurnMark;

use crate::model::roster::Roster;
use crate::model::story::{StoryView, Told, turn_bar};
use crate::theme::{FAINT, GROUND, MUTED, RAISED, TEXT_STRONG, rgb};
use crate::widgets::ribbon::{DUR, x_of};

/// The colour of a fighter the roster does not know.
const NO_COLOR: [u8; 3] = [0x80, 0x80, 0x80];
/// The K.O. turn's gold, and the low special's star.
pub const GOLD: Color32 = Color32::from_rgb(0xec, 0xbe, 0x54);
pub const LOW: Color32 = Color32::from_rgb(0xff, 0x9a, 0x6a);
/// The small strip's height.
const SMALL_H: f32 = 28.0;
/// How far a block stands above the strip's bottom, and the room above its tallest.
const BOTTOM: f32 = 2.0;
const ROOM: f32 = 6.0;
/// The same room in a Stage Dive, whose specials are often its tallest blocks: the star stands clear over each.
const STAR_ROOM: f32 = 14.0;
/// A cover-only turn's outline: its height.
const OUTLINE_H: f32 = 4.0;
/// The share of the room the smallest block fills, and the damage that adds the whole room to it.
const LEAST: f32 = 0.25;
const DAMAGE_FULL: f32 = 300.0;
/// The health a Stage Dive's attack takes that adds the whole room to its block.
const HEALTH_FULL: f32 = 500.0;
/// The gap left at each side of a block.
const GAP: f32 = 1.0;
/// Where the star's middle sits below the strip's top; where the first ring's middle sits above the strip's bottom,
/// and how far apart the rings are stacked.
const STAR_Y: f32 = 6.0;
const RING_Y: f32 = 10.0;
const RING_STEP: f32 = 9.0;
/// The rings' line width.
const RING_W: f32 = 1.5;
/// A dot for a fighter that was hit: its radius, where its middle sits above the strip's bottom and how far apart they are
/// at the most.
const DOT: f32 = 2.5;
const DOT_Y: f32 = 6.0;
const DOT_STEP: f32 = 7.0;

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
    /// A Stage Dive's: the middle of the ▼ of each fighter that went out, from the bottom up (it has no rings).
    pub outs: Vec<Pos2>,
    /// A Stage Dive's on the timeline: a dot for each fighter that was hit, and its colour.
    pub hits: Vec<(Pos2, Color32)>,
}

/// Whether a strip can be drawn in `rect`: finite, with a finite width and height above zero.
fn usable(rect: Rect) -> bool {
    let size = rect.size();
    rect.is_finite() && size.x.is_finite() && size.y.is_finite() && size.x > 0.0 && size.y > 0.0
}

/// Where a strip's blocks stand: the strip's rect, from when to when it runs (seconds of the video), the sizes of its marks
/// and the room over the tallest block (with that under it).
#[derive(Clone, Copy)]
struct Strip {
    rect: Rect,
    span: (f32, f32),
    size: Size,
    room: f32,
}

impl Strip {
    /// From when to when, in seconds, as the block's sides; `None` outside the strip's span.
    fn sides(self, from: f32, to: f32) -> Option<(f32, f32)> {
        let (start, end) = self.span;
        let (from, to) = (from.max(start), to.min(end));
        if !(from < end && to > from) {
            return None;
        }
        let rect = self.rect;
        let x = |t: f32| rect.min.x + (t - start) / (end - start) * rect.width();
        let (left, right) = (x(from) + GAP, (x(to) - GAP).max(x(from) + GAP + 1.0));
        Some((left.clamp(rect.min.x, rect.max.x), right.clamp(rect.min.x, rect.max.x)))
    }

    /// A block `share` of the room tall.
    fn block(self, (left, right): (f32, f32), share: f32) -> Rect {
        let (rect, bottom) = (self.rect, self.rect.max.y - BOTTOM);
        let room = (rect.height() - self.room).max(0.0);
        let top = (bottom - share.min(1.0) * room).max(rect.min.y);
        Rect::from_x_y_ranges(left..=right, top..=bottom).intersect(rect)
    }

    /// The outline of a turn that hit nobody.
    fn outline(self, (left, right): (f32, f32)) -> Rect {
        let (rect, bottom) = (self.rect, self.rect.max.y - BOTTOM);
        let top = (bottom - OUTLINE_H).max(rect.min.y);
        Rect::from_x_y_ranges(left..=right, top..=bottom).intersect(rect)
    }

    fn star(self, middle: f32) -> Pos2 {
        pos2(middle, self.rect.min.y + STAR_Y)
    }

    /// `n` marks stacked up from the bottom at `middle`, squeezed where more than fit.
    fn stack(self, middle: f32, n: usize) -> Vec<Pos2> {
        let (_, ring_r) = self.size.radii();
        let lowest = self.rect.max.y - RING_Y;
        let highest = self.rect.min.y + ring_r + 1.0;
        let step = if n > 1 {
            RING_STEP.min(((lowest - highest) / (n - 1) as f32).max(0.0))
        } else {
            RING_STEP
        };
        (0..n).map(|k| pos2(middle, lowest - k as f32 * step)).collect()
    }
}

/// The blocks of `story`'s turns in `rect`, in turn order, in `colors` (as [`turn_colors`] gives them: the left and the
/// right side's; a Stage Dive's by fighter). Empty for a story with no turns (boxing) or a rect that cannot be used; every
/// block's rect lies inside `rect`.
pub fn blocks(story: &StoryView, rect: Rect, colors: &[Color32], size: Size) -> Vec<Block> {
    if !usable(rect) {
        return Vec::new();
    }
    let room = if story.dive.is_some() { STAR_ROOM } else { ROOM };
    let span = span_of(story, size);
    let strip = Strip { rect, span, size, room };
    match (story.game, &story.dive) {
        (Game::StageDive, Some(told)) => dive_blocks(told, strip, colors),
        (Game::StageDive, None) => Vec::new(),
        _ => bar_blocks(story, strip, colors),
    }
}

/// From when to when a strip runs, in seconds: the video's 61 s, as the timeline's other lanes; on a card or a review tile a
/// Bar Fight's from its first turn's aim to the end of its K.O. turn (of its last turn, without one).
fn span_of(story: &StoryView, size: Size) -> (f32, f32) {
    let turns = || {
        let of = |(i, m): (usize, &TurnMark)| {
            let bar = turn_bar(i, m.t)?;
            Some((m.ko, (m.t as f32 - bar).max(0.0), (m.t as f32 + bar).min(DUR)))
        };
        story.turns.iter().enumerate().filter_map(of)
    };
    let last = turns().find(|&(ko, ..)| ko).or_else(|| turns().last());
    match (size, story.game, turns().next(), last) {
        (Size::Small, Game::BarFight, Some((_, from, _)), Some((_, _, to))) if to > from => (from, to),
        _ => (0.0, DUR),
    }
}

/// A Bar Fight's blocks.
fn bar_blocks(story: &StoryView, strip: Strip, colors: &[Color32]) -> Vec<Block> {
    let mut out = Vec::with_capacity(story.turns.len());
    for (i, m) in story.turns.iter().enumerate() {
        let t = m.t as f32;
        if m.lost || !t.is_finite() || t <= 0.0 {
            continue;
        }
        // from a bar before its first hit (its aim) to a bar after (its end)
        let Some(sides) = turn_bar(i, m.t).and_then(|bar| strip.sides(t - bar, t + bar)) else {
            continue;
        };
        let middle = (sides.0 + sides.1) / 2.0;
        let (rect, fill) = if m.cover_only {
            (strip.outline(sides), None)
        } else {
            let damage = if m.damage.is_finite() {
                m.damage.max(0.0) as f32
            } else {
                0.0
            };
            let side = usize::from(m.side).min(colors.len().saturating_sub(1));
            let colour = if m.ko {
                GOLD
            } else {
                colors.get(side).copied().unwrap_or(MUTED)
            };
            (strip.block(sides, LEAST + damage / DAMAGE_FULL), Some(colour))
        };
        out.push(Block {
            rect,
            fill,
            star: (m.special.as_ref()).map(|(level, _)| (strip.star(middle), if *level == 0 { LOW } else { GOLD })),
            rings: strip.stack(middle, usize::from(m.pops)),
            outs: Vec::new(),
            hits: Vec::new(),
        });
    }
    out
}

/// A Stage Dive's blocks: one for each bar, its turn.
fn dive_blocks(told: &Told, strip: Strip, colors: &[Color32]) -> Vec<Block> {
    let color = |f: usize| colors.get(f).copied().unwrap_or(MUTED);
    let mut out = Vec::with_capacity(told.marks.len());
    let mut before = 0;
    for (i, m) in told.marks.iter().enumerate() {
        // nobody waits for a missed turn: the next one is on the same bar, and shows who went out on both
        if told.marks.get(i + 1).is_some_and(|next| next.from == m.from) {
            before += m.outs.len();
            continue;
        }
        let gone = std::mem::take(&mut before) + m.outs.len();
        let Some(sides) = strip.sides(m.from as f32, (m.from + told.bar) as f32) else {
            continue;
        };
        let middle = (sides.0 + sides.1) / 2.0;
        let its: Vec<usize> = m
            .hurt
            .iter()
            .filter(|h| h.2 == Some(m.who) && h.0 != m.who)
            .map(|h| h.0)
            .collect();
        let (rect, fill) = if its.is_empty() && !m.ko {
            (strip.outline(sides), None)
        } else {
            let fill = if m.ko { GOLD } else { color(m.who) };
            (strip.block(sides, LEAST + m.dealt as f32 / HEALTH_FULL), Some(fill))
        };
        let special = match m.play {
            Play::Move(slot) if slot.special() => Some(if slot == Slot::Low { LOW } else { GOLD }),
            _ => None,
        };
        let step = DOT_STEP.min((sides.1 - sides.0) / its.len().max(1) as f32);
        let first = middle - (its.len().saturating_sub(1)) as f32 * step / 2.0;
        let dot = |(k, &f): (usize, &usize)| (pos2(first + k as f32 * step, strip.rect.max.y - DOT_Y), color(f));
        out.push(Block {
            rect,
            fill,
            star: special.map(|c| (strip.star(middle), c)),
            rings: Vec::new(),
            outs: strip.stack(middle, gone),
            // too small to tell apart on a card
            hits: match strip.size {
                Size::Small => Vec::new(),
                Size::Lane => its.iter().enumerate().map(dot).collect(),
            },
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
fn out_mark(c: Pos2, r: f32, colour: Color32) -> Shape {
    let points = vec![
        pos2(c.x - r, c.y - r * 0.8),
        pos2(c.x + r, c.y - r * 0.8),
        pos2(c.x, c.y + r),
    ];
    Shape::convex_polygon(points, colour, Stroke::NONE)
}

/// Draws the strip of `story` in `rect` with `painter`: the K.O. window when `ko_window` (the timeline's), then the
/// blocks with their stars and rings (a Stage Dive's ▼s and dots) in the fighters' `colors` (as [`turn_colors`] gives
/// them). Nothing is drawn outside `rect`, and nothing at all when `rect` cannot be used.
pub fn paint(painter: &Painter, rect: Rect, story: &StoryView, colors: &[[u8; 3]], ko_window: bool) {
    let colors: Vec<Color32> = colors.iter().map(|&c| rgb(c)).collect();
    paint_in(painter, rect, story, &colors, None, ko_window, Size::Lane);
}

/// The colours of `story`'s turns: `two` (the pair's, left then right) by side; a Stage Dive's by fighter, each its own in
/// `roster` (grey for one the roster does not know).
pub fn turn_colors(story: &StoryView, two: [[u8; 3]; 2], roster: Option<&Roster>) -> Vec<[u8; 3]> {
    let of = |key: &String| {
        let entry = roster.and_then(|r| r.fighters.iter().find(|f| &f.name == key));
        entry.map_or(NO_COLOR, |f| f.color)
    };
    match &story.dive {
        Some(told) => told.fighters.iter().map(|(key, _)| of(key)).collect(),
        None => two.to_vec(),
    }
}

/// The colour of `story`'s side `side`: the pair's, or that of a Stage Dive side's first fighter.
pub fn side_color(story: &StoryView, side: usize, two: [[u8; 3]; 2], roster: Option<&Roster>) -> [u8; 3] {
    let at = (story.dive.as_ref())
        .and_then(|told| told.fighters.iter().position(|(_, s)| usize::from(*s) == side))
        .unwrap_or(side);
    let colors = turn_colors(story, two, roster);
    colors.get(at).copied().unwrap_or(NO_COLOR)
}

/// When a K.O. counts in `game`, seconds: a Bar Fight's own window, or the one the other games share.
fn window_of(game: Game) -> (f64, f64) {
    match game {
        Game::BarFight => bf_barfight::time::KO_WINDOW,
        Game::Boxing | Game::StageDive => bf_core::turns::KO_WINDOW,
    }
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
        let (from, to) = window_of(story.game);
        let x = |t: f64| x_of(t as f32, rect.min.x, rect.width()).round();
        let window = Rect::from_x_y_ranges(x(from)..=x(to), rect.y_range());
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
        for (c, colour) in b.hits {
            painter.circle_filled(c, DOT + 1.0, GROUND);
            painter.circle_filled(c, DOT, all.unwrap_or(colour));
        }
        for c in b.outs {
            painter.add(out_mark(c, ring_r, all.unwrap_or(TEXT_STRONG)));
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

    /// On a card a Bar Fight's turns fill the strip, from the first one's aim to the end of the K.O. turn; a fight without a
    /// K.O. to the end of its last turn. On the timeline, and in a Stage Dive, the strip is the video's 61 s.
    #[test]
    fn a_cards_turns_fill_its_strip() {
        let rect = Rect::from_min_size(pos2(8.0, 0.0), vec2(284.0, SMALL_H));
        let ends = |s: &StoryView, size| {
            let b = blocks(s, rect, &[LEFT, RIGHT], size);
            (b[0].rect.min.x, b[b.len() - 1].rect.max.x)
        };
        for s in [
            story(),
            crate::seam::sample::bar_story(890),
            StoryView {
                t_ko: None,
                turns: story().turns[..3].to_vec(),
                ..story()
            },
        ] {
            let (left, right) = ends(&s, Size::Small);
            assert!(near(left, 8.0 + GAP) && near(right, 292.0 - GAP), "{left} to {right}");
            let (left, right) = ends(&s, Size::Lane);
            assert!(left > 14.0 && right < 280.0, "{left} to {right}");
        }
        let dive = crate::seam::sample::dive_story(7);
        assert_eq!(ends(&dive, Size::Small), ends(&dive, Size::Lane));
        // turns whose times make no sense leave the video's 61 s
        let mut broken = story();
        broken.turns.iter_mut().for_each(|m| m.t = f64::NAN);
        assert_eq!(span_of(&broken, Size::Small), (0.0, DUR));
        assert_eq!(span_of(&crate::seam::sample::story(890), Size::Small), (0.0, DUR));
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

    /// A Stage Dive's strip: a block per turn, a bar long, in its fighter's own colour and as tall as what it took; the
    /// ones it hit as dots, those who went out as ▼, a special's star, and the K.O. turn gold.
    #[test]
    fn a_stage_dives_turns() {
        let s = crate::seam::sample::dive_story(7);
        let told = s.dive.as_ref().expect("facts");
        let roster = crate::seam::sample::roster();
        let colour = |name: &str| rgb(roster.fighters.iter().find(|f| f.name == name).unwrap().color);
        let colors: Vec<Color32> = (turn_colors(&s, [[1, 2, 3]; 2], Some(&roster)).iter())
            .map(|&c| rgb(c))
            .collect();
        assert_eq!(colors.len(), 6);
        assert_eq!((colors[2], colors[3]), (colour("FLUTE"), colour("EUPHONIUM")));

        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        let b = blocks(&s, rect, &colors, Size::Lane);
        assert_eq!(b.len(), told.marks.len());
        for (block, m) in b.iter().zip(&told.marks) {
            // 10 px a second, a pixel left at each side
            let (from, to) = (10.0 * m.from as f32 + GAP, 10.0 * (m.from + told.bar) as f32 - GAP);
            assert!(
                near(block.rect.min.x, from) && near(block.rect.max.x, to),
                "{:?}",
                block.rect
            );
            assert!(rect.contains_rect(block.rect) && block.rings.is_empty());
            assert_eq!(block.outs.len(), m.outs.len());
            if m.hurt.is_empty() {
                assert_eq!((block.fill, block.hits.len()), (None, 0));
                continue;
            }
            assert_eq!(block.fill, Some(if m.ko { GOLD } else { colors[m.who] }));
            let share = (LEAST + m.dealt as f32 / HEALTH_FULL).min(1.0);
            assert!(
                near(block.rect.height(), share * (61.0 - STAR_ROOM)),
                "{:?}",
                block.rect
            );
            let (radius, _) = Size::Lane.radii();
            let clear = |(at, _): (Pos2, Color32)| at.y + radius <= block.rect.min.y;
            assert!(block.star.is_none_or(clear), "the star stands over its block");
            let hit: Vec<Color32> = block.hits.iter().map(|h| h.1).collect();
            let want: Vec<Color32> = m.hurt.iter().map(|h| colors[h.0]).collect();
            assert_eq!(hit, want);
            assert!(
                block
                    .hits
                    .iter()
                    .all(|h| (block.rect.min.x..=block.rect.max.x).contains(&h.0.x))
            );
            let special = matches!(m.play, Play::Move(slot) if slot.special());
            assert_eq!(block.star.is_some(), special);
        }
        assert!(b.iter().any(|b| b.star.is_some()) && b.iter().any(|b| !b.outs.is_empty()));
        assert_eq!(b.last().unwrap().fill, Some(GOLD));
        // on a card the dots would run into each other
        assert!(blocks(&s, rect, &colors, Size::Small).iter().all(|b| b.hits.is_empty()));

        // a missed turn is on the next one's bar, which shows who went out on it
        let mut missed = s.clone();
        let marks = &mut std::sync::Arc::make_mut(missed.dive.as_mut().expect("facts")).marks;
        (marks[2].play, marks[2].from) = (Play::Missed, marks[3].from);
        (marks[2].outs, marks[3].outs) = (vec![4], vec![5]);
        let with = blocks(&missed, rect, &colors, Size::Lane);
        assert_eq!(
            (with.len(), with[2].rect, with[2].outs.len()),
            (b.len() - 1, b[3].rect, 2)
        );

        // a fighter the roster does not know is grey; boxing and Bar Fight keep the pair's two colours
        assert_eq!(turn_colors(&s, [[1, 2, 3]; 2], None)[5], NO_COLOR);
        assert_eq!(
            turn_colors(&story(), [[1, 2, 3], [4, 5, 6]], Some(&roster)),
            [[1, 2, 3], [4, 5, 6]]
        );
        // without its facts there is nothing to draw
        let bare = StoryView { dive: None, ..s };
        assert!(blocks(&bare, rect, &colors, Size::Lane).is_empty());
    }
}
