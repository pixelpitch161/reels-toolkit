//! The page Bar Fight is fought on: one sheet of music in landscape, two phone screens wide, 720 by 392 units (the
//! phone frame is 360 by 640). The two sides float in its middle, 8 to 11 radii apart, side A left of the middle line
//! and side B right of it, with cover printed between and around them: big notes and note heads, as many as the desk's
//! Cover slider asks for, of the two kinds as its Mix slider mixes them. Units are the page's, from its top left
//! corner, x across and y down.
//!
//! A match draws its page from its seed: first where the balls float ([`spots`]), then the cover
//! ([`cover_pieces`]). For a number of balls a side the page always takes the same draws, whatever the cover settings,
//! so the match's later draws (the coin toss, the brains) do not depend on them. Shots meet the cover as a
//! [`CoverGrid`], cells of [`CELL`] units that bites open; the holes stay to the end of the match.

use std::ops::Range;

use bf_core::dmath;
use bf_core::fightfile::BALLS;
use bf_core::rng::Generator;
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::geom::dist;

/// The page's width: two phone screens.
pub const PAGE_W: f64 = 720.0;
/// The page's height: the field and a little paper over and under it. Its top and bottom edges are what a bank shot
/// bounces off.
pub const PAGE_H: f64 = 392.0;
/// A ball's radius.
pub const BALL_R: f64 = 22.0;
/// A [`CoverGrid`] cell's side: the page is 360 cells across and 196 down.
pub const CELL: f64 = 2.0;

/// Where a ball floats as the match starts. With three or four a side it stays there all match; with one or two a blow that
/// bursts one of its glasses knocks it to another place ([`elsewhere`]).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BallSpot {
    /// Its side.
    pub side: Side,
    /// Its place among its side's balls, from 0.
    pub idx: u8,
    /// Its middle, across the page.
    pub x: f64,
    /// Its middle, down the page.
    pub y: f64,
}

/// The spots for 1 to 4 balls a side (`BASE[side][balls - 1]`), before the seed moves them: two columns a side, 125 and
/// 75 units from the middle line, taken in turns down the rows (one a side: 85 from it), side A's 4 lower than the
/// rows and side B's 4 higher. The lowest ball of side B always stands in the inner column, clear of the phone's
/// buttons.
const BASE: [[&[[f64; 2]]; 4]; 2] = [
    [
        &[[275.0, 208.0]],
        &[[285.0, 145.0], [235.0, 255.0]],
        &[[235.0, 105.0], [285.0, 200.0], [235.0, 295.0]],
        &[[285.0, 80.0], [235.0, 160.0], [285.0, 240.0], [235.0, 320.0]],
    ],
    [
        &[[445.0, 184.0]],
        &[[485.0, 137.0], [435.0, 247.0]],
        &[[435.0, 97.0], [485.0, 192.0], [435.0, 287.0]],
        &[[485.0, 72.0], [435.0, 152.0], [485.0, 232.0], [435.0, 312.0]],
    ],
];
/// How far the seed moves a ball from its base spot, across and up or down.
const NUDGE: [f64; 2] = [12.0, 10.0];
/// The same with one ball a side, which has the whole height to itself.
const NUDGE_ALONE: [f64; 2] = [12.0, 24.0];
/// The box a side's balls are kept in (`KEEP[side]`): x from and to, then y from and to.
const KEEP: [[f64; 4]; 2] = [[205.0, 305.0, 48.0, 344.0], [415.0, 515.0, 48.0, 344.0]];
/// How near two balls' middles may come: three radii.
const APART: f64 = 3.0 * BALL_R;
/// How many times a ball's move is drawn again while it comes too near a ball already placed, before the ball takes
/// its base spot.
const REDRAWS: usize = 8;

/// Where the balls float, `balls` a side (1 to 4, as [`BALLS`] allows; a number outside counts as the nearer end):
/// side A's in order, then side B's. Each starts from its base spot for that many a side and the seed moves it, two
/// draws (across, then up or down), up to 12 across and 10 up or down (24 where it is alone), kept in its side's box
/// (x 205 to 305 for A and 415 to 515 for B, y 48 to 344). A move that brings it within three radii of a ball already
/// placed is drawn again, up to 8 times; then the ball takes its base spot.
pub fn spots(balls: u8, rng: &mut Generator) -> Vec<BallSpot> {
    let n = usize::from(balls.clamp(BALLS.0, BALLS.1));
    let nudge = if n == 1 { NUDGE_ALONE } else { NUDGE };
    let mut placed = Vec::with_capacity(2 * n);
    for side in [Side::A, Side::B] {
        for (idx, &base) in (0..).zip(BASE[side.index()][n - 1]) {
            let [x, y] = place(base, nudge, KEEP[side.index()], &placed, rng);
            placed.push(BallSpot { side, idx, x, y });
        }
    }
    placed
}

/// One ball's spot: `base` moved by the seed by up to `nudge` and kept in `keep`, at least [`APART`] from every ball in `placed`; a
/// first try and up to [`REDRAWS`] more, then `base` itself.
fn place(base: [f64; 2], nudge: [f64; 2], keep: [f64; 4], placed: &[BallSpot], rng: &mut Generator) -> [f64; 2] {
    let ([bx, by], [x_from, x_to, y_from, y_to], [nx, ny]) = (base, keep, nudge);
    for _ in 0..=REDRAWS {
        let x = (bx + rng.uniform(-nx, nx)).clamp(x_from, x_to);
        let y = (by + rng.uniform(-ny, ny)).clamp(y_from, y_to);
        if placed
            .iter()
            .all(|p| (p.x - x) * (p.x - x) + (p.y - y) * (p.y - y) >= APART * APART)
        {
            return [x, y];
        }
    }
    base
}

/// The places a ball of side A can be knocked to: columns from the first of these to the second and rows from the first of
/// these to the second, so many of each; side B's are their mirror image. They reach farther to the middle and to the page's
/// top and foot than the places a match starts from: a duel wanders over the whole page.
const ELSEWHERE: ([f64; 2], [f64; 2]) = ([196.0, 316.0], [60.0, 336.0]);
const PLACES: [u32; 2] = [7, 10];
/// Below this row side B's places end this far across, clear of the phone's buttons.
const BUTTONS: [f64; 2] = [250.0, 466.0];
/// How far a ball is knocked at least and at most: far enough for other lines and other neighbours, and as far as a beat
/// takes it without a rush.
const KNOCKED: [f64; 2] = [4.4 * BALL_R, 9.0 * BALL_R];
/// How near another ball's middle its new place may be (two mats, side by side), and how near and how far the nearest enemy:
/// about as the sides stand at the start.
const BESIDE: f64 = 3.6 * BALL_R;
const ENEMY: [f64; 2] = [6.6 * BALL_R, 11.8 * BALL_R];

/// Another free place of the page for a ball of `side` that stands at `from` and is knocked away, `draw` (0 to 1) picking one
/// of those there are: far enough from its old one ([`KNOCKED`]), its mat on paper with no cover left on it, beside no
/// other ball (`others`, their middles, also of those that are gone: their mats lie there), and the nearest of the enemies
/// that stand (`enemies`) as far away as a shot is made for. `None` where there is none: then it stays.
pub fn elsewhere(
    side: Side,
    from: [f64; 2],
    others: &[[f64; 2]],
    enemies: &[[f64; 2]],
    cover: &CoverGrid,
    draw: f64,
) -> Option<[f64; 2]> {
    let ([x0, x1], [y0, y1]) = ELSEWHERE;
    let of = |i: u32, n: u32, a: f64, b: f64| a + (b - a) * f64::from(i) / f64::from(n - 1);
    let fits = |&at: &[f64; 2]| {
        let near = |p: &[f64; 2]| dist(*p, at);
        let enemy = enemies.iter().map(near).fold(f64::INFINITY, f64::min);
        (KNOCKED[0]..=KNOCKED[1]).contains(&near(&from))
            && !(side == Side::B && at[1] > BUTTONS[0] && at[0] > BUTTONS[1])
            && others.iter().all(|p| near(p) >= BESIDE)
            && (ENEMY[0]..=ENEMY[1]).contains(&enemy)
            && cover.bare(at[0], at[1], BALL_R + COVER_CLEAR)
    };
    let places: Vec<[f64; 2]> = (0..PLACES[1])
        .flat_map(|r| (0..PLACES[0]).map(move |c| [of(c, PLACES[0], x0, x1), of(r, PLACES[1], y0, y1)]))
        .map(|[x, y]| if side == Side::A { [x, y] } else { [PAGE_W - x, y] })
        .filter(fits)
        .collect();
    let pick = (draw.clamp(0.0, 1.0) * places.len() as f64) as usize;
    places.get(pick.min(places.len().saturating_sub(1))).copied()
}

/// The cover's two kinds, which the desk's Mix slider mixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PieceKind {
    /// A note head on its own.
    NoteHead,
    /// A big eighth note: a head, a stem and a flag.
    BigNote,
}

/// A piece of cover printed or written on the page. Its fields alone set its shape ([`CoverPiece::contains`]), which
/// the [`CoverGrid`] fills and the picture inks: its kind's outline around the anchor (`x`, `y`), scaled by `s` and
/// turned by `rot`. Unturned, in units of `s`:
///
/// - a [`PieceKind::NoteHead`] is an ellipse on the anchor with half-axes 27 and 19, its long axis turned 20 degrees
///   up to the right, as note heads are printed;
/// - a [`PieceKind::BigNote`] is a head, an ellipse with half-axes 24 across and 17 up and down, its middle 34 below the
///   anchor; a stem 6 wide and 96 tall rising from the head's right edge (its right side on that edge, from the head's
///   middle to 62 above the anchor); and a flag 30 long leaning out from the stem's top, a band as wide across as the
///   stem going 3 right for every 4 down (18 across and 24 down in all).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CoverPiece {
    /// Its kind.
    pub kind: PieceKind,
    /// Its anchor across the page: a note head's middle; a big note's head's middle.
    pub x: f64,
    /// Its anchor down the page: a note head's middle; 34 `s` above a big note's head's middle.
    pub y: f64,
    /// Its size, the scale of its outline: the page prints cover at 0.45 to 0.7.
    pub s: f64,
    /// A turn of the whole piece about its anchor, in radians; y is down, so a negative turn raises its right side.
    /// The page prints every piece unturned (0).
    pub rot: f64,
}

/// A note head's half-axes, in units of its size: along its long axis and across it.
const HEAD_AXES: [f64; 2] = [27.0, 19.0];
/// How far a note head's long axis is turned from the page's across, in radians: 20 degrees up to the right.
const HEAD_TURN: f64 = -20.0 * dmath::PI / 180.0;
/// A big note's head's half-axes, across and up and down, in units of its size.
const NOTE_AXES: [f64; 2] = [24.0, 17.0];
/// How far below a big note's anchor its head's middle hangs, in units of its size.
const NOTE_DROP: f64 = 34.0;
/// A big note's stem, in units of its size: its width and its height.
const STEM: [f64; 2] = [6.0, 96.0];
/// A big note's flag, in units of its size: how far it runs across and down from the stem's top (30 long).
const FLAG: [f64; 2] = [18.0, 24.0];

impl PieceKind {
    /// How far a piece of this kind at size 1 reaches from its anchor, whatever its turn: a note head's long
    /// half-axis; for a big note the far corners of the box around it (24 left of the anchor to 42 right, 62 up to 51
    /// down), 74.9 away.
    fn reach(self) -> f64 {
        match self {
            PieceKind::NoteHead => HEAD_AXES[0],
            PieceKind::BigNote => 75.0,
        }
    }
}

impl CoverPiece {
    /// Whether the point (`x`, `y`) is on the piece: inside its outline (see [`CoverPiece`]).
    pub fn contains(&self, x: f64, y: f64) -> bool {
        Shape::of(self).contains(x, y)
    }
}

/// A piece's outline on the page, its turn worked out once for testing many points.
struct Shape {
    piece: CoverPiece,
    /// The cosine and sine of the piece's whole turn: its `rot`, and a note head's own.
    cos: f64,
    sin: f64,
}

impl Shape {
    fn of(piece: &CoverPiece) -> Shape {
        let turn = match piece.kind {
            PieceKind::NoteHead => piece.rot + HEAD_TURN,
            PieceKind::BigNote => piece.rot,
        };
        Shape {
            piece: *piece,
            cos: dmath::cos(turn),
            sin: dmath::sin(turn),
        }
    }

    /// Whether the point is inside: turned back into the piece's own frame (u across, v down), in units of its size.
    fn contains(&self, x: f64, y: f64) -> bool {
        let p = &self.piece;
        let (dx, dy) = (x - p.x, y - p.y);
        let u = (self.cos * dx + self.sin * dy) / p.s;
        let v = (self.cos * dy - self.sin * dx) / p.s;
        match p.kind {
            PieceKind::NoteHead => in_ellipse(u, v, HEAD_AXES),
            PieceKind::BigNote => {
                let ([width, height], [across, down]) = (STEM, FLAG);
                // the stem's right side is the head's right edge; it rises from the head's middle to its top
                let (right, top) = (NOTE_AXES[0], NOTE_DROP - height);
                let stem = (right - width..=right).contains(&u) && (top..=NOTE_DROP).contains(&v);
                // the flag: the stem's top, moved right `across` for every `down` it goes down
                let below = v - top;
                let flag =
                    (0.0..=down).contains(&below) && (right - width..=right).contains(&(u - below * across / down));
                stem || flag || in_ellipse(u, v - NOTE_DROP, NOTE_AXES)
            }
        }
    }
}

/// Whether (`u`, `v`) is inside the ellipse on (0, 0) with half-axes `a` across and `b` up and down.
fn in_ellipse(u: f64, v: f64, [a, b]: [f64; 2]) -> bool {
    (u / a) * (u / a) + (v / b) * (v / b) <= 1.0
}

/// The cover's candidates: 4 columns and 5 rows across the page's middle, the first at this point, this far apart, each
/// moved by up to this much, at a size from the first number to the two together.
const COVER_FROM: [f64; 2] = [294.0, 60.0];
const COVER_STEP: [f64; 2] = [44.0, 68.0];
const COVER_MOVE: [f64; 2] = [12.0, 14.0];
const COVER_SIZE: [f64; 2] = [0.45, 0.25];
/// How far a piece of cover keeps from a ball's edge, so that the ball's mat lies on bare paper.
const COVER_CLEAR: f64 = 8.0;
/// The box round a piece of either kind, from its anchor, in units of its size: left, up, right and down.
const COVER_BOX: [f64; 4] = [27.0, 62.0, 42.0, 51.0];

/// The page's cover at the desk's Cover (from 0, a few notes, to 1, lots) and Mix (from 0, all big notes, to 1, all
/// note heads), round the balls at `balls`. The seed draws 20 candidates, 4 columns by 5 rows across the page's middle,
/// row by row, five draws each in this order: across, up to 12 from column c's 294 + 44c; down, up to 14 from row r's
/// 60 + 68r; the size 0.45 + 0.25u; a kind key; an order key. A candidate whose box (a big note's and a note head's
/// together, whichever it is) comes within 8 units of a ball's edge is passed over. Of the others, in order of their
/// order keys, the first round(2 + 10 cover) are kept (a cover outside 0 to 1 counts as the nearer end), each a note
/// head when its kind key is below `mix` and a big note otherwise, printed unturned.
///
/// So the Cover slider only adds or takes away pieces, the Mix slider only changes kinds, and the generator always
/// takes the same 100 draws. With four balls a side about nine candidates have room, so its slider ends at 0.7.
pub fn cover_pieces(cover: f64, mix: f64, balls: &[BallSpot], rng: &mut Generator) -> Vec<CoverPiece> {
    let ([x0, y0], [dx, dy], [mx, my], [s0, ds]) = (COVER_FROM, COVER_STEP, COVER_MOVE, COVER_SIZE);
    let mut candidates = Vec::with_capacity(20);
    for r in 0..5_u32 {
        for c in 0..4_u32 {
            let x = x0 + dx * f64::from(c) + rng.uniform(-mx, mx);
            let y = y0 + dy * f64::from(r) + rng.uniform(-my, my);
            let s = s0 + ds * rng.random();
            let kind_key = rng.random();
            let order_key = rng.random();
            let kind = if kind_key < mix {
                PieceKind::NoteHead
            } else {
                PieceKind::BigNote
            };
            let piece = CoverPiece {
                kind,
                x,
                y,
                s,
                rot: 0.0,
            };
            if balls.iter().all(|b| room_beside(&piece, b)) {
                candidates.push((order_key, piece));
            }
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let keep = (2.0 + 10.0 * cover.clamp(0.0, 1.0)).round() as usize;
    candidates.into_iter().take(keep).map(|(_, piece)| piece).collect()
}

/// Whether the box round an unturned piece keeps [`COVER_CLEAR`] from the ball's edge.
fn room_beside(piece: &CoverPiece, ball: &BallSpot) -> bool {
    let [left, up, right, down] = COVER_BOX.map(|v| v * piece.s);
    let dx = (piece.x - left - ball.x).max(ball.x - piece.x - right).max(0.0);
    let dy = (piece.y - up - ball.y).max(ball.y - piece.y - down).max(0.0);
    let far = BALL_R + COVER_CLEAR;
    dx * dx + dy * dy >= far * far
}

/// The page's cells across and down.
const COLS: usize = (PAGE_W / CELL) as usize;
const ROWS: usize = (PAGE_H / CELL) as usize;

/// Whose shot changes the page: its side and its turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Owner {
    /// The shooter's side.
    pub side: Side,
    /// The turn of the shot.
    pub turn: u32,
}

/// The cover as shots meet it: the page in 360 by 196 cells of [`CELL`] units, each cover or open. A cell is cover
/// where a piece holds its middle. Bites open cover cells. Off the page is open.
///
/// Small, since a team brain tries its shots on copies: a bit a cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverGrid {
    /// A bit a cell, set where it is cover: cell (i, j), i across and j down from the top left, is bit `j * COLS + i`.
    solid: Vec<u64>,
    /// For each side, side A first, a bit a cell set where the cover is that side's own writing, which its shots do not
    /// meet: empty until it writes any.
    own: [Vec<u64>; 2],
}

impl CoverGrid {
    /// The cover `pieces` print: every cell whose middle one of them holds.
    pub fn from_pieces(pieces: &[CoverPiece]) -> CoverGrid {
        let mut grid = CoverGrid {
            solid: vec![0; (COLS * ROWS).div_ceil(64)],
            own: [Vec::new(), Vec::new()],
        };
        for piece in pieces {
            grid.write(piece, None);
        }
        grid
    }

    /// Whether the point is on cover (off the page it is not).
    pub fn solid(&self, x: f64, y: f64) -> bool {
        cell_at(x, y).is_some_and(|c| bit(&self.solid, c))
    }

    /// Whether the point is on cover that the shots of `side` meet: any but what that side wrote itself.
    pub fn solid_for(&self, side: Side, x: f64, y: f64) -> bool {
        let own = &self.own[side.index()];
        cell_at(x, y).is_some_and(|c| bit(&self.solid, c) && (own.is_empty() || !bit(own, c)))
    }

    /// Whether no cover is left within `r` of (`x`, `y`).
    pub fn bare(&self, x: f64, y: f64, r: f64) -> bool {
        span(y - r, y + r, ROWS).all(|j| {
            span(x - r, x + r, COLS).all(|i| {
                let (dx, dy) = (middle(i) - x, middle(j) - y);
                dx * dx + dy * dy > r * r || !bit(&self.solid, j * COLS + i)
            })
        })
    }

    /// Opens the cover cells whose middles lie within `r` of (`x`, `y`), and returns how many it opened.
    pub fn bite(&mut self, x: f64, y: f64, r: f64) -> u32 {
        let mut n = 0;
        for j in span(y - r, y + r, ROWS) {
            for i in span(x - r, x + r, COLS) {
                let (dx, dy, c) = (middle(i) - x, middle(j) - y, j * COLS + i);
                if dx * dx + dy * dy <= r * r && bit(&self.solid, c) {
                    self.solid[c / 64] &= !(1_u64 << (c % 64));
                    n += 1;
                }
            }
        }
        n
    }

    /// Writes `piece` as cover: every cell whose middle it holds is cover, holes included. Where a side writes it (`by`), the cells it fills are its own, which its shots do not meet; what was cover
    /// already stays what it was, but where the other side wrote it, it is met by both. What runs off the page is left
    /// out.
    pub fn write(&mut self, piece: &CoverPiece, by: Option<Side>) {
        let shape = Shape::of(piece);
        let reach = piece.s.abs() * piece.kind.reach();
        for j in span(piece.y - reach, piece.y + reach, ROWS) {
            for i in span(piece.x - reach, piece.x + reach, COLS) {
                if !shape.contains(middle(i), middle(j)) {
                    continue;
                }
                let c = j * COLS + i;
                let (word, flag) = (c / 64, 1_u64 << (c % 64));
                let was = self.solid[word] & flag != 0;
                self.solid[word] |= flag;
                for side in [Side::A, Side::B] {
                    let own = &mut self.own[side.index()];
                    if by == Some(side) && !was {
                        own.resize(self.solid.len(), 0);
                        own[word] |= flag;
                    } else if by != Some(side) && !own.is_empty() {
                        own[word] &= !flag;
                    }
                }
            }
        }
    }
}

/// The number of the cell holding the point (`j * COLS + i`), or `None` off the page.
fn cell_at(x: f64, y: f64) -> Option<usize> {
    let on_page = (0.0..PAGE_W).contains(&x) && (0.0..PAGE_H).contains(&y);
    // CELL is a power of two, so the divisions are exact and the casts floor
    on_page.then(|| (y / CELL) as usize * COLS + (x / CELL) as usize)
}

/// The middle of the cell `i` cells along (across or down).
fn middle(i: usize) -> f64 {
    (i as f64 + 0.5) * CELL
}

/// The cells, along an axis of `n` cells, that the stretch from `lo` to `hi` meets: none where it misses the page (or
/// is not a number).
fn span(lo: f64, hi: f64, n: usize) -> Range<usize> {
    let (first, last) = ((lo / CELL).floor(), (hi / CELL).floor());
    if first <= last && last >= 0.0 && first < n as f64 {
        first.max(0.0) as usize..(last as usize).min(n - 1) + 1
    } else {
        0..0
    }
}

/// Bit `c` of a bit set.
fn bit(bits: &[u64], c: usize) -> bool {
    (bits[c / 64] >> (c % 64)) & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use PieceKind::{BigNote, NoteHead};

    /// A ball knocked away lands far from its old place, on bare paper, beside nobody, with its enemy in reach, on its own side
    /// of the page; every draw gives a place where there is one, and different draws different ones.
    #[test]
    fn a_ball_is_knocked_to_a_free_place() {
        let mut found = 0;
        for seed in 0..60 {
            let (spots, pieces, _) = page(seed, 1 + (seed % 2) as u8, 0.5, 0.5);
            let grid = CoverGrid::from_pieces(&pieces);
            for b in &spots {
                let at = |p: &BallSpot| [p.x, p.y];
                let others: Vec<[f64; 2]> = spots.iter().filter(|o| *o != b).map(at).collect();
                let enemies: Vec<[f64; 2]> = spots.iter().filter(|o| o.side != b.side).map(at).collect();
                let to = |draw: f64| elsewhere(b.side, at(b), &others, &enemies, &grid, draw);
                let (Some(one), Some(other)) = (to(0.0), to(1.0)) else {
                    continue;
                };
                found += 1;
                for q in [one, other, to(0.5).expect("between them")] {
                    assert!(
                        dist(q, at(b)) >= KNOCKED[0] && others.iter().all(|&o| dist(o, q) >= BESIDE),
                        "{q:?}"
                    );
                    assert!(
                        (q[0] < PAGE_W / 2.0) == (b.side == Side::A) && grid.bare(q[0], q[1], BALL_R),
                        "{q:?}"
                    );
                }
                assert!(one != other || to(0.5) == Some(one));
            }
        }
        assert!(found > 150, "only {found} of 180 balls have somewhere to go");
    }

    /// A page as a match draws it from its seed: the balls' spots, then the cover; with the generator's next draw (the
    /// coin toss's), which must not depend on the cover settings.
    fn page(seed: u64, balls: u8, cover: f64, mix: f64) -> (Vec<BallSpot>, Vec<CoverPiece>, f64) {
        let mut rng = Generator::new(seed);
        let spots = spots(balls, &mut rng);
        let cover = cover_pieces(cover, mix, &spots, &mut rng);
        (spots, cover, rng.random())
    }

    /// The page the rules make from the seed's draws taken by hand in their fixed order: each ball two (across, then up
    /// or down), side A's balls then side B's; then the cover's 20 candidates row by row, five each (across, down,
    /// size, kind key, order key), those that keep 8 units from every ball's edge (30 from its middle), the first
    /// `keep` in order of their order keys.
    fn by_hand(seed: u64, balls: u8, keep: usize, mix: f64) -> (Vec<BallSpot>, Vec<CoverPiece>) {
        let mut rng = Generator::new(seed);
        let mut spots: Vec<BallSpot> = Vec::new();
        let up = if balls == 1 { 24.0 } else { 10.0 };
        for side in [Side::A, Side::B] {
            for (idx, &[x, y]) in (0..).zip(BASE[side.index()][usize::from(balls) - 1]) {
                let x = x + rng.uniform(-12.0, 12.0);
                let y = y + rng.uniform(-up, up);
                spots.push(BallSpot { side, idx, x, y });
            }
        }
        let mut candidates = Vec::new();
        for r in 0..5 {
            for c in 0..4 {
                let x = 294.0 + 44.0 * f64::from(c) + rng.uniform(-12.0, 12.0);
                let y = 60.0 + 68.0 * f64::from(r) + rng.uniform(-14.0, 14.0);
                let s = 0.45 + 0.25 * rng.random();
                let kind = if rng.random() < mix { NoteHead } else { BigNote };
                let order = rng.random();
                let clear = spots.iter().all(|b| {
                    let near_x = b.x.clamp(x - 27.0 * s, x + 42.0 * s);
                    let near_y = b.y.clamp(y - 62.0 * s, y + 51.0 * s);
                    dmath::hypot(near_x - b.x, near_y - b.y) >= 30.0
                });
                if clear {
                    candidates.push((order, piece(kind, x, y, s, 0.0)));
                }
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        candidates.truncate(keep);
        (spots, candidates.iter().map(|&(_, p)| p).collect())
    }

    /// The middle of every cell of the page, row by row.
    fn cell_middles() -> impl Iterator<Item = (f64, f64)> {
        (0..196).flat_map(|j| (0..360).map(move |i| (2.0 * f64::from(i) + 1.0, 2.0 * f64::from(j) + 1.0)))
    }

    /// A piece of cover for a hand-made page.
    fn piece(kind: PieceKind, x: f64, y: f64, s: f64, rot: f64) -> CoverPiece {
        CoverPiece { kind, x, y, s, rot }
    }

    /// A page is a function of its seed and settings, drawn in a fixed order (see `by_hand`; none of these moves comes
    /// within three radii of another ball, so none is drawn again): the same seed draws the same spots and cover, to the bit (its
    /// JSON reads back the same), and leaves the generator at the same place; another seed draws another page.
    #[test]
    fn same_seed_same_page() {
        for seed in [0, 1, 7, 1 << 40] {
            for balls in 1..=4 {
                let first = page(seed, balls, 0.5, 0.5);
                assert_eq!(page(seed, balls, 0.5, 0.5), first, "seed {seed}, {balls} a side");
                let (spots, cover, _) = &first;
                assert_eq!(
                    by_hand(seed, balls, 7, 0.5),
                    (spots.clone(), cover.clone()),
                    "seed {seed}, {balls} a side"
                );
                let json = serde_json::to_string(&(spots, cover)).expect("a page is JSON");
                let back: (Vec<BallSpot>, Vec<CoverPiece>) = serde_json::from_str(&json).expect("it reads back");
                assert_eq!((&back.0, &back.1), (spots, cover), "seed {seed}, {balls} a side");
            }
        }
        let (spots_1, cover_1, _) = page(1, 3, 0.5, 0.5);
        let (spots_2, cover_2, _) = page(2, 3, 0.5, 0.5);
        assert_ne!(spots_1, spots_2);
        assert_ne!(cover_1, cover_2);
    }

    /// The Cover slider only adds or takes away pieces: the pieces at cover 0.3 are the first ones at cover 0.8, each
    /// where it was, and the balls and the generator's next draw stay as they were.
    #[test]
    fn cover_slider_keeps_spots() {
        for seed in 0..100 {
            let (spots_few, few, next_few) = page(seed, 3, 0.3, 0.5);
            let (spots_many, many, next_many) = page(seed, 3, 0.8, 0.5);
            // round(2 + 10 * 0.3) = 5 and round(2 + 10 * 0.8) = 10, where so many have room
            assert_eq!(few.len(), 5, "seed {seed}");
            assert!((8..=10).contains(&many.len()), "seed {seed}: {}", many.len());
            assert_eq!(few[..], many[..5], "seed {seed}");
            assert_eq!(spots_few, spots_many, "seed {seed}");
            assert_eq!(next_few, next_many, "seed {seed}");
        }
    }

    /// The Mix slider only changes kinds: at every mix the same pieces stand in the same places at the same sizes; mix
    /// 0 is all big notes and 1 all note heads, and a note head stays one as the mix rises. The balls and the
    /// generator's next draw stay as they were.
    #[test]
    fn mix_changes_kinds_only() {
        let mixes = [0.0, 0.25, 0.5, 0.75, 1.0];
        let mut heads_at_half = 0;
        for seed in 0..100 {
            let pages = mixes.map(|mix| page(seed, 2, 0.6, mix));
            let (spots, plain, next) = &pages[0];
            for (mix, (spots_at, cover, next_at)) in mixes.iter().zip(&pages) {
                assert_eq!((spots_at, next_at), (spots, next), "seed {seed}, mix {mix}");
                assert_eq!(cover.len(), plain.len(), "seed {seed}, mix {mix}");
                for (piece, big) in cover.iter().zip(plain) {
                    assert_eq!(
                        CoverPiece {
                            kind: big.kind,
                            ..*piece
                        },
                        *big,
                        "seed {seed}, mix {mix}"
                    );
                }
            }
            assert!(pages[0].1.iter().all(|p| p.kind == BigNote), "seed {seed}");
            assert!(pages[4].1.iter().all(|p| p.kind == NoteHead), "seed {seed}");
            for pair in pages.windows(2) {
                for (lower, higher) in pair[0].1.iter().zip(&pair[1].1) {
                    assert!(lower.kind == BigNote || higher.kind == NoteHead, "seed {seed}");
                }
            }
            heads_at_half += pages[2].1.iter().filter(|p| p.kind == NoteHead).count();
        }
        // each piece's kind is drawn: at mix 0.5 about half of the 800 pieces (100 seeds of 8) are note heads
        assert!((320..=480).contains(&heads_at_half), "{heads_at_half}");
    }

    /// Cover 0 keeps 2 of the candidates that have room and cover 1 keeps 12 where so many have (values past the ends
    /// count as the ends), always after the same draws. Each piece stands on its own candidate: column c at 294 + 44c
    /// and row r at 60 + 68r, moved up to 12 across and 14 up or down, at a size from 0.45 to 0.7, printed unturned;
    /// and none comes within 8 units of a ball's edge.
    #[test]
    fn cover_count_range() {
        for balls in 1..=4 {
            let mut most = 0;
            for seed in 0..100 {
                let pages = [-0.5, 0.0, 0.5, 1.0, 1.5].map(|cover| page(seed, balls, cover, 0.5));
                let n = pages.each_ref().map(|p| p.1.len());
                assert_eq!((n[0], n[1], n[4]), (2, 2, n[3]), "seed {seed}, {balls} a side");
                assert!(
                    n[2] <= 7 && n[3] >= n[2] && n[3] <= 12,
                    "seed {seed}, {balls} a side: {n:?}"
                );
                assert!(pages.iter().all(|p| p.2 == pages[0].2), "seed {seed}, {balls} a side");
                most = most.max(n[3]);
                let (spots, pieces, _) = &pages[3];
                let mut taken = Vec::new();
                for p in pieces {
                    let (c, r) = (((p.x - 294.0) / 44.0).round(), ((p.y - 60.0) / 68.0).round());
                    assert!(
                        (0.0..=3.0).contains(&c) && (0.0..=4.0).contains(&r),
                        "seed {seed}: {p:?}"
                    );
                    assert!((p.x - (294.0 + 44.0 * c)).abs() <= 12.0, "seed {seed}: {p:?}");
                    assert!((p.y - (60.0 + 68.0 * r)).abs() <= 14.0, "seed {seed}: {p:?}");
                    assert!((0.45..=0.7).contains(&p.s) && p.rot == 0.0, "seed {seed}: {p:?}");
                    assert!(
                        !taken.contains(&(c, r)),
                        "seed {seed}: two pieces on candidate {c}, {r}"
                    );
                    taken.push((c, r));
                    for b in spots {
                        let edge = (0..360)
                            .map(|k| f64::from(k).to_radians())
                            .map(|a| (dmath::sin(a), dmath::cos(a)));
                        for (sin, cos) in edge {
                            let q = [b.x + (BALL_R + 7.5) * cos, b.y + (BALL_R + 7.5) * sin];
                            assert!(!p.contains(q[0], q[1]), "seed {seed}: {p:?} on {b:?}");
                        }
                    }
                }
            }
            assert_eq!(most, 12, "{balls} a side");
        }
    }

    /// 1 to 4 a side over 200 seeds: side A's balls (in order) then side B's, each within 12 across and 10 up or down
    /// (24 where it is alone) of its base spot, kept in its side's box in its own half, every two at least three radii
    /// apart; the lowest ball of side B always in the inner column; and the seed moves them over the whole of that
    /// range.
    #[test]
    fn balls_in_own_half_and_apart() {
        let (mut most_x, mut most_y) = (0.0_f64, 0.0_f64);
        for seed in 0..200 {
            for balls in 1..=4_u8 {
                let spots = spots(balls, &mut Generator::new(seed));
                let n = usize::from(balls);
                let up = if n == 1 { 24.0 } else { 10.0 };
                assert_eq!(spots.len(), 2 * n, "seed {seed}, {balls} a side");
                for (k, spot) in spots.iter().enumerate() {
                    let side = if k < n { Side::A } else { Side::B };
                    assert_eq!(
                        (spot.side, usize::from(spot.idx)),
                        (side, k % n),
                        "seed {seed}: {spot:?}"
                    );
                    let (x_from, x_to) = [(205.0, 305.0), (415.0, 515.0)][side.index()];
                    assert!((x_from..=x_to).contains(&spot.x), "seed {seed}: {spot:?}");
                    assert!((48.0..=344.0).contains(&spot.y), "seed {seed}: {spot:?}");
                    assert_eq!(spot.x < PAGE_W / 2.0, side == Side::A, "seed {seed}: {spot:?}");
                    let [x, y] = BASE[side.index()][n - 1][k % n];
                    let (dx, dy) = ((spot.x - x).abs(), (spot.y - y).abs());
                    assert!(dx <= 12.0 && dy <= up, "seed {seed}: {spot:?} from {x}, {y}");
                    (most_x, most_y) = (most_x.max(dx), most_y.max(dy / up));
                }
                let lowest = spots[n..].iter().max_by(|a, b| a.y.total_cmp(&b.y)).expect("side B");
                assert!(lowest.x < 460.0, "seed {seed}: {lowest:?}");
                for (k, a) in spots.iter().enumerate() {
                    for b in &spots[k + 1..] {
                        let d = ((a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y)).sqrt();
                        assert!(d >= 3.0 * BALL_R, "seed {seed}: {a:?} and {b:?} are {d} apart");
                    }
                }
            }
        }
        assert!(
            most_x > 11.5 && most_y > 0.98,
            "moved at most {most_x} across, {most_y} of the way up or down"
        );
        // the box holds: no real spot comes near its sides, but a ball on its corner is kept in, on an edge whenever
        // its move points out (three times in four)
        let on_edge = (0..200)
            .map(|seed| place([205.0, 48.0], NUDGE, KEEP[0], &[], &mut Generator::new(seed)))
            .inspect(|&[x, y]| assert!((205.0..=217.0).contains(&x) && (48.0..=58.0).contains(&y), "{x}, {y}"))
            .filter(|&[x, y]| x == 205.0 || y == 48.0)
            .count();
        assert!(on_edge > 100, "{on_edge} of 200 on the edge");
    }

    /// A ball whose move lands within three radii (66) of a ball already placed is drawn again, two draws a try, up to
    /// 8 times; then it takes its base spot.
    #[test]
    fn crowded_spot_falls_back_to_base() {
        let base = [250.0, 200.0];
        let ball_right_by = |dx: f64| {
            [BallSpot {
                side: Side::A,
                idx: 0,
                x: 250.0 + dx,
                y: 200.0,
            }]
        };
        let mut moved = 0;
        for seed in 0..20 {
            // a ball 36 to the right: every move (up to 12 across and 10 up or down) ends 24 to 49 from it, so all
            // nine tries fail and the ball stays on its base spot
            let mut rng = Generator::new(seed);
            let mut twin = rng.clone();
            assert_eq!(
                place(base, NUDGE, KEEP[0], &ball_right_by(36.0), &mut rng),
                base,
                "seed {seed}"
            );
            for _ in 0..2 * 9 {
                twin.random();
            }
            assert_eq!(rng.random(), twin.random(), "seed {seed}: nine tries of two draws");
            // a ball 62 to the right: about a third of the moves end 66 or more from it, and the ball takes one
            let [x, y] = place(base, NUDGE, KEEP[0], &ball_right_by(62.0), &mut Generator::new(seed));
            let d = ((x - 312.0) * (x - 312.0) + (y - 200.0) * (y - 200.0)).sqrt();
            assert!(
                d >= 66.0 || [x, y] == base,
                "seed {seed}: {x}, {y} is {d} from the ball"
            );
            moved += usize::from([x, y] != base);
        }
        assert!(moved >= 15, "{moved} of 20 found a spot");
    }

    /// The two kinds' shapes, at their anchors: a note head an ellipse with half-axes 27 s and 19 s, its long axis
    /// turned 20 degrees up to the right; a big note a head with half-axes 24 s and 17 s hanging 34 s below, a stem 6 s
    /// wide rising 96 s from the head's right edge and a flag leaning out from its top, 18 s across and 24 s down; a
    /// piece's `rot` turns all of it. The grid's cover is every cell whose middle a piece holds, on the page only.
    #[test]
    fn shapes_as_drawn() {
        let (cos_20, sin_20) = (0.9396926207859084, 0.3420201433256687);
        let head = piece(NoteHead, 300.0, 200.0, 0.5, 0.0);
        // along the long axis (up to the right) and across it, in and out; straight across, 26.5 s is out
        for (along, across, inside) in [
            (26.0, 0.0, true),
            (28.0, 0.0, false),
            (0.0, 18.0, true),
            (0.0, 20.0, false),
        ] {
            let (x, y) = (along * cos_20 + across * sin_20, -along * sin_20 + across * cos_20);
            assert_eq!(
                head.contains(300.0 + 0.5 * x, 200.0 + 0.5 * y),
                inside,
                "{along}, {across}"
            );
        }
        assert!(!head.contains(300.0 + 0.5 * 26.5, 200.0));

        let note = piece(BigNote, 300.0, 300.0, 1.0, 0.0);
        #[rustfmt::skip]
        let points = [
            // the head: its middle and just inside and outside its edges
            (0.0, 34.0, true), (23.0, 34.0, true), (25.0, 34.0, false), (-23.0, 34.0, true), (-25.0, 34.0, false),
            (0.0, 50.0, true), (0.0, 52.0, false), (0.0, 18.0, true), (0.0, 16.0, false),
            // the stem, 18 to 24 across from 34 down to 62 up
            (21.0, 0.0, true), (21.0, -61.0, true), (21.0, -63.0, false), (17.0, -30.0, false), (25.0, -30.0, false),
            // the flag: 12 below the stem's top it is 27 to 33 across; its far end 23 below is 35.25 to 41.25
            (30.0, -50.0, true), (26.0, -50.0, false), (39.0, -39.0, true), (39.0, -37.0, false), (43.0, -38.5, false),
        ];
        for (x, y, inside) in points {
            assert_eq!(note.contains(300.0 + x, 300.0 + y), inside, "big note at {x}, {y}");
        }
        // a quarter turn (clockwise on the page, where y is down) moves the head from below the anchor to its left
        let turned = piece(BigNote, 300.0, 300.0, 1.0, dmath::PI / 2.0);
        assert!(turned.contains(300.0 - 34.0, 300.0) && turned.contains(300.0 + 30.0, 300.0 + 21.0));
        assert!(!turned.contains(300.0, 300.0 + 34.0));

        // the grid holds each piece's cells and no others, also where a piece runs off the page
        let corner = piece(BigNote, 700.0, 40.0, 0.8, 0.0);
        let edge = piece(NoteHead, 0.0, 0.0, 0.8, 1.0);
        let pieces = [head, note, turned, corner, edge];
        for one in pieces {
            let grid = CoverGrid::from_pieces(&[one]);
            let mut cells = 0;
            for (x, y) in cell_middles() {
                assert_eq!(grid.solid(x, y), one.contains(x, y), "{one:?} at {x}, {y}");
                cells += usize::from(grid.solid(x, y));
            }
            assert!(cells > 50, "{one:?}: {cells} cells");
        }
        let grid = CoverGrid::from_pieces(&pieces);
        for (x, y) in cell_middles() {
            assert_eq!(grid.solid(x, y), pieces.iter().any(|p| p.contains(x, y)), "at {x}, {y}");
        }
        // a cell is cover all over: any point in it reads as its middle does
        assert!(grid.solid(300.0, 334.0) && grid.solid(300.9, 335.9));
    }

    /// A bite opens the cover cells whose middles lie within its radius and counts them, until cover is written there again.
    #[test]
    fn bite_clears_cells() {
        let head = piece(NoteHead, 360.0, 200.0, 1.0, 0.0);
        let corner = piece(NoteHead, 0.0, 0.0, 1.0, 0.0);
        let mut grid = CoverGrid::from_pieces(&[head, corner]);

        // a bite of 10 on a cell corner: the cell middles at odd offsets with dx² + dy² <= 100 are 80, all inside the
        // head (which holds a circle of 19)
        assert!(grid.solid(360.0, 200.0));
        assert_eq!(grid.bite(360.0, 200.0, 10.0), 80);
        // (361, 201) and (367, 207) are 1.4 and 9.9 from it, (369, 207) 11.4
        assert!(!grid.solid(360.0, 200.0) && !grid.solid(366.0, 206.0) && grid.solid(368.0, 206.0));
        // biting the hole again opens nothing
        assert_eq!(grid.bite(360.0, 200.0, 10.0), 0);
        // a bite of 4 on a cell middle: the 13 middles at even offsets with dx² + dy² <= 16
        assert_eq!(grid.bite(345.0, 205.0, 4.0), 13);
        assert!(!grid.solid(345.0, 205.0));
        // paper has nothing to bite, and the page ends at its edges
        assert_eq!(grid.bite(100.0, 350.0, 10.0), 0);
        assert_eq!(grid.bite(0.0, 0.0, 10.0), 20, "a quarter of 80 at the corner");
        for (x, y) in [(-1.0, 5.0), (5.0, -0.5), (720.0, 5.0), (5.0, 392.0), (f64::NAN, 5.0)] {
            assert!(!grid.solid(x, y), "{x}, {y}");
        }
        // writing the head again fills its holes
        grid.write(&head, None);
        assert!(grid.solid(360.0, 200.0) && grid.solid(345.0, 205.0) && !grid.solid(1.0, 1.0));
        assert_eq!(grid.bite(360.0, 200.0, 10.0), 80);
    }
}
