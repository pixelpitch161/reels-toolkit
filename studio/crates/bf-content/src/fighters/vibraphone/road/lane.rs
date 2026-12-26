//! One road from the fight's events: when everything on it happens, and how its bars lie, fold out and fold up again.
//!
//! The road is a toy of bars on two cords: it comes as a stack, thumps down in front of the Vibraphone and tumbles over and
//! over towards the enemy, one bar left behind every 16th. In the end it tumbles back the same way.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::super::draw::{W2, lerp, lerp2, rnd, ss};
use super::slab::{Slab, THICK};

/// From one bar's middle to the next (this and the beats below: `bf-sim`, `brain/vibraphone.rs`, the constants of these names).
pub(super) const STEP: f64 = 0.65;
/// Beats from the road's start: the cap leaves the mallet, it has sunk on to the empty road.
pub(super) const FLICK: f64 = 0.5;
pub(super) const SHUT: f64 = 1.5;
/// Beats a hop is in the air.
pub(super) const HOP: f64 = 0.38;
/// Beats the Vibraphone sleeps after its own club.
pub(super) const NAP: f64 = 1.0;

/// How wide a bar is along the road: 18 pixels, and 6 to the next.
const WIDE: f64 = 0.49;
/// The longest bar (the low 1), and how much shorter each note of the scale is.
const LONG: f64 = 3.0;
const SHORTER: f64 = 0.1;
/// How far out a bar's end may lie: the ropes stand a little further.
const EDGE: f64 = 3.2;

/// The tunes of the road, by the steps of the scale: every one stops a note short, and the SMACK is that note. A walk of fewer
/// hops plays the last notes. (`docs/studio/2026-12-22-vibraphone-design.md`; the first road anybody walks is the first.)
const TUNES: [[u32; 4]; 5] = [[5, 4, 3, 2], [3, 6, 5, 2], [8, 5, 6, 5], [5, 1, 2, 7], [1, 2, 3, 5]];

/// How the enemy is hit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Swing {
    #[default]
    Flat,
    Golf,
    Nail,
}

impl Swing {
    fn of(code: i64) -> Swing {
        match code {
            1 => Swing::Golf,
            2 => Swing::Nail,
            _ => Swing::Flat,
        }
    }
}

/// The cap has come down on the enemy.
#[derive(Clone, Copy, Debug)]
pub(super) struct Caught {
    pub(super) t: f64,
    pub(super) hops: usize,
    pub(super) swing: Swing,
    /// When the club comes round.
    pub(super) ts: f64,
    /// How fast asleep: its z's.
    pub(super) zs: usize,
}

/// The blow: when, where the enemy stood, when and where it meets the ropes (or is round again).
#[derive(Clone, Copy, Debug)]
pub(super) struct Smack {
    pub(super) t: f64,
    pub(super) from: W2,
    pub(super) t1: f64,
    pub(super) to: W2,
}

/// What the road does in the end.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fold {
    /// When it begins, and seconds a bar.
    pub(super) t: f64,
    pub(super) each: f64,
    /// It tumbles to its far end, where the Vibraphone has walked to; else back to where it came from.
    pub(super) far: bool,
}

/// One road.
#[derive(Clone, Debug)]
pub(super) struct Lane {
    pub(super) t0: f64,
    pub(super) beat: f64,
    /// Its first bar's middle, the way along it, its bars, and which of the fight it is.
    pub(super) b0: W2,
    pub(super) u: W2,
    pub(super) n: usize,
    num: i64,
    /// When the cap comes down.
    pub(super) land: f64,
    pub(super) caught: Option<Caught>,
    /// The hops: when each lands, and on which bar.
    pub(super) steps: Vec<(f64, usize)>,
    /// The z's that burst: when, and how many are left.
    pub(super) pops: Vec<(f64, i64)>,
    pub(super) smack: Option<Smack>,
    pub(super) slam: Option<f64>,
    /// The sleeper wakes by its last z.
    pub(super) wake: Option<f64>,
    pub(super) bonk: Option<f64>,
    pub(super) miss: Option<f64>,
    /// The Vibraphone's own steps down its road, and its jab: when, and if it hit.
    pub(super) tips: Vec<(f64, usize)>,
    pub(super) jab: Option<(f64, bool)>,
    pub(super) off: Option<f64>,
    /// Worked out: each bar's length and how far to the side it lies, where the Vibraphone was as it threw the stack, how the
    /// road ends and when the K.O. comes, if it comes in the middle of all this.
    pub(super) bars: Vec<(f64, f64)>,
    pub(super) thrown: W2,
    pub(super) fold: Fold,
    pub(super) ko: Option<f64>,
    /// ... and it was the Vibraphone that lost: there is no mallet for the cap to come back to.
    pub(super) lost: bool,
}

impl Lane {
    /// A road from `vb_road`.
    pub(super) fn start(e: &Event) -> Lane {
        let t0 = e.f(3);
        Lane {
            t0,
            beat: (e.f(9) - t0).max(0.05),
            b0: [e.f(4), e.f(5)],
            u: [e.f(6), e.f(7)],
            n: e.i(8).clamp(1, 12) as usize,
            num: e.i(10),
            land: e.f(9),
            caught: None,
            steps: Vec::new(),
            pops: Vec::new(),
            smack: None,
            slam: None,
            wake: None,
            bonk: None,
            miss: None,
            tips: Vec::new(),
            jab: None,
            off: None,
            bars: Vec::new(),
            thrown: [e.f(4), e.f(5)],
            fold: Fold {
                t: f64::MAX,
                each: 0.1,
                far: false,
            },
            ko: None,
            lost: false,
        }
    }

    /// Whatever happens on it.
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "vb_catch" => {
                self.caught = Some(Caught {
                    t: e.t,
                    hops: e.i(6).max(1) as usize,
                    swing: Swing::of(e.i(7)),
                    ts: e.f(8),
                    zs: e.i(9).clamp(3, 5) as usize,
                });
            }
            "vb_step" => self.steps.push((e.t, e.i(5).max(0) as usize)),
            "vb_pop" => self.pops.push((e.t, e.i(3))),
            "vb_wake" if e.i(3) == 0 => self.wake = Some(e.t),
            "vb_bonk" => self.bonk = Some(e.t),
            "vb_smack" => {
                self.smack = Some(Smack {
                    t: e.t,
                    from: [e.f(3), e.f(4)],
                    t1: e.f(9),
                    to: [e.f(10), e.f(11)],
                });
            }
            "vb_slam" => self.slam = Some(e.t),
            "vb_miss" => self.miss = Some(e.t),
            "vb_tip" => self.tips.push((e.t, e.i(3).max(0) as usize)),
            "vb_jab" => self.jab = Some((e.t, e.i(5) != 0)),
            "vb_off" => self.off = Some(e.t),
            _ => {}
        }
    }

    /// After the last event: the bars' lengths and how it ends. `walked`: how many roads before it somebody walked.
    pub(super) fn finish(&mut self, p: &PictureCtx, k: usize, walked: usize, seed: u64) {
        let tune = {
            let x = (rnd(seed, 1) * 5.0) as usize % 5;
            let y = (x + 1 + (rnd(seed, 2) * 4.0) as usize % 4) % 5;
            let line = [0, x, x, y, x];
            // the first one teaches; then a verse, over and over
            TUNES[if walked == 0 { 0 } else { line[1 + (walked - 1) % 4] }]
        };
        let side = self.side();
        let long = |i: usize| {
            let note = if i < 4 { tune[3 - i] } else { 7 };
            LONG - SHORTER * f64::from(note - 1)
        };
        // the whole road steps aside if its bars would stick out through the ropes; what still does is cut off
        let over = |at: W2, l: f64, s: f64| {
            let q = [at[0] + side[0] * s * l, at[1] + side[1] * s * l];
            let out = (q[0].abs() - EDGE).max(q[1].abs() - EDGE).max(0.0);
            let along = side[0].abs().max(side[1].abs()).max(0.5);
            out / along
        };
        let need = |s: f64| {
            (0..self.n)
                .map(|i| over(self.bar(i), 0.5 * long(i), s))
                .fold(0.0, f64::max)
        };
        let aside = (need(-1.0) - need(1.0)).clamp(-0.45, 0.45);
        self.bars = (0..self.n)
            .map(|i| {
                let c = self.bar(i);
                let c = [c[0] + side[0] * aside, c[1] + side[1] * aside];
                let half = 0.5 * long(i);
                let (a, b) = (half - over(c, half, -1.0), half - over(c, half, 1.0));
                ((a + b).max(0.8), aside + 0.5 * (b - a))
            })
            .collect();
        let from = (self.t0 - 0.35 * self.beat).max(p.show.grid.t_fight).min(p.t_ko);
        self.thrown = p.run.p(p.sim_i(from), k);
        let b = self.beat;
        // how it ends
        let each = 0.22 * b;
        let over = |t: f64, each: f64, far: bool| Fold { t, each, far };
        self.fold = if let Some(t) = self.slam {
            over(t + 0.25 * b, each, false)
        } else if let Some((t, _)) = self.jab {
            over(t + 0.25 * b, each, true)
        } else if let Some(t) = self.bonk.or(self.wake) {
            over(t + 0.5 * b, each, false)
        } else if let Some(t) = self.off {
            over(t, 0.7 * each, !self.tips.is_empty())
        } else {
            over(f64::MAX, each, false)
        };
        if self.fold.t > p.t_ko {
            // (a moment later: the freeze holds what was)
            let ko = p.t_ko + 1e-3;
            self.ko = Some(ko);
            self.lost = p.win != k;
            self.fold = over(ko, 0.8 * each, !self.tips.is_empty());
        }
    }

    pub(super) fn side(&self) -> W2 {
        [-self.u[1], self.u[0]]
    }

    /// The middle of bar `i`'s place.
    pub(super) fn bar(&self, i: usize) -> W2 {
        let d = STEP * i as f64;
        [self.b0[0] + self.u[0] * d, self.b0[1] + self.u[1] * d]
    }

    /// The seconds between two bars as it folds out: a 16th, all of them there when the cap comes down.
    fn sixteenth(&self) -> f64 {
        0.25f64.min(0.75 / (self.n.max(2) - 1) as f64) * self.beat
    }

    /// When bar `i` lands.
    pub(super) fn laid(&self, i: usize) -> f64 {
        self.t0 + self.sixteenth() * i as f64
    }

    /// When it is thrown, and when the last of it is gone.
    pub(super) fn begins(&self) -> f64 {
        self.t0 - 0.35 * self.beat
    }

    pub(super) fn folded(&self) -> f64 {
        self.fold.t + self.fold.each * (self.n - 1) as f64
    }

    pub(super) fn gone(&self) -> f64 {
        self.folded() + 0.5 * self.beat
    }

    /// Which bar is lit at `t`, and how much: the one the sleeper stands on, or the one the Vibraphone has just stepped on.
    /// The one before goes out as the foot leaves it.
    pub(super) fn lit(&self, t: f64) -> Vec<(usize, f64)> {
        let mut out: Vec<(usize, f64)> = Vec::new();
        let hop = HOP * self.beat;
        let feet = if self.steps.is_empty() { &self.tips } else { &self.steps };
        let end = [self.smack.map(|s| s.t + 0.5 * self.beat), self.wake, self.off, self.ko]
            .into_iter()
            .flatten()
            .fold(f64::MAX, f64::min);
        for (j, &(at, bar)) in feet.iter().enumerate() {
            if t < at {
                break;
            }
            let next = feet.get(j + 1).map_or(f64::MAX, |n| n.0 - hop);
            let next = if self.steps.is_empty() {
                at + 0.2 * self.beat
            } else {
                next
            };
            let off = next.min(end);
            let k = ss(at - 0.02, at + 0.02, t) * (1.0 - ss(off, off + 0.22 * self.beat, t));
            if k > 0.0 {
                match out.iter_mut().find(|o| o.0 == bar) {
                    Some(o) => o.1 = o.1.max(k),
                    None => out.push((bar, k)),
                }
            }
        }
        out
    }

    /// Every bar at `t`: its number, how it lies, and whether it is off the floor. `me`: where the Vibraphone is now.
    pub(super) fn slabs(&self, t: f64, me: W2) -> Vec<(usize, Slab, bool)> {
        if self.n == 0 || t < self.begins() || t >= self.gone() || self.bars.len() != self.n {
            return Vec::new();
        }
        let lit = self.lit(t);
        let flat = |i: usize, place: f64, h: f64, pitch: f64| {
            let (len, aside) = self.bars[i];
            let d = STEP * place;
            let side = self.side();
            Slab {
                c: [
                    self.b0[0] + self.u[0] * d + side[0] * aside,
                    self.b0[1] + self.u[1] * d + side[1] * aside,
                ],
                h,
                u: self.u,
                len,
                wide: WIDE,
                pitch,
                tilt: 0.0,
                lit: lit.iter().find(|l| l.0 == i).map_or(0.0, |l| l.1),
                k: 1.0,
            }
        };
        // bar `j` of a stack that tumbles from place `a` one place on (`way` 1) or back (-1), `v` of the way over
        let tumble = |i: usize, j: usize, m: usize, a: f64, way: f64, v: f64| {
            let (th, half) = (PI * v, 0.5 * STEP);
            let y = lerp(j as f64, (m - 1 - j) as f64, v) * THICK;
            flat(
                i,
                a + way * (0.5 - 0.5 * dmath::cos(th)),
                y + half * dmath::sin(th),
                way * th,
            )
        };
        let last = self.n - 1;
        let mut out = Vec::new();
        if t >= self.fold.t {
            // it tumbles back: the bars from the end inwards, then the stack hops to the Vibraphone
            let (far, each) = (self.fold.far, self.fold.each);
            let place = |i: usize| (if far { last - i } else { i }) as f64;
            let nth = |place: usize| if far { last - place } else { place };
            let way = if far { 1.0 } else { -1.0 };
            let u = (t - self.fold.t) / each;
            let step = u.floor() as usize;
            if step >= last {
                let v = ((t - self.folded()) / (0.5 * self.beat)).clamp(0.0, 1.0);
                for j in 0..self.n {
                    let i = nth(self.n - 1 - j);
                    let mut s = flat(i, place(nth(0)), j as f64 * THICK, way * PI * last as f64);
                    s.c = lerp2(s.c, me, v * v);
                    s.h = s.h * (1.0 - v) + 1.5 * v * (1.0 - v) + 0.5 * v;
                    s.k = 1.0 - 0.8 * v * v;
                    // (it ends the right side up)
                    s.pitch += way * PI * v * if last % 2 == 1 { 1.0 } else { 2.0 };
                    out.push((i, s, true));
                }
                return out;
            }
            let v = u - step as f64;
            let v = v * v * (1.6 - 0.6 * v);
            for q in 0..self.n {
                let i = nth(q);
                if q >= last - step {
                    let j = last - q;
                    out.push((i, tumble(i, step - j, step + 1, place(nth(last - step)), way, v), true));
                } else {
                    out.push((i, self.rattle(flat(i, place(i), 0.0, 0.0), i, t), false));
                }
            }
            return out;
        }
        let d = self.sixteenth();
        if t < self.t0 {
            // the stack is thrown
            let v = ((t - self.begins()) / (self.t0 - self.begins()).max(1e-6)).clamp(0.0, 1.0);
            for i in 0..self.n {
                let mut s = flat(i, 0.0, i as f64 * THICK, 0.0);
                s.c = lerp2(self.thrown, s.c, v);
                s.h += 0.5 * (1.0 - v) + 1.1 * 4.0 * v * (1.0 - v);
                s.k = lerp(0.35, 1.0, ss(0.0, 0.6, v));
                s.pitch = PI * (v - 1.0);
                out.push((i, s, true));
            }
            return out;
        }
        let u = (t - self.t0) / d;
        let there = (u.floor() as usize).min(last);
        for i in 0..self.n {
            if i <= there {
                let s = self.kicked(self.rattle(flat(i, i as f64, 0.0, 0.0), i, t), i, t);
                let up = s.h > 0.12;
                out.push((i, s, up));
            } else {
                let v = (u - there as f64).clamp(0.0, 1.0);
                let v = v * v * (1.6 - 0.6 * v);
                out.push((i, tumble(i, i - there - 1, last - there, there as f64, 1.0, v), true));
            }
        }
        out
    }

    /// A bar that has just been laid or trodden on: it rocks on its cords and is still.
    fn rattle(&self, mut s: Slab, i: usize, t: f64) -> Slab {
        let shake = |at: f64, k: f64| {
            let age = t - at;
            if (0.0..0.4).contains(&age) {
                k * dmath::exp(-9.0 * age) * dmath::sin(TAU * 6.0 * age)
            } else {
                0.0
            }
        };
        let way = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        s.tilt += way * shake(self.laid(i), 0.09);
        for &(at, bar) in self.steps.iter().chain(&self.tips) {
            if bar == i {
                s.tilt += way * shake(at, 0.05);
            }
        }
        // it lies on its cords, and gives under a foot
        s.h += 0.07 * (1.0 - s.lit) + s.tilt.abs() * 0.5 * s.len;
        s
    }

    /// What the blow does to it: a bar the enemy flies over flips up behind it and falls back; one beside a pancake jumps.
    fn kicked(&self, mut s: Slab, i: usize, t: f64) -> Slab {
        let (Some(hit), Some(c)) = (self.smack, self.caught) else {
            return s;
        };
        match c.swing {
            Swing::Nail => {
                let v = (t - hit.t - 0.03 * i as f64) / (0.75 * self.beat);
                if i > 0 && (0.0..1.0).contains(&v) {
                    s.h += (1.05 - 0.17 * i as f64) * 4.0 * v * (1.0 - v);
                    s.tilt += if i.is_multiple_of(2) { 0.32 } else { -0.32 } * dmath::sin(TAU * v);
                }
            }
            _ => {
                let v = (t - self.passed(i)) / (0.62 * self.beat);
                if (0.0..1.0).contains(&v) {
                    let high = if c.swing == Swing::Flat { 1.0 } else { 0.55 };
                    s.h += high * 4.0 * v * (1.0 - v);
                    s.pitch += TAU * v * if c.swing == Swing::Flat { 1.0 } else { 0.0 };
                    s.tilt += if i.is_multiple_of(2) { 0.22 } else { -0.22 } * dmath::sin(PI * v);
                }
            }
        }
        s
    }

    /// When the enemy flies over bar `i`.
    pub(super) fn passed(&self, i: usize) -> f64 {
        let Some(hit) = self.smack else { return f64::MAX };
        let far = dmath::hypot(hit.to[0] - hit.from[0], hit.to[1] - hit.from[1]).max(1e-6);
        // (`bf-sim`: it is u * (1.3 - 0.3 u) of the way after u of the time)
        let q = (STEP * (i as f64 + 0.35) / far).min(1.0);
        let u = (1.3 - (1.69 - 1.2 * q).max(0.0).sqrt()) / 0.6;
        lerp(hit.t, hit.t1, u)
    }

    /// Which road of the fight it is, for seeds.
    pub(super) fn seed(&self) -> u64 {
        self.num.unsigned_abs().wrapping_mul(977).wrapping_add(31)
    }
}
