//! MIC DROP (`bf_sim::brain::voice::quake`) in the picture, in karaoke neon: the Voice's mic (its own model, drawn
//! big) jumps out of the ball, leaving it empty, flies up over the enemy growing as it goes, and follows it round
//! the ring while a target closes in on the floor under it and the mic's shadow grows; it turns head down and, on
//! the drop, comes down on the enemy head first. MIC DROP! in gold: the picture shakes (the look's camera jolts), gold
//! rings of lifted floor tiles roll out across the whole ring, both balls bounce on the shaking floor (the enemy
//! higher, a gold ring under it each time it lands), and a gold seismograph line scribbles across the bottom of the
//! picture. The mic bounces off, lies on its side, shaking with the floor, then flies home into its ball.
//!
//! Where the mic is before the drop is the picture's: over the enemy wherever it is (the engine drops it there).
//! Its light on the floor (the target, the rings) is light added to whatever floor the arena has.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::light;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::doowop::{burst, fit, word};
use super::{W2, WHITE, mix, rnd, ss, vfx};
use vfx::P2;

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// Beats from the start to the drop; beats after the drop that the enemy lands from each bounce, and the shaking's.
const DROP: f64 = 4.0;
const BOUNCE_AT: [f64; 3] = [0.8, 1.45, 2.0];
const BOUNCE_UP: [f64; 3] = [0.55, 0.36, 0.2];
const SHAKE: f64 = 2.4;
/// Beats from the start to the mic being home.
const END: f64 = 7.75;

// ------------------------------------------------------------------ the picture's

/// Beats the mic takes to fly up over the enemy; when it turns head down; when it starts to fall.
const RISE: f64 = 1.5;
const TURN0: f64 = 1.7;
const TURN1: f64 = 2.6;
const FALL: f64 = 3.3;
/// Beats after the drop that it lies on its side, and that it leaves for home.
const LIE: f64 = 0.55;
const HOME: f64 = DROP + 2.9;
/// The mic's size out of the ball (its model's radius in ball radii), and lying down.
const BIG: f64 = 2.4;
const LYING: f64 = 2.0;
/// The model's half length (its grille's top) and half width, in its own radii.
const HALF_LONG: f64 = 0.97;
const HALF_WIDE: f64 = 0.34;
/// The gap between its grille and the enemy's top while it hovers.
const GAP: f64 = 1.7;
/// How far from the drop it comes to lie, and which way (turned from the Voice's side).
const LIE_OFF: f64 = 1.0;
const LIE_TURN: f64 = 2.2;
/// Seconds: the gold rings' roll across the ring, the gap between them; the word's life; a bounce ring's life.
const ROLL: f64 = 1.15;
const ROLL_GAP: f64 = 0.2;
const WORD_LIFE: f64 = 1.1;
const RING_LIFE: f64 = 0.35;
/// How far the rings roll (past the ropes).
const ROLL_R: f64 = 6.0;
/// The seismograph line: its height on the picture and how far it swings at most, in pixels.
const SEIS_Y: f64 = H as f64 * 0.9;
const SEIS_AMP: f64 = 22.0;

const PINK: V3 = [255.0, 70.0, 200.0];
const GOLD: V3 = [255.0, 210.0, 60.0];
const RED: V3 = [255.0, 60.0, 80.0];

/// The mic's sprites drawn so far, by radius in pixels and roll in steps.
pub(in crate::fighters::voice) type Mics = Arc<Mutex<BTreeMap<(u32, i64), Arc<Img<u8>>>>>;
/// Degrees a roll step is.
const ROLL_STEP: f64 = 4.0;

fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

// ------------------------------------------------------------------ the fight's events

/// One MIC DROP.
#[derive(Clone, Debug)]
pub(super) struct Run {
    /// When it started, the beat, where the Voice stood.
    t0: f64,
    beat: f64,
    from: W2,
    /// The drop: when, where, whether it hurt.
    drop: Option<(f64, W2, bool)>,
    /// The bounces' landings: when, where.
    bounces: Vec<(f64, W2)>,
    end: Option<f64>,
}

/// Reads one event of the Voice's into the runs.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    let t = e.t;
    if e.kind == "vq_start" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            from: [e.f(5), e.f(6)],
            drop: None,
            bounces: Vec::new(),
            end: None,
        });
        return;
    }
    let Some(r) = runs.last_mut() else {
        return;
    };
    if r.end.is_some() {
        return;
    }
    match e.kind.as_str() {
        "vq_drop" => r.drop = Some((t, [e.f(3), e.f(4)], e.i(5) != 0)),
        "vq_bounce" => r.bounces.push((t, [e.f(4), e.f(5)])),
        "vq_end" => r.end = Some(t),
        _ => {}
    }
}

/// Where the mic is, how big (in ball radii), how it is turned (degrees, 0 upright, 180 head down), how high its
/// middle is, and how hard it glows.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mic {
    pub(super) at: W2,
    pub(super) h: f64,
    pub(super) size: f64,
    pub(super) roll: f64,
    pub(super) glow: f64,
}

impl Run {
    /// Beat `b` after the start.
    fn tb(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// Whether it was cut short (the fight ended on it before the mic was home).
    fn cut(&self) -> bool {
        self.end.is_some_and(|te| te < self.tb(END) - 0.02)
    }

    /// Whether the mic is out of its ball at `t`.
    pub(super) fn out(&self, t: f64) -> bool {
        t >= self.t0 && t < self.end.unwrap_or(self.tb(END)).min(self.tb(END))
    }

    /// The drop's spot and when, or where it will be: over the enemy at `foe`.
    fn spot(&self, foe: W2) -> W2 {
        self.drop.map_or(foe, |d| d.1)
    }

    /// Where the mic lies after the drop.
    fn rest(&self, spot: W2) -> W2 {
        let gap = [spot[0] - self.from[0], spot[1] - self.from[1]];
        let a = dmath::atan2(gap[1], gap[0]) + LIE_TURN;
        let q = [spot[0] + dmath::cos(a) * LIE_OFF, spot[1] + dmath::sin(a) * LIE_OFF];
        // inside the ropes
        [q[0].clamp(-2.6, 2.6), q[1].clamp(-2.6, 2.6)]
    }

    /// The mic at `t`, with the Voice at `home` and the enemy at `foe` (where they are drawn now).
    pub(super) fn mic(&self, t: f64, home: W2, foe: W2) -> Option<Mic> {
        if !self.out(t) {
            return None;
        }
        let u = (t - self.t0) / self.beat;
        let top = 2.0 * R;
        let hover = top + GAP + HALF_LONG * BIG * R;
        let contact = top + HALF_LONG * BIG * R * 0.85;
        let lie_h = HALF_WIDE * LYING * R;
        let dropped = self.drop.filter(|d| t >= d.0);
        if let Some((td, spot, _)) = dropped {
            let a = (t - td) / self.beat;
            let rest = self.rest(spot);
            if a < LIE {
                // it bounces off them and comes down on its side
                let q = ease(a / LIE);
                let arc = 0.9 * 4.0 * (a / LIE) * (1.0 - a / LIE);
                return Some(Mic {
                    at: lerp2(spot, rest, q),
                    h: lerp(contact, lie_h, q) + arc,
                    size: lerp(BIG, LYING, q),
                    roll: lerp(180.0, 270.0, q),
                    glow: 1.0 - 0.5 * q,
                });
            }
            let b = u - HOME;
            if b < 0.0 {
                // lying on its side, shaking with the floor
                let shaking = (t - td) < SHAKE * self.beat;
                let jig = if shaking {
                    0.05 * dmath::sin(t * 61.0).abs() * (1.0 - (t - td) / (SHAKE * self.beat))
                } else {
                    0.0
                };
                return Some(Mic {
                    at: rest,
                    h: lie_h + jig,
                    size: LYING,
                    roll: 270.0 + if shaking { 6.0 * dmath::sin(t * 47.0) } else { 0.0 },
                    glow: 0.4,
                });
            }
            // home, in an arc, back to its size in the ball and upright
            let q = ease(b / (END - HOME));
            return Some(Mic {
                at: lerp2(rest, home, q),
                h: lerp(lie_h, R, q) + 1.4 * dmath::sin(PI * q),
                size: lerp(LYING, 1.0, q),
                roll: lerp(270.0, 360.0, q),
                glow: 0.5 * (1.0 - q),
            });
        }
        if u < RISE {
            // out of the ball and up over the enemy, growing
            let q = ease(u / RISE);
            return Some(Mic {
                at: lerp2(home, foe, q),
                h: lerp(R, hover, q) + 0.4 * dmath::sin(PI * q),
                size: lerp(1.0, BIG, q),
                roll: -18.0 * dmath::sin(PI * q),
                glow: 0.3 + 0.4 * q,
            });
        }
        let roll = 180.0 * ease((u - TURN0) / (TURN1 - TURN0));
        if u < FALL {
            // over the enemy, following it, turning head down
            return Some(Mic {
                at: foe,
                h: hover + 0.08 * dmath::sin(PI * u),
                size: BIG,
                roll,
                glow: 0.7,
            });
        }
        // the fall, faster and faster (the drop lands it)
        let q = ((u - FALL) / (DROP - FALL)).clamp(0.0, 1.0);
        Some(Mic {
            at: foe,
            h: lerp(hover, contact, q * q),
            size: BIG,
            roll: 180.0,
            glow: 0.7 + 0.3 * q,
        })
    }

    /// How high the enemy bounces at `t` on the shaking floor, if it does.
    fn foe_bounce(&self, t: f64) -> Option<f64> {
        let (td, ..) = self.drop?;
        if t < td || t >= td + SHAKE * self.beat || self.cut() && self.end.is_some_and(|te| t >= te) {
            return None;
        }
        let a = (t - td) / self.beat;
        let mut t_prev = 0.0;
        for (i, &tl) in BOUNCE_AT.iter().enumerate() {
            if a < tl {
                let u = (a - t_prev) / (tl - t_prev);
                return Some(BOUNCE_UP[i] * 4.0 * u * (1.0 - u));
            }
            t_prev = tl;
        }
        None
    }

    /// How high the Voice's empty ball bounces at `t` (lower than the enemy, a little after it).
    fn own_bounce(&self, t: f64) -> f64 {
        self.foe_bounce(t - 0.08 * self.beat).map_or(0.0, |h| 0.45 * h)
    }

    /// The camera's jolts for the drop: one every few frames while the floor shakes, smaller and smaller.
    pub(super) fn jolts(&self) -> Vec<(f64, f64)> {
        let Some((td, ..)) = self.drop else {
            return Vec::new();
        };
        let secs = SHAKE * self.beat;
        let n = (secs / 0.06).ceil() as usize;
        (0..n)
            .map(|i| {
                let a = i as f64 * 0.06;
                (td + a, 2.4 * (1.0 - 0.75 * a / secs))
            })
            .collect()
    }
}

/// The last run started by `t`.
fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter().rev().find(|r| r.t0 <= t)
}

/// Whether the mic is out of the Voice's ball at `t` (the ball is drawn empty).
pub(super) fn out(runs: &[Run], t: f64) -> bool {
    at_t(runs, t).is_some_and(|r| r.out(t))
}

/// How high the enemy bounces at `t`, if the floor shakes under it.
pub(super) fn foe_lift(runs: &[Run], t: f64) -> Option<f64> {
    at_t(runs, t).and_then(|r| r.foe_bounce(t))
}

/// How high the Voice's ball bounces at `t`.
pub(super) fn own_lift(runs: &[Run], t: f64) -> f64 {
    at_t(runs, t).map_or(0.0, |r| r.own_bounce(t))
}

/// The jolts of every drop.
pub(super) fn jolts(runs: &[Run], e: &Event) -> Vec<(f64, f64)> {
    runs.iter()
        .find(|r| r.drop.is_some_and(|d| (d.0 - e.t).abs() < 1e-9))
        .map_or_else(Vec::new, Run::jolts)
}

// ------------------------------------------------------------------ the floor

/// The floor under MIC DROP at `c.t`: the mic's shadow, the target closing in under the enemy, the flash of the
/// drop and the gold rings of lifted tiles rolling out from it, and a gold ring under the enemy each time it lands.
pub(super) fn canvas(runs: &[Run], p: &PictureCtx, k: usize, ic: &mut [V3], c: &CanvasCtx<'_>) {
    let t = c.t.min(p.t_ko);
    let o = 1 - k;
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let (home, foe) = (c.fs[k].p, c.fs[o].p);
    if let Some(m) = r.mic(t, home, foe) {
        // the shadow: bigger and darker as it comes down
        let near = (1.0 - (m.h - R) / 3.5).clamp(0.0, 1.0);
        floor::shade(
            ic,
            c,
            m.at[0],
            m.at[1],
            0.3 + 0.35 * m.size * (0.5 + 0.5 * near),
            0.25 + 0.4 * near,
        );
    }
    let u = (t - r.t0) / r.beat;
    if r.drop.is_none_or(|d| t < d.0) && (RISE - 0.3..DROP).contains(&u) && !r.cut() {
        // the target under the enemy, closing in; red, then gold as the drop nears
        let q = ((u - (RISE - 0.3)) / (DROP - RISE + 0.3)).clamp(0.0, 1.0);
        let spot = r.spot(foe);
        let col = mix(RED, GOLD, ss(0.6, 0.95, q));
        floor::target(ic, c, spot[0], spot[1], 0.62, q, light(col));
    }
    if let Some((td, spot, _)) = r.drop {
        let age = t - td;
        if (0.0..0.4).contains(&age) {
            floor::disc(ic, c, spot[0], spot[1], 1.3, light(GOLD), 1.2 * (1.0 - age / 0.4));
        }
        // three rings of lifted tiles rolling out past the ropes, and a thin neon ring at the head of each
        for n in 0..3 {
            let a = age - n as f64 * ROLL_GAP;
            if !(0.0..ROLL).contains(&a) {
                continue;
            }
            let q = a / ROLL;
            let rad = 0.4 + ROLL_R * (1.0 - (1.0 - q) * (1.0 - q));
            let col = if n == 1 { PINK } else { GOLD };
            floor::band(ic, c, Family::Quake, spot[0], spot[1], rad, 1.0 - q, t, light(col), 0.9);
            floor::ring(
                ic,
                c,
                spot[0],
                spot[1],
                rad + 0.1,
                0.05,
                light(mix(col, WHITE, 0.4)),
                0.8 * (1.0 - q),
            );
        }
    }
    for &(tl, q) in &r.bounces {
        let age = t - tl;
        if (0.0..RING_LIFE).contains(&age) {
            let u = age / RING_LIFE;
            floor::ring(ic, c, q[0], q[1], 0.35 + 0.8 * u, 0.08, light(GOLD), 0.9 * (1.0 - u));
        }
    }
}

// ------------------------------------------------------------------ over the ring

/// The mic's sprite at `r` pixels and `roll` degrees, from the cache.
fn sprite(p: &PictureCtx, k: usize, mics: &Mics, r: u32, roll: f64) -> Arc<Img<u8>> {
    let step = (roll / ROLL_STEP).round() as i64;
    let key = (r, step);
    let mut cache = mics.lock().unwrap_or_else(|e| e.into_inner());
    Arc::clone(cache.entry(key).or_insert_with(|| {
        let yaw = p.view[k].0;
        Arc::new(bf_picture::sprite::render_sprite(
            &p.meshes[k],
            r,
            yaw,
            step as f64 * ROLL_STEP,
        ))
    }))
}

/// Draws the mic `m` into the picture where nothing nearer stands; its glow behind it.
fn draw_mic(
    p: &PictureCtx,
    k: usize,
    mics: &Mics,
    f: &FrameCtx<'_>,
    fr: &mut Frame,
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    m: &Mic,
    bias: f64,
) {
    let c = vfx::at(f.cam, m.at[0], m.at[1], m.h);
    if c.ppu <= 0.0 {
        return;
    }
    let r = (m.size * R * c.ppu * 0.8)
        .round()
        .clamp(6.0, f64::from(bf_picture::sprite::MAX_RADIUS));
    let spr = sprite(p, k, mics, r as u32, m.roll);
    // a faint pink glow (a strong one washes the black handle out pink)
    fr.glow(c.s.0, c.s.1, r * 0.8, PINK, 0.1 * m.glow);
    let n = spr.w as i64;
    let (x0, y0) = (c.s.0.round() as i64 - n / 2, c.s.1.round() as i64 - n / 2);
    let z = c.z - bias;
    let gain = 1.2 + 0.25 * m.glow;
    let solid = |xx: i64, yy: i64| xx >= 0 && yy >= 0 && xx < n && yy < n && spr.px(xx as usize, yy as usize)[3] != 0;
    let rim = mix(PINK, WHITE, 0.35);
    for yy in -2..=n + 1 {
        let y = y0 + yy;
        if y < 0 || y >= H as i64 {
            continue;
        }
        for xx in -2..=n + 1 {
            let x = x0 + xx;
            if x < 0 || x >= W as i64 || !vfx::shows(depth, x as usize, y as usize, z) {
                continue;
            }
            let near = solid(xx - 1, yy) || solid(xx + 1, yy) || solid(xx, yy - 1) || solid(xx, yy + 1);
            let near2 = near
                || solid(xx - 2, yy)
                || solid(xx + 2, yy)
                || solid(xx, yy - 2)
                || solid(xx, yy + 2)
                || solid(xx - 1, yy - 1)
                || solid(xx + 1, yy - 1)
                || solid(xx - 1, yy + 1)
                || solid(xx + 1, yy + 1);
            let dst = arr.px_mut(x as usize, y as usize);
            if solid(xx, yy) {
                // the model, lit up; its edge a neon tube
                let edge = !(solid(xx - 1, yy) && solid(xx + 1, yy) && solid(xx, yy - 1) && solid(xx, yy + 1));
                let src = spr.px(xx as usize, yy as usize);
                for ch in 0..3 {
                    let v = f64::from(src[ch]) * gain;
                    dst[ch] = if edge { v * 0.3 + rim[ch] * 0.7 } else { v }.min(255.0) as f32;
                }
            } else if near2 {
                // the tube's halo just outside it, two pixels wide, so it reads on the pale balls and the floor
                let a = if near { 0.7 } else { 0.35 };
                for ch in 0..3 {
                    dst[ch] = (f64::from(dst[ch]) * (1.0 - a) + PINK[ch] * a).min(255.0) as f32;
                }
            }
        }
    }
}

/// The mic at `f.t`, if it is out, and how deep it is sorted among the balls: in the air a little nearer than it
/// is, so it is drawn over the enemy it hangs above and drops on (the other fighter's effects in `over_ring` pass
/// behind a ball, the mic must not).
fn mic_now(runs: &[Run], p: &PictureCtx, k: usize, f: &FrameCtx<'_>) -> Option<(Mic, f64)> {
    if f.t > p.t_ko {
        return None;
    }
    let t = f.t;
    let r = at_t(runs, t)?;
    let m = r.mic(t, f.fs[k].p, f.fs[1 - k].p)?;
    let bias = if m.h > 1.5 * R { 0.8 } else { 0.0 };
    Some((m, bias))
}

/// MIC DROP's mic as a painter item: its depth, if it is out.
pub(super) fn item(runs: &[Run], p: &PictureCtx, k: usize, f: &FrameCtx<'_>) -> Option<f64> {
    let (m, bias) = mic_now(runs, p, k, f)?;
    Some(f.cam.depth(&[to_world(m.at[0], m.at[1], m.h)])[0] - bias)
}

/// Draws MIC DROP's mic, the painter item of [`item`].
pub(super) fn draw_item(runs: &[Run], p: &PictureCtx, k: usize, mics: &Mics, f: &FrameCtx<'_>, fr: &mut Frame) {
    let Some((m, bias)) = mic_now(runs, p, k, f) else {
        return;
    };
    let (mut arr, depth) = (fr.array(), fr.depth());
    draw_mic(p, k, mics, f, fr, &mut arr, &depth, &m, bias);
    fr.set_array(&arr, Some(&depth));
}

/// MIC DROP over the ring at `f.t`: the mic, the speed lines of its fall, the drop's burst, sparks and MIC DROP!, and
/// the seismograph line across the bottom while the floor shakes.
#[allow(clippy::too_many_arguments)]
pub(super) fn over(
    runs: &[Run],
    p: &PictureCtx,
    k: usize,
    f: &FrameCtx<'_>,
    fr: &mut Frame,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
) {
    let t = f.t.min(p.t_ko);
    if f.t > p.t_ko {
        return;
    }
    let o = 1 - k;
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let cam = f.cam;
    let (home, foe) = (f.fs[k].p, f.fs[o].p);
    let u = (t - r.t0) / r.beat;
    if let Some(m) = r.mic(t, home, foe) {
        // the fall: speed lines above it (the mic itself is a painter item: `item`, `draw_item`)
        if r.drop.is_none_or(|d| t < d.0) && u > FALL {
            let q = ((u - FALL) / (DROP - FALL)).clamp(0.0, 1.0);
            let c = vfx::at(cam, m.at[0], m.at[1], m.h);
            for j in 0..5 {
                let off = (j as f64 - 2.0) * 0.14 * m.size * R;
                let a = vfx::at(cam, m.at[0], m.at[1], m.h + 0.6 * m.size * R + 0.1);
                let b = vfx::at(cam, m.at[0], m.at[1], m.h + (0.9 + 1.2 * q) * m.size * R);
                let dx = off * c.ppu;
                vfx::streak(
                    arr,
                    depth,
                    (a.s.0 + dx, a.s.1),
                    (b.s.0 + dx, b.s.1),
                    c.z - 0.9,
                    WHITE,
                    0.5 * q,
                );
            }
        }
    }
    if let Some((td, spot, _)) = r.drop {
        let age = t - td;
        let top = vfx::at(cam, spot[0], spot[1], 2.0 * R);
        if top.ppu > 0.0 {
            if (0.0..0.35).contains(&age) {
                let q = age / 0.35;
                burst(arr, depth, top.s, top.z - 0.9, q, 12, 30.0, GOLD, 0.3);
                fr.glow(top.s.0, top.s.1, 34.0, GOLD, 0.9 * (1.0 - q));
            }
            // bits of the floor thrown up, gold and pink
            if (0.0..0.9).contains(&age) {
                for n in 0..14u64 {
                    let ang = TAU * rnd(n * 13 + 1, 3);
                    let sp = 1.4 + 1.6 * rnd(n * 13 + 1, 5);
                    let up = 2.0 + 1.6 * rnd(n * 13 + 1, 7);
                    let y = up * age - 5.0 * age * age;
                    if y < 0.0 {
                        continue;
                    }
                    let q = [
                        spot[0] + dmath::cos(ang) * sp * age,
                        spot[1] + dmath::sin(ang) * sp * age,
                    ];
                    let a = vfx::at(cam, q[0], q[1], y);
                    let b = vfx::at(cam, q[0], q[1], (y - 0.15).max(0.0));
                    let col = if n % 3 == 0 { PINK } else { GOLD };
                    vfx::streak(arr, depth, b.s, a.s, a.z, col, 0.9 * (1.0 - age / 0.9));
                }
            }
            // MIC DROP! in gold under the drop (the hit's numbers stand over it), rising a little
            let floor_at = vfx::at(cam, spot[0], spot[1], 0.0);
            if (0.0..WORD_LIFE).contains(&age) && floor_at.ppu > 0.0 {
                let q = age / WORD_LIFE;
                let pos: P2 = (floor_at.s.0, floor_at.s.1 + 30.0 - 8.0 * q);
                let a = ss(0.0, 0.05, q) * (1.0 - ss(0.65, 1.0, q));
                let ink = [[255.0, 255.0, 230.0], [255.0, 242.0, 150.0], [255.0, 214.0, 70.0]];
                fr.glow(pos.0, pos.1, 40.0, GOLD, 0.45 * a);
                word(
                    arr,
                    depth,
                    "MIC DROP!",
                    fit(pos, "MIC DROP!", 3),
                    0.0,
                    3,
                    ink,
                    [255.0, 120.0, 20.0],
                    a,
                    None,
                );
            }
        }
        seismograph(arr, fr, r, t, td);
    }
}

/// The seismograph line across the bottom of the picture: flat, then scribbling hard from the drop and dying away
/// with the shaking; it scrolls right to left, gold neon.
fn seismograph(arr: &mut Img<f32>, fr: &mut Frame, r: &Run, t: f64, td: f64) {
    let secs = SHAKE * r.beat;
    let (a0, a1) = (-0.5, secs + 0.6);
    let age = t - td;
    if !(a0..a1).contains(&age) {
        return;
    }
    let fade = ss(a0, a0 + 0.25, age) * (1.0 - ss(a1 - 0.35, a1, age));
    // the trace: the last 1.2 s across the width, the newest at the right
    let span = 1.2;
    let amp = |tt: f64| {
        let a = tt - td;
        if a < 0.0 { 0.06 } else { (1.0 - a / secs).max(0.06) }
    };
    let mut prev: Option<P2> = None;
    for x in (0..W).step_by(2) {
        let tt = t - span * (1.0 - x as f64 / W as f64);
        let wob =
            dmath::sin(tt * 71.0) * 0.6 + dmath::sin(tt * 43.0 + 1.3) * 0.4 + 0.3 * (rnd((tt * 90.0) as u64, 3) - 0.5);
        let y = SEIS_Y + SEIS_AMP * amp(tt) * wob;
        let q = (x as f64, y);
        if let Some(pq) = prev {
            line(arr, pq, q, GOLD, 0.95 * fade);
        }
        prev = Some(q);
    }
    if let Some(pq) = prev {
        fr.glow(pq.0, pq.1, 10.0, GOLD, 0.6 * fade);
    }
}

/// A one-pixel line of light from `a` to `b`, with a soft pixel either side.
fn line(arr: &mut Img<f32>, a: P2, b: P2, col: V3, k: f64) {
    let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as usize).max(1);
    for i in 0..=n {
        let u = i as f64 / n as f64;
        let (x, y) = (lerp(a.0, b.0, u), lerp(a.1, b.1, u));
        let (xi, yi) = (x.round() as i64, y.round() as i64);
        for (dy, w) in [(0i64, 1.0), (-1, 0.35), (1, 0.35)] {
            let yy = yi + dy;
            if xi < 0 || xi >= W as i64 || yy < 0 || yy >= H as i64 {
                continue;
            }
            let px = arr.px_mut(xi as usize, yy as usize);
            let core = mix(col, WHITE, if dy == 0 { 0.5 } else { 0.0 });
            for ch in 0..3 {
                px[ch] = (f64::from(px[ch]) + core[ch] * k * w).min(255.0) as f32;
            }
        }
    }
}
