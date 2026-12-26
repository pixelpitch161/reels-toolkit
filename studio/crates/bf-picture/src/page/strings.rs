//! The printed staves as strings: where a shot has crossed a staff its lines swing as if they were plucked, widest on
//! both sides of the crossing, and come to rest within a beat (r01 3.8). Only the print moves, never a raised note or
//! a ball.

use bf_barfight::flight;
use bf_barfight::shot::Trace;
use bf_core::dmath;

use super::{Draw, Leaves, lengths, paper};
use crate::config::lerp;

/// How far a plucked line swings, how far from the crossing it still does (page units), and how short its waves are
/// (radians a page unit).
const SWINGS: (f64, f64, f64) = (1.9, 47.5, 0.34);
/// How long it rings (beats), and how fast it swings (times a second: four frames of the video there and back).
const RINGS: (f64, f64) = (1.3, 7.5);
/// How far from a staff's middle line the print swings with it: the staff and the notes on it.
const BAND: f64 = 26.0;

/// A staff plucked at a point: its middle line, where along it, and how far it has swung now.
struct Pluck {
    y: f64,
    x: f64,
    by: f64,
}

/// The staves that swing in one frame.
pub(super) struct Strings(Vec<Pluck>);

impl Strings {
    /// The staves the shots of the frame `d` have set swinging.
    pub(super) fn new(d: &Draw) -> Strings {
        let (beat, mut plucks) = (d.bar() / 4.0, Vec::new());
        for k in d.turns() {
            let turn = &d.m().turns[k];
            for (trace, &leaves) in turn.traces.iter().zip(&d.pic.scene.ways[k]) {
                let (from, to) = flies(trace, leaves, turn.t_one, d.bar());
                crossings(trace, |x, y, share| {
                    let age = d.p - lerp(from, to, share);
                    let left = 1.0 - age / (RINGS.0 * beat);
                    if age >= 0.0 && left > 0.0 {
                        let by = SWINGS.0 * left * left * dmath::cos(dmath::TAU * RINGS.1 * age);
                        plucks.push(Pluck { y, x, by });
                    }
                });
            }
        }
        Strings(plucks)
    }

    /// How far down the page the print at the page point (`x`, `y`) has swung.
    pub(super) fn by(&self, x: f64, y: f64) -> f64 {
        (self.0.iter())
            .filter(|s| (y - s.y).abs() < BAND)
            .map(|s| {
                let off = (x - s.x) / SWINGS.1;
                s.by * dmath::sin(SWINGS.2 * (x - s.x)) * dmath::exp(-off * off)
            })
            .sum()
    }
}

/// When the head of the way `trace` leaves, and when it is at its end, flying on as fast as to its first contact: for a
/// way that leaves as `leaves` says, of a turn whose first hit lands on the one at `one`, its bars `bar` seconds long.
fn flies(trace: &Trace, leaves: Leaves, one: f64, bar: f64) -> (f64, f64) {
    let eighth = |slot: u8| one + f64::from(slot) * bar / 8.0;
    match leaves {
        Leaves::Hit { from, to } => (eighth(from), eighth(to)),
        Leaves::Shooter => {
            let (share, slot) = trace.contacts.first().copied().unwrap_or((1.0, 0));
            let fly = flight::beats(trace.flight) * bar / 4.0;
            let launch = eighth(slot) - fly;
            (launch, launch + fly / share.max(0.05))
        }
    }
}

/// Where the way `trace` crosses the staves' middle lines: each point's place, and how far along the way it lies, as a
/// share of it.
fn crossings(trace: &Trace, mut each: impl FnMut(f64, f64, f64)) {
    let pts = &trace.path.pts;
    let along = lengths(pts);
    let Some(&whole) = along.last().filter(|&&whole| whole > 0.0) else {
        return;
    };
    for (i, w) in pts.windows(2).enumerate() {
        for y in paper::middle_lines() {
            let (a, b) = (w[0][1] - y, w[1][1] - y);
            if (a < 0.0) != (b < 0.0) {
                let k = a / (a - b);
                each(lerp(w[0][0], w[1][0], k), y, lerp(along[i], along[i + 1], k) / whole);
            }
        }
    }
}
