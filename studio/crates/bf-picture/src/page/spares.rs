//! The glasses a ball has in hand: with one ball a side it stands in the first of three, with two in the first of two
//! (three and four a side have no spares). What each holds of the ball's HP is in the rules' one table
//! ([`bf_barfight::world::glass_ends`]): the first the least, the last the most.
//!
//! The spares wait on the corners of its mat, small and full, so anybody sees beforehand how many it has left; the first
//! glass is the biggest, the last as big as a plain ball ([`size`]). As one is empty it bursts, as a popped ball does,
//! and its instrument is tossed up, not away ([`tossed`]): the next one hops from its corner into the middle, grows to
//! its size and catches it ([`steps_in`]). What the ball has lost by then is the record's
//! ([`super::balls::Lives::spare`]).

use bf_core::dmath;

use super::Draw;
use super::balls::{self, drawn_r};
use super::glass::{self, Drink, Glass, NOMINAL};
use super::lit::{World, glass_lamp};
use super::mat;
use super::pose::Stance;
use super::strike::geom::{P, TAU, bump, eo};
use super::strike::litter::Scale;
use super::strike::plot;
use crate::camera::V3;
use crate::config::{lerp, ss};
use crate::img::Img;

/// How much bigger than a plain ball a glass is for each spare the ball has: the next one is 6 % smaller.
const BIGGER: f64 = 0.06;
/// A waiting glass: its radius, how far across and down the mat from its middle it stands, and how high it hops at a blow
/// on its ball, in balls; and how long that hop takes, seconds. How much of it is drink: full to the brim, so small a
/// glass is a marble in its side's colour on a mat in its side's colour.
const WAITS: f64 = 0.42;
const CORNER: f64 = 1.22;
const FILLED: f64 = 0.68;
const HOPS: (f64, f64) = (0.34, 0.24);
/// The next glass leaves its corner and stands in the middle, seconds from the burst; how high it hops on its way (balls);
/// how long it swings to rest there and how far.
const COMES: (f64, f64) = (0.05, 0.24);
const LEAP: f64 = 0.55;
const SETTLES: (f64, f64) = (0.10, 0.16);
/// The tossed instrument: how long it is in the air, seconds, how high it goes (balls), how much bigger it is at its
/// highest, and how often it turns over.
const TOSS: (f64, f64, f64, f64) = (0.30, 1.35, 0.55, 1.0);

/// How big the glass of a ball with `spare` more is, next to a plain ball's.
pub(crate) fn size(spare: usize) -> f64 {
    1.0 + BIGGER * spare as f64
}

/// Where the spare number `i` (from 0, the last one used) of the ball `ball` waits at the video's time `now`, in balls from
/// the ball's place: on the corners of its mat away from the enemy, the upper one first.
fn corner(d: &Draw, ball: usize, i: usize, now: f64) -> P {
    let m = d.m();
    let turn = mat::turned(d, ball, now);
    let (cos, sin) = (dmath::cos(turn), dmath::sin(turn));
    let x = if m.balls[ball].side.index() == 0 {
        -CORNER
    } else {
        CORNER
    };
    let y = if i == 0 { -CORNER } else { CORNER };
    (x * cos - y * sin, x * sin + y * cos)
}

/// How the ball `ball` of the frame `d` stands at the video's time `now` as its next glass comes, changed in `s`: out of
/// its corner into the middle.
pub(crate) fn steps_in(s: &mut Stance, d: &Draw, ball: usize, now: f64) {
    let lives = &d.pic.scene.lives;
    let Some(t) = lives.shed(ball, now) else { return };
    let u = ss(COMES.0, COMES.1, t);
    if u < 1.0 {
        let from = corner(d, ball, lives.spare(ball, now), now);
        s.off = (s.off.0 + from.0 * (1.0 - u), s.off.1 + from.1 * (1.0 - u));
        s.size *= lerp(WAITS, 1.0, u * u);
        s.lift += LEAP * bump(u);
        s.off.1 -= 0.5 * LEAP * bump(u);
    } else {
        let v = t - COMES.1;
        let swing = dmath::exp(-v / SETTLES.0) * dmath::cos(TAU * v / 0.22);
        s.size *= 1.0 + SETTLES.1 * swing;
        s.tilt += 0.5 * swing;
        s.wave += 3.0 * dmath::exp(-v / 0.25);
        s.bubbles += 6.0 * dmath::exp(-v / 0.6);
    }
}

/// The instrument of a ball whose glass burst `t` seconds ago, while the next one comes: how far up it is, balls, how
/// much bigger than in its glass, and how far it has turned (radians). `None` once it is caught.
pub(crate) fn tossed(t: f64) -> Option<(f64, f64, f64)> {
    let (long, high, bigger, turns) = TOSS;
    let u = t / long;
    (0.0..1.0)
        .contains(&u)
        .then(|| (high * bump(u), 1.0 + bigger * bump(u), TAU * turns * eo(u)))
}

/// Whether the ball `ball`'s instrument is in the air at the video's time `now`, and not in its glass.
pub(crate) fn empty(d: &Draw, ball: usize, now: f64) -> bool {
    (d.pic.scene.lives.shed(ball, now)).is_some_and(|t| tossed(t).is_some())
}

/// The glasses that wait on the mats of the world `w`, drawn into `arr`, each with its shadow: they jump as their ball is
/// struck.
pub(crate) fn draw(arr: &mut Img<f32>, w: &World) {
    let d = w.d;
    let lives = &d.pic.scene.lives;
    let (rp, room) = (drawn_r(d.z()), glass_lamp(w.dim));
    for b in &w.balls {
        let spare = lives.spare(b.ball, w.now);
        if spare == 0 {
            continue;
        }
        let place = lives.place(b.ball, w.now);
        let place = d.at(place.0, place.1);
        let col: V3 = glass::worn_colour(d.color(b.side));
        let struck = (lives.took(b.ball).iter())
            .map(|t| w.now - t.t - t.held)
            .find(|t| (0.0..HOPS.1).contains(t));
        for i in 0..spare {
            let at = corner(d, b.ball, i, w.now);
            let at = (place.0 + at.0 * rp, place.1 + at.1 * rp);
            let up = struck.map_or(0.0, |t| HOPS.0 * rp * bump(t / HOPS.1));
            let line = (rp / NOMINAL).max(0.7);
            let under = (at.0 + 1.5 * line + 0.3 * up, at.1 + 2.0 * line + 0.4 * up);
            plot::disc(arr, under, WAITS * rp + line, [0.0; 3], 0.42);
            glass::paint(
                arr,
                &Glass {
                    at: (at.0, at.1 - up),
                    r: WAITS * rp,
                    col,
                    instrument: &d.pic.scene.instruments[b.side.index()],
                    drink: Drink {
                        bubbles: 0,
                        wave: 0.0,
                        ..Drink::still(FILLED)
                    },
                    way: 0.0,
                    along: 1.0,
                    across: 1.0,
                    turn: 0.0,
                    size: 0.0,
                    white: 0.0,
                    cracks: &[],
                    faded: balls::weakened(d, b.ball),
                    frozen: balls::frozen(d, b.ball),
                    gold: 0.0,
                    room,
                    t: w.now,
                },
            );
        }
    }
}

/// Draws the instrument of the side `side` over its ball at the screen point `c`, whose glass burst `free` seconds ago:
/// tossed up, turning over, until the next glass catches it.
pub(crate) fn toss(arr: &mut Img<f32>, w: &World, side: usize, c: P, free: f64, scale: Scale) {
    let Some((up, size, turn)) = tossed(free) else { return };
    let up = up * scale.rp;
    glass::bare(
        arr,
        &w.d.pic.scene.instruments[side],
        (c.0, c.1 - 0.7 * up),
        size * scale.rp,
        turn,
        (3.0 * scale.line + 0.35 * up, 4.0 * scale.line + 0.9 * up),
        1.0,
        scale.room,
    );
}
