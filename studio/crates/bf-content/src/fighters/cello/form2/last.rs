//! LAST TRY, HONEST, drawn. The smallest apple of the fight swells until it is as big as the ring is wide, the Cello leans out
//! over the ropes behind the biggest bow it has, nothing makes a sound, the worm shows the white flag: BULLSEYE! The house is
//! up. Then the music stops, the confetti stands still in the air, and the crosshair, which has shaken on the fruit all fight
//! long, slides down on to the ball and does not shake any more. The feather in its hat was the second arrow. Three blows.
//!
//! Every time in here is counted in beats from the special's start, as the fight counts them (`bf-sim`, `cello/last.rs`).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Fruit, Hands, Pose, Scene};
use super::kit::{Arrow, Bow, EDGE, LOW, PALE, Put, STD, STRUNG, Tip, angle, dirp, lerp_a, quiver, sprite, twang};
use super::pen::{
    P2, W2, WHITE, arc, deep, dim, dist, dust_ring, fill, lerp, lerp_p, line, oval, pop, put, px, rnd, round, shadow,
    spring, ss, star, text_w, word,
};
use super::shot::{SAID, Shots, draw_fruit, sweat};

/// Beats from the start: the apple swells three times, the note stops, it is through the apple, the music stops, the three
/// blows, it is over.
const PRESS: [f64; 3] = [1.0, 2.0, 3.0];
const HUSH: f64 = 4.75;
const BULL: f64 = 6.0;
const CUT: f64 = 11.9;
const DUM: [f64; 3] = [16.0, 17.0, 18.0];
/// The crosshair comes down on to the ball, and is there; the feather leaves the hat, is an arrow held up high, lies on the
/// bow.
const SLIDES: (f64, f64) = (12.4, 13.4);
const FEATHER: (f64, f64, f64) = (13.5, 14.5, 15.0);
/// The bow is drawn a second time, and let go.
const DRAWS: (f64, f64) = (14.9, 15.55);
const LOOSE: f64 = 15.88;
/// The board turns over this many beats after the arrow is through the apple.
pub(super) const COUNTS: f64 = 3.1;
/// The small board is away until this many beats after it, and the big one comes this many after it.
pub(super) const BIG: f64 = CUT - BULL;
const BOARD: f64 = 2.6;
/// How wide the apple is when it lands and after every swelling, how flat the enemy lies under it then.
const WIDE: [f64; 4] = [20.0, 60.0, 110.0, 178.0];
const FLAT: [(f64, f64); 4] = [(1.0, 1.0), (1.14, 0.8), (1.3, 0.6), (1.46, 0.42)];
/// The apple's sprites with their middles over their feet, their holes, and how wide they are.
const APPLES: [(&str, f64, P2); 4] = [
    ("APPLE_20", 20.0, (15.0, 14.0)),
    ("APPLE_60", 60.0, (48.0, 39.0)),
    ("APPLE_110", 110.0, (88.0, 71.0)),
    ("APPLE_178", 178.0, (140.0, 114.0)),
];
/// Half the height of the big apple's flesh: how far over its foot its middle is.
const MIDDLE: f64 = 77.0;
/// How large the apple's halves are when they clap shut, in the corner.
const SHUT: f64 = 0.8;
/// The light on the word, the apple's flesh, its juice and its pips.
const GOLD: [V3; 2] = [[255.0, 246.0, 190.0], [255.0, 196.0, 54.0]];
const FLESH: [V3; 2] = [[255.0, 246.0, 208.0], [232.0, 208.0, 144.0]];
const PIP: V3 = [96.0, 46.0, 26.0];
const PAPER: [V3; 6] = [
    [255.0, 214.0, 72.0],
    [255.0, 250.0, 238.0],
    [236.0, 60.0, 62.0],
    [104.0, 206.0, 92.0],
    [255.0, 146.0, 70.0],
    [120.0, 200.0, 255.0],
];

/// One of them.
#[derive(Clone, Copy, Debug)]
struct Run {
    /// From when to when it is on; when its first beat was.
    from: f64,
    to: f64,
    t0: f64,
    /// Which side of the picture the Cello is on: -1 the left.
    side: f64,
    /// The Cello's corner, the enemy's place under the apple.
    q: W2,
    e: W2,
    /// The fruit it throws off for the apple.
    was: i64,
    /// When the three blows fell.
    dums: [Option<f64>; 3],
    bull: Option<f64>,
}

/// It.
#[derive(Clone, Debug, Default)]
pub(super) struct Last {
    runs: Vec<Run>,
    beat: f64,
    ko: f64,
    /// The fruit the enemy has had on its head since the last shot.
    kind: i64,
}

// Its layers.
const FLOOR: u32 = 0;
const CORE: u32 = 1;

/// Where the apple is: its foot, how wide it is, how it is squashed, how it leans.
#[derive(Clone, Copy, Debug)]
struct Apple {
    foot: P2,
    wide: f64,
    k: P2,
    th: f64,
}

impl Apple {
    /// The sprite it is drawn with, how that is laid.
    fn put(&self) -> (&'static str, Put<'static>, P2) {
        let (name, wide, hole) = *APPLES.iter().find(|a| self.wide <= a.1 * 1.02).unwrap_or(&APPLES[3]);
        let k = self.wide / wide;
        let o = Put {
            k: (k * self.k.0, k * self.k.1),
            th: self.th,
            pale: true,
            ..Put::default()
        };
        (name, o, hole)
    }

    /// The middle of its flesh.
    fn mid(&self) -> P2 {
        let up = MIDDLE * self.wide / 178.0 * self.k.1;
        (
            self.foot.0 + up * dmath::sin(self.th),
            self.foot.1 - up * dmath::cos(self.th),
        )
    }
}

impl Last {
    /// The one that is on at `t`, and at which beat it is.
    fn on(&self, t: f64) -> Option<(&Run, f64)> {
        let r = self.runs.iter().rev().find(|r| t >= r.from)?;
        (t < r.to && t <= self.ko + 1e-6).then(|| (r, (t - r.t0) / self.beat))
    }

    /// The last one begun, over or not.
    fn since(&self, t: f64) -> Option<(&Run, f64)> {
        let r = self.runs.iter().rev().find(|r| t >= r.from)?;
        Some((r, (t - r.t0) / self.beat))
    }

    /// How the enemy is squashed at beat `b` ([`Foe`](super::act::Pose::does) has it under the apple, relieved, struck).
    fn foe(&self, b: f64, side: f64) -> Ball {
        let z = self.beat;
        let up = Ball::up(0.0);
        if b < BULL + 0.35 {
            let i = PRESS.partition_point(|&p| p <= b);
            let now = FLAT[i];
            let (mut sx, mut sy) = now;
            if i > 0 {
                let age = (b - PRESS[i - 1]) * z;
                let was = FLAT[i - 1];
                let q = spring(age, 4.5, 9.0);
                sx = now.0 + (was.0 - now.0) * q * 1.3;
                sy = (now.1 + (was.1 - now.1) * q).max(0.3);
            }
            // it groans under the weight
            let n = 0.012 * dmath::sin(34.0 * b * z) * f64::from(u8::from(i > 0 && b < HUSH));
            return up.squash(sx - n, sy + n);
        }
        if b < CUT {
            // free: it shoots up tall, then two hops a beat
            let age = (b - BULL - 0.35) * z;
            let free = 0.5 * spring(age, 3.2, 6.0);
            let u = (2.0 * b).rem_euclid(1.0);
            let land = 0.2 * dmath::exp(-9.0 * u) + 0.12 * dmath::exp(-9.0 * (1.0 - u));
            let tall = 0.1 * dmath::sin(PI * u);
            let up = Ball::up(0.0);
            return up.squash(1.0 - 0.6 * free + land - tall, 1.0 + 0.9 * free - land + tall);
        }
        if b < DUM[0] {
            let q = 0.16 * spring((b - CUT - 0.1) * z, 4.0, 9.0);
            // it has seen where the crosshair is
            let small = 0.1 * ss(SLIDES.1, SLIDES.1 + 0.4, b);
            let mut ball = up.squash(1.0 + q + 0.6 * small, 1.0 - q - small);
            if b > SLIDES.1 {
                let w = if ((b * z * 30.0).floor() as i64) % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
                ball.off = [0.028 * w, -0.028 * w];
            }
            return ball;
        }
        if b < DUM[1] {
            let age = (b - DUM[0]) * z;
            let q = 0.42 * spring(age, 2.6, 5.0);
            return Ball {
                turn: -side * 2.6 * ss(DUM[0], DUM[1], b),
                ..up.squash(1.0 - q, 1.0 + 0.8 * q)
            };
        }
        if b < DUM[2] {
            let q = 0.48 * spring((b - DUM[1]) * z, 3.4, 6.0);
            let w = 0.03 * dmath::sin(TAU * 6.0 * b * z);
            return Ball {
                off: [w, -w],
                ..up.squash(1.0 - q, 1.0 + 0.7 * q)
            };
        }
        // between the halves
        let free = ss(DUM[2] * z + HOLDS, DUM[2] * z + HOLDS + 0.08, b * z);
        let q = 0.3 * spring((b - DUM[2]) * z - HOLDS - 0.06, 3.4, 6.0) * free;
        up.squash(lerp(1.4, 1.0 - q, free), lerp(0.42, 1.0 + q, free))
    }

    /// The top of the enemy as it is drawn: its apple stands there.
    fn head(&self, s: &Scene<'_>, r: &Run, b: f64) -> P2 {
        let e = s.foe_px();
        let rad = s.ball_r(s.foe);
        (e.0, e.1 + rad * (1.0 - 2.0 * self.foe(b, r.side).sy) + 2.0)
    }

    /// Where the apple is at beat `b`, until it falls open.
    fn apple(&self, s: &Scene<'_>, r: &Run, b: f64) -> Option<Apple> {
        let z = self.beat;
        let head = self.head(s, r, b);
        if !(0.12..OPENS).contains(&b) {
            return None;
        }
        if b < 0.5 {
            // plip
            let u = (b - 0.12) / 0.38;
            return Some(Apple {
                foot: (head.0, head.1 - 210.0 * (1.0 - u * u)),
                wide: WIDE[0],
                k: (1.0, 1.0),
                th: 3.0 * (1.0 - u),
            });
        }
        let i = PRESS.partition_point(|&p| p <= b);
        let mut a = Apple {
            foot: head,
            wide: WIDE[i],
            k: (1.0, 1.0),
            th: 0.0,
        };
        if i == 0 {
            // it hops once, as light as that
            let u = (b - 0.5) / 0.3;
            if u < 1.0 {
                a.foot.1 -= 7.0 * 4.0 * u * (1.0 - u);
            }
        } else {
            let age = (b - PRESS[i - 1]) * z;
            let u = (age / 0.2).min(1.0);
            a.wide = lerp(WIDE[i - 1], WIDE[i], pop(u)).max(WIDE[i - 1]);
            let q = 0.16 * spring(age - 0.05, 4.0, 7.0);
            a.k = (1.0 + q, 1.0 - q);
        }
        if i < 3 {
            // it takes a breath before it swells again
            let q = ss(PRESS[i] - 0.34, PRESS[i] - 0.06, b);
            a.k = (a.k.0 * (1.0 - 0.1 * q), a.k.1 * (1.0 - 0.14 * q));
            a.th += 0.05 * q * dmath::sin(60.0 * b * z);
        }
        if (BULL..CUT).contains(&b) {
            // the arrow knocks it back; then it dances on the enemy's head
            let age = (b - BULL) * z;
            let q = spring(age, 3.0, 5.0);
            a.foot.0 -= r.side * 9.0 * q;
            a.th -= r.side * 0.1 * q;
            let free = ss(BULL + 0.35, BULL + 0.7, b);
            let u = (2.0 * b - 0.3).rem_euclid(1.0);
            let up = 9.0 * 4.0 * u * (1.0 - u);
            let land = 0.06 * dmath::exp(-8.0 * u);
            a.foot.1 -= free * up;
            a.k = (1.0 + free * land, 1.0 - free * land);
            a.th += free * 0.085 * dmath::sin(PI * b);
        } else if (CUT..DUM[0]).contains(&b) {
            let age = (b - CUT) * z;
            a.th = 0.085 * dmath::sin(PI * CUT) * dmath::exp(-9.0 * age);
        } else if b >= DUM[0] {
            // the enemy is gone from under it: it stays where it was, looks down, and drops
            let e = px(s.cam(), r.e, R);
            let rad = s.ball_r(r.e);
            let floor = px(s.cam(), r.e, 0.0).1 + 3.0;
            let hangs = e.1 - rad + 2.0;
            let u = ((b - FALLS) / (LANDS - FALLS)).clamp(0.0, 1.0);
            a.foot = (e.0, lerp(hangs, floor, u * u));
            let age = (b - DUM[0]) * z;
            a.foot.0 -= r.side * 5.0 * spring(age, 4.0, 8.0);
            a.th = 0.05 * spring(age, 5.0, 6.0);
            if b >= LANDS {
                let q = 0.2 * dmath::exp(-10.0 * (b - LANDS) * z);
                a.k = (1.0 + q, 1.0 - q);
            }
        }
        Some(a)
    }

    /// The Cello's way of aiming at the big apple, how far the arrow's point is from its ball then.
    fn aim(s: &Scene<'_>, a: &Apple) -> (f64, f64) {
        let c = s.me_px();
        let m = a.mid();
        (angle(c, m), dist(c, m) - a.wide / 2.0 - 1.0)
    }
}

/// The apple drops from the air, lands, and falls open; its halves set out for the enemy.
const FALLS: f64 = DUM[0] + 0.2;
const LANDS: f64 = DUM[0] + 0.48;
const OPENS: f64 = DUM[0] + 0.55;
const LEAVES: f64 = DUM[0] + 0.76;
/// They hang over it and under it.
const HANGS: f64 = DUM[1] + 0.3;

/// The bow of the last try, held so that its hair runs behind the ball at `c`.
fn low(c: P2, aim: f64, open: f64, k: f64) -> Bow {
    let mut b = Bow::held(&LOW, c, aim, open, 92.0 * k, 15.6 * k);
    b.k = k;
    b
}

/// A crosshair that can be seen on a red apple and on a glass ball: a dark edge, a pale ring, a red one in it.
fn cross(arr: &mut Img<f32>, c: P2, r: f64, k: f64, inn: f64) {
    if k <= 0.05 {
        return;
    }
    let m = 56;
    for (w, col) in [(7.4, EDGE), (4.8, [255.0, 250.0, 236.0]), (2.2, [240.0, 28.0, 44.0])] {
        for i in 0..m {
            let (p, q) = (
                dirp(TAU * f64::from(i) / f64::from(m)),
                dirp(TAU * f64::from(i + 1) / f64::from(m)),
            );
            let r = r * k;
            line(
                arr,
                (c.0 + r * p.0, c.1 + r * p.1),
                (c.0 + r * q.0, c.1 + r * q.1),
                w,
                col,
                1.0,
            );
        }
        for i in 0..4 {
            let d = dirp(f64::from(i) * PI / 2.0);
            let (a, b) = ((r - inn) * k, (r + 0.62 * inn) * k);
            line(
                arr,
                (c.0 + a * d.0, c.1 + a * d.1),
                (c.0 + b * d.0, c.1 + b * d.1),
                w,
                col,
                1.0,
            );
        }
    }
}

/// The dark of the house, in hard steps, round lit ovals (`c`, across, down): `k` of the light is left in it.
fn lights(arr: &mut Img<f32>, spots: &[(P2, f64, f64)], k: f64) {
    if k >= 0.995 {
        return;
    }
    for y in 0..H as i64 {
        for x in 0..W as i64 {
            let far = spots
                .iter()
                .map(|(c, rx, ry)| {
                    let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                    dx * dx + dy * dy
                })
                .fold(f64::MAX, f64::min);
            if far > 1.0 {
                dim(arr, x, y, if far < 1.3 { lerp(1.0, k, 0.55) } else { k });
            }
        }
    }
}

/// The picture of a blow at `c`: everything but the middle goes dark, and wedges come in from the picture's edges and point
/// at it. `u` from 0 to 1.
fn blow(arr: &mut Img<f32>, c: P2, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    lights(arr, &[(c, 96.0 + 60.0 * u, 88.0 + 55.0 * u)], lerp(0.16, 0.6, u * u));
    let n = 22;
    for i in 0..n {
        let s = seed + 13 * i as u64;
        let a = (i as f64 + 0.8 * rnd(s, 1)) / n as f64 * TAU;
        let half = (0.022 + 0.035 * rnd(s, 2)) * (1.0 - u);
        let near = lerp(112.0, 190.0, u) + 46.0 * rnd(s, 3);
        let at = |r: f64, a: f64| (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a));
        let tri = [at(near, a), at(560.0, a - half), at(560.0, a + half)];
        fill(
            arr,
            &tri,
            if i % 3 == 0 {
                [255.0, 214.0, 120.0]
            } else {
                [255.0, 250.0, 236.0]
            },
            1.0,
        );
    }
}

/// Juice and pips flying from `c`, `age` seconds ago.
fn juice(arr: &mut Img<f32>, c: P2, age: f64, n: u64, far: f64, seed: u64) {
    if !(0.0..0.9).contains(&age) {
        return;
    }
    for i in 0..n {
        let s = seed + 17 * i;
        let a = -PI / 2.0 + (rnd(s, 1) - 0.5) * 1.55 * PI;
        let v = far * (0.5 + 0.8 * rnd(s, 2));
        let at = (
            c.0 + v * dmath::cos(a) * age * 1.9,
            c.1 + v * dmath::sin(a) * age * 1.9 + 330.0 * age * age,
        );
        let r = (2.0 + 2.6 * rnd(s, 3)) * (1.0 - ss(0.55, 0.9, age));
        if r < 0.7 {
            continue;
        }
        let pip = i % 4 == 0;
        round(at, r + 1.2, r + 1.2, |x, y, _| put(arr, x, y, EDGE, 1.0));
        round(at, r, r, |x, y, _| {
            put(arr, x, y, if pip { PIP } else { [255.0, 226.0, 104.0] }, 1.0);
        });
    }
}

/// The board, brought to the front: fruit hit, of arrows shot.
fn board(arr: &mut Img<f32>, c: P2, says: &str, k: f64, flip: f64) {
    if k <= 0.05 {
        return;
    }
    let (w, h) = ((text_w(says, 4) as f64 / 2.0 + 10.0) * k, 21.0 * k * flip);
    for (g, col) in [(4.0, EDGE), (3.0, PALE), (1.0, EDGE), (0.0, [58.0, 34.0, 40.0])] {
        for y in (c.1 - h - g).round() as i64..(c.1 + h + g).round() as i64 {
            for x in (c.0 - w - g).round() as i64..(c.0 + w + g).round() as i64 {
                put(arr, x, y, col, 1.0);
            }
        }
    }
    if flip > 0.6 {
        // (a nought as an O: the font's has a stroke through it, like the board)
        word(arr, &says.replace('0', "O"), c, 4, k, GOLD, 1.0);
    }
}

/// One half of the big apple as it is seen from outside, `side` -1 the left one, with the white rim of its cut: `at` is the
/// middle of the cut.
fn shell(arr: &mut Img<f32>, at: P2, k: f64, side: f64, th: f64) {
    let gone: V3 = [-9.0; 3];
    let mut own = Img::<f32>::new(W, H, 3);
    own.data.fill(gone[0] as f32);
    let mid = (W as f64 / 2.0, H as f64 / 2.0);
    sprite("APPLE_178").draw(
        &mut own,
        (mid.0, mid.1 + MIDDLE * k),
        &Put {
            k: (k, k),
            ..Put::default()
        },
    );
    let read = |x: f64, y: f64| -> Option<V3> {
        let (i, j) = (x.floor(), y.floor());
        if !(0.0..W as f64).contains(&i) || !(0.0..H as f64).contains(&j) {
            return None;
        }
        let n = (j as usize * W + i as usize) * 3;
        (own.data[n] >= 0.0).then(|| std::array::from_fn(|c| f64::from(own.data[n + c])))
    };
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let r = 130.0 * k;
    for y in (at.1 - r) as i64..=(at.1 + r) as i64 {
        for x in (at.0 - r) as i64..=(at.0 + r) as i64 {
            let (dx, dy) = (x as f64 + 0.5 - at.0, y as f64 + 0.5 - at.1);
            let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
            if u * side <= 0.0 {
                continue;
            }
            let Some(col) = read(mid.0 + u, mid.1 + v) else {
                continue;
            };
            let deep = u.abs();
            // (over the flesh there is only the stem)
            let col = if deep < 1.6 {
                EDGE
            } else if deep < 7.0 && v > -62.0 * k && col != EDGE {
                FLESH[usize::from(deep > 5.0)]
            } else {
                col
            };
            put(arr, x, y, col, 1.0);
        }
    }
}

/// The confetti: `age` seconds after the shot; `blown`: seconds since a blow threw it out of the air, from `from`. None of it
/// lies on `from` or on `face`; `k`: how strong it is.
fn confetti(arr: &mut Img<f32>, age: f64, blown: f64, from: P2, face: P2, k: f64) {
    let go = 1.0 - dmath::exp(-5.5 * blown.max(0.0));
    if go > 0.985 {
        return;
    }
    for i in 0..84_u64 {
        let s = 7300 + 19 * i;
        let own = age - 0.5 * rnd(s, 1) - if i % 3 == 0 { 0.9 * rnd(s, 8) } else { 0.0 };
        if own < 0.0 {
            continue;
        }
        // from two guns, one on each side of the ring, up into the light and down like leaves
        let left = i % 2 == 0;
        let gun = (if left { -6.0 } else { 366.0 }, 470.0);
        let a = -PI / 2.0 + if left { 1.0 } else { -1.0 } * (0.1 + 0.62 * rnd(s, 2));
        let v = 330.0 + 330.0 * rnd(s, 3);
        let out = 1.0 - dmath::exp(-2.6 * own);
        let sway = 9.0 * dmath::sin(4.0 * own + 6.0 * rnd(s, 4)) * out;
        let mut p = (
            gun.0 + v * 0.62 * out * dmath::cos(a) + sway,
            gun.1 + v * 0.86 * out * dmath::sin(a) + 52.0 * own * out,
        );
        if blown > 0.0 {
            let d = dist(from, p).max(30.0);
            p.0 += (p.0 - from.0) / d * 260.0 * go;
            p.1 += (p.1 - from.1) / d * 200.0 * go + 260.0 * blown * blown;
        }
        let turn = dmath::cos(9.0 * own + 5.0 * rnd(s, 5));
        let (w, h) = (1.2 + 3.0 * turn.abs(), 3.0 + 1.6 * rnd(s, 6));
        let small = (1.0 - ss(0.5, 0.95, go)) * ss(28.0, 42.0, dist(p, from)) * ss(15.0, 27.0, dist(p, face));
        if small < 0.15 {
            continue;
        }
        let col = PAPER[i as usize % PAPER.len()].map(|c| if turn < 0.0 { 0.78 * c } else { c });
        for (g, col) in [(1.0, EDGE), (0.0, col)] {
            for y in (p.1 - h * small - g).round() as i64..(p.1 + h * small + g).round() as i64 {
                for x in (p.0 - w * small - g).round() as i64..(p.0 + w * small + g).round() as i64 {
                    put(arr, x, y, col, k * if g > 0.0 { 0.8 } else { 1.0 });
                }
            }
        }
    }
}

/// Where hats fly up in the stands.
const SEATS: [P2; 10] = [
    (40.0, 128.0),
    (322.0, 120.0),
    (92.0, 96.0),
    (268.0, 92.0),
    (18.0, 476.0),
    (340.0, 486.0),
    (74.0, 520.0),
    (290.0, 526.0),
    (136.0, 556.0),
    (228.0, 552.0),
];

/// The hats of the house, `b` beats after the shot.
fn hats(arr: &mut Img<f32>, b: f64) {
    for (i, &q) in SEATS.iter().enumerate() {
        let s = 8800 + 23 * i as u64;
        let own = b - 0.25 - 0.8 * rnd(s, 1);
        if own < 0.0 {
            continue;
        }
        let (n, u) = (own / 1.5, (own / 1.5).rem_euclid(1.0));
        if n >= 3.0 {
            continue;
        }
        let up = 62.0 * 4.0 * u * (1.0 - u);
        sprite("HAT_BARE").draw(
            arr,
            (q.0 + 10.0 * (rnd(s, 2) - 0.5) * u, q.1 - up),
            &Put {
                k: (0.5, 0.5),
                left: i % 2 == 0,
                th: (if i % 2 == 0 { 1.0 } else { -1.0 }) * 0.9 * dmath::sin(TAU * u),
                ..Put::default()
            },
        );
    }
}

impl Last {
    /// The big apple's middle and the way of the arrow through it.
    fn pierced(&self, s: &Scene<'_>, r: &Run) -> f64 {
        let lean = LEANS * r.side * 0.5_f64.sqrt();
        let c = px(s.cam(), [r.q[0] + lean, r.q[1] - lean], R + 0.1);
        let e = px(s.cam(), r.e, R);
        let rad = s.ball_r(r.e);
        let head = (e.0, e.1 + rad * (1.0 - 2.0 * FLAT[3].1) + 2.0);
        angle(c, (head.0, head.1 - MIDDLE))
    }

    /// The Cello's bow and its arrows, beat by beat.
    fn holds(&self, s: &Scene<'_>, r: &Run, b: f64) -> Hands {
        let z = self.beat;
        let mut h = Shots::walk(s);
        let c = s.me_px();
        let e = s.foe_px();
        let Some(((back, _), (carried, _))) = h.bow.zip(h.arrow) else {
            return h;
        };
        if b >= FEATHER.0
            && let Some(hat) = &mut h.hat
        {
            hat.feather = false;
        }
        if b < 1.8 {
            return h;
        }
        let apple = self.apple(s, r, b.min(OPENS - 1e-3)).unwrap_or(Apple {
            foot: e,
            wide: 60.0,
            k: (1.0, 1.0),
            th: 0.0,
        });
        // ---- the first shot
        if b < BULL {
            let (aim, room) = Last::aim(s, &apple);
            let out = ss(1.8, 2.4, b);
            let open = if b < 2.5 {
                STRUNG * ss(2.0, 2.4, b)
            } else {
                let v = 1.0 - ((b - 2.5) / (HUSH - 2.5)).clamp(0.0, 1.0);
                STRUNG + (1.0 - STRUNG) * (1.0 - v * v * v)
            };
            let bow = if b < PRESS[2] {
                let mut bow = Bow::held(&STD, c, lerp_a(back.alpha, aim, out), open, 48.0 * out, 7.0 * out);
                bow.grip = lerp_p(back.grip, bow.grip, out);
                bow.k = lerp(back.k, 1.0, pop(out));
                bow
            } else {
                // it swells with the apple
                low(c, aim, open, lerp(0.55, 1.0, pop((b - PRESS[2]) * z / 0.24)))
            };
            h.bow = Some((bow, false));
            let on = ss(2.3, 2.75, b);
            if on > 0.0 {
                let len = (room + 34.0).clamp(70.0, 170.0);
                let mut a = Arrow::from(bow.nock(), aim, lerp(60.0, len, on));
                a.u = lerp(1.0, 1.6, ss(3.0, 3.4, b));
                if b >= BULL - 0.12 {
                    // through it
                    let u = (b - BULL + 0.12) / 0.12;
                    let d = dirp(aim);
                    let m = apple.mid();
                    let goal = (m.0 + d.0 * (PIERCED / 2.0), m.1 + d.1 * (PIERCED / 2.0));
                    a.tip = lerp_p(a.tip, goal, u);
                    a.len = lerp(a.len, PIERCED, u);
                }
                h.arrow = Some((a, true));
            }
            if let Some(hat) = &mut h.hat {
                hat.left = dirp(aim).0 < 0.0;
                hat.th = r.side * -0.16 * ss(3.0, HUSH, b);
            }
            return h;
        }
        // ---- the house is up
        let way = angle(c, (e.0, e.1 - 14.0));
        if b < FEATHER.0 + 0.3 {
            let gone = (b - BULL) * z;
            let small = lerp(1.0, 0.62, ss(BULL + 0.4, BULL + 1.0, b));
            // it waves its bow with the music
            let glad = ss(BULL + 0.6, BULL + 1.0, b) * f64::from(u8::from(b < CUT));
            let aim = lerp_a(self.pierced(s, r), way, ss(BULL + 0.4, BULL + 1.0, b))
                + glad * r.side * (0.34 + 0.2 * dmath::sin(PI * b));
            let mut bow = low(c, aim, lerp(1.0, STRUNG, (gone / 0.066).min(1.0)), small);
            bow.wob = twang(gone, 22.0);
            h.bow = Some((bow, false));
            h.arrow = None;
            if let Some(hat) = &mut h.hat {
                hat.left = r.side > 0.0;
                let jump = gone / 0.4;
                if jump < 1.0 {
                    hat.at.1 -= 22.0 * dmath::sin(PI * jump);
                    hat.th += r.side * 0.8 * dmath::sin(PI * jump);
                }
                // thank you, thank you
                let u = (b - 8.75) / 2.25;
                if (0.0..1.0).contains(&u) {
                    let up = dmath::sin(PI * u);
                    hat.at.1 -= 17.0 * (3.0 * up).min(1.0);
                    hat.th += 0.3 * dmath::sin(TAU * 2.0 * u) * up;
                }
            }
            if b >= FEATHER.0 {
                h.arrow = Some((self.feather(&h, r, b, &bow, way), true));
            }
            return h;
        }
        // ---- the second arrow
        let small = lerp(0.62, 0.78, pop((b - FEATHER.0 - 0.3) / 0.5));
        let gone = (b - LOOSE) * z;
        let open = if b < DRAWS.0 {
            STRUNG
        } else if gone < 0.0 {
            let v = 1.0 - ((b - DRAWS.0) / (DRAWS.1 - DRAWS.0)).clamp(0.0, 1.0);
            STRUNG + (1.0 - STRUNG) * (1.0 - v * v * v)
        } else {
            lerp(1.0, STRUNG, (gone / 0.05).min(1.0))
        };
        // when it has shot, the bow stays where it pointed
        let shot = angle(c, px(s.cam(), r.e, R));
        let home = ss(DUM[2] + 0.55, DUM[2] + 0.95, b);
        let mut bow = low(c, shot, open, small);
        bow.wob = twang(gone, 16.0);
        if home > 0.0 {
            let k = small * 340.0 / 180.0;
            bow = Bow::held(
                &STD,
                c,
                lerp_a(shot, back.alpha, home),
                STRUNG * (1.0 - home),
                48.0 * k * (1.0 - home),
                0.0,
            );
            bow.grip = lerp_p(bow.grip, back.grip, home);
            bow.k = lerp(k, back.k, home);
        }
        h.bow = Some((bow, false));
        if let Some(hat) = &mut h.hat
            && home <= 0.0
        {
            hat.left = r.side > 0.0;
            let jump = gone / 0.34;
            if (0.0..1.0).contains(&jump) {
                hat.at.1 -= 16.0 * dmath::sin(PI * jump);
                hat.th = r.side * 0.6 * dmath::sin(PI * jump);
            }
        }
        h.arrow = if b < LOOSE {
            Some((self.feather(&h, r, b, &bow, shot), true))
        } else if b < DUM[0] {
            let u = (b - LOOSE) / (DUM[0] - LOOSE);
            let mut a = Arrow::from(low(c, shot, 1.0, small).nock(), shot, 1.3 * SECOND);
            let d = dirp(shot);
            a.tip = lerp_p(a.tip, (e.0 - d.0 * 8.0, e.1 - d.1 * 8.0), u);
            a.u = 1.4;
            Some((a, true))
        } else if b < DUM[2] {
            // it carries the enemy into the corner and holds it there
            let d = dirp(shot);
            let mut a = Arrow::new((e.0 - d.0 * 9.0, e.1 - d.1 * 9.0), shot, 96.0);
            a.u = 1.4;
            a.head = Tip::In;
            a.bend = if b < DUM[1] {
                0.0
            } else {
                1.4 * quiver((b - DUM[1]) * z, true)
            };
            Some((a, true))
        } else {
            (b > HOME.1).then_some((carried, false))
        };
        h
    }

    /// The second arrow, from the hat to the hair.
    fn feather(&self, h: &Hands, r: &Run, b: f64, bow: &Bow, aim: f64) -> Arrow {
        let at = h.hat.map_or(bow.grip, |hat| hat.at);
        // (the hat looks at the enemy: the feather is behind)
        let stood = PI / 2.0 - r.side * 0.5;
        let up = PI / 2.0 - r.side * 0.12;
        let u = ss(FEATHER.0, FEATHER.1, b);
        let tail = (at.0 + r.side * lerp(19.0, 12.0, u), at.1 - 32.0 - 92.0 * u);
        let out = lerp_a(stood, up, u);
        if b < FEATHER.1 {
            let mut a = Arrow::from(tail, out, lerp(26.0, HIGH, u));
            a.head = if u > 0.7 { Tip::Steel } else { Tip::In };
            a.u = lerp(1.25, 1.9, u);
            return a;
        }
        // it swings over on to the bow
        let v = ss(FEATHER.1, FEATHER.2, b);
        let to = Arrow::from(bow.nock(), aim, SECOND);
        let from = Arrow::from(tail, out, HIGH);
        let long = lerp(HIGH, SECOND, v);
        let mut a = Arrow::from(lerp_p(from.tail(), to.tail(), v), lerp_a(out, aim, v), long);
        a.u = lerp(1.9, 1.4, v);
        a
    }

    /// Half `h` of the apple (-1 the left one) after it has fallen open, before it claps shut: its foot, turn, size. The two
    /// lie down on their sides as they fly: one comes down on the enemy from above, the other comes up under it.
    fn half(&self, s: &Scene<'_>, r: &Run, b: f64, h: f64) -> (P2, f64, f64) {
        let e = px(s.cam(), r.e, 0.0);
        let q = pop((b - OPENS) / 0.3);
        let at = (e.0 + h * 9.0 * q, e.1 + 3.0);
        let mut th = h * 0.36 * q;
        if b < LEAVES {
            return (at, th, 1.0);
        }
        // the one on the enemy's side goes over it: so both clear it before it is in the corner
        let lies = r.side * PI / 2.0;
        let top = h != r.side;
        let u = ((b - LEAVES) / (HANGS - LEAVES)).clamp(0.0, 1.0);
        let ease = u * u * (3.0 - 2.0 * u);
        let shut = ((b - DUM[2] + 0.13) / 0.13).clamp(0.0, 1.0);
        let shut = shut * shut * shut;
        // they gape as wide as they can before they shut
        let wide = lerp(lerp(72.0, 98.0, ss(DUM[2] - 0.44, DUM[2] - 0.16, b)), GAP, shut);
        let gape = h * 0.3 * (1.0 - shut) * ss(0.5, 1.0, u);
        let goal = Last::cut(s, r, h, wide);
        th = lerp(th, lies + gape, ease);
        // (a sprite is held by its foot, and this one turns round its middle)
        let k = lerp(1.0, SHUT, ease);
        let d = (dmath::sin(th), -dmath::cos(th));
        let foot = (goal.0 - d.0 * MIDDLE * k, goal.1 - d.1 * MIDDLE * k);
        (arc(at, foot, if top { 46.0 } else { -10.0 }, ease), th, k)
    }

    /// The middle of the cut of half `h`, `wide` pixels from the enemy's middle.
    fn cut(s: &Scene<'_>, r: &Run, h: f64, wide: f64) -> P2 {
        let e = s.foe_px();
        (e.0, e.1 + 4.0 + if h == r.side { wide } else { -wide })
    }
}

/// How far it leans out over the ropes (ring units), how long the arrow in the big apple is and the second one, how far
/// each half stands off the middle when they have clapped shut, when its first arrow flies home.
const LEANS: f64 = 0.55;
const PIERCED: f64 = 272.0;
const SECOND: f64 = 124.0;
/// How long the second one is drawn while it is held up for all to see.
const HIGH: f64 = 168.0;
const GAP: f64 = 9.0;
/// How long the halves stay shut (seconds).
const HOLDS: f64 = 0.2;
const HOME: (f64, f64) = (OPENS, DUM[1] + 0.7);

impl Act for Last {
    fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "ce_plant" => self.kind = e.i(7),
            "cec_start" => {
                let q = [e.f(4), e.f(5)];
                self.runs.push(Run {
                    from: e.t,
                    to: f64::MAX,
                    t0: e.f(3),
                    side: if q[0] < q[1] { -1.0 } else { 1.0 },
                    q,
                    e: [e.f(6), e.f(7)],
                    was: self.kind,
                    dums: [None; 3],
                    bull: None,
                });
            }
            "cec_bull" => {
                if let Some(r) = self.runs.last_mut() {
                    r.bull = Some(e.t);
                }
            }
            "cec_dum" => {
                let i = e.i(3).clamp(0, 2) as usize;
                if let Some(r) = self.runs.last_mut() {
                    r.dums[i] = Some(e.t);
                }
            }
            "cec_end" => {
                if let Some(r) = self.runs.last_mut() {
                    r.to = e.t;
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
        self.ko = p.t_ko;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let (r, b) = self.on(t)?;
        let z = self.beat;
        if !own {
            let mut ball = self.foe(b, r.side);
            ball.lift = pose.foe_z;
            if (CUT..DUM[0]).contains(&b) {
                ball.lift = 0.26 * (1.0 - ((b - CUT) * z / 0.07).min(1.0));
            }
            ball.near = if ball.lift > 0.02 { 0.6 } else { 0.0 };
            return Some(ball);
        }
        let mut ball = Ball::up(pose.me_z);
        // out over the ropes behind the drawn bow, and back with the shot; again for the second one
        let first = ss(3.0, HUSH, b) * (1.0 - ss(BULL, BULL + 0.7, b));
        let second = 0.5 * ss(DRAWS.0, DRAWS.1, b) * (1.0 - ss(LOOSE, LOOSE + 0.5, b));
        let lean = LEANS * (first + second) * 0.5_f64.sqrt() * r.side;
        ball.off = [lean, -lean];
        ball.lift += 0.1 * first;
        let long = 0.12 * first + 0.14 * second;
        ball = ball.squash(1.0 + long, 1.0 - 0.7 * long);
        for at in [BULL - 0.06, LOOSE] {
            let age = (b - at) * z;
            if (0.0..0.6).contains(&age) {
                let q = 0.2 * spring(age, 4.0, 8.0);
                ball.sx -= q;
                ball.sy += q;
            }
        }
        if b > BULL + 0.8 && b < CUT {
            // it dances too
            let u = b.rem_euclid(1.0);
            ball.lift += 0.3 * 4.0 * u * (1.0 - u);
            let q = 0.12 * dmath::exp(-7.0 * u);
            ball = ball.squash(1.0 + q, 1.0 - q);
        }
        if ball.lift > 0.02 {
            ball.near = 0.6;
        }
        Some(ball)
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let (r, b) = self.on(s.t)?;
        Some(self.holds(s, r, b))
    }

    fn fruit(&self, s: &Scene<'_>) -> Option<Option<Fruit>> {
        self.on(s.t).map(|_| None)
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut v = Vec::new();
        if self.on(s.t).is_some() {
            v.push((f64::MAX, FLOOR));
        }
        if let Some((r, k)) = self.core(s.t)
            && k > 0.05
        {
            v.push((deep(s.cam(), r.e, R), CORE));
        }
        v
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        if layer == CORE {
            return self.draw_core(s, arr);
        }
        let Some((r, b)) = self.on(s.t) else {
            return;
        };
        let z = self.beat;
        // the apple's shadow on the floor, and the dust of every thump
        if let Some(a) = self.apple(s, r, b).filter(|_| b >= 0.5) {
            let c = px(s.cam(), if b < DUM[0] { s.foe } else { r.e }, 0.0);
            shadow(arr, (c.0, c.1 + 2.0), 0.5 * a.wide + 8.0, 0.2 * a.wide + 5.0, 0.42);
        }
        for (i, &p) in PRESS.iter().enumerate() {
            dust_ring(
                arr,
                s.cam(),
                s.foe,
                (b - p) * z,
                0.42,
                9 + 4 * i,
                1.0 + 0.5 * i as f64,
                640 + 40 * i as u64,
            );
        }
        if b >= DUM[0] {
            let at = px(s.cam(), r.e, 0.0);
            dust_ring(arr, s.cam(), r.e, (b - DUM[0]) * z, 0.4, 14, 1.7, 811);
            dust_ring(arr, s.cam(), r.e, (b - LANDS) * z, 0.42, 14, 1.8, 877);
            if (OPENS..LEAVES).contains(&b) {
                shadow(arr, (at.0, at.1 + 4.0), 92.0, 22.0, 0.4);
            }
        }
        dust_ring(arr, s.cam(), s.foe, (b - DUM[1]) * z, 0.45, 16, 1.9, 917);
        dust_ring(arr, s.cam(), s.foe, (b - DUM[2]) * z + 0.03, 0.5, 18, 2.4, 977);
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some((r, b)) = self.on(s.t) else {
            return;
        };
        let z = self.beat;
        let (c, e) = (s.me_px(), s.foe_px());
        let bow = (c.0 - r.side * 46.0, c.1 - 14.0);
        if (HUSH - 0.1..BULL).contains(&b) {
            // nothing but the two of them
            lights(
                arr,
                &[(bow, 104.0, 150.0), ((e.0, e.1 + 6.0), 74.0, 44.0)],
                lerp(1.0, 0.42, ss(HUSH - 0.1, HUSH + 0.15, b)),
            );
        } else if (CUT..DUM[2] + 0.6).contains(&b) {
            let mut spots = vec![((e.0, e.1 + 4.0), 62.0, 50.0)];
            if b >= FEATHER.0 - 0.1 {
                spots.push((bow, 96.0, 112.0));
            }
            if b >= DUM[0] {
                let q = px(s.cam(), r.e, 0.0);
                spots.push(((q.0, q.1 - 20.0), 110.0, 70.0));
            }
            lights(arr, &spots, lerp(0.3, 1.0, ss(DUM[2] + 0.3, DUM[2] + 0.6, b)));
        }
        for (i, &d) in DUM.iter().enumerate() {
            let age = (b - d) * z;
            if age >= -1e-6 {
                blow(arr, e, (age + 0.02) / (0.17 + 0.03 * i as f64), 5200 + 100 * i as u64);
            }
        }
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let z = self.beat;
        let Some((r, b)) = self.on(s.t) else {
            return self.leftovers(s, arr);
        };
        let e = s.foe_px();
        self.thrown(s, r, b, arr);
        if (BULL..CUT).contains(&b) {
            hats(arr, b - BULL);
        }
        if let Some(a) = self.apple(s, r, b) {
            self.draw_apple(s, r, b, &a, arr);
        }
        // the crosshair: on the apple it shakes as it always has
        let n = (30.0 * s.t).floor() as u64;
        let shaken = |by: f64| (by * (2.0 * rnd(9100 + n, 1) - 1.0), by * (2.0 * rnd(9100 + n, 2) - 1.0));
        if let Some(a) = self.apple(s, r, b.min(DUM[0] - 1e-3)) {
            let m = a.mid();
            if (3.3..BULL).contains(&b) {
                let u = ss(3.3, HUSH, b);
                let d = shaken(lerp(8.0, 3.2, u));
                cross(
                    arr,
                    (m.0 + d.0, m.1 + d.1),
                    lerp(112.0, 46.0, u),
                    pop((b - 3.3) / 0.35),
                    13.0,
                );
            } else if (CUT + 0.05..LOOSE).contains(&b) {
                let u = ss(SLIDES.0, SLIDES.1, b);
                let d = shaken(3.2 * (1.0 - ss(SLIDES.0, SLIDES.1, b)));
                // (the ball trembles: the crosshair is where the fight has it)
                let to = px(s.cam(), r.e, R);
                let from = (to.0, to.1 - 98.0);
                let at = lerp_p(from, to, u);
                let click = 5.0 * spring((b - SLIDES.1) * z, 5.0, 14.0);
                cross(
                    arr,
                    (at.0 + d.0, at.1 + d.1),
                    lerp(46.0, 34.0, u) - click,
                    pop((b - CUT - 0.05) / 0.2),
                    11.0,
                );
            }
        }
        if b >= BULL {
            let struck = (DUM[0]..DUM[1]).contains(&b);
            let hit = if struck { px(s.cam(), r.e, R) } else { e };
            let face = self.apple(s, r, b).map_or(hit, |a| {
                let (name, o, hole) = a.put();
                let at = sprite(name).place(a.foot, hole, &o);
                (at.0, at.1 - 38.0)
            });
            // (it hangs in the air when the music stops, and makes way for what comes now)
            let dim = if b < DUM[0] {
                lerp(1.0, 0.36, ss(CUT, CUT + 0.35, b))
            } else {
                1.0
            };
            confetti(arr, (b.min(CUT) - BULL) * z, (b - DUM[0]) * z, hit, face, dim);
        }
        if (BULL..CUT).contains(&b) {
            // it hit it
            let word_on = 1.0 - ss(8.3, 8.6, b);
            let beat = 0.05 * dmath::exp(-6.0 * b.rem_euclid(1.0));
            let k = (pop((b - BULL) * z / 0.2) + beat) * word_on;
            word(arr, "BULLSEYE!", (180.0, WORDS), 4, k, GOLD, 1.0);
            let on = pop((b - BULL - BOARD) * z / 0.22);
            let turn = ((b - BULL - COUNTS) * z / 0.22).clamp(0.0, 1.0);
            let flip = dmath::cos(PI * turn).abs().max(0.12);
            let (hits, tries) = (s.pose.hits, s.pose.tries);
            let says = if turn < 0.5 {
                format!("{}/{}", (hits - 1).max(0), (tries - 1).max(0))
            } else {
                format!("{hits}/{tries}")
            };
            let swing = 1.0 + beat;
            board(arr, (180.0, WORDS), &says, on * swing, flip);
            // what a relief
            for i in 0..4_u64 {
                let own = (b - BULL - 0.4 - 0.5 * i as f64) * z;
                sweat(arr, e, if i % 2 == 0 { 1.0 } else { -1.0 }, own);
            }
        }
        // the steel looks out of the hat
        let glint = (b - FEATHER.1 + 0.3) * z / 0.34;
        if (0.0..1.0).contains(&glint)
            && let Some(a) = self.hands(s).and_then(|h| h.arrow)
        {
            star(arr, a.0.tip, 9.0, 46.0, 4, glint, 77, WHITE);
        }
        self.blows(s, r, b, arr);
        if let Some(shut) = r.dums[2] {
            Last::owns_up(s, arr, shut + 0.3);
        }
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        !own && self
            .on(t)
            .is_some_and(|(_, b)| (DUM[2] - 0.05..DUM[2] + 0.4).contains(&b))
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        let which = || e.i(3).clamp(0, 2) as usize;
        match e.kind.as_str() {
            "cec_press" => Some([0.8, 1.4, 2.2][which()]),
            "cec_bull" => Some(1.6),
            "cec_dum" => Some([3.0, 3.4, 4.6][which()]),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cec_press" if e.i(3) == 2 => Some(0.6),
            "cec_dum" => Some([0.8, 1.8, 2.4][e.i(3).clamp(0, 2) as usize]),
            _ => None,
        }
    }

    fn crowd_up(&self, t: f64) -> f64 {
        self.on(t).map_or(0.0, |(_, b)| {
            if (BULL..CUT).contains(&b) {
                ss(BULL, BULL + 0.2, b)
            } else {
                0.0
            }
        })
    }

    fn rope_give(&self, _p: &PictureCtx, s: usize, _y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        let Some((r, b)) = self.on(t) else {
            return;
        };
        let z = self.beat;
        // the two ropes of the left corner are sides 0 and 3, those of the right one 1 and 2
        let left = s == 0 || s == 3;
        let near = |v: f64| {
            let v = if s == 0 || s == 2 { v } else { 1.0 - v };
            (v / 0.12).min(1.0) * dmath::exp(-dmath::pow((v - 0.12).max(0.0) / 0.22, 2.0))
        };
        let give = if left == (r.side < 0.0) {
            // the Cello leans on them
            0.42 * ss(3.0, HUSH, b) * (1.0 - ss(BULL, BULL + 0.15, b)) + 0.22 * spring((b - BULL) * z, 5.0, 6.0)
        } else if b < DUM[1] {
            0.0
        } else {
            let q = 0.7 * spring((b - DUM[1]) * z, 4.0, 4.5) + 0.12;
            q + 0.9 * spring((b - DUM[2]) * z, 4.5, 5.0)
        };
        if give != 0.0 {
            for (d, &v) in disp.iter_mut().zip(u) {
                *d += give * near(v);
            }
        }
    }
}

/// How far down the picture its big word stands: on the ring's front half, under everybody.
const WORDS: f64 = 372.0;

impl Last {
    /// The fruit of before jumps off the enemy's head to make room.
    fn thrown(&self, s: &Scene<'_>, r: &Run, b: f64, arr: &mut Img<f32>) {
        let age = b * self.beat;
        if age < 0.7 {
            let head = Shots::head(s);
            let way = if head.0 > 180.0 { -1.0 } else { 1.0 };
            let k = 1.0 - ss(0.45, 0.7, age);
            draw_fruit(
                arr,
                &Fruit {
                    kind: r.was,
                    at: (head.0 + way * 105.0 * age, head.1 - 150.0 * age + 460.0 * age * age),
                    th: way * 6.0 * age,
                    k: (k, k),
                    over: None,
                },
            );
        }
    }

    /// The apple with the arrow through it, and the worm.
    fn draw_apple(&self, s: &Scene<'_>, r: &Run, b: f64, a: &Apple, arr: &mut Img<f32>) {
        let z = self.beat;
        let (name, o, hole) = a.put();
        let m = a.mid();
        let through = b >= BULL;
        let way = self.pierced(s, r) + a.th;
        let d = dirp(way);
        if through {
            // its point is out on the far side; behind the apple it runs through it
            let mut arrow = Arrow::new(
                (m.0 + d.0 * PIERCED / 2.0, m.1 + d.1 * PIERCED / 2.0),
                way,
                PIERCED / 2.0,
            );
            arrow.u = 1.6;
            arrow.draw(arr);
        }
        let sp = sprite(name);
        sp.draw(arr, a.foot, &o);
        let at = sp.place(a.foot, hole, &o);
        if a.wide > 150.0 {
            self.worm(r, b, at, &o, arr);
        }
        if through {
            // where it went in
            let q = (m.0 - d.0 * 58.0, m.1 - d.1 * 58.0);
            oval(arr, q, 11.0, 13.0, EDGE, 1.0);
            oval(arr, q, 8.5, 10.5, [62.0, 14.0, 26.0], 1.0);
            let mut tail = Arrow::new(q, way, PIERCED / 2.0 - 58.0);
            tail.u = 1.6;
            tail.head = Tip::In;
            tail.bend = 0.9 * quiver((b - BULL) * z, false);
            tail.draw(arr);
            let out = (m.0 + d.0 * 92.0, m.1 + d.1 * 92.0);
            juice(arr, out, (b - BULL) * z, 18, 120.0, 4100);
            juice(arr, q, (b - BULL) * z, 10, 70.0, 4500);
            let age = (b - BULL) * z / 0.24;
            if (0.0..1.0).contains(&age) {
                star(arr, q, 26.0, 88.0, 10, age, 4700, [255.0, 236.0, 150.0]);
            }
        }
    }

    /// The worm of the big apple, in its hole at `at`.
    fn worm(&self, r: &Run, b: f64, at: P2, o: &Put<'_>, arr: &mut Img<f32>) {
        // it looks to where the arrow is
        let looks = if r.side > 0.0 {
            "WORM_178_RIGHT"
        } else {
            "WORM_178_LEFT"
        };
        let away = if r.side > 0.0 {
            "WORM_178_LEFT"
        } else {
            "WORM_178_RIGHT"
        };
        let up = |a: f64, z: f64| pop((b - a) / 0.25) * (1.0 - ss(z - 0.12, z, b));
        let mut wave = 0.0;
        let (name, k) = if b < 3.75 {
            ("WORM_178_HID", 1.0)
        } else if b < 4.85 {
            (looks, up(3.75, 4.85))
        } else if b < BULL - 0.1 {
            // it gives up
            wave = 0.09 * dmath::sin(TAU * 3.2 * (b - 4.85) * self.beat);
            ("WORM_178_FLAG", up(4.85, 9.0))
        } else if b < BULL + 0.45 {
            ("WORM_178_HID", 1.0)
        } else if b < CUT {
            // it lives
            wave = 0.16 * dmath::sin(PI * b);
            let left = (b.floor() as i64) % 2 == 0;
            (
                if left { "WORM_178_LEFT" } else { "WORM_178_RIGHT" },
                up(BULL + 0.45, 99.0),
            )
        } else if b < SLIDES.1 + 0.1 {
            (looks, 1.0)
        } else if b < DUM[0] + 0.02 {
            // it does not want to see this
            (away, 1.0 - ss(SLIDES.1 + 0.1, SLIDES.1 + 0.5, b))
        } else {
            (away, 1.0)
        };
        let hid = name == "WORM_178_HID" || k < 0.12;
        sprite(if hid { "WORM_178_HID" } else { name }).draw(
            arr,
            at,
            &Put {
                k: if hid { o.k } else { (o.k.0, o.k.1 * k) },
                th: o.th + wave,
                ..Put::default()
            },
        );
    }

    /// The three blows: what flies, and what claps.
    fn blows(&self, s: &Scene<'_>, r: &Run, b: f64, arr: &mut Img<f32>) {
        let z = self.beat;
        let e = s.foe_px();
        if b >= HOME.0 && b < HOME.1 {
            // its first arrow comes home
            let u = (b - HOME.0) / (HOME.1 - HOME.0);
            let from = px(s.cam(), r.e, 1.4);
            let c = s.me_px();
            let at = arc(from, c, 80.0, u);
            let a = -PI / 2.0 + r.side * TAU * 1.5 * u;
            let d = dirp(a);
            Arrow::new((at.0 + d.0 * 44.0, at.1 + d.1 * 44.0), a, 88.0).draw(arr);
        }
        if (OPENS..DUM[2] - 1e-6).contains(&b) {
            // (the half that goes over the enemy lies behind the other)
            for h in [-r.side, r.side] {
                let (foot, th, k) = self.half(s, r, b, h);
                sprite(if h < 0.0 { "HALF_178_L" } else { "HALF_178_R" }).draw(
                    arr,
                    foot,
                    &Put {
                        k: (k, k),
                        th,
                        pale: true,
                        ..Put::default()
                    },
                );
            }
            let c = px(s.cam(), r.e, 0.9);
            juice(arr, c, (b - OPENS) * z, 14, 90.0, 4900);
        }
        for (i, &d) in DUM.iter().enumerate().take(2) {
            let age = ((b - d) * z + 0.03) / 0.26;
            if (0.0..1.0).contains(&age) && b >= d {
                star(
                    arr,
                    if i == 0 { px(s.cam(), r.e, R) } else { e },
                    30.0,
                    92.0,
                    11,
                    age,
                    6100 + i as u64,
                    [255.0, 236.0, 150.0],
                );
            }
        }
        if b >= DUM[2] - 1e-6 {
            self.clapped(s, r, b, arr);
        }
    }

    /// The halves shut on the enemy, and how they fall off it.
    fn clapped(&self, s: &Scene<'_>, r: &Run, b: f64, arr: &mut Img<f32>) {
        let z = self.beat;
        let e = px(s.cam(), s.was(1 - s.k, r.dums[2].unwrap_or(self.ko)), R);
        let age = (b - DUM[2]) * z;
        let fall = (age - HOLDS).max(0.0);
        if fall > 1.1 {
            return;
        }
        let lies = r.side * PI / 2.0;
        // they ring like a pair of cymbals
        let ring = if age > 0.0 {
            6.0 * spring(age, 10.0, 8.0).abs()
        } else {
            0.0
        };
        // the lower one first: the upper one falls over it
        for h in [r.side, -r.side] {
            let up = if h == r.side { 1.0 } else { -1.0 };
            let at = (
                e.0 - r.side * if up < 0.0 { 130.0 } else { 60.0 } * fall,
                e.1 + 4.0 + up * (GAP + ring) - if up < 0.0 { 330.0 } else { 40.0 } * fall + 700.0 * fall * fall,
            );
            shell(arr, at, SHUT, h, lies + up * r.side * (0.04 + 3.1 * fall));
        }
        // the arrow still sticks out between them
        if fall <= 0.0 {
            let way = angle(s.me_px(), e);
            let d = dirp(way);
            let mut a = Arrow::new((e.0 - d.0 * 72.0, e.1 + 4.0 - d.1 * 72.0), way, 44.0);
            a.u = 1.4;
            a.head = Tip::In;
            a.bend = quiver(age, false);
            a.draw(arr);
        }
        let u = (age + 0.05) / 0.32;
        if u < 1.0 {
            star(arr, e, 84.0, 165.0, 13, u, 6400, [255.0, 236.0, 150.0]);
        }
        juice(arr, (e.0 - r.side * -30.0, e.1), age + 0.07, 34, 190.0, 5100);
    }

    /// The core of the big apple, which nobody has eaten: whose it is, how large it is drawn. It stands where the apple fell
    /// open, for a while after the move is over.
    fn core(&self, t: f64) -> Option<(&Run, f64)> {
        let (r, b) = self.since(t)?;
        r.dums[0].filter(|_| b >= OPENS)?;
        let gone = (r.to + 3.0 * self.beat).min(self.ko + 0.05);
        Some((r, pop((b - OPENS) / 0.5) * (1.0 - ss(gone, gone + 0.22, t))))
    }

    /// The core, and the worm on it: it has lost its home and seen everything.
    fn draw_core(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(((r, k), (_, b))) = self.core(s.t).zip(self.since(s.t)) else {
            return;
        };
        let z = self.beat;
        let foot = px(s.cam(), r.e, 0.0);
        shadow(arr, (foot.0, foot.1 + 1.0), 21.0 * k, 8.0 * k, 0.42);
        // it jumps with every blow
        let mut up = 0.0;
        for d in [DUM[1], DUM[2]] {
            let u = (b - d) * z / 0.26;
            if (0.0..1.0).contains(&u) {
                up += 9.0 * 4.0 * u * (1.0 - u);
            }
        }
        let foot = (foot.0, foot.1 - up);
        let o = Put {
            k: (1.05 * k, 1.05 * k),
            pale: true,
            ..Put::default()
        };
        let core = sprite("CORE_40");
        let top = core.place(foot, (16.0, 9.0), &o);
        let flag = b >= DUM[2] + 0.55;
        let name = if flag {
            "WORM_178_FLAG"
        } else if r.side > 0.0 {
            "WORM_178_LEFT"
        } else {
            "WORM_178_RIGHT"
        };
        let out = pop((b - if flag { DUM[2] + 0.55 } else { OPENS + 0.3 }) / 0.4);
        let wave = if flag {
            0.12 * dmath::sin(TAU * 2.2 * (b - DUM[2]) * z)
        } else {
            0.0
        };
        if out > 0.12 {
            sprite(name).draw(
                arr,
                top,
                &Put {
                    k: (0.62 * k, 0.62 * k * out),
                    th: wave,
                    pale: true,
                    ..Put::default()
                },
            );
        }
        core.draw(arr, foot, &o);
    }

    /// What goes on when it is over: the halves fall off the enemy, and it says why.
    fn leftovers(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some((r, b)) = self.since(s.t) else {
            return;
        };
        self.thrown(s, r, b, arr);
        let ended = r.to.min(self.ko);
        let last = (ended - r.t0) / self.beat;
        if last < OPENS {
            // it was broken off: the big apple goes as it came
            let k = 1.0 - ss(0.0, 0.24, s.t - ended);
            if k > 0.08
                && let Some(mut a) = self.apple(s, r, last)
            {
                a.k = (a.k.0 * k, a.k.1 * k);
                let (name, o, _) = a.put();
                sprite(name).draw(arr, a.foot, &o);
            }
            return;
        }
        let Some(shut) = r.dums[2] else {
            return;
        };
        self.clapped(s, r, b, arr);
        Last::owns_up(s, arr, shut + 0.3);
    }

    /// The one time it does not have an excuse, from `from` on: in the middle, for everybody to read.
    fn owns_up(s: &Scene<'_>, arr: &mut Img<f32>, from: f64) {
        let (age, life) = (s.t - from, 2.0);
        if !(0.0..life).contains(&age) {
            return;
        }
        let k = pop(age / 0.2) * (1.0 - ss(life - 0.12, life, age));
        word(arr, "ON PURPOSE.", (180.0, WORDS + 33.0), 3, k, SAID, 1.0);
    }
}
