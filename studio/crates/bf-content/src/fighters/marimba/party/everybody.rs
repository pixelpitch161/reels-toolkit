//! EVERYBODY'S TURN: the bandana goes up, it sees the little star for the first time, leaps at it and hits it with all its
//! might, and one sweet falls out. Then the enormous star comes down out of the roof. Twice it is the wrecking ball; then its
//! shadow hunts the enemy, CRACK, a mountain of sweets, silence, and forty children.
//!
//! The star itself is in `wrecker.rs`, the mountain in `heap.rs`, the children in `kids.rs`; here is when, and what the
//! bodies do.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{AP, R_BALL as R};

use super::act::{Act, Ball, EVERYBODYS_TURN, Eyes, Foe, Pose, Poses, Scene, Thing};
use super::can::{Can, On, Paper, Seen};
use super::gear::{self, hop};
use super::heap::{self, Heap};
use super::kids::{self, Kid, Run, rim};
use super::kit::{W2, lerp, pop, rnd, spring, ss};
use super::marks::{self, Paperburst};
use super::props::Bandana;
use super::standard::{last, right};
use super::wrecker::Wrecker;

/// The engine's beats: the two leaps, and when the shadow goes after the enemy.
const LEAPS: [(f64, f64); 2] = [(0.25, 1.25), (2.1, 3.1)];
const HUNTS: f64 = 6.5;
/// Seconds the bandana takes from the eyes to the forehead, or back.
const FLIPS: f64 = 0.26;
/// Seconds after the K.O. in which the last children run home.
const LASTS: f64 = 1.6;

/// A blow: when, where, how high, and whether it hit.
#[derive(Clone, Copy, Debug)]
struct Blow {
    t: f64,
    at: W2,
    hit: bool,
}

/// The one of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Everybody {
    /// When it begins; nothing of the rest is asked without it.
    t0: Option<f64>,
    beat: f64,
    /// When the picture goes on after the K.O.'s freeze, on the clock of the effects.
    over: f64,
    tik: Option<f64>,
    star: Wrecker,
    bowls: Vec<Blow>,
    crack: Option<Blow>,
    drops: Vec<f64>,
    hush: Option<f64>,
    /// The children set off, the first are there, the ring is bare.
    kids: Option<(f64, f64, f64)>,
    tramps: Vec<f64>,
    end: Option<f64>,
    heap: Heap,
    runs: Vec<Run>,
    /// The bandana goes up (or comes down again).
    flips: Vec<(f64, bool)>,
    /// The enemy in the air: from, to, which way it turns over. When it is on its feet again after the children.
    flights: Vec<(f64, f64, f64)>,
    up: Option<f64>,
}

/// What it draws, by number; from `KID` on the children.
const STAR: u32 = 0;
const LOOSE: u32 = 1;
const BACK: u32 = 2;
const FRONT: u32 = 3;
const MARKS: u32 = 4;
const CLOTH: u32 = 5;
const CLOTH_FRONT: u32 = 6;
const PRINTS: u32 = 7;
const KID: u32 = 100;

impl Everybody {
    fn beats(&self, t: f64) -> f64 {
        self.t0.map_or(-1.0, |t0| (t - t0) / self.beat.max(0.1))
    }

    /// Nobody breathes: from the last load until the first child looks over the ropes.
    fn quiet(&self, t: f64) -> f64 {
        self.hush
            .filter(|_| t < self.over)
            .map_or(0.0, |h| ss(h - 0.05, h + 0.1, t) * (1.0 - ss(h + 0.42, h + 0.6, t)))
    }

    /// Where the mountain lies: over the enemy, or where the star was.
    fn mountain(&self, p: &PictureCtx, k: usize, t: f64) -> Option<W2> {
        let c = self.crack.filter(|c| t >= c.t)?;
        Some(if c.hit {
            // (it does not follow the enemy when that is on its feet again)
            super::act::was(p, 1 - k, t.min(self.up.unwrap_or(f64::MAX) - 0.05))
        } else {
            c.at
        })
    }

    /// The children at `t`, those of the stampede that are to be seen.
    pub(super) fn children(&self, p: &PictureCtx, k: usize, t: f64) -> Vec<Kid> {
        // (after the K.O. they belong to the end)
        let Some((from, ..)) = self.kids.filter(|c| t >= c.0 && t <= self.over + 1e-6) else {
            return Vec::new();
        };
        let foe = super::act::was(p, 1 - k, t.min(self.up.unwrap_or(f64::MAX) - 0.05).max(from));
        let heap = self.mountain(p, k, t).unwrap_or(foe);
        self.runs
            .iter()
            .filter_map(|r| r.at(t, foe, heap))
            .map(|c| {
                let on = if self.crack.is_some_and(|c| c.hit) || heap != foe {
                    self.heap.height(heap, c.at, t)
                } else {
                    0.0
                };
                Kid {
                    h: c.h + on,
                    near: if on > 0.02 { 1.1 } else { 0.0 },
                    ..c
                }
            })
            .collect()
    }

    /// The Marimba's own body.
    fn own(&self, t: f64, q: Ball) -> Ball {
        let beat = self.beat;
        let b = self.beats(t);
        let mut out = q;
        let mut press = 0.028 * dmath::cos(TAU * t / beat) * (1.0 - self.quiet(t));
        for (from, to) in LEAPS {
            press += 0.2 * ss(from - 0.3, from - 0.08, b) * (1.0 - ss(from - 0.06, from + 0.06, b));
            press -= 0.2 * ss(from, from + 0.12, b) * (1.0 - ss(from + 0.35, to - 0.08, b));
            if b >= to && b < to + 1.6 {
                press += 0.26 * spring((b - to) * beat, 4.2, 7.5);
            }
        }
        // each of its three blows: all of it goes up with the mallet, and down with it
        let ways = self.star.sends().map(|(t, from)| (t, right(from)));
        for (t1, way) in self.tik.map(|t| (t, 0.4)).into_iter().chain(ways) {
            let v = (t - t1) / beat;
            press += 0.17 * ss(-0.75, -0.3, v) * (1.0 - ss(-0.24, -0.1, v));
            press -= 0.24 * ss(-0.24, -0.05, v) * (1.0 - ss(0.0, 0.06, v));
            out.turn += -0.22 * way * ss(-0.75, -0.3, v) * (1.0 - ss(-0.2, 0.0, v));
            if (0.0..2.0).contains(&v) {
                press += 0.22 * spring(t - t1, 4.5, 8.0);
                out.turn += 0.3 * way * spring(t - t1, 1.6, 6.0);
            }
        }
        if let Some(c) = self.crack.filter(|c| t > c.t + 0.12) {
            // it is beside itself with joy, and then as still as everybody
            let v = (t - c.t) / beat;
            let still = self.hush.map_or(f64::MAX, |h| h - 0.02);
            let joy = |b: f64| 0.42 * hop((2.0 * b).fract());
            if t < still {
                out.lift += joy(v);
                press += 0.12 * dmath::cos(TAU * 2.0 * v);
            } else if let Some((_, first, bare)) = self.kids.filter(|c| t > c.1 - 0.1) {
                let k = ss(first - 0.1, first + 0.05, t) * (1.0 - ss(bare, bare + 0.2, t));
                out.lift += 0.6 * k * joy(v);
                press += 0.08 * k * dmath::cos(TAU * 2.0 * v);
            }
        }
        out.press(press)
    }

    /// The enemy's.
    fn enemy(&self, t: f64, pose: &Pose, q: Ball) -> Ball {
        let mut b = q;
        let mut press = 0.0;
        for x in self.bowls.iter().filter(|x| x.hit && (0.0..0.7).contains(&(t - x.t))) {
            press -= 0.3 * spring(t - x.t, 5.0, 7.0);
        }
        if let Some(&(from, to, way)) = last(&self.flights, t, |x| x.0).filter(|x| t < x.1 + 0.3) {
            let u = ((t - from) / (to - from).max(0.05)).clamp(0.0, 1.0);
            // it is bowled over: twice round, fast at first
            b.turn += way * 2.0 * TAU * (1.0 - (1.0 - u) * (1.0 - u));
            if t < to {
                b.near = b.near.max(0.6);
            } else {
                press += 0.2 * spring(t - to, 4.5, 9.0);
            }
        }
        let flat = self.flat(t);
        match pose.foe {
            Foe::Buried | Foe::Flat => {
                if let Some(c) = self.crack.filter(|c| c.hit) {
                    press += 0.5 * spring(t - c.t, 3.6, 7.0) + 0.1 * ss(0.0, 0.1, t - c.t);
                }
                for x in self.tramps.iter().filter(|x| (0.0..0.3).contains(&(t - *x))) {
                    press += 0.16 * spring(t - x, 7.0, 13.0);
                }
                press += flat;
                // (it gathers itself before it springs up)
                if let Some(up) = self.up {
                    press += 0.05 * ss(up - 0.2, up, t) * dmath::sin(TAU * 13.0 * t);
                }
                b.near = b.near.max(0.0);
            }
            _ => {
                if let Some(age) = self.up.map(|up| t - up).filter(|a| (0.0..0.9).contains(a)) {
                    b.lift += 1.1 * hop(age / 0.34);
                    press += lerp(flat, -0.26, ss(0.0, 0.07, age)) * (1.0 - ss(0.1, 0.34, age));
                    if age > 0.34 {
                        press += 0.3 * spring(age - 0.34, 4.5, 8.0);
                    }
                }
            }
        }
        b.press(press)
    }

    /// How flat the children have trodden the enemy.
    fn flat(&self, t: f64) -> f64 {
        let n = self.tramps.iter().map(|x| ss(*x, x + 0.05, t)).sum::<f64>();
        0.72 * n / self.tramps.len().max(4) as f64
    }

    /// How far the bandana is up now, while it is on its way.
    fn flipping(&self, t: f64) -> Option<f64> {
        let &(t0, up) = last(&self.flips, t, |x| x.0).filter(|x| t < x.0 + FLIPS)?;
        let u = pop((t - t0) / FLIPS);
        Some(if up { u } else { 1.0 - u })
    }

    /// The bandana on its way.
    fn cloth(&self, s: &Scene<'_>, u: f64) -> Bandana {
        let face = s.facing(s.pose.look);
        let (a, b) = (gear::bandana(s, s.k, face, false), gear::bandana(s, s.k, face, true));
        Bandana {
            at: (lerp(a.at.0, b.at.0, u), lerp(a.at.1, b.at.1, u)),
            w: lerp(a.w, b.w, u),
            h: lerp(a.h, b.h, u),
            tilt: lerp(a.tilt, b.tilt, u) + 0.2 * dmath::sin(TAU * 0.5 * u.clamp(0.0, 1.0)),
            eyes: u < 0.25,
            ..a
        }
    }

    /// Paper that is in the air: scraps out of every blow.
    fn bursts(&self) -> Vec<Paperburst> {
        let mut all = Vec::new();
        for (i, (t, at)) in self.star.sends().enumerate() {
            all.push(Paperburst {
                t,
                at,
                h: 1.6,
                way: [0.0; 2],
                n: 12,
                fast: 1.1,
                seed: 210 + i as u64,
            });
        }
        for (i, b) in self.bowls.iter().filter(|b| b.hit).enumerate() {
            all.push(Paperburst {
                t: b.t,
                at: b.at,
                h: 0.9,
                way: [0.0; 2],
                n: 16,
                fast: 1.5,
                seed: 230 + i as u64,
            });
        }
        if let Some(c) = self.crack {
            all.push(Paperburst {
                t: c.t,
                at: c.at,
                h: 1.6,
                way: [0.0; 2],
                n: 90,
                fast: 3.4,
                seed: 250,
            });
        }
        all
    }

    /// The blows' stars, and the paper.
    fn blows(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        for b in self.bursts() {
            b.draw(on, s.cam(), s.t);
        }
        if let Some(t0) = self.tik {
            // (*tik*: the smallest one there is)
            let c = s.px([-2.75, -2.75], 2.75);
            marks::impact(on, c, 13.0, s.t - t0, 5);
        }
        for (i, (t0, _)) in self.star.sends().enumerate() {
            let age = s.t - t0;
            if (0.0..marks::STAR).contains(&age) {
                let q = s.poses.at(t0);
                let c = s.px(q.head, q.head_z);
                marks::rays(on, c, 18.0, 62.0, 9, age / marks::STAR, 31 + i as u64);
                marks::impact(on, c, 30.0, age, 41 + i as u64);
            }
        }
        for (i, b) in self.bowls.iter().filter(|b| b.hit).enumerate() {
            let c = s.px(b.at, R + 0.2);
            marks::rays(on, c, 24.0, 84.0, 11, (s.t - b.t) / 0.3, 51 + i as u64);
            marks::impact(on, c, 42.0, s.t - b.t, 61 + i as u64);
        }
        if let Some(b) = self.crack {
            let c = s.px(b.at, 1.1);
            let age = s.t - b.t;
            marks::rays(on, c, 40.0, 150.0, 16, age / 0.42, 71);
            marks::impact(on, c, 74.0, age, 81);
        }
    }

    /// One last sweet: it falls out of the star, lands on the top of the mountain, and rolls all the way down.
    fn last_sweet(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let (Some(h), Some(at)) = (self.hush, self.mountain(s.p, s.k, s.t)) else {
            return;
        };
        // (it lands on the half beat, where the sound has it)
        let lands = h + 0.5 * self.beat;
        let from = lands - 0.26;
        if s.t < from || s.t > lands + 1.1 * self.beat || s.t > self.over {
            return;
        }
        let top = 0.98;
        if s.t < lands {
            let v = (s.t - from) / (lands - from);
            heap::lay(s, on, 1, at, lerp(self.star.pours(), top + 0.25, v * v), 1.0, 5.0 * v);
            return;
        }
        let v = ((s.t - lands) / (0.95 * self.beat)).clamp(0.0, 1.0);
        let y = 1.45 * v * v.sqrt();
        let q = heap::beside(at, 0.5 * v, y);
        let h = self.heap.height(at, q, s.t) + 0.2 * (1.0 - v) + 0.22 * hop((3.0 * v).fract()) * (1.0 - v);
        heap::lay(s, on, 1, q, h, 1.0, 5.0 + 9.0 * v);
        if v > 0.96 {
            let u = (s.t - lands) / self.beat;
            marks::blob(on, s.px(q, 0.0), 2.0 + 3.0 * u, 1.5, b'c', b'W');
        }
    }

    /// Everybody in the stands looks at it: eyes open in the dark, pair by pair.
    fn stands(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let k = self.quiet(s.t);
        let (Some(h), Some(at)) = (self.hush, self.mountain(s.p, s.k, s.t)) else {
            return;
        };
        if k < 0.02 {
            return;
        }
        let to = s.px(at, 0.5);
        let corners = [rim(0, AP, AP), rim(0, -AP, AP), rim(1, AP, AP)].map(|q| s.px(q, 0.0));
        for (j, q) in s.p.scene.crowd.iter().enumerate() {
            let head: V3 = [q.p[0], q.p[1] + 0.55 * q.ht, q.p[2]];
            let far = s.cam().depth(&[head])[0];
            let r = 0.15 * s.cam().f / far;
            if far <= 0.1 || r < 1.2 {
                continue;
            }
            let c = s.cam().wp(&[head])[0];
            // (those before the lower ropes have their backs to us)
            let (a, b) = if c.0 < corners[1].0 {
                (corners[0], corners[1])
            } else {
                (corners[1], corners[2])
            };
            let edge = if (b.0 - a.0).abs() > 1.0 {
                lerp(a.1, b.1, ((c.0 - a.0) / (b.0 - a.0)).clamp(0.0, 1.0))
            } else {
                a.1
            };
            if c.1 > edge - 4.0 {
                continue;
            }
            let sd = 3000 + j as u64;
            let opens = h + 0.16 * rnd(sd, 1);
            let blinks = (s.t - opens - 0.22 - 0.1 * rnd(sd, 2)).abs() < 0.03;
            if s.t < opens || blinks || s.t > opens + 0.44 {
                continue;
            }
            let look = ((to.0 - c.0) / 90.0).clamp(-1.0, 1.0).round() as i64;
            let (x, y) = (c.0.round() as i64 + look, c.1.round() as i64);
            for dx in [-1, 1] {
                on.put(x + dx, y, [255.0, 250.0, 236.0], 1.0);
                if r > 1.9 {
                    on.put(x + dx, y - 1, [255.0, 250.0, 236.0], 1.0);
                }
            }
        }
    }

    /// The soles of forty children on the enemy.
    fn prints(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let (c, r) = s.ball(1 - s.k);
        let (sx, sy) = s.press(1 - s.k);
        let gone = self.up.map_or(0.0, |up| ss(up + 0.5, up + 1.3, s.t));
        for (i, t0) in self.tramps.iter().enumerate().filter(|x| s.t >= *x.1) {
            let sd = 4000 + 7 * i as u64;
            let a = 2.399_963 * i as f64 + 0.4;
            let d = 0.72 * r * ((i as f64 + 0.5) / 10.0).min(1.0).sqrt();
            let p = (c.0 + d * dmath::cos(a) * sx, c.1 + d * dmath::sin(a) * sy);
            let k = pop((s.t - t0) / 0.1) * (1.0 - gone);
            if k < 0.3 {
                continue;
            }
            let th = 2.4 * rnd(sd, 1) - 1.2;
            let (ux, uy) = (dmath::sin(th), -dmath::cos(th));
            let mut sole = Can::round(p, 9.0, 9.0);
            let ball = sole.ell((p.0 + 2.2 * ux * k, p.1 + 2.2 * uy * k), 2.3 * k, 2.2 * k);
            let heel = sole.ell((p.0 - 2.6 * ux * k, p.1 - 2.6 * uy * k), 1.6 * k, 1.5 * k);
            sole.fill(&ball, b'c');
            sole.fill(&heel, b'c');
            sole.outline();
            sole.lay(on);
        }
    }

    /// Whether the last of it is gone.
    fn gone(&self, t: f64) -> bool {
        self.t0.is_none_or(|t0| t < t0 - 0.05) || self.end.is_some_and(|e| t > e + 3.6)
    }
}

impl Act for Everybody {
    fn read(&mut self, e: &Event) {
        let at = || [e.f(3), e.f(4)];
        match e.kind.as_str() {
            "mbc_start" => self.t0 = Some(e.t),
            "mbc_tik" => self.tik = Some(e.t),
            "mbc_down" => self.star.down(e.t, e.f(3)),
            "mbc_star" => self.star.says(e.t, at(), e.f(5), e.i(6)),
            "mbc_send" => self.star.sent(e.t, [e.f(4), e.f(5)], [e.f(6), e.f(7)], e.f(8)),
            "mbc_bowl" => self.bowls.push(Blow {
                t: e.t,
                at: [e.f(4), e.f(5)],
                hit: e.i(6) == 1,
            }),
            "mbc_lock" => self.star.locks(e.t, at(), e.f(5)),
            "mbc_crack" => {
                self.star.cracks(e.t, at());
                self.crack = Some(Blow {
                    t: e.t,
                    at: at(),
                    hit: e.i(5) == 1,
                });
            }
            "mbc_drop" => self.drops.push(e.t),
            "mbc_hush" => {
                self.hush = Some(e.t);
                self.star.hush(e.t);
            }
            "mbc_kids" => self.kids = Some((e.t, e.f(5), e.f(6))),
            "mbc_tramp" => self.tramps.push(e.t),
            "mbc_end" => self.end = Some(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {
        self.beat = p.show.grid.beat;
        self.over = p.t_ko;
        self.star.finish(self.beat, self.t0, p.t_ko);
        for w in poses.all().windows(2) {
            match (w[0].eyes, w[1].eyes) {
                (Eyes::Blind, Eyes::Headband) => self.flips.push((w[1].t, true)),
                (Eyes::Headband, Eyes::Blind) => self.flips.push((w[1].t, false)),
                _ => {}
            }
        }
        let Some(t0) = self.t0 else {
            return;
        };
        let end = self.end.unwrap_or(f64::MAX);
        for (from, to) in poses.spells(|f| f == Foe::Flies) {
            if from >= t0 && from < end {
                let (a, b) = (super::act::was(p, 1 - k, from), super::act::was(p, 1 - k, to));
                self.flights.push((from, to, right([b[0] - a[0], b[1] - a[1]])));
            }
        }
        self.up = poses
            .spells(|f| matches!(f, Foe::Buried | Foe::Flat))
            .into_iter()
            .filter(|x| x.0 >= t0 && x.0 < end && x.1 < p.t_ko - 0.05)
            .map(|x| x.1 + 1.0 / 30.0)
            .next_back();
        // (if the K.O. comes before the children, the mountain goes without them)
        let taken = self.kids.map_or((p.t_ko + 0.1, p.t_ko + 0.9), |(_, a, b)| (a, b));
        self.heap = Heap::new(self.drops.clone(), taken);
        if let Some((t, first, bare)) = self.kids {
            self.runs = kids::stampede(t, first, bare);
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose, q: Ball) -> Option<Ball> {
        let on = pose.mode == EVERYBODYS_TURN && self.t0.is_some();
        if own {
            return on.then(|| self.own(t, q));
        }
        let springs = pose.foe == Foe::Free && self.up.is_some_and(|up| (0.0..0.9).contains(&(t - up)));
        (on || springs).then(|| self.enemy(t, pose, q))
    }

    fn takes(&self, s: &Scene<'_>, what: Thing) -> bool {
        what == Thing::Bandana && s.f.in_fight && self.flipping(s.t).is_some() && !s.pose.foe.blind()
    }

    fn eyes(&self, s: &Scene<'_>) -> Option<&'static str> {
        let b = self.beats(s.t);
        if self.gone(s.t) || s.pose.mode != EVERYBODYS_TURN {
            return None;
        }
        // (it sees it; it looks up to where the star comes from; and it cannot believe its luck)
        Some(match b {
            b if b < 0.95 => "wide",
            b if b < 1.45 => "up",
            b if b < 1.95 => "wide",
            b if b < 2.7 => "up",
            b if b < HUNTS => return None,
            b if b < 8.0 => "up",
            _ if self.quiet(s.t) > 0.5 => "wide",
            _ => return None,
        })
    }

    fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        if self.gone(s.t) {
            return;
        }
        self.stands(s, on);
        if let Some(at) = self.mountain(s.p, s.k, s.t).filter(|_| self.heap.much(s.t) > 0.02) {
            self.heap.shade(s, at, on);
        }
        self.star.floor(s, on);
        if let Some(c) = self.crack {
            marks::dust(on, s.cam(), c.at, s.t - c.t, 0.7, 20, 2.6, 91);
        }
        for (i, b) in self.bowls.iter().filter(|b| b.hit).enumerate() {
            marks::dust(on, s.cam(), b.at, s.t - b.t, 0.45, 9, 1.2, 95 + i as u64);
        }
        for (_, to) in LEAPS {
            if let Some(t0) = self.t0 {
                let t1 = t0 + to * self.beat;
                let at = s.was(s.k, t1);
                marks::dust(on, s.cam(), at, s.t - t1, 0.35, 7, 0.9, 99);
            }
        }
        let all = self.children(s.p, s.k, s.t);
        for c in &all {
            c.shade(s, on);
        }
        // (the upper ropes are drawn over those who are still behind them)
        for c in all.iter().filter(|c| c.outside()) {
            c.draw(s.p, s.cam(), on);
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        if self.gone(s.t) {
            return Vec::new();
        }
        let mut all = vec![(f64::MIN, MARKS)];
        if let Some(z) = self.star.deep(s) {
            all.push((z, STAR));
        }
        let foe = s.depth(1 - s.k);
        if let Some(at) = self.mountain(s.p, s.k, s.t).filter(|_| self.heap.much(s.t) > 0.01) {
            let z = self.heap.deep(s, at);
            let hit = self.crack.is_some_and(|c| c.hit);
            all.push((if hit { foe + 0.02 } else { z + 0.02 }, BACK));
            all.push((if hit { foe - 0.03 } else { z }, FRONT));
            all.push((z - 0.9, LOOSE));
        }
        if s.f.in_fight && self.flipping(s.t).is_some() && s.seen(s.k) {
            all.push((s.depth(s.k) + 0.01, CLOTH));
            all.push((s.depth(s.k) - 0.01, CLOTH_FRONT));
        }
        if self.tramps.first().is_some_and(|t| s.t >= *t) && s.seen(1 - s.k) && self.up.is_none_or(|u| s.t < u + 1.3) {
            all.push((foe - 0.02, PRINTS));
        }
        for c in self.children(s.p, s.k, s.t).iter().filter(|c| !c.outside()) {
            all.push((c.deep(s.cam()), KID + c.who as u32));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let foe = s.depth(1 - s.k);
        let at = self.mountain(s.p, s.k, s.t);
        let from = self.star.pours();
        match layer {
            STAR => {
                let z = self.star.deep(s).unwrap_or(f64::MAX);
                self.star.draw(s, &mut On { fr, z });
            }
            BACK | FRONT => {
                if let Some(at) = at {
                    let z = if layer == FRONT {
                        foe.min(self.heap.deep(s, at)) - 0.03
                    } else {
                        f64::MAX
                    };
                    self.heap.draw(s, at, from, layer == FRONT, &mut On { fr, z });
                }
            }
            LOOSE => {
                let on = &mut On { fr, z: f64::MAX };
                if let Some(at) = at {
                    self.heap.draw_loose(s, at, from, on);
                }
                self.last_sweet(s, on);
            }
            MARKS => {
                let on = &mut On { fr, z: f64::MAX };
                self.star.loose(s, on);
                self.blows(s, on);
            }
            CLOTH | CLOTH_FRONT => {
                let Some(u) = self.flipping(s.t) else {
                    return;
                };
                let b = self.cloth(s, u);
                let mut paper = b.paper();
                let z = if layer == CLOTH {
                    b.behind(&mut paper);
                    s.depth(s.k) + 0.01
                } else {
                    b.front(&mut paper);
                    s.depth(s.k) - 0.01
                };
                paper.outline();
                paper.lay(&mut On { fr, z });
            }
            PRINTS => self.prints(s, &mut On { fr, z: foe - 0.02 }),
            n if n >= KID => {
                let all = self.children(s.p, s.k, s.t);
                if let Some(c) = all.iter().find(|c| c.who as u32 == n - KID) {
                    let z = c.deep(s.cam());
                    c.draw(s.p, s.cam(), &mut On { fr, z });
                }
            }
            _ => {}
        }
    }

    fn front(&self, s: &Scene<'_>, on: &mut Seen<'_>) {
        if self.gone(s.t) {
            return;
        }
        if let Some(z) = self.star.deep(s) {
            on.z = z;
            self.star.draw(s, on);
        }
        let foe = s.depth(1 - s.k);
        if let Some(at) = self.mountain(s.p, s.k, s.t).filter(|_| self.heap.much(s.t) > 0.01) {
            on.z = foe.min(self.heap.deep(s, at)) - 0.03;
            self.heap.draw(s, at, self.star.pours(), true, on);
        }
        if let Some(u) = self.flipping(s.t).filter(|_| s.f.in_fight) {
            on.z = s.depth(s.k) - 0.01;
            let b = self.cloth(s, u);
            let mut paper = b.paper();
            b.front(&mut paper);
            paper.outline();
            paper.lay(on);
        }
        let near = |c: &Kid| {
            [s.me, s.foe]
                .iter()
                .any(|q| dmath::hypot(c.at[0] - q[0], c.at[1] - q[1]) < 2.2)
        };
        for c in self.children(s.p, s.k, s.t).iter().filter(|c| near(c)) {
            on.z = c.deep(s.cam());
            c.draw(s.p, s.cam(), on);
        }
    }

    fn lasts(&self) -> f64 {
        if self.t0.is_some() { LASTS } else { 0.0 }
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        // (the number would stand on the sweets)
        !own && self.crack.is_some_and(|c| c.hit && t > c.t + 0.1) && self.heap.much(t) > 0.12 && t < self.over
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mbc_tik" => Some(0.5),
            "mbc_send" => Some(1.6),
            "mbc_bowl" => Some(if e.i(6) == 1 { 3.2 } else { 1.2 }),
            "mbc_crack" => Some(5.0),
            "mbc_drop" => Some(1.0),
            "mbc_tramp" => Some(1.1),
            _ => None,
        }
    }

    fn shakes(&self, e: &Event) -> Vec<(f64, f64)> {
        match e.kind.as_str() {
            // it is down, and the ring feels it
            "mbc_down" => vec![(e.f(3), 2.6)],
            _ => Vec::new(),
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mbc_crack" => Some(1.0),
            "mbc_kids" => Some(0.8),
            _ => None,
        }
    }
}
