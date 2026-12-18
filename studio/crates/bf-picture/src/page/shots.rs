//! Shots on the page (design 5.4, 5.5): the bites they take out of it, the cover they write, and the shots themselves
//! in flight.
//!
//! - Every bite the record holds goes on the page from its time on ([`super::bites`]): within its chipped edge the
//!   cover's ink is gone and the paper under it shows, scorched, with a dark torn rim; round the edge the paper is
//!   scorched a little way out and the ink singed. On bare paper a bite leaves its scorch the same. The bites of a
//!   turn that land on one eighth tear as one, with one edge. Where a bite opens the page, the rims older bites tore
//!   there go with it. Bites stay to the end of the match.
//! - Written cover appears over an eighth, growing to its size in ink. Each turn's bites go on the page before its
//!   writes, as the engine applies them, so a new wall is whole (fresh ink over the scorched paper) and a later bite
//!   tears through it again.
//! - The lit page takes the paper's colours from here ([`Settled::scorch`]) and its ink's singe ([`Settled::singe`]);
//!   the ink itself, printed, written and bitten, stands in the cover's relief ([`super::relief`]). The mini-map
//!   draws the page flat ([`Page::settle`], [`Settled::ink`]).
//! - A shot flies each of the turn's ways ([`super::leaves`]) in its fighter's look ([`ShotLook`]): its glyph in the
//!   fighter's colour with an ink edge, its trail behind it; a burst of hits flies one glyph an eighth apart, each
//!   landing on its own hit's eighth. A glyph is gone once its way is done, and its trail runs out behind it. Each hit
//!   that lands throws out a few ink strokes.

use bf_barfight::kit::{Form, Landing, Trick};
use bf_barfight::page::CoverPiece;
use bf_barfight::{Match, Play, Turn};
use bf_core::dmath;

use super::bites::{self, Bites, Tear};
use super::looks::{self, Glyph, INK_COL, Pose, ShotLook, Trail};
use super::paper::{Lens, Paper};
use super::{Draw, INK, Leaves, lands_as, lengths, point_along, way_flown};
use crate::bold::{pale, px};
use crate::camera::V3;
use crate::config::{H, W, ease};
use crate::img::Rgb8;

/// What a screen pixel of the page has become by the picture's time: whether cover was written over it, and by which
/// turn (the last that wrote there); how much of the ink there bites have taken away since, from 0 to 255 (in between
/// where a torn edge runs through the pixel); and once a bite has reached it (`burnt`), the paper there as the bites
/// have scorched it, before light, how far toward [`bites::RIM`] their torn rims take it (`rim`), and how far toward
/// [`bites::SINGED_INK`] they have singed the ink there (`singe`).
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    written: bool,
    taken: u8,
    turn: u16,
    burnt: bool,
    paper: [f32; 3],
    rim: f32,
    singe: f32,
}

impl Spot {
    /// The paper as the bites left it: scorched, with the rims torn there.
    fn paper(&self) -> [f64; 3] {
        let rim = f64::from(self.rim);
        std::array::from_fn(|k| {
            let p = f64::from(self.paper[k]);
            p + (bites::RIM[k] - p) * rim
        })
    }
}

/// A step of the page's story: a tear (the bites a turn lands on one eighth, [`Bites::tear`]), or a turn's written
/// piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Tear(usize),
    Write { turn: usize, k: usize },
}

/// The page's tears and written cover, in the order the engine applies them.
pub(crate) struct Page {
    steps: Vec<Step>,
}

impl Page {
    /// The tears of the match's bites (`bites`, of the match `m`) and the cover its shots wrote, turn by turn: each
    /// turn's tears, then its writes.
    pub(crate) fn new(m: &Match, bites: &Bites) -> Page {
        let (mut steps, mut j) = (Vec::new(), 0);
        for (k, turn) in m.turns.iter().enumerate() {
            while j < bites.len() && bites.tear(j).turn == k {
                steps.push(Step::Tear(j));
                j += 1;
            }
            steps.extend((0..turn.writes.len()).map(|i| Step::Write { turn: k, k: i }));
        }
        Page { steps }
    }

    /// The bites and the written cover the page's steps left by the picture's time, flat on `img` (the printed page
    /// through the camera), each screen pixel as the steps that touched it left it ([`paint`]): bitten ink taken away
    /// and the paper there scorched with its rims, the ink round it singed; written cover fresh ink over whatever was
    /// bitten under it, and a later tear biting that in turn. What it settled ([`Page::settled`]), with the cover still
    /// being written. (The mini-map's page.)
    pub(crate) fn settle<'m>(&self, img: &mut Rgb8, d: &Draw<'m>) -> Settled<'m> {
        let settled = self.settled(d);
        if let Some(lens) = d.pic.paper.lens(d.view).filter(|_| !settled.state.is_empty()) {
            let (pixels, _) = img.data.as_chunks_mut::<3>();
            for (i, (px, spot)) in pixels.iter_mut().zip(&settled.state).enumerate() {
                if spot.written || spot.burnt {
                    *px = paint(*px, spot, (i % W, i / W), &d.pic.paper, &lens);
                }
            }
        }
        settled
    }

    /// What the page's steps left on the screen by the picture's time: a tear takes the ink within its edge away and
    /// scorches the paper and singes the ink round it ([`burn`]), written cover is fresh ink over whatever was bitten
    /// under it ([`write`]), and a later tear bites that in turn. With the cover still being written.
    pub(crate) fn settled<'m>(&self, d: &Draw<'m>) -> Settled<'m> {
        let (m, p, eighth) = (d.pic.m.as_ref(), d.p, d.bar() / 8.0);
        let (bites, paper) = (&d.pic.scene.bites, &d.pic.paper);
        let lens = paper.lens(d.view);
        let mut state: Vec<Spot> = Vec::new();
        let mut writing = Vec::new();
        for &step in &self.steps {
            match step {
                Step::Tear(j) => {
                    let tear = bites.tear(j);
                    if let Some(lens) = lens.as_ref().filter(|_| tear.t() <= p) {
                        burn(&mut state, tear, d, lens);
                    }
                }
                Step::Write { turn, k } => {
                    let w = &m.turns[turn].writes[k];
                    if w.t + eighth <= p {
                        write(&mut state, d, &w.piece, turn);
                    } else if w.t <= p {
                        writing.push(w);
                    }
                }
            }
        }
        Settled { state, writing }
    }
}

/// What the page's steps left on the screen by the picture's time ([`Page::settled`]), and the cover still being
/// written.
pub(crate) struct Settled<'m> {
    /// Each screen pixel's [`Spot`], row by row; empty where no step touched the page.
    state: Vec<Spot>,
    writing: Vec<&'m bf_barfight::Write>,
}

impl Settled<'_> {
    /// How much of a mark the turn `turn` left shows at the screen pixel (`x`, `y`), from 0 to 1: a mark lies on the
    /// page like its print, so cover a later turn wrote over it hides it, but for as much of that ink as bites took
    /// away since. Everywhere else all of it.
    pub(crate) fn shows(&self, x: i32, y: i32, turn: usize) -> f64 {
        let i = usize::try_from(y)
            .ok()
            .zip(usize::try_from(x).ok())
            .map(|(y, x)| y * W + x);
        match i.and_then(|i| self.state.get(i)) {
            Some(spot) if spot.written && usize::from(spot.turn) > turn => f64::from(spot.taken) / 255.0,
            _ => 1.0,
        }
    }

    /// The cover being written now, flat on `img` over all: growing to its size in ink over an eighth.
    pub(crate) fn ink(self, img: &mut Rgb8, d: &Draw) {
        let (p, eighth) = (d.p, d.bar() / 8.0);
        for w in self.writing {
            let u = ease((p - w.t) / eighth);
            ink_piece(img, d, &w.piece, 0.6 + 0.4 * u, u);
        }
    }

    /// The paper as the bites left it, on `img` (the bare page through the camera, 360 x 640): each pixel a bite
    /// reached scorched, with the torn rims there; the ink over it stands in the cover's relief.
    pub(crate) fn scorch(&self, img: &mut Rgb8) {
        let (pixels, _) = img.data.as_chunks_mut::<3>();
        for (px, spot) in pixels.iter_mut().zip(&self.state).filter(|(_, spot)| spot.burnt) {
            *px = spot.paper().map(|c| (c + 0.5).clamp(0.0, 255.0) as u8);
        }
    }

    /// How far the bites have singed the ink toward [`bites::SINGED_INK`] at the screen pixel (`x`, `y`), from 0 to 1.
    pub(crate) fn singe(&self, x: usize, y: usize) -> f64 {
        self.state.get(y * W + x).map_or(0.0, |spot| f64::from(spot.singe))
    }
}

/// The screen pixels from (`x0`, `y0`) to (`x1`, `y1`) cut to the screen, as the first and last column and row; `None`
/// where that is nothing.
pub(crate) fn span(x0: f64, y0: f64, x1: f64, y1: f64) -> Option<(usize, usize, usize, usize)> {
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    let (xa, ya) = (x0.floor().max(0.0), y0.floor().max(0.0));
    let (xb, yb) = (x1.ceil().min(W as f64 - 1.0), y1.ceil().min(H as f64 - 1.0));
    (xb >= xa && yb >= ya).then_some((xa as usize, ya as usize, xb as usize, yb as usize))
}

/// Tears `tear` into the screen's page `state`, the camera seeing the bare page through `lens`: each pixel whose
/// middle lies within the scorch's reach of the tear's edge has its paper scorched ([`bites::burn`]; the bare page
/// where no bite reached it before) and its ink singed ([`bites::singe`]), and as much of its ink taken away as lies
/// within the edge (all of it a half pixel inside, none a half pixel outside), the most any bite took. The tear bites
/// away the rims torn before where it opens the page, and tears its own as far as the page was whole (not bitten open
/// since it was last written, [`bites::torn`]).
fn burn(state: &mut Vec<Spot>, tear: Tear, d: &Draw, lens: &Lens) {
    let (z, paper) = (d.z(), &d.pic.paper);
    tear.on_screen(d.view, bites::BURN.max(0.5 / z), |sx, sy, x, y, e, b| {
        if state.is_empty() {
            *state = vec![Spot::default(); W * H];
        }
        let spot = &mut state[sy * W + sx];
        if !spot.burnt {
            spot.burnt = true;
            spot.paper = paper.bare_at(lens, sx, sy);
        }
        let whole = 1.0 - f64::from(spot.taken) / 255.0;
        let hole = (0.5 - e * z).clamp(0.0, 1.0);
        spot.taken = spot.taken.max((hole * 255.0).round() as u8);
        let k = bites::burn(e, b, x, y);
        for (c, s) in spot.paper.iter_mut().zip(bites::SCORCH) {
            *c = (f64::from(*c) + (s - f64::from(*c)) * k) as f32;
        }
        let (rim, torn) = (f64::from(spot.rim) * (1.0 - hole), bites::torn(e) * whole);
        spot.rim = (1.0 - (1.0 - rim) * (1.0 - torn)) as f32;
        spot.singe = (1.0 - (1.0 - f64::from(spot.singe)) * (1.0 - bites::singe(e))) as f32;
    });
}

/// The screen pixel `px` at (`x`, `y`) as `spot` says its page has become, flat, the camera seeing the bare page
/// through `lens`. Written cover is ink, and where bitten since, the paper as far as its ink was taken. Where the page
/// printed cover, as much of the ink it shows ([`coverage`]) is taken away as was bitten: what is drawn over it stays
/// and the ink under that goes. Where a bite reached, the paper and the ink are as the bites left them, scorched, torn
/// and singed.
fn paint(px: [u8; 3], spot: &Spot, (x, y): (usize, usize), paper: &Paper, lens: &Lens) -> [u8; 3] {
    if !spot.burnt {
        // written, and no bite since
        return INK;
    }
    let left = 1.0 - f64::from(spot.taken) / 255.0;
    let share = if spot.written {
        left
    } else {
        f64::from(coverage(px, paper.bare_at(lens, x, y))) * left
    };
    let (under, singe) = (spot.paper(), f64::from(spot.singe));
    std::array::from_fn(|k| {
        let ink = f64::from(INK[k]) + (bites::SINGED_INK[k] - f64::from(INK[k])) * singe;
        (under[k] + (ink - under[k]) * share + 0.5).clamp(0.0, 255.0) as u8
    })
}

/// How much of the cover's ink the printed page's pixel `px` shows over the bare page's `bare` there, 0 to 1: how far
/// along from the bare page to the ink it lies.
fn coverage(px: [u8; 3], bare: [f32; 3]) -> f32 {
    let (mut along, mut span) = (0.0, 0.0);
    for k in 0..3 {
        let e = bare[k] - f32::from(INK[k]);
        along += (bare[k] - f32::from(px[k])) * e;
        span += e * e;
    }
    if span > 1.0 {
        (along / span).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The screen pixels the piece holds through the camera, grown `k` times about its anchor, each by its page point
/// under its middle.
fn piece_pixels(d: &Draw, piece: &CoverPiece, k: f64, mut each: impl FnMut(usize, usize)) {
    let (cx, cy) = d.at(piece.x, piece.y);
    let reach = super::paper::reach(piece) * k * d.z() + 1.0;
    let Some((x0, y0, x1, y1)) = span(cx - reach, cy - reach, cx + reach, cy + reach) else {
        return;
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px, py) = super::camera::to_page(d.view, x as f64 + 0.5, y as f64 + 0.5);
            let (ux, uy) = (piece.x + (px - piece.x) / k, piece.y + (py - piece.y) / k);
            if piece.contains(ux, uy) {
                each(x, y);
            }
        }
    }
}

/// Writes the piece the turn `turn` wrote into the screen's page `state`: fresh ink, whatever was bitten there before
/// (the paper under it keeps its scorch and its rims).
fn write(state: &mut Vec<Spot>, d: &Draw, piece: &CoverPiece, turn: usize) {
    if state.is_empty() {
        *state = vec![Spot::default(); W * H];
    }
    let turn = u16::try_from(turn).unwrap_or(u16::MAX);
    piece_pixels(d, piece, 1.0, |x, y| {
        let spot = &mut state[y * W + x];
        spot.written = true;
        spot.taken = 0;
        spot.turn = turn;
        spot.singe = 0.0;
    });
}

/// Inks the piece on `img`, grown `k` times about its anchor, at strength `a`: cover being written.
fn ink_piece(img: &mut Rgb8, d: &Draw, piece: &CoverPiece, k: f64, a: f64) {
    if a <= 0.0 {
        return;
    }
    piece_pixels(d, piece, k, |x, y| {
        px::Surface::mix(img, x as i32, y as i32, INK_COL, a);
    });
}

/// How long a trail lingers behind its head, in beats: the stretch of way the head flew in that time.
fn lag(trail: Trail) -> f64 {
    match trail {
        Trail::None => 0.0,
        Trail::Line => 0.5,
        Trail::Sparks | Trail::Ripples | Trail::Zigzag => 0.75,
        Trail::Dashes | Trail::Dots | Trail::Wave => 1.0,
        Trail::Notes => 1.25,
        Trail::Smoke | Trail::Chain => 1.5,
        Trail::Cable => 2.0,
    }
}

/// The special the turn fired, by its kit: `None` for any other play.
pub(crate) fn special_of(m: &Match, turn: &Turn) -> Option<&'static bf_barfight::kit::Special> {
    let Play::Special { level, .. } = &turn.play else {
        return None;
    };
    let kit = bf_barfight::kit::kit(&m.names[turn.side.index()])?;
    kit.specials.iter().find(|s| s.level == *level)
}

/// The turn's special's form (for a copy, the form it fired back): `None` for any other play.
pub(crate) fn form_of(turn: &Turn) -> Option<Form> {
    match &turn.play {
        Play::Special { form, .. } => Some(*form),
        _ => None,
    }
}

/// The rule the turn's trick bent: `None` for any other play (a copy fires what it copied, not a trick).
pub(crate) fn trick_of(m: &Match, turn: &Turn) -> Option<Trick> {
    (form_of(turn) == Some(Form::Trick))
        .then(|| special_of(m, turn).and_then(|s| s.trick))
        .flatten()
}

/// Whether the turn fired its fighter's normal attack: a shot, an opening shot, or the shot a shield or a cover fires.
fn fires_attack(turn: &Turn) -> bool {
    matches!(
        turn.play,
        Play::Shot
            | Play::Open
            | Play::Special {
                form: Form::Shield | Form::Cover,
                ..
            }
    )
}

/// How big the turn's shots fly next to the fighter's own: a giant three times, the small pieces of a swarm, many shots
/// and a slip-through smaller, a fan's five a little smaller; a way from a hit (a chain's jump, a split's piece) at
/// three quarters.
fn scale(m: &Match, turn: &Turn, from_hit: bool) -> f64 {
    let base = match form_of(turn) {
        Some(Form::Giant) => 3.0,
        Some(Form::Swarm | Form::ManyShots) => 0.6,
        Some(Form::Fan) => 0.75,
        Some(Form::Trick) if trick_of(m, turn) == Some(Trick::SlipThrough) => 0.55,
        _ => 1.0,
    };
    if from_hit { base * 0.75 } else { base }
}

/// The shots of the turn `k` in flight at the picture's time, and the bursts of its hits.
pub(crate) fn fly(img: &mut Rgb8, d: &Draw, k: usize) {
    let (m, p, bar) = (d.m(), d.p, d.bar());
    let turn = &m.turns[k];
    let look = d.pic.scene.looks[turn.side.index()];
    let col = d.color(turn.side);
    let eighth = bar / 8.0;
    // a beam is a line, drawn with its special
    if form_of(turn) != Some(Form::Beam) {
        let chained = lands_as(m, turn) == Some(Landing::Chain);
        for (i, (trace, &leaves)) in turn.traces.iter().zip(&d.pic.scene.ways[k]).enumerate() {
            let from_hit = matches!(leaves, Leaves::Hit { .. });
            let trail = match look.trail {
                Trail::Cable | Trail::Zigzag => look.trail,
                _ if from_hit && chained => Trail::Chain,
                other => other,
            };
            let copies = if i == 0 && fires_attack(turn) {
                look.count.max(1)
            } else {
                1
            };
            let way = Way::new(trace, leaves, turn.t_one, bar);
            let size = look.size * scale(m, turn, from_hit) * d.z();
            way.trail(img, d, trail, size, col);
            // the last of a burst first, so the first flies over the rest
            for c in (0..copies).rev() {
                way.glyph(img, d, &look, size, f64::from(c) * eighth, col);
            }
        }
    }
    for h in &turn.hits {
        let u = (p - h.t) / eighth;
        if (0.0..1.0).contains(&u) {
            burst(img, d, (h.x, h.y), d.color(m.balls[h.by].side), u, turn.n);
        }
    }
}

/// A way a shot flies, with its points' distances along it.
struct Way<'a> {
    trace: &'a bf_barfight::shot::Trace,
    leaves: Leaves,
    along: Vec<f64>,
    one: f64,
    bar: f64,
}

impl<'a> Way<'a> {
    fn new(trace: &'a bf_barfight::shot::Trace, leaves: Leaves, one: f64, bar: f64) -> Way<'a> {
        Way {
            trace,
            leaves,
            along: lengths(&trace.path.pts),
            one,
            bar,
        }
    }

    /// Its length.
    fn total(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// How far along its head is at `t`, the shot flying `shift` seconds late.
    fn flown(&self, t: f64, shift: f64) -> Option<f64> {
        way_flown(self.trace, &self.along, self.leaves, self.one + shift, self.bar, t)
    }

    /// The point `s` along it.
    fn point(&self, s: f64) -> [f64; 2] {
        point_along(&self.trace.path.pts, &self.along, s)
    }

    /// Which way it runs at `s`, in radians clockwise from the right (0 where it does not run).
    fn heading(&self, s: f64) -> f64 {
        let total = self.total();
        let (a, b) = (self.point((s - 2.0).max(0.0)), self.point((s + 2.0).min(total)));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        if dx == 0.0 && dy == 0.0 {
            0.0
        } else {
            dmath::atan2(dy, dx)
        }
    }

    /// The glyph at its head while it flies, `size` pixels from its middle to its edge, the shot flying `shift`
    /// seconds late. A spinning glyph turns at its spin; else one that faces its way faces it, and the rest stand up.
    fn glyph(&self, img: &mut Rgb8, d: &Draw, look: &ShotLook, size: f64, shift: f64, col: V3) {
        let Some(s) = self.flown(d.p, shift).filter(|&s| s < self.total()) else {
            return;
        };
        let [x, y] = self.point(s);
        let pose = if look.spin != 0.0 {
            Pose {
                turn: look.spin * dmath::TAU * d.p,
                ..Pose::at(d.at(x, y), size)
            }
        } else if looks::faces_its_way(look.glyph) {
            Pose::facing(d.at(x, y), size, self.heading(s))
        } else {
            Pose::at(d.at(x, y), size)
        };
        looks::draw_glyph(img, look.glyph, pose, col, 1.0);
    }

    /// Its trail behind a glyph `size` pixels from its middle to its edge: the stretch of way its head flew in the
    /// trail's lag, running out behind it once it is done.
    fn trail(&self, img: &mut Rgb8, d: &Draw, trail: Trail, size: f64, col: V3) {
        if trail == Trail::None {
            return;
        }
        let Some(s1) = self.flown(d.p, 0.0) else {
            return;
        };
        let lag = lag(trail) * self.bar / 4.0;
        let s0 = self.flown(d.p - lag, 0.0).unwrap_or(0.0);
        if s1 - s0 < 0.5 {
            return;
        }
        // a point every unit or two, each with how far along it lies and how near the head it is (0 to 1)
        let n = ((s1 - s0) / 1.5).ceil().max(1.0) as usize;
        let pts: Vec<(f64, f64, f64, f64)> = (0..=n)
            .map(|j| {
                let s = s0 + (s1 - s0) * j as f64 / n as f64;
                let [x, y] = self.point(s);
                let (sx, sy) = d.at(x, y);
                (sx, sy, s, j as f64 / n as f64)
            })
            .collect();
        draw_trail(img, d, trail, &pts, size, col, s0 < 1.0);
    }
}

/// The across of a trail at its `j`th point: the screen direction a quarter turn from the way's there.
fn across(pts: &[(f64, f64, f64, f64)], j: usize) -> (f64, f64) {
    let (a, b) = (pts[j.saturating_sub(1)], pts[(j + 1).min(pts.len() - 1)]);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt();
    if l > 0.0 { (-dy / l, dx / l) } else { (0.0, 0.0) }
}

/// Draws the trail `trail` through `pts` (screen x and y, how far along the way, how near the head) behind a glyph
/// `size` pixels from its middle to its edge, in `col`; `start` where it still reaches the way's start (a cable's
/// plug).
fn draw_trail(img: &mut Rgb8, d: &Draw, trail: Trail, pts: &[(f64, f64, f64, f64)], size: f64, col: V3, start: bool) {
    let z = d.z();
    let xy = |j: usize| (pts[j].0, pts[j].1);
    // the points where a mark every `every` units along the way falls, anchored to the way so it does not crawl
    let every = |step: f64| (1..pts.len()).filter(move |&j| (pts[j].2 / step).floor() != (pts[j - 1].2 / step).floor());
    match trail {
        Trail::None => {}
        Trail::Line => {
            let w = |j: usize| (0.45 * size * pts[j].3).max(1.0);
            for j in 1..pts.len() {
                px::line(img, xy(j - 1), xy(j), w(j) + 2.0, INK_COL, 1.0);
            }
            for j in 1..pts.len() {
                px::line(img, xy(j - 1), xy(j), w(j), col, 1.0);
            }
        }
        Trail::Dashes => {
            for (j, pt) in pts.iter().enumerate().skip(1) {
                if pt.2 % 9.0 < 5.0 {
                    let w = (2.2 * z * (0.4 + 0.6 * pt.3)).max(1.0);
                    looks::ink_line(img, xy(j - 1), xy(j), w, col, 1.0);
                }
            }
        }
        Trail::Dots => {
            for j in every(8.0) {
                looks::ink_disc(img, xy(j), (2.2 * z * (0.3 + 0.7 * pts[j].3)).max(0.8), col, 1.0);
            }
        }
        Trail::Notes => {
            for (k, j) in every(20.0).enumerate() {
                let (ax, ay) = across(pts, j);
                let side = if k % 2 == 0 { 3.0 } else { -3.0 } * z;
                let c = (pts[j].0 + ax * side, pts[j].1 + ay * side);
                looks::draw_glyph(img, Glyph::NoteHead, Pose::at(c, (3.2 * z).max(2.0)), col, 1.0);
            }
        }
        Trail::Sparks => {
            for (k, j) in every(12.0).enumerate() {
                let (ax, ay) = across(pts, j);
                let side = if k % 2 == 0 { 4.0 } else { -4.0 } * z;
                let c = (pts[j].0 + ax * side, pts[j].1 + ay * side);
                let size = ((1.5 + 3.0 * pts[j].3) * z).max(1.5);
                looks::draw_glyph(img, Glyph::Spark, Pose::at(c, size), pale(col), 1.0);
            }
        }
        Trail::Smoke => {
            for j in every(7.0) {
                let f = pts[j].3;
                px::disc(img, xy(j), (2.0 + 5.0 * (1.0 - f)) * z, [200.0, 196.0, 204.0], 0.3 * f);
            }
        }
        Trail::Wave => {
            let wavy: Vec<(f64, f64)> = (0..pts.len())
                .map(|j| {
                    let (ax, ay) = across(pts, j);
                    let off = 4.0 * z * dmath::sin(dmath::TAU * pts[j].2 / 20.0) * pts[j].3;
                    (pts[j].0 + ax * off, pts[j].1 + ay * off)
                })
                .collect();
            looks::ink_polyline(img, &wavy, (1.6 * z).max(1.0), col, 1.0);
        }
        Trail::Ripples => {
            for j in every(14.0) {
                let f = pts[j].3;
                let ahead = {
                    let (a, b) = (pts[j.saturating_sub(1)], pts[j]);
                    dmath::atan2(b.1 - a.1, b.0 - a.0)
                };
                let r = (3.0 + 7.0 * (1.0 - f)) * z;
                let w = (1.2 * z).max(1.0);
                looks::ink_arc(img, xy(j), r, w, ahead - 0.9, ahead + 0.9, col, 1.0);
            }
        }
        Trail::Zigzag => {
            let zig: Vec<(f64, f64)> = every(5.0)
                .map(|j| {
                    let (ax, ay) = across(pts, j);
                    let side = if (pts[j].2 / 5.0).floor() as i64 % 2 == 0 {
                        4.0
                    } else {
                        -4.0
                    } * z;
                    (pts[j].0 + ax * side, pts[j].1 + ay * side)
                })
                .chain(std::iter::once(xy(pts.len() - 1)))
                .collect();
            looks::ink_polyline(img, &zig, (1.5 * z).max(1.0), col, 1.0);
        }
        Trail::Cable => {
            let line: Vec<(f64, f64)> = (0..pts.len()).map(xy).collect();
            looks::ink_polyline(img, &line, (2.6 * z).max(1.5), col, 1.0);
            if start {
                looks::ink_disc(img, xy(0), (2.5 * z).max(1.5), col, 1.0);
            }
        }
        Trail::Chain => {
            for (k, j) in every(7.0).enumerate() {
                if k % 2 == 0 {
                    px::ring(img, xy(j), (2.4 * z).max(1.2), (1.3 * z).max(1.0), INK_COL, 1.0);
                } else {
                    let (ax, ay) = across(pts, j);
                    let (bx, by) = (ay, -ax);
                    let l = 2.4 * z;
                    let c = xy(j);
                    px::line(
                        img,
                        (c.0 - bx * l, c.1 - by * l),
                        (c.0 + bx * l, c.1 + by * l),
                        (1.3 * z).max(1.0),
                        INK_COL,
                        1.0,
                    );
                }
            }
        }
    }
}

/// A hit's burst: six short strokes thrown out from where it landed, in the hitter's colour with an ink edge, flying
/// out and shrinking over an eighth (`u` from 0 to 1).
fn burst(img: &mut Rgb8, d: &Draw, at: (f64, f64), col: V3, u: f64, turn: u32) {
    let z = d.z();
    let c = d.at(at.0, at.1);
    let r0 = (5.0 + 14.0 * u) * z;
    let r1 = r0 + 8.0 * (1.0 - u) * z;
    let w = (1.8 * z).max(1.0);
    for k in 0..6 {
        let a = f64::from(k) * dmath::TAU / 6.0 + f64::from(turn % 6) * 0.17;
        let (cos, sin) = (dmath::cos(a), dmath::sin(a));
        looks::ink_line(
            img,
            (c.0 + cos * r0, c.1 + sin * r0),
            (c.0 + cos * r1, c.1 + sin * r1),
            w,
            col,
            1.0,
        );
    }
}
