//! The VS card and both ends. When it wins it is the video that is squeezed, and the music with it ([`squeezed`]);
//! when it loses, the last fold has only air in it.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::Register;

use super::when::{Bar, End, card, us};
use super::{A, Bent, C, E, Out, Plan, Voice, foley, swelling, tone};

/// How much the music loses when the video is as small as it gets: so many times what the picture loses of its width.
const DUCKS: f64 = 1.3;

/// How far shut the video is `u` of the way through a hug's bar, 0 to 1: in for two beats, out for two.
fn shut(u: f64) -> f64 {
    0.5 - 0.5 * dmath::cos(TAU * u.clamp(0.0, 1.0))
}

/// Turns a bus down and up again with every hug of the video.
pub(super) fn squeezed(bus: &mut [[f64; 2]], end: &End, beat: f64) {
    let bar = 4.0 * beat;
    for (t, does) in end.bars() {
        let Bar::Hug(width) = does else { continue };
        let i0 = (t.max(0.0) * SRF) as usize;
        let n = (bar * SRF) as usize;
        for (i, s) in bus.iter_mut().skip(i0).take(n).enumerate() {
            let g = 1.0 - DUCKS * (1.0 - width) * shut(i as f64 / n as f64);
            s[0] *= g;
            s[1] *= g;
        }
    }
}

impl Plan<'_> {
    /// Its arms reach over and shut on the enemy's half of the card, and that springs back.
    pub(super) fn card(&mut self) {
        let beat = self.beat;
        let [reach, shuts, springs] = [card::REACH, card::SHUT, card::SPRING].map(|b| b * beat);
        let there = -1.8 * self.pan;
        let mut fx = |what, t, x, gain| self.cue(what, t, Out::Fx, Voice::Foley(x), gain, there);
        fx("reach", reach, foley::air(shuts - reach, true, 1.2, 901), 1.5);
        fx("shut", shuts, foley::boards(1.1, 902), 2.6);
        fx("shut", shuts + 0.02, foley::pleats(6, 0.14, true, 903), 1.8);
        fx("spring", springs, foley::pleats(7, 0.26, false, 904), 2.0);
        let coil = Bent::Coil {
            semis: 4.0,
            hz: 9.0,
            tau: 0.18,
        };
        let boing = tone(self.tonic + A - 12, 0.7 * beat, 0.7, Register::Two);
        let boing = Voice::Reeds(vec![(swelling(1.0, 0.2, boing), 1.0)], coil);
        self.cue("spring", springs, Out::Fx, boing, 4.0, there);
    }

    /// It has won. Nobody is left to hug, but there is us.
    pub(super) fn won(&mut self, end: &End) -> Played {
        let beat = self.beat;
        // its arms close where he was
        self.fx("air", end.hugs_air(), foley::pat(911), 0.9);
        self.fx("air", end.hugs_air() + 0.02, foley::air(0.4, false, 1.0, 912), 1.0);
        // it looks left, it looks right: only a little air each time
        for (j, t) in end.looks().into_iter().flatten().enumerate() {
            let x = foley::air(0.2, true, 0.7, 913 + j as u64);
            let pan = if j == 0 { -0.4 } else { 0.4 };
            self.cue("looks", t, Out::Fx, Voice::Foley(x), 0.8, pan);
        }
        // it sees us, and its arms fly open
        let secs = 1.5 * beat;
        let glad = self.chord(
            swelling(0.35, 1.0, tone(self.tonic + E, secs, 0.8, Register::Musette)),
            [4, A, E - 12].map(|s| swelling(0.35, 1.0, tone(self.tonic + s, secs, 0.8, Register::Two))),
        );
        self.cue("sees", end.sees(), Out::Own, Voice::Reeds(glad, Bent::No), 0.9, 0.0);
        self.fx("sees", end.sees(), foley::air(0.5, true, 1.2, 916), 0.8);
        self.fx("sees", end.sees(), foley::pleats(9, 0.3, false, 917), 0.9);
        // its boards take the video by its two edges
        for (j, pan) in [-0.75, 0.75].into_iter().enumerate() {
            let t = end.grips() + 0.05 * j as f64;
            self.cue(
                "grips",
                t,
                Out::Fx,
                Voice::Foley(foley::boards(1.7, 918 + j as u64)),
                1.5,
                pan,
            );
        }
        for (j, (t, does)) in end.bars().enumerate() {
            let seed = 930 + 10 * j as u64;
            match does {
                Bar::Hug(width) => {
                    let much = 1.0 + 2.0 * (0.86 - width);
                    for (pull, at) in [(false, t), (true, t + 2.0 * beat)] {
                        for (i, pan) in [-0.7, 0.7].into_iter().enumerate() {
                            let x = foley::air(1.9 * beat, pull, 2.2, seed + i as u64 + 4 * u64::from(pull));
                            self.cue("hugs", at, Out::Fx, Voice::Foley(x), 0.62 * much, pan);
                        }
                        // (its reeds only just sound: the chord of the moment)
                        let long = 1.9 * beat;
                        let (from, to) = if pull { (0.4, 1.0) } else { (1.0, 0.4) };
                        let under = self.under(at, self.tonic + 3, 2)?;
                        let reeds = (under.into_iter())
                            .map(|m| (swelling(from, to, tone(m, long, 0.5, Register::Two)), 0.7))
                            .collect();
                        self.cue("hugs", at, Out::Own, Voice::Reeds(reeds, Bent::No), 0.4, 0.0);
                    }
                    self.fx(
                        "folds",
                        t + 0.5 * beat,
                        foley::pleats(6, 1.3 * beat, true, seed + 8),
                        0.55 * much,
                    );
                }
                // one crease has stayed: to and fro, and it is out
                Bar::Stroke => {
                    self.fx("strokes", t + 0.5 * beat, foley::rub(2.0 * beat, 4, seed), 1.0);
                    self.fx("crease", t + 2.75 * beat, foley::pleats(1, 0.05, false, seed + 1), 1.4);
                }
                // to one side, to the other: the boards creak, the folds breathe
                Bar::Rock => {
                    for i in 0..4 {
                        let pan = if i % 2 == 0 { 0.5 } else { -0.5 };
                        let at = t + f64::from(i) * beat;
                        let x = foley::air(0.8 * beat, i % 2 == 0, 1.4, seed + i as u64);
                        self.cue("rocks", at, Out::Fx, Voice::Foley(x), 0.7, pan);
                    }
                    self.fx("rocks", t + 0.1 * beat, foley::creak(1.6 * beat, seed + 5), 0.5);
                    self.fx("rocks", t + 2.1 * beat, foley::creak(1.6 * beat, seed + 6), 0.5);
                }
                Bar::Pat => {
                    for (i, b) in us::PATS.into_iter().enumerate() {
                        let x = foley::pat(seed + i as u64);
                        self.cue("pats us", t + b * beat, Out::Fx, Voice::Foley(x), 1.5, 0.4);
                    }
                }
                // shut; out, as three of itself; they kick; shut; and out again
                Bar::Dolls => {
                    self.fx(
                        "shuts us",
                        t + 0.45 * beat,
                        foley::pleats(8, 0.5 * beat, true, seed),
                        1.0,
                    );
                    self.fx("shuts us", t + us::SHUT * beat, foley::boards(1.5, seed + 1), 1.4);
                    self.fx("row", t + us::SHUT * beat + 0.03, foley::folded(seed + 2), 1.4);
                    for (i, b) in us::KICKS.into_iter().enumerate() {
                        let pan = if i % 2 == 0 { -0.4 } else { 0.4 };
                        let x = foley::paper(seed + 3 + i as u64);
                        self.cue("kicks", t + b * beat, Out::Fx, Voice::Foley(x), 1.1, pan);
                    }
                    self.fx("shuts us", t + us::BACK * beat, foley::boards(1.4, seed + 7), 1.2);
                    self.fx(
                        "row",
                        t + us::BACK * beat + 0.02,
                        foley::pleats(7, 0.2, false, seed + 8),
                        1.0,
                    );
                }
            }
        }
        Ok(())
    }

    /// It has lost: it falls open under its own weight.
    pub(super) fn lost(&mut self, end: &End) {
        for (j, t) in end.drops().into_iter().enumerate() {
            let pan = if j == 0 { -0.35 } else { 0.35 };
            let x = foley::boards(1.5 + 0.3 * j as f64, 951 + j as u64);
            self.cue("drops", t, Out::Fx, Voice::Foley(x), 1.4, pan);
            self.fx("drops", t + 0.02, foley::pleats(5, 0.16, false, 955 + j as u64), 0.8);
        }
        // one long groan: all of a chord sinks, and there is less and less of it
        let (a, z) = end.groans();
        let secs = z - a;
        let groan = [(A - 12, 1.0), (E - 12, 0.75), (C - 12, 0.7), (A - 24, 0.6)]
            .into_iter()
            .map(|(s, g)| {
                let reed = tone(self.tonic + s, secs, 0.8, Register::Two);
                (swelling(1.0, 0.08, reed), g)
            })
            .collect();
        let sinks = Bent::Sinks {
            semis: 7.0,
            over: 0.95 * secs,
        };
        self.cue("groans", a, Out::Own, Voice::Reeds(groan, sinks), 1.25, 0.0);
        self.fx("groans", a, foley::air(secs, false, 1.8, 961), 0.9);
        // one limp board, on the winner's shoulder
        for (j, t) in end.pats().into_iter().flatten().enumerate() {
            self.cue("pats", t, Out::Fx, Voice::Foley(foley::pat(965 + j as u64)), 1.4, 0.2);
        }
        // it squeezes him: a few folds, and two reeds that nobody meant to play
        for (j, t) in end.cuddles().enumerate() {
            let seed = 990 + 3 * j as u64;
            self.fx("cuddles", t, foley::pleats(5, 0.35, true, seed), 0.8);
            let reeds = [(A, 1.0), (E, 0.7)].map(|(s, g)| {
                let reed = tone(self.tonic + s, 1.2 * self.beat, 0.4, Register::One);
                (swelling(0.9, 0.1, reed), g)
            });
            self.cue("cuddles", t, Out::Own, Voice::Reeds(reeds.into(), Bent::No), 0.7, 0.1);
            // he slips up out of it, and drops back
            let slips = t + us::SLIPS * self.beat;
            let up = tone(self.tonic + A + 12, 0.6 * self.beat, 0.5, Register::One);
            let coil = Bent::Coil {
                semis: 5.0,
                hz: 7.0,
                tau: 0.12,
            };
            let up = Voice::Reeds(vec![(swelling(1.0, 0.1, up), 1.0)], coil);
            self.cue("slips", slips, Out::Fx, up, 1.0, 0.1);
            self.fx("slips", slips + 1.5 * self.beat, foley::pat(seed + 1), 0.9);
        }
        // and it breathes, a little less each time; the last one is only air
        let breaths: Vec<(f64, f64)> = end.breaths().collect();
        let n = breaths.len();
        for (j, (t, much)) in breaths.into_iter().enumerate() {
            let seed = 971 + 3 * j as u64;
            self.fx("breathes", t, foley::air(0.55, true, 1.2, seed), 1.1 * much);
            self.fx("breathes", t + 0.6, foley::air(0.75, false, 1.4, seed + 1), 1.25 * much);
            if j + 1 < n {
                let secs = 0.7;
                let reed = swelling(0.8, 0.05, tone(self.tonic + A - 12, secs, 0.3, Register::One));
                let sinks = Bent::Sinks { semis: 1.0, over: secs };
                self.cue(
                    "breathes",
                    t + 0.6,
                    Out::Own,
                    Voice::Reeds(vec![(reed, 1.0)], sinks),
                    0.9 * much,
                    0.0,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_core::grid::Grid;

    use super::*;

    /// The solo goes with the video: quietest in the middle of a hug, whole between two, and never gone.
    #[test]
    fn the_solo_is_squeezed_with_the_video() {
        let g = Grid::new(140.0);
        let end = End::new(&g, 36.0);
        let mut solo = vec![[1.0; 2]; (61.0 * SRF) as usize];
        squeezed(&mut solo, &end, g.beat);
        let at = |t: f64| solo[(t * SRF) as usize][0];
        let hugs: Vec<f64> = (end.bars())
            .filter_map(|(t, b)| matches!(b, Bar::Hug(_)).then_some(t))
            .collect();
        assert!(hugs.len() >= 3);
        for t in hugs {
            assert!(at(t + 0.001) > 0.999 && at(t + 4.0 * g.beat - 0.001) > 0.999);
            let least = at(t + 2.0 * g.beat);
            assert!((0.5..0.85).contains(&least), "{least}");
        }
        assert_eq!(at(20.0), 1.0);
    }
}
