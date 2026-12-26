//! The club of SLEEPWALK: with every hop of the sleeper more yarn is wound on it, and it goes back a notch further; then
//! nothing moves; then it comes round. FLAT is a baseball swing, GOLF has its two waggles beside the sleeper, NAIL a tender pat
//! on the head and a long way up. And the fourth way, on its own head.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::img::Img;

use super::super::act::Scene;
use super::super::draw::{
    INK, P2, RING, WOOL, WOOL_SHADE, arc, cane, fill, lerp, lerp_p, line, oval, polar, pop, px, spring, ss, yarn,
};
use super::super::hands::{HEAD, Hands, THICK};
use super::lane::{Lane, Swing};

/// The club's head when all the yarn is on: as big as a ball.
pub(super) const GROWN: f64 = 22.0;
/// How far from the Vibraphone's middle it is held then.
const LONG: f64 = 63.0;
/// How far back it is wound at the end, from the way to the enemy (radians).
const BACK: f64 = 2.62;
/// Seconds the club comes round in, and stays on what it has hit.
const DOWN: f64 = 0.085;
const HOLD: f64 = 0.045;

/// The club at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Club {
    pub(super) head: P2,
    pub(super) r: f64,
    pub(super) roll: f64,
    /// Its head squashed across and down.
    pub(super) k: P2,
    /// In front of everything, not over its back.
    pub(super) front: bool,
}

/// The way from angle `a` to `b`, `u` of it, the short way round.
fn turn(a: f64, b: f64, u: f64) -> f64 {
    a + ((b - a + PI).rem_euclid(TAU) - PI) * u
}

impl Lane {
    /// The way to the enemy on the picture (radians).
    pub(super) fn aim(&self) -> f64 {
        dmath::atan2(0.78 * (self.u[0] + self.u[1]), self.u[0] - self.u[1])
    }

    /// Which way round the club is wound: to the side where it stands higher on the picture, or nearer to the middle.
    fn hand(&self) -> f64 {
        let post = [self.b0[0] - 1.55 * self.u[0], self.b0[1] - 1.55 * self.u[1]];
        let x = post[0] - post[1];
        let score = |hand: f64| {
            let th = self.aim() + hand * BACK;
            dmath::sin(th) + 0.1 * x * dmath::cos(th)
        };
        if score(1.0) <= score(-1.0) { 1.0 } else { -1.0 }
    }

    /// On which side of the way to the enemy the second mallet stands, while the enemy is near: 1 or -1, as its angle grows or
    /// shrinks. Where it is anyway, or, if the enemy comes from up there, where the club is not.
    pub(super) fn rest_side(&self) -> f64 {
        let aim = self.aim();
        let f = dmath::cos(aim);
        let rest = -PI / 2.0 - 0.3 * f + 0.36 * (4.0 * f).clamp(-1.0, 1.0);
        let d = (rest - aim + PI).rem_euclid(TAU) - PI;
        if d.abs() > 0.9 { d.signum() } else { -self.hand() }
    }

    /// When the club is over: hit, or something broke the walk off.
    fn swung(&self) -> f64 {
        self.smack.map_or(f64::MAX, |s| s.t)
    }

    fn broken_off(&self) -> f64 {
        let ko = if self.smack.is_some() { None } else { self.ko };
        [self.wake, self.off, ko].into_iter().flatten().fold(f64::MAX, f64::min)
    }

    /// How much of its yarn is on at `t`: a share for every hop, wound on in a moment.
    pub(super) fn wound(&self, t: f64) -> f64 {
        let hops = self.caught.map_or(1, |c| c.hops).max(1) as f64;
        let end = self.broken_off();
        self.steps
            .iter()
            .filter(|&&(at, _)| at <= end)
            .map(|&(at, _)| pop((t - at) / 0.16) / hops)
            .sum()
    }

    /// The club at `t`, from the first hop until it is back over the shoulder; `None`: it is only carried.
    pub(super) fn club(&self, s: &Scene<'_>) -> Option<Club> {
        let c = self.caught?;
        let (t, b) = (s.t, self.beat);
        if t < c.t || t >= self.club_back() {
            return None;
        }
        let me = s.me_px();
        let carried = Hands::stroll(s).club?.head;
        let rest = dmath::atan2(carried.1 - me.1, carried.0 - me.0);
        let rest_l = dmath::hypot(carried.0 - me.0, carried.1 - me.1);
        let (aim, hand) = (self.aim(), self.hand());
        let hit = self.swung();
        let end = self.broken_off();
        // the wind-up: a notch a hop
        let on = self.wound(t.min(end));
        let r = lerp(HEAD, GROWN, on);
        let back = aim + hand * BACK;
        let wound = |on: f64| {
            let th = turn(rest, back, on);
            polar(me, th, lerp(rest_l, LONG, on))
        };
        let roll = 0.4 + 2.4 * on;
        let held = Club {
            head: wound(on),
            r,
            roll,
            k: (1.0, 1.0),
            front: false,
        };
        let home = |from: Club, u: f64| {
            let u = u.clamp(0.0, 1.0);
            let a = dmath::atan2(from.head.1 - me.1, from.head.0 - me.0);
            let l = dmath::hypot(from.head.0 - me.0, from.head.1 - me.1);
            let w = ss(0.0, 1.0, u);
            Club {
                head: polar(me, turn(a, rest, w), lerp(l, rest_l, w)),
                r: lerp(from.r, HEAD, w),
                roll: from.roll - 2.4 * w,
                k: (1.0, 1.0),
                front: false,
            }
        };
        if end < hit {
            if t < end {
                return Some(held);
            }
            if let (Some(wake), Some(bonk)) = (self.wake, self.bonk.or(self.wake.map(|w| w + 0.5 * b))) {
                return Some(self.on_itself(s, held, wake, bonk, home));
            }
            return Some(home(held, (t - end) / (0.6 * b)));
        }
        // where the sleeper stands, or is flying from
        let e = px(s.cam(), self.b0, bf_picture::scene::R_BALL);
        let ax = (dmath::cos(aim), 0.8 * dmath::sin(aim));
        let ts = if hit < f64::MAX { hit } else { c.ts };
        let bend = |k: f64| (1.0 - k * ax.0.abs(), 1.0 - k * (1.0 - ax.0.abs()));
        // round the Vibraphone on its near side, from angle `a` to the point `q`, `v` of the way
        let round = |a: P2, q: P2, v: f64| {
            let (ta, tq) = (
                dmath::atan2(a.1 - me.1, a.0 - me.0),
                dmath::atan2(q.1 - me.1, q.0 - me.0),
            );
            let go = (hand * (tq - ta)).rem_euclid(TAU);
            let (la, lq) = (
                dmath::hypot(a.0 - me.0, a.1 - me.1),
                dmath::hypot(q.0 - me.0, q.1 - me.1),
            );
            polar(me, ta + hand * go * v, lerp(la, lq, v))
        };
        let after = |q: P2, far: f64, long: f64| {
            let tq = dmath::atan2(q.1 - me.1, q.0 - me.0);
            let lq = dmath::hypot(q.0 - me.0, q.1 - me.1);
            let v = ((t - ts - HOLD) / 0.2).clamp(0.0, 1.0);
            let v = 1.0 - (1.0 - v) * (1.0 - v) * (1.0 - v);
            polar(me, tq + hand * far * v, lerp(lq, long, v))
        };
        let down = ((t - (ts - DOWN)) / DOWN).clamp(0.0, 1.0);
        let down = down * down * (1.7 - 0.7 * down);
        let lost = 1.0 - 0.12 * ss(ts, ts + 0.1, t);
        let finish = |head: P2, squash: f64, flat: P2| {
            let mut c = Club {
                head,
                r: GROWN * lost,
                roll: 2.8 + 3.0 * ss(ts - DOWN, ts + 0.25, t),
                k: (lerp(1.0, flat.0, squash), lerp(1.0, flat.1, squash)),
                // (until its smear has gone)
                front: t < ts + 0.34,
            };
            let done = self.slam.or(self.ko).unwrap_or(ts + b).min(ts + 1.3 * b);
            if t > done {
                c = home(c, (t - done) / (0.8 * b));
            }
            c
        };
        let give = 1.0 - ss(ts + HOLD, ts + HOLD + 0.1, t);
        match c.swing {
            Swing::Flat => {
                let q = (e.0 - 19.0 * ax.0, e.1 - 19.0 * ax.1 + 5.0);
                if t < ts - DOWN {
                    return Some(held);
                }
                if t < ts {
                    return Some(Club {
                        head: round(wound(1.0), q, down),
                        front: true,
                        ..held
                    });
                }
                Some(finish(after(q, 2.0, LONG), give, bend(0.32)))
            }
            Swing::Golf => {
                // it lays the club down beside the sleeper: tk, tk; and through, from underneath
                // (low between the two balls, or at the side of one that stands above or below: off both their numbers)
                let flat = ax.0.abs();
                let side = dmath::cos(aim + hand * BACK).signum();
                let by = (e.0 - 25.0 * ax.0 + side * 47.0 * (1.0 - flat), e.1 + 6.0 + 36.0 * flat);
                let q = (e.0 - 14.0 * ax.0, e.1 + 17.0 - 10.0 * ax.1.min(0.0));
                let (lay, laid, off) = (ts - 0.98 * b, ts - 0.78 * b, ts - 0.3 * b);
                if t < lay {
                    return Some(held);
                }
                if t < laid {
                    return Some(Club {
                        head: lerp_p(wound(1.0), by, ss(lay, laid, t)),
                        front: t > lerp(lay, laid, 0.35),
                        ..held
                    });
                }
                if t < off {
                    let v = (t - laid) / (off - laid);
                    let w = 11.0 * dmath::sin(2.0 * TAU * v).max(-0.25);
                    let tk = if dmath::sin(2.0 * TAU * v) < 0.0 { 0.07 } else { 0.0 };
                    return Some(Club {
                        head: (by.0 - w * ax.0, by.1 - w * ax.1 - 0.3 * w.max(0.0)),
                        roll: held.roll - 0.03 * w,
                        k: (1.0 - tk, 1.0 + tk),
                        front: true,
                        ..held
                    });
                }
                if t < ts - DOWN {
                    let v = ss(off, ts - DOWN - 0.02, t);
                    return Some(Club {
                        head: round(wound(1.0), by, 1.0 - v),
                        front: true,
                        ..held
                    });
                }
                if t < ts {
                    return Some(Club {
                        head: round(wound(1.0), q, down),
                        front: true,
                        ..held
                    });
                }
                Some(finish(after(q, 2.35, LONG + 4.0), give, (1.12, 0.72)))
            }
            Swing::Nail => {
                let top = e.1 - s.ball_r(self.b0) - RING;
                let pat = (e.0 - 3.0 * ax.0, top - 14.0 - GROWN);
                let high = (e.0 - 16.0 * ax.0, top - 88.0);
                let floor = e.1 + s.ball_r(self.b0);
                let flat = (e.0, floor - 13.0 - 0.72 * GROWN);
                let (go, tok, up) = (ts - 0.98 * b, ts - 0.76 * b, ts - 0.28 * b);
                if t < go {
                    return Some(held);
                }
                if t < tok {
                    return Some(Club {
                        head: arc(wound(1.0), pat, 16.0, ss(go, tok, t)),
                        front: true,
                        ..held
                    });
                }
                if t < ts - 0.06 {
                    // tok, and up it goes; there it waits
                    let press = 4.0 * dmath::sin(PI * ((t - tok) / (0.18 * b)).clamp(0.0, 1.0));
                    let v = ss(tok + 0.18 * b, up, t);
                    return Some(Club {
                        head: (lerp(pat.0, high.0, v), lerp(pat.1 + press, high.1, v)),
                        k: (1.0 + 0.02 * press, 1.0 - 0.03 * press),
                        front: true,
                        ..held
                    });
                }
                if t < ts {
                    let v = (t - (ts - 0.06)) / 0.06;
                    return Some(Club {
                        head: lerp_p(high, flat, v * v),
                        k: (0.92, 1.12),
                        front: true,
                        ..held
                    });
                }
                // it stays on, then it is lifted, and there is the pancake
                let (lift, over) = (ts + 0.42 * b, ts + 1.0 * b);
                let mut c = Club {
                    head: (flat.0, flat.1 - 3.0 * spring(t - ts, 5.0, 9.0).min(0.0).abs()),
                    r: GROWN * lost,
                    roll: 2.8,
                    k: (1.0 + 0.24 * give.max(0.35), 1.0 - 0.28 * give.max(0.35)),
                    front: true,
                };
                if t > lift {
                    let u = ss(lift, over, t);
                    let shoulder = polar(me, aim + hand * 1.7, LONG);
                    c.head = arc(flat, shoulder, 26.0, u);
                    c.k = (lerp(c.k.0, 1.0, u), lerp(c.k.1, 1.0, u));
                    c.front = u < 0.8;
                }
                if t > over {
                    c = home(c, (t - over) / b);
                }
                Some(c)
            }
        }
    }

    /// When the club is back over the shoulder.
    pub(super) fn club_back(&self) -> f64 {
        let b = self.beat;
        match (self.smack, self.caught) {
            (Some(hit), Some(c)) if c.swing == Swing::Nail => hit.t + 2.0 * b,
            (Some(hit), _) => self.slam.or(self.ko).unwrap_or(hit.t + b).min(hit.t + 1.3 * b) + 0.8 * b,
            _ => match (self.wake, self.bonk) {
                (Some(_), Some(k)) => k + 1.5 * b,
                (Some(w), None) => w + b,
                _ => self.off.or(self.ko).unwrap_or(f64::MAX) + 0.6 * b,
            },
        }
    }

    /// The sleeper has woken under the raised club: the Vibraphone looks up at it. Then it comes down where it is.
    fn on_itself(&self, s: &Scene<'_>, held: Club, wake: f64, bonk: f64, home: impl Fn(Club, f64) -> Club) -> Club {
        let (t, b) = (s.t, self.beat);
        let me = s.me_px();
        let top = me.1 - s.ball_r(s.me) - RING;
        let high = (me.0 + 3.0, top - held.r - 30.0);
        let on = (me.0, top - 0.62 * held.r + 7.0);
        let fall = bonk - 0.07;
        if t < fall {
            // up over its own head, and there it hangs a moment, a little unsure
            let u = ss(wake, wake + 0.55 * (bonk - wake), t);
            let sway = 2.0 * dmath::sin(TAU * (t - wake) / 0.16) * u;
            let p = arc(held.head, high, 8.0, u);
            return Club {
                head: (p.0 + sway, p.1),
                front: true,
                ..held
            };
        }
        if t < bonk {
            let v = (t - fall) / (bonk - fall);
            return Club {
                head: lerp_p(high, on, v * v),
                k: (0.94, 1.1),
                front: true,
                ..held
            };
        }
        // it bounces off, drops to the side and lies there while its owner sleeps
        let age = (t - bonk) / b;
        let side = if held.head.0 <= me.0 { -1.0 } else { 1.0 };
        let floor = (
            me.0 + side * (s.ball_r(s.me) + RING + 0.6 * held.r + 4.0),
            me.1 + s.ball_r(s.me) - 0.5 * held.r,
        );
        let u = ((age - 0.1) / 0.45).clamp(0.0, 1.0);
        let give = 1.0 - ss(0.1, 0.3, age);
        let lies = Club {
            head: arc(on, floor, 24.0, u),
            r: lerp(held.r, 0.6 * held.r + 0.4 * HEAD, ss(0.0, 1.0, age)),
            roll: held.roll + side * 2.0 * u,
            k: (1.0 + 0.24 * give, 1.0 - 0.3 * give),
            front: true,
        };
        if age < 1.0 {
            return lies;
        }
        home(lies, (age - 1.0) / 0.5)
    }

    /// The club over everything, and the wind it makes.
    pub(super) fn draw_club(&self, s: &Scene<'_>, arr: &mut Img<f32>, c: &Club) {
        let me = s.me_px();
        let d = dmath::hypot(c.head.0 - me.0, c.head.1 - me.1).max(1.0);
        let grip = lerp_p(me, c.head, ((s.ball_r(s.me) + 2.0) / d).min(0.85));
        cane(arr, grip, c.head, lerp(THICK, 6.0, (c.r - HEAD) / (GROWN - HEAD)), 1.0);
        yarn(arr, c.head, c.r, c.roll, c.k, 1.0);
    }

    /// Where its head has just been: a smear of wool that tapers off behind it, as a draughtsman draws a fast thing.
    pub(super) fn draw_whoosh(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(hit) = self.smack else { return };
        if !(hit.t - DOWN..hit.t + 0.3).contains(&s.t) {
            return;
        }
        // (the same club a little earlier, and earlier)
        const N: usize = 16;
        let mut way: Vec<(P2, f64)> = Vec::with_capacity(N + 1);
        for i in (0..=N).rev() {
            let mut then = Scene { ..*s };
            then.t = (s.t - 0.085 * i as f64 / N as f64).max(hit.t - DOWN);
            let Some(c) = self.club(&then) else { continue };
            if way
                .last()
                .is_none_or(|l| dmath::hypot(l.0.0 - c.head.0, l.0.1 - c.head.1) > 1.5)
            {
                way.push((c.head, c.r));
            }
        }
        let n = way.len();
        if n < 3 {
            return;
        }
        // its two edges, `k` of the head wide where the head is and nothing at the other end
        let rib = |i: usize, k: f64| -> [P2; 2] {
            let (a, b) = (way[i.saturating_sub(1)].0, way[(i + 1).min(n - 1)].0);
            let d = dmath::hypot(b.0 - a.0, b.1 - a.1).max(0.01);
            let q = (-(b.1 - a.1) / d, (b.0 - a.0) / d);
            let v = i as f64 / (n - 1) as f64;
            let w = k * way[i].1 * v * (1.6 - 0.6 * v);
            let c = way[i].0;
            [(c.0 + q.0 * w, c.1 + q.1 * w), (c.0 - q.0 * w, c.1 - q.1 * w)]
        };
        let band = |arr: &mut Img<f32>, k: f64, go: &dyn Fn(&mut Img<f32>, &[P2; 4])| {
            for i in 1..n {
                let (a, b) = (rib(i - 1, k), rib(i, k));
                go(arr, &[a[0], b[0], b[1], a[1]]);
            }
        };
        band(arr, 0.94, &|arr, q| {
            line(arr, q[0], q[1], 2.6, INK, 1.0);
            line(arr, q[3], q[2], 2.6, INK, 1.0);
        });
        band(arr, 0.94, &|arr, q| fill(arr, q, WOOL_SHADE, 1.0));
        band(arr, 0.62, &|arr, q| fill(arr, q, WOOL, 1.0));
    }

    /// The yarn as it is wound on: two loose ends that whip round the head after every hop.
    pub(super) fn draw_winding(&self, s: &Scene<'_>, arr: &mut Img<f32>, c: &Club) {
        let Some(&(at, _)) = self.steps.iter().rev().find(|v| v.0 <= s.t) else {
            return;
        };
        let age = (s.t - at) / 0.3;
        if age >= 1.0 || s.t >= self.broken_off() {
            return;
        }
        let r = c.r + 9.0 * (1.0 - age) + 1.0;
        for arm in 0..2 {
            let a0 = 9.0 * age + PI * f64::from(arm);
            let mut last: Option<P2> = None;
            for i in 0..=8 {
                let v = f64::from(i) / 8.0;
                let p = polar(c.head, a0 + 1.7 * v, r - (r - c.r) * v);
                if let Some(q) = last {
                    line(arr, q, p, 4.0 - 2.0 * age, INK, 1.0);
                    line(arr, q, p, 2.0, WOOL, 1.0);
                }
                last = Some(p);
            }
            let p = polar(c.head, a0, r);
            oval(arr, p, 2.5, 2.5, INK, 1.0);
            oval(arr, p, 1.5, 1.5, WOOL_SHADE, 1.0);
        }
    }
}
