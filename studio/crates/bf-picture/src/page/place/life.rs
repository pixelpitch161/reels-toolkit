//! How the things on the counter move, from the match's record alone: a little on the beat while somebody aims, so
//! nothing before the page stands dead; what a blow does to them: the small things hop and come down where they lay,
//! the drinks ring, the hands fly open; and after the K.O. the hands on the winner's side of the counter pound it on
//! the beat.

use super::super::lamp::blow;
use super::super::lit::World;
use super::PAGE;
use super::front::HANDS;
use super::hands::Move;
use crate::config::ease;
use bf_core::dmath;

/// How high a full blow throws a small thing (the place's lengths) and how long it is in the air (seconds); and what
/// the K.O. does with it.
const HOP: (f64, f64) = (26.0, 0.42);
const KO_HOP: (f64, f64) = (60.0, 0.66);
/// A blow weaker than this leaves everything where it lies.
const FELT: f64 = 0.12;
/// How long a drink rings from a full blow (seconds), and how fast its rings run (rings a second).
const RINGS: (f64, f64) = (1.0, 1.6);
/// While somebody aims the drinks ring this strongly, for so many beats out of every two: the music's own thump.
const THUMP: (f64, f64) = (0.55, 1.1);

/// How long the hands stay open after a blow (seconds), how high a full one throws them (the place's lengths), and how
/// high the K.O. does.
const START: (f64, f64, f64) = (0.55, 14.0, 44.0);
/// How far a full blow rocks a bottle to the side (the place's lengths), for how long (seconds) and how fast.
const CLINK: (f64, f64, f64) = (2.6, 0.4, 38.0);
/// How high the hands come up before they pound the counter on each beat after the K.O.
const POUND: f64 = 24.0;

/// What moves the things at one moment.
pub(super) struct Life {
    /// Beats since the match's first turn.
    beat: f64,
    /// How much the hands pound, 0 to 1: only after the K.O.; and the side that won it, 0 or 1.
    cheer: f64,
    wins: Option<usize>,
    /// The blows still felt: how long ago each was (seconds), how hard (0 to 1), and whether it was the K.O.
    blows: Vec<(f64, f64, bool)>,
}

impl Life {
    /// What moves the things in the frame of the world `w`.
    pub(super) fn at(w: &World) -> Life {
        let (m, p) = (w.d.m(), w.d.p);
        let first = m.turns.first().map_or(0.0, |turn| turn.t_aim);
        let felt = KO_HOP.1.max(RINGS.0);
        let blows = (m.turns.iter().flat_map(|turn| &turn.hits))
            .filter(|h| h.t <= p && p < h.t + felt)
            .map(|h| {
                (
                    p - h.t,
                    blow(h),
                    h.popped && m.t_ko.is_some_and(|t| (h.t - t).abs() < 1e-6),
                )
            })
            .collect();
        let beat = 4.0 / w.d.bar();
        Life {
            beat: (p - first) * beat,
            cheer: m.t_ko.map_or(0.0, |t| ease((p - t) * beat - 1.0)),
            wins: m.winner.map(|side| side.index()),
            blows,
        }
    }

    /// How high a small thing is over where it lies (the place's lengths), and how far it has turned over (half turns):
    /// whole ones once it is down again. Its own `dice` (0 to 1) has it leave a little later and fly a little higher
    /// than the next one.
    pub(super) fn hop(&self, dice: f64) -> (f64, f64) {
        self.blows.iter().fold((0.0, 0.0), |(lift, turns), &(age, force, ko)| {
            if force < FELT {
                return (lift, turns);
            }
            let (high, long) = if ko { KO_HOP } else { HOP };
            let u = ((age - 0.05 * dice) / (long * (0.85 + 0.3 * dice))).clamp(0.0, 1.0);
            let up = high * (0.35 + 0.65 * force) * (0.7 + 0.6 * dice) * 4.0 * u * (1.0 - u);
            (lift.max(up), turns + if ko { 2.0 } else { 1.0 } * u)
        })
    }

    /// How far the bottle `i` rocks to the side: a blow has the row clink.
    pub(super) fn clink(&self, i: usize) -> f64 {
        let (far, long, fast) = CLINK;
        (self.blows.iter())
            .map(|&(age, force, _)| far * force * (1.0 - age / long).max(0.0) * dmath::sin(fast * age + 1.9 * i as f64))
            .sum()
    }

    /// How strongly the drinks ring, 0 to 1, and how far out their rings have run.
    pub(super) fn rings(&self) -> (f64, f64) {
        let since = self.beat.rem_euclid(2.0);
        let since = if self.cheer > 0.0 { since.rem_euclid(1.0) } else { since };
        let own = (THUMP.0 * (1.0 - since / THUMP.1).max(0.0), 0.35 * since);
        self.blows.iter().fold(own, |most, &(age, force, _)| {
            let ring = force * (1.0 - age / RINGS.0).max(0.0);
            if ring > most.0 { (ring, RINGS.1 * age) } else { most }
        })
    }

    /// What the hand `i` does with its fingers, and how high it is over the wood.
    pub(super) fn hand(&self, i: usize) -> (Move, f64) {
        let (opens, up) = self
            .blows
            .iter()
            .fold((0.0, 0.0), |(most, up): (f64, f64), &(age, force, ko)| {
                // open within two frames, and slowly shut again
                let u = (age / 0.06).min(1.0) * (1.0 - age / START.0).max(0.0) * force;
                (most.max(u), up.max(u * if ko { START.2 } else { START.1 }))
            });
        if opens > 0.0 {
            return (Move::Open((1.6 * opens).min(1.0)), up);
        }
        let beat = self.beat + 0.5 * (i / 3) as f64;
        if self.cheer > 0.0 {
            // (who sits left of the middle is for side A, who sits right of it for side B: the losers' lie still)
            let side = usize::from(HANDS[i].at.0 > PAGE.0 / 2.0);
            let pounds = if self.wins == Some(side) { self.cheer } else { 0.0 };
            let u = beat - beat.floor();
            return (Move::Still, POUND * pounds * dmath::sin(dmath::PI * u));
        }
        // a finger's lift round the beat `at` of every `of`, `long` beats each way
        let near = |at: f64, of: f64, long: f64| {
            (1.0 - ((beat - at + of / 2.0).rem_euclid(of) - of / 2.0).abs() / long).max(0.0)
        };
        let does = match i % 3 {
            // drums its fingers in turn, an eighth each, through the first bar of two
            0 if beat.rem_euclid(8.0) < 3.5 => {
                let eighths = 2.0 * beat;
                let u = eighths - eighths.floor();
                Move::Tap(
                    (eighths.floor() as i64).rem_euclid(4) as usize,
                    dmath::sin(dmath::PI * u),
                )
            }
            1 => Move::Middle(near(1.96, 2.0, 0.38)),
            2 => Move::Tap(0, near(3.0, 4.0, 0.45)),
            _ => Move::Still,
        };
        (does, 0.0)
    }

    /// How far the foam of a drink has drifted.
    pub(super) fn drift(&self) -> f64 {
        0.6 * dmath::sin(dmath::TAU * self.beat / 8.0)
    }
}
