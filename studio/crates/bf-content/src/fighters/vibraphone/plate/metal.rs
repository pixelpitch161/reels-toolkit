//! The plate itself, pixel by pixel into the ring's floor: a sheet of polished aluminium, how it swings and heaves between
//! the sand's lines, the dark bands along them, the dull reflections of the balls, and the sand on top.
//!
//! Metal in four flat tones and no texture; what moves is its light. Under the ring's own light, which comes in steps here.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_ring, to_world};

use super::super::draw::{CREAM, P2, W2, dim, mix, put, rnd, ss};
use super::figure::{Map, SAFE, SIDE};
use super::run::{DOT, Run, TOUCH};
use super::sand::{GRAINS, Makes, Way, stray};

/// The metal from its shade to where the light lies on it, its bright edge, and its front.
const DARK: V3 = [95.0, 111.0, 124.0];
const STEEL: V3 = [118.0, 134.0, 146.0];
const PALE: V3 = [150.0, 166.0, 176.0];
const HEAVED: V3 = [190.0, 204.0, 212.0];
const EDGE: V3 = [232.0, 240.0, 246.0];
const FRONT: V3 = [70.0, 84.0, 100.0];
/// The dark band along a line, its rim, and the band where the enemy stands on it.
const BAND: V3 = [80.0, 94.0, 108.0];
const RIM: V3 = [52.0, 64.0, 80.0];
const LIT: V3 = [255.0, 250.0, 234.0];
const LIT_RIM: V3 = [186.0, 134.0, 70.0];
const LIT_LOW: V3 = [236.0, 214.0, 164.0];
/// Sand: its light, its middle and its shade; the dark edge of the verdict.
pub(super) const SAND: [V3; 3] = [[250.0, 236.0, 205.0], [214.0, 190.0, 150.0], [150.0, 120.0, 80.0]];
/// A grain by itself on the bare metal: a warmer yellow, or it would only be a speck of light.
pub(super) const GRAIN: V3 = [255.0, 220.0, 146.0];
const SAND_EDGE: V3 = [44.0, 36.0, 40.0];

/// How wide its front edge shows (ring units).
const FACE: f64 = 0.12;
/// How far from the enemy's middle the line it stands on lights up.
const REACH: f64 = 1.7;
/// How high the plate heaves (ring units).
const HIGH: f64 = 0.62;
/// Which light the floor's colours are made for.
const FULL: f64 = 1.12;

/// The camera, worked out for many points at once.
pub(super) struct Eye {
    o: V3,
    x: V3,
    z: V3,
    h: V3,
    f: f64,
    c: P2,
    /// The way a line of sight runs over the floor for every unit it rises, from the floor point `(x, z)`: `(from - p) / up`.
    from: W2,
    up: f64,
}

impl Eye {
    pub(super) fn new(cam: &Cam) -> Eye {
        let at = |x: f64, z: f64, h: f64| cam.to_cam(&[to_world(x, z, h)])[0];
        let o = at(0.0, 0.0, 0.0);
        let d = |p: V3| std::array::from_fn(|c| p[c] - o[c]);
        let q = to_ring(cam.pos[0], cam.pos[2]);
        Eye {
            o,
            x: d(at(1.0, 0.0, 0.0)),
            z: d(at(0.0, 1.0, 0.0)),
            h: d(at(0.0, 0.0, 1.0)),
            f: cam.f,
            c: (cam.cx, cam.cy),
            from: [q.0, q.1],
            up: cam.pos[1].max(1.0),
        }
    }

    pub(super) fn px(&self, p: W2, h: f64) -> P2 {
        let v = |c: usize| self.o[c] + self.x[c] * p[0] + self.z[c] * p[1] + self.h[c] * h;
        let z = v(2).max(0.1);
        (self.c.0 + self.f * v(0) / z, self.c.1 - self.f * v(1) / z)
    }
}

/// How the plate stands at one moment.
struct Bend {
    map: Option<&'static Map>,
    /// Bowed up everywhere between the lines; swinging, up here and down there.
    up: f64,
    swing: f64,
}

impl Bend {
    fn at(run: &Run, t: f64) -> Bend {
        let mut b = Bend {
            map: None,
            up: 0.0,
            swing: 0.0,
        };
        if t >= run.out {
            return b;
        }
        if let Some((f, w, i)) = run.band(t) {
            b.map = Some(f.map());
            let s = &run.bows[i];
            // it shivers, more and more, until it heaves
            if t < s.heave {
                let near = ss(s.heave - 0.75 * run.beat, s.heave, t);
                b.swing = w * (0.016 + 0.05 * near) * dmath::sin(TAU * 7.5 * (t - s.t));
            }
        }
        if let Some((i, age, real)) = run.heaved(t)
            && let Some(f) = super::figure::FIGURES.get(i)
        {
            let k = if real { 1.0 } else { 0.12 };
            // (its figure still, even when the band has closed)
            b.map = Some(f.map());
            let u = age / 0.3;
            if u < 1.0 {
                // up at once, a moment there, down again
                b.up = k * HIGH * dmath::sin(PI * u.sqrt()).max(0.0);
            }
            b.swing += k * 0.17 * dmath::exp(-6.5 * age) * dmath::sin(TAU * 5.0 * (age - 0.24).max(0.0));
        }
        b
    }

    fn still(&self) -> bool {
        self.map.is_none() || (self.up.abs() < 0.004 && self.swing.abs() < 0.002)
    }

    fn high(&self, x: f64, z: f64) -> f64 {
        self.map.map_or(0.0, |m| {
            let s = Map::swing(m.off(x, z));
            self.up * s.abs() + self.swing * s
        })
    }
}

/// What a line of sight meets.
enum Meets {
    /// The top, there and so high.
    Top(f64, f64, f64),
    Front,
    /// The dark under a raised edge.
    Under,
    Floor,
}

/// The first thing the line of sight through the floor point `(x, z)` meets, of a plate that is not flat.
fn sight(eye: &Eye, b: &Bend, x: f64, z: f64) -> Meets {
    const STEPS: usize = 9;
    let v = [(eye.from[0] - x) / eye.up, (eye.from[1] - z) / eye.up];
    let top = 0.03 + b.up * 1.5 + b.swing.abs() * 1.5;
    let on = |x: f64, z: f64| x.abs() <= SIDE && z.abs() <= SIDE;
    let mut last: Option<(f64, f64)> = None;
    for i in 0..=STEPS {
        let h = top * (1.0 - i as f64 / STEPS as f64);
        let (px, pz) = (x + v[0] * h, z + v[1] * h);
        if !on(px, pz) {
            last = None;
            continue;
        }
        let gap = h - b.high(px, pz);
        if gap <= 0.0 {
            let Some((h0, gap0)) = last else {
                // it has come in under the edge
                return if i == 0 || gap > -FACE - top / STEPS as f64 {
                    Meets::Front
                } else {
                    Meets::Under
                };
            };
            let u = gap0 / (gap0 - gap).max(1e-9);
            let h = h0 + (h - h0) * u;
            return Meets::Top(x + v[0] * h, z + v[1] * h, h);
        }
        last = Some((h, gap));
    }
    if on(x, z) { Meets::Top(x, z, 0.0) } else { Meets::Floor }
}

/// Where every pixel of the picture is among the canvas' pixels, plus one (0: not on it).
fn index(c: &CanvasCtx<'_>) -> Vec<u32> {
    let mut at = vec![0u32; W * H];
    for (j, (&x, &y)) in c.xs.iter().zip(c.ys).enumerate() {
        at[y * W + x] = j as u32 + 1;
    }
    at
}

/// A grain's own number at a place of the plate: two of them, 0 to 1, the same whenever it is asked.
fn speck(x: f64, z: f64) -> (f64, f64) {
    const GRAIN: f64 = 0.028;
    let (i, j) = ((x / GRAIN).floor() as i64, (z / GRAIN).floor() as i64);
    let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = (h ^ (h >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    ((h & 0xFFFF) as f64 / 65536.0, ((h >> 16) & 0xFFFF) as f64 / 65536.0)
}

/// A line of sand as it lies: the figure, how much of it is there, and its half width.
struct Line {
    map: &'static Map,
    part: f64,
    half: f64,
}

/// A bald spot where somebody fell on the sand.
struct Bald {
    at: W2,
    r: f64,
}

/// A ball in the metal.
struct Mirror {
    c: P2,
    r: f64,
    col: V3,
    /// How much of it shows: less, the higher the ball is.
    k: f64,
}

/// Whether the band runs through from the enemy to this place: only the line it stands on lights up, not its neighbour.
fn joined(map: &Map, a: W2, b: W2) -> bool {
    [0.35, 0.7].iter().all(|&u| {
        let q = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        map.off(q[0], q[1]).abs() < SAFE + 0.08
    })
}

/// The whole floor.
pub(super) fn paint(run: &Run, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
    let t = c.t;
    let cam = p.camera(c.t);
    let eye = Eye::new(&cam);
    let slide = run.slide(t);
    let bend = Bend::at(run, t);
    let still = bend.still();
    let band = run.band(t).map(|(f, w, _)| (f.map(), SAFE * w));
    let glow = run.glow(t);
    let foe = c.fs[1 - k].p;
    let lines: Vec<Line> = run.sand.now(t).map_or(Vec::new(), |(now, was)| {
        let line = |m: Makes, part: f64| match m {
            Makes::Lines(f) if part > 0.004 => Some(Line {
                map: f.map(),
                part,
                half: f.half(),
            }),
            _ => None,
        };
        [
            line(now.makes, now.filled(t)),
            was.and_then(|w| line(w.makes, w.filled(now.t0) * now.left(t))),
        ]
        .into_iter()
        .flatten()
        .collect()
    });
    let since = run.sand.now(t).map_or(0.0, |l| l.0.t0);
    let bald: Vec<Bald> = run
        .heaves
        .iter()
        .filter(|h| h.how == 0)
        .map(|h| (h.to, h.t + 0.5 * run.beat))
        .filter(|&(_, land)| land >= since && t >= land)
        .map(|(at, land)| Bald {
            at,
            r: 0.62 * ss(0.0, 0.12, t - land),
        })
        .collect();
    let mirrors: Vec<Mirror> = (0..2)
        .filter(|&i| c.fs[i].vis && c.fs[i].scale > 0.5 && !c.fs[i].shattered)
        .map(|i| {
            let st = &c.fs[i];
            let low = eye.px(st.p, -(R + st.lift));
            let r = (eye.px([st.p[0] + 0.5, st.p[1] - 0.5], -(R + st.lift)).0 - low.0) * f64::sqrt(2.0) * R + 6.0;
            Mirror {
                c: low,
                r,
                col: p.col[i],
                k: 1.0 / (1.0 + 0.55 * st.lift.max(0.0)) * (1.0 - ss(1.6, 2.4, st.lift)),
            }
        })
        .collect();
    // the note, running over the metal from the bow
    let note = run
        .bowing(t)
        .map(|(i, _)| (TOUCH, t - run.bows[i].t))
        .map(|(q, age)| (q, age, 1.0 - ss(0.5 * run.beat, 0.8 * run.beat, age)))
        .filter(|n| n.2 > 0.02);
    // and one wave when the verdict is told
    let told = run
        .told
        .zip(run.word.as_ref())
        .map(|(told, w)| (w.at, 9.0 * (t - told)))
        .filter(|w| (0.0..6.5).contains(&w.1));

    let at = index(c);
    let mut sand = vec![0u8; W * H];
    let mut on = vec![false; c.xs.len()];
    let mut light = vec![0.0f32; c.xs.len()];
    for j in 0..c.xs.len() {
        let (gx, gz) = (c.sxp[j], c.szp[j]);
        // the ring's light, in steps
        let l = 0.3 * ic[j][0] + 0.59 * ic[j][1] + 0.11 * ic[j][2];
        let k = (((l / FULL).clamp(0.42, 1.0) * 9.0).round()) / 9.0;
        let hue: V3 = if l > 1e-6 {
            ic[j].map(|v| 0.45 + 0.55 * v / l)
        } else {
            [1.0; 3]
        };
        let shade = |v: V3| -> V3 { std::array::from_fn(|c| v[c] * k * hue[c]) };
        let (x, z, h) = if still {
            let zl = gz - slide;
            let inside = gx.abs() <= SIDE && gz.abs() <= SIDE && zl.abs() <= SIDE;
            if !inside {
                // its front edges, and the shadow under them
                let (dx, dz) = (gx - SIDE, if slide > 0.0 { gz - SIDE } else { zl - SIDE });
                let run = -SIDE..=SIDE + FACE;
                let there = |d: f64| (0.0..FACE).contains(&d);
                let long = run.contains(&zl) && run.contains(&gz);
                if (there(dx) && long) || (there(dz) && run.contains(&gx)) {
                    let lit = there(dz) && dz >= dx;
                    let v = if lit { mix(FRONT, STEEL, 0.55) } else { FRONT };
                    col[j] = shade(if dx.max(dz) < 0.035 { EDGE } else { v });
                } else if (FACE..FACE + 0.26).contains(&dx.max(dz)) && gx >= -SIDE && gz >= -SIDE && zl >= -SIDE {
                    let far = dx.max(dz) - FACE;
                    let k = if far < 0.13 { 0.5 } else { 0.74 };
                    col[j] = col[j].map(|v| v * k);
                } else if slide > 0.0 && (-SIDE - 0.09..-SIDE).contains(&zl) && gx.abs() <= SIDE && gz.abs() <= SIDE {
                    col[j] = col[j].map(|v| v * 0.55);
                }
                continue;
            }
            (gx, zl, 0.0)
        } else {
            match sight(&eye, &bend, gx, gz) {
                Meets::Top(x, z, h) => (x, z, h),
                Meets::Front => {
                    col[j] = shade(FRONT);
                    continue;
                }
                Meets::Under => {
                    col[j] = shade([26.0, 32.0, 44.0]);
                    continue;
                }
                Meets::Floor => {
                    let d = (gx - SIDE).max(gz - SIDE);
                    if (0.0..FACE).contains(&d) && gx >= -SIDE && gz >= -SIDE {
                        col[j] = shade(FRONT);
                    } else if (FACE..FACE + 0.2).contains(&d) && gx >= -SIDE && gz >= -SIDE {
                        col[j] = col[j].map(|v| v * 0.6);
                    }
                    continue;
                }
            }
        };
        on[j] = true;
        light[j] = k as f32;
        // how it leans, towards the light (which comes from the left) or away from it
        let (lean, across) = if still {
            (0.0, 0.0)
        } else {
            const D: f64 = 0.09;
            (
                (bend.high(x + D, z) - bend.high(x - D, z)) / (2.0 * D),
                (bend.high(x, z + D) - bend.high(x, z - D)) / (2.0 * D),
            )
        };
        // the light that lies on polished metal: two broad stripes and a narrow one, which slide as the plate moves
        let g = 0.99 * x - 0.14 * z + 1.7 * lean + 0.9 * across + 0.1 * (t - run.t0);
        let s = g.rem_euclid(3.3);
        let stripe = (0.25..1.15).contains(&s) || (1.4..1.56).contains(&s);
        let mut v = f64::from(u8::from(stripe)) + 2.0 * lean - 0.5 * across.abs() + 1.7 * h;
        if let Some((q, r)) = told
            && (r - 0.3..r).contains(&dmath::hypot(x - q[0], z - q[1]))
        {
            v += 1.2;
        }
        if let Some((q, age, a)) = note {
            let d = dmath::hypot(x - q[0], z - q[1]);
            if d < 13.0 * age && (d * 0.95 - 5.0 * age).rem_euclid(1.0) < 0.2 {
                v += a;
            }
        }
        let mut m = if v < -0.45 {
            DARK
        } else if v < 0.6 {
            STEEL
        } else if v < 1.6 {
            PALE
        } else {
            HEAVED
        };
        let rim = SIDE - x.abs().max(z.abs());
        let hole = dmath::hypot(x.abs() - 2.78, z.abs() - 2.78);
        if rim < 0.055 {
            m = EDGE;
        } else if rim < 0.1 {
            m = DARK;
        } else if hole < 0.12 {
            m = RIM;
        } else if hole < 0.17 {
            m = EDGE;
        }
        let mut lit = false;
        if let Some((map, half)) = band {
            let off = map.off(x, z).abs();
            if off < half && rim >= 0.055 {
                let near = dmath::hypot(gx - foe[0], gz - foe[1]);
                m = if off > half - 0.045 {
                    if near < REACH * glow && joined(map, foe, [gx, gz]) {
                        LIT_RIM
                    } else {
                        RIM
                    }
                } else if near < REACH * glow && joined(map, foe, [gx, gz]) {
                    lit = true;
                    if near < REACH * glow - 0.24 { LIT } else { LIT_LOW }
                } else {
                    BAND
                };
            }
        }
        let (px, py) = (c.xs[j] as f64 + 0.5, c.ys[j] as f64 + 0.5);
        for b in &mirrors {
            let (dx, dy) = (px - b.c.0, py - b.c.1);
            let d2 = dx * dx + dy * dy;
            if d2 < b.r * b.r {
                // (dull: a dark ball with a little of its colour, three steps)
                let d = d2.sqrt() / b.r;
                let dark = b.col.map(|v| 0.42 * v + 14.0);
                m = mix(
                    m,
                    dark,
                    b.k * if d > 0.86 {
                        0.36
                    } else if dy > 0.3 * b.r {
                        0.2
                    } else {
                        0.3
                    },
                );
            }
        }
        col[j] = if lit { m.map(|v| v * k.max(0.94)) } else { shade(m) };
        if lit {
            light[j] = light[j].max(0.94);
        }
        // the sand that lies in its lines
        for l in &lines {
            let off = l.map.off(x, z).abs();
            if off > l.half * 1.2 {
                continue;
            }
            let (a, b) = speck(x, z);
            let mut part = l.part;
            let mut wide = l.half * (0.86 + 0.34 * b);
            for q in &bald {
                let d = dmath::hypot(x - q.at[0], z - q.at[1]);
                if d < q.r {
                    part = 0.0;
                } else if d < q.r + 0.14 {
                    wide *= 1.6;
                }
            }
            if off < wide && a < part {
                sand[c.ys[j] * W + c.xs[j]] = 1 + (b * 3.0) as u8;
            }
        }
    }
    loose(run, t, &eye, slide, &at, &mut sand, col, &on);
    heap(&at, &sand, col, &on, &light);
    verdict(run, t, &eye, slide, &at, &sand, col, &on, &light);
}

/// The grains that are on their way, or lie about: those on the metal into the sand's map, those in the air straight on to
/// the picture, over their shadows.
#[allow(clippy::too_many_arguments)]
fn loose(run: &Run, t: f64, eye: &Eye, slide: f64, at: &[u32], sand: &mut [u8], col: &mut [V3], on: &[bool]) {
    let Some((leg, _)) = run.sand.now(t) else { return };
    let thrown = matches!(leg.way, Way::Thrown(_));
    let spot = |q: P2| -> Option<usize> {
        let (x, y) = (q.0.floor(), q.1.floor());
        (x >= 0.0 && y >= 0.0 && x < W as f64 && y < H as f64).then_some(y as usize * W + x as usize)
    };
    let floor = |i: usize| (at[i] as usize).checked_sub(1).filter(|&j| on[j]);
    let mut air: Vec<(usize, usize)> = Vec::new();
    for i in 0..GRAINS {
        let g = leg.at(i, t);
        if (g.there && (leg.makes == Makes::Word || leg.makes != Makes::Mess && !stray(i)))
            || (thrown && !g.there && g.h > 0.12)
        {
            continue;
        }
        let p = [g.p[0], g.p[1] + slide];
        if p[1].abs() > SIDE - 0.05 {
            continue;
        }
        let Some(low) = spot(eye.px(p, 0.0)) else { continue };
        let Some(j) = floor(low) else { continue };
        if g.h < 0.03 {
            sand[low] = 1 + (i % 3) as u8;
            // (some are bigger than others)
            if i.is_multiple_of(2) && (low + 1) % W != 0 && floor(low + 1).is_some() {
                sand[low + 1] = 1 + (i % 2) as u8;
            }
            continue;
        }
        col[j] = col[j].map(|v| v * 0.72);
        if let Some(up) = spot(eye.px(p, g.h)) {
            air.push((up, i));
        }
    }
    for (up, i) in air {
        let tone = if i.is_multiple_of(3) { SAND[1] } else { GRAIN };
        for q in [Some(up), i.is_multiple_of(2).then_some(up + 1)].into_iter().flatten() {
            if let Some(j) = at.get(q).and_then(|&a| (a as usize).checked_sub(1)) {
                col[j] = tone;
            }
        }
    }
}

/// The sand that lies: lit from the top left like a little wall, light on its upper side and dark along its foot, with a
/// thin shadow under it.
fn heap(at: &[u32], sand: &[u8], col: &mut [V3], on: &[bool], light: &[f32]) {
    for y in 1..H - 1 {
        for x in 1..W - 1 {
            let i = y * W + x;
            let Some(j) = (at[i] as usize).checked_sub(1).filter(|&j| on[j]) else {
                continue;
            };
            let s = sand[i];
            if s == 0 {
                if sand[i - W] > 0 || sand[i - W - 1] > 0 {
                    col[j] = col[j].map(|v| v * 0.6);
                }
                continue;
            }
            let (over, under) = (sand[i - W] == 0, sand[i + W] == 0);
            let alone = over && under;
            let v = if alone {
                GRAIN
            } else if under {
                SAND[2]
            } else if over {
                SAND[0]
            } else {
                match s {
                    1 => SAND[0],
                    2 => mix(SAND[0], SAND[1], 0.45),
                    _ => SAND[1],
                }
            };
            let k = 0.35 + 0.65 * f64::from(light[j]).min(1.0);
            col[j] = v.map(|c| c * k);
        }
    }
}

/// Grains thrown up round a place, `age` seconds ago: they fly out, fall, and lie there.
pub(super) fn spray(eye: &Eye, arr: &mut Img<f32>, at: W2, age: f64, n: usize, force: f64, seed: u64) {
    const FALL: f64 = 24.0;
    if age < 0.0 {
        return;
    }
    for i in 0..n {
        let s = seed + 13 * i as u64;
        let a = (i as f64 + rnd(s, 1)) / n as f64 * TAU;
        let out = force * (0.5 + 1.1 * rnd(s, 2));
        let up = force * (1.3 + 1.7 * rnd(s, 3));
        let u = age.min(2.0 * up / FALL);
        let r = 0.3 + 0.2 * rnd(s, 4) + out * u;
        let q = [at[0] + r * dmath::cos(a), at[1] + r * dmath::sin(a)];
        if q[0].abs() > SIDE || q[1].abs() > SIDE {
            continue;
        }
        let h = up * u - 0.5 * FALL * u * u;
        let (low, c) = (eye.px(q, 0.0), eye.px(q, h.max(0.0)));
        let (x, y) = (c.0.floor() as i64, c.1.floor() as i64);
        if h > 0.05 {
            dim(arr, low.0.floor() as i64, low.1.floor() as i64, 0.7);
        }
        for d in 0..=i64::from(!i.is_multiple_of(3)) {
            put(arr, x + d, y, if i.is_multiple_of(4) { SAND[0] } else { GRAIN }, 1.0);
            put(arr, x + d, y + 1, SAND[2], 0.75);
        }
    }
}

/// The word: every letter fills up as its sand comes in, and gets its dark edge.
#[allow(clippy::too_many_arguments)]
fn verdict(
    run: &Run,
    t: f64,
    eye: &Eye,
    slide: f64,
    at: &[u32],
    sand: &[u8],
    col: &mut [V3],
    on: &[bool],
    light: &[f32],
) {
    let (Some(w), Some((leg, _))) = (&run.word, run.sand.now(t)) else {
        return;
    };
    if leg.makes != Makes::Word {
        return;
    }
    let c = eye.px([w.at[0], w.at[1] + slide], 0.0);
    let (x0, y0) = (c.0.round() as i64, c.1.round() as i64);
    // the metal under it is swept clean first: a dark lane, from the first letter on
    let (half, h) = (w.wide / 2 + 9, 7 * DOT / 2 + 8);
    let front = x0 - half + (2.0 * half as f64 * leg.lane(t)).round() as i64;
    let mut ink = vec![0u8; W * H];
    for &(x, y, l) in &w.cells {
        let part = leg.letter(l as f64 / w.n as f64, t);
        if part <= 0.0 {
            continue;
        }
        let hop = run.letter_up(l, t);
        for dy in 0..DOT {
            for dx in 0..DOT {
                let (gx, gy) = (x + dx, y + dy);
                let s = ((gx + 400) * 1021 + gy + 400) as u64;
                if rnd(s, 5) >= part {
                    continue;
                }
                let (px, py) = (x0 + gx, y0 + gy - hop);
                if px > 1 && py > 1 && px < W as i64 - 2 && py < H as i64 - 2 {
                    ink[py as usize * W + px as usize] = 1;
                }
            }
        }
    }
    let (left, right) = ((x0 - half).max(2), (x0 + half).min(W as i64 - 3));
    for y in (y0 - h).max(2)..=(y0 + h).min(H as i64 - 3) {
        for x in left..=right {
            let i = y as usize * W + x as usize;
            let Some(j) = (at[i] as usize).checked_sub(1).filter(|&j| on[j]) else {
                continue;
            };
            let k = 0.55 + 0.45 * f64::from(light[j]).min(1.0);
            if ink[i] > 0 {
                let v = if ink[i + W] == 0 {
                    SAND[1]
                } else {
                    mix(SAND[0], CREAM, 0.4)
                };
                col[j] = v.map(|c| c * k);
            } else {
                let near = [i - 1, i + 1, i - W, i + W, i - W - 1, i - W + 1, i + W - 1, i + W + 1];
                if near.iter().any(|&q| ink[q] > 0) || ink[i - 2 * W] > 0 {
                    col[j] = SAND_EDGE.map(|c| c * k);
                    continue;
                }
                // (its ends are round, also the one that is under way)
                let end = (x - (x0 - half)).min(front - x);
                let round = (h - 1 - end).max(0);
                let tall = (((h * h - round * round).max(0)) as f64).sqrt() as i64;
                let up = (y - y0).abs();
                if end >= 0 && up <= tall && sand[i] == 0 {
                    let rim = up >= tall - 1 || end < 1;
                    let v = if rim { RIM } else { BAND };
                    col[j] = v.map(|c| c * f64::from(light[j]));
                }
            }
        }
    }
}
