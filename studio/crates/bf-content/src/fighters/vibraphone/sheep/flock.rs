//! The sheep themselves: the yarn balls that grow legs, the queue on the rope, the ones that jump, and what they leave on
//! the enemy: a number, a z each, the nightcap.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::scene::{AP, R_BALL as R, ROPE_Y};

use super::super::act::Scene;
use super::super::draw::{
    BLUSH, CREAM, INK, P2, Put, W2, WOOL_LINE, cap, dist, dust_ring, lerp, lerp_p, lerp2, line, mix, pop, px, rnd,
    shadow, sprite, ss, tufts, word, yarn, zed,
};
use super::run::{Cap, Fate, Jump, RIGHT, Run, WITNESSES, add, rope_at};

/// How fat the jumpers are: only their wool grows.
const FAT: [&str; 3] = ["SHEEP_52", "SHEEP_62", "SHEEP_72"];
/// Half as high as each is, and where its head's top is from its middle.
const TALL: [f64; 3] = [19.0, 24.0, 29.0];
const HEAD: [P2; 3] = [(16.0, -13.0), (21.0, -18.0), (26.0, -23.0)];
/// A health ring's width round a ball.
pub(super) const RING: f64 = 7.0;
/// The seconds a sheep stands on a head.
const STAND: f64 = 0.07;

/// The rope's top at a place of [`rope_at`].
pub(super) fn on_rope(cam: &Cam, c: f64) -> P2 {
    px(cam, rope_at(c), ROPE_Y[2] - 0.03)
}

/// A throw from `a` to `b`, `lift` pixels over the straight way at its middle.
pub(super) fn arc(a: P2, b: P2, lift: f64, u: f64) -> P2 {
    let p = lerp_p(a, b, u);
    (p.0, p.1 - 4.0 * lift * u * (1.0 - u))
}

/// A spring let go at 0: 1 and swinging to nothing, `hz` times a second.
pub(super) fn spring(age: f64, hz: f64, damp: f64) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    dmath::exp(-damp * age) * dmath::cos(TAU * hz * age)
}

/// Draws what is behind the ring: nothing of it shows below the canvas' back edges.
pub(super) fn behind(cam: &Cam, arr: &mut Img<f32>, c: P2, half: P2, draw: impl FnOnce(&mut Img<f32>)) {
    let (l, m, r) = (
        px(cam, [-AP, AP], 0.0),
        px(cam, [-AP, -AP], 0.0),
        px(cam, [AP, -AP], 0.0),
    );
    let edge = |x: f64| {
        let (a, b) = if x < m.0 { (l, m) } else { (m, r) };
        a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0).max(1e-6)
    };
    let span = |c: f64, h: f64, n: usize| {
        let a = (c - h).floor().clamp(0.0, n as f64);
        a as usize..(c + h).ceil().clamp(a, n as f64) as usize
    };
    let mut kept: Vec<(usize, [f32; 3])> = Vec::new();
    for y in span(c.1, half.1, arr.h) {
        for x in span(c.0, half.0, arr.w) {
            if y as f64 + 0.5 >= edge(x as f64 + 0.5) {
                let i = (y * arr.w + x) * 3;
                kept.push((i, [arr.data[i], arr.data[i + 1], arr.data[i + 2]]));
            }
        }
    }
    draw(arr);
    for (i, v) in kept {
        arr.data[i..i + 3].copy_from_slice(&v);
    }
}

/// A sheep in flight: its middle, how it is squashed, how it is turned, the floor under it and how high it is over that
/// (pixels).
#[derive(Clone, Copy, Debug)]
pub(super) struct Flying {
    pub(super) c: P2,
    pub(super) k: P2,
    pub(super) th: f64,
    pub(super) left: bool,
    pub(super) floor: Option<P2>,
    pub(super) bare: bool,
    /// The floor it runs on, once it does (else it is in the air, over everything).
    pub(super) on: Option<W2>,
}

impl Run {
    /// Which way a jumper from the rope place `c` goes on the picture.
    pub(super) fn way(c: f64) -> f64 {
        if c < 0.0 { 1.0 } else { -1.0 }
    }

    pub(super) fn fat(i: usize) -> usize {
        i.min(FAT.len() - 1)
    }

    /// Where jumper `i` is in the air at `t`, before anything has become of it.
    fn coming(&self, s: &Scene<'_>, i: usize, j: &Jump, t: f64) -> Flying {
        let cam = s.cam();
        let n = Self::fat(i);
        let from = on_rope(cam, j.c);
        let ball = s.ball_r(j.to) + RING;
        // onto the head; or a nose on the floor; or, if nothing came of it, over everything
        let to = match j.fate {
            Fate::Dud => {
                let f = px(cam, j.to, 0.0);
                (f.0, f.1 - TALL[n] + 2.0)
            }
            Fate::Open => {
                let e = px(cam, j.to, R);
                (e.0, e.1 - ball - TALL[n] - 26.0)
            }
            _ => {
                let e = px(cam, j.to, R);
                (e.0, e.1 - ball - TALL[n] + 2.0)
            }
        };
        let u = ((t - j.t0) / (j.t1 - j.t0).max(1e-3)).clamp(0.0, 1.0);
        let c = arc((from.0, from.1 - 10.0), to, 46.0, u);
        // it puffs up as it leaves the rope
        let k = lerp(0.42, 1.0, pop(u / 0.45));
        let way = Self::way(j.c);
        let dive = if j.fate == Fate::Dud {
            0.75 * ss(0.45, 0.95, u)
        } else {
            0.0
        };
        let q = lerp2(rope_at(j.c), j.to, u);
        Flying {
            c,
            k: (k * (1.0 + 0.06 * (1.0 - u)), k),
            th: way * (dive + 0.16 * (u - 0.5)),
            left: way < 0.0,
            floor: Some(px(cam, q, 0.0)),
            bare: false,
            on: None,
        }
    }

    /// The way out over the other side: from `a` on, `u` 0 to 1; and how long it takes jumper `i`. (The last one is quick,
    /// and out of the wolf's light.)
    fn going(&self, i: usize, a: P2, way: f64, u: f64) -> P2 {
        let b = (if way > 0.0 { W as f64 + 48.0 } else { -48.0 }, a.1 - 6.0);
        arc(a, b, if i + 1 == self.wolf { 78.0 } else { 58.0 }, u)
    }

    fn going_time(&self, i: usize) -> f64 {
        if i + 1 == self.wolf {
            (0.78 * self.beat).max(0.3)
        } else {
            (1.05 * self.beat).max(0.36)
        }
    }

    /// Where jumper `i` is at `t`, if it is about.
    pub(super) fn flying(&self, s: &Scene<'_>, i: usize) -> Option<Flying> {
        let j = &self.jumps[i];
        let (t, b, cam) = (s.t, self.beat, s.cam());
        if j.wolf || t < j.t0 {
            return None;
        }
        let way = Self::way(j.c);
        let n = Self::fat(i);
        if t < j.t.min(j.t1) {
            return Some(self.coming(s, i, j, t));
        }
        let age = t - j.t.min(j.t1);
        let last = self.coming(s, i, j, j.t.min(j.t1));
        match j.fate {
            Fate::Boing(_) | Fate::Open => {
                let stand = if j.fate == Fate::Open { 0.0 } else { STAND };
                let u = (age - stand) / self.going_time(i);
                if u >= 1.0 {
                    return None;
                }
                let sq = if stand > 0.0 { spring(age, 4.0, 9.0) } else { 0.0 };
                let k = (1.0 + 0.24 * sq, 1.0 - 0.34 * sq);
                let c = self.going(i, last.c, way, u.max(0.0));
                let q = add(j.to, RIGHT, way * 6.5 * u.max(0.0));
                let on = q.iter().all(|v| v.abs() < AP);
                Some(Flying {
                    c: (c.0, c.1 + 0.34 * sq * TALL[n]),
                    k,
                    th: way * 0.22 * (u.max(0.0) - 0.35),
                    floor: on.then(|| px(cam, q, 0.0)),
                    ..last
                })
            }
            Fate::Dud => {
                // it stands on its nose for a moment, kicking, and then thinks better of it
                let up = 0.62 * b;
                if age < up {
                    let sq = spring(age, 5.0, 10.0);
                    let kick = 0.07 * dmath::sin(TAU * age / 0.13);
                    return Some(Flying {
                        c: (last.c.0, last.c.1 + 6.0 * sq),
                        k: (1.0 + 0.2 * sq, 1.0 - 0.25 * sq),
                        th: way * (0.75 + kick),
                        on: Some(j.at),
                        ..last
                    });
                }
                let u = (age - up) / self.going_time(i);
                (u < 1.0).then(|| Flying {
                    c: self.going(i, last.c, way, u),
                    k: (1.0, 1.0),
                    th: way * lerp(0.75, 0.0, ss(0.0, 0.3, u)),
                    floor: None,
                    ..last
                })
            }
            Fate::Shorn => {
                // bare, down to the floor, and off home as fast as it can
                let foot = {
                    let f = px(cam, j.at, 0.0);
                    (f.0, f.1 - 17.0)
                };
                let fall = 0.2;
                if age < fall {
                    let u = age / fall;
                    return Some(Flying {
                        c: lerp_p(last.c, foot, u * u),
                        k: (1.0, 1.0),
                        th: way * 0.3 * (1.0 - u),
                        floor: Some((foot.0, foot.1 + 17.0)),
                        bare: true,
                        ..last
                    });
                }
                let home = on_rope(cam, j.c);
                let rope = rope_at(j.c);
                let foot_at = lerp2(rope, j.at, 0.25);
                let near = {
                    let f = px(cam, foot_at, 0.0);
                    (f.0, f.1 - 17.0)
                };
                let (a, dur) = (age - fall, 0.55 * b);
                let wait = 0.35 * b;
                if a < wait {
                    // (it looks down at itself)
                    let sq = spring(a, 5.0, 9.0);
                    return Some(Flying {
                        c: (foot.0, foot.1 + 5.0 * sq),
                        k: (1.0 + 0.2 * sq, 1.0 - 0.3 * sq),
                        th: 0.0,
                        floor: Some((foot.0, foot.1 + 17.0)),
                        bare: true,
                        on: Some(j.at),
                        ..last
                    });
                }
                let a = a - wait;
                if a < dur {
                    let c = lerp_p(foot, near, a / dur);
                    return Some(Flying {
                        c: (c.0, c.1 - 5.0 * dmath::sin(TAU * a / 0.16).abs()),
                        k: (1.0, 1.0),
                        th: 0.0,
                        left: !last.left,
                        floor: Some((c.0, c.1 + 17.0)),
                        bare: true,
                        on: Some(lerp2(j.at, foot_at, a / dur)),
                    });
                }
                let u = (a - dur) / 0.42;
                (u < 1.0).then(|| {
                    let b = (home.0 - 26.0 * way, home.1 + 62.0);
                    Flying {
                        c: arc(near, b, 62.0, u),
                        k: (1.0, 1.0),
                        th: 0.0,
                        left: !last.left,
                        floor: None,
                        bare: true,
                        on: Some(rope),
                    }
                })
            }
        }
    }

    /// Draws jumper `i`.
    pub(super) fn draw_flying(&self, s: &Scene<'_>, arr: &mut Img<f32>, i: usize) {
        let Some(y) = self.flying(s, i) else {
            return;
        };
        let j = &self.jumps[i];
        let n = Self::fat(i);
        let put = Put {
            k: y.k,
            left: y.left,
            th: y.th,
            pale: true,
            ..Put::default()
        };
        if y.bare {
            let age = s.t - j.t;
            let over = age > 0.2 + 0.9 * self.beat + 0.2;
            let f = |arr: &mut Img<f32>| sprite("SHORN_50").draw(arr, y.c, &put);
            if over {
                behind(s.cam(), arr, y.c, (32.0, 28.0), f);
            } else {
                f(arr);
            }
            return;
        }
        sprite(FAT[n]).draw(arr, y.c, &put);
        // the last one brings the nightcap
        let wears = |c: &Cap| c.by == i && (c.thrown + 0.55 * self.beat..c.on).contains(&s.t);
        if self.cap.as_ref().is_some_and(wears) {
            let f = if y.left { -1.0 } else { 1.0 };
            let head = (y.c.0 + HEAD[n].0 * f * y.k.0, y.c.1 + HEAD[n].1 * y.k.1);
            cap(arr, head, 0.85, !y.left, 0.0, 1.0);
        }
    }

    /// The wool of the ones that are shorn, all at once, and what they say; what the one on its nose thinks.
    pub(super) fn draw_mishaps(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        for (i, j) in self.jumps.iter().enumerate().filter(|(_, j)| j.fate == Fate::Dud) {
            let (age, off) = (s.t - j.t, 0.95 * self.beat);
            if (0.0..off).contains(&age) {
                let k = pop(age / 0.12) * (1.0 - ss(off - 0.08, off, age));
                let at = self.coming(s, i, j, j.t).c;
                word(arr, "?", (at.0, at.1 - 44.0), 3, k, [CREAM, BLUSH], 1.0);
            }
        }
        for (i, j) in self.jumps.iter().enumerate().filter(|(_, j)| j.fate == Fate::Shorn) {
            let age = s.t - j.t;
            if !(0.0..1.2).contains(&age) {
                continue;
            }
            tufts(arr, self.coming(s, i, j, j.t).c, age, 14, 40 + i as u64);
            let off = 1.3 * self.beat;
            if let Some(y) = self.flying(s, i).filter(|_| (0.24..off).contains(&age)) {
                let k = pop((age - 0.24) / 0.1) * (1.0 - ss(off - 0.08, off, age));
                word(arr, "BAA!", (y.c.0, y.c.1 - 33.0), 2, k, [CREAM, BLUSH], 1.0);
            }
        }
    }

    /// The shadows of the ones in the air, and the dust and the wool of the ones that came down.
    pub(super) fn draw_below(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        for (i, j) in self.jumps.iter().enumerate() {
            if let Some((f, y)) = self.flying(s, i).and_then(|y| y.floor.map(|f| (f, y))) {
                let high = ((f.1 - y.c.1) / 120.0).clamp(0.0, 1.0);
                let r = (22.0 + 4.0 * Self::fat(i) as f64) * y.k.0.min(1.0) * (1.0 - 0.45 * high);
                shadow(arr, f, r, 0.36 * r, 0.42);
            }
            if j.fate == Fate::Dud {
                dust_ring(arr, s.cam(), j.at, s.t - j.t, 0.5, 9, 0.9, 71 + i as u64);
            }
        }
    }

    /// The yarn balls that grow legs, and everybody on the rope.
    pub(super) fn draw_queue(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let mut all: Vec<(P2, usize)> = (0..self.wolf + 1 + WITNESSES)
            .filter(|&j| self.jumps.get(j).is_none_or(|v| s.t < v.t0))
            .map(|j| (on_rope(s.cam(), self.queue(j, s.t).0), j))
            .collect();
        all.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
        for (_, j) in all {
            self.draw_waiting(s, arr, j);
        }
    }

    fn draw_waiting(&self, s: &Scene<'_>, arr: &mut Img<f32>, j: usize) {
        let (cam, b, t) = (s.cam(), self.beat, s.t);
        let (c, hop) = self.queue(j, t);
        let feet = on_rope(cam, c);
        let left = Self::way(c) < 0.0;
        let one = |arr: &mut Img<f32>, name: &str, at: P2, k: P2| {
            sprite(name).draw(
                arr,
                (at.0, at.1 - 9.5 * k.1),
                &Put {
                    k,
                    left,
                    pale: true,
                    ..Put::default()
                },
            );
        };
        // they come: a yarn ball grows legs and hops up; the others climb up from behind the ring
        let a = (t - self.t0) / b;
        if let Some(&y) = self.yarn.get(j)
            && a < 0.85
        {
            let foot = px(cam, y, 0.0);
            let wake = 0.05 * j as f64;
            let legs = ss(0.08 + wake, 0.28 + wake, a);
            let head = a > 0.4 + wake;
            let shake = 1.4 * dmath::sin(TAU * a / 0.09) * (1.0 - legs);
            let u = ((a - 0.48 - wake) / (0.34 - wake)).clamp(0.0, 1.0);
            if u <= 0.0 {
                shadow(arr, (foot.0, foot.1 + 1.0), 9.0, 4.0, 0.4);
            }
            if head {
                let k = lerp(0.75, 1.0, pop((a - 0.4 - wake) / 0.08));
                one(arr, "SHEEP_26", arc(foot, feet, 26.0, u), (k, k));
            } else {
                let up = 6.0 * legs;
                for (x, d) in [(-4.5, -1.5), (-1.5, 0.5), (1.5, -0.5), (4.5, 1.5)] {
                    let (p, q) = ((foot.0 + x, foot.1 - up - 2.0), (foot.0 + x + d * legs, foot.1 + 0.5));
                    line(arr, p, q, 3.0, INK, legs);
                }
                yarn(arr, (foot.0 + shake, foot.1 - 7.0 - up), 7.0, 0.4, (1.0, 1.0), 1.0);
            }
            return;
        }
        let late = j.saturating_sub(self.yarn.len()) as f64;
        let come = (a - 0.16 - 0.11 * late) / 0.4;
        if j >= self.yarn.len() && come < 1.0 {
            if come > 0.0 {
                let from = (feet.0 - 10.0 * Self::way(c), feet.1 + 66.0);
                let at = arc(from, feet, 26.0, come);
                let f = |arr: &mut Img<f32>| one(arr, "SHEEP_26", at, (1.0, 1.0));
                if come < 0.8 {
                    behind(cam, arr, (at.0, at.1 - 10.0), (18.0, 16.0), f);
                } else {
                    f(arr);
                }
            }
            return;
        }
        // the snap, or the end: whoever still waits is down behind the ring
        let place = (j as f64 - self.wolf as f64).max(0.0);
        let fled = (t - self.broken() - 0.05 * place) / 0.5;
        if fled >= 1.0 {
            return;
        }
        if fled > 0.0 {
            let to = (feet.0 - 16.0 * Self::way(c), feet.1 + 72.0);
            let at = arc(feet, to, 30.0, fled);
            let f = |arr: &mut Img<f32>| one(arr, "SHEEP_26E", at, (1.0, 1.0));
            behind(cam, arr, (at.0, at.1 - 10.0), (18.0, 16.0), f);
            return;
        }
        // the two behind the wolf see its shadow, and back away in small steps
        if let Some(h) = self.hang.filter(|h| t > h.still && j > self.wolf) {
            let see = t - h.still - 0.16 * b - 0.05 * place;
            if see > 0.0 {
                let step = |at: f64| ((see - at * b) / (0.16 * b)).clamp(0.0, 1.0);
                let steps = [step(0.36), step(0.62), step(0.88)];
                let back = steps.iter().map(|u| ss(0.0, 1.0, *u)).sum::<f64>() * 0.26;
                let lift: f64 = steps.iter().map(|u| 4.0 * u * (1.0 - u)).sum();
                let at = on_rope(cam, c + self.line * back);
                // a start, then very still
                let start = 5.0 * dmath::sin(PI * (see / 0.12).clamp(0.0, 1.0));
                one(arr, "SHEEP_26E", (at.0, at.1 - start - 3.0 * lift), (1.0, 1.0));
                return;
            }
        }
        // waiting: a little bob on the beat; the next one crouches
        let to_go = self.jumps.get(j).map_or(f64::MAX, |v| v.t0 - t);
        let crouch = ss(0.24 * b, 0.02 * b, to_go);
        let bob = if hop > 0.0 {
            6.0 * hop
        } else {
            (dmath::sin(TAU * (t / b + 0.23 * rnd(j as u64, 5))) > 0.55) as u8 as f64
        };
        let at = (feet.0, feet.1 - bob);
        one(arr, "SHEEP_26", at, (1.0 + 0.16 * crouch, 1.0 - 0.26 * crouch));
        if let Some(c) = self.cap.filter(|c| c.by == j && t >= c.thrown + 0.55 * b) {
            let f = if left { -1.0 } else { 1.0 };
            let _ = c;
            cap(arr, (at.0 + 8.0 * f, at.1 - 16.0 + 4.0 * crouch), 0.65, !left, 0.0, 1.0);
        }
    }

    /// The number a landing sheep leaves over the enemy: until the next one, or a little more than a beat.
    pub(super) fn draw_count(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        for (i, j) in self.jumps.iter().enumerate() {
            let Fate::Boing(n) = j.fate else { continue };
            let next = self
                .jumps
                .iter()
                .skip(i + 1)
                .find(|v| matches!(v.fate, Fate::Boing(_)))
                .map_or(f64::MAX, |v| v.t)
                .min(self.hang.map_or(f64::MAX, |h| h.still));
            let off = (j.t + 1.25 * self.beat).min(next);
            let age = s.t - j.t;
            if age < 0.0 || s.t >= off {
                continue;
            }
            let e = px(s.cam(), j.at, R);
            let up = e.1
                - s.ball_r(j.at)
                - RING
                - if self.cap.is_some_and(|c| c.by == i) {
                    40.0
                } else {
                    27.0
                }
                - 7.0 * ss(0.0, 0.5, age)
                - 8.0 * ss(off - 0.1, off, s.t);
            let k = pop((age + 0.03) / 0.13) * (1.0 - 0.6 * ss(off - 0.1, off, s.t));
            word(arr, &n.to_string(), (e.0, up), 5, k, [CREAM, BLUSH], 1.0);
        }
    }

    /// A z for each one that counted, over the enemy's shoulder at the Vibraphone's side; the bite sends them flying.
    pub(super) fn draw_zs(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let e = s.foe_px();
        // at the side the hits' numbers do not go to (the Vibraphone's), but not over its ball; as the two pass each other
        // the z's glide over the enemy's head to the other side
        let me = s.me_px();
        let over_me = |side: f64| 1.0 - ss(35.0, 65.0, dist((e.0 + side * 30.0, e.1 - 45.0), me));
        let side = ((me.0 - e.0) / 16.0).clamp(-1.0, 1.0) + 2.0 * (over_me(-1.0) - over_me(1.0));
        let side = side.clamp(-1.0, 1.0);
        let off = self.broken();
        let boings = self
            .jumps
            .iter()
            .filter(|j| matches!(j.fate, Fate::Boing(_)) && j.t <= s.t);
        for (i, j) in boings.enumerate() {
            let i = i as f64;
            let u = ((s.t - j.t - 0.1) / 0.2).clamp(0.0, 1.0);
            let sway = 2.0 * dmath::sin(PI * s.t / self.beat + 1.3 * i);
            let home = (
                e.0 + side * (25.0 + 5.0 * i) + sway,
                e.1 - 31.0 - 14.0 * i - 16.0 * (1.0 - side.abs()),
            );
            let start = (e.0 + side * 10.0, e.1 - 20.0);
            let p = lerp_p(start, home, pop(u));
            let gone = ((s.t - off) / 0.3).clamp(0.0, 1.0);
            let p = (p.0 + side * 34.0 * gone, p.1 - 40.0 * gone);
            let size = (8.0 + 2.0 * i) * u * (1.0 - gone);
            if size > 2.0 {
                zed(arr, p, size, 1.0);
            }
        }
    }

    /// The wool on the floor where a sheep was shorn.
    pub(super) fn draw_wool(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        for (i, j) in self.jumps.iter().enumerate().filter(|(_, j)| j.fate == Fate::Shorn) {
            wool(arr, s.cam(), j.at, s.t - j.t, 4.0 * self.beat, 5, 60 + 9 * i as u64);
        }
    }
}

/// Tufts that have sunk to the floor round `at`, `age` seconds after they were torn off; they lie for `stay` seconds.
pub(super) fn wool(arr: &mut Img<f32>, cam: &Cam, at: W2, age: f64, stay: f64, n: usize, seed: u64) {
    for i in 0..n {
        let s = seed + 3 * i as u64;
        let down = 0.55 + 0.35 * rnd(s, 1);
        let k = ss(down - 0.12, down, age) * (1.0 - ss(stay, stay + 0.4, age));
        if k <= 0.05 {
            continue;
        }
        let a = (i as f64 + 0.6 * rnd(s, 2)) / n as f64 * TAU;
        let q = add(at, [dmath::cos(a), dmath::sin(a)], 0.35 + 0.45 * rnd(s, 3));
        let c = px(cam, q, 0.0);
        let r = (3.2 + 1.8 * rnd(s, 4)) * k;
        tuft(arr, c, r);
    }
}

/// One tuft lying on the floor.
fn tuft(arr: &mut Img<f32>, c: P2, r: f64) {
    use super::super::draw::{WOOL, WOOL_SHADE, oval};
    let c = (c.0.round(), c.1.round());
    oval(arr, (c.0 + 1.0, c.1 + 1.5), r + 2.2, 0.7 * r + 1.6, INK, 1.0);
    oval(arr, (c.0, c.1), r + 1.0, 0.7 * r + 1.0, INK, 1.0);
    oval(arr, (c.0 - 0.5 * r, c.1), 0.65 * r, 0.6 * r, WOOL, 1.0);
    oval(arr, (c.0 + 0.45 * r, c.1 + 0.1 * r), 0.6 * r, 0.55 * r, WOOL_SHADE, 1.0);
    oval(
        arr,
        (c.0, c.1 - 0.25 * r),
        0.65 * r,
        0.55 * r,
        mix(WOOL, WOOL_LINE, 0.08),
        1.0,
    );
}
