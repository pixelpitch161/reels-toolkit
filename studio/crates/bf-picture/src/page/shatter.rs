//! A popped ball's glass (the Bar Fight look plan, Task V10): Boxing's K.O. shatter seen from straight above, one at
//! every pop, and the K.O.'s light.
//!
//! - The flights are the kit's ([`Shatter`]), one a pop, made once a match ([`of_pops`]): the pieces burst from the
//!   ball's middle, tumble, bounce off the paper and the page's edges and come to rest, and there they stay, clear of
//!   the balls' spots, so that every popped ball's rest still reads ([`aside`]).
//! - The page draws the glass itself; a frame's [`Shot`](crate::boxlook::Shot) files no shatter. The kit's shards are
//!   flat shapes made for a ring seen from the side: from straight above, on a lit page, they read as cut paper. And
//!   the kit draws them last, over the balls and over the line-up card that comes back at the end, so the video would
//!   not loop.
//! - A piece of glass is a piece of its ball ([`pieces`]): at the pop the ball stands where it stood, cracked, and each
//!   piece then eases into the flight that leaves its way ([`broken`]). Seen from above, its height is in its shadow,
//!   close and crisp under a piece on the paper, further off and softer under one in the air ([`cast`]): under the
//!   cracked ball it lies where the ball's own did, close, and goes out only as the pieces leave. Its tumble is in how
//!   narrow it is and in the light it catches.
//! - It is glass in its side's colour ([`paint`]): the page seen through it stained, a pale side's clear, a grey or a
//!   near-black side's smoked: clear in its middle too, its dark kept to its rim ([`Stain`]); the ball's coloured rim
//!   along the edges that were the ball's own; white where an edge faces the lamp, the side's dark colour where one
//!   faces away; a streak and a glint of the lamp on it.
//! - The pieces up to a ball's middle over the paper are drawn with the page, under the balls and under the line-up
//!   card's sheet, and so is every shadow ([`lying`]); those higher over the balls ([`flying`]), under the shots'
//!   light; and a ball that has cracked but not come apart yet, which the hit stop holds, over the light of the shot
//!   that broke it ([`cracked`]), so it shows whole. The card covers them all as it covers the shots.
//! - The K.O. is the same shatter with a light of its own ([`ko_light`]).

use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_barfight::{Match, Side};
use bf_core::dmath;

use super::Draw;
use super::balls::{self, Lives, PageBall, drawn_r};
use super::lit::{Emitter, HB, World, dot3, hash2, ipow, luma, norm3};
use super::looks::WHITE_HOT;
use crate::boxlook::{Floor, Shatter};
use crate::camera::V3;
use crate::config::{lerp, ss};
use crate::img::Img;
use crate::raster::Glow;

/// How many pieces a ball breaks into: the kit's shatter's shards.
const PIECES: usize = 24;
/// The turn round the ball from one of the points its pieces lie round to the next, so they lie evenly: the golden
/// angle (radians).
const GOLDEN: f64 = 2.399_963_229_728_653;
/// How many straight edges make up a broken ball's round one.
const ROUND: u32 = 20;
/// How long a piece takes from where it was in the ball to its flight (seconds): about until it lands.
const LEAVE: f64 = 0.7;
/// The nearest to a ball's middle a piece comes to rest, and out to how far others make room for those (page units;
/// [`aside`]).
const ASIDE: (f64, f64) = (26.0, 52.0);
/// How many times as big as in the ball a piece is once it has left it, so it reads at the wide view's zoom.
const GROWN: f64 = 1.3;
/// When the kit's shards have long come to rest (seconds after the pop; its flights last 7).
const RESTED: f64 = 7.0;
/// The narrowest a tumbling piece gets, edge on: a share of its width.
const EDGE_ON: f64 = 0.16;
/// How far a piece leans from its own flat at the most (its normal's part across the page), so that pieces lying side
/// by side catch the light differently.
const LEAN: f64 = 0.24;

/// How much of the light its colour lacks the glass takes: `STAIN (1 - col)^2` of it ([`Stain`]).
const STAIN: f64 = 0.65;
/// How much of its smoke, what it takes of every channel alike, the glass takes in a piece's middle, and how much at its
/// edge; and how wide the edge is that it gathers in (pixels, as [`RIM`]'s). The page shows through the middle of a grey
/// and of a near-black side's glass, and its dark lies round it: smoked glass, where the same smoke all over would be a
/// chip of stone.
const SMOKE: (f64, f64, f64) = (0.15, 1.3, 1.5);
/// How much of the glass is its own colour rather than what lies under it; how much less of it the greyer the colour
/// is, so that a pale side's glass stays clear; and how far toward white that own colour goes. Smoked glass has none.
const MILK: (f64, f64, f64) = (0.3, 0.8, 0.25);
/// How much of the side's colour gathers in the half of a piece away from the lamp, as light does in glass.
const GATHER: f64 = 0.22;
/// The ball's rim on a piece's edge that was the ball's own: how wide (pixels at zoom 1 and under, growing with it
/// from there) and how strong.
const RIM: (f64, f64) = (2.0, 0.7);
/// A piece's bevelled edge: how wide (pixels, as [`RIM`]'s), how bright the lamp's white on it where it faces the lamp,
/// and how much of the side's dark colour it is where it does not.
const BEVEL: (f64, f64, f64) = (0.8, 0.9, 0.8);
/// The lamp's sheen on a piece's face: its power and strength.
const SHEEN: (u32, f64) = (40, 0.3);
/// The streak of light across a piece: where across it (a share of its half depth, toward the lamp), how wide each way,
/// how strong, and how much of that a piece with no sheen keeps. None on a piece less than [`STREAKED`] pixels deep
/// each way.
const STREAK: (f64, f64, f64, f64) = (0.15, 0.3, 0.5, 0.3);
const STREAKED: f64 = 3.0;
/// The glint at a piece's corner nearest the lamp: how strong, how much of that a piece with no sheen keeps, how far in
/// from the corner and how far round that it reaches (pixels, and pixels squared).
const GLINT: (f64, f64, f64, f64) = (1.1, 0.5, 0.9, 1.6);
/// The most light a piece shows, as many times the lamp's own: by a K.O.'s light it flares, but not without end.
const FLARE: f64 = 1.2;

/// How the K.O.'s light breaks out ([`ko_light`]): how much of its light on the page is there at the pop, which the hit
/// stop holds, and how long after the pop all of it is out (picture time, seconds), as the glass flies. All of it at
/// once would brighten the screen too much from one frame to the next. The glow over the ball is none at the pop: it
/// would hide the cracked ball for as long as the picture is held.
const BREAK_OUT: (f64, f64) = (0.25, 0.125);

/// What a piece of glass casts on the page under it ([`cast`]): its outline, moved away from the lamp.
struct Cast {
    /// How big, times the piece.
    size: f64,
    /// How far away from the lamp it lies, once the piece has left its ball, under one on the paper (pixels), and how
    /// much further a page unit of the piece's height.
    push: (f64, f64),
    /// How soft its edge is under a piece on the paper (pixels), and how much softer a pixel of the piece's height.
    soft: (f64, f64),
    /// How strong it is under a piece on the paper, and the height at which it is half that (page units).
    strength: (f64, f64),
}
/// The shadow, and in it the light the glass gathers.
const SHADOW: Cast = Cast {
    size: 1.0,
    push: (2.0, 0.35),
    soft: (1.0, 0.03),
    strength: (0.85, 30.0),
};
const GATHERED: Cast = Cast {
    size: 0.7,
    push: (2.0, 0.35),
    soft: (1.2, 0.04),
    strength: (0.6, 12.0),
};
/// How much of the light a shadow takes the stained glass lets through after all.
const CLEAR: f64 = 0.45;

/// Each popped ball's shatter in the match `m`, whose balls pop as `lives` says, on the page `floor`: the ball, when it
/// popped and its glass's flight, from its middle over the paper, seeded from the match's seed and the ball, its
/// shards kept on the page by the page's edges.
pub(crate) fn of_pops(m: &Match, lives: &Lives, floor: &Floor) -> Vec<(usize, f64, Shatter)> {
    (m.balls.iter().enumerate())
        .filter_map(|(ball, b)| {
            let t = lives.popped(ball)?;
            let edges = Some((0.0, 0.0, PAGE_W, PAGE_H));
            let flight = Shatter::new(seed_of(m, ball), (b.x, b.y, HB), floor, &|_, _| 0.0, edges);
            Some((ball, t, flight))
        })
        .collect()
}

/// The seed the ball `ball` of the match `m` breaks by.
fn seed_of(m: &Match, ball: usize) -> u64 {
    m.seed ^ (ball as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// The shatters on the page in the frame `d`, each from the instant of its pop on: the ball, how long ago it popped
/// and its glass's flight.
pub(crate) fn shatters<'a>(d: &Draw<'a>) -> impl Iterator<Item = (usize, f64, &'a Shatter)> {
    let p = d.p;
    (d.pic.scene.shatters.iter())
        .filter(move |(_, t, _)| p >= *t)
        .map(move |(ball, t, flight)| (*ball, p - t, flight))
}

/// A piece of a broken ball, in the ball's drawn radii.
struct Piece {
    /// Its middle, from the ball's.
    mid: [f64; 2],
    /// Its corners in order, from its middle: a convex shape.
    shape: Vec<[f64; 2]>,
    /// Whether its edge from each corner to the next is the ball's own round edge.
    rim: Vec<bool>,
}

/// The [`PIECES`] pieces a ball breaks into, its own way by `seed`, in order round the ball: together the whole ball,
/// small round the point it was struck at and bigger toward its edge. Each is the part of the ball that lies nearer one
/// of as many points than any other.
fn pieces(seed: u64) -> Vec<Piece> {
    let h = |i: usize, j: i64| hash2(i as i64, j, seed);
    let from = h(0, 0) * dmath::TAU;
    let struck = [0.38 * dmath::cos(from), 0.38 * dmath::sin(from)];
    let points: Vec<[f64; 2]> = (0..PIECES)
        .map(|i| {
            let u = (i as f64 + 0.5) / PIECES as f64;
            let (r, a) = (0.45 * (u + u.sqrt()), from + i as f64 * GOLDEN + 0.7 * (h(i, 1) - 0.5));
            [
                struck[0] * (1.0 - u) + r * dmath::cos(a),
                struck[1] * (1.0 - u) + r * dmath::sin(a),
            ]
        })
        .collect();
    let ball: Vec<Corner> = (0..ROUND)
        .map(|k| f64::from(k) * dmath::TAU / f64::from(ROUND))
        .map(|a| ([dmath::cos(a), dmath::sin(a)], true))
        .collect();
    let mut out: Vec<Piece> = (points.iter().enumerate())
        .map(|(i, &p)| {
            let cell = (points.iter().enumerate())
                .filter(|&(j, _)| j != i)
                .fold(ball.clone(), |cell, (_, &q)| nearer(&cell, p, q));
            let n = cell.len().max(1) as f64;
            let mid = (cell.iter()).fold([0.0; 2], |s, (v, _)| [s[0] + v[0] / n, s[1] + v[1] / n]);
            Piece {
                mid,
                shape: cell.iter().map(|(v, _)| [v[0] - mid[0], v[1] - mid[1]]).collect(),
                rim: cell.iter().map(|&(_, round)| round).collect(),
            }
        })
        .collect();
    out.sort_by(|a, b| dmath::atan2(a.mid[1], a.mid[0]).total_cmp(&dmath::atan2(b.mid[1], b.mid[0])));
    out
}

/// A corner of a piece, and whether the edge from it to the next corner is the ball's own round edge.
type Corner = ([f64; 2], bool);

/// The part of the convex `shape` that lies nearer the point `p` than the point `q`: cut along the line halfway between
/// them, an edge of its own.
fn nearer(shape: &[Corner], p: [f64; 2], q: [f64; 2]) -> Vec<Corner> {
    // how far on `p`'s side of the line halfway between them a point lies (0 on it, `p`'s side above)
    let side = |v: [f64; 2]| (p[0] - q[0]) * (2.0 * v[0] - p[0] - q[0]) + (p[1] - q[1]) * (2.0 * v[1] - p[1] - q[1]);
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (&(a, round), &(b, _)) in shape.iter().zip(shape.iter().cycle().skip(1)) {
        let (sa, sb) = (side(a), side(b));
        let (on, next_on) = (sa >= 0.0, sb >= 0.0);
        if on {
            out.push((a, round));
        }
        if on != next_on {
            let u = sa / (sa - sb);
            // where the edge comes in it goes on to its end; where it goes out the cut goes on from there
            out.push(([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u], round && next_on));
        }
    }
    out
}

/// A piece of glass as a frame shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Glass {
    /// Its corners on the screen, in order: a convex shape.
    shape: Vec<(f64, f64)>,
    /// Whether its edge from each corner to the next is the ball's own round edge.
    rim: Vec<bool>,
    /// Its middle: a page point, and how high over the paper it is (page units).
    at: [f64; 3],
    /// Which way it faces: a unit vector, up.
    n: [f64; 3],
    /// Whose ball it is a piece of, the page point that ball stood on, and the radius it was drawn at (page units).
    side: Side,
    stood: ((f64, f64), f64),
    /// How much of it is still in that ball: 1 at the pop, 0 once it has left ([`LEAVE`]).
    home: f64,
}

/// The glass in the frame `d`, on the page and over it, the lowest piece first: every popped ball's, from the instant
/// of its pop on.
pub(crate) fn glass(d: &Draw) -> Vec<Glass> {
    let mut out: Vec<Glass> = shatters(d)
        .flat_map(|(ball, since, flight)| broken(d, ball, since, flight))
        .collect();
    out.sort_by(|a, b| a.at[2].total_cmp(&b.at[2]));
    out
}

/// How far aside a piece comes to rest in the match `m` whose flight ends at the page point (`x`, `y`): clear of every
/// ball's spot, where a popped ball's rest shows, and the more so the nearer it is to one.
fn aside(m: &Match, (x, y): (f64, f64)) -> (f64, f64) {
    m.balls.iter().fold((0.0, 0.0), |by, b| {
        let (dx, dy) = (x - b.x, y - b.y);
        let far = (dx * dx + dy * dy).sqrt().max(1e-6);
        let k = ASIDE.0 * (1.0 / far - 1.0 / ASIDE.1).max(0.0);
        (by.0 + k * dx, by.1 + k * dy)
    })
}

/// The pieces of the ball `ball`, `since` seconds after its pop, on the kit's flights `flight`: at the pop they make up
/// the ball where it stood, as big as it was drawn ([`balls::glass_r`]: smaller while it was weakened). Each goes with
/// the shard that leaves the way it lies from the ball's middle, its own place in the ball easing out over [`LEAVE`],
/// while it grows to [`GROWN`] and moves [`aside`] of the balls' spots. It spins across the page as its shard does, and
/// tumbles over as its shard spins down: one, two or three half turns in all, so it comes to rest flat.
fn broken(d: &Draw, ball: usize, since: f64, flight: &Shatter) -> Vec<Glass> {
    let (b, z, seed) = (&d.m().balls[ball], d.z(), seed_of(d.m(), ball));
    let stood = PageBall {
        ball,
        side: b.side,
        at: (b.x, b.y),
        r: drawn_r(z),
        lift: 0.0,
    };
    let r = balls::glass_r(&Draw { p: d.p - since, ..*d }, &stood);
    let [first, soon, now, rested] = [0.0, 0.1, since, RESTED].map(|t| flight.parts_at(t));
    let leaves = |j: usize| dmath::atan2(soon[j].at.1 - first[j].at.1, soon[j].at.0 - first[j].at.0);
    let mut shards: Vec<usize> = (0..first.len()).collect();
    shards.sort_by(|&i, &j| leaves(i).total_cmp(&leaves(j)));
    // how much of a piece is still in the ball
    let home = 1.0 - (since / LEAVE).min(1.0);
    let r_now = r * (1.0 + (GROWN - 1.0) * (1.0 - home));
    (pieces(seed).into_iter().zip(shards))
        .map(|(piece, j)| {
            let h = |k: i64| hash2(j as i64, 10 + k, seed);
            let (from, shard, to) = (first[j].at, now[j].at, rested[j].at);
            let by = aside(d.m(), (to.0, to.1));
            let at = [
                shard.0 + home * (b.x + piece.mid[0] * r / z - from.0) + (1.0 - home) * by.0,
                shard.1 + home * (b.y + piece.mid[1] * r / z - from.1) + (1.0 - home) * by.1,
                shard.2 + home * (HB - from.2),
            ];
            let (spun, spin) = (now[j].rot - first[j].rot, rested[j].rot - first[j].rot);
            let done = if spin.abs() > 1e-9 { spun / spin } else { 1.0 };
            let tumble = (1.0 + (3.0 * h(0)).floor()) * dmath::PI * done;
            // it tumbles along (ex, ey): that way it narrows, and turns its other face up past edge on
            let way = h(1) * dmath::TAU;
            let (ex, ey) = (dmath::cos(way), dmath::sin(way));
            let (sin, cos) = (dmath::sin(tumble), dmath::cos(tumble));
            let up = if cos < 0.0 { -1.0 } else { 1.0 };
            let narrow = up * cos.abs().max(EDGE_ON);
            let (ts, tc) = (dmath::sin(spun), dmath::cos(spun));
            let (sx, sy) = d.at(at[0], at[1]);
            let shape = (piece.shape.iter())
                .map(|&[u, v]| {
                    let (x, y) = (u * tc - v * ts, u * ts + v * tc);
                    let along = (x * ex + y * ey) * (narrow - 1.0);
                    (sx + (x + ex * along) * r_now, sy + (y + ey * along) * r_now)
                })
                .collect();
            let (lean, a) = (LEAN * h(3).sqrt(), h(2) * dmath::TAU);
            let n = norm3([
                lean * dmath::cos(a) - up * sin * ex,
                lean * dmath::sin(a) - up * sin * ey,
                cos.abs(),
            ]);
            Glass {
                shape,
                rim: piece.rim,
                at,
                n,
                side: b.side,
                stood: (stood.at, r / z),
                home,
            }
        })
        .collect()
}

/// Draws the glass on the page into `arr`, after the page and before the balls and the line-up card's sheet: every
/// piece's shadow ([`cast`]), then the pieces up to a ball's middle over the paper ([`flying`] and [`cracked`] draw the
/// rest).
pub(crate) fn lying(arr: &mut Img<f32>, w: &World) {
    for g in &w.glass {
        cast(arr, w, g);
    }
    for g in w.glass.iter().filter(|g| g.at[2] <= HB && g.home < 1.0) {
        paint(arr, w, g);
    }
}

/// Draws the glass flying higher than a ball's middle into `arr`, over the balls.
pub(crate) fn flying(arr: &mut Img<f32>, w: &World) {
    for g in w.glass.iter().filter(|g| g.at[2] > HB && g.home < 1.0) {
        paint(arr, w, g);
    }
}

/// Draws each ball at the instant of its pop into `arr`, which the hit stop holds for a sixteenth: cracked, all its
/// pieces still in place, over the light of the shot that broke it and of the hit, which else would hide it.
pub(crate) fn cracked(arr: &mut Img<f32>, w: &World) {
    for g in w.glass.iter().filter(|g| g.home >= 1.0) {
        paint(arr, w, g);
    }
}

/// The K.O.'s light at the picture's time, at its own strength ([`World::new`] makes it as strong as the mood's `glow_k`),
/// over the ball it popped (the last, where a turn popped several at once): for 0.8 s a light at the ball's height, 80
/// page units of reach, that lights the page round it, and a white glow, `46 z / 1.4` pixels round, that goes out by
/// 0.7 s. Both break out as the cracked ball flies apart ([`BREAK_OUT`]) and stay on their spot, so the K.O. is no flash
/// of the screen. What else glows over the ball, of the glows filed before (`glows`: the hit's flash, a crash's, the
/// shot's own), breaks out with them, so nothing glows over the cracked ball while the picture is held on it.
pub(crate) fn ko_light(d: &Draw, emitters: &mut Vec<Emitter>, glows: &mut Vec<Glow>) {
    let m = d.m();
    let mut hits = m.turns.iter().flat_map(|turn| &turn.hits);
    let Some(hit) = hits.rfind(|h| h.popped && Some(h.t) == m.t_ko) else {
        return;
    };
    let (ball, age) = (&m.balls[hit.ball], d.p - hit.t);
    let out = (age / BREAK_OUT.1).clamp(0.0, 1.0);
    let ((x, y), r) = (d.at(ball.x, ball.y), drawn_r(d.z()));
    if age >= 0.0 {
        for g in glows.iter_mut().filter(|g| dmath::hypot(g.x - x, g.y - y) < g.r + r) {
            g.inten *= out;
        }
    }
    if age > 0.0 && age < 0.7 {
        glows.push(Glow {
            x,
            y,
            r: 46.0 * d.z() / 1.4,
            col: [255.0, 240.0, 220.0],
            inten: 0.9 * (1.0 - ss(0.0, 0.7, age)) * out,
        });
    }
    if (0.0..0.8).contains(&age) {
        emitters.push(Emitter {
            at: [ball.x, ball.y, HB],
            rgb: [0.7, 0.66, 0.6].map(|c| c * (1.0 - age / 0.8) * lerp(BREAK_OUT.0, 1.0, out)),
            r: 80.0,
        });
    }
}

/// What a side's glass does to the light that comes through it: nearly all of what its colour holds goes through, and
/// the less the further the colour is from it ([`STAIN`]), so gold glass is yellow, a white side's clear and a grey or a
/// near-black side's smoky.
struct Stain {
    /// What its hue lets through, a share a channel: all of the channel the colour holds the most of.
    hue: V3,
    /// Its smoke: what it takes besides, of every channel alike.
    smoke: f64,
    /// How much of all it takes is smoke: near 0 for a colour and for white, near 1 for a grey and for black.
    grey: f64,
}

impl Stain {
    /// The glass in the colour `col` (0 to 255).
    fn of(col: V3) -> Stain {
        let takes = col.map(|c| STAIN * (1.0 - c / 255.0) * (1.0 - c / 255.0));
        let (smoke, most) = (
            takes[0].min(takes[1]).min(takes[2]),
            takes[0].max(takes[1]).max(takes[2]),
        );
        Stain {
            hue: takes.map(|t| 1.0 + smoke - t),
            smoke,
            grey: smoke / most.max(1e-9),
        }
    }

    /// How much of the light goes through it, a share a channel, in a piece's middle (`rim` 0), at its edge (1) and in
    /// between ([`SMOKE`]).
    fn through(&self, rim: f64) -> V3 {
        let smoke = self.smoke * lerp(SMOKE.0, SMOKE.1, rim);
        self.hue.map(|h| h - smoke)
    }
}

/// The way across the page from the page point `at` toward the lamp: a unit vector.
pub(crate) fn lamp_way(w: &World, at: (f64, f64)) -> (f64, f64) {
    let [x, y, _] = norm3([w.key[0] - at.0, w.key[1] - at.1, 0.0]);
    (x, y)
}

/// What the piece `g` casts on the page in `arr` ([`Cast`]): its [`SHADOW`], away from the lamp, which it stains
/// ([`Stain`]), and in that a spot of the light the glass gathers ([`GATHERED`]). Both lie further off, softer and
/// weaker the higher the piece is; but while it is in its ball they lie as far off as the ball's own shadow did
/// ([`World::ball_throw`], at the most 0.3 of the ball's radius), and from there they go out as it leaves.
fn cast(arr: &mut Img<f32>, w: &World, g: &Glass) {
    let (z, h) = (w.d.z(), g.at[2]);
    let (lx, ly) = lamp_way(w, (g.at[0], g.at[1]));
    let (cx, cy) = w.d.at(g.at[0], g.at[1]);
    let close = w.ball_throw(g.stood.0, g.stood.1, 0.0);
    let through = Stain::of(w.d.color(g.side)).through(0.0);
    // how much light the page gets for each of the two at its full strength, a channel
    let (dark, lit) = (through.map(|t| CLEAR * t - 1.0), through);
    for (c, change) in [(SHADOW, dark), (GATHERED, lit)] {
        let push = (c.push.0 + c.push.1 * h) * z.max(0.75);
        let (px, py) = (
            lerp(-lx * push, close.0 * z, g.home),
            lerp(-ly * push, close.1 * z, g.home),
        );
        let soft = c.soft.0 + c.soft.1 * h * z;
        let strength = c.strength.0 / (1.0 + h / c.strength.1);
        let shape: Vec<(f64, f64)> = (g.shape.iter())
            .map(|p| (cx + (p.0 - cx) * c.size + px, cy + (p.1 - cy) * c.size + py))
            .collect();
        near(arr, &shape, soft, |px, at| {
            let k = strength * ((soft - at.off) / (2.0 * soft)).clamp(0.0, 1.0);
            for (o, by) in px.iter_mut().zip(change) {
                *o *= (1.0 + k * by) as f32;
            }
        });
    }
}

/// Draws the piece of glass `g` over what `arr` holds, as lit as the page is where it lies ([`World::light`], in the
/// balls' shade; the K.O.'s light and the shots' flare on it, [`FLARE`] at the most). A channel at a time, what lies
/// under it `under`, the side's colour `col`, `s` how far across the piece toward the lamp a pixel lies (-1 to 1),
/// `edge` how far into its bevelled edge (0 to 1) and `f` how much that edge faces the lamp (-1 to 1):
///
/// ```text
/// under Stain(col)                        the page through the glass, clearer in the middle than at the edge
///   -> col made paler                     MILK of it, less for a pale side, none for a grey one
///   +  col GATHER max(-s, 0)              the light that gathers in it, away from the lamp; none for a grey side
///   -> col                                on the ball's own round edge, its rim
///   -> the side's dark colour             edge (1 - f)
///   -> white                              the sheen of its face and the streak across it
///   -> white                              edge max(f, 0), the lit edge
///   +  white                              the glint at its corner nearest the lamp
/// ```
fn paint(arr: &mut Img<f32>, w: &World, g: &Glass) {
    let d = w.d;
    let (shadow, ao) = w.ball_shade(g.at[0], g.at[1], g.at[2]);
    let (light, heads, key, _) = w.light(g.at, [0.0, 0.0, 1.0], shadow, ao);
    let full: V3 = std::array::from_fn(|c| w.mood.amb[c] + w.mood.key[c]);
    let lit = ((luma(light) + luma(heads)) / luma(full)).min(FLARE);
    let half = norm3([key[0], key[1], key[2] + 1.0]);
    let sheen = ipow(dot3(g.n, half).max(0.0), SHEEN.0);

    let side = d.color(g.side);
    let stain = Stain::of(side);
    let (top, low) = (side[0].max(side[1]).max(side[2]), side[0].min(side[1]).min(side[2]));
    let milk = MILK.0 * (1.0 - MILK.1 * low / top.max(1.0)) * (1.0 - stain.grey);
    let gather = GATHER * (1.0 - stain.grey);
    let own = side.map(|c| (c + (255.0 - c) * MILK.2) * lit);
    let deep = d.pic.art.darks[g.side.index()].map(|c| BEVEL.2 * f64::from(c) * lit);
    let col = side.map(|c| c * lit);
    let white = WHITE_HOT.map(|c| c * lit);

    // across the piece toward the lamp: how deep it is each way from its middle, and its corner nearest the lamp
    let (lx, ly) = lamp_way(w, (g.at[0], g.at[1]));
    let (cx, cy) = d.at(g.at[0], g.at[1]);
    let toward = |p: (f64, f64)| (p.0 - cx) * lx + (p.1 - cy) * ly;
    let deep_px = g.shape.iter().map(|&p| toward(p).abs()).fold(1.0, f64::max);
    let nearest = (g.shape.iter().copied())
        .max_by(|&a, &b| toward(a).total_cmp(&toward(b)))
        .map_or((cx, cy), |p| (p.0 - lx * GLINT.2, p.1 - ly * GLINT.2));
    let streak = if deep_px > STREAKED {
        STREAK.2 * (STREAK.3 + (1.0 - STREAK.3) * sheen)
    } else {
        0.0
    };
    let spark = GLINT.0 * (GLINT.1 + (1.0 - GLINT.1) * sheen);
    let wide = d.z().max(1.0);
    near(arr, &g.shape, 0.5, |px, at| {
        let cover = (0.5 - at.off).clamp(0.0, 1.0);
        let edge = (1.0 + (at.off + 0.5) / (BEVEL.0 * wide)).clamp(0.0, 1.0);
        let through = stain.through((1.0 + (at.off + 0.5) / (SMOKE.2 * wide)).clamp(0.0, 1.0));
        let rim = if g.rim[at.edge] {
            RIM.1 * (at.off + RIM.0 * wide + 0.5).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let faces = at.n.0 * lx + at.n.1 * ly;
        let s = toward(at.px) / deep_px;
        let gathered = gather * (-s).max(0.0) * (1.0 - edge);
        let dark = (edge * (1.0 - faces)).min(1.0);
        let shine = SHEEN.1 * sheen + streak * (1.0 - ((s - STREAK.0) / STREAK.1).abs()).max(0.0);
        let bright = BEVEL.1 * edge * faces.max(0.0);
        let (gx, gy) = (at.px.0 - nearest.0, at.px.1 - nearest.1);
        let close = (1.0 - (gx * gx + gy * gy) / GLINT.3).max(0.0);
        let glint = spark * close * close;
        for (c, o) in px.iter_mut().enumerate() {
            let under = f64::from(*o);
            let mut v = under * through[c];
            v += (own[c] - v) * milk;
            v += col[c] * gathered;
            v += (col[c] - v) * rim;
            v += (deep[c] - v) * dark;
            v += (white[c] - v) * shine.min(1.0);
            v += (white[c] - v) * bright;
            v += white[c] * glint;
            *o = (under + (v - under) * cover) as f32;
        }
    });
}

/// Where a pixel lies by a convex shape ([`near`]).
struct Near {
    /// The pixel's middle (screen pixels).
    px: (f64, f64),
    /// How far out of the shape it lies (pixels), less than 0 inside it.
    off: f64,
    /// The shape's edge it lies nearest, the one from that corner to the next, and that edge's way out: a unit vector.
    edge: usize,
    n: (f64, f64),
}

/// Calls `f` with each pixel of `arr` whose middle lies in the convex `shape` (screen pixels, its corners in order
/// either way round) or less than `reach` out of it, and where it lies.
fn near(arr: &mut Img<f32>, shape: &[(f64, f64)], reach: f64, mut f: impl FnMut(&mut [f32], Near)) {
    let next = || shape.iter().cycle().skip(1);
    let area: f64 = shape.iter().zip(next()).map(|(a, b)| a.0 * b.1 - a.1 * b.0).sum();
    let round = if area < 0.0 { -1.0 } else { 1.0 };
    // each edge's corner, its number and its way out; a corner given twice has none
    let edges: Vec<_> = (shape.iter().zip(next()).enumerate())
        .filter_map(|(k, (&a, b))| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = (dx * dx + dy * dy).sqrt();
            (long > 1e-6).then(|| (a, k, (round * dy / long, -round * dx / long)))
        })
        .collect();
    if edges.is_empty() {
        return;
    }
    let ends = |v: fn(&(f64, f64)) -> f64| {
        let v = || shape.iter().map(v);
        (
            v().fold(f64::INFINITY, f64::min) - reach,
            v().fold(f64::NEG_INFINITY, f64::max) + reach,
        )
    };
    let ((x0, x1), (y0, y1)) = (ends(|p| p.0), ends(|p| p.1));
    let (x0, x1) = (x0.floor().max(0.0), x1.ceil().min(arr.w as f64 - 1.0));
    let (y0, y1) = (y0.floor().max(0.0), y1.ceil().min(arr.h as f64 - 1.0));
    if !(x0 <= x1 && y0 <= y1) {
        return;
    }
    for y in y0 as usize..=y1 as usize {
        for x in x0 as usize..=x1 as usize {
            let px = (x as f64 + 0.5, y as f64 + 0.5);
            let mut at = Near {
                px,
                off: f64::NEG_INFINITY,
                edge: 0,
                n: (0.0, 0.0),
            };
            for &(a, edge, n) in &edges {
                let off = (px.0 - a.0) * n.0 + (px.1 - a.1) * n.1;
                if off > at.off {
                    at = Near { px, off, edge, n };
                }
            }
            if at.off < reach {
                f(arr.px_mut(x, y), at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bf_barfight::Status;
    use bf_barfight::page::BALL_R;
    use bf_barfight::world::StatusKind;

    use super::super::balls;
    use super::*;
    use crate::config::{H, W};
    use crate::page::tests::{MATCHES, art, picture_of};

    /// A piece's edges: each corner's and the next's.
    fn edges(shape: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        shape.iter().copied().zip(shape.iter().copied().cycle().skip(1))
    }

    /// A ball breaks into 24 pieces that make it up again: each has a size of its own, together they are as big as the
    /// ball, and the edges marked as the ball's own are its whole round edge.
    #[test]
    fn the_pieces_make_up_the_ball() {
        let side = dmath::PI / f64::from(ROUND);
        let (ball, round) = (
            f64::from(ROUND) * dmath::sin(side) * dmath::cos(side),
            f64::from(ROUND) * 2.0 * dmath::sin(side),
        );
        for seed in 0..60 {
            let pieces = pieces(seed);
            assert_eq!(pieces.len(), PIECES, "seed {seed}");
            let sizes: Vec<f64> = (pieces.iter())
                .map(|p| edges(&p.shape).map(|(a, b)| (a[0] * b[1] - a[1] * b[0]) / 2.0).sum())
                .collect();
            assert!(sizes.iter().all(|&a| a > 5e-4), "seed {seed}: {sizes:.4?}");
            let whole: f64 = sizes.iter().sum();
            assert!((whole - ball).abs() < 1e-9, "seed {seed}: {whole} of {ball}");
            let own: f64 = (pieces.iter())
                .flat_map(|p| edges(&p.shape).zip(&p.rim))
                .filter(|(_, rim)| **rim)
                .map(|((a, b), _)| dmath::hypot(b[0] - a[0], b[1] - a[1]))
                .sum();
            assert!((own - round).abs() < 1e-9, "seed {seed}: {own} of {round}");
        }
    }

    /// The sample's first match of one ball a side that `loser` loses, its popped ball and when it popped (the K.O.): the
    /// only glass on its page is that ball's.
    fn popped(loser: Side) -> (&'static Match, usize, f64) {
        (MATCHES.iter().filter(|m| m.balls.len() == 2))
            .find_map(|m| {
                let hit = m.turns.iter().flat_map(|turn| &turn.hits).find(|h| h.popped)?;
                (m.balls[hit.ball].side == loser).then_some((m, hit.ball, hit.t))
            })
            .expect("a match one ball a side with a K.O.")
    }

    /// The middle of the convex `shape`, each part of it as heavy as it is big.
    fn centre(shape: &[(f64, f64)]) -> (f64, f64) {
        let (mut all, mut mid) = (0.0, (0.0, 0.0));
        for (a, b) in shape.iter().zip(shape.iter().cycle().skip(1)) {
            let by = a.0 * b.1 - a.1 * b.0;
            all += by;
            mid = (mid.0 + by * (a.0 + b.0) / 3.0, mid.1 + by * (a.1 + b.1) / 3.0);
        }
        (mid.0 / all, mid.1 / all)
    }

    /// A broken ball's shadow starts where the standing ball's was and grows only as its pieces leave. On flat paper, at
    /// the follow cam's zooms, the middle of the dark all its pieces cast at the pop lies where the middle of the
    /// ball's own shadow lay the instant before (within 0.05 drawn radii), 0.3 radii from under it at the most (0.31 as
    /// whole pixels weigh it). From then on the shadow of none of its eight biggest pieces lies further off its piece
    /// than that and two radii a second, so no picture shows it jump; and as they fly some lie further off than the
    /// ball's did.
    #[test]
    fn a_broken_balls_shadow_grows_as_its_pieces_leave() {
        for loser in [Side::A, Side::B] {
            let (m, ball, t) = popped(loser);
            let pic = picture_of(Arc::new(m.clone()), art(30));
            let (x, y) = (m.balls[ball].x, m.balls[ball].y);
            for z in [0.5, 0.66, 0.9] {
                let (r, on) = (drawn_r(z), |p: f64| Draw {
                    pic: &pic,
                    p,
                    view: (x, y, z),
                });
                // how far the middle of the dark `px` holds (pixels and how dark each is) lies from `c`, in drawn radii
                let off = |px: &[((f64, f64), f64)], c: (f64, f64)| {
                    let all: f64 = px.iter().map(|(_, dark)| dark).sum();
                    let sum = |of: fn(&(f64, f64)) -> f64| px.iter().map(|(at, dark)| of(at) * dark).sum::<f64>();
                    ((sum(|at| at.0) / all - c.0) / r, (sum(|at| at.1) / all - c.1) / r)
                };
                let shade = |w: &World, glass: &[Glass]| -> Vec<((f64, f64), f64)> {
                    let px = on_paper(|arr| glass.iter().for_each(|g| cast(arr, w, g)));
                    px.iter().map(|q| (q.at, -q.up)).collect()
                };
                let before = on(t - 1e-6);
                let (w, c) = (World::new(&before, None), before.at(x, y));
                let stood: Vec<((f64, f64), f64)> = (0..H)
                    .flat_map(|sy| (0..W).map(move |sx| (sx as f64 + 0.5, sy as f64 + 0.5)))
                    .filter(|q| dmath::hypot(q.0 - c.0, q.1 - c.1) < 3.0 * r)
                    .map(|q| (q, w.ball_shade(x + (q.0 - c.0) / z, y + (q.1 - c.1) / z, 0.0).0))
                    .collect();
                let (was, d) = (off(&stood, c), on(t));
                let w = World::new(&d, None);
                let is = off(&shade(&w, &w.glass), c);
                assert!(
                    dmath::hypot(is.0 - was.0, is.1 - was.1) <= 0.05 && dmath::hypot(is.0, is.1) <= 0.31,
                    "{loser:?} at z {z}: the broken ball's shadow lies {is:.2?} radii off, the ball's lay {was:.2?}"
                );
                let offs = [0.0, 1.0, 2.0, 4.0, 8.0, 16.0].map(|frames| {
                    let d = on(t + frames / 60.0);
                    let w = World::new(&d, None);
                    let size = |g: &Glass| -> f64 {
                        let next = g.shape.iter().cycle().skip(1);
                        g.shape
                            .iter()
                            .zip(next)
                            .map(|(a, b)| a.0 * b.1 - a.1 * b.0)
                            .sum::<f64>()
                            .abs()
                    };
                    let mut glass = w.glass.clone();
                    glass.sort_by(|a, b| size(b).total_cmp(&size(a)));
                    (glass[..8].iter())
                        .map(|g| off(&shade(&w, std::slice::from_ref(g)), centre(&g.shape)))
                        .map(|(x, y)| dmath::hypot(x, y))
                        .fold(0.0, f64::max)
                });
                for (off, frames) in offs.iter().zip([0.0, 1.0, 2.0, 4.0, 8.0, 16.0]) {
                    assert!(
                        *off <= 0.31 + 2.0 * frames / 60.0,
                        "{loser:?} at z {z}: a piece's shadow lies {off:.2} radii off it {frames} frames after the pop"
                    );
                }
                assert!(
                    offs[5] >= offs[0] + 0.1,
                    "{loser:?} at z {z}: the shadows of flying glass stay as close as the ball's: {offs:.2?}"
                );
            }
        }
    }

    /// A ball that pops while it is weakened breaks at the size it was drawn at: the glass at its pop reaches as far out
    /// from its middle as the kit's glass ball did the instant before, within a pixel, as a plain ball's does.
    #[test]
    fn a_weakened_ball_breaks_at_the_size_it_was_drawn() {
        let (m, ball, t) = popped(Side::B);
        for weakened in [false, true] {
            let mut m = m.clone();
            if weakened {
                let what = StatusKind::Weakened;
                m.turns[0].status.push(Status { t: t - 3.0, ball, what });
            }
            let pic = picture_of(Arc::new(m.clone()), art(30));
            for z in [0.5, 0.9, 1.6] {
                let view = (m.balls[ball].x, m.balls[ball].y, z);
                let on = |p: f64| Draw { pic: &pic, p, view };
                let before = on(t - 1e-6);
                let stood = balls::on_page(&before).into_iter().find(|b| b.ball == ball);
                let r = balls::glass_r(&before, &stood.expect("it stands until it pops"));
                assert_eq!(r < drawn_r(z), weakened, "drawn {r:.1} px round at z {z}");
                let d = on(t);
                let w = World::new(&d, None);
                let c = d.at(view.0, view.1);
                let out = (on_paper(|arr| w.glass.iter().for_each(|g| paint(arr, &w, g))).iter())
                    .map(|q| dmath::hypot(q.at.0 - c.0, q.at.1 - c.1))
                    .fold(0.0, f64::max);
                assert!(
                    (out - r).abs() <= 1.0,
                    "weakened {weakened}, z {z}: the glass reaches {out:.1} px out, the ball was {r:.1} px round"
                );
            }
        }
    }

    /// Glass flying over a standing ball is not in its shade: a piece anywhere over the ball, higher than its middle, is
    /// drawn as with no ball there. One lying on the paper under the ball's edge is.
    #[test]
    fn glass_over_a_ball_is_not_in_its_shade() {
        let (m, ball, t) = popped(Side::A);
        let pic = picture_of(Arc::new(m.clone()), art(30));
        let standing = &m.balls[1 - ball];
        let d = Draw {
            pic: &pic,
            p: t + 0.3,
            view: (standing.x, standing.y, 0.9),
        };
        let (w, mut alone) = (World::new(&d, None), World::new(&d, None));
        assert_eq!(w.balls.len(), 1);
        alone.balls.clear();
        let shape = [(-6.0, -5.0), (7.0, -4.0), (3.0, 8.0)];
        let mut under = 0;
        for (dx, dy) in [(0.0, 0.0), (8.0, 0.0), (0.0, 12.0), (-9.0, -9.0), (16.0, 4.0)] {
            for (h, over) in [(2.0, false), (HB + 0.1, true), (HB + 9.0, true), (HB + 40.0, true)] {
                let at = [standing.x + dx, standing.y + dy, h];
                let (cx, cy) = d.at(at[0], at[1]);
                let g = Glass {
                    shape: shape.iter().map(|&(x, y)| (cx + x, cy + y)).collect(),
                    rim: vec![false; 3],
                    at,
                    n: [0.0, 0.0, 1.0],
                    side: Side::A,
                    stood: ((0.0, 0.0), BALL_R),
                    home: 0.0,
                };
                let light = |w: &World| on_paper(|arr| paint(arr, w, &g)).iter().map(|q| q.up).sum::<f64>();
                let (by, free) = (light(&w), light(&alone));
                if over {
                    assert_eq!(by, free, "a piece {h} up at ({dx}, {dy}) from the ball's middle");
                } else {
                    under += usize::from(by < free - 100.0);
                }
            }
        }
        assert!(under >= 3, "{under} pieces on the paper lie in the ball's shade");
    }

    /// No piece comes to rest on a ball's spot, where a popped ball's rest shows: at the end of every match each piece's
    /// middle lies on the page, a ball's radius or more from where any ball stood.
    #[test]
    fn no_glass_rests_on_a_balls_spot() {
        let mut lying = 0;
        for m in MATCHES.iter() {
            let pic = picture_of(Arc::new(m.clone()), art(30));
            let d = Draw {
                pic: &pic,
                p: f64::from(pic.nf() as u32) / f64::from(pic.fps()),
                view: (PAGE_W / 2.0, PAGE_H / 2.0, 0.5),
            };
            for g in glass(&d) {
                let [x, y, _] = g.at;
                assert!(
                    (0.0..=PAGE_W).contains(&x) && (0.0..=PAGE_H).contains(&y),
                    "seed {}: {g:?}",
                    m.seed
                );
                for b in &m.balls {
                    let far = dmath::hypot(x - b.x, y - b.y);
                    assert!(far >= BALL_R, "seed {}: glass {far:.1} from a ball's middle", m.seed);
                }
                lying += 1;
            }
        }
        assert!(lying > 1000, "{lying} pieces");
    }

    /// The glass lets its own colour through, for every shade of side, in a piece's middle and at its edge: a white
    /// side's glass is clear and a gold one's yellow, both all over; a near-black one's is smoked, its middle nearly as
    /// clear as a pale side's and its edge letting half the light through at the most, no channel much more than another.
    #[test]
    fn glass_is_as_clear_as_its_colour_is_light() {
        let glass = |col| {
            let stain = Stain::of(col);
            (stain.through(0.0), stain.through(1.0))
        };
        let white = glass([222.0, 232.0, 246.0]);
        assert!([white.0, white.1].iter().flatten().all(|&t| t > 0.98), "{white:?}");
        for gold in [glass([255.0, 214.0, 60.0]).0, glass([255.0, 214.0, 60.0]).1] {
            assert!(gold[0] > 0.98 && gold[1] > 0.95 && gold[2] < 0.7, "{gold:?}");
        }
        let black = glass([34.0, 32.0, 40.0]);
        assert!(black.0.iter().all(|&t| t > 0.8), "the middle: {black:?}");
        assert!(black.1.iter().all(|t| (0.3..0.5).contains(t)), "the edge: {black:?}");
        // no channel is lost altogether, whatever the colour
        for col in [[0.0; 3], [255.0; 3], [255.0, 0.0, 0.0], [0.0, 0.0, 40.0]] {
            let (middle, edge) = glass(col);
            let all = [middle, edge];
            assert!(
                all.iter().flatten().all(|t| (0.1..=1.0).contains(t)),
                "{col:?}: {all:?}"
            );
        }
    }

    /// Flat paper lit by the desk lamp, without its grain.
    const PAPER: V3 = [214.0, 205.0, 184.0];

    /// A pixel something was drawn on: its middle, how much brighter than the paper it is (levels), and how much of
    /// the paper's light it keeps, a share a channel.
    struct Px {
        at: (f64, f64),
        up: f64,
        kept: V3,
    }

    /// The pixels `draw` changes of flat [`PAPER`].
    fn on_paper(draw: impl Fn(&mut Img<f32>)) -> Vec<Px> {
        let mut arr = flat(PAPER);
        draw(&mut arr);
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let now: V3 = std::array::from_fn(|c| f64::from(arr.px(x, y)[c]));
                (now != PAPER).then(|| Px {
                    at: (x as f64 + 0.5, y as f64 + 0.5),
                    up: luma(now) - luma(PAPER),
                    kept: std::array::from_fn(|c| now[c] / PAPER[c]),
                })
            })
            .collect()
    }

    /// A screen of flat paper in the colour `paper`.
    fn flat(paper: V3) -> Img<f32> {
        Img::from_vec(W, H, 3, paper.map(|c| c as f32).repeat(W * H))
    }

    /// A grey side's glass and a near-black one's read as smoked glass, not as chips of stone. At rest, at the follow
    /// cam's zooms, in every piece 6 pixels deep or more: a line printed on the page under it shows through its middle
    /// (what lies 2 pixels or more in from its edge) at 0.55 or more of its own contrast, as the median pixel has it,
    /// better than through a coloured side's glass; and the piece's dark lies round it: the darkest pixel at its edge is
    /// 100 levels or more darker than the median of its middle.
    #[test]
    fn grey_and_black_glass_is_smoked_not_stone() {
        let line = PAPER.map(|c| 0.8 * c);
        let (m, ball, t) = popped(Side::A);
        let (x, y) = (m.balls[ball].x, m.balls[ball].y);
        // how well the page shows through the middle of the pieces, and how much darker their edge is, the least of each
        let look = |color: [u8; 3], dark: [u8; 3], z: f64| -> (f64, f64) {
            let mut sides = art(30);
            (sides.colors, sides.darks) = ([color; 2], [dark; 2]);
            let pic = picture_of(Arc::new(m.clone()), sides);
            let d = Draw {
                pic: &pic,
                p: t + 3.0,
                view: (x, y, z),
            };
            let w = World::new(&d, None);
            let mut worst = (f64::INFINITY, f64::INFINITY);
            for g in &w.glass {
                let (mut bare, mut lined) = (flat(PAPER), flat(line));
                paint(&mut bare, &w, g);
                paint(&mut lined, &w, g);
                let (mut shows, mut middle, mut edge) = (vec![], vec![], f64::INFINITY);
                let mut deep = 0.0_f64;
                near(&mut bare, &g.shape, 0.0, |px, at| {
                    let of = |px: &[f32]| luma(std::array::from_fn(|c| f64::from(px[c])));
                    let (now, under) = (of(px), of(lined.px(at.px.0 as usize, at.px.1 as usize)));
                    deep = deep.max(-at.off);
                    if at.off <= -2.0 {
                        shows.push((now - under) / (luma(PAPER) - luma(line)));
                        middle.push(now);
                    } else {
                        edge = edge.min(now);
                    }
                });
                if deep >= 3.0 {
                    let median = |mut v: Vec<f64>| {
                        v.sort_by(f64::total_cmp);
                        v[v.len() / 2]
                    };
                    let middle = median(middle);
                    worst = (worst.0.min(median(shows)), worst.1.min(middle - edge));
                }
            }
            worst
        };
        for z in [0.5, 0.66, 0.9] {
            let (tuba, _) = look([104, 92, 236], [52, 44, 140], z);
            for (name, color, dark) in [
                ("BASS DRUM", [128, 128, 140], [64, 64, 76]),
                ("SUB-CONTRABASS SAX", [34, 32, 40], [14, 13, 18]),
            ] {
                let (shows, darker) = look(color, dark, z);
                assert!(
                    shows >= 0.55 && shows > tuba && darker >= 100.0,
                    "{name} at z {z}: the page shows through at {shows:.2} (through the TUBA's glass at {tuba:.2}), the \
                     edge {darker:.0} darker"
                );
            }
        }
    }

    /// The glass of a popped ball at rest, a red side's and a blue one's, each piece alone on flat paper, at the follow
    /// cam's zooms: it reads as glass lying there, never as a grey speck. Each piece lies low (its middle 6 units over
    /// the paper at the most). Of the paper's light the glass keeps the most in its side's strongest channel, 0.12 or
    /// more over its weakest. Where a piece is 6 pixels deep or more toward the lamp, its brightest pixel lies nearer the
    /// lamp than its darkest, which is 15 levels or more darker than the paper; three in four of those have a lit edge,
    /// 15 levels or more brighter than the paper. Its shadow (what is 10 levels darker for it) lies away from the lamp,
    /// no more than 6 pixels from the piece. And all the glass together is little: under 2.5 times the ball it was.
    #[test]
    fn fallen_glass_reads_as_glass() {
        for loser in [Side::A, Side::B] {
            let (m, ball, t) = popped(loser);
            let ball = &m.balls[ball];
            let pic = picture_of(Arc::new(m.clone()), art(30));
            for z in [0.5, 0.66, 0.9] {
                let d = Draw {
                    pic: &pic,
                    p: t + 3.0,
                    view: (ball.x, ball.y, z),
                };
                let w = World::new(&d, None);
                assert_eq!(w.glass.len(), PIECES, "{loser:?}");
                let (mut all, mut deep, mut edged) = (vec![], 0, 0);
                for g in &w.glass {
                    assert!(g.at[2] <= 6.0, "{loser:?}: a piece {:.1} over the paper", g.at[2]);
                    let ((lx, ly), (cx, cy)) = (lamp_way(&w, (g.at[0], g.at[1])), d.at(g.at[0], g.at[1]));
                    let toward = |p: (f64, f64)| (p.0 - cx) * lx + (p.1 - cy) * ly;
                    let glass = on_paper(|arr| paint(arr, &w, g));
                    let ends = g.shape.iter().map(|&p| toward(p));
                    if ends.clone().fold(f64::MIN, f64::max) - ends.fold(f64::MAX, f64::min) >= 6.0 {
                        let up = |a: &&Px, b: &&Px| a.up.total_cmp(&b.up);
                        let lit = glass.iter().max_by(up).expect("a piece on the screen");
                        let dark = glass.iter().min_by(up).expect("a piece on the screen");
                        assert!(
                            toward(lit.at) > toward(dark.at) && dark.up <= -15.0,
                            "{loser:?} at z {z}: a piece {:.0} brighter {:.1} px toward the lamp, {:.0} at {:.1}",
                            lit.up,
                            toward(lit.at),
                            dark.up,
                            toward(dark.at)
                        );
                        deep += 1;
                        edged += usize::from(lit.up >= 15.0);
                    }
                    all.extend(glass);
                    let mut close: Img<f32> = Img::new(W, H, 1);
                    near(&mut close, &g.shape, 6.0, |px, _| px[0] = 1.0);
                    let shade = on_paper(|arr| cast(arr, &w, g));
                    let shade: Vec<(f64, f64)> = shade.iter().filter(|q| q.up <= -10.0).map(|q| q.at).collect();
                    let mean = shade.iter().map(|&q| toward(q)).sum::<f64>() / shade.len().max(1) as f64;
                    assert!(
                        mean <= 0.0 && shade.iter().all(|q| close.px(q.0 as usize, q.1 as usize)[0] == 1.0),
                        "{loser:?} at z {z}: a shadow {mean:.1} px toward the lamp, or far from its piece"
                    );
                }
                assert!(
                    deep >= 6 && 4 * edged >= 3 * deep,
                    "{loser:?} at z {z}: {edged} lit edges on {deep} pieces 6 px deep"
                );
                let kept: V3 = std::array::from_fn(|c| all.iter().map(|q| q.kept[c]).sum::<f64>() / all.len() as f64);
                let col = pic.art.colors[loser.index()];
                let strong = (0..3).max_by_key(|&c| col[c]).expect("a channel");
                let weak = (0..3).min_by_key(|&c| col[c]).expect("a channel");
                assert!(
                    kept[strong] - kept[weak] >= 0.12,
                    "{loser:?} at z {z}: the glass keeps {kept:.2?} of the paper's light"
                );
                let r = drawn_r(z);
                assert!(
                    (all.len() as f64) < 2.5 * dmath::PI * r * r,
                    "{loser:?} at z {z}: {} pixels of glass",
                    all.len()
                );
            }
        }
    }
}
