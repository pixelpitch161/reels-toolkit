//! LOVE AT FIRST SHOT, drawn: the heart on the point of the arrow, the hearts in the enemy's eyes, and the corner post it
//! falls in love with. The post opens one eye, slaps, bumps with its hip, ducks, and catches the fruit on its own head
//! while the enemy flies out of the ring. The enemy climbs back in, very small, and its heart cracks and drops on it.
//!
//! When the arrow finds nobody it is the post that is in love: it stretches its neck and kisses whoever is nearer, and the
//! lipstick stays on that ball for a while.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{POST, R_BALL as R};

use super::act::{Act, Ball, Fruit, Hands, Pose, Scene};
use super::kit::{
    Arrow, Bow, EDGE, Put, STD, STRUNG, Tip, angle, dirp, ink, lerp_a, quiver, shape, sprite, stroke, twang,
};
use super::pen::{
    P2, W2, WHITE, arc, clear_spot, dist, dust_ring, lerp, lerp_p, line, oval, pop, puff, put, px, rnd, round, shadow,
    spans, spring, ss, star, text_w, word,
};
use super::shot::Shots;

/// The four posts as the fight counts them: the top one, the right one, the bottom one, the left one.
const POSTS: [W2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
/// Beats from the start, as the fight has them: the arrow is there, the slap, the bump, the enemy is over the corner, it
/// climbs back, the heart is on its head.
const HEART: f64 = 0.5;
const SLAP: f64 = 2.0;
const BONK: f64 = 4.0;
const OVER: f64 = 5.75;
const CLIMB: f64 = 7.0;
const PLONK: f64 = 8.0;
/// Only on the picture: the arrow leaves the bow, it is on its back again, the fruit lands on the post, the enemy looks over
/// the ropes, the fruit hops home and is there.
const LOOSE: f64 = 0.3;
const HOME: f64 = 2.85;
const CAUGHT: f64 = 6.5;
const PEEP: f64 = 6.5;
const HOP: [f64; 2] = [8.3, 8.95];

/// Words of love: the upper and the lower half of a letter.
const ROSY: [V3; 2] = [[255.0, 226.0, 238.0], [255.0, 128.0, 178.0]];
/// The post: its body, its shade, the pads of one that belongs to nobody.
const BODY: [V3; 2] = [[242.0, 238.0, 250.0], [200.0, 194.0, 222.0]];
const MINT: V3 = [120.0, 206.0, 198.0];
/// How long the lipstick stays (seconds), and how long the post takes to stand still again when it is over.
const STAIN: f64 = 4.0;
const AWAY: f64 = 0.3;

/// One of them.
#[derive(Clone, Copy, Debug, Default)]
struct One {
    t0: f64,
    beat: f64,
    post: usize,
    /// Where the ball stands at the foot of the post, and the way from there into the ring.
    foot: W2,
    m: W2,
    /// The enemy is in love: when, and where it was.
    heart: Option<(f64, W2)>,
    /// The post is: whom it kisses (0 the enemy, 1 the Cello, 2 nobody), when, where the enemy was when the arrow came.
    kiss: Option<(i64, f64, W2)>,
    slap: Option<f64>,
    bonk: Option<f64>,
    out: Option<f64>,
    plonk: Option<f64>,
    end: Option<f64>,
}

impl One {
    fn s(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    fn at(&self, s: f64) -> f64 {
        self.t0 + s * self.beat
    }

    fn end(&self) -> f64 {
        self.end.unwrap_or(f64::MAX)
    }
}

/// How the post stands.
#[derive(Clone, Copy, Debug)]
struct Stand {
    /// How far it has grown out of the corner (0 to 1), how tall it is squashed.
    grow: f64,
    sy: f64,
    /// How far its head and its hip are to the ring's side (pixels).
    lean: f64,
    hip: f64,
    face: &'static str,
    /// How far its eyes are open (a blink between two faces).
    lids: f64,
}

/// All of them.
#[derive(Clone, Debug, Default)]
pub(super) struct Love {
    all: Vec<One>,
    k: usize,
}

const FLOOR: u32 = 0;

/// The outline of a heart `w` pixels wide round (0, 0).
fn heart_line(w: f64) -> Vec<P2> {
    (0..44)
        .map(|i| {
            let a = TAU * f64::from(i) / 44.0;
            let s = dmath::sin(a);
            let y = 13.0 * dmath::cos(a) - 5.0 * dmath::cos(2.0 * a) - 2.0 * dmath::cos(3.0 * a) - dmath::cos(4.0 * a);
            (16.0 * s * s * s * w / 32.0, -(y + 2.5) * w / 32.0)
        })
        .collect()
}

/// A heart: `w` pixels wide, squashed by `k`, turned, cracked from its notch down (`crack`, 0 to 1).
fn heart(arr: &mut Img<f32>, c: P2, w: f64, k: P2, th: f64, crack: f64) {
    if w * k.0 < 3.0 || w * k.1 < 3.0 {
        return;
    }
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let to = |p: P2| {
        let (x, y) = (p.0 * k.0, p.1 * k.1);
        (c.0 + x * co - y * si, c.1 + x * si + y * co)
    };
    let edge = if w > 60.0 { 2.0 } else { 1.0 };
    let rim: Vec<P2> = heart_line(w).into_iter().map(to).collect();
    shape(arr, &rim, ink(b'i'), edge);
    // the lit part: the same heart, a little smaller, towards the light
    let lit: Vec<P2> = heart_line(0.86 * w)
        .into_iter()
        .map(|p| to((p.0 - 0.055 * w, p.1 - 0.05 * w)))
        .collect();
    fill_in(arr, &lit, ink(b'K'));
    let shine: Vec<P2> = (0..20)
        .map(|i| {
            let d = dirp(TAU * f64::from(i) / 20.0);
            let (x, y) = (0.115 * w * d.0, 0.07 * w * d.1);
            to((-0.27 * w + 0.8 * x + 0.6 * y, -0.25 * w - 0.6 * x + 0.8 * y))
        })
        .collect();
    fill_in(arr, &shine, ink(b'I'));
    if crack > 0.02 {
        let way = [
            (0.0, -0.24),
            (-0.075, -0.10),
            (0.085, 0.03),
            (-0.07, 0.15),
            (0.05, 0.27),
            (0.0, 0.46),
        ];
        let mut left = crack * 5.0;
        for q in way.windows(2) {
            if left <= 0.0 {
                break;
            }
            let u = left.min(1.0);
            let (a, b) = ((q[0].0 * w, q[0].1 * w), (q[1].0 * w, q[1].1 * w));
            let b = lerp_p(a, b, u);
            line(
                arr,
                to((a.0 + 1.6, a.1 + 1.2)),
                to((b.0 + 1.6, b.1 + 1.2)),
                2.6,
                ink(b'I'),
                1.0,
            );
            line(arr, to(a), to(b), 3.4, EDGE, 1.0);
            left -= 1.0;
        }
    }
}

/// A polygon that is there even when it is thinner than a pixel's middle.
fn fill_in(arr: &mut Img<f32>, pts: &[P2], col: V3) {
    spans(pts, |x, y| put(arr, x, y, col, 1.0));
}

/// A small heart of the sprites, `k` times its size.
fn small(arr: &mut Img<f32>, name: &str, c: P2, k: f64, th: f64) {
    sprite(name).draw(
        arr,
        c,
        &Put {
            k: (k, k),
            th,
            ..Put::default()
        },
    );
}

/// Small hearts thrown out from `c`, `age` seconds ago: `n` of them, `far` pixels, and down again.
fn burst(arr: &mut Img<f32>, c: P2, age: f64, n: usize, far: f64, seed: u64) {
    const LIFE: f64 = 0.62;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    let u = age / LIFE;
    for i in 0..n {
        let q = seed + 13 * i as u64;
        let a = (i as f64 + 0.7 * rnd(q, 1)) / n as f64 * TAU;
        let go = (1.0 - dmath::exp(-6.0 * age)) * far * (0.65 + 0.5 * rnd(q, 2));
        let p = (
            c.0 + go * dmath::cos(a),
            c.1 + 0.8 * go * dmath::sin(a) - 20.0 * u + 78.0 * u * u,
        );
        let k = pop(age / 0.1) * (1.0 - ss(0.62, 1.0, u));
        let name = if rnd(q, 3) < 0.45 { "HEART_13" } else { "HEART_9" };
        small(arr, name, p, k * (0.9 + 0.35 * rnd(q, 4)), 0.5 * (rnd(q, 5) - 0.5));
    }
}

/// The place of a letter's worth of `s` between marks: 0 at `a`, 1 at `b`, fast at the end.
fn snap(a: f64, b: f64, s: f64) -> f64 {
    let u = ((s - a) / (b - a)).clamp(0.0, 1.0);
    u * u * u
}

impl Love {
    fn last(&mut self) -> Option<&mut One> {
        self.all.last_mut()
    }

    /// The one that is on at `t`, or was until `more` seconds ago.
    fn one(&self, t: f64, more: f64) -> Option<&One> {
        let i = self.all.partition_point(|o| o.t0 <= t).checked_sub(1)?;
        self.all.get(i).filter(|o| t < o.end() + more)
    }

    /// The foot of the grown post on the picture, and on which side of it the ring is (1 the right).
    fn stands(&self, s: &Scene<'_>, o: &One) -> (P2, f64) {
        let c = POSTS[o.post.min(3)];
        let b = px(s.cam(), [c[0] * POST, c[1] * POST], 0.0);
        let me = px(s.cam(), s.was(s.k, o.t0), R).0;
        match o.post {
            // (the ball stands before the corner: the post steps beside it, away from the Cello)
            2 => {
                let side = if me >= b.0 { 1.0 } else { -1.0 };
                ((b.0 - 50.0 * side, b.1 + 1.0), side)
            }
            0 => ((b.0, b.1 + 3.0), if me <= b.0 { 1.0 } else { -1.0 }),
            1 => ((b.0.min(W as f64 - 22.0), b.1 + 3.0), -1.0),
            _ => ((b.0.max(22.0), b.1 + 3.0), 1.0),
        }
    }

    /// How tall it grows (pixels): the one at the back looks over the move's name.
    fn tall(o: &One) -> f64 {
        if o.post == 0 { 126.0 } else { 98.0 }
    }

    /// How the post stands at `t`; `None`: it is a post.
    fn stand(o: &One, t: f64) -> Option<Stand> {
        let s = o.s(t);
        let wakes = if o.kiss.is_some() { 0.72 } else { 0.6 };
        // (it sinks back when all is over)
        let gone = ss(o.end() - 0.02, o.end() + AWAY, t);
        if s < wakes || gone >= 1.0 {
            return None;
        }
        let grow = pop((s - wakes) / 0.55) * (1.0 - gone);
        let mut p = Stand {
            grow,
            sy: 1.0,
            lean: 0.0,
            hip: 0.0,
            face: "FACE_SLEEP",
            lids: 1.0,
        };
        let mut faces: Vec<(f64, &'static str)> = vec![(0.0, "FACE_SLEEP")];
        if let Some((whom, ..)) = o.kiss {
            faces.extend([
                (0.95, "FACE_OH"),
                (1.3, "FACE_LOVE"),
                (2.35, "FACE_PUCKER"),
                (3.6, if whom == 2 { "FACE_OH" } else { "FACE_LOVE" }),
            ]);
            // it sways, in love
            let sway = ss(1.2, 1.5, s) * (1.0 - ss(2.2, 2.4, s)) + ss(3.6, 3.8, s);
            p.lean = 7.0 * sway * dmath::sin(PI * 2.0 * s);
            p.hip = -5.0 * sway * dmath::sin(PI * 2.0 * s);
            p.lean -= 16.0 * ss(2.4, 2.8, s) * (1.0 - snap(2.84, 2.96, s));
        } else {
            faces.extend([
                (1.02, "FACE_WAKE"),
                (1.36, "FACE_OH"),
                (1.66, "FACE_ANGRY"),
                (2.7, "FACE_SLEEP"),
                (3.4, "FACE_WAKE"),
                (3.6, "FACE_ANGRY"),
                (4.55, "FACE_SLEEP"),
                (5.22, "FACE_WAKE"),
                (5.4, "FACE_SMUG"),
                (CAUGHT, "FACE_OH"),
                (CAUGHT + 0.42, "FACE_SMUG"),
                (PLONK, "FACE_OH"),
                (PLONK + 0.45, "FACE_SLEEP"),
            ]);
            // the slap goes through all of it
            p.lean += -9.0 * ss(1.5, 1.86, s) * (1.0 - snap(1.88, SLAP, s));
            p.lean += 13.0 * snap(1.88, SLAP, s) * (1.0 - ss(2.12, 2.5, s));
            // the hip: back, and out
            p.hip += -13.0 * ss(3.5, 3.86, s) * (1.0 - snap(3.88, BONK, s));
            p.lean += 8.0 * ss(3.5, 3.86, s) * (1.0 - snap(3.88, BONK, s));
            if s >= 3.88 {
                p.hip += 25.0
                    * snap(3.88, BONK, s)
                    * if s < BONK {
                        1.0
                    } else {
                        spring(t - o.at(BONK), 3.4, 6.0)
                    };
                p.lean -= 7.0
                    * snap(3.88, BONK, s)
                    * if s < BONK {
                        1.0
                    } else {
                        spring(t - o.at(BONK), 3.4, 6.0)
                    };
            }
            // down under it, and up again
            let up = o.at(OVER + 0.32);
            if t < up {
                p.sy = 1.0 + 0.07 * ss(5.05, 5.25, s) - 0.67 * ss(5.3, 5.55, s);
            } else {
                p.sy = 1.0 - 0.60 * spring(t - up, 2.9, 7.5);
            }
            // the fruit lands on it, and the heart next to it
            p.sy -= 0.16 * bump(t - o.at(CAUGHT)) + 0.12 * bump(t - o.at(PLONK));
        }
        let i = faces.partition_point(|f| f.0 <= s).max(1) - 1;
        p.face = faces[i].1;
        let next = faces.get(i + 1).map_or(f64::MAX, |f| f.0);
        let away = (s - faces[i].0).min(next - s) * o.beat;
        p.lids = if i == 0 && away > 0.0 && s < next - 0.1 {
            1.0
        } else {
            ss(-0.02, 0.05, away).max(0.25)
        };
        Some(p)
    }

    /// The post's middle line, from its foot (0) to its head (1), and which way that goes there.
    fn spine(base: P2, side: f64, h: f64, p: &Stand) -> impl Fn(f64) -> P2 {
        let (lean, hip) = (side * p.lean, side * p.hip);
        move |u: f64| (base.0 + lean * u * u + hip * dmath::sin(PI * u), base.1 - h * u)
    }

    /// Where the fruit stands on the post's head.
    fn crown(&self, s: &Scene<'_>, o: &One) -> P2 {
        let (base, side) = self.stands(s, o);
        let Some(p) = Love::stand(o, s.t) else {
            return (base.0, base.1 - 40.0);
        };
        let h = Love::tall(o) * p.grow.max(0.3) * p.sy;
        let q = Love::spine(base, side, h, &p)(1.0);
        (q.0, q.1 - 5.0)
    }

    /// Draws the grown post.
    fn draw_post(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        let Some(p) = Love::stand(o, s.t) else {
            return;
        };
        let (base, side) = self.stands(s, o);
        let h = Love::tall(o) * p.grow * p.sy;
        if h < 6.0 {
            return;
        }
        let half = 17.0 * p.grow.clamp(0.4, 1.0) * (1.0 / p.sy.max(0.3)).sqrt().clamp(0.85, 1.5);
        let on = Love::spine(base, side, h, &p);
        self.body(s, o, arr, &on, half, h);
        let up = if o.post == 0 { 0.74 } else { 0.68 };
        let c = on(up);
        let tilt = 0.006 * side * p.lean;
        let k = p.grow.clamp(0.4, 1.0);
        sprite(p.face).draw(
            arr,
            c,
            &Put {
                k: (k * (half / 17.0).min(1.15), k * p.lids * p.sy.clamp(0.62, 1.05)),
                // (it looks into the ring)
                left: side < 0.0,
                th: tilt,
                ..Put::default()
            },
        );
    }

    /// The post's body along the line `on`: white, with the corner's pads and a cap.
    fn body(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>, on: &dyn Fn(f64) -> P2, half: f64, h: f64) {
        let pad = match o.post {
            1 => s.p.col[1],
            3 => s.p.col[0],
            _ => MINT,
        };
        let pad = pad.map(|v| 0.82 * v + 0.18 * 255.0);
        let low = pad.map(|v| 0.7 * v);
        let row = |a: f64, b: f64, w0: f64, w1: f64| -> Vec<P2> {
            let n = 12;
            let l = (0..=n).map(|i| on(lerp(a, b, f64::from(i) / f64::from(n))));
            let left: Vec<P2> = l.clone().map(|q| (q.0 + w0, q.1)).collect();
            let mut right: Vec<P2> = l.map(|q| (q.0 + w1, q.1)).collect();
            right.reverse();
            [left, right].concat()
        };
        let foot = on(0.0);
        shadow(arr, (foot.0, foot.1), half + 8.0, 6.0, 0.42);
        shape(arr, &row(0.0, 1.0, -half, half), BODY[0], 1.4);
        fill_in(arr, &row(0.0, 1.0, half - 6.0, half), BODY[1]);
        for (a, b) in [(0.05, 0.14), (0.21, 0.30)] {
            fill_in(arr, &row(a, b, -half, half), pad);
            fill_in(arr, &row(a, b, half - 6.0, half), low);
        }
        // the cap: a cushion, wider than the post
        let q = on(1.0);
        let (w, u) = (1.24 * half, (h / 98.0).clamp(0.4, 1.0));
        let cap = [
            (q.0 - w, q.1 + 5.0 * u),
            (q.0 - w, q.1 - 2.0 * u),
            (q.0 - 0.8 * w, q.1 - 6.0 * u),
            (q.0 + 0.8 * w, q.1 - 6.0 * u),
            (q.0 + w, q.1 - 2.0 * u),
            (q.0 + w, q.1 + 5.0 * u),
        ];
        shape(arr, &cap, pad, 1.4);
        line(
            arr,
            (q.0 - 0.72 * w, q.1 - 3.5 * u),
            (q.0 + 0.3 * w, q.1 - 3.5 * u),
            1.6,
            pad.map(|v| 0.45 * v + 0.55 * 255.0),
            1.0,
        );
        line(
            arr,
            (q.0 - 0.9 * w, q.1 + 4.0 * u),
            (q.0 + 0.95 * w, q.1 + 4.0 * u),
            1.6,
            low,
            1.0,
        );
    }

    /// Its arm, that comes down on the glass.
    fn draw_arm(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        let q = o.s(s.t);
        if o.heart.is_none() || !(1.44..2.62).contains(&q) || s.t >= o.end() {
            return;
        }
        let Some(p) = Love::stand(o, s.t) else {
            return;
        };
        let (base, side) = self.stands(s, o);
        let h = Love::tall(o) * p.grow * p.sy;
        let at = Love::spine(base, side, h, &p)(if o.post == 0 { 0.30 } else { 0.42 });
        let from = (at.0 + 13.0 * side, at.1);
        let foot = px(s.cam(), o.foot, R);
        let to = (foot.0 - 5.0 * side * if o.post == 0 { -2.4 } else { 1.0 }, foot.1 - 6.0);
        // up behind its head, down through the air in front of it, and on past the ball
        let up = -PI / 2.0 - 0.45 * side;
        let hit = angle(from, to);
        let sweep = |u: f64| {
            // (always through the ring's side, never through the post)
            let d = if side > 0.0 {
                (hit - up).rem_euclid(TAU)
            } else {
                -(up - hit).rem_euclid(TAU)
            };
            up + d * u
        };
        let raise = ss(1.46, 1.80, q);
        let blow = snap(1.86, SLAP, q);
        let past = ss(SLAP + 0.06, SLAP + 0.26, q);
        let back = ss(2.32, 2.6, q);
        let a = sweep(blow + 0.22 * past);
        let long = lerp(lerp(8.0, 50.0, pop(raise)), dist(from, to), blow) * (1.0 - back);
        if long < 6.0 {
            return;
        }
        let d = dirp(a);
        let tip = (from.0 + d.0 * long, from.1 + d.1 * long);
        // (the elbow lags behind)
        let lag = -14.0 * side * (1.0 - blow) * raise - 6.0 * side * blow;
        let mid = (
            lerp(from.0, tip.0, 0.5) - d.1 * lag,
            lerp(from.1, tip.1, 0.5) + d.0 * lag,
        );
        let wrist = lerp_p(from, tip, 0.62);
        let pts: Vec<P2> = (0..=10)
            .map(|i| {
                let u = f64::from(i) / 10.0;
                lerp_p(lerp_p(from, mid, u), lerp_p(mid, wrist, u), u)
            })
            .collect();
        stroke(arr, &pts, 8.0, 1.3, |v, _| BODY[usize::from(v < -0.2)]);
        // what the blow leaves in the air
        if blow > 0.0 && past < 0.6 {
            for i in 1..6 {
                let b = sweep((blow - 0.055 * f64::from(i)).max(0.0));
                let e = dirp(b);
                let r = lerp(50.0, dist(from, to), blow) + 8.0;
                let c = (from.0 + e.0 * r, from.1 + e.1 * r);
                oval(
                    arr,
                    c,
                    7.0 - f64::from(i),
                    7.0 - f64::from(i),
                    WHITE,
                    0.42 - 0.07 * f64::from(i),
                );
            }
        }
        let swell = 1.0 + 0.3 * (1.0 - ss(0.02, 0.2, (s.t - o.at(SLAP)).abs())) * blow;
        let k = (0.55 + 0.5 * raise) * swell * (1.0 - 0.5 * back);
        sprite("GLOVE").draw(
            arr,
            wrist,
            &Put {
                k: (k, k),
                left: side < 0.0,
                th: angle(wrist, tip) + PI / 2.0,
                ..Put::default()
            },
        );
    }

    /// How far the post in love has stretched its neck (0 to 1).
    fn reach(o: &One, t: f64) -> f64 {
        let q = o.s(t);
        let far = snap(2.84, 2.98, q) * (1.0 - ss(3.42, 3.6, q));
        if o.kiss.is_none() || t >= o.end() || far < 0.08 {
            0.0
        } else {
            far
        }
    }

    /// The post in love: its neck, and its lips on whoever is nearer.
    fn draw_kiss(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        let Some((whom, when, _)) = o.kiss else {
            return;
        };
        let far = Love::reach(o, s.t);
        if far <= 0.0 {
            return;
        }
        let Some(p) = Love::stand(o, s.t) else {
            return;
        };
        let (base, side) = self.stands(s, o);
        let h = Love::tall(o) * p.grow;
        let top = Love::spine(base, side, h, &p)(1.0);
        let goal = match whom {
            0 | 1 => {
                let kk = if whom == 1 { s.k } else { 1 - s.k };
                let c = if whom == 1 { s.me_px() } else { s.foe_px() };
                let d = dirp(angle(c, (top.0, top.1 + 26.0)));
                let r = s.ball_r(if kk == s.k { s.me } else { s.foe }) + 6.0;
                (c.0 + d.0 * r, c.1 + d.1 * r)
            }
            _ => (base.0 + side * 84.0, base.1 - 44.0),
        };
        // (a hold with a push in it)
        let push = 3.0 * dmath::sin(PI * 6.0 * (s.t - when).max(0.0)) * dmath::exp(-5.0 * (s.t - when).max(0.0));
        let end = lerp_p((top.0 + side * 10.0, top.1 + 20.0), goal, far);
        let knee = (lerp(base.0, end.0, 0.12), base.1 - h - 34.0 * far);
        let on = |u: f64| lerp_p(lerp_p(base, knee, u), lerp_p(knee, end, u), u);
        let pad = match o.post {
            1 => s.p.col[1],
            3 => s.p.col[0],
            _ => MINT,
        }
        .map(|v| 0.82 * v + 0.18 * 255.0);
        let pts: Vec<P2> = (0..=26).map(|i| on(f64::from(i) / 26.0 * 0.97)).collect();
        let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
        shadow(arr, base, 26.0, 6.0, 0.4);
        stroke(arr, &pts, 29.0, 1.5, |v, al| {
            let u = al / long.max(1.0);
            if (0.05..0.13).contains(&u) || (0.2..0.27).contains(&u) {
                pad
            } else {
                BODY[usize::from(v < -0.55)]
            }
        });
        // (without its mouth: that is at the end of the neck)
        let c = on(0.6);
        sprite("FACE_NECK").draw(
            arr,
            (c.0, c.1),
            &Put {
                left: side < 0.0,
                ..Put::default()
            },
        );
        let a = angle(on(0.86), end);
        let d = dirp(a);
        let k = 1.25 + 0.25 * bump(s.t - when);
        sprite("LIPS_KISS").draw(
            arr,
            (end.0 - d.0 * (24.0 - push), end.1 - d.1 * (24.0 - push)),
            &Put {
                k: (k, k),
                th: a,
                ..Put::default()
            },
        );
    }

    /// A word by the ball `kk`, from `from` on for `life` seconds.
    #[allow(clippy::too_many_arguments)]
    fn say(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>, says: &str, kk: usize, from: f64, life: f64) {
        let age = s.t - from;
        if !(0.0..life).contains(&age) {
            return;
        }
        let half = (text_w(says, 2) as f64 / 2.0 + 3.0, 10.0);
        let balls = |u: f64, kk: usize| px(s.cam(), s.was(kk, from + u * life), R);
        let (c, e) = (balls(0.5, kk), balls(0.5, 1 - kk));
        let base = self.stands(s, o).0;
        // clear of everybody for as long as it is there, and of the post
        let mut keep = vec![e, (e.0, e.1 - 42.0), (base.0, base.1 - 26.0), (base.0, base.1 - 72.0)];
        for u in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let b = balls(u, kk);
            keep.extend([b, (b.0, b.1 - 40.0)]);
            // (and of the number of the blow, which stands beside the ball)
            if kk != s.k {
                keep.push((b.0 + if b.0 < e.0 { -58.0 } else { 58.0 }, b.1 + 6.0));
            }
        }
        let out = half.0 + 36.0;
        let far = if c.0 < W as f64 / 2.0 { 1.0 } else { -1.0 };
        let spots = [
            (0.0, 48.0),
            (far * out, 8.0),
            (-far * out, 8.0),
            (far * out, 40.0),
            (-far * out, 40.0),
            (0.0, 64.0),
            (0.0, 88.0),
            (-far * out, 62.0),
            (far * out, 62.0),
            (far * out, -30.0),
            (-far * out, -30.0),
        ]
        .map(|w| (c.0 + w.0, c.1 + w.1));
        let at = clear_spot(&spots, half, &keep);
        let k = pop(age / 0.14) * (1.0 - ss(life - 0.1, life, age));
        let tremble = 2.5 * dmath::exp(-9.0 * age) * dmath::sin(60.0 * age);
        word(arr, says, (at.0 + tremble, at.1), 2, k, ROSY, 1.0);
    }

    /// The big heart over the enemy, and what is left of it.
    fn draw_heart(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        const WIDE: f64 = 112.0;
        let q = o.s(s.t);
        if o.out.is_none() || q < CLIMB + 0.12 || (o.plonk.is_none() && s.t >= o.end()) {
            return;
        }
        let c = s.foe_px();
        let since = s.t - o.at(PLONK);
        let burst_at = 0.17;
        if since > burst_at {
            let g = px(s.cam(), s.was(1 - s.k, o.at(PLONK)), R);
            burst(arr, (g.0, g.1 - 34.0), since - burst_at, 13, 66.0, (o.t0 * 61.0) as u64);
            return;
        }
        let r = s.ball_r(s.foe);
        // it hangs, its point over the ball
        let hang = (c.0, c.1 - r - 70.0);
        if since < 0.0 {
            // out of its eyes, up, and big
            let u = (q - CLIMB - 0.12) / 0.38;
            let grow = pop(u.min(1.0));
            let from = (c.0, c.1 - 6.0);
            let bob = 2.5 * dmath::sin(PI * 2.0 * (q - CLIMB)) * ss(0.8, 1.0, u);
            let crack = [(7.52, 0.34), (7.64, 0.68), (7.76, 1.0)];
            let done = crack.iter().filter(|c| q >= c.0).map(|c| c.1).fold(0.0, f64::max);
            // every jerk of the crack shakes it
            let shake: f64 = crack.iter().map(|c| 5.0 * spring(s.t - o.at(c.0), 14.0, 16.0)).sum();
            let lift = 9.0 * ss(7.72, 7.88, q);
            let fall = snap(7.87, PLONK, q);
            let at = lerp_p(from, (hang.0, hang.1 + bob), ss(0.0, 0.9, u));
            let to = (c.0, c.1 - r - 24.0);
            let p = (at.0 + shake, lerp(at.1 - lift, to.1, fall));
            let k = (1.0 - 0.1 * fall, 1.0 + 0.14 * fall);
            heart(arr, p, WIDE * grow.max(0.1), k, 0.06 * shake / 5.0, done);
            return;
        }
        // on its head, whole, flat for a moment
        let sq = 1.0 - ss(0.0, burst_at, since) * 0.55;
        let k = (1.0 + 0.24 * sq, 1.0 - 0.32 * sq);
        heart(arr, (c.0, c.1 - 0.42 * WIDE * k.1 + 8.0), WIDE, k, 0.0, 1.0);
    }

    /// The hearts in its eyes.
    fn draw_eyes(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        let Some((t, _)) = o.heart else {
            return;
        };
        let q = o.s(s.t);
        if s.t < t || q >= CLIMB + 0.2 || s.t >= o.end() || !s.f.fs[1 - s.k].vis {
            return;
        }
        let c = s.foe_px();
        let b = Love::foe_ball(o, s.t, &s.pose);
        let (co, si) = (dmath::cos(b.turn), dmath::sin(b.turn));
        // twice as fast as the bar: its heart
        let beat = dmath::exp(-5.0 * (2.0 * q).rem_euclid(1.0));
        let k = pop((s.t - t) / 0.18) * (0.82 + 0.24 * beat) * b.scale * (1.0 - ss(CLIMB, CLIMB + 0.2, q));
        for side in [-1.0, 1.0] {
            let (x, y) = (9.0 * side * b.sx, -9.0 * b.sy);
            small(
                arr,
                "HEART_18",
                (c.0 + x * co - y * si, c.1 + x * si + y * co),
                k,
                b.turn,
            );
        }
    }

    /// What the slap left on the glass.
    fn draw_print(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        let Some(t) = o.slap else {
            return;
        };
        let life = o.end().min(o.at(8.5)) + 1.2 - s.t;
        if s.t < t || life <= 0.0 || !s.f.fs[1 - s.k].vis {
            return;
        }
        let (_, side) = self.stands(s, o);
        let c = s.foe_px();
        let b = Love::foe_ball(o, s.t, &s.pose);
        let turn = if s.t < o.end() { b.turn } else { 0.0 };
        let (co, si) = (dmath::cos(turn), dmath::sin(turn));
        let (x, y) = (-side * 9.5 * b.sx, 7.0 * b.sy);
        sprite("HAND_MARK").draw(
            arr,
            (c.0 + x * co - y * si, c.1 + x * si + y * co),
            &Put {
                k: (0.88 * b.sx * b.scale, 0.88 * b.sy * b.scale),
                left: side < 0.0,
                th: turn - 0.3 * side,
                a: 0.9 * ss(0.0, 0.4, life),
                ..Put::default()
            },
        );
    }

    /// The kiss on the glass.
    fn draw_stain(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let kisses = self.all.iter().rev().filter_map(|o| o.kiss);
        let Some((whom, when, _)) = kisses.filter(|k| k.0 != 2).find(|k| s.t >= k.1) else {
            return;
        };
        let age = s.t - when - 0.1;
        let kk = if whom == 1 { s.k } else { 1 - s.k };
        if !(0.0..STAIN).contains(&age) || !s.f.fs[kk].vis {
            return;
        }
        let c = if whom == 1 { s.me_px() } else { s.foe_px() };
        let k = 1.0 + 0.35 * (1.0 - ss(0.0, 0.12, age));
        sprite("LIPSTICK").draw(
            arr,
            (c.0 - 3.0, c.1 - 7.0),
            &Put {
                k: (k, k),
                th: -0.25,
                a: 1.0 - ss(STAIN - 0.5, STAIN, age),
                ..Put::default()
            },
        );
    }

    /// The enemy in love.
    fn foe_ball(o: &One, t: f64, pose: &Pose) -> Ball {
        let s = o.s(t);
        let mut b = Ball::up(pose.foe_z);
        let out = [-o.m[0], -o.m[1]];
        // the skips: it lands soft, and leans into every one
        let skips = |b: Ball, most: f64| {
            let h = dmath::sin(PI * 2.0 * s).abs();
            let low = (1.0 - h) * (1.0 - h);
            let lean = if (2.0 * s).floor().rem_euclid(2.0) < 1.0 {
                1.0
            } else {
                -1.0
            };
            Ball {
                turn: 0.24 * most * lean * h,
                ..b.squash(1.0 + 0.2 * most * low, 1.0 - 0.22 * most * low)
            }
        };
        // thrown back from the post: flat on it for two frames, then it turns over
        let blown = |b: Ball, age: f64, turns: f64, hard: f64| {
            let u = (age / (0.55 * o.beat)).clamp(0.0, 1.0);
            let flat = spring(age, 5.0, 9.0);
            Ball {
                turn: turns * TAU * (1.0 - (1.0 - u) * (1.0 - u)),
                ..b.squash(1.0 - hard * flat, 1.0 + 0.8 * hard * flat)
            }
        };
        let away = if o.m[0] - o.m[1] >= 0.0 { 1.0 } else { -1.0 };
        if s < SLAP {
            b = skips(b, ss(HEART, HEART + 0.4, s));
            let hit = spring(t - o.at(HEART), 5.0, 9.0);
            if t >= o.at(HEART) {
                b.sx += 0.24 * hit;
                b.sy -= 0.2 * hit;
            }
        } else if s < SLAP + 0.6 {
            b = blown(b, t - o.at(SLAP), away, 0.32);
        } else if s < BONK {
            b = skips(b, 1.0);
        } else if s < BONK + 0.6 {
            b = blown(b, t - o.at(BONK), away, 0.42);
        } else if s < OVER {
            b = skips(b, 1.0);
            // it runs so fast that it gets long
            let fast = ss(5.25, OVER, s);
            b.sx += 0.16 * fast;
            b.sy -= 0.1 * fast;
        } else if s < PEEP {
            // over the corner, head over heels
            let far = [5.4, 3.3, 4.6, 3.3][o.post.min(3)];
            let big = [-0.35, 0.1, 0.35, 0.1][o.post.min(3)];
            let u = (s - OVER) / 0.55;
            b.off = [out[0] * far * u, out[1] * far * u];
            b.lift = 1.5 * dmath::sin(PI * (0.85 * u.min(1.0) + 0.05));
            b.near = 1.6;
            b.turn = -away * TAU * 1.5 * u;
            b.scale = 1.0 + big * u.min(1.0);
            b = b.squash(1.0 + 0.2 * (1.0 - u.min(1.0)), 1.0 - 0.14 * (1.0 - u.min(1.0)));
            b.hidden = u >= 1.0;
        } else if s < CLIMB {
            // over the ropes again, and it is very small
            let u = (s - PEEP) / (CLIMB - PEEP);
            let far = [2.4, 2.2, 1.6, 2.2][o.post.min(3)] * (1.0 - ss(0.0, 1.0, u));
            b.off = [out[0] * far, out[1] * far];
            b.lift = 0.95 * dmath::sin(PI * u.min(1.0)) + 0.1;
            b.scale = 0.78;
            b.near = 1.2;
            b.turn = -away * 0.9 * (1.0 - u);
        } else if s < PLONK {
            b.scale = 0.78;
            // it lands, and hangs its head
            let sad = ss(PLONK - 0.25, PLONK - 0.1, s);
            let soft = bump(t - o.at(PLONK - 0.25));
            b = b.squash(1.0 + 0.16 * soft + 0.05 * sad, 1.0 - 0.2 * soft - 0.06 * sad);
        } else {
            let age = t - o.at(PLONK);
            let flat = if age < 0.17 { 1.0 } else { spring(age - 0.17, 4.2, 9.0) };
            b.scale = lerp(0.78, 1.0, ss(0.02, 0.2, age));
            b = b.squash(1.0 + 0.42 * flat, 1.0 - 0.46 * flat);
        }
        b
    }
}

/// A knock: up to 1 and gone again in a quarter of a second.
fn bump(age: f64) -> f64 {
    if !(0.0..0.3).contains(&age) {
        return 0.0;
    }
    dmath::sin(PI * (age / 0.3).sqrt())
}

impl Act for Love {
    fn read(&mut self, e: &Event) {
        let t = e.t;
        match e.kind.as_str() {
            "cea_start" => self.all.push(One {
                t0: e.f(3),
                post: e.i(4).clamp(0, 3) as usize,
                foot: [e.f(5), e.f(6)],
                m: [e.f(7), e.f(8)],
                ..One::default()
            }),
            "cea_heart" => {
                let at = [e.f(3), e.f(4)];
                if let Some(o) = self.last() {
                    o.heart = Some((t, at));
                }
            }
            "cea_kiss" => {
                let k = (e.i(3), e.f(4), [e.f(5), e.f(6)]);
                if let Some(o) = self.last() {
                    o.kiss = Some(k);
                }
            }
            "cea_hit" => {
                let second = e.i(3) == 1;
                if let Some(o) = self.last() {
                    *(if second { &mut o.bonk } else { &mut o.slap }) = Some(t);
                }
            }
            "cea_out" => {
                if let Some(o) = self.last() {
                    o.out = Some(t);
                }
            }
            "cea_plonk" => {
                if let Some(o) = self.last() {
                    o.plonk = Some(t);
                }
            }
            "cea_end" => {
                if let Some(o) = self.last() {
                    o.end = Some(t);
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        for o in &mut self.all {
            o.beat = p.show.grid.beat.max(1e-3);
            // (a K.O. in the middle of it is its end)
            o.end.get_or_insert(p.t_ko);
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let o = self.one(t, 0.0)?;
        if let Some((whom, when, _)) = o.kiss {
            if (whom == 1) != own || whom == 2 || t < when {
                return None;
            }
            // pressed flat by the lips
            let z = if own { pose.me_z } else { pose.foe_z };
            let flat = if t < when + 0.17 {
                1.0
            } else {
                spring(t - when - 0.17, 4.0, 9.0)
            };
            return Some(Ball::up(z).squash(1.0 - 0.2 * flat, 1.0 + 0.14 * flat));
        }
        if own || o.heart.is_none_or(|h| t < h.0) {
            return None;
        }
        Some(Love::foe_ball(o, t, pose))
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let o = self.one(s.t, 0.0)?;
        let q = o.s(s.t);
        let missed = o.kiss.is_some();
        let home = if missed { 4.4 } else { HOME };
        if q >= home {
            return None;
        }
        let back = Shots::walk(s);
        let mut h = back;
        let c = s.me_px();
        let loose = o.at(LOOSE);
        // whom it aims at: the enemy where it is, then where it was
        let goal = |t: f64| {
            let w = s.was(1 - s.k, t.min(o.at(HEART)));
            px(s.cam(), w, R)
        };
        let aim = angle(px(s.cam(), s.was(s.k, s.t.min(loose)), R), goal(s.t.min(loose)));
        let out = ss(0.0, 0.14, q) * (1.0 - ss(0.62, 0.95, q));
        let (on_back, _) = back.bow?;
        if out > 0.0 {
            // from the hip: low, and before anybody has seen it
            let open = if s.t < loose {
                lerp(STRUNG, 0.82, ss(0.06, 0.24, q))
            } else {
                lerp(0.82, STRUNG, ((s.t - loose) / 0.05).min(1.0))
            };
            let hip = (c.0, c.1 + 7.0);
            let mut bow = Bow::held(
                &STD,
                hip,
                lerp_a(on_back.alpha, aim, out),
                open * (0.3 + 0.7 * out),
                44.0 * out,
                6.0 * out,
            );
            bow.grip = lerp_p(on_back.grip, bow.grip, out);
            bow.k = lerp(on_back.k, 0.92, out);
            bow.wob = twang(s.t - loose, 12.0);
            h.bow = Some((bow, true));
            if let Some(hat) = &mut h.hat {
                hat.left = dirp(aim).0 < 0.0;
                let jump = ((s.t - loose) / 0.3).clamp(0.0, 1.0);
                hat.at.1 -= 9.0 * dmath::sin(PI * jump);
                hat.th = 0.3 * dirp(aim).0 * out;
            }
            if s.t < loose {
                // (its point stops short of an enemy that stands close)
                let long = dist(hip, goal(s.t)).clamp(62.0, 112.0);
                let mut a = Arrow::from(bow.nock(), aim, lerp(0.62 * long, long, ss(0.0, 0.16, q)));
                a.head = Tip::Heart;
                h.arrow = Some((a, true));
                return Some(h);
            }
        }
        // in the air, in the enemy (or in the post), and home
        let e = s.foe_px();
        let d = dirp(aim);
        let stuck = |c: P2, alpha: f64, since: f64| {
            let d = dirp(alpha);
            let mut a = Arrow::new((c.0 - d.0 * 9.0, c.1 - d.1 * 9.0), alpha, 84.0);
            a.head = Tip::In;
            a.bend = quiver(s.t - since, false);
            a
        };
        let fly = |from: Arrow, to: P2, u: f64| {
            // turning over all the way, as thrown, and up on its back
            let Some((home, _)) = back.arrow else {
                return from;
            };
            let mut a = home;
            a.tip = arc(from.tip, home.tip, 60.0, u);
            a.alpha = from.alpha + (super::kit::turn(from.alpha, home.alpha) - TAU * dirp(angle(c, to)).0.signum()) * u;
            a.len = lerp(from.len, home.len, u);
            a
        };
        let hit = o.at(HEART);
        if missed {
            let (base, side) = self.stands(s, o);
            let post = (base.0 + side * 9.0, base.1 - 26.0);
            let there = o.at(0.72);
            let a = if s.t < there {
                let from = Arrow::from(px(s.cam(), s.was(s.k, loose), R), aim, 112.0);
                let u = ((s.t - loose) / (there - loose).max(1e-6)).clamp(0.0, 1.0);
                let mut a = from;
                a.tip = lerp_p(from.tip, post, u);
                a.alpha = lerp_a(aim, angle(from.tip, post), ss(0.0, 0.4, u));
                a.len = 130.0;
                a.head = Tip::Heart;
                a
            } else {
                let way = angle(goal(hit), post);
                let a = stuck(post, way, there);
                let u = ((q - 3.7) / (home - 3.7)).clamp(0.0, 1.0);
                if u > 0.0 { fly(a, base, u) } else { a }
            };
            h.arrow = Some((a, true));
            return Some(h);
        }
        if o.heart.is_none() && q >= HEART {
            return Some(back);
        }
        let a = if s.t < hit {
            let from = Arrow::from(px(s.cam(), s.was(s.k, loose), R), aim, 112.0);
            let u = ((s.t - loose) / (hit - loose).max(1e-6)).clamp(0.0, 1.0);
            let mut a = from;
            a.tip = lerp_p(from.tip, (e.0 - d.0 * 6.0, e.1 - d.1 * 6.0), u);
            a.len = 112.0 * 1.2;
            a.head = Tip::Heart;
            a
        } else {
            let turn = if q < SLAP {
                Love::foe_ball(o, s.t, &s.pose).turn
            } else {
                0.0
            };
            let at = if q < SLAP { e } else { px(s.cam(), o.foot, R) };
            // (not through the fruit: its tail leans to the side of the ring)
            let (_, side) = self.stands(s, o);
            let tail = super::kit::turn(-PI / 2.0, aim + PI);
            let aside = if tail.abs() < 0.95 {
                lerp_a(aim, 0.95 * side + PI / 2.0, ss(hit, hit + 0.12, s.t))
            } else {
                aim
            };
            let a = stuck(at, aside + turn, hit);
            let u = ((q - SLAP) / (home - SLAP)).clamp(0.0, 1.0);
            if u > 0.0 { fly(a, e, u) } else { a }
        };
        h.arrow = Some((a, true));
        Some(h)
    }

    fn fruit(&self, s: &Scene<'_>) -> Option<Option<Fruit>> {
        let o = self.one(s.t, 0.3)?;
        o.heart?;
        let q = o.s(s.t);
        let mut f = Fruit {
            kind: s.kind,
            at: Shots::head(s),
            th: 0.0,
            k: (1.0, 1.0),
            over: None,
        };
        let r = s.ball_r(s.foe);
        let b = Love::foe_ball(o, s.t.min(o.end()), &s.pose);
        if o.out.is_none() || q < OVER {
            if s.t >= o.end() || q < HEART {
                return None;
            }
            // on its head, a moment behind it
            f.at.1 += r * (1.0 - b.sy * b.scale);
            f.at.1 -= 5.0 * dmath::sin(PI * 2.0 * (q - 0.12)).abs() * ss(HEART, HEART + 0.4, q);
            f.th = 0.12 * dmath::sin(PI * 2.0 * (q - 0.15));
            for hit in [SLAP, BONK] {
                let u = (q - hit) / 0.62;
                if (0.0..1.0).contains(&u) {
                    // thrown up by the blow
                    f.at.1 = Shots::head(s).1 - 34.0 * dmath::sin(PI * u);
                    f.th = TAU * u;
                }
            }
            return Some(Some(f));
        }
        let crown = self.crown(s, o);
        let heads = |s: &Scene<'_>, kk: f64| {
            let h = Shots::head(s);
            (h.0, h.1 + r * (1.0 - kk))
        };
        if q < CAUGHT {
            // it is left behind in the air, and comes down on another head
            let p = px(s.cam(), s.was(1 - s.k, o.at(OVER)), R);
            let u = (q - OVER) / (CAUGHT - OVER);
            f.at = arc((p.0, p.1 - r), crown, 46.0, u);
            f.th = TAU * u * if crown.0 < p.0 { -1.0 } else { 1.0 };
        } else if q < HOP[0] {
            let soft = bump(s.t - o.at(CAUGHT));
            f.at = crown;
            f.k = (1.0 + 0.1 * soft, 1.0 - 0.14 * soft);
        } else {
            let u = (q - HOP[0]) / (HOP[1] - HOP[0]);
            if u >= 1.0 {
                return None;
            }
            let p = px(s.cam(), o.foot, 0.0);
            f.at = arc(crown, heads(s, 1.0), 40.0, u);
            f.th = TAU * u * if crown.0 < p.0 { 1.0 } else { -1.0 };
        }
        Some(Some(f))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(o) = self.one(s.t, 1.0) else {
            return Vec::new();
        };
        if o.heart.is_some() {
            vec![(f64::MAX, FLOOR)]
        } else {
            Vec::new()
        }
    }

    fn draw(&self, s: &Scene<'_>, _layer: u32, arr: &mut Img<f32>) {
        let Some(o) = self.one(s.t, 1.0) else {
            return;
        };
        let seed = (o.t0 * 60.0) as u64;
        for (i, hit) in [(0_u64, o.slap), (1, o.bonk), (2, o.plonk)] {
            if let Some(t) = hit {
                let at = if i == 2 { s.was(1 - s.k, t) } else { o.foot };
                dust_ring(arr, s.cam(), at, s.t - t, 0.42, 9, 1.0 + 0.15 * i as f64, seed + i);
            }
        }
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {
        let Some(o) = self.one(s.t, 1.0) else {
            return;
        };
        if Love::stand(o, s.t).is_some() && Love::reach(o, s.t) <= 0.0 {
            // (the balls stand before it)
            let was = arr.clone();
            self.draw_post(s, o, arr);
            for b in drawn {
                let own = b.k == s.k;
                let q = if own || s.t >= o.end() {
                    Ball::up(0.0)
                } else {
                    Love::foe_ball(o, s.t, &s.pose)
                };
                round(
                    b.s,
                    b.rp * q.sx.max(0.4) + 0.5,
                    b.rp * q.sy.max(0.4) + 0.5,
                    |x, y, _| {
                        if x < was.w as i64 && y < was.h as i64 {
                            let i = (y as usize * was.w + x as usize) * 3;
                            arr.data[i..i + 3].copy_from_slice(&was.data[i..i + 3]);
                        }
                    },
                );
            }
        }
        // hearts it leaves behind on its way
        if o.heart.is_some() {
            for i in 1..24_i32 {
                let q = 0.25 * f64::from(i) + HEART;
                if (SLAP - 0.05..3.0).contains(&q) || (BONK - 0.05..5.0).contains(&q) || q >= OVER {
                    continue;
                }
                let t = o.at(q);
                let age = s.t - t;
                if !(0.0..0.75).contains(&age) || t >= o.end() {
                    continue;
                }
                let c = px(s.cam(), s.was(1 - s.k, t), R);
                let seed = (o.t0 * 60.0) as u64 + 31 * i as u64;
                let sway = 6.0 * dmath::sin(7.0 * age + 6.0 * rnd(seed, 1));
                let p = (
                    c.0 + 26.0 * (rnd(seed, 2) - 0.5) + sway,
                    c.1 - 4.0 - 46.0 * (1.0 - dmath::exp(-3.0 * age)),
                );
                let k = pop(age / 0.14) * (1.0 - ss(0.5, 0.75, age));
                small(
                    arr,
                    if i % 2 == 0 { "HEART_13" } else { "HEART_9" },
                    p,
                    k,
                    0.2 * dmath::sin(9.0 * age),
                );
            }
        }
        // where it came down, outside
        if o.out.is_some() && o.post != 0 {
            let c = px(s.cam(), [o.foot[0] - o.m[0] * 1.9, o.foot[1] - o.m[1] * 1.9], 0.0);
            let c = (c.0.clamp(16.0, W as f64 - 16.0), c.1);
            let age = s.t - o.at(OVER + 0.55);
            let u = age / 0.45;
            if (0.0..1.0).contains(&u) {
                for i in 0..6_u64 {
                    let a = -PI * (0.1 + 0.8 * (i as f64 + 0.5) / 6.0);
                    let r = (12.0 + 26.0 * (1.0 - (1.0 - u) * (1.0 - u))) * (0.7 + 0.5 * rnd(i, 7));
                    let d = dirp(a);
                    puff(
                        arr,
                        (c.0 + d.0 * r, c.1 + d.1 * r),
                        7.5 * (1.0 - u * u),
                        super::pen::DUST,
                        1.0 - u * u,
                    );
                }
            }
        }
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        self.draw_stain(s, arr);
        let Some(o) = self.one(s.t, 1.6) else {
            return;
        };
        let q = o.s(s.t);
        let seed = (o.t0 * 71.0) as u64;
        // a heart, pushed on to the point
        if s.t < o.at(HEART)
            && let Some((a, _)) = self.hands(s).and_then(|h| h.arrow)
        {
            let d = dirp(a.alpha);
            let w = 27.0 * pop(q / 0.16);
            heart(
                arr,
                (a.tip.0 - 6.0 * d.0, a.tip.1 - 6.0 * d.1),
                w,
                (1.0, 1.0),
                a.alpha - PI / 2.0,
                0.0,
            );
        }
        self.draw_print(s, o, arr);
        self.draw_eyes(s, o, arr);
        if let Some((t, at)) = o.heart {
            let c = px(s.cam(), at, R);
            let age = s.t - t;
            if (0.0..0.2).contains(&age) {
                star(arr, c, 16.0, 44.0, 8, age / 0.2, seed, ink(b'I'));
            }
            burst(arr, c, age, 9, 48.0, seed + 3);
        }
        self.draw_arm(s, o, arr);
        let (_, side) = self.stands(s, o);
        let foe = 1 - s.k;
        if let Some(t) = o.slap {
            let c = px(s.cam(), o.foot, R);
            let age = (s.t - t) / 0.2;
            if (0.0..1.0).contains(&age) {
                star(
                    arr,
                    (c.0 - 12.0 * side, c.1 - 6.0),
                    16.0,
                    52.0,
                    9,
                    age,
                    seed + 5,
                    ink(b'Y'),
                );
            }
            self.say(s, o, arr, "SMACK!", foe, t + 0.02, 1.15 * o.beat);
        }
        if let Some(t) = o.bonk {
            let c = px(s.cam(), o.foot, R);
            let age = (s.t - t) / 0.22;
            if (0.0..1.0).contains(&age) {
                star(arr, (c.0 - 18.0 * side, c.1), 18.0, 60.0, 10, age, seed + 9, ink(b'Y'));
            }
            self.say(s, o, arr, "BONK!", foe, t + 0.02, 1.1 * o.beat);
        }
        if o.heart.is_some() {
            self.draw_heart(s, o, arr);
        }
        if let Some(t) = o.plonk {
            self.say(s, o, arr, "PLONK!", foe, t + 0.02, 1.1 * o.beat);
        }
        if let Some((whom, when, _)) = o.kiss {
            self.draw_kiss(s, o, arr);
            if whom != 2 {
                let kk = if whom == 1 { s.k } else { foe };
                let c = px(s.cam(), s.was(kk, when), R);
                burst(arr, (c.0, c.1 - 16.0), s.t - when, 9, 50.0, seed + 11);
                self.say(s, o, arr, "MWAH!", kk, when, 1.2 * o.beat);
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cea_heart" => Some(0.7),
            "cea_hit" => Some(if e.i(3) == 1 { 1.7 } else { 1.4 }),
            "cea_plonk" => Some(2.0),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cea_hit" => Some(if e.i(3) == 1 { 0.9 } else { 0.4 }),
            "cea_out" => Some(0.5),
            _ => None,
        }
    }
}
