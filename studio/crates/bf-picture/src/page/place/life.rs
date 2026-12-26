//! How the things on the counter move, from the match's record alone: a little on the beat while somebody aims, so
//! nothing before the page stands dead; and what a blow does to them: the small things hop and come down where they
//! lay, the drinks ring, the bottles clink.

use super::super::lamp::blow;
use super::super::lit::World;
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

/// How far a full blow rocks a bottle to the side (the place's lengths), for how long (seconds) and how fast.
const CLINK: (f64, f64, f64) = (2.6, 0.4, 38.0);
/// What moves the things at one moment.
pub(super) struct Life {
    /// Beats since the match's first turn.
    beat: f64,
    /// Whether the last ball has gone: from then on the drinks ring on every beat.
    over: bool,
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
            over: m.t_ko.is_some_and(|t| (p - t) * beat > 1.0),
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
        let since = if self.over { since.rem_euclid(1.0) } else { since };
        let own = (THUMP.0 * (1.0 - since / THUMP.1).max(0.0), 0.35 * since);
        self.blows.iter().fold(own, |most, &(age, force, _)| {
            let ring = force * (1.0 - age / RINGS.0).max(0.0);
            if ring > most.0 { (ring, RINGS.1 * age) } else { most }
        })
    }

    /// How far the foam of a drink has drifted.
    pub(super) fn drift(&self) -> f64 {
        0.6 * dmath::sin(dmath::TAU * self.beat / 8.0)
    }
}
