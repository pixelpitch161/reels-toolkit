//! TIMBER, its special when it is low: a little Christmas tree comes up in the middle of the ring with the ballerina on its
//! tip as the star, and grows with every jump. A red ribbon catches the enemy, the tree whirls round, and the enemy flies from
//! rope to rope on the ribbon until it is wound up to the trunk. Then the tree falls, very slowly at first. If the ribbon
//! catches nothing it kicks baubles. The needles lie on the floor until the fight is over.
//!
//! The tree itself is drawn in `fir.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::Phase;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, LEVEL, Night, Scene, mode};
use super::body::{Arm, Body, fourth, hoop, wide};
use super::fir::{BALLS, Fir, RIBBON, bauble, gold_star, ribbon, ribbon_bow};
use super::lay::{Board, Lay, P2, Tone, bow};
use super::pen::{self, W2, arc, deep, lerp, lerp_p, lerp2, pop, rnd, spring, ss};
use super::toe;

/// One of them.
#[derive(Clone, Debug, Default)]
struct Go {
    t0: f64,
    /// The side of the picture it falls to (1 the right one).
    side: f64,
    grows: Vec<f64>,
    /// When the ribbon is where the enemy is, whether it has it, where that is.
    catch: Option<(f64, bool, W2)>,
    ropes: Vec<(f64, W2)>,
    balls: Vec<Thrown>,
    thwack: Option<(f64, W2)>,
    lean: Option<f64>,
    /// When it is down, where its tip is then, whether the enemy is under it.
    crash: Option<(f64, W2, bool)>,
    end: f64,
}

/// A bauble on its way.
#[derive(Clone, Copy, Debug)]
struct Thrown {
    t: f64,
    to: W2,
    lands: f64,
}

/// All of them in this fight.
#[derive(Default)]
pub(super) struct Timber(Vec<Go>);

/// How tall the tree is at first and after every jump (pixels), and how many skirts it has.
const TALL: [(f64, usize); 4] = [(44.0, 2), (76.0, 3), (110.0, 4), (146.0, 5)];
/// How long it takes to get smaller again when it is over; how long it lies there bare before that when it has fallen.
const LEAVES: f64 = 0.4;
const LIES: f64 = 1.1;
/// How long its needles fly when it is down.
const BURST: f64 = 0.8;
/// How many of them stay, and how many baubles.
const NEEDLES: u64 = 110;
const LOST: u64 = 7;
const NEEDLE: [[f64; 3]; 3] = [[28.0, 108.0, 76.0], [38.0, 134.0, 86.0], [96.0, 190.0, 112.0]];

impl Go {
    fn at(&self, s: &Scene<'_>, b: f64) -> f64 {
        self.t0 + b * s.beat
    }

    fn goes(&self, s: &Scene<'_>) -> f64 {
        self.end.min(s.p.t_ko)
    }

    /// When there is nothing left of its tree.
    fn gone(&self, s: &Scene<'_>) -> f64 {
        let fell = self.crash.is_some_and(|c| c.0 <= self.goes(s));
        self.goes(s) + LEAVES + if fell { LIES } else { 0.0 }
    }

    fn catches(&self, s: &Scene<'_>) -> f64 {
        self.catch.map_or(self.at(s, 4.0), |c| c.0)
    }

    fn caught(&self) -> bool {
        self.catch.is_some_and(|c| c.1)
    }

    /// When it begins to lean, and when it is down.
    fn leans(&self, s: &Scene<'_>) -> f64 {
        self.lean.unwrap_or(self.at(s, 12.0))
    }

    fn down(&self, s: &Scene<'_>) -> f64 {
        self.crash.map_or(self.leans(s) + 2.0 * s.beat, |c| c.0)
    }

    /// From when to when it whirls.
    fn whirls(&self, s: &Scene<'_>) -> Option<(f64, f64)> {
        let first = self.ropes.first().map_or(self.at(s, 6.0), |r| r.0);
        let from = (first - 0.8 * s.beat).max(self.catches(s) + 0.3 * s.beat);
        let to = self.thwack.map_or(self.at(s, 12.0), |x| x.0);
        self.caught().then_some((from, to))
    }
}

/// The tree at one moment: where it stands, how, how far it leans.
struct Shown {
    b: Board,
    f: Fir,
    /// How big it is (it shrinks away in the end).
    k: f64,
    lean: f64,
}

impl Timber {
    /// The one that is on now, or whose tree is just going.
    fn now(&self, s: &Scene<'_>) -> Option<&Go> {
        if s.phase == Phase::Rev {
            return None;
        }
        (self.0.iter().rev())
            .find(|g| g.t0 - 0.1 <= s.t)
            .filter(|g| s.t < g.gone(s))
    }

    fn on(&self, s: &Scene<'_>) -> Option<&Go> {
        self.now(s)
            .filter(|g| s.phase == Phase::Fight && s.t < g.end && s.t >= g.t0 && s.pose.mode == mode::TIMBER)
    }

    /// The foot of the tree on the picture.
    fn foot(s: &Scene<'_>) -> P2 {
        s.px([0.0; 2], 0.0)
    }

    /// The way from the tree to the enemy on the picture at `t` (radians, clockwise from the right).
    fn way(s: &Scene<'_>, t: f64) -> f64 {
        let q = s.was(1 - s.k, t);
        dmath::atan2(q[0] + q[1], q[0] - q[1])
    }

    /// How fast that turns (radians a second).
    fn spin(s: &Scene<'_>, t: f64) -> f64 {
        let d = Timber::way(s, t + 0.02) - Timber::way(s, t - 0.02);
        (d + PI).rem_euclid(TAU).clamp(0.0, TAU) / 0.04 - PI / 0.04
    }

    fn shown(&self, g: &Go, s: &Scene<'_>) -> Shown {
        let t = if g.crash.is_some_and(|c| c.0 <= g.goes(s)) {
            s.t
        } else {
            s.t.min(g.goes(s))
        };
        let mut f = Fir::new(TALL[0].0 * pop((t - g.t0) / 0.26), TALL[0].1);
        let mut wide = 1.0;
        for (i, &at) in g.grows.iter().take(3).enumerate() {
            // it goes down in its knees, and up
            let low = ss(at - 0.13, at - 0.02, t);
            if t < at {
                f.tall *= 1.0 - 0.20 * low;
                wide += 0.16 * low;
                break;
            }
            let (tall, skirts) = TALL[i + 1];
            let u = (t - at) / 0.30;
            f.tall = lerp(0.8 * TALL[i].0, tall, pop(u));
            f.skirts = skirts;
            wide = 1.0 - 0.16 * dmath::sin(PI * u.clamp(0.0, 1.0))
                + 0.05 * spring(t - at - 0.3, 3.0, 6.0) * f64::from(u8::from(u > 1.0));
        }
        f.wide = wide;
        // it rocks to the beat; its baubles light up on it
        let beat = (t - g.t0) / s.beat;
        f.bend = 0.035 * f.tall * dmath::sin(PI * beat);
        f.lit = (1.0 - 2.4 * beat.rem_euclid(1.0)).max(0.0);
        if let Some((from, to)) = g.whirls(s) {
            let base = Timber::way(s, from);
            let wind = ss(from - 0.4 * s.beat, from, t) - ss(from, from + 0.12, t);
            f.turn = -0.7 * wind;
            if t >= from {
                f.turn = Timber::way(s, t.min(to)) - base;
                let on = ss(from, from + 0.3, t);
                if t < to {
                    f.spin = Timber::spin(s, t).clamp(-26.0, 26.0) * on;
                    f.twist = -0.022 * f.spin;
                    f.bend = -0.12 * f.tall * dmath::cos(Timber::way(s, t)) * on;
                } else {
                    // it stops dead: everything on it goes on, and comes back
                    let j = spring(t - to, 2.4, 3.4);
                    f.twist = 1.3 * j;
                    f.bend = 14.0 * j;
                }
            }
        }
        // falling: it does not want to, not yet, not yet; and then it does
        let (from, down) = (g.leans(s), g.down(s));
        let foot = Timber::foot(s);
        let flat = {
            let tip = g.crash.map_or((foot.0 + 100.0 * g.side, foot.1), |c| s.px(c.1, 0.0));
            let a = dmath::atan2(tip.0 - foot.0, foot.1 - tip.1);
            if a * g.side > 0.0 {
                a.abs().clamp(1.38, 1.66) * g.side
            } else {
                1.52 * g.side
            }
        };
        let mut lean = 0.0;
        if t >= from {
            let u = ((t - from) / (down - from).max(0.1)).clamp(0.0, 1.0);
            let creep = 0.21 * u + 0.022 * dmath::sin(3.0 * TAU * u) * (1.0 - u);
            let fall = ((u - 0.42) / 0.58).max(0.0);
            lean = flat * (creep + 0.79 * fall * fall * fall);
            f.bend -= 26.0 * g.side * ss(0.4, 0.95, u) * (1.0 - ss(0.95, 1.0, u));
        }
        let age = t - down;
        if age >= 0.0 {
            // once more off the floor, and all its needles let go
            lean = flat
                * (1.0
                    - 0.13 * (dmath::sin(PI * (age / 0.24).min(1.0))).max(0.0)
                    - 0.04 * (dmath::sin(PI * ((age - 0.24) / 0.14).clamp(0.0, 1.0))).max(0.0));
            f.leafy = 1.0 - ss(0.04, 0.26, age);
            f.lit = 0.0;
            f.bend = 0.0;
        }
        let over = (s.t - g.gone(s)) / LEAVES + 1.0;
        let k = if over > 0.0 { (1.0 - pop(over)).max(0.0) } else { 1.0 };
        Shown {
            b: Board::new(foot, k.max(0.02), lean, false),
            f,
            k,
            lean,
        }
    }

    /// Where its toe is on the picture, and how much it belongs to the tree (else to the fight's own spot).
    fn perch(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Option<(P2, f64)> {
        let t = s.t;
        let tip = x.f.tip(&x.b);
        let hop = 0.28;
        if t < g.t0 + hop {
            let u = ((t - g.t0) / hop).clamp(0.0, 1.0);
            return Some((arc(s.px(s.was(s.k, g.t0), 0.0), tip, 26.0, u), u));
        }
        let down = g.down(s);
        let off = down - 0.42 * s.beat;
        if t < off {
            return Some((tip, 1.0));
        }
        // off it in one great leap while it comes down
        let long = (g.end - off - 0.1).clamp(0.3, 1.25 * s.beat);
        let u = (t - off) / long;
        let from = {
            let mut then = Scene { t: off, ..self.copy(s) };
            then.phase = Phase::Fight;
            let y = self.shown(g, &then);
            y.f.tip(&y.b)
        };
        (u < 1.0).then(|| (arc(from, s.px(s.me, 0.0), 54.0, u), 1.0 - u))
    }

    /// The same moment, to ask about another one.
    fn copy<'a>(&self, s: &Scene<'a>) -> Scene<'a> {
        Scene {
            cam: s.cam.clone(),
            ..*s
        }
    }

    fn dancer(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Body {
        let n = s.pose.layers.max(1) as f64;
        let t = s.t;
        let mut b = Body::stand(n);
        b.stand.peg = 5.0;
        if t < g.t0 + 0.28 {
            let u = (t - g.t0) / 0.28;
            let mut b = Body::mix(&Body::plie(n), &b, pop(u));
            b.tutu.droop = lerp(9.0, -9.0, u);
            return b;
        }
        for &at in &g.grows {
            // it goes along with every jump, its skirt a moment late
            let low = ss(at - 0.13, at - 0.02, t) * (1.0 - ss(at, at + 0.1, t));
            b = Body::mix(&b, &Body::plie(n), 0.75 * low);
            if t >= at {
                let j = spring(t - at, 2.8, 6.0);
                b.tutu.droop += 13.0 * j;
                b.up += 5.0 * j.min(0.0);
                let u = 1.0 - ss(at + 0.12, at + 0.42, t);
                b.arms = mix_arms(&b.arms, &wide(-26.0), u);
            }
        }
        let catches = g.catches(s);
        // there!
        let point = ss(catches - 0.35 * s.beat, catches - 0.1 * s.beat, t);
        if point > 0.0 {
            let x = if s.px(s.foe, 0.0).0 >= Timber::foot(s).0 {
                1.0
            } else {
                -1.0
            };
            let mut to = [
                Arm::new((-22.0, -8.0), (-40.0, -16.0), (-52.0, -26.0)),
                Arm::new((22.0, -8.0), (42.0, 2.0), (62.0, 14.0)),
            ];
            if x < 0.0 {
                let m = |p: P2| (-p.0, p.1);
                let flip = |a: Arm| Arm::new(m(a.from), m(a.by), m(a.hand));
                to = [flip(to[1]), flip(to[0])];
            }
            b.arms = mix_arms(&b.arms, &to, pop(point));
            b.bend = 0.12 * x * point;
        }
        if let Some((from, to)) = g.whirls(s)
            && t >= from
        {
            let on = pop((t - from) / 0.2);
            let w = Timber::way(s, t.min(to));
            let (c, si) = (dmath::cos(w), dmath::sin(w));
            let stop = ss(to, to + 0.16, t);
            b.bend *= 1.0 - on.min(1.0);
            if stop < 1.0 {
                b.reach((74.0 * c, 46.0 + 13.0 * si), w, on * (1.0 - stop));
                b.arms = mix_arms(&fourth(if c >= 0.0 { 1.0 } else { -1.0 }), &wide(-20.0), stop);
            }
            b.tutu.turn = 1.5 * w;
            if t >= to {
                let j = spring(t - to, 2.6, 4.0);
                b.lean = 0.16 * j;
                b.tutu.roll = -0.2 * j;
                b.arms = wide(-20.0 + 14.0 * j);
            }
        }
        // a kick for every bauble
        for k in g.balls.iter().filter(|k| (k.t - 0.16..k.t + 0.3).contains(&t)) {
            let to = s.px(k.to, 0.0);
            let w = dmath::atan2(0.35, if to.0 >= Timber::foot(s).0 { 1.0 } else { -1.0 });
            let out = ss(k.t - 0.05, k.t, t) * (1.0 - ss(k.t + 0.12, k.t + 0.3, t));
            b.reach((78.0 * dmath::cos(w), 40.0), w, out);
            b.lean = -0.1 * dmath::cos(w).signum() * out;
            b.arms = mix_arms(&hoop(), &wide(-14.0), out);
        }
        let (leans, down) = (g.leans(s), g.down(s));
        if t >= leans + 0.2 {
            let off = down - 0.42 * s.beat;
            if t < off {
                // it keeps itself upright on it as long as it can
                let u = ss(leans + 0.2, off, t);
                let w = dmath::sin(TAU * 2.6 * (t - leans));
                b.lean = -0.35 * x.lean + 0.05 * w * u;
                let (a, c) = (wide(-14.0 + 16.0 * u * w), wide(-14.0 - 16.0 * u * w));
                b.arms = [a[0], c[1]];
                b.tutu.roll = 0.12 * w * u;
                return b;
            }
            let long = (g.end - off - 0.1).clamp(0.3, 1.25 * s.beat);
            let u = (t - off) / long;
            let to = if s.px(s.me, 0.0).0 >= Timber::foot(s).0 + 90.0 * g.side {
                1.0
            } else {
                -1.0
            };
            if u < 1.0 {
                let mut fly = Body::leap(n, to);
                fly.lean = to * lerp(-0.2, 0.14, u);
                fly.tutu.droop = lerp(-13.0, 10.0, ss(0.4, 1.0, u));
                let b = Body::mix(&Body::plie(n), &fly, pop(u / 0.3));
                return Body::mix(&b, &Body::plie(n), ss(0.8, 1.0, u));
            }
            // down, and a hand for the tree
            let age = t - off - long;
            let mut b = Body::mix(&Body::plie(n), &Body::stand(n), pop(age / 0.22));
            b.arms = wide(-18.0);
            return Body::mix(&b, &toe::walk(s), ss(g.end - 0.16, g.end, t));
        }
        b
    }

    /// The ribbon now: its points from the tree to its end, whether the end is on the far side of the tree.
    fn ribbon(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Option<(Vec<P2>, bool)> {
        let (at, has, place) = g.catch?;
        let t = s.t;
        let shoots = at - 0.32 * s.beat;
        let until = if has { g.leans(s) } else { at + 0.9 * s.beat };
        if s.phase != Phase::Fight || t < shoots || t >= until {
            return None;
        }
        let waist = x.f.bark(&x.b, 0.36);
        let foe = s.foe_px();
        let r = s.foe_r();
        if t < at || !has {
            // out it shoots, in waves; if there is nothing it falls down
            let goal = if has { foe } else { s.px(place, 0.5) };
            let u = ((t - shoots) / (at - shoots).max(0.05)).min(1.0);
            let e = 1.0 - (1.0 - u) * (1.0 - u);
            let fall = ((t - at) / (0.9 * s.beat)).clamp(0.0, 1.0);
            let p = (0..=22)
                .map(|i| {
                    let v = f64::from(i) / 22.0;
                    let q = lerp_p(waist, goal, v * e);
                    let wave = 13.0 * (1.0 - 0.7 * e) * dmath::sin(9.0 * v - 26.0 * (t - shoots));
                    let sag = fall * fall * 46.0 * v.min(1.0);
                    (q.0, (q.1 + wave * v + sag).min(goal.1.max(q.1) + 24.0))
                })
                .collect();
            let far = goal.1 < Timber::foot(s).1 - 20.0;
            return Some((p, far));
        }
        // from the side of the tree the enemy is on, and it hangs back while it flies
        let w = Timber::way(s, t);
        let side = if foe.0 >= waist.0 { 1.0 } else { -1.0 };
        let half = 0.62 * x.f.half() * dmath::cos(w).abs();
        let from = (waist.0 + side * half, waist.1 + 5.0 * dmath::sin(w));
        let d = pen::dist(from, foe).max(1.0);
        let end = lerp_p(foe, from, (0.92 * r / d).min(1.0));
        let v = Timber::spin(s, t).clamp(-20.0, 20.0);
        let taut = ss(g.catches(s), g.catches(s) + 0.2, t);
        let m = (
            0.5 * (from.0 + end.0) + 1.1 * v * dmath::sin(w),
            0.5 * (from.1 + end.1) - 0.8 * v * dmath::cos(w) + 13.0 * (1.0 - taut),
        );
        // (it is satin: it never hangs quite still)
        let p = (bow(from, m, end, 16).into_iter().enumerate())
            .map(|(i, q)| {
                let a = dmath::sin(PI * i as f64 / 16.0);
                (q.0, q.1 + 2.6 * a * dmath::sin(0.9 * i as f64 - 21.0 * t))
            })
            .collect();
        Some((p, Timber::behind(s)))
    }

    /// Whether the enemy is on the far side of the tree.
    fn behind(s: &Scene<'_>) -> bool {
        s.px(s.foe, 0.0).1 < Timber::foot(s).1 - 4.0
    }

    /// The ribbon round the enemy: one turn round its ball with a bow on top; round the trunk with it, when it is wound up.
    fn tied(&self, g: &Go, s: &Scene<'_>) -> Option<Lay> {
        let (at, has, _) = g.catch?;
        let gone = g.leans(s) + 1.25 * s.beat;
        if !has || s.phase != Phase::Fight || s.t < at || s.t >= gone {
            return None;
        }
        let mut l = Lay::new();
        let (c, r) = (s.foe_px(), s.foe_r() + 7.0);
        let k = pop((s.t - at) / 0.2) * (1.0 - ss(gone - 0.16, gone, s.t));
        if k < 0.1 {
            return None;
        }
        let b = Board::new(c, k * r / 29.0, 0.0, false);
        l.cut(&b, RIBBON, |q| {
            let p: Vec<(P2, f64)> = (0..=14)
                .map(|i| {
                    let a = PI * f64::from(i) / 14.0;
                    ((29.5 * dmath::cos(a), -9.0 + 9.0 * dmath::sin(a)), 6.0)
                })
                .collect();
            q.tube(&p);
        });
        let sway = 0.25 * dmath::sin(TAU * 1.7 * s.t);
        ribbon_bow(&mut l, b.at((0.0, 0.5)), sway, 1.05 * b.k);
        Some(l)
    }

    /// The ribbon wound round the tree and the enemy.
    fn wound(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Option<Lay> {
        let (at, _) = g.thwack?;
        let gone = g.leans(s) + 1.1 * s.beat;
        if s.phase != Phase::Fight || s.t < at || s.t >= gone {
            return None;
        }
        let mut l = Lay::new();
        let k = pop((s.t - at) / 0.1) * (1.0 - ss(gone - 0.15, gone, s.t));
        for (i, u) in [0.18, 0.30, 0.42].into_iter().enumerate() {
            let c = x.f.bark(&x.b, u);
            let half = x.f.half() * (1.0 - 0.95 * u) * k;
            let p: Vec<P2> = (0..=16)
                .map(|j| {
                    let a = PI * f64::from(j) / 16.0;
                    (
                        c.0 + half * dmath::cos(a),
                        c.1 + 11.0 * dmath::sin(a) + 4.0 * dmath::cos(a) * if i % 2 == 0 { 1.0 } else { -1.0 },
                    )
                })
                .collect();
            ribbon(&mut l, &p, 5.0);
        }
        Some(l)
    }

    /// What it leaves on the floor for the rest of the fight: needles, a few baubles. `age`: since it has been down.
    fn litter(g: &Go, s: &Scene<'_>, arr: &mut Img<f32>, flying: bool) {
        let Some((at, tip, _)) = g.crash else { return };
        let age = s.t - at;
        if age < 0.0 || s.phase == Phase::Rev {
            return;
        }
        let gone = 1.0 - ss(1.2, 1.7, s.t - s.p.t_ko);
        if gone <= 0.0 {
            return;
        }
        let far = pen::dist((0.0, 0.0), (tip[0], tip[1])).max(1.0);
        let d = [tip[0] / far, tip[1] / far];
        let seed = 9000 + (at * 10.0) as u64;
        // where thing `i` ends up: beside the way the tree has fallen, more where it was wide
        let lies = |i: u64, wide: f64| -> W2 {
            let u = rnd(seed + i, 1);
            let v = (2.0 * rnd(seed + i, 2) - 1.0) * wide * (1.25 - 0.6 * u);
            let q = [
                d[0] * 4.0 * u - d[1] * v + 0.3 * (rnd(seed + i, 3) - 0.5),
                d[1] * 4.0 * u + d[0] * v,
            ];
            q.map(|c| c.clamp(-2.85, 2.85))
        };
        for i in 0..NEEDLES {
            let long = BURST * (0.5 + 0.5 * rnd(seed + i, 4));
            let u = age / long;
            if (u < 1.0) != flying {
                continue;
            }
            let q = lies(i, 1.9);
            let from = lerp2([d[0] * 4.0 * rnd(seed + i, 1), d[1] * 4.0 * rnd(seed + i, 1)], q, 0.25);
            let v = u.min(1.0);
            let e = 1.0 - (1.0 - v) * (1.0 - v);
            let c = s.px(lerp2(from, q, e), 0.0);
            let c = (c.0, c.1 - 4.0 * (30.0 + 46.0 * rnd(seed + i, 5)) * v * (1.0 - v));
            let a = TAU * rnd(seed + i, 6) + 11.0 * (1.0 - v);
            let r = 2.7 * gone;
            let (p, q) = (pen::polar(c, a, -r), pen::polar(c, a, r));
            if flying {
                pen::line(arr, p, q, 3.0, pen::INK, 0.9);
            }
            pen::line(arr, p, q, 1.5, NEEDLE[(i % 3) as usize], 1.0);
        }
        let mut l = Lay::new();
        for i in 0..LOST {
            let long = 0.55 + 0.25 * rnd(seed + i, 7);
            let u = age / long;
            if (u < 1.0) != flying {
                continue;
            }
            let q = lies(200 + i, 1.7);
            let from = [d[0] * 0.5 * i as f64, d[1] * 0.5 * i as f64];
            // it flies, hops, and rolls to where it stays
            let roll = ss(long, long + 0.6, age);
            let near = lerp2(from, q, 0.82);
            let c = s.px(
                if u < 1.0 {
                    lerp2(from, near, u)
                } else {
                    lerp2(near, q, roll)
                },
                0.1,
            );
            let hop = if u < 1.0 {
                150.0 * u * (1.0 - u)
            } else {
                11.0 * dmath::sin(PI * ((age - long) / 0.2).min(1.0)).max(0.0)
            };
            let r = 5.6 * gone;
            if !flying {
                pen::shadow(arr, (c.0 + 1.5, c.1 + 0.8 * r), 1.1 * r, 0.45 * r, 0.42);
            }
            bauble(&mut l, (c.0, c.1 - hop), r, i as usize, 3.0 * roll + i as f64);
        }
        l.on(arr, 1.0);
    }

    /// The baubles it has kicked, and what becomes of them.
    fn kicked(&self, g: &Go, s: &Scene<'_>, arr: &mut Img<f32>) {
        let mut l = Lay::new();
        for (i, k) in g.balls.iter().enumerate() {
            let u = (s.t - k.t) / (k.lands - k.t).max(0.05);
            let to = s.px(k.to, 0.3);
            if (0.0..1.0).contains(&u) {
                let foot = Timber::foot(s);
                let side = if to.0 >= foot.0 { 1.0 } else { -1.0 };
                let from = (foot.0 + 70.0 * side, foot.1 - TALL[3].0 - 26.0);
                let c = arc(from, to, 30.0, u);
                for j in 1..4 {
                    // a trail of glitter
                    let v = u - 0.05 * f64::from(j);
                    if v > 0.0 {
                        let q = arc(from, to, 30.0, v);
                        l.cut(&Board::new(q, 1.0, 0.0, false), Tone::flat([255, 240, 170]), |c| {
                            c.disc((0.0, 0.0), 3.2 - 0.8 * f64::from(j));
                        });
                    }
                }
                bauble(&mut l, c, 10.0, i, 9.0 * u);
            }
            let age = s.t - k.lands;
            if (0.0..0.4).contains(&age) {
                let v = age / 0.4;
                let [col, dark] = BALLS[i % 4];
                toe::burst(arr, to, 30.0, age / 0.09, 40 + i as u64, [255.0, 244.0, 196.0]);
                for j in 0..8 {
                    let a = TAU * (f64::from(j) + 0.5 * rnd(i as u64, u64::from(j as u32))) / 8.0;
                    let far = 8.0 + 34.0 * (1.0 - (1.0 - v) * (1.0 - v));
                    let q = (
                        to.0 + far * dmath::cos(a),
                        to.1 + 0.7 * far * dmath::sin(a) + 26.0 * v * v,
                    );
                    let b = Board::new(q, 1.0 - 0.8 * v, a + 6.0 * v, false);
                    l.cut(&b, Tone::new(col, dark), |c| {
                        c.poly(&[(-5.0, -3.0), (5.0, -1.0), (-1.0, 5.0)]);
                    });
                }
            }
        }
        l.on(arr, 1.0);
    }

    /// The shadow under the tree, and the one that grows where it will come down.
    fn shadows(s: &Scene<'_>, x: &Shown, arr: &mut Img<f32>) {
        let foot = Timber::foot(s);
        let up = dmath::cos(x.lean).abs();
        let half = 0.8 * x.f.half() * x.k;
        pen::shadow(
            arr,
            (foot.0, foot.1 + 2.0),
            half * lerp(0.4, 1.0, up),
            0.36 * half,
            0.45,
        );
        let lies = 1.0 - up;
        if lies > 0.03 && x.f.leafy > 0.05 {
            let c = (foot.0 + 0.5 * x.f.tall * dmath::sin(x.lean), foot.1 + 6.0);
            pen::shadow(
                arr,
                c,
                0.55 * x.f.tall * dmath::sin(x.lean).abs(),
                0.42 * half * x.f.leafy.max(0.2),
                0.45 * lies,
            );
        }
    }

    /// The flashes of its blows.
    fn flashes(&self, g: &Go, s: &Scene<'_>, x: &Shown, arr: &mut Img<f32>) {
        const PALE: [f64; 3] = [255.0, 244.0, 196.0];
        for (i, &(at, q)) in g.ropes.iter().enumerate() {
            let u = (s.t - at) / 0.2;
            if (0.0..1.0).contains(&u) {
                let c = s.px([1.12 * q[0], 1.12 * q[1]], 0.6);
                toe::burst(arr, c, 24.0, u / 0.45, 500 + i as u64, PALE);
                pen::star(arr, c, 18.0, 40.0, 8, u, 520 + i as u64, PALE);
            }
        }
        if let Some((at, q)) = g.thwack {
            let u = (s.t - at) / 0.26;
            if (0.0..1.0).contains(&u) {
                let c = s.px(q, 0.9);
                toe::burst(arr, c, 48.0, u / 0.42, 560, PALE);
                pen::star(arr, c, 34.0, 86.0, 13, u, 561, PALE);
            }
        }
        if let Some((at, _, under)) = g.crash {
            let u = (s.t - at) / 0.3;
            if (0.0..1.0).contains(&u) {
                let c = x.f.bark(&Board::new(x.b.c, 1.0, x.lean, false), 0.72);
                pen::star(arr, c, 40.0, 112.0, 15, u, 571, PALE);
                if under {
                    toe::burst(arr, c, 52.0, u / 0.35, 570, PALE);
                }
            }
        }
    }
}

fn mix_arms(a: &[Arm; 2], b: &[Arm; 2], u: f64) -> [Arm; 2] {
    std::array::from_fn(|i| {
        Arm::new(
            lerp_p(a[i].from, b[i].from, u),
            lerp_p(a[i].by, b[i].by, u),
            lerp_p(a[i].hand, b[i].hand, u),
        )
    })
}

impl Act for Timber {
    fn read(&mut self, e: &Event) {
        if e.kind == "bct_start" {
            self.0.push(Go {
                t0: if e.f(3) > 0.0 { e.f(3) } else { e.t },
                side: if e.f(4) < 0.0 { -1.0 } else { 1.0 },
                end: f64::MAX,
                ..Go::default()
            });
            return;
        }
        let Some(g) = self.0.last_mut() else { return };
        match e.kind.as_str() {
            "bct_wait" => {
                // (what has grown stays grown)
                if g.grows.is_empty() && e.f(3) > g.t0 {
                    g.t0 = e.f(3);
                }
            }
            "bct_grow" => g.grows.push(e.t),
            "bct_catch" => g.catch = Some((e.t, e.i(3) == 1, [e.f(4), e.f(5)])),
            "bct_rope" => g.ropes.push((e.t, [e.f(4), e.f(5)])),
            "bct_bauble" => g.balls.push(Thrown {
                t: e.t,
                to: [e.f(6), e.f(7)],
                lands: e.f(8).max(e.t + 0.1),
            }),
            "bct_thwack" => g.thwack = Some((e.t, [e.f(3), e.f(4)])),
            "bct_lean" => {
                g.lean = Some(e.t);
                if e.f(3) != 0.0 {
                    g.side = e.f(3).signum();
                }
            }
            "bct_crash" => g.crash = Some((e.t, [e.f(3), e.f(4)], e.i(5) == 1)),
            "bct_end" => g.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        let next: Vec<f64> = self.0.iter().skip(1).map(|g| g.t0).chain([f64::MAX]).collect();
        for (g, n) in self.0.iter_mut().zip(next) {
            g.end = g.end.min(n).min(g.t0 + 24.0 * p.show.grid.beat);
        }
    }

    fn stage(&self, s: &mut Scene<'_>) {
        let Some(g) = self.on(s) else { return };
        let x = self.shown(g, s);
        if let Some((c, on)) = self.perch(g, s, &x) {
            let z = deep(&s.cam, s.me, 0.0);
            s.toe_at(c, lerp(z.min(LEVEL), LEVEL - 0.6, on));
            s.aloft = true;
        }
    }

    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        let g = self.on(s)?;
        Some(Some(self.dancer(g, s, &self.shown(g, s))))
    }

    fn ball(&self, s: &Scene<'_>, own: bool) -> Option<Ball> {
        let g = self.on(s)?;
        let t = s.t;
        if own {
            return s.aloft.then(|| Ball {
                near: 0.8,
                ..Ball::up(s.pose.me_z)
            });
        }
        if let Some((at, _, true)) = g.crash
            && t >= at
        {
            // flat under it; then it draws a breath and is round again
            let up = g.end - 0.24;
            let j = spring(t - at, 5.0, 9.0);
            let u = pop((t - up) / 0.24);
            let mut b = Ball::up(0.0).squash(lerp(1.75 + 0.2 * j, 1.0, u), lerp(0.38 - 0.08 * j, 1.0, u));
            b.scale = if u > 0.7 { 1.0 } else { 0.94 };
            return Some(b);
        }
        let (from, to) = g.whirls(s)?;
        if t < g.catches(s) {
            return None;
        }
        let mut b = Ball::up(s.pose.foe_z);
        // caught: a jerk
        let j = 0.2 * spring(t - g.catches(s), 4.5, 7.0);
        (b.sx, b.sy) = (1.0 - j, 1.0 + j);
        if t >= from && t < to {
            // off the floor, the bow end first
            let up = ss(from, from + 0.2, t) * (1.0 - ss(to - 0.1, to, t));
            b.lift = b.lift.max(0.35 * up);
            b.turn = 0.25 * dmath::sin(Timber::way(s, t)) * up;
        }
        if let Some(r) = g.ropes.iter().rev().find(|r| r.0 <= t) {
            let k = 0.26 * spring(t - r.0, 4.0, 11.0);
            // (into the rope: thin that way, long along it; the ropes run aslant, so half of each)
            b.sx = 1.0 - k;
            b.sy = 1.0 + 0.6 * k;
        }
        if t >= to {
            let k = 0.4 * spring(t - to, 4.0, 7.0);
            (b.sx, b.sy) = (1.0 - k, 1.0 + 0.7 * k);
            // it does not know where it is
            let w = ss(to + 0.3, to + 0.6, t);
            b.turn = 0.2 * w * dmath::sin(TAU * 1.4 * (t - to));
        }
        Some(b)
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        if s.phase != Phase::Rev && self.0.iter().any(|g| g.t0 <= s.t) {
            out.push((f64::MAX, 0));
            out.push((f64::MIN, 1));
        }
        let Some(g) = self.now(s) else { return out };
        let mid = deep(&s.cam, [0.0; 2], R);
        let lies = g.crash.is_some_and(|c| s.t >= c.0 - 0.12);
        let over = s.t >= g.goes(s) && lies;
        out.push((
            if over {
                f64::MAX
            } else if lies {
                mid - 1.2
            } else {
                mid
            },
            2,
        ));
        if s.phase != Phase::Fight {
            return out;
        }
        let x = self.shown(g, s);
        if let Some((_, far)) = self.ribbon(g, s, &x) {
            out.push((if far { mid + 0.02 } else { mid - 0.1 }, 3));
        }
        let q = [s.foe[0] + s.foe_ball.off[0], s.foe[1] + s.foe_ball.off[1]];
        let ball = deep(&s.cam, q, R + s.foe_ball.lift) - s.foe_ball.near;
        out.push((ball - 0.06, 4));
        if g.thwack.is_some_and(|h| s.t >= h.0) && !lies {
            out.push((mid - 0.05, 5));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        match layer {
            0 => {
                for g in &self.0 {
                    Timber::litter(g, s, arr, false);
                }
            }
            1 => {
                for g in &self.0 {
                    Timber::litter(g, s, arr, true);
                }
            }
            _ => {}
        }
        let Some(g) = self.now(s) else { return };
        let x = self.shown(g, s);
        let mut l = Lay::new();
        match layer {
            0 => {
                Timber::shadows(s, &x, arr);
                for (i, &at) in g.grows.iter().chain([&g.t0]).enumerate() {
                    pen::dust_ring(
                        arr,
                        &s.cam,
                        [0.0; 2],
                        s.t - at,
                        0.45,
                        9 + 2 * i,
                        0.8 + 0.3 * i as f64,
                        600 + 31 * i as u64,
                    );
                }
                if let Some((at, tip, _)) = g.crash {
                    for i in 0..5 {
                        let q = lerp2([0.0; 2], tip, f64::from(i) / 4.0);
                        pen::dust_ring(arr, &s.cam, q, s.t - at, 0.55, 7, 1.5, 700 + 31 * i as u64);
                    }
                }
            }
            1 => {
                self.flashes(g, s, &x, arr);
                self.kicked(g, s, arr);
                // the star that was on it until the ballerina came
                let u = (s.t - g.t0 - 0.1) / 0.85;
                if (0.0..1.0).contains(&u) {
                    let foot = Timber::foot(s);
                    let from = (foot.0, foot.1 - 50.0);
                    let c = arc(from, (foot.0 - 120.0 * g.side, foot.1 + 26.0), 90.0, u);
                    gold_star(&mut l, c, -14.0 * u * g.side, 11.0 * (1.0 - ss(0.85, 1.0, u)));
                }
            }
            2 => x.f.draw(&mut l, &x.b),
            3 => {
                if let Some((p, _)) = self.ribbon(g, s, &x) {
                    ribbon(&mut l, &p, 5.4);
                }
            }
            4 => {
                if let Some(t) = self.tied(g, s) {
                    l = t;
                }
            }
            _ => {
                if let Some(t) = self.wound(g, s, &x) {
                    l = t;
                }
            }
        }
        l.on(arr, 1.0);
    }

    fn covers(&self, s: &Scene<'_>) -> Vec<Lay> {
        let Some(g) = self.on(s) else { return Vec::new() };
        let mut out: Vec<Lay> = self.tied(g, s).into_iter().collect();
        if Timber::behind(s) || g.crash.is_some_and(|c| s.t >= c.0) {
            let x = self.shown(g, s);
            let mut l = Lay::new();
            x.f.draw(&mut l, &x.b);
            out.push(l);
        }
        out
    }

    fn hides_hp(&self, s: &Scene<'_>, own: bool) -> bool {
        let Some(g) = self.on(s).filter(|_| !own && Timber::behind(s)) else {
            return false;
        };
        let x = self.shown(g, s);
        (s.foe_px().0 - Timber::foot(s).0).abs() < 0.75 * x.f.half() && s.foe_px().1 > x.f.tip(&x.b).1
    }

    fn bright(&self, s: &Scene<'_>) -> Vec<Lay> {
        let Some(g) = self.now(s) else { return Vec::new() };
        let x = self.shown(g, s);
        let mut l = Lay::new();
        x.f.draw(&mut l, &x.b);
        if let Some((p, _)) = self.ribbon(g, s, &x) {
            ribbon(&mut l, &p, 5.4);
        }
        vec![l].into_iter().chain(self.tied(g, s)).collect()
    }

    /// One spot on the tree, and the hall in the dark.
    fn night(&self, s: &Scene<'_>) -> Option<Night> {
        let g = self.now(s)?;
        let x = self.shown(g, s);
        let foot = Timber::foot(s);
        let dark = ss(g.t0, g.t0 + 0.3, s.t) * (1.0 - ss(g.goes(s) - 0.1, g.goes(s) + 0.35, s.t));
        let u = (x.f.tall / TALL[3].0).clamp(0.0, 1.2);
        let lies = dmath::sin(x.lean);
        Some(Night {
            dark,
            at: (foot.0 + 62.0 * lies, foot.1 + 4.0),
            wide: (lerp(74.0, 116.0, u) + 40.0 * lies.abs(), lerp(38.0, 62.0, u)),
        })
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bct_grow" => Some(0.6 + 0.4 * e.f(3)),
            "bct_rope" => Some(0.7),
            "bct_thwack" => Some(1.8),
            "bct_crash" => Some(3.0),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bct_rope" => Some(0.8),
            "bct_crash" => Some(1.4),
            _ => None,
        }
    }

    fn rope_give(&self, _p: &PictureCtx, side: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        for r in self.0.iter().flat_map(|g| &g.ropes) {
            toe::bump(r.1, t - r.0, 0.5, side, y, u, disp);
        }
    }

    fn crowd_up(&self, t: f64) -> f64 {
        (self.0.iter())
            .filter_map(|g| g.crash)
            .map(|c| ss(c.0, c.0 + 0.12, t) * (1.0 - ss(c.0 + 0.7, c.0 + 1.3, t)))
            .fold(0.0, f64::max)
    }
}
