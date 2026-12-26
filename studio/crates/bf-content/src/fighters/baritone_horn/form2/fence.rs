//! POINT TAKEN (`bf_sim::brain::baritone::fence`) in the picture: what the cape hung in front of. A red fence of three planks, two
//! horn tips through the middle one, his little hammer, and that plank as a propeller.
//!
//! The wood is a body ([`super::body`]) of its own every frame: [`Run::wood`]. When the fight breaks it off, the fence claps down
//! and what turns falls.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::to_world;

use super::act::{Act, Ball, Pose, Scene};
use super::bits::{dust, hump, rounds, shots, slot, strokes, thud};
use super::body::{Body, F3, Form, Paint, Place};
use super::cloth::glove;
use super::draw::{
    BOARD, GOLD, HORN, INK, NEAR, P2, PINK, Patch, RIGHT, W2, WHITE, along, dirv, lerp, lerp_p, lerp2, polar, pop, put,
    px, rnd, shadow, spring, ss,
};
use super::temper::{cloud, points, star};
use super::wear::Costume;

/// Red wood, dark to light, its white stripe, the posts; a broken end, a splinter.
const RED: [V3; 5] = [BOARD[0], BOARD[1], BOARD[2], BOARD[3], [232.0, 86.0, 70.0]];
const WHITES: [V3; 4] = [
    [132.0, 112.0, 124.0],
    [186.0, 168.0, 170.0],
    [236.0, 226.0, 216.0],
    [255.0, 250.0, 240.0],
];
const POST: [V3; 4] = [
    [52.0, 30.0, 26.0],
    [84.0, 50.0, 36.0],
    [120.0, 78.0, 50.0],
    [160.0, 110.0, 70.0],
];
const SPLIT: V3 = [246.0, 208.0, 150.0];

/// Half as wide as the fence is; how high the middle of each plank is; half a plank's width, and its thickness.
const WIDE: f64 = 1.6;
const RAILS: [f64; 3] = [0.27, 0.73, 1.19];
const BROAD: f64 = 0.205;
const THICK: f64 = 0.055;
/// How far each horn is from the middle.
const HORNS: f64 = 0.40;
/// How fast the propeller turns (radians a second).
const FAST: f64 = 21.0;

const NO: f64 = f64::MAX;

/// One POINT TAKEN: its places, and when what happened (nothing yet: `f64::MAX`).
#[derive(Clone, Debug)]
struct Run {
    t0: f64,
    beat: f64,
    c: W2,
    way: W2,
    land: W2,
    go: f64,
    whisk: f64,
    thunk: f64,
    taps: Vec<f64>,
    crack: f64,
    rotor: f64,
    snap: f64,
    /// How high the enemy was when it snapped.
    high: f64,
    bonk: f64,
    half: f64,
    end: f64,
}

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Fence {
    runs: Vec<Run>,
}

// The layers: the wood's own first (one more than there are balls).
const FLOOR: u32 = 10;
const HOLES: u32 = 11;
const AIR: u32 = 12;

/// How long the halves of the plank stay when it is over, and how long the fence takes to clap down.
const STAY: f64 = 0.55;
const DOWN: f64 = 0.20;

impl Run {
    fn on(&self, t: f64) -> bool {
        t >= self.t0 && (self.end == NO || t < self.end + STAY)
    }

    /// Along the fence, to the right of the picture.
    fn along(&self) -> W2 {
        let e = [-self.way[1], self.way[0]];
        if e[0] * RIGHT[0] + e[1] * RIGHT[1] < 0.0 {
            [-e[0], -e[1]]
        } else {
            e
        }
    }

    /// The side of it he stands on: where the enemy wants to go.
    fn ours(&self) -> W2 {
        self.way
    }

    /// How far the fence stands (0 to 1): it comes up behind the cape, and claps down when all is over.
    fn stands(&self, t: f64) -> f64 {
        let up = pop((t - self.t0 - 0.50 * self.beat) / 0.16);
        let down = if self.blown() < self.end {
            1.0 - ss(0.40, 0.55, t - self.blown())
        } else if self.end < NO {
            1.0 - ss(0.0, DOWN, t - self.end)
        } else {
            1.0
        };
        up.max(0.0) * down
    }

    /// When the propeller blows it over.
    fn blown(&self) -> f64 {
        if self.rotor < NO {
            self.rotor + 0.30 * self.beat
        } else {
            NO
        }
    }

    /// The point of the fence `x` along it, `y` up, `z` out on his side, in the world.
    fn point(&self, t: f64, x: f64, y: f64, z: f64) -> V3 {
        self.frame(t).at([x as f32, y as f32, z as f32], 1.0).map(f64::from)
    }

    /// Its frame: `x` along it, `y` up, `z` out on his side. It shakes when something hits it.
    fn frame(&self, t: f64) -> Place {
        let e = self.along();
        let o = self.ours();
        let lean = 0.26 * spring(t - self.thunk, 3.4, 5.5)
            + self.taps.iter().map(|&h| 0.05 * spring(t - h, 6.0, 12.0)).sum::<f64>()
            - 0.22 * spring(t - self.crack, 3.2, 6.0);
        // (flat on its back, with a bounce)
        let fall = ((t - self.blown()) / 0.24).max(0.0);
        let lean = lean
            - if fall < 1.0 {
                1.5 * fall * fall
            } else {
                1.5 - 0.20 * hump((fall - 1.0) / 0.5)
            };
        let (c, s) = (dmath::cos(lean), dmath::sin(lean));
        let e = to_world(e[0], e[1], 0.0).map(|v| v as f32);
        let o = to_world(o[0], o[1], 0.0);
        let up = [(o[0] * s) as f32, c as f32, (o[2] * s) as f32];
        let out = [(o[0] * c) as f32, -s as f32, (o[2] * c) as f32];
        Place {
            o: to_world(self.c[0], self.c[1], 0.0).map(|v| v as f32),
            m: [e, up, out],
        }
    }

    /// How flat the tip on side `i` is hammered (0 to 1).
    fn flat(&self, i: usize, t: f64) -> f64 {
        // left, right, and the right one again
        let hit = |n: usize, k: f64| self.taps.get(n).filter(|&&h| t >= h).map_or(0.0, |_| k);
        if i == 0 { hit(0, 1.0) } else { hit(1, 0.5) + hit(2, 0.5) }
    }

    /// Which way the propeller points (ring frame, radians).
    fn turned(&self, t: f64) -> f64 {
        let e = self.along();
        let a0 = dmath::atan2(e[1], e[0]);
        // (it picks up speed from the crack on)
        let from = self.crack + 0.30 * self.beat;
        let a = (t - from).max(0.0);
        let up = 0.30;
        a0 - FAST * if a < up { a * a / (2.0 * up) } else { a - up / 2.0 }
    }

    /// Where the plank is while it is on the horns: its frame, and how far it is off the fence.
    fn plank(&self, t: f64, foe: W2, z: f64) -> Place {
        let u = ss(self.crack, self.crack + 0.42 * self.beat, t);
        let f = self.frame(t);
        let th = self.turned(t);
        let d = dirv(th);
        let along = to_world(d[0], d[1], 0.0);
        let side = to_world(-d[1], d[0], 0.0);
        // from upright to flat over its head
        let (c, s) = (dmath::cos(u * PI / 2.0), dmath::sin(u * PI / 2.0));
        let y = [side[0] * s, c, side[2] * s];
        let out = [-side[0] * c, s, -side[2] * c];
        let from = f.at([0.0, RAILS[1] as f32, 0.0], 1.0);
        let o = self.ours();
        let to = to_world(
            foe[0] + o[0] * 0.62 * (1.0 - u),
            foe[1] + o[1] * 0.62 * (1.0 - u),
            lerp(RAILS[1], 1.22, u) + z,
        );
        let k = ss(0.0, 0.25, (t - self.crack) / self.beat);
        Place {
            o: std::array::from_fn(|i| from[i] + (to[i] as f32 - from[i]) * k as f32),
            m: [along, y, out].map(|v| v.map(|c| c as f32)),
        }
    }

    /// The two halves of it after it snapped: where the middle of each is, how it is turned; `None` when it is gone.
    fn halves(&self, t: f64) -> [Option<Place>; 2] {
        let a = t - self.snap;
        if a < 0.0 {
            return [None, None];
        }
        let e = dirv(self.turned(self.snap));
        let q = self.land;
        let place = |at: W2, h: f64, th: f64, tip: f64| Place::on(at, h, th).sub([0.0; 3], 1.0, 0.0, tip, 0.0);
        // one flies out of the ring
        let away = if a < 1.2 {
            let at = [q[0] + e[0] * (0.8 + 7.5 * a), q[1] + e[1] * (0.8 + 7.5 * a)];
            let h = 1.22 + self.high + 5.0 * a - 9.0 * a * a;
            Some(place(at, h, self.turned(self.snap) - 9.0 * a, 7.0 * a))
        } else {
            None
        };
        // the other goes up, and comes down on its head; then it lies beside it
        let down = if self.half < NO {
            self.half - self.snap
        } else {
            1.0 * self.beat
        };
        let side = if e[0] * RIGHT[0] + e[1] * RIGHT[1] > 0.0 {
            -1.0
        } else {
            1.0
        };
        let rest = [
            q[0] + RIGHT[0] * side * 1.05 + NEAR[0] * 0.25,
            q[1] + RIGHT[1] * side * 1.05 + NEAR[1] * 0.25,
        ];
        let th0 = self.turned(self.snap) + PI;
        let other = if a < down {
            let u = a / down;
            let from = [q[0] - e[0] * 0.8, q[1] - e[1] * 0.8];
            let h = lerp(1.22 + self.high, 1.15, u) + 6.4 * u * (1.0 - u);
            Some(place(lerp2(from, q, u), h, th0 - 7.0 * u, TAU * 2.0 * u))
        } else {
            let u = ((a - down) / 0.24).min(1.0);
            let h = lerp(1.15, 0.07, u * u) + 0.7 * u * (1.0 - u) + 0.16 * hump((a - down - 0.24) / 0.16);
            let th = lerp(th0 - 7.0, 0.5, ss(0.0, 1.0, u));
            Some(place(lerp2(q, rest, u), h, th, TAU * (1.0 - u) * 0.5))
        };
        [away, other]
    }

    /// All its wood at the scene's moment.
    fn wood(&self, s: &Scene<'_>) -> Body {
        let t = s.t;
        let mut b = Body::new(1.0);
        let v = |x: f64, y: f64, z: f64| -> F3 { [x as f32, y as f32, z as f32] };
        let red = Paint::Tones(&RED);
        let striped = Paint::Striped(&RED, &WHITES, 0.0, 0.075);
        let h = self.stands(t);
        if h > 0.03 {
            let f = b.frame(self.frame(t));
            let whole = t < self.crack;
            for (i, &y) in RAILS.iter().enumerate() {
                if i == 1 && !whole {
                    continue;
                }
                let m = b.frame(self.frame(t).sub(v(0.0, y * h, 0.0), 1.0, 0.0, 0.0, 0.0));
                b.add(
                    m,
                    10 + i as u16,
                    0.0,
                    if i == 1 { striped } else { red },
                    Form::Slab([0.0; 3], v(WIDE, BROAD * h, THICK), 0.02),
                );
            }
            for (i, x) in [-WIDE - 0.02, WIDE + 0.02].into_iter().enumerate() {
                b.add(
                    f,
                    1 + i as u16,
                    0.0,
                    Paint::Tones(&POST),
                    Form::Slab(v(x, 0.76 * h, 0.0), v(0.10, 0.76 * h, 0.10), 0.03),
                );
            }
            // (what holds the planks from behind)
            for (i, x) in [-0.80, 0.80].into_iter().enumerate() {
                b.add(
                    f,
                    3 + i as u16,
                    0.0,
                    Paint::Tones(&POST),
                    Form::Slab(v(x, 0.68 * h, -0.10), v(0.07, 0.68 * h, 0.05), 0.02),
                );
            }
        }
        let bone = Paint::Tipped(&HORN, 0.72, [70.0, 50.0, 44.0]);
        if t >= self.thunk && t < self.crack.min(self.end) {
            // two tips on our side
            let f = b.frame(self.frame(t));
            let out = pop((t - self.thunk) / 0.09);
            for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
                let flat = self.flat(i, t);
                let (x, y) = (side * HORNS, RAILS[1]);
                let long = lerp(0.56, 0.17, flat) * out;
                let g = 20 + 2 * i as u16;
                if flat < 1.0 {
                    let bend = 0.22 * flat;
                    b.add(
                        f,
                        g,
                        0.03,
                        bone,
                        Form::Rod(v(x, y, 0.0), v(x + side * (0.05 + bend), y + 0.06, long), 0.105, 0.035),
                    );
                } else {
                    // as flat as a rivet
                    b.add(
                        f,
                        g,
                        0.02,
                        Paint::Tones(&HORN),
                        Form::Rod(v(x, y, 0.0), v(x, y, 0.10), 0.09, 0.09),
                    );
                    b.add(
                        f,
                        g,
                        0.02,
                        Paint::Tones(&HORN),
                        Form::Blob(v(x, y, 0.12), v(0.18, 0.16, 0.05)),
                    );
                }
            }
        }
        if t >= self.crack && t < self.snap {
            let f = b.frame(self.plank(t, s.foe, s.foe_z));
            b.add(f, 30, 0.0, striped, Form::Slab([0.0; 3], v(WIDE, BROAD, THICK), 0.02));
            for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
                b.add(
                    f,
                    31 + i as u16,
                    0.0,
                    Paint::Tones(&HORN),
                    Form::Rod(v(side * HORNS, 0.0, -0.18), v(side * HORNS, 0.0, 0.13), 0.10, 0.10),
                );
                b.add(
                    f,
                    31 + i as u16,
                    0.02,
                    Paint::Tones(&HORN),
                    Form::Blob(v(side * HORNS, 0.0, 0.13), v(0.135, 0.135, 0.05)),
                );
            }
        }
        for (i, p) in self.halves(t).into_iter().enumerate() {
            let Some(p) = p else { continue };
            let gone = if self.end < NO {
                1.0 - ss(STAY - 0.16, STAY, t - self.end)
            } else {
                1.0
            };
            if gone < 0.05 {
                continue;
            }
            // (its white stripe on whichever side is up)
            let f = b.frame(p);
            let g = 40 + 4 * i as u16;
            b.add(
                f,
                g,
                0.0,
                striped,
                Form::Slab([0.0; 3], v(0.74 * gone, BROAD * gone, THICK), 0.02),
            );
            // the broken end
            for (j, (y, l)) in [(-0.13, 0.12), (0.0, 0.22), (0.13, 0.08)].into_iter().enumerate() {
                b.add(
                    f,
                    g + 1 + j as u16 % 2,
                    0.0,
                    Paint::Tones(&SPLITS),
                    Form::Rod(
                        v(-0.70 * gone, y * gone, 0.0),
                        v((-0.74 - l) * gone, y * gone, 0.0),
                        0.05,
                        0.015,
                    ),
                );
            }
        }
        b
    }

    /// The hammer at `t`: how far it is lifted (0 on the tip), and which tip it is over.
    fn hammer(&self, t: f64) -> Option<(f64, f64)> {
        if self.thunk == NO {
            return None;
        }
        let from = self.thunk + 0.42 * self.beat;
        let to = self
            .crack
            .min(self.end)
            .min(self.taps.last().map_or(NO, |l| l + 0.8 * self.beat))
            - 0.05;
        if t < from || t >= to {
            return None;
        }
        const SIDES: [f64; 3] = [-1.0, 1.0, 1.0];
        // when the taps are due, if the fight has not said so yet
        let due = |i: usize| {
            self.taps
                .get(i)
                .copied()
                .unwrap_or(self.thunk + [1.0, 1.5, 1.75][i] * self.beat)
        };
        let next = (0..3).find(|&i| t < due(i));
        let up = match next {
            Some(i) => ss(0.0, 0.075, due(i) - t),
            None => 1.0,
        };
        let since = (0..3).rev().map(|i| t - due(i)).find(|a| *a >= 0.0).unwrap_or(9.0);
        let lift = up.min(ss(0.02, 0.12, since));
        let side = match next {
            None => SIDES[2],
            Some(0) => SIDES[0],
            Some(i) => lerp(SIDES[i - 1], SIDES[i], ss(0.05, 0.14, since)),
        };
        // it comes, and goes
        let here = pop((t - from) / 0.12) * (1.0 - ss(to - 0.08, to, t));
        Some((lift + 1.6 * (1.0 - here), side))
    }
}

const SPLITS: [V3; 3] = [[176.0, 128.0, 84.0], [222.0, 178.0, 122.0], SPLIT];

/// His little hammer, its head on `p` when it is down; `up` how far it is lifted, `s` the side its handle is on.
fn hammer(arr: &mut Img<f32>, p: P2, up: f64, s: f64) {
    // it turns about his hand
    let hand = (p.0 + s * 19.0, p.1 - 5.0 - 5.0 * up);
    let th = if s > 0.0 { PI - 0.12 } else { 0.12 } + s * 0.95 * up;
    let d = (dmath::cos(th), dmath::sin(th));
    let n = (-d.1, d.0);
    let at = |x: f64, y: f64| (hand.0 + d.0 * x + n.0 * y, hand.1 + d.1 * x + n.1 * y);
    let mut b = Patch::new(hand, 34.0, 34.0);
    b.line(at(-4.0, 0.0), at(17.0, 0.0), 3.2, [150.0, 96.0, 58.0]);
    b.line_on(at(-4.0, -0.8), at(16.0, -0.8), 1.0, [196.0, 140.0, 90.0]);
    b.fill(
        &[at(14.0, -6.0), at(22.0, -6.0), at(22.0, 7.0), at(14.0, 7.0)],
        [128.0, 132.0, 152.0],
    );
    b.fill_on(
        &[at(14.0, -6.0), at(17.0, -6.0), at(17.0, 7.0), at(14.0, 7.0)],
        [206.0, 210.0, 226.0],
    );
    b.inked(arr, None, 1.0);
    glove(arr, hand);
}

impl Fence {
    fn now(&self, t: f64) -> Option<&Run> {
        self.runs.iter().rev().find(|r| t >= r.t0).filter(|r| r.on(t))
    }

    /// The raspberry from his bell, dust and sparks and splinters, the lines of the propeller.
    fn air(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (t, beat) = (s.t, r.beat);
        // pffft
        let u = (t - r.t0) / (0.30 * beat);
        let (from, to) = (s.me_px(), s.foe_px());
        let from = (from.0, from.1 - 0.7 * s.ball_r(s.me));
        for (i, late) in [0.0, 0.18, 0.34].into_iter().enumerate() {
            let v = u - late;
            if (0.0..1.0).contains(&v) {
                let p = lerp_p(from, to, v);
                let wave = 5.0 * dmath::sin(v * TAU * 1.5);
                cloud(
                    arr,
                    (p.0, p.1 + wave),
                    [8.0, 5.0, 3.4][i] * ss(0.0, 0.3, v + 0.15),
                    3 + i as u64,
                    [PINK[2], PINK[1]],
                );
            }
        }
        // THUNK
        let mid = |y: f64| s.cam().wp(&[r.point(t.min(r.crack), 0.0, y, 0.1)])[0];
        if t >= r.thunk {
            let a = t - r.thunk;
            strokes(arr, mid(0.8), a, 0.20, 26.0, 10, (0.0, PI), WHITE);
            Self::chips(arr, mid(0.8), a, 8, 5);
        }
        for (i, &h) in r.taps.iter().enumerate() {
            let a = t - h;
            if (0.0..0.14).contains(&a) {
                let p = Self::tip(r, s, if i == 0 { -1.0 } else { 1.0 }, 0.22);
                star(arr, p, 9.0 * (1.0 - a / 0.14), 0.3, GOLD[4]);
                strokes(arr, p, a, 0.14, 8.0, 5, (0.0, PI), WHITE);
            }
        }
        if let Some((up, side)) = r.hammer(t) {
            let p = Self::tip(r, s, side, 0.16);
            let from = if s.me_px().0 >= mid(0.8).0 { 1.0 } else { -1.0 };
            hammer(arr, p, up, from);
        }
        if t >= r.crack {
            let a = t - r.crack;
            strokes(arr, mid(0.9), a, 0.22, 30.0, 11, (0.0, PI), WHITE);
            Self::chips(arr, mid(0.9), a, 14, 9);
        }
        // the propeller: hard arcs behind its two ends
        if t >= r.crack + 0.45 * beat && t < r.snap.min(r.end) {
            let c = r.plank(t, s.foe, s.foe_z).o.map(f64::from);
            let th = r.turned(t);
            let on = ss(r.crack + 0.45 * beat, r.rotor.min(r.crack + 0.6 * beat) + 0.1, t);
            for (far, from, long) in [(1.74, 0.20, 0.95), (1.40, 0.30, 0.62)] {
                for half in [0.0, PI] {
                    let at = |k: f64| {
                        // (it turns to the right as seen from above: they trail)
                        let a = th + half + from + long * on * k;
                        let d = dirv(a);
                        let w = to_world(d[0] * far, d[1] * far, 0.0);
                        s.cam().wp(&[[c[0] + w[0], c[1], c[2] + w[2]]])[0]
                    };
                    for i in 0..8 {
                        let (a, b) = (at(f64::from(i) / 8.0), at(f64::from(i + 1) / 8.0));
                        along(a, b, 3.2 - 0.28 * f64::from(i), |x, y, _, _| put(arr, x, y, WHITE, 1.0));
                    }
                }
            }
        }
        if t >= r.snap {
            let a = t - r.snap;
            let c = px(s.cam(), r.land, 1.22 + r.high);
            strokes(arr, c, a, 0.20, 24.0, 9, (0.0, PI), WHITE);
            Self::chips(arr, c, a, 12, 21);
        }
        // BONK
        if r.bonk < NO {
            let a = t - r.bonk;
            // little stars round its head
            let c = px(s.cam(), r.land, 1.15);
            if (0.10..1.1 * beat + 0.3).contains(&a) {
                for i in 0..3 {
                    let th = a * 7.0 + TAU * f64::from(i) / 3.0;
                    let p = (c.0 + 24.0 * dmath::cos(th), c.1 + 8.0 * dmath::sin(th));
                    star(arr, p, 5.0, th, GOLD[3 + i as usize % 2]);
                }
            }
        }
        if r.half < NO {
            let a = t - r.half;
            let c = px(s.cam(), r.land, 1.1);
            strokes(arr, c, a, 0.16, 14.0, 7, (-PI / 2.0, 1.8), WHITE);
        }
        if r.end < NO {
            // the fence claps down
            for i in 0..if r.blown() < r.end { 0 } else { 4 } {
                let e = r.along();
                let x = (f64::from(i) / 3.0 * 2.0 - 1.0) * WIDE;
                dust(
                    s,
                    arr,
                    [r.c[0] + e[0] * x, r.c[1] + e[1] * x],
                    t - r.end - 0.10,
                    0.6,
                    3,
                    None,
                    351 + i as u64,
                );
            }
        }
    }

    /// The dust it leaves behind, and what the propeller blows off the floor: under everybody's feet.
    fn behind(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (t, beat) = (s.t, r.beat);
        // two scrapes, then the way it goes
        for (i, at) in [0.42, 0.70].into_iter().enumerate() {
            dust(
                s,
                arr,
                s.was(1 - s.k, r.t0 + at * beat),
                t - r.t0 - at * beat,
                0.6,
                3,
                Some((dmath::atan2(-r.way[1], -r.way[0]), 0.6)),
                301 + i as u64,
            );
        }
        if r.go < NO {
            for i in 0..5u64 {
                let at = r.go + (0.05 + 0.17 * i as f64) * beat;
                if t >= at && at < r.thunk {
                    let q = s.was(1 - s.k, at);
                    dust(
                        s,
                        arr,
                        q,
                        t - at,
                        0.7,
                        3,
                        Some((dmath::atan2(-r.way[1], -r.way[0]), 0.7)),
                        311 + i,
                    );
                }
            }
        }
        if r.bonk < NO {
            thud(s, arr, r.land, t - r.bonk, 1.3);
            dust(s, arr, r.land, t - r.bonk, 1.25, 11, None, 341);
        }
        if r.blown() < NO {
            // where the fence falls
            let e = r.along();
            for i in 0..4 {
                let x = (f64::from(i) / 3.0 * 2.0 - 1.0) * WIDE;
                let q = [r.c[0] + e[0] * x - r.way[0] * 1.2, r.c[1] + e[1] * x - r.way[1] * 1.2];
                dust(s, arr, q, t - r.blown() - 0.22, 0.7, 4, None, 361 + i as u64);
            }
        }
        if r.rotor < NO {
            for i in 0..3u64 {
                let at = r.rotor + 0.28 * beat * i as f64;
                dust(s, arr, s.was(1 - s.k, r.rotor), t - at, 0.95, 8, None, 331 + i);
            }
        }
    }

    /// Where the tip on side `side` (-1 to 1: also between them) is on the picture, `out` units before the plank.
    fn tip(r: &Run, s: &Scene<'_>, side: f64, out: f64) -> P2 {
        s.cam().wp(&[r.point(s.t, side * HORNS, RAILS[1], out)])[0]
    }

    /// Splinters that fly from `c`.
    fn chips(arr: &mut Img<f32>, c: P2, age: f64, n: u64, seed: u64) {
        if !(0.0..0.7).contains(&age) {
            return;
        }
        for i in 0..n {
            let th = -PI * (0.05 + 0.9 * rnd(seed, i));
            let v = 80.0 + 130.0 * rnd(seed + 1, i);
            let p = (
                c.0 + v * dmath::cos(th) * age,
                c.1 + v * dmath::sin(th) * age + 330.0 * age * age,
            );
            let turn = age * (9.0 + 14.0 * rnd(seed + 2, i)) + i as f64;
            let l = (2.5 + 3.5 * rnd(seed + 3, i)) * (1.0 - ss(0.45, 0.7, age));
            let col = if i % 3 == 0 { RED[3] } else { SPLIT };
            let (a, b) = (polar(p, turn, l), polar(p, turn + PI, l));
            along(a, b, 3.2, |x, y, _, _| put(arr, x, y, INK, 1.0));
            along(a, b, 1.6, |x, y, _, _| put(arr, x, y, col, 1.0));
        }
    }

    /// How deep the wood lies: the fence's middle, or the plank's.
    fn depth(r: &Run, s: &Scene<'_>) -> f64 {
        let w = if s.t < r.crack {
            to_world(r.c[0], r.c[1], 0.7)
        } else {
            to_world(s.foe[0], s.foe[1], 1.2 + s.foe_z)
        };
        s.cam().depth(&[w])[0]
    }
}

impl Act for Fence {
    fn read(&mut self, e: &Event) {
        let two = |i: usize| -> W2 { [e.f(i), e.f(i + 1)] };
        if e.kind == "bhp_start" {
            let way = two(10);
            let l = dmath::hypot(way[0], way[1]);
            self.runs.push(Run {
                t0: e.f(3).min(e.t),
                beat: 0.5,
                c: two(8),
                way: if l > 1e-6 { [way[0] / l, way[1] / l] } else { NEAR },
                land: two(14),
                go: NO,
                whisk: NO,
                thunk: NO,
                taps: Vec::new(),
                crack: NO,
                rotor: NO,
                snap: NO,
                high: 2.0,
                bonk: NO,
                half: NO,
                end: NO,
            });
            return;
        }
        let Some(r) = self.runs.last_mut().filter(|r| r.end == NO) else {
            return;
        };
        let t = e.t;
        match e.kind.as_str() {
            "bhp_go" => r.go = t,
            "bhp_whisk" => r.whisk = t,
            "bhp_thunk" => r.thunk = t,
            "bhp_tap" => r.taps.push(t),
            "bhp_crack" => r.crack = t,
            "bhp_rotor" => r.rotor = t,
            "bhp_snap" => {
                r.snap = t;
                r.land = two(3);
                r.high = e.f(5);
            }
            "bhp_bonk" => {
                r.bonk = t;
                r.land = two(3);
            }
            "bhp_half" => r.half = t,
            "bhp_end" | "bhp_off" => r.end = t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        for r in &mut self.runs {
            r.beat = p.show.grid.beat;
            if r.end > p.t_ko && r.t0 <= p.t_ko {
                r.end = p.t_ko;
            }
            if r.crack < NO && r.snap == NO {
                // broken off on the way up: it falls apart where it is
                r.snap = r.end;
                r.land = super::cape::place(p, 1 - k, r.end);
                r.high = if r.rotor < NO {
                    2.0 * ss(0.0, r.beat, r.end - r.rotor)
                } else {
                    0.0
                };
            }
        }
    }

    fn lasts(&self) -> f64 {
        2.0
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let r = self.now(t).filter(|r| t < r.end && pose.mode == 6)?;
        let beat = r.beat;
        if own {
            let mut b = Ball::up(pose.me_z);
            let k = r.taps.iter().map(|&h| 0.06 * spring(t - h, 5.0, 11.0)).sum::<f64>()
                + 0.10 * spring(t - r.thunk, 3.0, 6.0);
            b.lift = b.lift.max(0.22 * hump((t - r.thunk) / 0.22));
            return Some(b.squash(1.0 + k, 1.0 - k));
        }
        let mut b = Ball::up(pose.foe_z);
        if t < r.go {
            // it crouches and scrapes
            let u = (t - r.t0) / beat;
            let k = 0.14 * ss(0.35, 0.9, u);
            let scrape = hump((u - 0.40) / 0.16) + hump((u - 0.68) / 0.16);
            b.lift = b.lift.max(0.08 * scrape);
            return Some(b.squash(1.0 + k, 1.0 - k));
        }
        if t < r.thunk {
            let u = (t - r.go) / beat;
            let h = dmath::sin(u * PI * 3.0).abs();
            b.lift = b.lift.max(0.22 * h * (1.0 - 0.6 * u));
            let long = 0.13 * ss(0.0, 0.3, u);
            b.near = 0.0;
            return Some(b.squash(1.0 - long, 1.0 + long));
        }
        if t < r.crack {
            // stuck: it pulls, and twitches at every tap
            let k = 0.20 * spring(t - r.thunk, 3.2, 6.0)
                + r.taps.iter().map(|&h| 0.07 * spring(t - h, 6.0, 9.0)).sum::<f64>();
            let tug = 0.05 * dmath::sin((t - r.thunk) / beat * TAU * 2.0) * ss(0.4, 0.8, (t - r.thunk) / beat);
            b.shift = [-r.way[0] * tug, -r.way[1] * tug];
            b.near = 0.0;
            return Some(b.squash(1.0 + k, 1.0 - k));
        }
        if t < r.snap {
            let k = -0.14 * spring(t - r.crack, 3.0, 5.0) - 0.05 * ss(r.rotor, r.rotor + 0.2, t);
            return Some(b.squash(1.0 + k, 1.0 - k));
        }
        if t < r.bonk {
            // for a moment it does not know
            let falls = ss(0.0, 0.6, (pose.foe_z / r.high.max(0.1) - 1.0).abs());
            let k = 0.16 * falls;
            return Some(b.squash(1.0 - k, 1.0 + k));
        }
        let k = 0.42 * spring(t - r.bonk, 2.6, 5.0) + 0.16 * spring(t - r.half, 3.4, 7.0);
        Some(b.squash(1.0 + k, (1.0 - k).max(0.4)))
    }

    fn costume(&self, s: &Scene<'_>, base: &Costume) -> Option<Costume> {
        let t = s.t;
        let r = self.now(t).filter(|r| t < r.end && s.pose.mode == 6)?;
        let mut c = *base;
        let to = points(r.way);
        let toward = to.clamp(-2.15, 2.15);
        if t < r.go {
            let u = (t - r.t0) / r.beat;
            c.ears = lerp(0.95, 0.25, ss(0.45, 0.9, u));
            c.slide = toward * ss(0.15, 0.6, u);
            c.dip = 0.30 * ss(0.4, 0.9, u);
        } else if t < r.thunk {
            let u = (t - r.go) / r.beat;
            c.slide = toward;
            c.dip = lerp(0.30, 0.9, ss(0.3, 1.0, u));
            c.ears = 0.05;
            c.swing = 13.0 * dmath::sin(u * PI * 3.0);
        } else if t < r.crack {
            // (its horns are in the boards: what is left of them on its head is two stumps)
            c.horns = 5.0;
            c.bent = 0.0;
            c.slide = 0.0;
            let hit = r.taps.iter().map(|&h| spring(t - h, 5.0, 8.0)).sum::<f64>();
            c.ears = 0.95 - 0.35 * hit.abs();
            c.flap = 0.35 * spring(t - r.thunk, 5.0, 4.0) + 0.3 * hit;
            c.swing = 12.0 * spring(t - r.thunk, 2.6, 3.0);
        } else if t < r.snap {
            c.horns = 5.0;
            c.bent = 0.0;
            c.slide = 0.0;
            // what is that
            let up = ss(r.rotor - 0.1, r.rotor + 0.1, t);
            c.ears = lerp(0.9, 0.35, up);
            c.flap = 0.5 * up * dmath::sin(t * 47.0);
            c.swing = 8.0 * dmath::sin(t * 9.0) * up;
        } else if t < r.bonk {
            // it looks down
            let a = (t - r.snap) / r.beat;
            c.dip = 0.85 * ss(0.03, 0.14, a);
            c.ears = lerp(0.5, 1.0, ss(0.20, 0.30, a));
        } else {
            let a = t - r.bonk;
            c.ears = 0.15 + 0.4 * ss(0.4, 0.9, a);
            c.flap = 0.5 * spring(a, 4.0, 4.0);
            c.swing = 15.0 * spring(a, 2.4, 3.0);
            c.slide = 0.10 * dmath::sin(a * 9.0) * (1.0 - ss(0.5, 1.0, a));
        }
        Some(c)
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(r) = self.now(s.t) else {
            return Vec::new();
        };
        let mut out = vec![(f64::MIN, AIR), (f64::MAX, FLOOR)];
        if let Some(x) = shots(s) {
            x.wood.get_or_init(|| r.wood(s).shoot(s.cam()));
        }
        // (a hair behind the cape, which hangs over it: `ole.rs` has that 0.03 before and behind a ball)
        let balls = rounds(s);
        let zs: Vec<f64> = (0..=balls.len())
            .map(|i| match (i.checked_sub(1).map(|j| balls[j].painted), balls.get(i)) {
                (Some(far), Some(near)) if far - near.painted < 0.08 => (far + near.painted) / 2.0 + 0.001,
                (Some(far), _) => far - 0.025,
                (None, Some(near)) => near.painted + 0.035,
                (None, None) => Self::depth(r, s),
            })
            .collect();
        if s.t >= r.thunk && s.t < r.crack.min(r.end) {
            out.push((zs[zs.len() - 1] - 0.002, HOLES));
        }
        let shot = shots(s).and_then(|x| x.wood.get()).and_then(Option::as_ref);
        let there = |i: usize| shot.is_some_and(|q| q.has(|z| slot(&balls, z) == i));
        let zs = zs.into_iter().enumerate().filter(|&(i, _)| there(i));
        out.extend(zs.map(|(i, z)| (z, i as u32)));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(r) = self.now(s.t) else { return };
        match layer {
            AIR => Self::air(r, s, arr),
            FLOOR => {
                Self::behind(r, s, arr);
                // where it will come down: the higher it is, the smaller
                if s.t >= r.rotor && s.t < r.bonk && s.t < r.end && s.foe_z > 0.05 {
                    let c = px(s.cam(), s.foe, 0.0);
                    let k = lerp(1.0, 0.40, ss(0.0, 2.0, s.foe_z));
                    shadow(arr, c, 25.0 * k, 17.0 * k, 0.42);
                }
            }
            HOLES => {
                // splinters round the two holes
                if s.t >= r.thunk && s.t < r.crack.min(r.end) {
                    let k = pop((s.t - r.thunk) / 0.1);
                    for side in [-1.0, 1.0] {
                        let c = Self::tip(r, s, side, 0.06);
                        for i in 0..7 {
                            let th = f64::from(i) * TAU / 7.0 + 0.4;
                            // (the horn itself is before the middle ones)
                            if (0.9..2.3).contains(&(th % TAU)) {
                                continue;
                            }
                            let (a, b) = (
                                (c.0 + 4.0 * dmath::cos(th), c.1 + 3.2 * dmath::sin(th)),
                                (c.0 + 9.5 * k * dmath::cos(th), c.1 + 7.5 * k * dmath::sin(th)),
                            );
                            along(a, b, 2.0, |x, y, _, _| put(arr, x, y, SPLIT, 1.0));
                        }
                    }
                }
            }
            i => {
                let Some(shot) = shots(s).and_then(|x| x.wood.get()).and_then(Option::as_ref) else {
                    return;
                };
                let dark = s.p.dark_floor();
                let edge = (dark > 0.0).then_some((RED[3], 0.9 * dark));
                let balls = rounds(s);
                shot.draw(arr, edge, |_, _, z| slot(&balls, z) == i as usize);
            }
        }
    }

    fn shadows(&self, s: &Scene<'_>) -> Vec<[V3; 4]> {
        self.now(s.t).map_or_else(Vec::new, |r| r.wood(s).casts())
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bhp_thunk" => Some(1.4),
            "bhp_tap" => Some(0.12),
            "bhp_crack" => Some(1.0),
            "bhp_snap" => Some(0.5),
            "bhp_bonk" => Some(2.0),
            "bhp_half" => Some(0.3),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "bhp_bonk").then_some(0.8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The move as the design has it, half a second to the beat.
    fn whole() -> Run {
        let b = |x: f64| 1.0 + 0.5 * x;
        Run {
            t0: 1.0,
            beat: 0.5,
            c: [0.3, 0.3],
            way: NEAR,
            land: [1.5, -0.8],
            go: b(1.0),
            whisk: b(1.75),
            thunk: b(2.0),
            taps: vec![b(3.0), b(3.5), b(3.75)],
            crack: b(4.0),
            rotor: b(4.5),
            snap: b(5.5),
            high: 2.0,
            bonk: b(6.0),
            half: b(6.5),
            end: b(7.0),
        }
    }

    #[test]
    fn the_fence_comes_and_goes() {
        let r = whole();
        assert!(r.stands(1.1) < 0.01 && r.stands(r.go) > 0.9 && r.stands(r.crack) > 0.9);
        assert!(r.stands(r.blown() + 0.6) < 0.01);
        // broken off, it claps down at once
        let off = Run {
            crack: NO,
            rotor: NO,
            snap: NO,
            bonk: NO,
            half: NO,
            end: 2.4,
            ..whole()
        };
        assert!(off.stands(2.39) > 0.9 && off.stands(2.4 + DOWN + 0.01) < 0.01);
        assert!(off.on(2.5) && !off.on(2.4 + STAY + 0.01));
    }

    #[test]
    fn it_runs_along_the_picture_whichever_way_the_enemy_comes() {
        for a in 0..12 {
            let r = Run {
                way: dirv(TAU * f64::from(a) / 12.0 + 0.1),
                ..whole()
            };
            let e = r.along();
            assert!(e[0] * RIGHT[0] + e[1] * RIGHT[1] > 0.0);
            assert!((e[0] * r.way[0] + e[1] * r.way[1]).abs() < 1e-9);
            // and its frame is a right-handed one, still
            let m = r.frame(1.0).m;
            for i in 0..3 {
                for j in 0..3 {
                    let d: f32 = (0..3).map(|c| m[i][c] * m[j][c]).sum();
                    assert!((d - f32::from(u8::from(i == j))).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn the_hammer_flattens_left_right_and_right_again() {
        let r = whole();
        assert_eq!([r.flat(0, 2.4), r.flat(1, 2.4)], [0.0, 0.0]);
        assert_eq!([r.flat(0, 2.6), r.flat(1, 2.6)], [1.0, 0.0]);
        assert_eq!([r.flat(0, 2.8), r.flat(1, 2.8)], [1.0, 0.5]);
        assert_eq!([r.flat(0, 2.9), r.flat(1, 2.9)], [1.0, 1.0]);
    }

    #[test]
    fn one_half_flies_out_and_the_other_lands_on_its_head() {
        let r = whole();
        assert!(r.halves(r.snap - 0.01).iter().all(Option::is_none));
        let at = |t: f64| r.halves(t).map(|p| p.map(|p| p.o.map(f64::from)));
        let head = to_world(r.land[0], r.land[1], 1.15);
        let [away, other] = at(r.half - 1e-6);
        let (away, other) = (away.unwrap(), other.unwrap());
        for i in 0..3 {
            assert!((other[i] - head[i]).abs() < 0.02, "{other:?} {head:?}");
        }
        assert!(dmath::hypot(away[0] - head[0], away[2] - head[2]) > 3.0);
        let [away, other] = at(r.snap + 1.3);
        assert!(away.is_none() && other.unwrap()[1] < 0.15);
    }
}
