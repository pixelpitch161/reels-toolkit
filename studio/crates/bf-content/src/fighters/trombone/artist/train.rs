//! JUST PAINT: a sunny landscape on an easel, a tunnel painted into it, rails painted out of it. The enemy is swatted at the
//! tunnel, and it is just paint: SMACK. The artist lifts its beret and walks in. Then a train comes out.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::{Act, Ball, Pose, Scene};
use super::gear::{Beret, Brush};
use super::kit::{P2, W2, dust_ring, lerp, mix, pop, puff, px, rnd, ss, star, word};
use super::mesh::{Kind, Mesh, Pose as Put, Sheet, Turn};
use super::paint::INK;
use super::standard::write_back;

/// Its beats, and where the rails and the train are: the engine's own (`bf_sim::brain::trombone::train`).
mod engine {
    use super::super::kit::{lerp, ss};

    pub(super) const STANDS: f64 = 0.6;
    pub(super) const STROKES: [f64; 3] = [1.0, 2.0, 3.0];
    pub(super) const SWAT: f64 = 4.5;
    pub(super) const DOWN: f64 = 6.45;
    pub(super) const CLEAR: f64 = 7.1;
    pub(super) const BEFORE: f64 = 7.0;
    pub(super) const GOES: f64 = 7.75;
    pub(super) const IN: f64 = 8.5;
    pub(super) const DOT: f64 = 9.5;
    pub(super) const LOCK: f64 = 11.5;
    pub(super) const TRAIN: f64 = 12.0;
    const FAR_ROPES: f64 = 13.0;
    const BACKS: f64 = 13.6;
    pub(super) const BACK: f64 = 14.75;
    pub(super) const FALLS: f64 = 15.0;
    pub(super) const LONG: f64 = 3.1;

    /// Where rails that come out of a tunnel at `x` and lead to `to_x`, `to_s` away, are along the rope, `s` from it.
    pub(super) fn rails(x: f64, to_x: f64, to_s: f64, s: f64) -> f64 {
        lerp(x, to_x, ss(0.0, 1.0, s / to_s.max(0.5)))
    }

    /// How far the train's nose is out, `b` beats after the start, in a ring `2 a` across.
    pub(super) fn nose(b: f64, a: f64) -> f64 {
        let far = 2.0 * a - 0.75;
        if b < TRAIN {
            -0.6
        } else if b < FAR_ROPES {
            let u = (b - TRAIN) / (FAR_ROPES - TRAIN);
            -0.6 + (far + 0.6) * u * (1.25 - 0.25 * u)
        } else if b < BACKS {
            far
        } else {
            let u = ((b - BACKS) / (BACK - BACKS)).clamp(0.0, 1.0);
            lerp(far, -0.6, u * u * (1.6 - 0.6 * u))
        }
    }
}

// ------------------------------------------------------------------ the picture on the easel
const WOOD: V3 = [206.0, 138.0, 72.0];
const CLOTH: V3 = [255.0, 250.0, 236.0];
const BLUE: V3 = [128.0, 212.0, 255.0];
const GRASS: V3 = [104.0, 206.0, 96.0];
const HILL: V3 = [66.0, 168.0, 96.0];
const ROCKS: V3 = [150.0, 116.0, 176.0];
const ROCKS_DARK: V3 = [122.0, 90.0, 152.0];
const SNOW: V3 = [255.0, 255.0, 255.0];
const SUN: V3 = [255.0, 216.0, 62.0];
const STONE: [V3; 2] = [[236.0, 226.0, 214.0], [206.0, 192.0, 186.0]];
const BLACK: V3 = [22.0, 12.0, 32.0];
/// Half the canvas's width, how high its foot is and its top.
const WIDE: f64 = 2.05;
const FOOT: f64 = 0.42;
const TOP: f64 = 4.1;
/// The tunnel: half its width, how high its walls are before the arch, how thick its stones.
const ARCH: f64 = 1.0;
const WALL: f64 = 1.3;
const STONES: f64 = 0.24;
/// How far from the rope the canvas stands.
const STAND: f64 = 0.1;

// ------------------------------------------------------------------ the train
const RED: V3 = [232.0, 48.0, 48.0];
const NAVY: V3 = [40.0, 96.0, 200.0];
const GOLD: V3 = [255.0, 208.0, 44.0];
/// (its driver's own)
const MINT: V3 = [120.0, 240.0, 184.0];
const IRON: V3 = [46.0, 38.0, 62.0];
const LAMP: V3 = [255.0, 250.0, 190.0];
const LONG: f64 = engine::LONG;

const ASKS: [V3; 2] = [[255.0, 248.0, 176.0], [255.0, 214.0, 64.0]];
const SHOUTS: [V3; 2] = [[255.0, 226.0, 200.0], [255.0, 96.0, 70.0]];

/// One of them.
#[derive(Clone, Debug, Default)]
struct One {
    t0: f64,
    beat: f64,
    /// The rope's axis, where the tunnel is along it, half the ring's width.
    ax: usize,
    x: f64,
    a: f64,
    swat: Option<(f64, W2, bool)>,
    smack: Option<(f64, W2)>,
    gone_in: Option<f64>,
    /// Where the rails lead, when.
    rails: Vec<(f64, f64, f64)>,
    out: Option<f64>,
    hits: Vec<(f64, W2, bool)>,
    fall: Option<f64>,
    end: Option<f64>,
    /// The K.O.: from then on nothing goes on but what clears away.
    t_ko: f64,
}

/// Seconds after the K.O.'s freeze: the train is back in its canvas, and the canvas is up and away.
const RUSHES: f64 = 0.35;
const LEAVES: f64 = 0.7;

impl One {
    fn b(&self, t: f64) -> f64 {
        (t.min(self.t_ko) - self.t0) / self.beat
    }

    /// How far the clearing away has got (0 to 1: the train is back; to 2: the canvas is gone).
    fn clears(&self, t: f64) -> f64 {
        let u = t - self.t_ko;
        (u / RUSHES).clamp(0.0, 1.0) + ((u - RUSHES) / (LEAVES - RUSHES)).clamp(0.0, 1.0)
    }

    /// The time of beat `b`.
    fn t(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// The place `s` from the rope and `x` along it.
    fn at(&self, s: f64, x: f64) -> W2 {
        let mut p = [0.0; 2];
        p[self.ax] = s - self.a;
        p[1 - self.ax] = x;
        p
    }

    fn world(&self, s: f64, x: f64, z: f64) -> V3 {
        let q = self.at(s, x);
        to_world(q[0], q[1], z)
    }

    /// Where the rails lead at `t`.
    fn lead(&self, t: f64) -> (f64, f64) {
        let i = self.rails.partition_point(|r| r.0 <= t + 1e-9);
        let Some(a) = i.checked_sub(1).map(|i| self.rails[i]) else {
            return (self.x, 3.0);
        };
        match self.rails.get(i) {
            Some(b) if b.0 - a.0 < 0.1 => {
                let u = (t - a.0) / (b.0 - a.0);
                (lerp(a.1, b.1, u), lerp(a.2, b.2, u))
            }
            _ => (a.1, a.2),
        }
    }

    /// Where the rails are along the rope, `s` from it.
    fn x_at(&self, t: f64, s: f64) -> f64 {
        let (x, l) = self.lead(t);
        engine::rails(self.x, x, l, s)
    }

    /// How far out the rails are there.
    fn laid(&self, t: f64) -> f64 {
        let b = self.b(t);
        let far = 2.0 * self.a;
        let third = 0.25 + 2.4 * ss(0.0, 0.8, b - 2.35);
        let bends = lerp(third, self.lead(t).1 + 0.7, ss(engine::DOT, engine::DOT + 0.6, b));
        lerp(bends, far, ss(engine::LOCK - 0.05, engine::LOCK + 0.25, b))
    }

    /// When the canvas has gone.
    fn over(&self) -> f64 {
        self.end.map_or(f64::MAX, |e| e + 0.35)
    }
}

/// JUST PAINT.
#[derive(Clone, Debug, Default)]
pub(super) struct Train {
    all: Vec<One>,
}

const EASEL: u32 = 0;
const ENGINE: u32 = 1;
const STEAM: u32 = 2;
const STARS: u32 = 3;
const DUST: u32 = 4;

impl Train {
    fn now(&self, t: f64) -> Option<&One> {
        let i = self.all.partition_point(|o| o.t0 <= t + 1e-9);
        i.checked_sub(1).map(|i| &self.all[i]).filter(|o| t < o.over())
    }

    /// How far the canvas has fallen forward (0 to 1) and how big it still is.
    fn lies(o: &One, t: f64) -> (f64, f64) {
        let down = o.fall.map_or(0.0, |f| {
            let u = ((t - f) / (0.42 * o.beat)).clamp(0.0, 1.0);
            let settle = t - f - 0.42 * o.beat;
            let hop = if settle > 0.0 {
                0.05 * dmath::exp(-9.0 * settle) * dmath::sin(26.0 * settle).abs()
            } else {
                0.0
            };
            u * u * u - hop
        });
        let left = o.end.map_or(1.0, |e| 1.0 - ss(e, e + 0.35, t));
        (down, left)
    }

    /// The easel with its picture.
    fn easel(o: &One, t: f64) -> Mesh {
        let b = o.b(t);
        let mut m = Mesh::new();
        let q = |x: f64, z: f64, out: f64| -> V3 { [x, z, out] };
        let flat = |m: &mut Mesh, pts: &[(f64, f64)], out: f64, col: V3| {
            let p: Vec<V3> = pts.iter().map(|&(x, z)| q(x, z, out)).collect();
            m.face(&p, col, Kind::Flat, true);
        };
        let (down, _) = Train::lies(o, t);
        // the hole in it is real once it falls
        let open = down > 0.0;
        // its legs and its ledge, the bars at the back
        for s in [-1.0, 1.0] {
            m.tube(
                &[q(1.55 * s, 0.0, -0.05), q(1.1 * s, TOP + 0.5, -0.3)],
                0.1,
                WOOD,
                Kind::Matte,
                6,
            );
        }
        if !open {
            m.tube(
                &[q(-WIDE, FOOT - 0.06, 0.06), q(WIDE, FOOT - 0.06, 0.06)],
                0.12,
                WOOD,
                Kind::Matte,
                6,
            );
        }
        let arch = |r: f64, n: usize, u: f64| -> Vec<(f64, f64)> {
            // from its left foot over the top to the right one, as far as `u`
            let mut v = vec![(-r, FOOT)];
            for i in 0..=n {
                let g = PI * (1.0 - i as f64 / n as f64);
                v.push((r * dmath::cos(g), WALL + r * dmath::sin(g)));
            }
            v.push((r, FOOT));
            let keep = ((v.len() - 1) as f64 * u).round() as usize;
            v.truncate(keep + 1);
            v
        };
        let hole = arch(ARCH, 10, 1.0);
        // the cloth and what is on it, in strips either side of the hole and over it, so that it can be open
        let sheet = |m: &mut Mesh, z0: f64, z1: f64, w: f64, out: f64, col: V3| {
            if !open || z0 >= WALL + ARCH {
                flat(m, &[(-w, z0), (w, z0), (w, z1), (-w, z1)], out, col);
                return;
            }
            let top = z1.min(WALL + ARCH);
            const N: usize = 8;
            for i in 0..N {
                let z = |i: usize| z0 + (top - z0) * i as f64 / N as f64;
                let half = |z: f64| {
                    if z <= WALL {
                        ARCH
                    } else {
                        (ARCH * ARCH - (z - WALL) * (z - WALL)).max(0.0).sqrt()
                    }
                };
                let (a, b) = (z(i), z(i + 1));
                flat(m, &[(-w, a), (-half(a), a), (-half(b), b), (-w, b)], out, col);
                flat(m, &[(half(a), a), (w, a), (w, b), (half(b), b)], out, col);
            }
            if z1 > top {
                flat(m, &[(-w, top), (w, top), (w, z1), (-w, z1)], out, col);
            }
        };
        sheet(&mut m, FOOT, TOP, WIDE, 0.0, CLOTH);
        if open {
            // (its back is what is seen now)
            for (a, c) in [
                ((-WIDE, FOOT), (-WIDE, TOP)),
                ((WIDE, FOOT), (WIDE, TOP)),
                ((-WIDE, TOP), (WIDE, TOP)),
                ((-WIDE, 2.75), (WIDE, 2.75)),
            ] {
                m.tube(&[q(a.0, a.1, -0.08), q(c.0, c.1, -0.08)], 0.09, WOOD, Kind::Matte, 5);
            }
            return m;
        }
        let edge = 0.13;
        let w = WIDE - edge;
        flat(
            &mut m,
            &[(-w, 1.7), (w, 1.7), (w, TOP - edge), (-w, TOP - edge)],
            0.012,
            BLUE,
        );
        flat(
            &mut m,
            &[(-w, FOOT + edge), (w, FOOT + edge), (w, 1.75), (-w, 1.75)],
            0.014,
            GRASS,
        );
        // a sun with a face, two clouds
        let disc = |m: &mut Mesh, c: (f64, f64), r: f64, k: f64, out: f64, col: V3| {
            let p: Vec<(f64, f64)> = (0..14)
                .map(|i| {
                    let g = TAU * f64::from(i) / 14.0;
                    (c.0 + r * dmath::cos(g), c.1 + r * k * dmath::sin(g))
                })
                .collect();
            flat(m, &p, out, col);
        };
        let sun = (-1.42, 3.42);
        for i in 0..8 {
            let g = TAU * (f64::from(i) / 8.0) + 0.25 * t;
            let d = |r: f64, g: f64| (sun.0 + r * dmath::cos(g), sun.1 + r * dmath::sin(g));
            flat(&mut m, &[d(0.34, g - 0.16), d(0.5, g), d(0.34, g + 0.16)], 0.016, SUN);
        }
        disc(&mut m, sun, 0.31, 1.0, 0.018, SUN);
        for x in [-0.1, 0.1] {
            disc(&mut m, (sun.0 + x, sun.1 + 0.05), 0.045, 1.5, 0.022, INK);
        }
        flat(
            &mut m,
            &[
                (sun.0 - 0.13, sun.1 - 0.08),
                (sun.0 + 0.13, sun.1 - 0.08),
                (sun.0, sun.1 - 0.19),
            ],
            0.022,
            INK,
        );
        for (x, z, r) in [
            (1.3, 3.5, 0.22),
            (1.55, 3.44, 0.17),
            (1.08, 3.43, 0.16),
            (0.35, 3.78, 0.13),
            (0.52, 3.75, 0.1),
        ] {
            disc(&mut m, (x, z), r, 0.75, 0.016, SNOW);
        }
        // the hill, the mountain with its snow
        flat(
            &mut m,
            &[(0.4, 1.7), (w, 1.7), (w, 2.45), (1.45, 2.6), (0.9, 2.3)],
            0.02,
            HILL,
        );
        flat(
            &mut m,
            &[
                (-1.75, 1.7),
                (1.65, 1.7),
                (1.3, 2.4),
                (0.75, 3.0),
                (0.2, 3.62),
                (-0.35, 3.35),
                (-0.95, 2.85),
                (-1.45, 2.2),
            ],
            0.024,
            ROCKS,
        );
        flat(
            &mut m,
            &[
                (0.2, 3.62),
                (0.75, 3.0),
                (1.3, 2.4),
                (1.65, 1.7),
                (1.05, 1.7),
                (0.6, 2.8),
            ],
            0.026,
            ROCKS_DARK,
        );
        flat(
            &mut m,
            &[
                (-0.24, 3.41),
                (0.2, 3.62),
                (0.5, 3.29),
                (0.3, 3.32),
                (0.14, 3.16),
                (-0.02, 3.32),
                (-0.2, 3.24),
            ],
            0.03,
            SNOW,
        );
        // the tunnel: its stones, foot to foot; its dark, from the ground up
        let first = ((b - 0.35) / 1.0).clamp(0.0, 1.0);
        if first > 0.02 {
            let (inn, outer) = (hole.clone(), arch(ARCH + STONES, 10, 1.0));
            let n = inn.len() - 1;
            let keep = (n as f64 * first).round() as usize;
            let side = if o.x > 0.0 { -1.0 } else { 1.0 };
            for i in 0..keep.min(n) {
                let i = if side > 0.0 { n - 1 - i } else { i };
                flat(
                    &mut m,
                    &[inn[i], outer[i], outer[i + 1], inn[i + 1]],
                    0.034,
                    STONE[i % 2],
                );
            }
        }
        let second = ((b - 1.35) / 0.9).clamp(0.0, 1.0);
        if second > 0.02 {
            let top = FOOT + (WALL + ARCH - FOOT) * second;
            let half = |z: f64| {
                if z <= WALL {
                    ARCH
                } else {
                    (ARCH * ARCH - (z - WALL) * (z - WALL)).max(0.0).sqrt()
                }
            };
            const N: usize = 14;
            for i in 0..N {
                let z = |i: usize| FOOT + (top - FOOT) * i as f64 / N as f64;
                let (a, b) = (z(i), z(i + 1));
                flat(
                    &mut m,
                    &[(-half(a), a), (half(a), a), (half(b), b), (-half(b), b)],
                    0.036,
                    BLACK,
                );
            }
        }
        // a light, far in there
        let grow = (b - engine::DOT) / (engine::TRAIN - engine::DOT);
        if (0.0..1.05).contains(&grow) {
            let r = lerp(0.05, 0.62, grow * grow * grow) + 0.05 * pop(((b - engine::DOT) / 0.2).min(1.0));
            let c = (0.0, 1.15);
            disc(&mut m, c, r * 1.5, 1.0, 0.038, [116.0, 74.0, 40.0]);
            disc(&mut m, c, r * 1.18, 1.0, 0.040, [255.0, 190.0, 60.0]);
            disc(&mut m, c, r * 0.8, 1.0, 0.042, LAMP);
        }
        m
    }

    /// How the easel stands: it comes down from above, stands, and falls on its face.
    fn stands(o: &One, t: f64) -> Put {
        let b = o.b(t);
        let u = (b / engine::STANDS).clamp(0.0, 1.0);
        let settle = (b - engine::STANDS) * o.beat;
        let hop = if settle > 0.0 {
            0.22 * dmath::exp(-9.0 * settle) * dmath::sin(20.0 * settle).abs()
        } else {
            9.0 * (1.0 - u * u)
        };
        let smack = o.smack.map_or(0.0, |(t1, _)| {
            let a = t - t1;
            if a >= 0.0 {
                9.0 * dmath::exp(-6.0 * a) * dmath::sin(24.0 * a)
            } else {
                0.0
            }
        });
        let (down, left) = Train::lies(o, t);
        let up = (o.clears(t) - 1.0).max(0.0);
        let hop = hop + 10.0 * up * up;
        // its front looks into the ring
        let front = Turn::facing(super::mesh::sub(o.world(1.0, 0.0, 0.0), o.world(0.0, 0.0, 0.0)));
        let tilt = Turn::about([1.0, 0.0, 0.0], 88.0 * down - 0.35 * smack);
        Put::new(o.world(STAND, o.x, hop), front.after(tilt), left.max(0.02))
    }

    /// The engine, its nose at the origin, looking along +z: only what is not further back than `most`.
    fn engine(most: f64, going: f64) -> Mesh {
        let mut m = Mesh::new();
        let at = |x: f64, y: f64, z: f64| -> V3 { [x, y, z] };
        let cut = |z: f64| z.max(-most);
        let there = |z: f64| -z < most;
        let round = |m: &mut Mesh, y: f64, z0: f64, z1: f64, r: f64, col: V3, kind: Kind, n: usize| {
            // from z0 forward to z1
            if there(z1) && cut(z0) < z1 - 0.01 {
                m.tube(&[at(0.0, y, cut(z0)), at(0.0, y, z1)], r, col, kind, n);
            }
        };
        let brick = |m: &mut Mesh, x: f64, y: f64, z0: f64, z1: f64, w: f64, h: f64, col: V3| {
            if there(z1) && cut(z0) < z1 - 0.01 {
                let (a, b) = (cut(z0), z1);
                m.brick(at(x, y, 0.5 * (a + b)), [w, h, b - a], col, Kind::Gloss);
            }
        };
        const Y: f64 = 1.22;
        // the boiler: blue with yellow bands, a red ring, a black face, a lamp
        round(&mut m, Y, -LONG + 0.9, -0.3, 0.68, NAVY, Kind::Gloss, 14);
        for z in [-0.75, -1.4, -2.05] {
            round(&mut m, Y, z - 0.1, z, 0.71, GOLD, Kind::Gloss, 14);
        }
        round(&mut m, Y, -0.32, -0.16, 0.74, RED, Kind::Gloss, 14);
        round(&mut m, Y, -0.17, -0.1, 0.6, IRON, Kind::Gloss, 14);
        round(&mut m, Y + 0.12, -0.12, 0.06, 0.25, GOLD, Kind::Gloss, 10);
        round(&mut m, Y + 0.12, 0.05, 0.1, 0.19, LAMP, Kind::Flat, 10);
        // the frame, the cowcatcher, buffers
        brick(&mut m, 0.0, 0.46, -LONG, -0.1, 1.15, 0.2, RED);
        if there(0.0) {
            let (l, r, tip) = (at(-0.62, 0.05, -0.12), at(0.62, 0.05, -0.12), at(0.0, 0.05, 0.42));
            let (lu, ru, up) = (at(-0.62, 0.5, -0.12), at(0.62, 0.5, -0.12), at(0.0, 0.42, 0.12));
            m.face(&[l, tip, up, lu], RED, Kind::Gloss, true);
            m.face(&[tip, r, ru, up], RED, Kind::Gloss, true);
            m.face(&[lu, up, ru], RED, Kind::Gloss, true);
            for x in [-0.4, 0.0, 0.4] {
                let u = 1.0 - (x as f64).abs() / 0.62;
                m.tube(
                    &[at(x, 0.06, -0.1 + 0.52 * u), at(x, 0.47, -0.1 + 0.24 * u)],
                    0.045,
                    GOLD,
                    Kind::Gloss,
                    5,
                );
            }
        }
        // chimney, dome, whistle
        if there(-0.6) {
            m.tube(
                &[at(0.0, Y + 0.6, -0.62), at(0.0, Y + 1.12, -0.62)],
                0.17,
                IRON,
                Kind::Gloss,
                10,
            );
            m.tube(
                &[at(0.0, Y + 1.1, -0.62), at(0.0, Y + 1.32, -0.62)],
                0.3,
                RED,
                Kind::Gloss,
                10,
            );
        }
        if there(-1.6) {
            m.dome(
                at(0.0, Y + 0.62, -1.7),
                [0.0, 1.0, 0.0],
                0.3,
                1.0,
                GOLD,
                Kind::Gloss,
                10,
            );
        }
        // the cab
        if there(-LONG + 0.9) {
            brick(&mut m, 0.0, 1.35, -LONG, -LONG + 0.95, 1.3, 1.6, RED);
            brick(&mut m, 0.0, 2.25, -LONG - 0.1, -LONG + 1.1, 1.55, 0.16, MINT);
            brick(
                &mut m,
                0.0,
                1.62,
                -LONG + 0.2,
                -LONG + 0.98,
                0.8,
                0.5,
                [150.0, 226.0, 255.0],
            );
            brick(
                &mut m,
                0.0,
                1.62,
                -LONG + 0.25,
                -LONG + 0.75,
                1.34,
                0.55,
                [150.0, 226.0, 255.0],
            );
        }
        // the wheels, and the rod that drives them
        let turn = going / 0.38;
        for s in [-1.0, 1.0] {
            for z in [-0.6, -1.4, -2.2] {
                if there(z) {
                    m.tube(
                        &[at(0.58 * s, 0.38, z), at(0.7 * s, 0.38, z)],
                        0.38,
                        RED,
                        Kind::Gloss,
                        12,
                    );
                    m.tube(
                        &[at(0.7 * s, 0.38, z), at(0.74 * s, 0.38, z)],
                        0.12,
                        GOLD,
                        Kind::Gloss,
                        8,
                    );
                }
            }
            if there(-0.6) {
                let (dy, dz) = (0.2 * dmath::cos(turn), 0.2 * dmath::sin(turn));
                brick(
                    &mut m,
                    0.77 * s,
                    0.38 + dy,
                    -2.3 + dz,
                    -0.5 + dz,
                    0.06,
                    0.1,
                    [236.0, 240.0, 250.0],
                );
            }
        }
        m
    }

    /// How far the engine's nose is out, if it is on its way.
    fn nose(o: &One, t: f64) -> Option<f64> {
        o.out?;
        let b = o.b(t);
        let u = o.clears(t);
        (u < 1.0 && (engine::TRAIN..engine::BACK).contains(&b)).then(|| lerp(engine::nose(b, o.a), -0.6, u * u))
    }

    /// Where a point of the engine is: `z` before its nose, `y` high.
    fn on_engine(o: &One, t: f64, n: f64) -> Put {
        let back = (n - 2.2).max(-0.2);
        let (p, q) = (
            o.world(n, o.x_at(t, n), 0.0),
            o.world(back, o.x_at(t, back.max(0.0)), 0.0),
        );
        // it rocks on its springs
        let jog = 0.04 * dmath::sin(TAU * 7.0 * t).abs();
        let mut at = p;
        at[1] = jog;
        Put::new(at, Turn::facing(super::mesh::sub(p, q)), 1.0)
    }

    /// The top of its chimney on the picture.
    fn chimney(o: &One, s: &Scene<'_>, t: f64) -> Option<(P2, f64)> {
        let n = Train::nose(o, t)?;
        if n < 0.7 {
            return None;
        }
        let c = Train::on_engine(o, t, n).of([0.0, 2.6, -0.62]);
        Some((s.cam().wp(&[c])[0], s.cam().depth(&[c])[0]))
    }
}

impl Act for Train {
    fn read(&mut self, e: &Event) {
        if e.kind == "tbc_start" {
            self.all.push(One {
                t0: e.f(3),
                beat: e.f(4),
                ax: e.i(5) as usize,
                x: e.f(6),
                a: e.f(7),
                t_ko: f64::MAX,
                ..One::default()
            });
            return;
        }
        let Some(o) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "tbc_swat" => o.swat = Some((e.t, [e.f(3), e.f(4)], e.i(5) == 1)),
            "tbc_smack" => o.smack = Some((e.t, [e.f(3), e.f(4)])),
            "tbc_in" => o.gone_in = Some(e.t),
            "tbc_rail" | "tbc_lock" => o.rails.push((e.t, e.f(3), e.f(4))),
            "tbc_out" => o.out = Some(e.f(3)),
            "tbc_hit" => o.hits.push((e.t, [e.f(3), e.f(4)], e.i(5) == 1)),
            "tbc_fall" => o.fall = Some(e.t),
            "tbc_end" => o.end = Some(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        for o in &mut self.all {
            o.t_ko = p.t_ko;
        }
    }

    fn lasts(&self) -> f64 {
        LEAVES
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        let o = self.now(t)?;
        let b = o.b(t);
        if own {
            if q.mode != 6 {
                return None;
            }
            let k = (q.me_z / 0.9).clamp(0.0, 1.0);
            let mut me = Ball::up(q.me_z).squash(1.0 - 0.06 * k, 1.0 + 0.08 * k);
            // it walks into the picture, and gets smaller as it goes: that is how far away it is
            let far = ss(engine::GOES, engine::IN, b);
            if far > 0.0 && b < engine::FALLS {
                me.scale = 1.0 - 0.62 * far;
                me.lift = 0.42 * far + 0.12 * dmath::sin(TAU * (b - engine::GOES)).abs();
                me.near = 0.0;
            }
            return Some(me);
        }
        match q.does {
            7 => {
                // flat on the canvas, like a fly
                let age = o.smack.map_or(1.0, |s| t - s.0);
                let w = dmath::exp(-7.0 * age) * dmath::cos(TAU * 4.0 * age);
                let mut b = Ball::up(q.foe_z).squash(0.74 + 0.12 * w, 1.16 + 0.14 * w);
                b.turn = 0.35 * dmath::sin(2.0 * TAU * age) * dmath::exp(-2.0 * age);
                Some(b)
            }
            9 => {
                // off the canvas, and over and over out of the way
                let u = ((b - engine::DOWN) / (engine::CLEAR - engine::DOWN)).clamp(0.0, 1.0);
                let mut b = Ball::up(0.0).squash(1.06, 0.96);
                b.turn = TAU * u * (1.6 - 0.6 * u) * if o.ax == 0 { 1.0 } else { -1.0 };
                Some(b)
            }
            2 if o.swat.is_some_and(|s| s.2) => {
                let mut b = Ball::up(q.foe_z).squash(1.14, 0.9);
                b.turn = 14.0 * (t - o.t(engine::SWAT)).max(0.0);
                Some(b)
            }
            8 => {
                // on the engine's nose
                let mut b = Ball::up(0.62).squash(1.1 + 0.03 * dmath::sin(TAU * 11.0 * t), 0.94);
                b.near = 1.4;
                Some(b)
            }
            _ => None,
        }
    }

    fn hat(&self, t: f64) -> (f64, f64) {
        let Some(o) = self.now(t) else { return (0.0, 0.0) };
        let b = o.b(t);
        // a gentleman says goodbye
        let up = ss(engine::BEFORE, engine::BEFORE + 0.2, b) * (1.0 - ss(engine::GOES - 0.2, engine::GOES, b));
        (0.0, 21.0 * up)
    }

    fn brush(&self, s: &Scene<'_>, q: Brush) -> Option<Option<Brush>> {
        if s.pose.mode != 6 {
            return None;
        }
        let o = self.now(s.t)?;
        let b = o.b(s.t);
        if b < engine::STROKES[2] + 0.25 {
            // on the canvas: high over the arch, up and down in the dark, then along the floor
            let n = (b - 0.35).clamp(0.0, 2.9);
            let v = n - n.floor();
            let z = if n < 1.0 {
                WALL + ARCH * dmath::sin(PI * v)
            } else if n < 2.0 {
                lerp(FOOT, WALL + ARCH, v) + 0.25 * dmath::sin(8.0 * PI * v)
            } else {
                lerp(0.5, 0.14, ss(0.0, 0.25, v))
            };
            let tip = s.pose.len + 0.1;
            return Some(Some(Brush {
                tip,
                dip: (q.h - z) / tip.max(0.8),
                head: 1.0,
                ..q
            }));
        }
        if b < engine::SWAT + 0.3 {
            let k = 1.0 - ss(0.0, 0.5, (b - engine::SWAT).abs());
            return Some(Some(Brush {
                tip: s.pose.len + lerp(0.45, 0.0, k),
                dip: lerp(q.dip, 0.24, k),
                head: 1.2,
                ..q
            }));
        }
        None
    }

    /// The rails on the floor, and the light that comes along them.
    fn paint(&self, _p: &PictureCtx, _k: usize, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some(o) = self.now(t) else { return };
        let b = o.b(t);
        if b < 2.35 {
            return;
        }
        let laid = o.laid(t);
        // they go as they came
        let gone = ss(engine::BACK, engine::FALLS + 0.5, b) * (2.0 * o.a + 0.1);
        let gone = gone.max(o.clears(t).min(1.0) * (2.0 * o.a + 0.1));
        let light = ss(engine::DOT + 0.4, engine::TRAIN, b) * (1.0 - ss(engine::TRAIN, engine::TRAIN + 0.3, b));
        for (j, out) in col.iter_mut().enumerate() {
            let q = [c.sxp[j], c.szp[j]];
            let s = q[o.ax] + o.a;
            if s < 0.02 || s > 2.0 * o.a {
                continue;
            }
            let x = q[1 - o.ax] - o.x_at(t, s);
            let ax = x.abs();
            if light > 0.0 && s < laid + 0.4 && ax < 0.42 + 0.22 * s {
                *out = mix(*out, [255.0, 240.0, 150.0], 0.42 * light);
            }
            if s > laid || s < gone || ax > 0.9 {
                continue;
            }
            let tie = (s + 0.12).rem_euclid(0.5);
            let on_tie = tie < 0.2 && ax < 0.82;
            let near_tie = tie < 0.235 && ax < 0.855 || tie > 0.465 && ax < 0.855;
            let rail = (ax - 0.52).abs();
            if rail < 0.055 {
                *out = if x > 0.0 && ax > 0.52 || x < 0.0 && ax < 0.52 {
                    [176.0, 184.0, 212.0]
                } else {
                    [250.0, 250.0, 255.0]
                };
            } else if rail < 0.095 {
                *out = INK;
            } else if on_tie {
                *out = if tie > 0.15 {
                    [122.0, 66.0, 36.0]
                } else {
                    [172.0, 98.0, 50.0]
                };
            } else if near_tie {
                *out = INK;
            }
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(o) = self.now(s.t) else {
            return Vec::new();
        };
        let d = |q: W2, h: f64| super::kit::deep(s.cam(), q, h);
        let mut out = vec![(f64::MAX, DUST)];
        let me = d(s.me, R + s.me_z);
        let foe = d(s.foe, R + s.foe_z);
        // (once it has fallen it lies round the artist's feet)
        out.push((d(o.at(0.0, 0.0), 1.0).max(me + 0.2), EASEL));
        if let Some(n) = Train::nose(o, s.t) {
            let mid = d(o.at(n - 0.25, o.x_at(s.t, n)), 0.9);
            out.push((mid, ENGINE));
            out.push((mid.min(me) - 0.5, STEAM));
        }
        out.push((me.min(foe) - 0.9, STARS));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let t = s.t;
        let Some(o) = self.now(t) else { return };
        match layer {
            EASEL => {
                let mut sheet = Sheet::new();
                sheet.draw(s.cam(), &Train::easel(o, t), &Train::stands(o, t), 1, None);
                sheet.lay(fr);
                return;
            }
            ENGINE => {
                let Some(n) = Train::nose(o, t) else { return };
                let mut sheet = Sheet::new();
                let m = Train::engine(n + 0.3, n);
                sheet.draw(s.cam(), &m, &Train::on_engine(o, t, n), 2, None);
                sheet.lay(fr);
                // who drives? its beret is on the cab
                if n > LONG - 0.1 {
                    let c = Train::on_engine(o, t, n).of([0.0, 2.34, -LONG + 0.5]);
                    let (c, z) = (s.cam().wp(&[c])[0], s.cam().depth(&[c])[0]);
                    Beret {
                        at: (c.0, c.1),
                        th: 0.08 * dmath::sin(TAU * 6.0 * t),
                        k: 0.95,
                        flat: 1.0,
                        side: 1.0,
                    }
                    .lay(fr, z - 0.4);
                }
                return;
            }
            _ => {}
        }
        let mut arr = fr.array();
        match layer {
            DUST => {
                dust_ring(
                    &mut arr,
                    s.cam(),
                    o.at(0.3, o.x),
                    t - o.t(engine::STANDS),
                    0.5,
                    12,
                    1.6,
                    21,
                );
                if let Some(f) = o.fall {
                    dust_ring(
                        &mut arr,
                        s.cam(),
                        o.at(2.2, o.x),
                        t - f - 0.42 * o.beat,
                        0.6,
                        18,
                        2.6,
                        22,
                    );
                }
            }
            STEAM => {
                // a puff every sixteenth, left behind and up
                let every = 0.25 * o.beat;
                let from = o.t(engine::TRAIN);
                let n = ((t - from) / every).floor() as i64;
                for i in (n - 7).max(0)..=n {
                    let t1 = from + i as f64 * every;
                    let age = t - t1;
                    let Some((c, _)) = Train::chimney(o, s, t1) else {
                        continue;
                    };
                    let u = age / (7.5 * every);
                    if !(0.0..1.0).contains(&u) {
                        continue;
                    }
                    let sway = 9.0 * (rnd(61, i as u64) - 0.5);
                    let q = (c.0 + sway * u, c.1 - 12.0 - 42.0 * u);
                    let r = (8.0 + 14.0 * u) * (1.0 - ss(0.65, 1.0, u));
                    // (inked, and grey underneath)
                    puff(&mut arr, q, r + 1.7, INK, 1.0);
                    puff(&mut arr, q, r, [186.0, 182.0, 208.0], 1.0);
                    puff(
                        &mut arr,
                        (q.0 - 0.12 * r, q.1 - 0.22 * r),
                        0.8 * r,
                        [250.0, 248.0, 255.0],
                        1.0,
                    );
                }
            }
            _ => {
                if let Some((t1, at)) = o.smack {
                    let u = (t - t1) / 0.22;
                    if (0.0..1.0).contains(&u) {
                        star(&mut arr, px(s.cam(), at, 1.85), 24.0, 56.0, 11, u, 77, [255.0; 3]);
                    }
                }
                if let Some((t1, at, true)) = o.swat {
                    let u = (t - t1) / 0.18;
                    if (0.0..1.0).contains(&u) {
                        star(&mut arr, px(s.cam(), at, 0.7), 14.0, 40.0, 9, u, 78, [255.0; 3]);
                    }
                }
                for &(t1, at, _) in &o.hits {
                    let u = (t - t1) / 0.26;
                    if (0.0..1.0).contains(&u) {
                        star(&mut arr, px(s.cam(), at, 0.8), 30.0, 74.0, 13, u, 79, [255.0; 3]);
                    }
                }
            }
        }
        write_back(&arr, fr);
    }

    /// What the enemy makes of it.
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some(o) = self.now(s.t).filter(|o| s.t <= o.t_ko) else {
            return;
        };
        let b = o.b(s.t);
        let c = s.foe_px();
        let spot = super::hole::beside(c, 44.0);
        for (from, to, says, col) in [
            (engine::DOT + 0.5, engine::LOCK - 0.1, "?", ASKS),
            (engine::LOCK, engine::TRAIN + 0.35, "!", SHOUTS),
        ] {
            if (from..to).contains(&b) {
                let k = pop((b - from) / 0.25) * (1.0 - ss(to - 0.15, to, b));
                word(arr, says, spot, 4, k, col, 1.0);
            }
        }
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        own && self
            .now(t)
            .is_some_and(|o| t <= o.t_ko && (engine::GOES + 0.1..engine::FALLS).contains(&o.b(t)))
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tbc_swat" if e.i(5) == 1 => Some(1.6),
            "tbc_smack" => Some(3.6),
            "tbc_hit" => Some(4.6),
            "tbc_fall" => Some(1.2),
            _ => None,
        }
    }
}
