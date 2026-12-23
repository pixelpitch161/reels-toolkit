//! Everything the harp seal does, each act a function of the time since it began (`u`, in beats): how the seal holds itself,
//! where its own ball is and how that leans, and the fish that fly round it. Nothing here knows about the fight; two acts can be
//! mixed ([`Act::mix`]), so that one that breaks into another does not jump.
//!
//! Every place is in the picture's pixels from the seal's (the floor under its nose), at scale 1. `fat` is 0 to 1
//! ([`fat_of`]), `yaw` as in `seal.rs`.

use std::f64::consts::{PI, TAU};

use bf_core::dmath as dm;

use super::canvas::{Canvas, P2};
use super::seal::{BALL, Bent, Eyes, Figure, Points, Pose, Seal, WIDE, fish};

/// How round it is with so many fish in it.
pub(super) fn fat_of(fish: f64) -> f64 {
    (fish / 8.0).clamp(0.0, 1.0)
}

/// `u`'s place between `a` and `b`: 0 before, 1 after.
fn part(u: f64, a: f64, b: f64) -> f64 {
    ((u - a) / (b - a)).clamp(0.0, 1.0)
}

fn soft(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// The same, starting and stopping softly.
fn go(u: f64, a: f64, b: f64) -> f64 {
    soft(part(u, a, b))
}

/// Up from `a`, down again by `b`.
fn hump(u: f64, a: f64, b: f64) -> f64 {
    dm::sin(PI * part(u, a, b))
}

/// Up from `a` within `w`, held, and down again by `b`.
fn held(u: f64, a: f64, b: f64, w: f64) -> f64 {
    go(u, a, a + w) * (1.0 - go(u, b - w, b))
}

fn between(a: P2, b: P2, t: f64) -> P2 {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// From one of the poses to the next, each at its time.
fn keyed(u: f64, keys: &[(f64, Pose)]) -> Pose {
    let mut now = keys[0];
    for k in &keys[1..] {
        if u < k.0 {
            return now.1.mix(&k.1, go(u, now.0, k.0));
        }
        now = *k;
    }
    now.1
}

/// The same for a number.
fn keyed_at(u: f64, keys: &[(f64, f64)]) -> f64 {
    let mut now = keys[0];
    for k in &keys[1..] {
        if u < k.0 {
            return now.1 + (k.1 - now.1) * go(u, now.0, k.0);
        }
        now = *k;
    }
    now.1
}

/// A fish: its middle, the way its nose points, how long it is, and where it is cut off (see `seal::fish`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Fish {
    pub at: P2,
    pub way: f64,
    pub long: f64,
    pub cut: f64,
}

/// One moment of an act.
#[derive(Clone, Debug)]
pub(super) struct Act {
    pub fig: Figure,
    /// The middle of its own ball, if the act has it.
    pub ball: Option<P2>,
    /// How far the ball leans, in radians, clockwise on the picture.
    pub lean: f64,
    pub fish: Vec<Fish>,
}

impl Act {
    /// The seal with its ball on its nose.
    fn nose(q: &Seal) -> Act {
        let fig = q.figure();
        let p = fig.points((0.0, 0.0), 1.0);
        Act {
            ball: Some((p.nose.0, p.nose.1 - BALL)),
            lean: 0.0,
            fish: Vec::new(),
            fig,
        }
    }

    /// The same without its ball.
    fn bare(q: &Seal) -> Act {
        Act {
            ball: None,
            ..Act::nose(q)
        }
    }

    /// The same with its ball in the air.
    fn under(q: &Seal, ball: P2) -> Act {
        Act {
            ball: Some(ball),
            ..Act::nose(q)
        }
    }

    /// Where its nose, mouth, tail and flipper are.
    pub fn places(&self) -> Points {
        self.fig.points((0.0, 0.0), 1.0)
    }

    /// Where its ball stands on its nose, and on its tail.
    fn on_nose(&self) -> P2 {
        let p = self.places().nose;
        (p.0, p.1 - BALL)
    }

    fn on_tail(&self) -> P2 {
        let p = self.places().tail;
        (p.0, p.1 - BALL + 1.0)
    }

    /// The body moved by `d`; the ball stays where it is.
    fn shifted(mut self, d: P2) -> Act {
        self.fig = self.fig.moved(d);
        self
    }

    /// Everything moved by `d`.
    pub fn moved(mut self, d: P2) -> Act {
        self.ball = self.ball.map(|b| (b.0 + d.0, b.1 + d.1));
        self.shifted(d)
    }

    /// Body and ball lifted off the floor.
    fn lifted(mut self, h: f64) -> Act {
        self.ball = self.ball.map(|b| (b.0, b.1 - h));
        self.fig = self.fig.lifted(h);
        self
    }

    fn leaning(mut self, a: f64) -> Act {
        self.lean += a;
        self
    }

    /// This act, `u` of the way to `b`: for a third of a beat after one act has broken into another.
    pub fn mix(&self, b: &Act, u: f64) -> Act {
        let u = u.clamp(0.0, 1.0);
        let late = if u < 0.5 { self } else { b };
        Act {
            fig: self.fig.mix(&b.fig, u),
            ball: match (self.ball, b.ball) {
                (Some(p), Some(q)) => Some(between(p, q, u)),
                _ => late.ball,
            },
            lean: self.lean + (b.lean - self.lean) * u,
            fish: late.fish.clone(),
        }
    }

    /// Something has hit it `v` beats ago (0 to 0.5): the ball wobbles, the seal steps about under it.
    pub fn shaken(mut self, v: f64, hard: f64) -> Act {
        if !(0.0..0.5).contains(&v) {
            return self;
        }
        let left = (1.0 - v / 0.5) * hard;
        let x = 6.0 * left * dm::sin(TAU * 2.0 * v);
        self.ball = self.ball.map(|b| (b.0 + x, b.1));
        self.lean += 0.05 * x;
        self.shifted((0.75 * x, 0.0))
    }

    /// It eats a fish: the mouth opens for it from -0.25, it has it at 0, by 0.4 it is in, and until 1.2 the bump runs down its
    /// body.
    pub fn eating(mut self, v: f64, long: f64) -> Act {
        if !(-0.25..1.2).contains(&v) {
            return self;
        }
        let open = go(v, -0.25, -0.05) * (1.0 - go(v, 0.34, 0.5));
        self.fig.mouth = self.fig.mouth.max(open);
        if (0.0..0.45).contains(&v) {
            let p = self.places();
            let side = if p.way.0 < 0.0 { -1.0 } else { 1.0 };
            let d = (0.88 * side, -0.47);
            // it throws its head for a better hold twice, and it is in
            let far = 0.5 * long * keyed_at(v, &[(0.0, 0.9), (0.12, 0.8), (0.2, 0.2), (0.28, 0.1), (0.4, -1.3)]);
            self.fish.push(Fish {
                at: (p.mouth.0 + d.0 * far, p.mouth.1 + 1.0 + d.1 * far),
                way: dm::atan2(-d.1, -d.0),
                long,
                cut: far - 2.0,
            });
        }
        if v > 0.35 {
            self.fig = self.fig.swallowing(1.15 * part(v, 0.35, 1.2) - 0.08);
        }
        self
    }

    /// Its shadow in black, to lay on the picture with 0.4: under everything else.
    pub fn shadow(&self, c: &mut Canvas, at: P2, s: f64) {
        self.fig.shadow(c, at, s);
    }

    /// Draws the seal and the fish round it (its ball is the picture's to draw).
    pub fn draw(&self, c: &mut Canvas, at: P2, s: f64) -> Points {
        let p = self.fig.draw(c, at, s);
        let o = (at.0.round(), at.1.round());
        for f in &self.fish {
            fish(c, (o.0 + s * f.at.0, o.1 + s * f.at.1), f.way, s * f.long, s * f.cut);
        }
        p
    }
}

// ------------------------------------------------------------------------------------------------------------- which way

/// The yaw at which the seal looks along `way` on the picture.
pub(super) fn yaw_along(way: P2) -> f64 {
    dm::atan2(-way.1 / Pose::REST.tilt, way.0)
}

/// `a` as the angle nearest to `b` that points the same way.
pub(super) fn wound(a: f64, b: f64) -> f64 {
    a - TAU * ((a - b) / TAU).round()
}

/// On its way from the yaw it `was` in to the next one, the short way round, from beat `a` to `b`.
fn turning(was: f64, yaw: f64, u: f64, a: f64, b: f64) -> f64 {
    let was = wound(was, yaw);
    was + (yaw - was) * go(u, a, b)
}

/// The yaw nearest to `want` that does not look straight at us (there its body and its eyes are hidden) and keeps its tail in:
/// `out` says how many pixels a place on the picture is outside (0 inside). For the start of an act, not for every frame.
pub(super) fn yaw_near(want: f64, at: P2, fat: f64, s: f64, out: impl Fn(P2) -> f64) -> f64 {
    let long = 92.0 * (1.0 + 0.14 * fat) * s;
    let mut best = (f64::INFINITY, want);
    for i in -36..=36 {
        let d = f64::from(i) * PI / 36.0;
        let y = want + d;
        // how far it is from looking at us: 35 degrees are kept free
        let us = wound(y, -0.5 * PI) + 0.5 * PI;
        let at_us = (0.61 - us.abs()).max(0.0);
        let tail = (at.0 - long * dm::cos(y), at.1 + long * Pose::REST.tilt * dm::sin(y));
        let cost = d.abs() + 60.0 * at_us + 0.08 * out(tail).max(0.0);
        if cost < best.0 - 1e-9 {
            best = (cost, y);
        }
    }
    best.1
}

// --------------------------------------------------------------------------------------------------- the standard attack

/// Its ball in the air: since when, for how long, how high, and whether it left from a slide or off the nose (the rally).
#[derive(Clone, Copy, Debug)]
pub(super) struct Air {
    pub u: f64,
    pub len: f64,
    pub high: f64,
    pub again: bool,
}

impl Air {
    /// The middle of the ball.
    pub fn ball(&self, fat: f64, yaw: f64) -> P2 {
        let from = if self.again { Pose::WAIT } else { Pose::SLIDE };
        let a = Act::nose(&Seal::new(from, yaw, fat)).on_nose();
        let b = Act::nose(&Seal::new(Pose::WAIT, yaw, fat)).on_nose();
        let v = part(self.u, 0.0, self.len.max(0.1));
        let p = between(a, b, v);
        (p.0, p.1 - 4.0 * self.high * v * (1.0 - v))
    }

    fn lean(&self) -> f64 {
        0.3 * dm::sin(TAU * part(self.u, 0.0, self.len.max(0.1)))
    }
}

/// It sits and breathes, the ball sways on its nose, and now and then it looks at us.
pub(super) fn rest(u: f64, fat: f64, yaw: f64) -> Act {
    let (u, on) = (u.max(0.0), part(u, 0.0, 1.0));
    let look = held(u % 8.0, 4.6, 7.0, 0.5);
    let mut p = Pose::REST;
    p.head[3] += on * 2.0 * dm::sin(TAU * u / 3.0) + 8.0 * look;
    p.head[4] -= 34.0 * look;
    p.tail[0] += on * 0.22 * dm::sin(TAU * u / 3.2);
    let mut q = Seal::new(p, yaw, fat);
    q.breath = 0.8 * (1.0 - dm::cos(TAU * u / 4.0));
    if u > 0.5 && (u + 1.3) % 5.3 < 0.16 {
        q.eyes = Eyes::Shut;
    }
    let x = on * 1.8 * dm::sin(TAU * u / 2.6);
    let mut a = Act::nose(&q).leaning(0.06 * x);
    a.ball = a.ball.map(|b| (b.0 + x, b.1));
    a
}

/// It slides on its belly for `len` beats; the strings on its back light up one after another. `was` is the yaw it had before.
pub(super) fn slide(u: f64, len: f64, fat: f64, was: f64, yaw: f64) -> Act {
    let fast = (0.3 * len).min(0.3);
    let mut p = keyed(u, &[(0.0, Pose::REST), (0.4 * fast, Pose::SQUASH), (fast, Pose::SLIDE)]);
    // its back goes up and down like a wave
    let w = held(u, 0.4 * fast, len, 0.2 * len);
    for (i, b) in p.spine.iter_mut().enumerate() {
        b[2] += w * 1.8 * dm::sin(TAU * 1.5 * u - 1.2 * i as f64);
    }
    let mut q = Seal::new(p, turning(was, yaw, u, 0.0, 1.2 * fast), fat);
    q.lit = (5.6 * part(u, 0.12 * len, 0.92 * len)).floor() as usize;
    let back = -0.16 * dm::cos(yaw) * hump(u, 0.0, len);
    Act::nose(&q).leaning(back)
}

/// A jerk of the head and the ball is up; it looks after it. From the slide, or straight off the nose (`air.again`).
pub(super) fn toss(air: Air, fat: f64, yaw: f64) -> Act {
    let p = if air.again {
        // it bounces off the nose: that goes down with it first
        keyed(
            air.u,
            &[
                (0.0, Pose::WAIT),
                (0.1, Pose::SQUASH),
                (0.27, Pose::TOSS),
                (0.36, Pose::TOSS),
                (0.5, Pose::WAIT),
            ],
        )
    } else {
        keyed(
            air.u,
            &[
                (0.0, Pose::SLIDE),
                (0.17, Pose::TOSS),
                (0.3, Pose::TOSS),
                (0.5, Pose::WAIT),
            ],
        )
    };
    let q = Seal::new(p, yaw, fat);
    let on = Act::nose(&q).on_nose();
    let b = air.ball(fat, yaw);
    // as long as the head is faster, it pushes
    let b = if air.u < 0.3 { (b.0, b.1.min(on.1)) } else { b };
    Act::under(&q, b).leaning(air.lean())
}

/// How far it has whirled round, `v` beats from the slap (-0.5 to 0.5): at 0 its tail is at the enemy, at 0.5 it has gone once
/// all the way round. `way` is the yaw towards the enemy, `round` 1 against the clock and -1 with it.
pub(super) fn whirl(v: f64, yaw: f64, way: f64, round: f64) -> f64 {
    let half = (round * (way + PI - yaw)).rem_euclid(TAU);
    // neither a hop nor two rounds before the slap
    let half = if half < 0.4 * PI { 0.4 * PI } else { half.min(1.6 * PI) };
    let t = part(v, -0.5, 0.0);
    let e = part(v, 0.0, 0.5);
    yaw + round * (half * t * t + (TAU - half) * (1.0 - (1.0 - e) * (1.0 - e)))
}

/// The way round in which the tail has about half a round to come.
pub(super) fn round_to(yaw: f64, way: f64) -> f64 {
    if (way + PI - yaw).rem_euclid(TAU) <= PI {
        1.0
    } else {
        -1.0
    }
}

/// The tail whip, `v` beats from the slap (-0.5 to 0.5). The ball is up all the while.
pub(super) fn whip(v: f64, air: Air, fat: f64, yaw: f64, way: f64, round: f64) -> Act {
    let mut bent = Pose::WHIP;
    for b in &mut bent.spine {
        b[1] *= -round;
    }
    let p = keyed(v, &[(-0.5, Pose::WAIT), (-0.22, bent), (0.18, bent), (0.5, Pose::WAIT)]);
    let q = Seal::new(p, whirl(v, yaw, way, round), fat);
    Act::under(&q, air.ball(fat, yaw)).leaning(air.lean())
}

/// How long and how the slap's arcs are to be drawn at `v`: the yaw, and how far they reach back (see `seal::arcs`).
pub(super) fn whip_arcs(v: f64, yaw: f64, way: f64, round: f64) -> Option<(f64, f64)> {
    if !(-0.35..0.45).contains(&v) {
        return None;
    }
    let now = whirl(v, yaw, way, round);
    let was = whirl(v - 0.16, yaw, way, round);
    Some((now, (now - was).abs().min(2.6)))
}

/// How it gets its ball back, `v` beats from the *tink* (-0.5 to 1): `how` 0 just under it, 1 clean and a clap, 2 a whole spin,
/// 3 on the tail and over its back, 4 with its back to it, eating; else a plain one.
pub(super) fn catch(how: usize, v: f64, air: Air, fat: f64, yaw: f64, round: f64) -> Act {
    let (wait, squash, rest) = (Pose::WAIT, Pose::SQUASH, Pose::REST);
    let plain = [(0.0, wait), (0.12, squash), (0.45, rest)];
    // on the nose from the tink on, before that in the air
    let held_by = |q: &Seal| {
        if v < 0.0 {
            Act::under(q, air.ball(fat, yaw)).leaning(air.lean())
        } else {
            Act::nose(q)
        }
    };
    match how {
        0 => {
            let x = hump(v, -0.5, 0.0) * 9.0 * dm::sin(TAU * 1.7 * v);
            let mut a = held_by(&Seal::new(keyed(v, &plain), yaw, fat));
            // the ball rolls about on the nose, the seal after it
            let left = part(v, 0.0, 0.1) * (1.0 - part(v, 0.0, 0.95)) * (1.0 - part(v, 0.0, 0.95));
            let roll = 11.0 * left * dm::sin(TAU * 1.5 * v);
            a.ball = a.ball.map(|b| (b.0 + roll, b.1 + 0.06 * roll * roll));
            a.leaning(0.05 * roll).shifted((x + 0.7 * roll, 0.0))
        }
        1 => {
            let mut open = Pose::CLAP;
            open.near = [15.0, 17.0, 4.0, 6.0];
            open.far = open.near;
            let p = keyed(
                v,
                &[
                    (0.0, wait),
                    (0.12, squash),
                    (0.32, open),
                    (0.42, Pose::CLAP),
                    (0.55, Pose::CLAP),
                    (0.9, rest),
                ],
            );
            let mut q = Seal::new(p, yaw, fat);
            q.mouth = held(v, 0.34, 0.68, 0.08);
            held_by(&q)
        }
        2 => {
            // it goes on turning after the slap, a whole round on its belly
            let y = yaw + round * TAU * go(v, -0.5, 0.25);
            held_by(&Seal::new(keyed(v, &plain), y, fat))
        }
        3 => {
            let p = keyed(v, &[(-0.5, wait), (-0.15, Pose::TAIL), (0.34, Pose::TAIL), (0.7, rest)]);
            let mut q = Seal::new(p, yaw, fat);
            q.pose.head[3] += 10.0 * held(v, -0.3, 0.4, 0.15);
            let a = Act::nose(&q);
            // the body goes forward, so that its tail is where the ball comes down
            let t = Act::nose(&Seal::new(Pose::TAIL, yaw, fat)).on_tail();
            let down = air_end(fat, yaw);
            let there = go(v, -0.5, -0.12) * (1.0 - go(v, 0.36, 0.7));
            let dip = 5.0 * hump(v, 0.0, 0.3);
            let d = ((down.0 - t.0) * there, (down.1 - t.1 + dip) * there);
            let a = a.shifted(d);
            let ball = if v < 0.0 {
                air.ball(fat, yaw)
            } else if v < 0.3 {
                a.on_tail()
            } else {
                // over its back
                let e = part(v, 0.3, 0.72);
                let b = between(down, a.on_nose(), e);
                (b.0, b.1 - 4.0 * 26.0 * e * (1.0 - e))
            };
            Act { ball: Some(ball), ..a }
        }
        4 => {
            let y = yaw + round * PI * (go(v, -0.5, -0.24) + go(v, 0.45, 0.85));
            let mut looks = Pose::EAT;
            looks.near = [15.0, 4.0, 6.0, 6.0];
            looks.far = looks.near;
            let p = keyed(
                v,
                &[
                    (-0.5, wait),
                    (-0.26, looks),
                    (-0.16, looks),
                    (0.0, wait),
                    (0.12, squash),
                    (0.4, rest),
                ],
            );
            // the fish is there at -0.3, and gone before it needs its nose
            let mut a = held_by(&Seal::new(p, y, fat)).eating(1.5 * (v + 0.3), 18.0);
            if (-0.3..0.3).contains(&v) {
                a.fig.eyes = Eyes::Shut;
            }
            a
        }
        _ => held_by(&Seal::new(keyed(v, &plain), yaw, fat)),
    }
}

/// Where a tossed ball comes down.
fn air_end(fat: f64, yaw: f64) -> P2 {
    Act::nose(&Seal::new(Pose::WAIT, yaw, fat)).on_nose()
}

/// The slap has hit nothing, `v` beats since the *tink* (0 to 2): it looks up at the stands with its mouth open. Nothing comes.
pub(super) fn miss(v: f64, fat: f64, yaw: f64) -> Act {
    let mut beg = Pose::REST;
    beg.near = [14.0, 15.0, 2.0, 6.0];
    beg.far = beg.near;
    beg.head[2] += 4.0;
    let mut sad = Pose::SQUASH;
    sad.head[2] -= 3.0;
    let p = keyed(
        v,
        &[
            (0.0, Pose::WAIT),
            (0.12, Pose::SQUASH),
            (0.4, beg),
            (1.2, beg),
            (1.45, sad),
            (1.75, sad),
            (2.0, Pose::REST),
        ],
    );
    let mut q = Seal::new(p, yaw, fat);
    q.mouth = held(v, 0.3, 1.35, 0.15);
    Act::nose(&q)
}

/// It bows to the stands for `len` beats, low and lower, the ball on its nose.
pub(super) fn bow(u: f64, len: f64, fat: f64, yaw: f64) -> Act {
    let v = part(u, 0.0, len);
    let low = 0.75 * held(v, 0.02, 0.46, 0.13) + held(v, 0.5, 0.97, 0.15);
    let mut q = Seal::new(Pose::REST.mix(&Pose::DIP, low), yaw, fat);
    if low > 0.6 {
        q.eyes = Eyes::Shut;
    }
    Act::nose(&q)
}

/// *HIC!* Something has hit it while its ball was up at `from`: the ball bonks off its head, a fish pops out of its mouth, it
/// shuffles left and right and has the ball on the last pixel, `len` beats after the hit. Done a third of a beat later.
pub(super) fn hic(u: f64, len: f64, from: P2, fat: f64, yaw: f64) -> Act {
    let len = len.max(0.6);
    let bonk = 0.2 * len;
    let side = if dm::cos(yaw) < 0.0 { -1.0 } else { 1.0 };
    let mut low = Pose::SLIDE;
    low.near = WIDE;
    low.far = WIDE;
    let p = keyed(
        u,
        &[
            (0.0, Pose::WAIT),
            (bonk, Pose::SQUASH),
            (0.45 * len, Pose::EAT),
            (0.8 * len, low),
            (len + 0.05, low),
            (len + 0.4, Pose::REST),
        ],
    );
    let mut q = Seal::new(p, yaw, fat);
    let pop = u - bonk;
    q.mouth = 1.3 * held(pop, 0.0, 0.3 * len + 0.1, 0.06);
    if (0.0..0.3).contains(&pop) {
        q.eyes = Eyes::Shut;
    }
    let a = Act::nose(&q);
    // the ball: down on its head, off to the side, and down again
    let head = (-9.0 * side, -72.0);
    let end = Act::nose(&Seal::new(low, yaw, fat)).on_nose();
    let ball = if u < bonk {
        let t = part(u, 0.0, bonk);
        between(from, head, t * t)
    } else if u < len {
        let t = part(u, bonk, len);
        let b = between(head, end, t);
        let x = 22.0 * side * hump(t, 0.0, 1.0);
        (b.0 + x, b.1 - 4.0 * 34.0 * t * (1.0 - t))
    } else {
        a.on_nose()
    };
    let t = part(u, bonk, len);
    let step = keyed_at(t, &[(0.0, 0.0), (0.25, 24.0), (0.5, 4.0), (0.75, 27.0), (1.0, 0.0)]);
    let mut a = Act { ball: Some(ball), ..a }
        .shifted((side * step, 0.0))
        .leaning(1.2 * side * hump(t, 0.0, 1.0));
    if (0.0..1.1).contains(&pop) {
        // out it comes, over the floor, and lies there
        let m = Act::bare(&Seal::new(Pose::SQUASH, yaw, fat)).places().mouth;
        let t = (pop / 0.8).min(1.0);
        let at = (
            m.0 + side * 58.0 * t,
            m.1 + (4.0 - m.1) * t - 4.0 * 30.0 * t * (1.0 - t),
        );
        a.fish.push(coming_out(m, at, t));
    }
    a
}

/// A fish that comes out of the mouth at `m` tail first, turning over once it is out; it is at `at` now, `t` from 0 to 1.
fn coming_out(m: P2, at: P2, t: f64) -> Fish {
    let (dx, dy) = (at.0 - m.0, at.1 - m.1);
    let far = (dx * dx + dy * dy).sqrt();
    let side = if dx < 0.0 { -1.0 } else { 1.0 };
    // it lies flat in the end
    let back = if far > 0.1 {
        dm::atan2(-dy, -dx)
    } else {
        0.5 * PI + side * 0.5 * PI
    };
    let flat = 0.5 * PI + side * (0.5 * PI + PI * soft(part(t, 0.35, 1.0)));
    Fish {
        at,
        way: if t < 0.35 {
            back
        } else {
            wound(back, flat) * (1.0 - part(t, 0.35, 0.6)) + flat * part(t, 0.35, 0.6)
        },
        long: 18.0,
        cut: if far < 11.0 { far - 2.0 } else { 99.0 },
    }
}

/// Somebody else has its ball: it sits beside it and claps for it back. `yaw` is best 0 or a half turn.
pub(super) fn bereft(u: f64, fat: f64, yaw: f64) -> Act {
    let mut open = Pose::ARF;
    open.near = [14.0, 17.0, 3.0, 6.0];
    open.far = open.near;
    let t = (u * 2.0).rem_euclid(1.0);
    let shut = held(t, 0.25, 0.85, 0.2);
    let mut p = open.mix(&Pose::ARF, shut);
    p.head[3] += 8.0 * dm::sin(TAU * u / 4.0);
    p.spine[5][2] += 2.0 * shut;
    p.head[2] += 2.5 * shut;
    let mut q = Seal::new(p, yaw, fat);
    q.mouth = held((u * 0.5).rem_euclid(1.0), 0.12, 0.5, 0.06);
    let side = if dm::cos(yaw) < 0.0 { -1.0 } else { 1.0 };
    Act::bare(&q).shifted((-34.0 * side, 8.0))
}

// ----------------------------------------------------------------------------------------------------------- HARP SEAL

/// How far the enemy's ball pushes the strings in at `u`; `caught` is the beat at which it came to lie in them.
fn pulled(u: f64, caught: Option<f64>) -> f64 {
    let Some(t) = caught else {
        // nothing in them: it pulls at them itself, for the look of it
        return if u < 5.0 {
            14.0 * go(u, 4.65, 4.95)
        } else {
            14.0 * (1.0 - part(u, 5.0, 5.07))
        };
    };
    let first = keyed_at(
        u,
        &[
            (t - 0.05, 0.0),
            (t + 0.25, 25.0),
            (t + 0.45, 20.0),
            (4.7, 20.0),
            (4.98, 30.0),
        ],
    );
    if u < 5.0 {
        return first;
    }
    // let go; it comes back, and again
    if u < 5.84 {
        30.0 * (1.0 - part(u, 5.0, 5.07))
    } else if u < 6.0 {
        30.0 * go(u, 5.84, 5.99)
    } else {
        30.0 * (1.0 - part(u, 6.0, 6.07))
    }
}

/// The level 2 special's seal from beginning to end (0 to 8), or, if nothing came into its strings, to 5: it bends into a harp
/// whose strings look to `side` (1 the right of the picture), its ball on the upturned tail. With it comes the place where the
/// middle of the enemy's ball lies in the strings. `was` is the yaw it had before; afterwards it is 0 or a half turn, as `side`.
pub(super) fn harp(u: f64, side: f64, caught: Option<f64>, fat: f64, was: f64) -> (Act, P2) {
    let yaw = if side < 0.0 { PI } else { 0.0 };
    let over = if caught.is_some() { 6.05 } else { 5.05 };
    let mut b = Bent::new(side, fat);
    // 1 to 2: they snap in; at the end they fly off
    b.strings = (5.0 * part(u, 1.0, 1.9)) * (1.0 - part(u, over + 0.12, over + 0.42));
    b.pull = pulled(u, caught);
    // plucked at 4 and 4.5, let go at 5 and 6: the strings ring on
    let ring = |t: f64, big: f64| {
        let v = u - t;
        if v < 0.0 {
            0.0
        } else {
            big * dm::exp(-3.2 * v) * dm::sin(TAU * 4.0 * v + 0.6)
        }
    };
    for (i, x) in b.shake.iter_mut().enumerate() {
        let odd = if i % 2 == 0 { 1.0 } else { -1.0 };
        *x = ring(1.0 + 0.18 * i as f64 + 0.17, 4.0)
            + odd * (ring(4.0, 3.0) + ring(4.5, 3.0))
            + ring(5.0, 9.0)
            + if caught.is_some() { ring(6.0, 9.0) } else { 0.0 };
    }
    let reach = held(u, 3.62, 4.08, 0.2).max(held(u, 4.14, 4.62, 0.2));
    b.pluck = (if u < 4.1 { 1 } else { 3 }, if caught.is_some() { reach } else { 0.0 });
    // it is thrown back a little when it lets go
    let kick = |t: f64| if u < t { 0.0 } else { hump(u, t, t + 0.4) };
    let back = kick(5.0) + if caught.is_some() { kick(6.0) } else { 0.0 };
    b.sway = 0.02 * dm::sin(TAU * u / 2.0) - 0.05 * back;
    if (4.7..5.0).contains(&u) {
        b.eyes = Eyes::Shut;
    }
    let bent = {
        let fig = b.figure();
        let p = fig.points((0.0, 0.0), 1.0).tail;
        let x = 1.6 * dm::sin(TAU * u / 1.7);
        Act {
            ball: Some((p.0 + x, p.1 - BALL + 1.0)),
            lean: 0.05 * x,
            fish: Vec::new(),
            fig,
        }
        .moved((-7.0 * side * back, 0.0))
    };
    let mid = b.mid();
    let mid = (mid.0 - 7.0 * side * back, mid.1);
    let up = |t: f64| 4.0 * 24.0 * t * (1.0 - t);
    if u < 0.9 {
        let seal = Seal::new(
            keyed(u, &[(0.0, Pose::REST), (0.15, Pose::SQUASH), (0.4, Pose::SLIDE)]),
            turning(was, yaw, u, 0.0, 0.3),
            fat,
        );
        let a = Act::nose(&seal);
        let t = go(u, 0.2, 0.88);
        let mut m = a.mix(&bent, t);
        m.fig = m.fig.lifted(9.0 * hump(u, 0.15, 0.8));
        m.ball = m.ball.map(|p| (p.0, p.1 - up(t)));
        return (m, mid);
    }
    if u > over + 0.4 {
        let mut a = rest((u - over - 0.8).max(0.0), fat, yaw);
        if caught.is_some() {
            a = a.eating(u - 6.95, 22.0);
        }
        let t = go(u, over + 0.4, over + 0.85);
        let mut m = bent.mix(&a, t);
        m.ball = m.ball.map(|p| (p.0, p.1 - up(t)));
        if t > 0.9 {
            m.fish = a.fish;
        }
        return (m, mid);
    }
    (bent, mid)
}

// -------------------------------------------------------------------------------------------------------------- SEALED

/// How far it has jumped from its spot to the middle of the ring at `u`: 0 its spot, 1 the middle (6 to 7, and it slides off
/// from 7.5 on). For whoever moves its place.
pub(super) fn leap(u: f64) -> f64 {
    part(u, 6.0, 7.0) * (1.0 - go(u, 7.5, 8.3))
}

/// Up, over the middle, and down on its belly in the wax (6 to 7), and off it again. Flat on its belly it lies with its middle on
/// its place, not with its nose.
fn leaping(u: f64, fat: f64, yaw: f64) -> Act {
    let flat = go(u, 6.35, 6.85) * (1.0 - go(u, 7.45, 7.75));
    let p = keyed(
        u,
        &[
            (5.6, Pose::REST),
            (5.95, Pose::SQUASH),
            (6.15, Pose::TOSS),
            (6.45, Pose::TOSS),
            (6.85, Pose::SPLAT),
            (7.45, Pose::SPLAT),
            (7.7, Pose::WAIT),
            (7.95, Pose::WAIT),
            (8.08, Pose::SQUASH),
            (8.4, Pose::REST),
        ],
    );
    // on its way down it lies across the picture, seen from above; it slides off the way it came
    let y = yaw - 0.7 * dm::cos(yaw) * flat + PI * go(u, 7.45, 7.8) + PI * go(u, 8.05, 8.4);
    let press = hump(u, 6.98, 7.3);
    let mut q = Seal::new(p, y, fat + 0.22 * press);
    q.pose.tail[1] += 14.0 * press;
    if (6.85..7.45).contains(&u) {
        q.eyes = Eyes::Shut;
    }
    let a = Act::nose(&q);
    let m = a.places().mid;
    let t = part(u, 6.0, 7.0);
    a.moved((-m.0 * flat, -m.1 * flat)).lifted(92.0 * 4.0 * t * (1.0 - t))
}

/// The level 3 special's seal (0 to 12), at its spot at the ring's corner. `yaw` looks from there to the middle; `was` is the one
/// it came with (if it slides there first, until 0.6 at most, that is `slide`'s to draw).
pub(super) fn sealed(u: f64, fat: f64, was: f64, yaw: f64) -> Act {
    let mut slam = Pose::SQUASH;
    slam.tail = [-0.1, 38.0, 23.0];
    if u < 2.0 {
        // the tail goes up, and down on the canvas
        let p = keyed(
            u,
            &[
                (0.45, Pose::REST),
                (0.85, Pose::TAIL),
                (0.92, Pose::TAIL),
                (1.0, slam),
                (1.2, slam),
                (1.6, Pose::REST),
            ],
        );
        let y = turning(was, yaw, u, 0.5, 0.8);
        return Act::nose(&Seal::new(p, y, fat)).lifted(6.0 * hump(u, 1.0, 1.3));
    }
    if u < 5.6 {
        // the corner it sits on folds in under it, then it applauds each of the others
        return if u < 2.7 {
            let p = keyed(
                u,
                &[
                    (2.0, Pose::REST),
                    (2.12, Pose::TOSS),
                    (2.45, Pose::TOSS),
                    (2.58, Pose::SQUASH),
                    (2.7, Pose::REST),
                ],
            );
            Act::nose(&Seal::new(p, yaw, fat)).lifted(30.0 * hump(u, 2.02, 2.56))
        } else {
            let t = (u - 2.7).rem_euclid(1.0);
            let on = held(t, 0.0, 0.9, 0.25);
            let mut q = Seal::new(Pose::REST.mix(&Pose::CLAP, on), yaw, fat);
            let shut = held(t, 0.22, 0.55, 0.1);
            let open = [15.0, 17.0, 4.0, 6.0];
            for (i, w) in open.iter().enumerate() {
                q.pose.near[i] += (w - q.pose.near[i]) * on * (1.0 - shut);
                q.pose.far[i] += (w - q.pose.far[i]) * on * (1.0 - shut);
            }
            Act::nose(&q)
        };
    }
    if u < 8.4 {
        let mut a = leaping(u, fat, yaw);
        if (6.6..8.0).contains(&u) {
            // it has let go of the ball at 6.6; at 8 it has it again
            if let (Some(from), Some(to)) = (leaping(6.6, fat, yaw).ball, leaping(8.0, fat, yaw).ball) {
                let t = part(u, 6.6, 8.0);
                let b = between(from, to, t);
                a.ball = Some((b.0, b.1 - 4.0 * 26.0 * t * (1.0 - t)));
                a = a.leaning(0.5 * dm::sin(TAU * t));
            }
        }
        return a;
    }
    // it eats its fish, looks up when the letter whistles, and does not mind the bang
    let up = held(u, 10.2, 11.0, 0.25);
    let duck = held(u, 10.98, 11.6, 0.12);
    let open = hump(u, 11.7, 12.0);
    let mut p = Pose::REST.mix(&Pose::TOSS, 0.5 * up).mix(&Pose::HIDE, duck);
    p.over = if duck > 0.3 { 1.0 } else { 0.0 };
    let mut q = Seal::new(p, yaw, fat);
    q.breath = 0.8 * (1.0 - dm::cos(TAU * (u - 8.4) / 4.0)) * (1.0 - go(u, 11.6, 12.0));
    Act::nose(&q).eating(u - 9.2, 18.0).lifted(9.0 * open)
}

// ----------------------------------------------------------------------------------------------------------- ORCA-STRA

/// What the last stand's seal has to know.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bribe {
    /// The way it looked before, the way to the heap, the enemy, and the way the orca looks when it stands: as yaws.
    pub was: f64,
    pub yaw: f64,
    pub enemy: f64,
    pub orca: f64,
    /// How round it is when it begins, and how round again at 16.
    pub fat: f64,
    pub again: f64,
    /// How many fish it pays with (at least one).
    pub fish: usize,
    /// Where the heap is, from the seal's place.
    pub heap: P2,
}

impl Bribe {
    /// The beat at which fish `i` leaves its mouth; 0.4 beats later it lies on the heap.
    pub fn out(&self, i: usize) -> f64 {
        5.05 + 1.5 * i as f64 / self.fish.max(1) as f64
    }

    /// How many lie on the heap.
    pub fn on_heap(&self, u: f64) -> usize {
        (0..self.fish).filter(|i| u >= self.out(*i) + 0.4).count()
    }
}

/// The last stand's seal (0 to 16).
pub(super) fn orca(u: f64, b: &Bribe) -> Act {
    let thin = go(u, 5.05, 5.05 + 1.5);
    let fat = b.fat * (1.0 - thin) + b.again * go(u, 15.3, 16.0);
    if u < 4.75 {
        // it follows the fin with its eyes, sinks lower and lower, and at 4 it does not look any more
        let fear = go(u, 1.0, 3.6);
        let mut p = Pose::REST.mix(&Pose::SQUASH, 0.8 * fear);
        p.head[4] -= 38.0 * go(u, 0.8, 1.6) * (0.55 + 0.45 * dm::sin(TAU * (u - 1.0) / 3.0));
        p.head[4] *= 1.0 - go(u, 3.7, 3.95);
        p = p.mix(&Pose::HIDE, go(u, 3.75, 4.0) * (1.0 - go(u, 4.5, 4.7)));
        p.over = if (3.86..4.6).contains(&u) { 1.0 } else { 0.0 };
        let shake = 1.1 * fear * dm::sin(TAU * 5.0 * u) * (1.0 - held(u, 3.95, 4.55, 0.1));
        let mut q = Seal::new(p, turning(b.was, b.yaw, u, 0.05, 0.5), fat);
        if (3.9..4.55).contains(&u) {
            q.eyes = Eyes::Shut;
        }
        return Act::nose(&q).moved((shake, 0.0));
    }
    if u < 7.5 {
        // the ball goes to the tail, the fish come out
        let there = go(u, 4.75, 5.0) * (1.0 - go(u, 7.0, 7.4));
        let mut p = keyed(
            u,
            &[
                (4.75, Pose::REST.mix(&Pose::SQUASH, 0.8)),
                (5.0, Pose::COUGH),
                (7.0, Pose::COUGH),
                (7.4, Pose::REST),
            ],
        );
        let mut mouth = 0.0_f64;
        let mut heave = 0.0_f64;
        let mut fish = Vec::new();
        for i in 0..b.fish.max(1) {
            let v = u - b.out(i);
            let quick = (1.5 / b.fish.max(1) as f64).min(0.36);
            mouth = mouth.max(held(v, -0.4 * quick, 0.7 * quick, 0.3 * quick));
            heave = heave.max(hump(v, -0.5 * quick, 0.6 * quick));
            if (0.0..0.4).contains(&v) {
                fish.push((i, v / 0.4));
            }
        }
        for q in &mut p.spine[2..5] {
            q[2] += 3.0 * heave;
        }
        p.head[2] -= 4.0 * heave;
        p.head[0] += 3.0 * heave;
        let mut q = Seal::new(p, b.yaw, fat);
        q.mouth = 1.35 * mouth;
        if mouth > 0.4 {
            q.eyes = Eyes::Shut;
        }
        let mut a = Act::nose(&q);
        let (n, t) = (a.on_nose(), a.on_tail());
        let k = 4.0 * 20.0 * there * (1.0 - there);
        let ball = between(n, t, there);
        a.ball = Some((ball.0, ball.1 - k));
        let m = a.places().mouth;
        for (i, t) in fish {
            // each a little to the side of the one before
            let to = (b.heap.0 + 7.0 * ((i % 3) as f64 - 1.0), b.heap.1 - 4.0);
            let p = between(m, to, t);
            a.fish.push(coming_out(m, (p.0, p.1 - 4.0 * 13.0 * t * (1.0 - t)), t));
        }
        return a;
    }
    // that one! ... and then it stands as the orca stands
    let to_enemy = go(u, 7.6, 7.95);
    let to_orca = go(u, 9.5, 9.95);
    let y = b.yaw + (wound(b.enemy, b.yaw) - b.yaw) * to_enemy;
    let y = y + (wound(b.orca, y) - y) * to_orca;
    let tap = hump(u, 11.0, 11.45) + hump(u, 12.0, 12.45);
    let mut p = keyed(
        u,
        &[
            (7.5, Pose::REST),
            (7.75, Pose::SQUASH),
            (8.0, Pose::POINT),
            (9.1, Pose::POINT),
            (9.5, Pose::REST),
            (10.0, Pose::POSE),
            (13.0, Pose::POSE),
            (13.4, Pose::TOSS),
            (13.9, Pose::TOSS),
            (14.1, Pose::SQUASH),
            (14.6, Pose::REST),
        ],
    );
    // twice more with the flipper: that one
    let poke = hump(u, 8.3, 8.6) + hump(u, 8.6, 8.9);
    p.near[0] -= 9.0 * poke;
    let push = hump(u, 10.9, 11.1) + hump(u, 11.9, 12.1);
    p.head[2] += 4.0 * push;
    let mut mouth = 0.0;
    if u > 14.9 {
        // it claps, and all the fish of the stands come down on it
        let on = held(u, 14.9, 16.0, 0.2);
        let t = ((u - 14.9) * 3.0).rem_euclid(1.0);
        let shut = held(t, 0.2, 0.8, 0.2);
        let mut open = Pose::CLAP;
        open.near = [15.0, 17.0, 4.0, 6.0];
        open.far = open.near;
        p = Pose::REST.mix(&open.mix(&Pose::CLAP, shut), on);
        mouth = on * (0.55 + 0.45 * shut);
    }
    let mut q = Seal::new(p, y, fat);
    q.mouth = mouth;
    if (14.0..14.3).contains(&u) {
        q.eyes = Eyes::Shut;
    }
    let mut a = Act::nose(&q);
    a.ball = a.ball.map(|p| (p.0, p.1 - 9.0 * tap));
    if u > 15.2 {
        let v = (u - 15.2) / 0.27;
        a.fig = a.fig.swallowing(1.15 * v.rem_euclid(1.0) - 0.08);
    }
    a
}

// ------------------------------------------------------------------------------------------------------------ the end

/// It has won (8 beats): it bows, the ball rolls off its nose, the tail saves it. Did anybody see? `yaw` is best 0 or a half turn.
pub(super) fn win(u: f64, fat: f64, yaw: f64) -> Act {
    let side = if dm::cos(yaw) < 0.0 { -1.0 } else { 1.0 };
    // where the ball is when the tail has it: a hand's breadth in front, four pixels over the floor
    let saved = (46.0 * side, -BALL - 3.0);
    let deep = Pose::DIP.mix(&Pose::BOW, 0.35);
    if u < 2.8 {
        let p = keyed(
            u,
            &[
                (0.0, Pose::WAIT),
                (0.12, Pose::SQUASH),
                (0.45, Pose::REST),
                (0.9, Pose::REST.mix(&Pose::DIP, 0.7)),
                (1.3, Pose::REST.mix(&Pose::DIP, 0.7)),
                (1.65, Pose::REST),
                (2.4, deep),
            ],
        );
        let mut q = Seal::new(p, yaw, fat);
        if (0.8..1.45).contains(&u) || u > 2.0 {
            q.eyes = Eyes::Shut;
        }
        let a = Act::nose(&q);
        return a.leaning(0.25 * side * go(u, 2.3, 2.8));
    }
    let off = Act::nose(&Seal::new(deep, yaw, fat)).on_nose();
    if u < 4.0 {
        // it rolls over the nose and drops, slowly; the seal notices late
        let t = part(u, 2.8, 3.95);
        let ball = (
            off.0 + (saved.0 - off.0) * t,
            off.1 + (saved.1 - off.1) * t * t * t - 5.0 * hump(t, 0.0, 0.6),
        );
        let turn = go(u, 3.62, 3.95);
        let p = keyed(
            u,
            &[(2.8, deep), (3.4, Pose::BOW), (3.62, Pose::BOW), (3.93, Pose::SAVE)],
        );
        let mut q = Seal::new(p, yaw + side * PI * turn, fat);
        q.eyes = if u < 3.45 { Eyes::Shut } else { Eyes::Open };
        let a = Act::nose(&q);
        let end = save_shift(fat, yaw, side, saved);
        return Act { ball: Some(ball), ..a }
            .leaning(side * (0.25 + 1.3 * t))
            .shifted((end.0 * turn, end.1 * turn));
    }
    let end = save_shift(fat, yaw, side, saved);
    if u < 7.0 {
        // nothing moves; then the head goes left, and right
        let look = keyed_at(
            u,
            &[
                (5.0, -42.0),
                (5.2, 8.0),
                (5.7, 8.0),
                (6.0, -95.0),
                (6.6, -95.0),
                (6.9, -42.0),
            ],
        );
        let mut p = Pose::SAVE;
        p.head[4] = look;
        let a = Act::nose(&Seal::new(p, yaw + side * PI, fat)).shifted(end);
        return Act { ball: Some(saved), ..a }.leaning(1.55 * side);
    }
    // a flick, and it is back on its nose; a very small nod
    let back = go(u, 7.02, 7.45);
    let nod = hump(u, 7.62, 7.95);
    let mut flick = Pose::SAVE;
    flick.tail[0] = 1.2;
    let p = keyed(
        u,
        &[
            (7.0, Pose::SAVE),
            (7.1, flick),
            (7.4, Pose::WAIT),
            (7.5, Pose::SQUASH),
            (7.65, Pose::REST),
        ],
    )
    .mix(&Pose::DIP, 0.4 * nod);
    let q = Seal::new(p, yaw + side * PI * (1.0 - back), fat);
    let a = Act::nose(&q).shifted((end.0 * (1.0 - back), end.1 * (1.0 - back)));
    let t = part(u, 7.05, 7.42);
    let n = a.on_nose();
    let b = between(saved, n, t);
    Act {
        ball: Some((b.0, b.1 - 4.0 * 34.0 * t * (1.0 - t))),
        ..a
    }
    .leaning(1.55 * side * (1.0 - t))
}

/// How far the seal lies back so that the end of its tail is under the ball it has saved.
fn save_shift(fat: f64, yaw: f64, side: f64, saved: P2) -> P2 {
    let t = Act::nose(&Seal::new(Pose::SAVE, yaw + side * PI, fat)).on_tail();
    (saved.0 - t.0 + 4.0 * side, saved.1 - t.1)
}

/// It has lost (7 beats): it looks up at where its ball was, falls on its back and plays dead, looks whether we are looking, and
/// slides out under the ropes. `out` is where to, from its place; it is there at 7.
pub(super) fn loss(u: f64, fat: f64, yaw: f64, out: P2) -> Act {
    if u < 3.0 {
        let p = keyed(
            u,
            &[
                (0.0, Pose::REST),
                (0.15, Pose::SQUASH),
                (0.8, Pose::WAIT),
                (2.6, Pose::WAIT),
                (3.0, Pose::SQUASH),
            ],
        );
        let mut q = Seal::new(p, yaw, fat);
        q.pose.near = Pose::REST.near;
        q.pose.far = Pose::REST.far;
        if (0.05..0.3).contains(&u) || (1.5..1.62).contains(&u) || (2.1..2.2).contains(&u) {
            q.eyes = Eyes::Shut;
        }
        return Act::bare(&q);
    }
    if u < 5.2 {
        let p = keyed(
            u,
            &[
                (3.0, Pose::SQUASH),
                (3.4, Pose::DEAD),
                (4.15, Pose::DEAD),
                (4.4, Pose::PEEK),
                (4.95, Pose::PEEK),
                (5.08, Pose::DEAD),
            ],
        );
        let mut q = Seal::new(p, yaw, fat);
        (q.eyes, q.tongue) = match u {
            u if u < 3.25 => (Eyes::Open, false),
            u if (4.3..5.0).contains(&u) => (Eyes::One, false),
            _ => (Eyes::Dead, true),
        };
        return Act::bare(&q).lifted(10.0 * hump(u, 3.0, 3.4) + 2.5 * hump(u, 3.4, 3.6));
    }
    // it rolls over and is off, as if nothing had been
    let there = yaw_along(out);
    let y = yaw + (wound(there, yaw) - yaw) * go(u, 5.4, 5.8);
    let p = keyed(u, &[(5.2, Pose::DEAD), (5.55, Pose::SQUASH), (5.85, Pose::SLIDE)]);
    let mut q = Seal::new(p, y, fat);
    q.pose.head[3] += 6.0 * go(u, 5.2, 5.6);
    if u < 5.35 {
        q.eyes = Eyes::Dead;
    }
    let t = part(u, 5.7, 7.0);
    Act::bare(&q).moved((out.0 * t * t, out.1 * t * t))
}

/// Where a fish from the stands is, `t` from 0 (thrown) to 1 (at the mouth: from there on it is [`Act::eating`]'s, 0). It comes in
/// from in front of the seal, past the ball, `high` pixels of bow, and turns over once. `mouth` and `yaw` are the seal's.
pub(super) fn thrown(from: P2, mouth: P2, yaw: f64, t: f64, high: f64, long: f64) -> Fish {
    let t = t.clamp(0.0, 1.0);
    let front = if dm::cos(yaw) < 0.0 { -1.0 } else { 1.0 };
    // the way out of the mouth, and where the fish's middle is when the seal gets hold of it
    let d = (0.88 * front, -0.47);
    let to = (mouth.0 + d.0 * 0.45 * long, mouth.1 + 1.0 + d.1 * 0.45 * long);
    let via = (to.0 + d.0 * (60.0 + high), to.1 + d.1 * (60.0 + high));
    let at = between(between(from, via, t), between(via, to, t), t);
    Fish {
        at,
        way: dm::atan2(-d.1, -d.0) + front * TAU * (1.0 - t),
        long,
        cut: 99.0,
    }
}
