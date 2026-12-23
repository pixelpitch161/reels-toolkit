//! The life of a fighter between the strikes: what the picture adds to where the record has it. At rest its instrument
//! sways in the glass and its ball bobs a little, each in its own time; the side that put someone out hops as the crowd
//! catches them; and the winners dance on the beat until the line-up takes them back.
//!
//! Only what is drawn moves. The squares and times stay the record's, and all of it fades to nothing before a wind-up,
//! a strike or a move, so a tool, a ring or a hit always meets the ball. It fades for everyone alike: nothing in it says
//! who moves next (IA4).

use bf_core::dmath;

use super::camera::{CamKey, cam_at};
use crate::bold::px::rnd;

/// A rest's bob, floor units, and the instrument's sway, degrees.
const REST: (f64, f64) = (4.6, 5.5);
/// The zoom from which on a rest is no bigger than that: from further off it is as many screen pixels as there, up to this
/// many times as big.
const FAR: (f64, f64) = (2.0, 2.0);
/// How high the side that put someone out hops, floor units, and how long that takes, in beats.
const CHEER: (f64, f64) = (24.0, 0.9);
/// How high a winner hops, floor units: its big hops, and one alone's small ones between.
pub(super) const HOP: (f64, f64) = (37.0, 21.0);
/// The part of a beat a winner stands on the boards between landing and the next hop.
const STAND: f64 = 0.2;
/// How far a winner's instrument swings in its glass, degrees.
const SWING: f64 = 15.0;
/// How flat a landing presses the ball.
const PRESS: f64 = 0.10;
/// How long before a strike everyone is still, and how long they take to get there and back, seconds.
const STILL: (f64, f64, f64) = (0.12, 0.35, 0.55);

/// What a fighter's life adds to its ball at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Living {
    /// Lifted this far off where it stands, floor units.
    pub lift: f64,
    /// The instrument tilted this far in the glass, degrees.
    pub tilt: f64,
    /// Pressed this much on the boards (above 0), or stretched (below).
    pub press: f64,
}

/// A winner: who, and the floor point it stands on.
pub type Stands = (usize, (f64, f64));

/// The winners' dance.
#[derive(Clone, Debug, PartialEq)]
struct Dance {
    /// The winners from left to right: who, and the floor point each stands on.
    who: Vec<Stands>,
    /// From which beat to which.
    beats: (i64, i64),
}

/// The fighters' life over the whole match, worked out once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Life {
    beat: f64,
    /// When a strike and what comes of it plays: everyone is still.
    still: Vec<(f64, f64)>,
    /// When each fighter itself moves, winds up or teeters.
    busy: Vec<Vec<(f64, f64)>>,
    /// The hops for a dive caught: who, from when.
    cheers: Vec<(usize, f64)>,
    dance: Option<Dance>,
    /// When the fighters stand on the stage.
    shown: (f64, f64),
    /// The camera's keys, when it is known.
    cam: Vec<CamKey>,
}

fn soft(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How calm it is at `t` round the stretches `all`: 0 inside each, 1 clear of them.
fn calm(all: &[(f64, f64)], t: f64) -> f64 {
    let (lead, down, up) = STILL;
    all.iter()
        .filter(|&&(a, b)| t > a - lead - down && t < b + up)
        .map(|&(a, b)| {
            if t < a {
                soft((a - lead - t) / down)
            } else if t <= b {
                0.0
            } else {
                soft((t - b) / up)
            }
        })
        .fold(1.0, f64::min)
}

impl Life {
    /// The life on a stage with a `beat` of so many seconds, the fighters on it over `shown`: everyone still over each of
    /// `still`, each fighter over its own `busy`.
    pub fn new(beat: f64, shown: (f64, f64), still: Vec<(f64, f64)>, busy: Vec<Vec<(f64, f64)>>) -> Life {
        // (and a moment after, for the ball to be seen struck)
        let still = still.into_iter().map(|(a, b)| (a, b + 0.08)).collect();
        Life {
            beat,
            still,
            busy,
            cheers: Vec::new(),
            dance: None,
            shown,
            cam: Vec::new(),
        }
    }

    /// Seen through the camera `keys` the rest is as big on the screen from afar as close up ([`FAR`]).
    pub fn filmed(&mut self, keys: &[CamKey]) {
        self.cam = keys.to_vec();
    }

    /// How much bigger the rest is at `t` for the camera's being far off.
    fn far(&self, t: f64) -> f64 {
        if self.cam.is_empty() {
            return 1.0;
        }
        (FAR.0 / cam_at(&self.cam, t).2).clamp(1.0, FAR.1)
    }

    /// Fighter `f` hops once from `t`, for a dive the crowd has caught, unless it or a strike is busy then.
    pub fn cheer(&mut self, f: usize, t: f64) {
        // (as soon as everything the turn struck stands still)
        let t = (self.still.iter())
            .filter(|&&(a, b)| t >= a && t < b)
            .fold(t, |t, s| t.max(s.1));
        let end = t + CHEER.1 * self.beat;
        let free = |all: &[(f64, f64)]| all.iter().all(|&(a, b)| b <= t + 1e-6 || a >= end + STILL.0);
        let again = self
            .cheers
            .iter()
            .any(|c| c.0 == f && (c.1 - t).abs() < CHEER.1 * self.beat);
        if !again && end < self.shown.1 && free(&self.still) && self.busy.get(f).is_some_and(|b| free(b)) {
            self.cheers.push((f, t));
        }
    }

    /// The winners `who` (each with the floor point it stands on) dance from the first beat at or after `from`.
    pub fn dance(&mut self, mut who: Vec<Stands>, from: f64) {
        who.sort_by(|a, b| a.1.0.total_cmp(&b.1.0).then(a.0.cmp(&b.0)));
        let first = (from / self.beat - 1e-6).ceil() as i64;
        // (the last hop lands a beat before the line-up takes them back)
        let last = (self.shown.1 / self.beat + 1e-6).floor() as i64 - 1;
        if last > first && !who.is_empty() {
            self.dance = Some(Dance {
                who,
                beats: (first, last),
            });
        }
    }

    /// The winners, from left to right, and when they dance; none in a match nobody wins, or too late for it.
    pub fn winners(&self) -> Option<(&[Stands], (f64, f64))> {
        let d = self.dance.as_ref()?;
        Some((&d.who, (d.beats.0 as f64 * self.beat, d.beats.1 as f64 * self.beat)))
    }

    /// How high the `i`th winner of the dance hops over beat `k`, if it does: neighbours in turn, one alone on every beat,
    /// high and low.
    fn hop(&self, i: usize, k: i64) -> Option<f64> {
        let d = self.dance.as_ref()?;
        if k < d.beats.0 || k >= d.beats.1 {
            return None;
        }
        let odd = (k - d.beats.0 + i as i64) % 2 == 1;
        match (d.who.len(), odd) {
            (_, false) => Some(HOP.0),
            (1, true) => Some(HOP.1),
            _ => None,
        }
    }

    /// The winners' landings at most `len` seconds old at `t`: where, how long ago, and how hard, 0 to 1.
    pub fn landings(&self, t: f64, len: f64) -> Vec<((f64, f64), f64, f64)> {
        let Some(d) = &self.dance else { return Vec::new() };
        let k = (t / self.beat + 1e-9).floor() as i64;
        let back = (len / self.beat).ceil() as i64;
        (0..=back)
            .flat_map(|j| d.who.iter().enumerate().map(move |(i, w)| (k - j, i, w.1)))
            .filter_map(|(k, i, at)| Some((at, t - k as f64 * self.beat, self.hop(i, k - 1)? / HOP.0)))
            .filter(|l| l.1 >= 0.0 && l.1 < len)
            .collect()
    }

    /// The rest's own share at `t`: a sway and a bob over two beats, each fighter's in its own time.
    fn rest(&self, f: usize, t: f64) -> Living {
        let own = |n: u64| dmath::TAU * rnd(0x51fe + n, f as u64);
        let (a, far) = (dmath::PI * t / self.beat, self.far(t));
        Living {
            lift: far * REST.0 * (0.5 + 0.5 * dmath::cos(a + own(0))),
            tilt: (0.4 + 0.6 * far) * REST.1 * dmath::sin(a + own(1)),
            press: 0.0,
        }
    }

    /// What fighter `f`'s life adds to its ball at `t`.
    pub fn at(&self, f: usize, t: f64) -> Living {
        if t < self.shown.0 || t >= self.shown.1 {
            return Living::default();
        }
        let own = self.busy.get(f).map_or(1.0, |b| calm(b, t));
        let ends = soft((t - self.shown.0) / 0.6) * soft((self.shown.1 - t) / 0.5);
        let mut k = own.min(calm(&self.still, t)) * ends;
        let mut out = Living::default();
        let dancing = self.dance.as_ref().and_then(|d| {
            let i = d.who.iter().position(|w| w.0 == f)?;
            let u = t / self.beat;
            (u >= d.beats.0 as f64).then_some((i, d.beats, u))
        });
        if let Some((i, (first, last), u)) = dancing {
            let on = soft(u - first as f64) * soft((last as f64 + 0.9 - u) / 1.2);
            k = k.min(1.0 - on);
            let beat = u.floor();
            let v = u - beat;
            out.tilt = on * SWING * dmath::sin(dmath::PI * u + 0.9 * i as f64);
            if let Some(high) = self.hop(i, beat as i64).filter(|_| v > STAND) {
                let w = (v - STAND) / (1.0 - STAND);
                out.lift = 4.0 * high * w * (1.0 - w);
                // (tall as it leaves and as it comes down)
                out.press = -0.05 * (2.0 * w - 1.0).abs() * (1.0 - (2.0 * w - 1.0).abs()) * 4.0;
            }
            // pressed flat as it lands, and as it pushes off again
            if v < 2.0 * STAND && self.hop(i, beat as i64 - 1).is_some() {
                let up = self.hop(i, beat as i64).is_some();
                let long = if up { STAND } else { 2.0 * STAND };
                out.press += PRESS * soft(1.0 - v / long);
            }
        }
        for &(_, from) in self.cheers.iter().filter(|c| c.0 == f) {
            let w = (t - from) / (CHEER.1 * self.beat);
            if (0.0..1.0).contains(&w) {
                out.lift = out.lift.max(4.0 * CHEER.0 * w * (1.0 - w));
                out.tilt += 7.0 * dmath::sin(dmath::TAU * w);
                // (the bob waits until it is down)
                k *= 1.0 - soft(6.0 * w.min(1.0 - w));
            }
        }
        let rest = self.rest(f, t);
        out.lift += k * rest.lift;
        out.tilt += k * rest.tilt;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::fighters::Fighters;
    use super::super::geo::Geo;
    use super::super::tests::{cracking, matches};
    use super::*;
    use bf_stagedive::time::TurnTimes as _;

    const REST_ONLY: Living = Living {
        lift: 0.0,
        tilt: 0.0,
        press: 0.0,
    };

    /// Whoever strikes or is struck is where the record has it: everyone's life has faded by then, and comes and goes with no
    /// jump; it is over as the line-up takes the fighters back. Between the strikes everyone moves.
    #[test]
    fn life_fades_before_every_strike() {
        let (mut struck, mut moved, mut rested, mut cheers) = (0, 0, 0, 0);
        for m in matches().iter().chain([cracking()]) {
            let fs = Fighters::new(m, &Geo::new(m.stage));
            let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            cheers += fs.life().cheers.len();
            let hits = fs.hit_times().into_iter().map(|h| h.1);
            for t in hits.chain(fs.strike_times().into_iter().map(|s| s.1)) {
                for f in 0..m.fighters.len() {
                    for at in [t - 0.1, t, t + 0.05] {
                        assert_eq!(fs.life().at(f, at), REST_ONLY, "{f} at {at:.2}");
                    }
                    struck += 1;
                }
            }
            for f in 0..m.fighters.len() {
                let mut before = REST_ONLY;
                for k in 0..(61 * 60) {
                    let t = f64::from(k) / 60.0;
                    let now = fs.life().at(f, t);
                    let (up, turn) = ((now.lift - before.lift).abs(), (now.tilt - before.tilt).abs());
                    assert!(up < 12.0 && turn < 5.0, "{f} at {t:.2}: a jump, {before:?} to {now:?}");
                    assert!((0.0..60.0).contains(&now.lift));
                    if t > m.clock.bar + 1.0 && t < last - 1.0 {
                        rested += 1;
                        moved += u32::from(now != before);
                    }
                    before = now;
                }
                assert!(fs.life().at(f, last - 1e-4).lift < 0.1 && fs.life().at(f, last) == REST_ONLY);
            }
        }
        eprintln!("{struck} at a strike, still; {moved} of {rested} frames alive, {cheers} hops for a dive");
        assert!(cheers > 10);
        assert!(struck > 500 && moved * 2 > rested);
    }

    /// The winners land on the beat, neighbours in turn, and never stand still from the first hop until the line-up.
    #[test]
    fn winners_dance_on_the_beat() {
        let mut seen = 0;
        for m in matches() {
            let fs = Fighters::new(m, &Geo::new(m.stage));
            let Some((who, (from, until))) = fs.life().winners() else {
                continue;
            };
            let ko = fs.ko_shown(m).expect("a K.O.");
            assert!(
                from >= ko - 1e-6 && from < ko + 3.0 * m.clock.beat(),
                "from {from:.2}, K.O. {ko:.2}"
            );
            let beats = ((until - from) / m.clock.beat()).round() as i64;
            for k in 1..=beats {
                let t = from + k as f64 * m.clock.beat();
                assert!(!fs.life().landings(t + 1e-6, 0.01).is_empty(), "no landing at {t:.2}");
                for &(f, _) in who {
                    assert!(
                        fs.life().at(f, t - 1e-6).lift < 0.6 * REST.0,
                        "{f} in the air on the beat at {t:.2}"
                    );
                }
                // (somebody is up in the middle of every beat, not everybody where there are more)
                let mid = t - 0.4 * m.clock.beat();
                let up = who.iter().filter(|w| fs.life().at(w.0, mid).lift > 15.0).count();
                assert!(
                    up > 0 && (who.len() == 1 || up < who.len()),
                    "{up} of {} up at {mid:.2}",
                    who.len()
                );
                seen += 1;
            }
        }
        assert!(seen > 50, "{seen} beats of dancing");
    }
}
