//! The turn strip (design 8.4, the phase 9 sketch's LN2; review r11, 3.2): a Bar Fight read left to right like the
//! match, where a boxing fight shows its lead ribbon. One block per turn, from its aim to its end (two bars), in the
//! shooter's colour and as tall as the HP it took: a sixth of the room at least, all of it from one whole ball's HP on
//! (a side's 1000 over its balls; 500 with one ball a side). A colour that would drown in the ground has a light edge.
//! The K.O. turn's block is gold and stands on a foot in the shooter's colour, so it says who won. A turn whose shot only
//! hit cover is an outline 4 tall in the shooter's colour; a turn its side lost (nobody shot) is a grey dash. Over the
//! blocks, never on them, stand the specials' stars: one white star for LV2, two for LV3, an orange one for the low
//! special. Each ball a turn popped is a white ring with a dark line round it, stacked up from the foot of the block.
//!
//! A Stage Dive's turns are a bar long and read the same way: a block per turn in the mover's colour (every fighter has
//! its own), as tall as the health its attack took (a quarter of the room and `health / 500` of it, all of it at most), a
//! white ▼ for each fighter that went out where Bar Fight has its rings, and the outline for a turn that hit nobody. On
//! the timeline a dot in the colour of each fighter it hit stands at the foot of the block.
//!
//! It is 61 tall on the timeline's Story lane, over the 61 s of the video like the lanes round it (drawn there with
//! [`paint`], where the timeline's scrub owns the input), and 28 tall on a fight card and a review tile ([`small`], which
//! takes no input). There a Bar Fight's turns fill the whole width, from the first one's aim to the end of the K.O. turn:
//! nothing comes after it; a Stage Dive's keep the video's 61 s. Pointing at a turn reads it in words ([`words_at`]), on
//! the lane too.
//!
//! As the ribbon, it never panics and never paints outside its rect, whatever story it is handed: a turn whose time
//! is not a finite number above zero is left out, a damage that is not a finite number counts as none, a block that
//! falls outside the strip's time is left out and one that crosses its end is cut there; a rect that cannot be used draws
//! nothing. Inside a disabled parent the small strip draws everything `FAINT` at full strength.

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use bf_core::fightfile::Game;
use bf_dive::kit::Slot;
use bf_dive::record::Play;

use crate::model::roster::Roster;
use crate::model::story::{self, StoryView, Told, turn_bar};
use crate::theme::{FAINT, GROUND, MUTED, RAISED, TEXT_STRONG, mix, rgb};
use crate::widgets::ribbon::DUR;

/// The colour of a fighter the roster does not know.
const NO_COLOR: [u8; 3] = [0x80, 0x80, 0x80];
/// The K.O. turn's gold, and the low special's star.
pub const GOLD: Color32 = Color32::from_rgb(0xec, 0xbe, 0x54);
pub const LOW: Color32 = Color32::from_rgb(0xff, 0x9a, 0x6a);
/// The small strip's height.
pub const SMALL_H: f32 = 28.0;
/// How far a block stands above the strip's bottom.
const BOTTOM: f32 = 2.0;
/// A cover-only turn's outline: its height; a lost turn's dash.
const OUTLINE_H: f32 = 4.0;
const DASH: (f32, f32) = (6.0, 2.0);
/// The share of the room the smallest block fills; the damage adds the rest of the room.
const LEAST: f32 = 0.15;
/// A Stage Dive's smallest block, and the health an attack takes that adds the whole room to it.
const DIVE_LEAST: f32 = 0.25;
const HEALTH_FULL: f32 = 500.0;
/// The gap left at each side of a block.
const GAP: f32 = 1.0;
/// The rings' line width, and the dark line's round them.
const RING_W: f32 = 1.5;
const RING_EDGE: f32 = 1.0;
/// Where the first ▼'s middle sits above the strip's bottom.
const OUT_Y: f32 = 10.0;
/// A dot for a fighter that was hit: its radius, where its middle sits above the strip's bottom and how far apart they are
/// at the most.
const DOT: f32 = 2.5;
const DOT_Y: f32 = 6.0;
const DOT_STEP: f32 = 7.0;
/// The contrast with the ground under which a colour gets a light edge, and how much of the edge is white.
const LEAST_CONTRAST: f32 = 3.0;
const EDGE_WHITE: f32 = 0.55;

/// The sizes of a strip's marks: [`Size::Small`] on the cards and the review tiles, [`Size::Lane`] on the timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Lane,
}

/// What a strip's marks measure, in pixels.
#[derive(Clone, Copy)]
struct Marks {
    /// The room over the tallest block, where the stars stand.
    top: f32,
    /// A star's outer radius, and how far apart two stand.
    star_r: f32,
    star_step: f32,
    /// A ring's radius, and how far apart they are stacked.
    ring_r: f32,
    ring_step: f32,
    /// The foot under the K.O.'s gold, and the least height of the gold.
    foot: f32,
    gold: f32,
}

impl Size {
    fn marks(self) -> Marks {
        match self {
            Size::Small => Marks {
                top: 9.0,
                star_r: 3.5,
                star_step: 8.0,
                ring_r: 3.2,
                ring_step: 7.0,
                foot: 3.0,
                gold: 5.0,
            },
            Size::Lane => Marks {
                top: 16.0,
                star_r: 5.0,
                star_step: 11.0,
                ring_r: 4.0,
                ring_step: 9.0,
                foot: 6.0,
                gold: 9.0,
            },
        }
    }
}

/// What a turn's block is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A shot that hit, or did nothing at all: filled in the shooter's colour.
    Shot(Color32),
    /// The K.O. turn's: gold, on a foot of this height in the shooter's colour.
    Ko { shooter: Color32, foot: f32 },
    /// A shot that only hit cover, or a Stage Dive's turn that hit nobody: an outline in the shooter's colour.
    Cover(Color32),
    /// A turn its side lost: a grey dash.
    Lost,
}

/// What the strip draws for one turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Its turn's place in the story's turns (a Stage Dive's in its [`Told::marks`]), from 0.
    pub turn: usize,
    pub rect: Rect,
    pub kind: Kind,
    /// A special's stars: their middles and their colour.
    pub stars: (Vec<Pos2>, Color32),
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

/// A turn's time in seconds, from its aim (a bar before its first hit) to its end (a bar after); None where its time
/// makes no sense or it lies outside the video.
fn turn_span(story: &StoryView, i: usize) -> Option<(f32, f32)> {
    let m = story.turns.get(i)?;
    let bar = turn_bar(story, i)?;
    let (from, to) = ((m.t as f32 - bar).max(0.0), (m.t as f32 + bar).min(DUR));
    (from < DUR && to > from).then_some((from, to))
}

/// From when to when a card's strip of `story` runs, in seconds: a Bar Fight's from its first turn's aim to the end of its
/// K.O. turn (of its last turn, without one), a Stage Dive's over the video's 61 s. None for a story with no turns.
pub fn span_of(story: &StoryView) -> Option<(f32, f32)> {
    match story.game {
        Game::Boxing => return None,
        Game::BarFight => {}
        Game::StageDive => return story.dive.as_ref().map(|_| (0.0, DUR)),
    }
    let spans = || (0..story.turns.len()).filter_map(|i| Some((story.turns[i].ko, turn_span(story, i)?)));
    let (_, (from, _)) = spans().next()?;
    let (_, (_, to)) = spans().find(|&(ko, _)| ko).or_else(|| spans().next_back())?;
    (to > from).then_some((from, to))
}

/// The one span the strips of `stories` are drawn on where they stand side by side (the review wall): from the first of
/// their turns to the last of their ends.
pub fn shared_span<'a>(stories: impl Iterator<Item = &'a StoryView>) -> Option<(f32, f32)> {
    stories.filter_map(span_of).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// `colour`'s light edge where it would drown in the ground it stands on (under 3 to 1); none for the others.
fn edge_of(colour: Color32) -> Option<Color32> {
    let [a, b] = [colour, GROUND].map(luminance);
    let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
    (contrast < LEAST_CONTRAST).then(|| mix(TEXT_STRONG, colour, EDGE_WHITE))
}

/// A colour's relative luminance (WCAG 2), 0 black to 1 white.
fn luminance(c: Color32) -> f32 {
    let part = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(c.r()) + 0.7152 * part(c.g()) + 0.0722 * part(c.b())
}

/// Where a strip's blocks stand: the strip's rect, from when to when it runs (seconds of the video) and the sizes of its
/// marks.
#[derive(Clone, Copy)]
struct Strip {
    rect: Rect,
    span: (f32, f32),
    size: Size,
    marks: Marks,
}

impl Strip {
    /// A strip in `rect` over the time `span`; None where it cannot be drawn.
    fn new(rect: Rect, span: (f32, f32), size: Size) -> Option<Strip> {
        // (false for a time that is not a number, too)
        let lasts = span.1 > span.0;
        let marks = size.marks();
        (usable(rect) && lasts).then_some(Strip {
            rect,
            span,
            size,
            marks,
        })
    }

    /// What its blocks stand on.
    fn bottom(self) -> f32 {
        self.rect.max.y - BOTTOM
    }

    /// The tallest block's height: the stars stand over it.
    fn room(self) -> f32 {
        (self.rect.height() - self.marks.top - BOTTOM).max(0.0)
    }

    /// From when to when, in seconds, as a block's sides; None outside the strip's time.
    fn sides(self, (from, to): (f32, f32)) -> Option<(f32, f32)> {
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

    /// A block `height` tall.
    fn standing(self, (left, right): (f32, f32), height: f32) -> Rect {
        let bottom = self.bottom();
        Rect::from_x_y_ranges(left..=right, (bottom - height).max(self.rect.min.y)..=bottom)
    }

    /// The K.O. turn's block: tall enough for its foot and some gold over it, whatever it took.
    fn ko(self, sides: (f32, f32), height: f32, shooter: Color32) -> (Rect, Kind) {
        let Marks { foot, gold, .. } = self.marks;
        let height = height.max(foot + gold).min(self.room());
        (self.standing(sides, height), Kind::Ko { shooter, foot })
    }

    /// `n` stars in `colour` over the block's room at `middle`, side by side.
    fn stars(self, middle: f32, (n, colour): (usize, Color32)) -> (Vec<Pos2>, Color32) {
        let Marks { star_r, star_step, .. } = self.marks;
        let first = middle - (n as f32 - 1.0) / 2.0 * star_step;
        let y = self.rect.min.y + star_r + 0.5;
        ((0..n).map(|k| pos2(first + k as f32 * star_step, y)).collect(), colour)
    }

    /// `n` marks stacked up from `lowest` at `middle`, squeezed where more than fit.
    fn stack(self, middle: f32, lowest: f32, n: usize) -> Vec<Pos2> {
        let Marks {
            top, ring_r, ring_step, ..
        } = self.marks;
        let highest = self.rect.min.y + top + ring_r;
        let step = if n > 1 {
            ring_step.min(((lowest - highest) / (n - 1) as f32).max(0.0))
        } else {
            ring_step
        };
        (0..n).map(|k| pos2(middle, lowest - k as f32 * step)).collect()
    }
}

/// A special's stars, how many and in which colour: one white one for LV2, two for LV3, an orange one for the low special.
const LV2_STARS: (usize, Color32) = (1, TEXT_STRONG);
const LV3_STARS: (usize, Color32) = (2, TEXT_STRONG);
const LOW_STARS: (usize, Color32) = (1, LOW);
const NO_STARS: (usize, Color32) = (0, TEXT_STRONG);

/// The blocks of `story`'s turns in `rect`, in turn order, in `colors` (as [`turn_colors`] gives them: the left and the
/// right side's; a Stage Dive's by fighter), over the time `span` (seconds of the video). Empty for a story with no turns
/// (boxing) or a rect that cannot be used; every block's rect lies inside `rect`.
pub fn blocks(story: &StoryView, rect: Rect, colors: &[Color32], size: Size, span: (f32, f32)) -> Vec<Block> {
    let Some(strip) = Strip::new(rect, span, size) else {
        return Vec::new();
    };
    match (story.game, &story.dive) {
        (Game::StageDive, Some(told)) => dive_blocks(told, strip, colors),
        (Game::StageDive, None) => Vec::new(),
        _ => bar_blocks(story, strip, colors),
    }
}

/// A Bar Fight's blocks.
fn bar_blocks(story: &StoryView, strip: Strip, colors: &[Color32]) -> Vec<Block> {
    let full = story::whole_ball(story) as f32;
    let mut out = Vec::with_capacity(story.turns.len());
    for (i, m) in story.turns.iter().enumerate() {
        let Some(sides) = turn_span(story, i).and_then(|span| strip.sides(span)) else {
            continue;
        };
        let middle = (sides.0 + sides.1) / 2.0;
        let shooter = (colors.get(usize::from(m.side.min(1))).copied()).unwrap_or(MUTED);
        let damage = if m.damage.is_finite() {
            m.damage.max(0.0) as f32
        } else {
            0.0
        };
        let height = (LEAST + (1.0 - LEAST) * (damage / full).min(1.0)) * strip.room();
        let (block, kind) = if m.lost {
            let ((w, h), bottom) = (DASH, strip.bottom());
            let dash = Rect::from_x_y_ranges(middle - w / 2.0..=middle + w / 2.0, bottom - h..=bottom);
            (dash, Kind::Lost)
        } else if m.cover_only {
            (strip.standing(sides, OUTLINE_H), Kind::Cover(shooter))
        } else if m.ko {
            strip.ko(sides, height, shooter)
        } else {
            (strip.standing(sides, height), Kind::Shot(shooter))
        };
        let stars = match m.special.as_ref().map(|(level, _)| *level) {
            None => NO_STARS,
            Some(0) => LOW_STARS,
            Some(3) => LV3_STARS,
            Some(_) => LV2_STARS,
        };
        let lowest = strip.bottom() - strip.marks.ring_r - RING_W;
        out.push(Block {
            turn: i,
            rect: block.intersect(strip.rect),
            kind,
            stars: strip.stars(middle, stars),
            rings: strip.stack(middle, lowest, usize::from(m.pops)),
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
        let Some(sides) = strip.sides((m.from as f32, (m.from + told.bar) as f32)) else {
            continue;
        };
        let middle = (sides.0 + sides.1) / 2.0;
        let its: Vec<usize> = m
            .hurt
            .iter()
            .filter(|h| h.2 == m.who && h.0 != m.who)
            .map(|h| h.0)
            .collect();
        let height = (DIVE_LEAST + m.dealt as f32 / HEALTH_FULL).min(1.0) * strip.room();
        let (block, kind) = if m.ko {
            strip.ko(sides, height, color(m.who))
        } else if its.is_empty() {
            (strip.standing(sides, OUTLINE_H), Kind::Cover(color(m.who)))
        } else {
            (strip.standing(sides, height), Kind::Shot(color(m.who)))
        };
        let stars = match m.play {
            Play::Move(Slot::Lv2) => LV2_STARS,
            Play::Move(Slot::Lv3) => LV3_STARS,
            Play::Move(Slot::Low) => LOW_STARS,
            _ => NO_STARS,
        };
        let step = DOT_STEP.min((sides.1 - sides.0) / its.len().max(1) as f32);
        let first = middle - (its.len().saturating_sub(1)) as f32 * step / 2.0;
        let dot = |(k, &f): (usize, &usize)| (pos2(first + k as f32 * step, strip.rect.max.y - DOT_Y), color(f));
        out.push(Block {
            turn: i,
            rect: block.intersect(strip.rect),
            kind,
            stars: strip.stars(middle, stars),
            rings: Vec::new(),
            outs: strip.stack(middle, strip.rect.max.y - OUT_Y, gone),
            // too small to tell apart on a card
            hits: match strip.size {
                Size::Small => Vec::new(),
                Size::Lane => its.iter().enumerate().map(dot).collect(),
            },
        });
    }
    out
}

/// The time at `x` of a strip in `rect` over the time `span`, in seconds; None outside it.
fn time_at(rect: Rect, span: (f32, f32), x: f32) -> Option<f32> {
    let inside = usable(rect) && rect.x_range().contains(x);
    inside.then(|| span.0 + (x - rect.min.x) / rect.width() * (span.1 - span.0))
}

/// A Bar Fight's turn under the pointer at `x` of a strip in `rect` over the time `span`: its place in the story's turns,
/// from 0.
fn turn_at(story: &StoryView, rect: Rect, span: (f32, f32), x: f32) -> Option<usize> {
    let t = time_at(rect, span, x)?;
    (0..story.turns.len()).find(|&i| turn_span(story, i).is_some_and(|(from, to)| from <= t && t < to))
}

/// The turn under the pointer at `x` of a strip in `rect` over the time `span`, in words (`story::turn_words`, a side by
/// the fighters' `names`; [`Told::words_at`]).
pub fn words_at(story: &StoryView, rect: Rect, span: (f32, f32), x: f32, names: &[String; 2]) -> Option<String> {
    match &story.dive {
        Some(told) => told.words_at(time_at(rect, span, x)?.into()),
        None => story::turn_words(story, turn_at(story, rect, span, x)?, names),
    }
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

/// Draws the strip of `story` in `rect` with `painter`, over the 61 s of the video: the K.O. window shaded, then the
/// blocks with their stars and rings (a Stage Dive's ▼s and dots), in the fighters' `colors` (as [`turn_colors`] gives
/// them). Nothing is drawn outside `rect`, and nothing at all when `rect` cannot be used.
pub fn paint(painter: &Painter, rect: Rect, story: &StoryView, colors: &[[u8; 3]]) {
    if !usable(rect) {
        return;
    }
    let (from, to) = window_of(story.game);
    let x = |t: f64| (rect.min.x + t as f32 / DUR * rect.width()).round();
    let window = Rect::from_x_y_ranges(x(from)..=x(to), rect.y_range());
    painter
        .with_clip_rect(rect)
        .rect_filled(window.intersect(rect), 0.0, RAISED);
    let colors: Vec<Color32> = colors.iter().map(|&c| rgb(c)).collect();
    paint_in(painter, rect, story, &colors, None, Size::Lane, (0.0, DUR));
}

/// The strip's blocks and marks in `rect` over the time `span`; `all` draws every mark in one colour (a disabled strip).
fn paint_in(
    painter: &Painter,
    rect: Rect,
    story: &StoryView,
    colors: &[Color32],
    all: Option<Color32>,
    size: Size,
    span: (f32, f32),
) {
    let painter = painter.with_clip_rect(rect);
    let marks = size.marks();
    let edged = |r: Rect, colour: Color32| {
        painter.rect_filled(r, 1.0, all.unwrap_or(colour));
        if let Some(edge) = edge_of(colour).filter(|_| all.is_none()) {
            painter.rect_stroke(r, 1.0, Stroke::new(1.0, edge), StrokeKind::Inside);
        }
    };
    for b in blocks(story, rect, colors, size, span) {
        match b.kind {
            Kind::Shot(colour) => edged(b.rect, colour),
            Kind::Ko { shooter, foot } => {
                let line = (b.rect.max.y - foot).max(b.rect.min.y);
                edged(b.rect.with_min_y(line), shooter);
                painter.rect_filled(b.rect.with_max_y(line), 1.0, all.unwrap_or(GOLD));
            }
            Kind::Cover(colour) => {
                let line = all.unwrap_or_else(|| edge_of(colour).unwrap_or(colour));
                painter.rect_stroke(b.rect, 1.0, Stroke::new(1.0, line), StrokeKind::Inside);
            }
            Kind::Lost => {
                painter.rect_filled(b.rect, 0.0, all.unwrap_or(MUTED));
            }
        }
        let (stars, colour) = b.stars;
        for c in stars {
            painter.extend(star(c, marks.star_r, all.unwrap_or(colour)));
        }
        for c in b.rings {
            let round = marks.ring_r + (RING_W + RING_EDGE) / 2.0;
            painter.circle_stroke(c, round, Stroke::new(RING_EDGE, GROUND));
            painter.circle_stroke(c, marks.ring_r, Stroke::new(RING_W, all.unwrap_or(TEXT_STRONG)));
        }
        for (c, colour) in b.hits {
            painter.circle_filled(c, DOT + 1.0, GROUND);
            painter.circle_filled(c, DOT, all.unwrap_or(colour));
        }
        for c in b.outs {
            painter.add(out_mark(c, marks.ring_r, all.unwrap_or(TEXT_STRONG)));
        }
    }
}

/// The small strip of a fight card or a review tile: `width` wide (a width that is not a finite number above zero
/// takes no room) and 28 tall, in `colors` (as [`turn_colors`] gives them), over the time `span` ([`span_of`], or the
/// wall's [`shared_span`]). It takes no input, and says the turn under the pointer ([`words_at`]). Inside a disabled
/// parent it draws everything `FAINT`.
pub fn small(
    ui: &mut Ui,
    story: &StoryView,
    colors: &[[u8; 3]],
    names: &[String; 2],
    width: f32,
    span: Option<(f32, f32)>,
) -> Response {
    let width = if width.is_finite() { width.max(0.0) } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(width, SMALL_H), Sense::hover());
    let Some(span) = span.filter(|_| ui.is_rect_visible(rect)) else {
        return response;
    };
    let mut painter = ui.painter().clone();
    let all = if ui.is_enabled() {
        None
    } else {
        // Drawn FAINT here, at full strength, not faded by egui.
        painter.set_opacity(1.0);
        Some(FAINT)
    };
    let colors: Vec<Color32> = colors.iter().map(|&c| rgb(c)).collect();
    paint_in(&painter, rect, story, &colors, all, Size::Small, span);
    let words = response
        .hover_pos()
        .and_then(|p| words_at(story, rect, span, p.x, names));
    match words {
        Some(words) => response.on_hover_text_at_pointer(words),
        None => response,
    }
}

#[cfg(test)]
mod tests {
    use bf_story::TurnMark;

    use super::*;

    const LEFT: Color32 = Color32::from_rgb(0xf0, 0xc0, 0x40);
    const RIGHT: Color32 = Color32::from_rgb(0x40, 0x80, 0xf0);
    /// The whole video, as the timeline draws it.
    const VIDEO: (f32, f32) = (0.0, DUR);

    fn turn(n: u32, side: u8, damage: f64) -> TurnMark {
        TurnMark {
            t: 4.0 * f64::from(n) - 2.0,
            side,
            ball: 0,
            damage,
            friendly: 0.0,
            pops: 0,
            own_pops: 0,
            glasses: 0,
            struck: None,
            special: None,
            ko: false,
            cover_only: false,
            lost: false,
        }
    }

    /// Five turns of a Bar Fight, one ball a side, whose bars are 2 s long and whose first turn aims at 0 s: the left
    /// side's plain shot (100 shown HP), the right side's shot that only hit cover, the left side's LV2 special popping a
    /// ball (500 HP, all there is), a turn the right side lost, and the left side's K.O.: its low special popping two
    /// balls (150 HP).
    fn story() -> StoryView {
        let mut turns = vec![
            turn(1, 0, 100.0),
            turn(2, 1, 0.0),
            turn(3, 0, 500.0),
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
            t_ko: Some(18.0),
            winner_hp: 412.0,
            lead_changes: 0,
            score: 1.0,
            fits: false,
            misses: Vec::new(),
            t_fight: 0.0,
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
        // 610 wide: 10 px a second; 61 tall: the blocks stand on 59 and fill up to 43 of it, under the stars' 16
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        let b = blocks(&story(), rect, &[LEFT, RIGHT], Size::Lane, VIDEO);
        assert_eq!(b.iter().map(|b| b.turn).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);

        // turn 1, 0 s to 4 s: the left side's colour, 0.15 and a fifth (100 of 500 HP) of the rest of the room
        assert_eq!(b[0].kind, Kind::Shot(LEFT));
        assert!(
            near(b[0].rect.min.x, 1.0) && near(b[0].rect.max.x, 39.0),
            "{:?}",
            b[0].rect
        );
        assert!(
            near(b[0].rect.max.y, 59.0) && near(b[0].rect.height(), 0.32 * 43.0),
            "{:?}",
            b[0].rect
        );
        assert_eq!((b[0].stars.0.len(), b[0].rings.len()), (0, 0));

        // turn 2 only hit cover: an outline 4 tall at the bottom, in its shooter's colour
        assert_eq!(b[1].kind, Kind::Cover(RIGHT));
        assert!(
            near(b[1].rect.min.y, 55.0) && near(b[1].rect.max.y, 59.0),
            "{:?}",
            b[1].rect
        );
        assert!(
            near(b[1].rect.min.x, 41.0) && near(b[1].rect.max.x, 79.0),
            "{:?}",
            b[1].rect
        );

        // turn 3: the whole room, and not a pixel of the stars' (500 HP), a white star over it for its LV2, one ring
        assert_eq!(b[2].kind, Kind::Shot(LEFT));
        assert!(near(b[2].rect.min.y, 16.0), "{:?}", b[2].rect);
        let middle = 100.0;
        assert_eq!(b[2].stars, (vec![pos2(middle, 5.5)], TEXT_STRONG));
        assert_eq!(b[2].rings, [pos2(middle, 53.5)]);

        // turn 4 was lost: a dash
        assert_eq!((b[3].kind, b[3].rect.size()), (Kind::Lost, vec2(6.0, 2.0)));

        // turn 5, the K.O.: gold on its shooter's colour, the low special's orange star, two rings stacked 9 apart
        let middle = 180.0;
        assert_eq!(
            b[4].kind,
            Kind::Ko {
                shooter: LEFT,
                foot: 6.0
            }
        );
        assert_eq!(b[4].stars, (vec![pos2(middle, 5.5)], LOW));
        assert_eq!(b[4].rings, [pos2(middle, 53.5), pos2(middle, 44.5)]);

        // every block inside the strip
        assert!(b.iter().all(|b| rect.contains_rect(b.rect)));
    }

    /// An LV3 has two stars, side by side; a K.O. that took a few HP still stands high enough to show its gold; three
    /// balls a side make a block full at one of them.
    #[test]
    fn the_marks_tell_the_specials_and_the_ko() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(305.0, SMALL_H));
        let mut s = story();
        s.turns[2].special = Some((3, "Fanfare".to_string()));
        s.turns[2].damage = 334.0;
        s.turns[0].ball = 2;
        s.turns[4].damage = 1.0;
        let b = blocks(&s, rect, &[LEFT, RIGHT], Size::Small, VIDEO);
        assert_eq!(b[2].stars.0, [pos2(46.0, 4.0), pos2(54.0, 4.0)]);
        assert!(near(b[2].rect.height(), 17.0), "a whole ball of 333: {:?}", b[2].rect);
        assert!(near(b[4].rect.height(), 8.0), "{:?}", b[4].rect);
    }

    #[test]
    fn the_small_strip_squeezes_its_rings() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(305.0, SMALL_H));
        let mut s = story();
        s.turns[4].pops = 4;
        let b = blocks(&s, rect, &[LEFT, RIGHT], Size::Small, VIDEO);
        let rings = &b[4].rings;
        assert_eq!(rings.len(), 4);
        assert!(near(rings[0].y, 41.3), "{rings:?}");
        // the highest ring stays under the stars
        assert!(near(rings[3].y, 20.0 + 9.0 + 3.2), "{rings:?}");
        assert!(b.iter().all(|b| rect.contains_rect(b.rect)));
    }

    /// On a card a Bar Fight's turns fill the strip, from the first one's aim to the end of the K.O. turn; a fight without a
    /// K.O. to the end of its last turn. On the wall three strips have one scale: the longest one's.
    #[test]
    fn a_cards_turns_fill_its_strip() {
        let rect = Rect::from_min_size(pos2(8.0, 0.0), vec2(284.0, SMALL_H));
        let ends = |s: &StoryView, span| {
            let b = blocks(s, rect, &[LEFT, RIGHT], Size::Small, span);
            (b[0].rect.min.x, b[b.len() - 1].rect.max.x)
        };
        let short = StoryView {
            t_ko: None,
            turns: story().turns[..3].to_vec(),
            ..story()
        };
        for s in [story(), crate::seam::sample::bar_story(890), short.clone()] {
            let (left, right) = ends(&s, span_of(&s).expect("a span"));
            assert!(near(left, 8.0 + GAP) && near(right, 292.0 - GAP), "{left} to {right}");
        }
        let both = shared_span([short.clone(), story()].iter()).expect("a span");
        assert_eq!(Some(both), span_of(&story()));
        assert!(ends(&short, both).1 < 180.0, "three turns of five");
        // turns whose times make no sense have no span, and a boxing fight has none; a Stage Dive's is the video's
        let mut broken = story();
        broken.turns.iter_mut().for_each(|m| m.t = f64::NAN);
        assert_eq!(span_of(&broken), None);
        assert_eq!(span_of(&crate::seam::sample::story(890)), None);
        assert_eq!(span_of(&crate::seam::sample::dive_story(7)), Some(VIDEO));
    }

    /// The turn under the pointer: over its whole column, not only its block.
    #[test]
    fn the_pointer_finds_its_turn() {
        let rect = Rect::from_min_size(pos2(100.0, 0.0), vec2(200.0, SMALL_H));
        let s = story();
        let span = span_of(&s).expect("a span");
        let at = |x: f32| turn_at(&s, rect, span, x);
        assert_eq!(
            [at(101.0), at(150.0), at(239.0), at(299.0)],
            [Some(0), Some(1), Some(3), Some(4)]
        );
        assert_eq!((at(99.0), at(301.0)), (None, None));
    }

    /// A colour as dark as the cards' ground has a light edge, a bright one none.
    #[test]
    fn dark_colours_have_an_edge() {
        assert!(edge_of(Color32::from_rgb(0x20, 0x20, 0x24)).is_some());
        assert_eq!((edge_of(LEFT), edge_of(RIGHT)), (None, None));
    }

    #[test]
    fn what_cannot_be_drawn_is_left_out() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(610.0, 61.0));
        let of = |s: &StoryView, rect: Rect| blocks(s, rect, &[LEFT, RIGHT], Size::Lane, VIDEO);
        // boxing has no turns
        let boxing = StoryView {
            game: Game::Boxing,
            turns: Vec::new(),
            ..story()
        };
        assert!(of(&boxing, rect).is_empty());
        // a turn whose time is not a number, and one after the video's end
        let mut s = story();
        s.turns[0].t = f64::NAN;
        s.turns[2].damage = f64::INFINITY;
        s.turns[4].t = 99.0;
        let b = of(&s, rect);
        assert_eq!(b.iter().map(|b| b.turn).collect::<Vec<_>>(), [1, 2, 3], "{b:?}");
        assert!(
            near(b[1].rect.height(), 0.15 * 43.0),
            "a damage that is no number counts as none"
        );
        // a rect that cannot be used
        for bad in [
            Rect::NOTHING,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 61.0)),
            Rect::from_min_max(pos2(f32::NAN, 0.0), pos2(10.0, 10.0)),
        ] {
            assert!(of(&story(), bad).is_empty(), "{bad:?}");
        }
    }

    /// A Stage Dive's strip: a block per turn, a bar long, in its fighter's own colour and as tall as what it took; the
    /// ones it hit as dots, those who went out as ▼, a special's stars, and the K.O. turn gold on its fighter's colour.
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
        let marks = Size::Lane.marks();
        let b = blocks(&s, rect, &colors, Size::Lane, VIDEO);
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
            let own = colors[m.who];
            if m.hurt.is_empty() {
                assert_eq!((block.kind, block.hits.len()), (Kind::Cover(own), 0));
                continue;
            }
            let foot = marks.foot;
            let want = if m.ko {
                Kind::Ko { shooter: own, foot }
            } else {
                Kind::Shot(own)
            };
            assert_eq!(block.kind, want);
            let share = (DIVE_LEAST + m.dealt as f32 / HEALTH_FULL).min(1.0);
            let least = if m.ko { foot + marks.gold } else { 0.0 };
            assert!(
                near(block.rect.height(), (share * (61.0 - marks.top - BOTTOM)).max(least)),
                "{:?}",
                block.rect
            );
            let clear = |at: &Pos2| at.y + marks.star_r <= block.rect.min.y;
            assert!(block.stars.0.iter().all(clear), "the stars stand over their block");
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
            assert_eq!(!block.stars.0.is_empty(), special);
        }
        assert!(b.iter().any(|b| !b.stars.0.is_empty()) && b.iter().any(|b| !b.outs.is_empty()));
        assert!(matches!(b.last().unwrap().kind, Kind::Ko { .. }));
        // on a card the dots would run into each other
        let small = blocks(&s, rect, &colors, Size::Small, VIDEO);
        assert!(small.iter().all(|b| b.hits.is_empty()));

        // a missed turn is on the next one's bar, which shows who went out on it
        let mut missed = s.clone();
        let its = &mut std::sync::Arc::make_mut(missed.dive.as_mut().expect("facts")).marks;
        (its[2].play, its[2].from) = (Play::Missed, its[3].from);
        (its[2].outs, its[3].outs) = (vec![4], vec![5]);
        let with = blocks(&missed, rect, &colors, Size::Lane, VIDEO);
        assert_eq!(
            (with.len(), with[2].turn, with[2].rect, with[2].outs.len()),
            (b.len() - 1, 3, b[3].rect, 2)
        );

        // the pointer reads the turn under it in words
        let names = ["Tuba".to_string(), "Flute".to_string()];
        let at = |t: f64| words_at(&s, rect, VIDEO, 10.0 * t as f32, &names);
        let third = &told.marks[3];
        assert_eq!(at(third.from + 0.5 * told.bar), Some(told.turn_words(third)));
        assert_eq!(at(0.0), None, "before the first turn");

        // a fighter the roster does not know is grey; boxing and Bar Fight keep the pair's two colours
        assert_eq!(turn_colors(&s, [[1, 2, 3]; 2], None)[5], NO_COLOR);
        assert_eq!(
            turn_colors(&story(), [[1, 2, 3], [4, 5, 6]], Some(&roster)),
            [[1, 2, 3], [4, 5, 6]]
        );
        // without its facts there is nothing to draw
        let bare = StoryView { dive: None, ..s };
        assert!(blocks(&bare, rect, &colors, Size::Lane, VIDEO).is_empty());
    }
}
