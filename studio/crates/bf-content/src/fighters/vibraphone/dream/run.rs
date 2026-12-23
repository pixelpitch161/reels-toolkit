//! One SWEET DREAMS from the first shimmer to the yarn head's way home, put together from its events, and its clock: when
//! the floor goes, when the bars come, what stands still in the pause, when the day breaks.

use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::super::act::Poses;
use super::super::draw::{W2, ss};

/// The engine's bars, lowest first, and the line on which the enemy meets them (`bf-sim`: `brain/vibraphone/dream.rs`, `BARS`,
/// `LINE`): places along the ring frame's x, so the keyboard lies across it from one back rope to the front one.
pub(super) const BARS: [f64; 5] = [-2.15, -1.08, 0.0, 1.08, 2.15];
pub(super) const LINE: f64 = -0.25;
/// The words, a note each (`TUNE_OF` there has as many).
pub(super) const WORDS: [&str; 7] = ["SHAVE", "AND", "A", "HAIR", "CUT", "TWO!", "BITS!"];

/// Beats from its start: the cap is flicked, it lands; the floor begins to go, its last board has gone; the first bar sets
/// out, how long each is on its way, how far apart they set out.
pub(super) const CAP: (f64, f64) = (0.1, 0.95);
pub(super) const FLOOR: (f64, f64) = (0.55, 2.35);
const BAR0: f64 = 0.95;
const BAR_ON: f64 = 0.7;
const BAR_GAP: f64 = 0.34;
/// The mallet is shaken, its head comes off, the bare stick is on the enemy (that is `vd_pop`).
pub(super) const SHAKEN: f64 = 1.85;
pub(super) const LOOSE: f64 = 2.36;
pub(super) const POP: f64 = 3.0;
/// The discs begin to run down, everything stands; it moves again.
pub(super) const RUNS_DOWN: f64 = 7.1;
pub(super) const STANDS: f64 = 8.2;
pub(super) const GOES_ON: f64 = 11.0;
/// Beats it takes to wake up, and how much of them the floor needs to be back.
const WAKING: f64 = 1.55;
/// Beats before its next move in which the yarn head goes back on its stick.
pub(super) const HOME: f64 = 0.55;

/// One blow of the tune.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blow {
    pub(super) t: f64,
    pub(super) note: usize,
    pub(super) bar: usize,
    pub(super) at: W2,
}

/// One SWEET DREAMS.
#[derive(Clone, Debug, Default)]
pub(super) struct Run {
    pub(super) k: usize,
    pub(super) t0: f64,
    pub(super) beat: f64,
    pub(super) pop: Option<f64>,
    pub(super) blows: Vec<Blow>,
    /// The bars that light up by themselves.
    pub(super) lights: Vec<(f64, usize)>,
    /// The flight off the stick: from, to, from when to when.
    pub(super) fly: Option<(W2, W2, f64, f64)>,
    pub(super) end: Option<f64>,
    /// When its next move begins: its mallet has its head again.
    pub(super) next: f64,
    /// When the K.O. falls, and whether it is the one who is broken.
    pub(super) ko: f64,
    pub(super) lost: bool,
    /// When it wakes up (setup), and what the fight says 30 times a second.
    pub(super) wake: f64,
    pub(super) poses: Poses,
}

impl Run {
    pub(super) fn start(e: &Event) -> Run {
        Run {
            k: e.who().unwrap_or(0),
            t0: e.f(3),
            beat: e.f(4).max(0.05),
            next: f64::MAX,
            ko: f64::MAX,
            wake: f64::MAX,
            ..Run::default()
        }
    }

    pub(super) fn read(&mut self, e: &Event) {
        if self.end.is_some() {
            if matches!(e.kind.as_str(), "vb_road" | "vs_start" | "vp_start" | "vb_tune") {
                self.next = self.next.min(e.t);
            }
            return;
        }
        match e.kind.as_str() {
            "vd_pop" => self.pop = Some(e.f(3)),
            "vd_blow" => self.blows.push(Blow {
                t: e.t,
                note: e.i(3).clamp(0, 6) as usize,
                bar: e.i(4).clamp(0, 4) as usize,
                at: [e.f(5), e.f(6)],
            }),
            "vd_light" => self.lights.push((e.t, e.i(3).clamp(0, 4) as usize)),
            "vd_fly" => self.fly = Some(([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), e.f(8))),
            "vd_end" => self.end = Some(e.t),
            _ => {}
        }
    }

    pub(super) fn finish(&mut self, p: &PictureCtx, poses: &Poses) {
        self.poses = poses.clone();
        self.ko = p.t_ko.min(1e9);
        self.lost = p.win != self.k;
        let cut = self.end.unwrap_or(f64::MAX).min(self.ko);
        // knocked off the stick, broken off, or somebody is knocked out in the middle of it
        self.wake = match self.fly {
            Some(f) => f.2 + 0.42 * self.beat,
            None => cut,
        };
    }

    /// The time of its beat `b`.
    pub(super) fn at(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// How many beats it has been going at `t`.
    pub(super) fn beats(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// Its own clock, in beats: it runs down after CUT, stands still in the pause, and goes on with BITS.
    pub(super) fn clock(&self, t: f64) -> f64 {
        let b = self.beats(t);
        if self.wake < self.at(GOES_ON) {
            return b;
        }
        let (a, z) = (RUNS_DOWN, STANDS);
        // (what is left of a beat's way as it slows down evenly)
        let stood = a + 0.5 * (z - a);
        if b < a {
            b
        } else if b < z {
            a + (b - a) - 0.5 * (b - a) * (b - a) / (z - a)
        } else {
            stood + (b - GOES_ON).max(0.0)
        }
    }

    /// How far it is awake, from 0 to 1.
    pub(super) fn dawn(&self, t: f64) -> f64 {
        ((t - self.wake) / (WAKING * self.beat).max(0.62)).clamp(0.0, 1.0)
    }

    /// When the ring is as it was.
    pub(super) fn awake(&self) -> f64 {
        self.wake + (WAKING * self.beat).max(0.62)
    }

    /// Whether there is a dream in the picture at `t`.
    pub(super) fn dreams(&self, t: f64) -> bool {
        t >= self.t0 && t < self.awake()
    }

    /// How much it is night, from 0 to 1.
    pub(super) fn night(&self, t: f64) -> f64 {
        ss(self.at(0.4), self.at(2.4), t) * (1.0 - ss(0.1, 0.95, self.dawn(t)))
    }

    /// How far the lights are down for the pause: only what lights up by itself is bright.
    pub(super) fn hush(&self, t: f64) -> f64 {
        if self.wake < self.at(STANDS) {
            return 0.0;
        }
        ss(self.at(RUNS_DOWN), self.at(STANDS + 0.5), t) * (1.0 - ss(self.at(GOES_ON), self.at(GOES_ON + 0.25), t))
    }

    /// How far bar `i` has come up out of the night (0: not at all, 1: it hangs there; it swings over a little), and how far
    /// it has sunk back into the morning.
    pub(super) fn risen(&self, i: usize, t: f64) -> f64 {
        let from = BAR0 + BAR_GAP * i as f64;
        let u = (self.beats(t) - from) / BAR_ON;
        if self.at(from) >= self.wake {
            return 0.0;
        }
        // (broken off before it was there: it goes back from where it was)
        let gone = {
            let w = self.dawn(t) / 0.55 - 0.07 * i as f64;
            w.clamp(0.0, 1.0)
        };
        let up = if u <= 0.0 { 0.0 } else { u };
        if gone > 0.0 {
            return up.min(1.0) * (1.0 - gone * gone);
        }
        up
    }

    /// The last blow at or before `t`.
    pub(super) fn struck(&self, t: f64) -> Option<&Blow> {
        self.blows.iter().rev().find(|b| b.t <= t)
    }
}
