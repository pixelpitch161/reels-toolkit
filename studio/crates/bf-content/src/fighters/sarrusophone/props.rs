//! What SARRUSOPHONE leaves lying about, and the things its scenes are drawn with: three-toed prints and the dust of
//! its stomps, tail bones knocked off and picked up again, its skull when it has come loose, the rope it bites, the
//! whoosh of its tail, a comic word now and then. Everything is worked out from the fight's events once and drawn for
//! any moment.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::layer_blend;
use bf_picture::scene::R_BALL as R;

use super::canvas::{Canvas, Rgb, mix};
use super::rig::{self, BONE, OUT, SKIN};
use super::track::{Track, W2, way};

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
pub(super) mod vfx;

/// The dust of the floor: lit, in shade.
const DUST: [Rgb; 2] = [[206, 196, 226], [160, 146, 192]];
/// The light on a print's lip.
const LIP: V3 = [214.0, 224.0, 178.0];
/// Seconds: a stomp's dust, a print's life, a bone's flight off the tail and back onto it.
const PUFF: f64 = 0.38;
const PRINT: f64 = 3.2;
const FLY: f64 = 0.45;
const BACK: f64 = 0.22;
/// How far the fight stretches a rope it bites (`bf_sim::brain::sarrus`).
const STRETCH: f64 = 0.8;

/// Something drawn already, to be laid among the balls: at depth `z`, `a` of it.
pub(super) struct Prop {
    pub cv: Canvas,
    pub z: f64,
    pub a: f64,
}

impl Prop {
    /// Solid.
    pub fn new(cv: Canvas, z: f64) -> Prop {
        Prop { cv, z, a: 1.0 }
    }
}

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}

pub(super) fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A colour as the picture's lights take it.
pub(super) fn v3(c: Rgb) -> V3 {
    c.map(f64::from)
}

/// The `n`th random number of `seed`, 0 to 1.
pub(super) fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
}

/// A seed from a moment.
pub(super) fn seed(t: f64) -> u64 {
    (t * 1000.0).max(0.0) as u64 + 11
}

/// A point of the floor's plane at height `h` on the screen.
pub(super) fn screen(cam: &Cam, q: W2, h: f64) -> (f64, f64) {
    vfx::at(cam, q[0], q[1], h).s
}

/// A patch of the floor, as a screen polygon.
pub(super) fn floor_poly(cam: &Cam, pts: &[W2]) -> Vec<(f64, f64)> {
    pts.iter().map(|&q| screen(cam, q, 0.0)).collect()
}

/// A round patch of the floor.
pub(super) fn floor_disc(cam: &Cam, c: W2, r: f64) -> Vec<(f64, f64)> {
    let pts: Vec<W2> = (0..18)
        .map(|i| {
            let a = TAU * f64::from(i) / 18.0;
            [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)]
        })
        .collect();
    floor_poly(cam, &pts)
}

// ------------------------------------------------------------------ drawing

/// A dog's idea of a bone round `c`: `half` px long each way, turned `rot`, `s` times its thickness.
pub(super) fn dog_bone(cv: &mut Canvas, c: (f64, f64), half: f64, rot: f64, s: f64) {
    let (sn, cs) = (dmath::sin(rot), dmath::cos(rot));
    let end = |e: f64, w: f64| (c.0 + cs * half * e - sn * w, c.1 + sn * half * e + cs * w);
    let (r, k, w) = (1.7 * s, 2.1 * s, 1.8 * s);
    let knobs = [end(-1.0, -w), end(-1.0, w), end(1.0, -w), end(1.0, w)];
    for q in knobs {
        cv.disc(q, k + 1.0, OUT);
    }
    cv.rod(end(-1.0, 0.0), end(1.0, 0.0), r, r, 0.0, BONE, OUT);
    for q in knobs {
        cv.disc(q, k, BONE[1]);
        cv.disc((q.0 - 0.4, q.1 - 0.7), k * 0.6, BONE[0]);
    }
}

/// A puff of dust round `c`, `r` px, `u` through its life: it breaks up from inside.
pub(super) fn puff(cv: &mut Canvas, c: (f64, f64), r: f64, u: f64, tone: [Rgb; 2]) {
    let gone = ((u - 0.45) / 0.55).clamp(0.0, 1.0);
    let m = r.ceil() as i32 + 1;
    let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
    for y in cy - m..=cy + m {
        for x in cx - m..=cx + m {
            let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
            if dx * dx + dy * dy > r * r {
                continue;
            }
            // holes that grow, in a pattern that belongs to the screen
            let hole = f64::from((x * 5 + y * 3).rem_euclid(8)) / 8.0;
            if hole < gone {
                continue;
            }
            cv.put(x, y, if dx + dy * 1.6 > r * 0.25 { tone[1] } else { tone[0] });
        }
    }
}

/// A star of `n` points round `c`, in `col` with an outline.
pub(super) fn star(cv: &mut Canvas, c: (f64, f64), r: f64, n: usize, rot: f64, col: Rgb) {
    let pts: Vec<(f64, f64)> = (0..2 * n)
        .map(|i| {
            let a = rot + PI * i as f64 / n as f64;
            let r = if i % 2 == 0 { r } else { r * 0.42 };
            (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a))
        })
        .collect();
    cv.poly(&pts, col, Some(OUT));
}

/// A comic word round `c`, `sc` px a dot of the font, from `top` to `low` in colour, leaning `slant`; it stays on the
/// screen.
pub(crate) fn word(c: (f64, f64), s: &str, sc: i32, top: Rgb, low: Rgb, slant: f64) -> Canvas {
    let n = s.chars().count() as i32;
    let (w, h) = ((6 * n - 1) * sc, 7 * sc);
    let (hw, hh) = (f64::from(w) / 2.0 + 6.0, f64::from(h) / 2.0 + 5.0);
    // (a word wider than the screen stands in its middle)
    let room = (360.0 - hw - 4.0).max(180.0);
    let c = (c.0.clamp(360.0 - room, room), c.1.clamp(hh + 60.0, 640.0 - hh));
    let mut cv = Canvas::round(c, hw as i32 + 8, hh as i32 + 6);
    let (x0, y0) = (c.0 - f64::from(w) / 2.0, c.1 - f64::from(h) / 2.0);
    let mut dots = Vec::new();
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = font::glyph(ch) else { continue };
        // each letter hops a little off the line
        let hop = if i % 2 == 0 { -0.5 } else { 0.5 };
        for (gy, row) in g.iter().enumerate() {
            for (gx, on) in row.iter().enumerate() {
                if *on {
                    let lean = (3.0 - gy as f64) * slant * f64::from(sc);
                    let x = x0 + f64::from((i as i32 * 6 + gx as i32) * sc) + lean;
                    let y = y0 + f64::from(gy as i32 * sc) + hop;
                    dots.push((x.round() as i32, y.round() as i32, gy));
                }
            }
        }
    }
    for (grow, col) in [(2, OUT), (1, [255, 255, 250])] {
        for &(x, y, _) in &dots {
            for dy in -grow..sc + grow {
                for dx in -grow..sc + grow {
                    cv.put(x + dx, y + dy, col);
                }
            }
        }
    }
    for &(x, y, gy) in &dots {
        for dy in 0..sc {
            for dx in 0..sc {
                cv.put(x + dx, y + dy, mix(top, low, gy as f64 / 6.0));
            }
        }
    }
    cv
}

/// A word that slams in at `t0` and is gone `life` later: its canvas now, over everything.
#[allow(clippy::too_many_arguments)]
pub(super) fn slam(c: (f64, f64), s: &str, sc: i32, top: Rgb, low: Rgb, t: f64, t0: f64, life: f64) -> Option<Prop> {
    let a = t - t0;
    if !(0.0..life).contains(&a) {
        return None;
    }
    let fits = (6 * s.chars().count() as i32 - 1) * (sc + 1) < 340;
    let big = if a < 0.05 && fits { sc + 1 } else { sc };
    let up = 5.0 * ease(a / life);
    let cv = word((c.0, c.1 - up), s, big, top, low, 0.2);
    let gone = ((a - 0.75 * life) / (0.25 * life)).clamp(0.0, 1.0);
    Some(Prop {
        cv,
        z: 0.5,
        a: 1.0 - gone,
    })
}

/// A print of its left (`side` 1) or right foot on the floor at `q`, pointing `a`: three toes and a heel.
fn print(cam: &Cam, q: W2, a: f64, k: f64) -> Vec<Vec<(f64, f64)>> {
    let f = [dmath::cos(a), dmath::sin(a)];
    let l = [-f[1], f[0]];
    let at = |x: f64, y: f64| -> W2 { [q[0] + (f[0] * x + l[0] * y) * k, q[1] + (f[1] * x + l[1] * y) * k] };
    let mut out = vec![floor_poly(
        cam,
        &[
            at(-0.13, 0.0),
            at(-0.06, 0.10),
            at(0.05, 0.11),
            at(0.10, 0.0),
            at(0.05, -0.11),
            at(-0.06, -0.10),
        ],
    )];
    for turn in [-0.62, 0.0, 0.62] {
        let (c, s) = (dmath::cos(turn), dmath::sin(turn));
        let toe = |x: f64, y: f64| at(0.02 + x * c - y * s, x * s + y * c);
        out.push(floor_poly(
            cam,
            &[
                toe(0.08, 0.05),
                toe(0.24, 0.055),
                toe(0.38, 0.0),
                toe(0.24, -0.055),
                toe(0.08, -0.05),
            ],
        ));
    }
    out
}

// ------------------------------------------------------------------ the standard attack's

/// A tail bone knocked off: when, from where, to where, when it was picked up, and when it is gone.
#[derive(Clone, Copy, Debug)]
struct Drop {
    id: i64,
    t0: f64,
    from: W2,
    to: W2,
    taken: Option<f64>,
}

/// Its skull, loose: when and from where it flew, where it lies from when, when the body has it again, its snaps.
#[derive(Clone, Debug)]
struct Skull {
    t0: f64,
    from: W2,
    at: W2,
    t1: f64,
    on: f64,
    snaps: Vec<(f64, bool)>,
}

/// A rope in its teeth: where, the way into the ring, from when until when.
#[derive(Clone, Copy, Debug)]
struct Rope {
    at: W2,
    n: W2,
    t0: f64,
    t1: f64,
}

/// Teeth meeting something, or a tail.
#[derive(Clone, Copy, Debug)]
struct Smack {
    t: f64,
    at: W2,
    big: f64,
}

/// Everything of the standard attack that is not its body.
#[derive(Clone, Debug, Default)]
pub(super) struct Props {
    drops: Vec<Drop>,
    skulls: Vec<Skull>,
    ropes: Vec<Rope>,
    smacks: Vec<Smack>,
    /// When it was twanged.
    beat: f64,
}

impl Props {
    pub fn read(p: &PictureCtx, k: usize) -> Props {
        let mut s = Props {
            beat: p.show.grid.beat,
            ..Props::default()
        };
        let mine = |e: &&Event| e.who() == Some(k) && e.t <= p.t_ko;
        for e in p.rec.events.iter().filter(mine) {
            let t = e.t;
            match e.kind.as_str() {
                "sx_drop" => s.drops.push(Drop {
                    id: e.i(3),
                    t0: t,
                    from: [e.f(4), e.f(5)],
                    to: [e.f(6), e.f(7)],
                    taken: None,
                }),
                "sx_take" => {
                    if let Some(d) = s.drops.iter_mut().find(|d| d.id == e.i(3)) {
                        d.taken = Some(t);
                    }
                }
                "sx_skull_off" => s.skulls.push(Skull {
                    t0: t,
                    from: [e.f(3), e.f(4)],
                    at: [e.f(5), e.f(6)],
                    t1: e.f(7),
                    on: e.f(8),
                    snaps: Vec::new(),
                }),
                "sx_skull_snap" => {
                    if let Some(q) = s.skulls.last_mut() {
                        q.snaps.push((t, e.i(5) != 0));
                    }
                }
                "sx_rope" => s.ropes.push(Rope {
                    at: [e.f(3), e.f(4)],
                    n: [e.f(5), e.f(6)],
                    t0: t,
                    t1: e.f(7),
                }),
                "sx_break" => {
                    if let Some(r) = s.ropes.last_mut() {
                        r.t1 = r.t1.min(t);
                    }
                }
                "sx_chomp" if e.i(3) == 1 || e.i(3) == 3 => s.smacks.push(Smack {
                    t,
                    at: [e.f(4), e.f(5)],
                    big: 1.0,
                }),
                "sx_swat" if e.i(3) != 0 => s.smacks.push(Smack {
                    t,
                    at: [e.f(4), e.f(5)],
                    big: 0.7 + 0.08 * e.i(6) as f64,
                }),
                "sx_ram" => s.smacks.push(Smack {
                    t,
                    at: [e.f(3), e.f(4)],
                    big: 1.0,
                }),
                _ => {}
            }
        }
        s
    }

    /// Its prints on the floor, and the shadows of what flies.
    pub fn floor(&self, cam: &Cam, tr: &Track, t: f64, arr: &mut Img<f32>) {
        for &(ts, q, a) in tr.stomps.iter().filter(|s| t >= s.0 && t < s.0 + PRINT) {
            let u = (t - ts) / PRINT;
            let polys = print(cam, q, a, 1.0);
            // the light on the near lip of the hollow, so that a print shows on a black floor too
            let lip: Vec<Vec<(f64, f64)>> = polys
                .iter()
                .map(|p| p.iter().map(|&(x, y)| (x + 0.8, y + 1.4)).collect())
                .collect();
            layer_blend(arr, &lip, LIP, 0.62 * (1.0 - u * u), None);
            layer_blend(arr, &polys, [24.0, 14.0, 30.0], 0.5 * (1.0 - u * u), None);
        }
        for d in &self.drops {
            let u = (t - d.t0) / FLY;
            if u < 0.0 || d.taken.is_some_and(|x| t >= x) || self.lost(d, t) {
                continue;
            }
            let q = lerp2(d.from, d.to, u.min(1.0));
            layer_blend(
                arr,
                &[floor_disc(cam, [q[0] + 0.03, q[1] + 0.03], 0.22)],
                [10.0, 6.0, 16.0],
                0.32,
                None,
            );
        }
        for s in &self.skulls {
            if t >= s.t0 && t < s.on {
                let q = lerp2(s.from, s.at, ((t - s.t0) / (s.t1 - s.t0)).min(1.0));
                layer_blend(arr, &[floor_disc(cam, q, 0.5)], [10.0, 6.0, 16.0], 0.35, None);
            }
        }
    }

    /// Whether a bone nobody picked up is gone.
    fn lost(&self, d: &Drop, t: f64) -> bool {
        // (`LIE` beats, as the fight counts it; it blinks before it goes)
        let left = d.t0 + 8.0 * self.beat - t;
        left < 0.0 || left < 1.0 && (left * 10.0) as i64 % 2 == 0
    }

    pub fn items(&self, p: &PictureCtx, k: usize, tr: &Track, f: &FrameCtx<'_>) -> Vec<Prop> {
        let (t, cam) = (f.t, f.cam);
        let mut out = Vec::new();
        let ppu = |q: W2, h: f64| vfx::at(cam, q[0], q[1], h);
        // the dust of a stomp
        for &(ts, q, _) in tr.stomps.iter().filter(|s| t >= s.0 && t < s.0 + PUFF) {
            let u = (t - ts) / PUFF;
            let mut cv = Canvas::round(screen(cam, q, 0.1), 40, 34);
            for i in 0..7 {
                let r = |n: u64| rnd(seed(ts) + i, n);
                let a = TAU * (i as f64 + 0.6 * r(0)) / 7.0;
                let d = 0.16 + (0.34 + 0.2 * r(1)) * (1.0 - (1.0 - u) * (1.0 - u));
                let at = [q[0] + d * dmath::cos(a), q[1] + d * dmath::sin(a)];
                let c = screen(cam, at, 0.05 + 0.18 * u);
                puff(&mut cv, c, (2.0 + 3.6 * r(2)) * (1.0 - 0.45 * u), u, DUST);
            }
            out.push(Prop::new(cv, ppu(q, 0.0).z + 0.05));
        }
        for d in &self.drops {
            if t < d.t0 || t >= p.t_hs {
                continue;
            }
            let dir = if d.id % 2 == 0 { 1.0 } else { -1.0 };
            if let Some(tk) = d.taken
                && t >= tk
            {
                // back to the tail it goes
                let u = (t - tk) / BACK;
                if u < 1.0 {
                    let m = tr.at(t);
                    let me = f.fs[k].p;
                    let back = m.map_or([0.0; 2], |m| way(m.tail[0]));
                    let to = [me[0] + back[0] * 1.3, me[1] + back[1] * 1.3];
                    let q = lerp2(d.to, to, ease(u));
                    let h = lerp(0.1, R + 1.2, ease(u)) + 0.5 * dmath::sin(PI * u);
                    let at = ppu(q, h);
                    let mut cv = Canvas::round(at.s, 14, 14);
                    dog_bone(&mut cv, at.s, 5.5, 0.6 + dir * 9.0 * u, 1.0);
                    out.push(Prop::new(cv, at.z - 0.2));
                }
                continue;
            }
            if self.lost(d, t) {
                continue;
            }
            let u = ((t - d.t0) / FLY).min(1.0);
            let q = lerp2(d.from, d.to, u);
            // it bounces once
            let hop = if u < 0.72 {
                let v = u / 0.72;
                lerp(1.5, 0.08, v) + 1.1 * 4.0 * v * (1.0 - v)
            } else {
                let v = (u - 0.72) / 0.28;
                0.08 + 0.3 * 4.0 * v * (1.0 - v)
            };
            let at = ppu(q, hop);
            let mut cv = Canvas::round(at.s, 14, 14);
            let flat = 0.35 * dir;
            dog_bone(&mut cv, at.s, 5.5, flat + dir * 11.0 * (1.0 - u), 1.0);
            out.push(Prop::new(cv, at.z));
        }
        for s in &self.skulls {
            if t < s.t0 || t >= s.on || t >= p.t_hs {
                continue;
            }
            let sc = rig_scale(cam, s.at);
            let foe = f.fs[1 - k].p;
            // it looks at the enemy
            let to = [foe[0] - s.at[0], foe[1] - s.at[1]];
            let yaw = if to[0] * super::track::U[0] + to[1] * super::track::U[1] >= 0.0 {
                0.25
            } else {
                PI - 0.25
            };
            let (q, h, pitch, jaw) = if t < s.t1 {
                let u = (t - s.t0) / (s.t1 - s.t0);
                let h = lerp(2.2, 0.32, u) + 1.4 * 4.0 * u * (1.0 - u);
                (lerp2(s.from, s.at, u), h, TAU * 1.5 * (1.0 - u) + 0.05, 40.0)
            } else {
                // it opens slowly and shuts at once
                let next = s.snaps.iter().find(|x| x.0 > t).map(|x| x.0 - t);
                let last = s.snaps.iter().rev().find(|x| x.0 <= t).map(|x| t - x.0);
                let mut jaw = 10.0;
                let mut h = 0.32;
                if let Some(n) = next.filter(|n| *n < 0.24) {
                    jaw = 10.0 + 60.0 * (1.0 - n / 0.24);
                }
                if let Some(l) = last.filter(|l| *l < 0.16) {
                    jaw = 0.0;
                    h += 0.4 * 4.0 * (l / 0.16) * (1.0 - l / 0.16);
                }
                (s.at, h, -0.06, jaw)
            };
            let at = ppu(q, h);
            // drawn round the middle of the skull, which is a stretch in front of its joint
            let half = 0.52 * rig::P * sc;
            let (cy, sy) = (dmath::cos(yaw), dmath::sin(pitch));
            let c = (at.s.0 - half * cy * dmath::cos(pitch), at.s.1 + half * sy * 0.8);
            let mut cv = Canvas::round(at.s, 52, 48);
            rig::draw_skull(&mut cv, c, sc, yaw, pitch, jaw, 0.0);
            out.push(Prop::new(cv, at.z - 0.1));
        }
        for s in self.smacks.iter().filter(|s| t >= s.t && t < s.t + 0.10) {
            let u = (t - s.t) / 0.10;
            let c = screen(cam, s.at, R + 0.35);
            let mut cv = Canvas::round(c, 40, 40);
            let r = (13.0 + 9.0 * u) * s.big;
            let col = if u < 0.5 { [255, 255, 250] } else { [255, 224, 150] };
            star(&mut cv, c, r, 7, rnd(seed(s.t), 1) * TAU, col);
            out.push(Prop {
                cv,
                z: ppu(s.at, R).z - 0.35,
                a: 1.0 - 0.4 * u,
            });
        }
        out
    }

    /// The whoosh of its tail as it comes round.
    pub fn whoosh(&self, tr: &Track, f: &FrameCtx<'_>, k: usize, arr: &mut Img<f32>, depth: &Img<f32>) {
        let t = f.t;
        if !tr.spins.iter().any(|s| t >= s.0 + 0.05 && t < s.1) {
            return;
        }
        let me = f.fs[k].p;
        let steps = 9;
        let mut edge: Vec<[(f64, f64); 2]> = Vec::new();
        for i in 0..=steps {
            let Some(m) = tr.at(t - 0.013 * f64::from(i)) else {
                return;
            };
            let n = (m.bones.round() as usize).clamp(1, 8);
            let w = way(m.tail[n - 1]);
            let long = 0.72 + 0.19 * m.bones + 0.1;
            let at = |r: f64| screen(f.cam, [me[0] + w[0] * r, me[1] + w[1] * r], R + 0.75);
            edge.push([at(long * 0.62), at(long)]);
        }
        let z = vfx::at(f.cam, me[0], me[1], R).z - 0.1;
        for (i, w) in edge.windows(2).enumerate() {
            let a = 0.55 * (1.0 - i as f64 / f64::from(steps));
            let mid = |q: [(f64, f64); 2]| ((q[0].0 + q[1].0) / 2.0, (q[0].1 + q[1].1) / 2.0);
            vfx::poly(
                arr,
                depth,
                &[w[0][0], w[0][1], w[1][1], w[1][0]],
                z,
                v3(BONE[1]),
                a * 0.6,
            );
            vfx::poly(
                arr,
                depth,
                &[mid(w[0]), w[0][1], w[1][1], mid(w[1])],
                z,
                [255.0, 255.0, 250.0],
                a,
            );
        }
    }

    /// The rope in its teeth: pulled into the ring, then let go.
    pub fn rope(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        for r in self.ropes.iter().filter(|r| t >= r.t0 && t < r.t1 + 0.9) {
            let (a, b) = p.side_ends(s);
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            if mid[0] * r.n[0] + mid[1] * r.n[1] > -0.5 {
                continue;
            }
            let ab = [b[0] - a[0], b[1] - a[1]];
            let l2 = ab[0] * ab[0] + ab[1] * ab[1];
            let uc = (((r.at[0] - a[0]) * ab[0] + (r.at[1] - a[1]) * ab[1]) / l2).clamp(0.06, 0.94);
            let near = (1.0 - 0.7 * (y - 0.85).abs()).max(0.2);
            let v = ((t - r.t0) / (r.t1 - r.t0)).clamp(0.0, 1.0);
            let pull = if t < r.t1 {
                STRETCH * (v + 0.10 * dmath::sin(v * 3.0 * TAU))
            } else {
                let a = t - r.t1;
                STRETCH * 0.8 * dmath::exp(-a / 0.2) * dmath::cos(TAU * 6.0 * a)
            };
            for (d, &x) in disp.iter_mut().zip(u) {
                let w = if x < uc { x / uc } else { (1.0 - x) / (1.0 - uc) };
                *d -= pull * near * w;
            }
        }
    }
}

/// The rig's scale for a creature of its size that stands at `q`.
pub(super) fn rig_scale(cam: &Cam, q: W2) -> f64 {
    R * vfx::at(cam, q[0], q[1], R).ppu / super::look::RP
}

/// The colour of its living back, for the words and lights of its low special.
pub(super) const LIVING: Rgb = SKIN[0];
