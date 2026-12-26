//! The end of a fight, drawn. It won: the fruit it has aimed at all fight long is its at last. It takes a bite, the worm
//! takes a bite, the worm shows the white flag, it takes a bite, and there is nothing left of the worm's house. It lost: its bow springs straight and is a cello's bow
//! again, its hat falls on the floor, the fruit rolls over and plops down on the hat, and then the arrow comes down out of
//! the sky and hits the fruit. The board counts it.
//!
//! Every time in here is in seconds from the end of the K.O.'s freeze. A tail that is short is played faster.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_core::show::HITSTOP;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;

use super::act::{Act, Ball, Fruit, Hands, Hat, Scene};
use super::kit::{Arrow, Bow, EDGE, Put, STD, Tip, dirp, lerp_a, quiver, sprite};
use super::pen::{
    P2, W2, arc, dist, dust_ring, lerp, lerp_p, pop, put, px, rnd, round, shadow, spring, ss, star, word,
};
use super::shot::{SAID, Shots, draw_fruit, draw_hat, sweat};

/// How far beside the ball the fruit is put down to be eaten (pixels), how large its worm is.
const BESIDE: f64 = 66.0;
const WORM: f64 = 0.56;
/// The fruit it eats has reached it, and the first bite; the hat of a Cello that lost is down.
const SERVED: f64 = 2.06;
const HAT_DOWN: f64 = 0.95;

/// A fruit as something to eat: its sprite, how large that is on somebody's head and on the plate, how far over its foot its
/// middle is, how large it rolls, its flesh (at the bite, at the skin) and how thick that is; what the three bites take away
/// (from its foot, for somebody who eats from the left: circles, and their radius).
struct Food {
    name: &'static str,
    k: [f64; 2],
    mid: f64,
    wide: f64,
    flesh: [V3; 2],
    thick: f64,
    bites: [&'static [(f64, f64, f64)]; 3],
    /// What is left of it, if that is a sprite of its own.
    rest: Option<&'static str>,
}

static FOOD: [Food; 3] = [
    Food {
        name: "APPLE_60",
        k: [0.75, 1.15],
        mid: 26.0,
        wide: 27.0,
        flesh: [[255.0, 246.0, 208.0], [232.0, 208.0, 144.0]],
        thick: 5.5,
        bites: [
            &[(-27.0, -31.0, 14.0)],
            &[(-19.0, -48.0, 14.0), (-25.0, -14.0, 9.0)],
            &[],
        ],
        rest: Some("CORE_40"),
    },
    Food {
        name: "PINEAPPLE_38",
        k: [1.0, 1.1],
        mid: 24.0,
        wide: 22.0,
        flesh: [[255.0, 238.0, 134.0], [240.0, 196.0, 72.0]],
        thick: 5.0,
        bites: [
            &[(-20.0, -28.0, 13.0)],
            &[(-19.0, -9.0, 11.0), (-17.0, -43.0, 8.0)],
            &[(21.0, -28.0, 14.0), (20.0, -10.0, 12.0), (18.0, -43.0, 8.0)],
        ],
        rest: None,
    },
    Food {
        name: "WATERMELON_84",
        k: [1.0, 0.94],
        mid: 32.0,
        wide: 38.0,
        flesh: [[255.0, 104.0, 112.0], [232.0, 246.0, 200.0]],
        thick: 9.0,
        bites: [
            &[(-41.0, -36.0, 18.0)],
            &[(-24.0, -58.0, 19.0)],
            &[(0.0, -56.0, 40.0), (26.0, -44.0, 19.0)],
        ],
        rest: None,
    },
];

/// A fruit in the picture: which, its foot, its turn, its size, how many bites are gone, how far it is over the floor.
#[derive(Clone, Copy, Debug)]
struct Meal {
    kind: usize,
    foot: P2,
    th: f64,
    k: P2,
    gone: usize,
    over: f64,
}

/// How it ends.
#[derive(Clone, Debug, Default)]
pub(super) struct Finale {
    won: bool,
    /// When the freeze is over; from then until the loser is put together again, and until both glide home.
    hs: f64,
    again: f64,
    glide: f64,
    /// Where it was at the K.O., and its enemy.
    me: W2,
    foe: W2,
    /// Which side of it the fruit is put down on: 1 the right one.
    side: f64,
    /// The three bites (the second is left out when there is no time for it), when it sees that all of it is gone, the white flag.
    bites: Vec<f64>,
    oops: f64,
    flag: f64,
    /// It lost: the fruit leaves the winner's head, is on the hat, the arrow is in it, the worm gives up.
    leaves: f64,
    plops: f64,
    falls: f64,
    yields: f64,
}

/// The time of the arrow that comes down at the end of a fight it lost, from the end of the freeze.
fn falls(room: f64) -> f64 {
    1.0 + 2.9 * squeeze(room, 5.6)
}

/// How fast the end is played when it has `room` seconds and wants `wants`: 1 at its own pace.
fn squeeze(room: f64, wants: f64) -> f64 {
    ((room - 1.9) / (wants - 1.9)).clamp(0.25, 1.0)
}

/// What the end does to the board (when on the moves' clock, fruit hit, arrows shot): the arrow that comes down in a fight it
/// lost counts, and the next round starts at nothing.
pub(super) fn board(p: &PictureCtx, k: usize, hits: i64, tries: i64) -> Vec<(f64, i64, i64)> {
    if !p.t_ko.is_finite() {
        return Vec::new();
    }
    let g = &p.show.grid;
    let mut v = Vec::new();
    if p.win != k {
        v.push((
            p.t_hs - HITSTOP + falls(g.t_reassemble - p.t_hs) + 0.12,
            hits + 1,
            tries + 1,
        ));
    }
    v.push((g.t_glide - HITSTOP + 0.2, 0, 0));
    v
}

impl Act for Finale {
    fn read(&mut self, _e: &Event) {}

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        let g = &p.show.grid;
        self.won = p.win == k;
        self.hs = if p.t_ko.is_finite() { p.t_hs } else { f64::MAX };
        self.again = g.t_reassemble - self.hs;
        self.glide = g.t_glide - self.hs;
        self.me = p.p_ko[k];
        self.foe = p.p_ko[1 - k];
        self.side = if self.foe[0] - self.foe[1] < 0.0 { -1.0 } else { 1.0 };
        let q = squeeze(self.glide - 0.3, 8.9);
        let at = |x: f64| 2.0 + (x - 2.0) * q;
        self.bites = [2.75, 4.1, 5.5].iter().map(|&x| at(x)).collect();
        if q < 0.55 {
            self.bites.remove(1);
        }
        self.oops = at(6.5);
        self.flag = at(7.2);
        let q = squeeze(self.again, 5.6);
        let at = |x: f64| 1.0 + (x - 1.0) * q;
        self.leaves = at(1.45);
        self.plops = at(2.95);
        self.falls = falls(self.again);
        self.yields = at(4.7);
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        if self.age(s.f.t).is_some_and(|a| a < self.glide) {
            return vec![(f64::MAX, 0)];
        }
        Vec::new()
    }

    /// The shadows and the dust.
    fn draw(&self, s: &Scene<'_>, _layer: u32, arr: &mut Img<f32>) {
        let Some(age) = self.age(s.f.t) else {
            return;
        };
        if self.won {
            let c = self.plate(s);
            let on = ss(SERVED - 0.3, SERVED, age) * (1.0 - ss(self.glide - 0.25, self.glide, age));
            shadow(arr, (c.0, c.1 + 1.0), 30.0 * on, 11.0 * on, 0.4);
            dust_ring(arr, s.cam(), self.foe, age - 0.46, 0.36, 8, 0.9, 7710);
            let at = [0.5_f64.sqrt() * 1.45 * self.side, -(0.5_f64.sqrt()) * 1.45 * self.side];
            dust_ring(arr, s.cam(), at, age - SERVED, 0.36, 8, 0.9, 7730);
            return;
        }
        let c = px(s.cam(), self.lies(), 0.0);
        let on = ss(0.3, HAT_DOWN, age) * (1.0 - ss(self.again, self.again + 0.5, age));
        shadow(arr, (c.0, c.1 + 2.0), 32.0 * on, 12.0 * on, 0.42);
        dust_ring(arr, s.cam(), self.lies(), age - HAT_DOWN, 0.36, 7, 0.8, 7810);
        dust_ring(arr, s.cam(), self.lies(), age - self.plops, 0.36, 8, 1.0, 7830);
        dust_ring(arr, s.cam(), self.lies(), age - self.falls, 0.42, 11, 1.4, 7850);
    }
}

impl Finale {
    /// Seconds since the freeze was over, if it is.
    pub(super) fn age(&self, t: f64) -> Option<f64> {
        (t >= self.hs).then_some(t - self.hs)
    }

    /// Whether its things lie about without a ball: it lost, and it is not put together again yet.
    pub(super) fn strewn(&self, t: f64) -> bool {
        !self.won && self.age(t).is_some_and(|a| a < self.glide - 0.12)
    }

    /// Where the fruit is put down.
    fn plate(&self, s: &Scene<'_>) -> P2 {
        let c = px(s.cam(), [0.0; 2], 0.0);
        (c.0 + self.side * BESIDE, c.1 + 10.0)
    }

    /// Where the hat of a Cello that lost comes down: beside the winner in the middle, so that the fruit on it stands in
    /// nobody's face, and not at the back, where the arrow in it would stand in the captions.
    fn lies(&self) -> W2 {
        let h = 0.5_f64.sqrt();
        let (across, down) = ((self.me[0] - self.me[1]) * h, (self.me[0] + self.me[1]) * h);
        let side = if across.abs() < 0.3 {
            -self.side
        } else {
            across.signum()
        };
        let (across, down) = (side * across.abs().clamp(1.8, 2.2), down.clamp(-0.4, 0.8));
        [(across + down) * h, (down - across) * h]
    }

    /// How many bites are gone, and how long ago the last one was.
    fn bitten(&self, age: f64) -> (usize, f64) {
        let n = self.bites.partition_point(|&b| b <= age);
        let since = n.checked_sub(1).map_or(-1.0, |i| age - self.bites[i]);
        // (the last bite is always the third)
        (if n == self.bites.len() { 3 } else { n }, since)
    }

    /// How its ball moves in the end, beyond where the fight's tail has it.
    pub(super) fn ball(&self, t: f64, own: bool) -> Option<Ball> {
        let age = self.age(t).filter(|_| own && self.won)?;
        let mut ball = Ball::up(0.0);
        let mut go = 0.0;
        for &b in &self.bites {
            let u = age - b;
            if (-0.45..0.0).contains(&u) {
                // back, and at it
                let back = ss(-0.45, -0.16, u);
                let on = ((u + 0.1) / 0.1).clamp(0.0, 1.0);
                go += lerp(-0.3 * back, 0.7, on * on);
                let q = 0.12 * back * (1.0 - on);
                ball = ball.squash(1.0 - q + 0.16 * on, 1.0 + q - 0.12 * on);
            } else if (0.0..0.6).contains(&u) {
                go += 0.7 * dmath::exp(-9.0 * u) * dmath::cos(9.0 * u);
                let q = 0.16 * spring(u, 4.0, 8.0);
                ball = ball.squash(1.0 + q, 1.0 - q);
            }
        }
        let (n, since) = self.bitten(age);
        // it chews; at the end it swallows, and thinks
        let until = if n == 3 { self.oops - 0.62 } else { f64::MAX };
        if n > 0 && since > 0.3 && age < until && age < self.bites[(n - 1).min(self.bites.len() - 1)] + 1.6 {
            let q = 0.1 * dmath::sin(TAU * 2.9 * (since - 0.3)).abs();
            ball = ball.squash(ball.sx + 0.8 * q, ball.sy - q);
        }
        if n == 3 {
            let q = 0.16 * spring(age - until, 2.6, 7.0) + 0.1 * spring(age - self.flag, 4.0, 8.0);
            ball = ball.squash(ball.sx - q, ball.sy + q);
        }
        let r = go * 0.5_f64.sqrt() * self.side;
        ball.off = [r, -r];
        Some(ball)
    }

    /// What it holds: `was` is what it held at the K.O., `then` that moment, `kind` the fruit on the enemy's head.
    pub(super) fn holds(&self, s: &Scene<'_>, then: &Scene<'_>, was: Hands, kind: i64) -> Hands {
        let back = Shots::walk(s);
        let Some(age) = self.age(s.f.t) else {
            return back;
        };
        if self.strewn(s.f.t) {
            return self.lost(s, age, was, back, kind);
        }
        let mut h = back;
        if let Some(hat) = &mut h.hat {
            hat.feather = !self.won || age > self.glide || was.hat.is_some_and(|w| w.feather);
        }
        if !self.won {
            return h;
        }
        // it puts away what it holds
        let u = ss(0.05, 0.5, age);
        let (a, b) = (then.me_px(), s.me_px());
        let along = |q: P2| (q.0 + b.0 - a.0, q.1 + b.1 - a.1);
        if u < 1.0 {
            if let (Some((from, _)), Some((to, _))) = (was.bow, h.bow) {
                h.bow = Some((stow(&from, &to, along(from.grip), u), false));
            }
            if let (Some((from, over)), Some((to, _))) = (was.arrow, h.arrow) {
                let mut arrow = to;
                // (one that stuck in the enemy comes home by itself)
                let tip = if over { from.tip } else { along(from.tip) };
                arrow.tip = arc(tip, to.tip, if over { 60.0 } else { 0.0 }, u);
                arrow.alpha = lerp_a(from.alpha, to.alpha, u);
                arrow.len = lerp(from.len, to.len, u);
                arrow.u = lerp(from.u, to.u, u);
                h.arrow = Some((arrow, over && u < 0.85));
            }
        }
        if let Some(hat) = &mut h.hat {
            if let Some(from) = was.hat {
                hat.at = lerp_p(along(from.at), hat.at, u);
                hat.th = lerp(from.th, hat.th, u);
                if u < 0.5 {
                    hat.left = from.left;
                }
            }
            if age > 1.2 && age < self.glide {
                hat.left = self.side < 0.0;
            }
            // it sits on whatever the ball does
            if let Some(ball) = self.ball(s.f.t, true) {
                hat.at.1 += 2.0 * s.ball_r(s.me) * (1.0 - ball.sy);
                hat.th += 0.5 * (1.0 - ball.sx) * self.side;
            }
            for (at, up) in self
                .bites
                .iter()
                .map(|&b| (b, 9.0))
                .chain([(self.oops, 15.0), (self.flag, 17.0)])
            {
                let v = (age - at) / 0.3;
                if (0.0..1.0).contains(&v) {
                    hat.at.1 -= up * dmath::sin(PI * v);
                    hat.th -= 0.02 * up * self.side * dmath::sin(PI * v);
                }
            }
        }
        h
    }

    /// How it lies about when it has lost.
    fn lost(&self, s: &Scene<'_>, age: f64, was: Hands, back: Hands, kind: i64) -> Hands {
        let floor = px(s.cam(), self.lies(), 0.0);
        let home = {
            let u = ((age - self.again) / (self.glide - 0.12 - self.again).max(1e-3)).clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let way = if floor.0 < 180.0 { -1.0 } else { 1.0 };
        let bounce = |at: f64, up: f64| {
            let u = (age - at) / 0.24;
            if (0.0..1.0).contains(&u) {
                up * 4.0 * u * (1.0 - u)
            } else {
                0.0
            }
        };
        let hat = was.hat.zip(back.hat).map(|(from, to)| {
            let u = (age / HAT_DOWN).clamp(0.0, 1.0);
            let mut at = arc(from.at, floor, 104.0, u);
            at.1 -= bounce(HAT_DOWN, 12.0) + bounce(self.falls, 8.0);
            let mut th = lerp_a(from.th, 0.0, u) + way * TAU * u;
            if u >= 1.0 {
                th = 0.24 * way * spring(age - HAT_DOWN, 2.6, 5.0);
            }
            // the fruit has sat down on it
            let flat = 0.3 * ss(self.plops, self.plops + 0.06, age) * (1.0 - home);
            let q = 0.2 * spring(age - self.plops - 0.06, 4.0, 8.0) * f64::from(u8::from(age > self.plops + 0.06))
                + 0.24 * spring(age - self.falls, 4.0, 8.0)
                + 0.2 * spring(age - HAT_DOWN, 4.0, 10.0);
            Hat {
                at: arc(at, to.at, 46.0, home),
                th: th + way * TAU * home,
                left: if home > 0.5 { to.left } else { from.left },
                feather: from.feather || home > 0.5,
                k: (1.0 + 0.4 * flat + 0.5 * q, 1.0 - flat - q),
            }
        });
        let bow = was.bow.zip(back.bow).map(|((from, _), (to, _))| {
            // the hair is off: the stick springs straight, and it is a cello's bow again
            let long = from.long() / 180.0;
            let u = (age / 0.82).clamp(0.0, 1.0);
            let at = (floor.0 - way * 6.0, floor.1 + 15.0);
            let mut grip = arc(from.grip, at, 74.0, u);
            grip.1 -= bounce(0.82, 9.0);
            let lying = PI / 2.0 + 0.1 * way;
            let mut b = Bow::new(&STD, grip, lerp_a(from.alpha, lying, u) + way * TAU * u, 0.0);
            b.k = lerp(long, 0.66, ss(0.0, 0.6, age));
            b.phi = Some(-0.1 + 0.62 * spring(age, 5.0, 6.0) + 0.12 * spring(age - 0.82, 7.0, 9.0));
            b.snapped = Some(age);
            if home > 0.0 {
                b.grip = arc(grip, to.grip, 60.0, home);
                b.alpha = lerp_a(lying, to.alpha, home) + way * TAU * home;
                b.k = lerp(0.66, to.k, home);
                if home > 0.55 {
                    b.snapped = None;
                }
            }
            (b, false)
        });
        let arrow = was.arrow.zip(back.arrow).and_then(|((from, _), (to, _))| {
            if age < 0.34 {
                // thrown up with everything else
                let u = age / 0.34;
                let mut a = from;
                a.head = Tip::Steel;
                a.bend = 0.0;
                a.alpha = lerp_a(from.alpha, -PI / 2.0, (2.5 * u).min(1.0));
                a.tip = (from.tip.0 + way * 14.0 * u, from.tip.1 - 700.0 * u * u);
                return Some((a, true));
            }
            let u = 1.0 - (self.falls - age) / 0.13;
            if u < 0.0 {
                return None;
            }
            let hat = hat?;
            // (deep enough to be stuck in it, and as long as there is room for under the captions)
            let (up, long) = [(40.0, 78.0), (82.0, 58.0), (68.0, 64.0), (34.0, 78.0)][kind.clamp(0, 3) as usize];
            let goal = (hat.at.0 + 1.0, hat.at.1 - up);
            let mut a = Arrow::new(
                (goal.0, goal.1 - 460.0 * (1.0 - u.min(1.0))),
                PI / 2.0 + 0.06 * way,
                long,
            );
            if u >= 1.0 {
                a.head = Tip::In;
                a.bend = quiver(age - self.falls, false);
            }
            if home > 0.0 {
                a.head = Tip::Steel;
                a.tip = arc(a.tip, to.tip, 40.0, home);
                a.alpha = lerp_a(a.alpha, to.alpha, home);
                a.len = lerp(long, to.len, home);
            }
            Some((a, true))
        });
        Hands { bow, arrow, hat }
    }

    /// Over everything: the fruit (`was`: the one on the enemy's head at the K.O.), whoever eats it, and the worm.
    pub(super) fn over(&self, s: &Scene<'_>, h: &Hands, was: Option<Fruit>, arr: &mut Img<f32>) {
        let Some(age) = self.age(s.f.t) else {
            return;
        };
        if age >= self.glide {
            // the next round: an apple, on the same head
            let from = if self.won { 0.35 } else { -1.0 };
            let u = ((age - self.glide - from) / 0.3).clamp(0.0, 1.0);
            if u > 0.0 {
                let head = Shots::head(s);
                let q = 0.35 * spring(age - self.glide - from - 0.3, 4.0, 9.0);
                draw_fruit(
                    arr,
                    &Fruit {
                        kind: 0,
                        at: (head.0, head.1 - 74.0 * (1.0 - u * u)),
                        th: 0.0,
                        k: (pop(2.0 * u) * (1.0 + 0.7 * q), pop(2.0 * u) * (1.0 - q)),
                        over: None,
                    },
                );
            }
            return;
        }
        if self.won {
            self.feast(s, h, was, age, arr);
        } else {
            self.fool(s, h, was, age, arr);
        }
    }

    /// The fruit's way from the enemy's head to the plate.
    fn served(&self, s: &Scene<'_>, was: Option<Fruit>, age: f64) -> Option<Meal> {
        let plate = self.plate(s);
        let mut m = Meal {
            kind: 0,
            foot: plate,
            th: 0.0,
            k: (0.0, 0.0),
            gone: 0,
            over: 0.0,
        };
        let Some(was) = was.filter(|f| (0..3).contains(&f.kind)) else {
            // there is none, or only a cherry: an apple comes down out of the sky
            let u = (age - SERVED + 0.42) / 0.42;
            if u < 0.0 {
                return None;
            }
            let v = u.min(1.0);
            m.over = 340.0 * (1.0 - v * v);
            m.foot.1 -= m.over;
            m.th = self.side * 2.4 * (1.0 - v);
            m.k = (FOOD[0].k[1], FOOD[0].k[1]);
            return Some(m);
        };
        m.kind = was.kind as usize;
        let food = &FOOD[m.kind];
        let small = food.k[0];
        m.k = (small, small);
        let floor = px(s.cam(), self.foe, 0.0);
        // (it rolls up to the plate from outside)
        let short = (plate.0 + self.side * 24.0, plate.1);
        let r = food.wide * small;
        let turns = (short.0 - floor.0) / r;
        let whole = (turns / TAU).round() * TAU;
        if age < 0.26 {
            m.foot = was.at;
            m.th = was.th + 0.11 * dmath::sin(38.0 * age);
        } else if age < 0.46 {
            let u = (age - 0.26) / 0.2;
            m.foot = lerp_p(was.at, floor, u * u);
        } else if age < 0.74 {
            let u = (age - 0.46) / 0.28;
            m.foot = arc(floor, floor, 17.0, u);
            let q = 0.24 * spring(age - 0.46, 4.0, 11.0);
            m.k = (small * (1.0 + q), small * (1.0 - q));
        } else if age < SERVED - 0.36 {
            // (it turns round its middle, not round its foot)
            let u = (age - 0.74) / (SERVED - 0.36 - 0.74);
            let e = u * u * (3.0 - 2.0 * u);
            let at = lerp_p(floor, short, e);
            m.th = turns * e;
            let up = food.mid * small;
            m.foot = (at.0 - up * dmath::sin(m.th), at.1 - up + up * dmath::cos(m.th));
        } else {
            let u = ((age - SERVED + 0.36) / 0.36).min(1.0);
            let big = lerp(small, food.k[1], pop(u));
            m.k = (big, big);
            m.th = lerp(turns, whole, ss(0.0, 1.0, u));
            let up = food.mid * big;
            let at = arc(short, plate, 34.0, u);
            m.foot = (at.0 - up * dmath::sin(m.th), at.1 - up + up * dmath::cos(m.th));
        }
        Some(m)
    }

    /// It has won: it eats.
    fn feast(&self, s: &Scene<'_>, h: &Hands, was: Option<Fruit>, age: f64, arr: &mut Img<f32>) {
        // a cherry is not worth it
        if let Some(f) = was.filter(|f| f.kind > 2)
            && age < 1.0
        {
            let floor = px(s.cam(), self.foe, 0.0);
            let k = 1.0 - ss(0.7, 1.0, age);
            let mut f = f;
            f.at = if age < 0.4 {
                lerp_p(f.at, floor, (age / 0.4) * (age / 0.4))
            } else {
                arc(floor, (floor.0 + self.side * 40.0, floor.1), 26.0, (age - 0.4) / 0.6)
            };
            f.th = self.side * 7.0 * age;
            f.k = (k, k);
            draw_fruit(arr, &f);
        }
        let Some(mut m) = self.served(s, was, age) else {
            return;
        };
        let food = &FOOD[m.kind];
        let away = 1.0 - ss(self.glide - 0.25, self.glide, age);
        let (gone, since) = self.bitten(age);
        m.gone = gone;
        if age >= SERVED {
            let q = 0.22 * spring(age - SERVED, 4.0, 9.0);
            m.k = (m.k.0 * (1.0 + q), m.k.1 * (1.0 - q));
        }
        if since >= 0.0 {
            m.foot.0 += self.side * 9.0 * spring(since, 3.6, 7.0);
            m.th += self.side * 0.2 * spring(since, 3.0, 6.0);
        }
        m.k = (m.k.0 * away, m.k.1 * away);
        if m.k.0 < 0.08 {
            return;
        }
        // the worm of the fruit, behind its own bite
        self.guest(&m, age, arr);
        bitten(arr, &m, self.side);
        let hit = (
            m.foot.0 - self.side * 0.8 * food.wide * m.k.0,
            m.foot.1 - food.mid * m.k.1,
        );
        for (i, &b) in self.bites.iter().enumerate() {
            crumbs(arr, hit, age - b, food.flesh, 13 + 4 * i as u64, 5600 + 70 * i as u64);
            let u = (age - b) / 0.2;
            if (0.0..1.0).contains(&u) {
                star(arr, hit, 13.0, 44.0, 8, u, 5900 + i as u64, [255.0, 240.0, 180.0]);
            }
        }
        let c = s.me_px();
        if let Some(&b) = self.bites.first() {
            let u = age - b;
            let k = pop(u / 0.16) * (1.0 - ss(0.62, 0.78, u));
            if u >= 0.0 {
                word(
                    arr,
                    "CRUNCH!",
                    (180.0 + 0.5 * self.side * BESIDE, 344.0),
                    3,
                    k,
                    SAID,
                    1.0,
                );
            }
        }
        // all gone, and somebody lived in there
        for side in [-1.0, 1.0] {
            sweat(arr, c, side, age - self.oops);
        }
        // it is all right: it has a new home
        if let Some(hat) = h.hat.filter(|_| age >= self.flag + 0.1) {
            let out = pop((age - self.flag - 0.1) / 0.3) * (1.0 - ss(self.glide - 0.3, self.glide - 0.08, age));
            if out > 0.1 {
                let k = 0.74;
                sprite("WORM_178_FLAG").draw(
                    arr,
                    (hat.at.0, hat.at.1 - 22.0),
                    &Put {
                        k: (k, k * out),
                        th: 0.13 * dmath::sin(TAU * 1.5 * (age - self.flag)),
                        pale: true,
                        ..Put::default()
                    },
                );
                draw_hat(arr, &hat);
            }
        }
    }

    /// The worm while there is still something of its fruit.
    fn guest(&self, m: &Meal, age: f64, arr: &mut Img<f32>) {
        let (Some(&first), Some(&last)) = (self.bites.first(), self.bites.last()) else {
            return;
        };
        if age < first || age >= last {
            return;
        }
        let quick = ((last - first) / 3.95).clamp(0.2, 1.0);
        // it comes out of the top when the fruit is bitten, and hides from the next bite
        let mut out = pop((age - first - 0.55 * quick) / 0.3);
        if self.bites.len() == 3 {
            let b = self.bites[1];
            out *= (1.0 - ss(b - 0.24, b - 0.1, age)) + ss(b + 0.4, b + 0.62, age);
        }
        if out < 0.1 {
            return;
        }
        let looks = if self.side > 0.0 {
            "WORM_178_LEFT"
        } else {
            "WORM_178_RIGHT"
        };
        let gives_up = last - 1.15 * quick;
        let food = &FOOD[m.kind];
        let hole = (0.2 * self.side * food.wide, [-46.0, -42.0, -54.0][m.kind]);
        let (c, si) = (dmath::cos(m.th), dmath::sin(m.th));
        let (x, y) = (hole.0 * m.k.0, hole.1 * m.k.1);
        let at = (m.foot.0 + x * c - y * si, m.foot.1 + x * si + y * c);
        let mut th = m.th;
        let mut name = looks;
        if age > gives_up {
            name = "WORM_178_FLAG";
            th += 0.16 * dmath::sin(TAU * 2.8 * (age - gives_up));
        } else {
            // it has some too: down to the fruit and up again, chewing
            for (i, from) in [first + 1.0 * quick, first + 1.45 * quick].into_iter().enumerate() {
                let u = (age - from) / 0.3;
                if (0.0..1.0).contains(&u) {
                    th += self.side * 1.05 * dmath::sin(PI * u);
                }
                let nib = (at.0 + self.side * 19.0, at.1 - 12.0);
                crumbs(arr, nib, age - from - 0.15, food.flesh, 5, 6700 + 30 * i as u64);
            }
        }
        sprite(name).draw(
            arr,
            at,
            &Put {
                k: (WORM, WORM * out),
                th,
                pale: true,
                ..Put::default()
            },
        );
    }

    /// It has lost: the fruit is on its own hat, and now the arrow hits it.
    fn fool(&self, s: &Scene<'_>, h: &Hands, was: Option<Fruit>, age: f64, arr: &mut Img<f32>) {
        let Some(hat) = h.hat else {
            return;
        };
        let kind = was.map_or(0, |f| f.kind.clamp(0, 3));
        let head = Shots::head(s);
        let seat = (hat.at.0, hat.at.1 - 25.0 * hat.k.1.max(0.4));
        let way = if hat.at.0 < head.0 { -1.0 } else { 1.0 };
        let floor = px(s.cam(), self.lies(), 0.0);
        let mut f = Fruit {
            kind,
            at: head,
            th: 0.0,
            k: (1.0, 1.0),
            over: None,
        };
        let long = self.plops - self.leaves;
        let (down, hops) = (self.leaves + 0.27 * long, self.plops - 0.26 * long);
        let ground = (head.0 + way * 42.0, head.1 + 50.0);
        let near = (floor.0 - way * 44.0, floor.1);
        let mid: f64 = [21.0, 26.0, 32.0, 9.0][kind as usize];
        if was.is_none() {
            // nobody had one: one comes down
            let u = ((age - self.plops + 0.4) / 0.4).clamp(0.0, 1.0);
            if u <= 0.0 {
                return;
            }
            f.at = (seat.0, seat.1 - 380.0 * (1.0 - u * u));
        } else if age < self.leaves {
            f.th = 0.16 * dmath::sin(24.0 * age) * ss(self.leaves - 0.5, self.leaves, age);
        } else if age < down {
            let u = (age - self.leaves) / (down - self.leaves);
            f.at = arc(head, ground, 24.0, u);
            f.th = way * 1.2 * u;
        } else if age < hops {
            let u = (age - down) / (hops - down);
            let at = lerp_p(ground, near, u * u * (3.0 - 2.0 * u));
            f.th = (at.0 - ground.0) / mid.max(12.0);
            f.at = (
                at.0 - mid * dmath::sin(f.th),
                at.1 - mid + mid * dmath::cos(f.th) - 9.0 * dmath::sin(PI * 3.0 * u).abs(),
            );
        } else if age < self.plops {
            let u = (age - hops) / (self.plops - hops);
            let end = (near.0 - ground.0) / mid.max(12.0);
            f.at = arc(near, seat, 44.0, u);
            f.th = lerp(end, (end / TAU).round() * TAU, u);
        } else {
            f.at = seat;
        }
        if age >= self.plops {
            let q = 0.26 * spring(age - self.plops, 4.0, 9.0) + 0.34 * spring(age - self.falls, 4.0, 8.0);
            f.k = (1.0 + 0.7 * q, 1.0 - q);
            // it looks up
            if (self.falls - 0.5..self.falls).contains(&age) {
                f.th += 0.05 * dmath::sin(60.0 * age);
            }
        }
        let home = ss(self.again, self.glide - 0.12, age);
        if home > 0.0 {
            // back to where it was, an apple again
            let to = Shots::head(s);
            f.at = arc(seat, to, 70.0, home);
            f.th = way * -TAU * home;
            let k = if kind == 0 {
                1.0
            } else {
                (2.0 * home - 1.0).abs().max(0.1)
            };
            f.k = (k, k);
            if home > 0.5 {
                f.kind = 0;
            }
        }
        // the worm gives up
        let out = pop((age - self.yields) / 0.3) * (1.0 - ss(self.again - 0.25, self.again, age));
        if age >= self.yields && out > 0.1 {
            let up = [38.0, 40.0, 58.0, 14.0][kind as usize];
            sprite("WORM_178_FLAG").draw(
                arr,
                (f.at.0 + 12.0, f.at.1 - up),
                &Put {
                    k: (0.62, 0.62 * out),
                    th: 0.05 + 0.13 * dmath::sin(TAU * 1.6 * (age - self.yields)),
                    pale: true,
                    ..Put::default()
                },
            );
        }
        draw_fruit(arr, &f);
        let top = (f.at.0, f.at.1 - 1.7 * mid);
        let u = (age - self.falls) / 0.24;
        if (0.0..1.0).contains(&u) {
            star(arr, top, 14.0, 52.0, 9, u, 6000, [255.0, 236.0, 170.0]);
        }
        let flesh = [
            FOOD[0].flesh,
            FOOD[1].flesh,
            [FOOD[2].flesh[0], [250.0, 140.0, 140.0]],
            [[240.0, 60.0, 80.0], [200.0, 30.0, 60.0]],
        ][kind as usize];
        crumbs(arr, top, age - self.falls, flesh, 12, 6040);
    }
}

/// The bow on its way from the hand (`from`, its grip at `grip` now) to its back.
fn stow(from: &Bow, to: &Bow, grip: P2, u: f64) -> Bow {
    let mut b = Bow::new(
        &STD,
        lerp_p(grip, to.grip, u),
        lerp_a(from.alpha, to.alpha, u),
        from.open * (1.0 - u),
    );
    b.k = lerp(from.long(), to.long(), u) / 180.0;
    b.flip = from.flip;
    b
}

/// Draws the fruit with its bites gone, eaten from the side away from `side`.
fn bitten(arr: &mut Img<f32>, m: &Meal, side: f64) {
    let food = &FOOD[m.kind];
    let o = Put {
        k: m.k,
        th: m.th,
        pale: true,
        ..Put::default()
    };
    if m.gone == 0 {
        return sprite(food.name).draw(arr, m.foot, &o);
    }
    if m.gone >= 3
        && let Some(rest) = food.rest
    {
        return sprite(rest).draw(
            arr,
            m.foot,
            &Put {
                k: (1.12 * m.k.0, 1.12 * m.k.1),
                ..o
            },
        );
    }
    let mut own = Img::<f32>::new(W, H, 3);
    own.data.fill(-9.0);
    sprite(food.name).draw(&mut own, m.foot, &o);
    let holes: Vec<(f64, f64, f64)> = food
        .bites
        .iter()
        .take(m.gone)
        .flat_map(|b| b.iter())
        .flat_map(|&(x, y, r)| {
            // a bite is a round of teeth
            let teeth = (0..9).map(move |i| {
                let d = dirp(TAU * f64::from(i) / 9.0 + 0.2);
                (side * x + 0.8 * r * d.0, y + 0.8 * r * d.1, 0.36 * r)
            });
            std::iter::once((side * x, y, r)).chain(teeth)
        })
        // (an apple's leaf hangs to the right: whoever eats from there has it with the second bite)
        .chain((m.kind == 0 && side < 0.0 && m.gone > 1).then_some((14.0, -61.0, 15.0)))
        .collect();
    let (co, si) = (dmath::cos(m.th), dmath::sin(m.th));
    for y in 0..H as i64 {
        for x in 0..W as i64 {
            let n = (y as usize * W + x as usize) * 3;
            if own.data[n] < 0.0 {
                continue;
            }
            let (dx, dy) = (x as f64 + 0.5 - m.foot.0, y as f64 + 0.5 - m.foot.1);
            let q = ((dx * co + dy * si) / m.k.0, (-dx * si + dy * co) / m.k.1);
            let deep = holes.iter().map(|h| dist(q, (h.0, h.1)) - h.2).fold(f64::MAX, f64::min);
            if deep < 0.0 {
                continue;
            }
            let col: V3 = if deep < 1.4 {
                EDGE
            } else if deep < food.thick - 2.0 {
                food.flesh[0]
            } else if deep < food.thick {
                food.flesh[1]
            } else {
                std::array::from_fn(|c| f64::from(own.data[n + c]))
            };
            put(arr, x, y, col, 1.0);
        }
    }
}

/// What falls off when something is bitten into.
fn crumbs(arr: &mut Img<f32>, c: P2, age: f64, cols: [V3; 2], n: u64, seed: u64) {
    if !(0.0..0.65).contains(&age) {
        return;
    }
    for i in 0..n {
        let s = seed + 17 * i;
        let a = -PI / 2.0 + (rnd(s, 1) - 0.5) * 1.5 * PI;
        let v = 50.0 + 95.0 * rnd(s, 2);
        let at = (
            c.0 + v * dmath::cos(a) * age,
            c.1 + v * dmath::sin(a) * age + 300.0 * age * age,
        );
        let r = (1.5 + 2.0 * rnd(s, 3)) * (1.0 - ss(0.42, 0.65, age));
        if r < 0.7 {
            continue;
        }
        round(at, r + 1.1, r + 1.1, |x, y, _| put(arr, x, y, EDGE, 1.0));
        round(at, r, r, |x, y, _| put(arr, x, y, cols[(i % 2) as usize], 1.0));
    }
}
