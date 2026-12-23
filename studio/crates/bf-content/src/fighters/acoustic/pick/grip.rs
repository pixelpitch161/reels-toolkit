//! PRESS F on the picture: the ring's floor is the neck of a guitar and a giant left hand takes the F on it: ring, middle and little finger, then
//! the index finger flat across all six strings with the enemy under it. BZZT. It presses harder, and the F is clean.
//!
//! In the hand's own frame `across` runs from the nut up the neck and `along` from the knuckles to the fingertips ([`Hand`], as the fight has
//! it).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene};
use super::kit::{
    CREAM, GREEN, Mask, OUT, P2, Stamp, W2, WHITE, YELLOW, deep, dim, dist, fill, hp_ring, lerp, line, mix, pop, ppu,
    puff, px, rnd, round, spring, ss, star, word,
};

/// Beats, as the fight has them.
const LANDS: [f64; 3] = [1.0, 0.5, 1.5];
const LANE: f64 = 2.0;
const LOCK: f64 = 2.75;
const FALL: f64 = 3.0;
const UP: f64 = 6.25;
const MISS_UP: f64 = 5.0;
/// The middle, ring and little finger: how far up the neck from the index finger, where the tip is along the hand, how wide (pixels); and how
/// far out of its place it lands, to slide home in so many beats.
const OTHERS: [(f64, f64, f64); 3] = [(1.2, -0.35, 31.0), (1.95, 1.5, 30.0), (2.72, 0.4, 26.0)];
const OUTSIDE: [f64; 3] = [0.9, 1.05, 1.2];
const HOME: f64 = 0.9;
/// The index finger: where its tip is along the hand, how wide, and half the lane it is announced with.
const TIP: f64 = 2.75;
const WIDE: f64 = 42.0;
const HALF_SAID: f64 = 0.55;
/// The knuckles' places: up the neck from the index finger's, along the hand, high; how big.
const KNUCKLES: [(f64, f64, f64); 4] = [
    (0.0, -4.75, 27.0),
    (1.25, -4.95, 25.0),
    (2.1, -4.95, 24.0),
    (2.85, -4.7, 21.0),
];
const KNUCKLE_Z: f64 = 0.9;
/// Skin, from the light to the shade; a nail: its white, its pink, its shade.
const SKIN: [V3; 4] = [
    [250.0, 204.0, 154.0],
    [238.0, 178.0, 122.0],
    [190.0, 122.0, 74.0],
    [140.0, 82.0, 48.0],
];
const NAIL: [V3; 3] = [[255.0, 240.0, 224.0], [255.0, 214.0, 190.0], [226.0, 168.0, 140.0]];
/// The neck: rosewood and its grain, a fret's shadow, silver and shine, bronze and steel strings, bone.
const WOOD: [V3; 2] = [[96.0, 48.0, 32.0], [82.0, 39.0, 27.0]];
const SILVER: [V3; 3] = [[30.0, 16.0, 14.0], [150.0, 158.0, 172.0], [244.0, 248.0, 252.0]];
const BRONZE: V3 = [212.0, 176.0, 112.0];
const STEEL: V3 = [226.0, 224.0, 216.0];
const BONE: V3 = [240.0, 232.0, 210.0];
/// Up the neck from the index finger: the nut, and the first frets.
const NUT: f64 = -0.6;
const FRETS: [f64; 4] = [0.6, 1.58, 3.15, 4.5];
/// Along the hand: the low E, and from one string to the next.
const LOW: f64 = 2.0;
const GAP: f64 = 0.8;
/// How bright the ring's light is where it is full (luminance).
const FULL: f64 = 1.12;
/// The ring's edge, inside the ropes.
const EDGE: f64 = 3.02;

/// Over which back rope the hand comes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hand {
    Right,
    Left,
}

impl Hand {
    fn local(self, p: W2) -> W2 {
        match self {
            Hand::Right => p,
            Hand::Left => [-p[1], p[0]],
        }
    }

    fn ring(self, across: f64, along: f64) -> W2 {
        match self {
            Hand::Right => [across, along],
            Hand::Left => [along, -across],
        }
    }
}

/// One F.
#[derive(Clone, Debug)]
struct Grip {
    t0: f64,
    hand: Hand,
    root: f64,
    /// The lane: when it was announced and where, and where it locked.
    lane: Option<(f64, f64)>,
    locked: Option<f64>,
    fall: Option<(f64, f64, bool)>,
    buzz: Option<f64>,
    press: Option<f64>,
    /// He strums and it rings: when, somebody under it, from where to where, when that one stops.
    clean: Option<(f64, bool, W2, W2, f64)>,
    fingers: Vec<(f64, usize, bool)>,
    end: f64,
}

/// What the picture knows of PRESS F.
#[derive(Clone, Debug, Default)]
pub(super) struct Press {
    all: Vec<Grip>,
    beat: f64,
}

fn ease_in(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * u
}

impl Grip {
    fn b(&self, t: f64, beat: f64) -> f64 {
        (t - self.t0) / beat
    }

    /// When the hand goes up again (beats).
    fn up(&self) -> f64 {
        if self.fall.is_some_and(|f| !f.2) { MISS_UP } else { UP }
    }

    fn under(&self, t: f64) -> bool {
        self.fall.is_some_and(|f| f.2 && t >= f.0) && self.clean.is_none_or(|c| t < c.0)
    }

    /// The index finger's lane at `t`.
    fn lane_at(&self, t: f64, beat: f64) -> f64 {
        let Some((t1, c1)) = self.lane.filter(|l| t >= l.0) else {
            return self.root;
        };
        let u = ss(t1, t1 + (LOCK - LANE) * beat, t);
        lerp(
            lerp(self.root, c1, ss(t1, t1 + 0.2 * beat, t)),
            self.locked.unwrap_or(c1),
            u,
        )
    }

    /// How far the hand is drawn back over the ropes (ring units).
    fn away(&self, t: f64, beat: f64) -> f64 {
        let b = self.b(t, beat);
        let up = self.up();
        5.5 * (1.0 - ss(-0.1, 0.45, b)).max(ss(up, up + 0.72, b))
    }

    /// How much of the floor is the neck of a guitar: laid from `.0` of the way across to `.1`.
    fn laid(&self, t: f64, beat: f64) -> (f64, f64) {
        let b = self.b(t, beat);
        let up = self.up();
        (ss(up + 0.05, up + 0.7, b), ss(0.0, 0.5, b))
    }
}

/// A finger on the picture.
struct Finger {
    /// From its knuckle to its tip; how wide.
    a: P2,
    b: P2,
    w: f64,
    /// How high its tip is.
    z: f64,
    plaster: bool,
    /// How hard it is pressed: the nail goes white.
    white: f64,
}

impl Finger {
    fn draw(&self) -> (Stamp, Mask) {
        let (a, b) = (self.a, self.b);
        let len = dist(a, b).max(1.0);
        let (ux, uy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
        let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let q = self.w / 42.0;
        let room = 27.0 * q + 5.0;
        let mut st = Stamp::new(mid, (b.0 - a.0).abs() / 2.0 + room, (b.1 - a.1).abs() / 2.0 + room);
        // from the tip backwards: the pad, a joint, the middle, a joint, the rest
        const K: [(f64, f64); 12] = [
            (0.0, 18.0),
            (20.0, 20.0),
            (40.0, 20.0),
            (62.0, 22.5),
            (74.0, 23.0),
            (86.0, 22.0),
            (110.0, 21.0),
            (140.0, 23.5),
            (152.0, 25.0),
            (166.0, 24.0),
            (190.0, 23.0),
            (400.0, 26.0),
        ];
        let half = |d: f64| {
            let x = (d / q).clamp(0.0, 400.0);
            let i = K.partition_point(|k| k.0 <= x).clamp(1, K.len() - 1);
            let (p, n) = (K[i - 1], K[i]);
            q * (p.1 + (n.1 - p.1) * (x - p.0) / (n.0 - p.0))
        };
        // (d: from the tip; v: across, plus to the side the light is on)
        let sign = if uy * 0.6 - ux * 0.8 >= 0.0 { 1.0 } else { -1.0 };
        let dv = move |x: f64, y: f64| {
            let (dx, dy) = (x - a.0, y - a.1);
            (len - (dx * ux + dy * uy), sign * (-dx * uy + dy * ux))
        };
        let within = |d: f64, v: f64| {
            d < len && d > 18.0 * q && v.abs() < half(d) || {
                let (e, f) = ((d - 19.0 * q) / (19.0 * q), v / (18.8 * q));
                e * e + f * f < 1.0
            }
        };
        let m = st.mask(|x, y| {
            let (d, v) = dv(x, y);
            within(d, v)
        });
        st.paint(&m.grow(2), OUT);
        let white = self.white;
        let plaster = self.plaster;
        st.shade(&m, |x, y| {
            let (d, v) = dv(x, y);
            let w = half(d);
            // the nail
            let nd = 21.0 * q;
            let nail = |grow: f64| {
                let (e, f) = (((d - nd) / (15.5 * q + grow)).abs(), (v / (13.5 * q + grow)).abs());
                e * e * e + f * f * f < 1.0
            };
            if nail(0.0) {
                let moon = {
                    let (e, f) = ((d - nd - 14.0 * q) / (6.0 * q), v / (8.0 * q));
                    e * e + f * f < 1.0
                };
                let pink = mix(NAIL[1], WHITE, white);
                return if d < nd - 9.0 * q || moon {
                    NAIL[0]
                } else if (v - 6.0 * q).abs() < 1.3 && d > nd - 6.0 * q && d < nd + 8.0 * q {
                    WHITE
                } else if v < -7.0 * q {
                    mix(NAIL[2], WHITE, 0.6 * white)
                } else {
                    pink
                };
            }
            if nail(1.2) {
                return SKIN[3];
            }
            if plaster {
                let at = d - 113.0 * q;
                if at.abs() < 10.0 * q {
                    if v.abs() < 9.0 * q {
                        return [230.0, 242.0, 252.0];
                    }
                    if d.floor().rem_euclid(4.0) == 0.0 && v.floor().rem_euclid(4.0) == 0.0 {
                        return [32.0, 80.0, 160.0];
                    }
                    return if v < -0.45 * w {
                        [48.0, 110.0, 196.0]
                    } else if v > 0.45 * w {
                        [150.0, 206.0, 255.0]
                    } else {
                        [84.0, 164.0, 240.0]
                    };
                }
                if at.abs() < 10.0 * q + 1.2 {
                    return [22.0, 44.0, 96.0];
                }
            }
            // the creases over its joints
            for c in [74.0, 152.0] {
                for (o, l, bow) in [(-6.0, 0.45, -3.0), (0.0, 0.7, 0.0), (6.0, 0.45, 3.0)] {
                    let at = (c + o + bow * (v / (22.0 * q)) * (v / (22.0 * q))) * q;
                    if (d - at).abs() < (1.1 * q).max(0.8) && v.abs() < w * l {
                        return SKIN[3];
                    }
                }
            }
            if v > 0.45 * w {
                SKIN[0]
            } else if v < -0.8 * w {
                SKIN[3]
            } else if v < -0.45 * w {
                SKIN[2]
            } else {
                SKIN[1]
            }
        });
        (st, m)
    }
}

/// The hand at one moment: the index finger, then the middle, ring and little one.
struct Pose4 {
    fingers: [Finger; 4],
    knuckles: [P2; 4],
    /// The back of the hand and its wrist.
    back: [P2; 3],
    k: f64,
}

/// The layers.
const SHADE: u32 = 0;
const INDEX: u32 = 1;
const PALM: u32 = 5;
const HEALTH: u32 = 6;

impl Press {
    fn now(&self, t: f64) -> Option<&Grip> {
        let i = self.all.partition_point(|g| g.t0 <= t + 1e-9);
        i.checked_sub(1).map(|i| &self.all[i]).filter(|g| t < g.end)
    }

    fn pose(&self, s: &Scene<'_>, g: &Grip) -> Pose4 {
        let (t, beat) = (s.t, self.beat);
        let b = g.b(t, beat);
        let cam = s.cam();
        let k = s.ball_r([0.0, 0.0]) / 30.0;
        let away = g.away(t, beat);
        let lane = g.lane_at(t, beat);
        // the back of the hand follows the lane only half the way
        let base = lerp(g.root, lane, 0.5);
        let lift = ss(g.up(), g.up() + 0.4, b);
        let at = |across: f64, along: f64, z: f64| px(cam, g.hand.ring(across, along - away), z);
        // it trembles from the first strum until it presses harder
        let shiver = match (g.buzz, g.press) {
            (Some(tb), tp) if t >= tb && tp.is_none_or(|tp| t < tp) => 1.3 * dmath::sin(TAU * 13.0 * t),
            (_, Some(tp)) if g.clean.is_none_or(|c| t < c.0) => {
                0.8 * dmath::sin(TAU * 17.0 * t) * (1.0 - ss(tp, tp + 0.3, t))
            }
            _ => 0.0,
        };
        let pressed = g.press.map_or(0.0, |tp| ss(tp, tp + 0.12, t)) * (1.0 - lift);
        let raise = {
            let wind = 0.9 + 0.35 * ss(LANE, LOCK - 0.1, b);
            let fall = ease_in((b - (LOCK - 0.05)) / (FALL - LOCK + 0.05));
            wind * (1.0 - fall) + 0.9 * lift
        };
        let tip = |across: f64, along: f64, up: f64| at(across, along - 0.7 * up, 0.3 + 2.2 * up);
        let mut index = Finger {
            a: at(base + 0.02, KNUCKLES[0].1 + 0.15, KNUCKLE_Z + 0.5 * raise.min(1.0)),
            b: tip(lane, TIP, raise),
            w: WIDE * k * (1.0 + 0.05 * pressed),
            z: raise,
            plaster: true,
            white: pressed,
        };
        index.b.0 += shiver;
        index.a.0 += 0.4 * shiver;
        let other = |i: usize| {
            let (up_neck, along, w) = OTHERS[i];
            let out = OUTSIDE[i] * (1.0 - ss(0.0, 1.0, (b - LANDS[i]) / HOME));
            let raise = 0.8 * (1.0 - ease_in((b - LANDS[i] + 0.3) / 0.3)) + 0.8 * lift;
            // (it gives a little as it lands)
            let tap = 0.12 * spring((b - LANDS[i]) * beat, 6.0, 9.0);
            Finger {
                a: at(
                    base + KNUCKLES[i + 1].0,
                    KNUCKLES[i + 1].1 + 0.15,
                    KNUCKLE_Z + 0.4 * raise,
                ),
                b: tip(g.root + up_neck + out, along + tap, raise),
                w: w * k,
                z: raise,
                plaster: false,
                white: 0.6 * pressed,
            }
        };
        Pose4 {
            fingers: [index, other(0), other(1), other(2)],
            knuckles: KNUCKLES.map(|(up_neck, along, _)| at(base + up_neck, along, KNUCKLE_Z)),
            back: [
                at(base + 0.7, -5.7, KNUCKLE_Z),
                at(base + 2.0, -5.75, KNUCKLE_Z),
                at(base + 1.2, -10.5, KNUCKLE_Z),
            ],
            k,
        }
    }

    /// The back of the hand, over the ropes.
    fn palm(q: &Pose4) -> Stamp {
        let c = q.back[0];
        let far = dist(c, q.back[2]) + 60.0;
        let mut st = Stamp::new(c, far, far);
        let k = q.k;
        let wrist = |x: f64, y: f64| {
            let (a, b) = (
                ((q.back[0].0 + q.back[1].0) / 2.0, (q.back[0].1 + q.back[1].1) / 2.0),
                q.back[2],
            );
            let l2 = (b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1);
            let u = (((x - a.0) * (b.0 - a.0) + (y - a.1) * (b.1 - a.1)) / l2.max(1.0)).clamp(0.0, 1.0);
            dist((x, y), (a.0 + u * (b.0 - a.0), a.1 + u * (b.1 - a.1))) < lerp(56.0, 40.0, (3.0 * u).min(1.0)) * k
        };
        let m = st.mask(|x, y| {
            q.knuckles.iter().zip(KNUCKLES).any(|(p, n)| dist((x, y), *p) < n.2 * k)
                || q.back[..2].iter().any(|p| dist((x, y), *p) < 44.0 * k)
                || wrist(x, y)
        });
        st.paint(&m.grow(2), OUT);
        st.paint(&m, SKIN[1]);
        // its shade: what is not covered when it is moved up and to the left
        let lit = m.up_left((9.0 * k) as usize, (6.0 * k) as usize);
        st.paint(&m.cut(&lit), SKIN[2]);
        for (p, n) in q.knuckles.iter().zip(KNUCKLES) {
            let r = n.2 * 0.48 * k;
            let o = st.mask(|x, y| {
                let (dx, dy) = ((x - p.0) / r, (y - p.1 - 4.0 * k) / (0.8 * r));
                dx * dx + dy * dy < 1.0
            });
            st.paint(&o.grow(1).and(&m), SKIN[2]);
            st.paint(&o.and(&m), SKIN[0]);
        }
        st
    }

    /// Whether finger `i` (0 the index finger) stands in front of somebody at `q`.
    fn before(g: &Grip, i: usize, lane: f64, q: W2) -> bool {
        let [across, along] = g.hand.local(q);
        let (x, tip) = if i == 0 {
            (lane, TIP)
        } else {
            (g.root + OTHERS[i - 1].0, OTHERS[i - 1].1)
        };
        if along > tip + 0.35 {
            return false;
        }
        match g.hand {
            Hand::Right => across < x,
            Hand::Left => across > x,
        }
    }
}

impl Act for Press {
    fn read(&mut self, e: &Event) {
        let v = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "agf_start" {
            self.all.push(Grip {
                t0: e.t,
                hand: if e.i(3) == 0 { Hand::Right } else { Hand::Left },
                root: e.f(4),
                lane: None,
                locked: None,
                fall: None,
                buzz: None,
                press: None,
                clean: None,
                fingers: Vec::new(),
                end: f64::INFINITY,
            });
            return;
        }
        let Some(g) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "agf_finger" => g.fingers.push((e.t, e.i(3).clamp(0, 2) as usize, e.i(4) != 0)),
            "agf_lane" if e.i(5) == 0 => g.lane = Some((e.t, e.f(3))),
            "agf_lane" => g.locked = Some(e.f(3)),
            "agf_fall" => g.fall = Some((e.t, e.f(3), e.i(4) != 0)),
            "agf_buzz" => g.buzz = Some(e.t),
            "agf_press" => g.press = Some(e.t),
            "agf_clean" => g.clean = Some((e.t, e.i(3) != 0, v(4), v(6), e.f(8))),
            "agf_end" => g.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let g = self.now(t)?;
        if own {
            let strum = [g.buzz, g.clean.map(|c| c.0)]
                .into_iter()
                .flatten()
                .filter(|q| *q <= t)
                .fold(f64::NEG_INFINITY, f64::max);
            let mut b = Ball::up(pose.me_z);
            let age = t - strum;
            if age < 0.4 {
                let w = spring(age, 4.0, 10.0);
                b = b.squash(1.0 + 0.1 * w, 1.0 - 0.12 * w);
            }
            // nobody under it, and it rang at the first try: he bows
            if let Some((tc, false, ..)) = g.clean {
                let u = (t - tc) / self.beat;
                b.turn = 0.7 * ss(0.4, 0.8, u) * (1.0 - ss(1.4, 1.8, u));
            }
            return Some(b);
        }
        if g.under(t) {
            let age = t - g.fall?.0;
            let press = g.press.map_or(0.0, |tp| ss(tp, tp + 0.1, t));
            let hit = 0.12 * spring(age, 6.0, 8.0);
            let mut b = Ball::up(pose.foe_z).squash(1.32 + 0.12 * press + hit, 0.6 - 0.1 * press - hit);
            b.scale = 0.94;
            b.near = 0.0;
            return Some(b);
        }
        if let Some((tc, true, _, _, stop)) = g.clean
            && t >= tc
            && t < stop + 0.5
        {
            let w = 0.35 * spring(t - tc, 6.0, 5.0);
            let mut b = Ball::up(pose.foe_z).squash(1.0 + w, 1.0 - w);
            b.near = 0.0;
            b.turn = 3.0
                * TAU
                * ss(0.0, 1.0, (t - tc) / (stop - tc).max(1e-6))
                * if g.hand == Hand::Right { -1.0 } else { 1.0 };
            return Some(b);
        }
        None
    }

    fn paint(&self, _p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let Some(g) = self.now(c.t) else { return };
        let (t, beat) = (c.t, self.beat);
        let (from, to) = g.laid(t, beat);
        if to <= 0.0 || from >= 1.0 {
            return;
        }
        let edge = |u: f64| -EDGE - 0.2 + (2.0 * EDGE + 0.4) * u;
        let (from, to) = (edge(from), edge(to));
        let lane = g.lane_at(t, beat);
        // what each string does: how far it swings, from the finger to where he strums
        let ring = |ts: Option<f64>, much: f64, damp: f64| {
            ts.filter(|q| t >= *q)
                .map_or(0.0, |q| much * dmath::exp(-damp * (t - q)))
        };
        let clean = ring(g.clean.map(|c| c.0), 0.17, 2.4);
        let buzz = ring(g.buzz, 0.13, 3.5);
        let swing: [f64; 6] = std::array::from_fn(|i| {
            let ph = TAU * (9.0 + 1.3 * i as f64) * t + i as f64;
            // (the first try: three strings sound, three are dead)
            let alive = if i % 2 == 1 { 1.0 } else { 0.25 };
            clean * dmath::sin(ph) + buzz * alive * dmath::sin(1.7 * ph) * (0.6 + 0.4 * dmath::sin(31.0 * t))
        });
        let glow = clean / 0.17;
        for j in 0..c.xs.len() {
            let (x, y) = (c.sxp[j], c.szp[j]);
            if x.abs() > EDGE || y.abs() > EDGE {
                continue;
            }
            let [a, l] = g.hand.local([x, y]);
            if a < from || a > to {
                continue;
            }
            let up = a - g.root;
            let mut out = if ((l * 9.0 + 0.6 * dmath::sin(2.0 * a)).floor() as i64).rem_euclid(3) == 0 {
                WOOD[1]
            } else {
                WOOD[0]
            };
            if up < NUT {
                // the head begins behind the nut
                out = out.map(|v| v * 0.62);
            }
            for f in FRETS {
                let d = up - f;
                if d.abs() < 0.11 {
                    out = if (d + 0.03).abs() < 0.03 {
                        SILVER[2]
                    } else if d.abs() < 0.08 {
                        SILVER[1]
                    } else {
                        SILVER[0]
                    };
                }
            }
            if (up - NUT).abs() < 0.13 {
                out = if (up - NUT).abs() < 0.09 { BONE } else { SILVER[0] };
            }
            let dot = [up - (FRETS[1] + FRETS[2]) / 2.0, l];
            if dot[0] * dot[0] + dot[1] * dot[1] < 0.2 * 0.2 {
                out = [236.0, 232.0, 220.0];
            }
            // the lane it is going to fall on
            if let Some((tl, _)) = g.lane
                && t >= tl
                && g.fall.is_none_or(|q| t < q.0)
            {
                let d = (a - lane).abs();
                let on = ss(tl, tl + 0.12, t);
                if d < HALF_SAID {
                    let locked = g.locked.is_some() && t >= tl + (LOCK - LANE) * beat;
                    let k = if locked { 0.42 } else { 0.62 };
                    out = out.map(|v| v * lerp(1.0, k, on));
                    if d > HALF_SAID - 0.09 && (locked || ((l * 2.4 + 3.0 * t).floor() as i64).rem_euclid(2) == 0) {
                        out = mix(out, CREAM, on);
                    }
                }
            }
            // the strings: the low E at the fingertips' side, four wound and two plain
            for (i, sw) in swing.iter().enumerate() {
                let u = ((a - lane) / (EDGE - lane).max(0.5)).clamp(0.0, 1.0);
                let env = dmath::sin(PI * u.sqrt());
                let w = 0.095 - 0.011 * i as f64;
                let at = l - (LOW - GAP * i as f64);
                let d = at - sw * env;
                // (what swings fast is seen at both its ends)
                let ghost = (at + sw * env).abs() < w * 0.7;
                if d.abs() < w + 0.03 {
                    out = if d.abs() < w {
                        let base = if i < 4 { BRONZE } else { STEEL };
                        let wound = i < 4 && ((a * 16.0).floor() as i64).rem_euclid(2) == 0;
                        let v = if d < -0.3 * w {
                            1.12
                        } else if wound {
                            0.82
                        } else {
                            1.0
                        };
                        mix(base.map(|q| q * v), WHITE, 0.45 * glow * env)
                    } else {
                        SILVER[0]
                    };
                } else if ghost {
                    out = mix(out, if i < 4 { BRONZE } else { STEEL }, 0.5);
                }
            }
            // the board's cream edge
            if x.abs().max(y.abs()) > EDGE - 0.07 {
                out = CREAM;
            }
            let lum = 0.3 * ic[j][0] + 0.59 * ic[j][1] + 0.11 * ic[j][2];
            let lit = ((lum / FULL).clamp(0.5, 1.0) * 9.0).round() / 9.0;
            col[j] = out.map(|v| v * lit);
        }
    }

    fn hides_floor(&self, t: f64) -> bool {
        self.now(t).is_some_and(|g| {
            let (from, to) = g.laid(t, self.beat);
            to > 0.5 && from < 0.5
        })
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(g) = self.now(s.t) else { return Vec::new() };
        let foe = deep(s.cam(), s.foe, R);
        let lane = g.lane_at(s.t, self.beat);
        let mut out = vec![(f64::MAX, SHADE), (f64::MIN, PALM)];
        if g.under(s.t) {
            out.push((foe - 0.005, HEALTH));
        }
        // the far one first
        let order: [u32; 4] = if g.hand == Hand::Right {
            [0, 1, 2, 3]
        } else {
            [3, 2, 1, 0]
        };
        let mut last = f64::INFINITY;
        for i in order {
            let front = i == 0 && g.under(s.t) || Self::before(g, i as usize, lane, s.foe);
            let d = (foe + if front { -0.03 } else { 0.03 }).min(last);
            last = d;
            out.push((d, INDEX + i));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(g) = self.now(s.t) else { return };
        let q = self.pose(s, g);
        match layer {
            SHADE => {
                for f in &q.fingers {
                    let (st, m) = f.draw();
                    let (dx, dy) = ((5.0 + 16.0 * f.z) as i64, (6.0 + 34.0 * f.z) as i64);
                    let k = lerp(0.5, 0.72, f.z.min(1.0));
                    m.each(&st, |x, y| dim(arr, x + dx, y + dy, k));
                }
            }
            PALM => Self::palm(&q).lay(arr, 1.0),
            HEALTH => {
                let foe = 1 - s.k;
                let st = &s.f.fs[foe];
                let r = R * ppu(s.cam(), s.foe, R) * st.scale;
                let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
                hp_ring(
                    arr,
                    s.foe_px(),
                    (r * sx + 0.5, r * sy + 0.5),
                    5.0,
                    s.p.col[foe],
                    s.p.hp_at(foe, s.f.t) / 100.0,
                );
            }
            i => {
                if let Some(f) = q.fingers.get((i - INDEX) as usize) {
                    f.draw().0.lay(arr, 1.0);
                }
            }
        }
    }

    fn over_rings(&self, s: &Scene<'_>) -> Vec<usize> {
        let Some(g) = self.now(s.t) else { return Vec::new() };
        let q = self.pose(s, g);
        let lane = g.lane_at(s.t, self.beat);
        let me = s.me_px();
        let r = s.ball_r(s.me) + 2.0;
        let mut out = Self::palm(&q).pixels();
        for (i, f) in q.fingers.iter().enumerate() {
            if g.under(s.t) && i == 0 || Self::before(g, i, lane, s.foe) {
                out.extend(f.draw().0.pixels());
            }
        }
        // (he stands in front of all of it)
        out.retain(|i| dist(((i % W) as f64, (i / W) as f64), me) > r);
        out
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        !own && self.now(t).is_some_and(|g| g.under(t))
    }

    fn tops(&self, t: f64) -> bool {
        self.now(t).is_some()
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(g) = self.now(s.t) else { return };
        let (t, beat) = (s.t, self.beat);
        let q = self.pose(s, g);
        for &(tf, i, hit) in &g.fingers {
            let age = t - tf;
            if (0.0..0.3).contains(&age) {
                // it thumps on the string
                let c = q.fingers[i + 1].b;
                let u = age / 0.3;
                for j in 0..8 {
                    let a = TAU * f64::from(j) / 8.0;
                    let far = 16.0 + 16.0 * u;
                    puff(
                        arr,
                        (c.0 + far * dmath::cos(a), c.1 + 4.0 + 0.7 * far * dmath::sin(a)),
                        4.0 * (1.0 - u),
                        [214.0, 190.0, 160.0],
                        0.9,
                    );
                }
                if hit {
                    star(arr, c, 14.0, 34.0, 6, u, i as u64, CREAM);
                }
            }
        }
        if let Some((tf, _, true)) = g.fall {
            let age = t - tf;
            if (0.0..0.28).contains(&age) {
                star(arr, s.foe_px(), 40.0, 82.0, 10, age / 0.28, 8, [255.0, 244.0, 200.0]);
            }
        }
        // the words, under where its tip lies
        let tip = px(s.cam(), g.hand.ring(g.lane_at(t, beat), TIP), 0.3);
        let low = (tip.0.clamp(70.0, W as f64 - 70.0), (tip.1 + 46.0).min(H as f64 - 210.0));
        if let Some(tb) = g.buzz {
            let age = t - tb;
            if (0.0..0.75).contains(&age) && g.clean.is_none_or(|c| t < c.0) {
                let k = pop(age / 0.12);
                let jit = |n: u64| 5.0 * (rnd((age * 24.0) as u64, n) - 0.5) * (1.0 - age / 0.75);
                word(
                    arr,
                    "BZZT",
                    (low.0 + jit(1), low.1 + jit(2)),
                    3.0 * k,
                    3.0 * k,
                    YELLOW,
                    1.0 - ss(0.62, 0.75, age),
                );
            }
            // a drop of sweat, down the side of the finger
            let u = (t - tb - 0.25 * beat) / (0.8 * beat);
            if (0.0..1.0).contains(&u) && g.press.is_none_or(|p| t < p + 0.1) {
                let f = &q.fingers[0];
                let from = (lerp(f.b.0, f.a.0, 0.42) + 0.5 * f.w, lerp(f.b.1, f.a.1, 0.42));
                let c = (from.0 + 3.0 * u, from.1 + 34.0 * u * u);
                drop(arr, c, 5.0 * pop((4.0 * u).min(1.0)));
            }
        }
        if let Some((tc, under, ..)) = g.clean {
            let age = t - tc;
            if (0.0..1.0).contains(&age) {
                let k = pop(age / 0.16);
                word(
                    arr,
                    "F",
                    (low.0, low.1 + 6.0),
                    6.0 * k,
                    6.0 * k,
                    GREEN,
                    1.0 - ss(0.8, 1.0, age),
                );
                if age < 0.3 {
                    star(arr, (low.0, low.1 + 6.0), 34.0, 64.0, 8, age / 0.3, 12, CREAM);
                }
            }
            if under && (0.0..0.9).contains(&age) {
                // wet soap leaves bubbles
                for i in 0..9u64 {
                    let at = 0.35 * i as f64 / 9.0;
                    let u = (age - at) / 0.5;
                    if !(0.0..1.0).contains(&u) {
                        continue;
                    }
                    let q = s.p.run.p(s.p.sim_i(tc + at), 1 - s.k);
                    let c = px(s.cam(), q, 0.3);
                    let c = (
                        c.0 + 20.0 * (rnd(i, 1) - 0.5),
                        c.1 + 12.0 * (rnd(i, 2) - 0.5) - 22.0 * u,
                    );
                    let r = 2.5 + 3.5 * rnd(i, 3);
                    round(c, r, r, |x, y, d| {
                        let col = if d > 0.55 {
                            [236.0, 248.0, 255.0]
                        } else {
                            [170.0, 214.0, 240.0]
                        };
                        super::kit::put(arr, x, y, col, if d > 0.55 { 1.0 - u } else { 0.35 * (1.0 - u) });
                    });
                }
            }
        }
        // his bare thumb over the strings
        for ts in [g.buzz, g.clean.map(|c| c.0)].into_iter().flatten() {
            let u = (t - ts) / 0.3;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let c = s.me_px();
            let r = s.ball_r(s.me);
            for j in 0..3 {
                let far = r + 8.0 + 8.0 * f64::from(j) + 10.0 * u;
                let mut was: Option<P2> = None;
                for i in -4..=4 {
                    let a = PI / 2.0 + 0.16 * f64::from(i);
                    let q = (c.0 + far * dmath::cos(a), c.1 + far * dmath::sin(a));
                    if let Some(p) = was {
                        line(arr, p, q, 3.6, OUT, 0.55 * (1.0 - u));
                        line(arr, p, q, 1.8, CREAM, 1.0 - u);
                    }
                    was = Some(q);
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "agf_finger" => Some(2.0),
            "agf_fall" => Some(6.0),
            "agf_clean" => Some(2.5),
            _ => None,
        }
    }
}

/// A drop of water.
fn drop(arr: &mut Img<f32>, c: P2, r: f64) {
    if r < 0.6 {
        return;
    }
    for (more, col) in [(1.6, OUT), (0.0, [110.0, 190.0, 250.0])] {
        let r = r + more;
        fill(
            arr,
            &[
                (c.0, c.1 - 2.2 * r),
                (c.0 + 0.85 * r, c.1 - 0.3 * r),
                (c.0 - 0.85 * r, c.1 - 0.3 * r),
            ],
            col,
            1.0,
        );
        round(c, r, r, |x, y, _| super::kit::put(arr, x, y, col, 1.0));
    }
    round((c.0 - 0.3 * r, c.1 - 0.1 * r), 0.3 * r, 0.4 * r, |x, y, _| {
        super::kit::put(arr, x, y, WHITE, 1.0)
    });
}
