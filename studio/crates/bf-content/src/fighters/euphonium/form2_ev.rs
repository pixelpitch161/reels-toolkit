//! TRY-OUTS (never merged as they are): six pixel-art / low-poly looks for the Euphonium's standard attack (the
//! big shell: its launch, its flight, the mark that creeps and locks, the landing, the molten crater, and the
//! point-blank bell blast), picked with the environment switch `BF_EUPH_LK=EV1` .. `EV6` when a fight is drawn.
//! Unset, the Euphonium looks as merged. Looks only: the fight, its events and its sound do not change.
//!
//! Shared by all six: no soft light on the floor (no gold disc under the mark, no dithered wash at a landing, no
//! glow wedge or round flare), hard-edged shadows, the floor marks drawn under the balls, and a crater that shows
//! how long it has left.
//!
//! - EV1 Comic-book brass: ink outlines and three flat tones, a dashed target that turns red and solid, a BOOM
//!   star, a cel-shaded pool, the blast in the French Horn's comic flame.
//! - EV2 Faceted brass: a cut-gem shell, an octagon mark whose teeth snap shut, shard bursts, a faceted pool.
//! - EV3 8-bit: fat 3-pixel cells, a cannonball sprite, a blinking reticle, a tile explosion, a tile pool that
//!   blinks before it goes.
//! - EV4 Low-poly 3D: a finned mortar bomb with flat-shaded faces, a raised target pad with a chase light, a crown
//!   of spikes and tumbling cubes, a crater with a slab rim.
//! - EV5 Forge: everything on a six-step heat ladder: a white-hot drop, a mark that heats up as the shell falls (a
//!   dial of ticks), sparks, a crater that cools through the steps to a cracked crust.
//! - EV6 Neon: hollow neon tubes, a sign that buzzes red when it locks, spoke bursts, a dark pool with a neon rim
//!   that flickers out.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::form2::{recent, spot_seed};
use super::{EuphoniumLook, ShellRow, shell_pos};

type P2 = (f64, f64);

/// Which look: 0 the merged one, 1 to 6 the try-outs.
pub(super) fn style() -> u8 {
    static S: OnceLock<u8> = OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("BF_EUPH_LK")
            .ok()
            .and_then(|v| v.trim().trim_start_matches("EV").parse::<u8>().ok())
            .filter(|n| (1..=6).contains(n))
            .unwrap_or(0)
    })
}

pub(super) fn on() -> bool {
    style() > 0
}

// ---------------------------------------------------------------- colours
const INK: V3 = [22.0, 14.0, 30.0];
const WHITE: V3 = [255.0, 252.0, 244.0];
const SHADOW: V3 = [24.0, 14.0, 40.0];
const RED: V3 = [240.0, 60.0, 52.0];
const RED_DK: V3 = [120.0, 22.0, 30.0];
const GOLD: V3 = [255.0, 214.0, 96.0];
/// Brass in four flat tones, light to deep, and the edge between facets.
const B_LIGHT: V3 = [255.0, 230.0, 146.0];
const B_MID: V3 = [234.0, 168.0, 54.0];
const B_DARK: V3 = [156.0, 96.0, 28.0];
const B_DEEP: V3 = [94.0, 54.0, 24.0];
const B_EDGE: V3 = [58.0, 30.0, 22.0];
/// Flame.
const F_RED: V3 = [230.0, 62.0, 34.0];
const F_ORANGE: V3 = [255.0, 140.0, 32.0];
const F_YELLOW: V3 = [255.0, 218.0, 70.0];
const SMOKE: V3 = [214.0, 208.0, 200.0];
const SMOKE_DK: V3 = [132.0, 124.0, 128.0];
/// The heat ladder, cold to white hot.
const HEAT: [V3; 6] = [
    [62.0, 34.0, 46.0],
    [146.0, 30.0, 26.0],
    [220.0, 60.0, 26.0],
    [255.0, 132.0, 30.0],
    [255.0, 212.0, 74.0],
    [255.0, 250.0, 226.0],
];
/// Neon.
const N_AMBER: V3 = [255.0, 176.0, 44.0];
const N_PINK: V3 = [255.0, 64.0, 120.0];
const N_YELLOW: V3 = [255.0, 236.0, 120.0];
/// The 8-bit look's cell, in picture pixels.
const G: f64 = 3.0;

fn heat(h: f64) -> V3 {
    HEAT[(h.clamp(0.0, 1.0) * 5.999) as usize]
}

fn mixc(a: V3, b: V3, k: f64) -> V3 {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// A time cut into `fps` steps: hand-drawn frames.
fn tq(t: f64, fps: f64) -> f64 {
    (t * fps).floor() / fps
}

fn at(cam: &Cam, x: f64, z: f64, y: f64) -> P2 {
    bold::at(cam, x, z, y)
}

/// A circle on the floor round `(x, z)` at height `y`: `n` corners, the radius at each angle from `r`.
fn circ(cam: &Cam, x: f64, z: f64, y: f64, n: usize, rot: f64, r: impl Fn(f64) -> f64) -> Vec<P2> {
    (0..n)
        .map(|i| {
            let a = rot + i as f64 * TAU / n as f64;
            let rr = r(a);
            at(cam, x + rr * dmath::cos(a), z + rr * dmath::sin(a), y)
        })
        .collect()
}

fn closed(v: &[P2]) -> Vec<P2> {
    let mut c = v.to_vec();
    if let Some(&f) = v.first() {
        c.push(f);
    }
    c
}

/// The point at angle `a`, `d` out from `(x, z)`, on the screen.
fn polar(cam: &Cam, x: f64, z: f64, a: f64, d: f64, y: f64) -> P2 {
    at(cam, x + d * dmath::cos(a), z + d * dmath::sin(a), y)
}

/// A filled square, `h` from its middle to its sides.
fn sq<S: Surface + ?Sized>(s: &mut S, c: P2, h: f64, col: V3, a: f64) {
    let (x0, y0) = ((c.0 - h).round(), (c.1 - h).round());
    let n = (2.0 * h).round().max(1.0);
    px::poly(s, &[(x0, y0), (x0 + n, y0), (x0 + n, y0 + n), (x0, y0 + n)], col, a);
}

/// One fat cell of the 8-bit look.
fn cell<S: Surface + ?Sized>(s: &mut S, gx: i64, gy: i64, col: V3, a: f64) {
    let (x0, y0) = (gx as f64 * G, gy as f64 * G);
    px::poly(s, &[(x0, y0), (x0 + G, y0), (x0 + G, y0 + G), (x0, y0 + G)], col, a);
}

fn to_cell(q: P2) -> (i64, i64) {
    ((q.0 / G).floor() as i64, (q.1 / G).floor() as i64)
}

/// Even-odd: is `q` inside the polygon?
fn inside(pts: &[P2], q: P2) -> bool {
    let mut odd = false;
    let mut j = pts.len().wrapping_sub(1);
    for i in 0..pts.len() {
        let (pi, pj) = (pts[i], pts[j]);
        if (pi.1 > q.1) != (pj.1 > q.1) && q.0 < (pj.0 - pi.0) * (q.1 - pi.1) / (pj.1 - pi.1) + pi.0 {
            odd = !odd;
        }
        j = i;
    }
    odd
}

fn bbox(pts: &[P2]) -> (f64, f64, f64, f64) {
    pts.iter().fold(
        (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)),
    )
}

/// Fills, in 8-bit cells, the cells whose middles are inside each of `bands` (outside first): the colour of the
/// innermost band a cell is in, with an ink cell where the outer band meets the floor.
fn cell_bands<S: Surface + ?Sized>(s: &mut S, bands: &[(Vec<P2>, V3)], ink: bool, a: f64) {
    cell_bands_ex(s, bands, ink, a, false);
}

/// [`cell_bands`], with only every other cell filled inside the edge when `checker`.
fn cell_bands_ex<S: Surface + ?Sized>(s: &mut S, bands: &[(Vec<P2>, V3)], ink: bool, a: f64, checker: bool) {
    let Some((outer, _)) = bands.first() else { return };
    let (x0, y0, x1, y1) = bbox(outer);
    let (gx0, gy0) = to_cell((x0, y0));
    let (gx1, gy1) = to_cell((x1, y1));
    let mid = |gx: i64, gy: i64| ((gx as f64 + 0.5) * G, (gy as f64 + 0.5) * G);
    for gy in gy0 - 1..=gy1 + 1 {
        for gx in gx0 - 1..=gx1 + 1 {
            let q = mid(gx, gy);
            if !inside(outer, q) {
                continue;
            }
            let mut col = bands[0].1;
            for (poly, c) in &bands[1..] {
                if inside(poly, q) {
                    col = *c;
                }
            }
            let edge = ink
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| !inside(outer, mid(gx + dx, gy + dy)));
            if !edge && checker && (gx + gy).rem_euclid(2) == 1 {
                continue;
            }
            cell(s, gx, gy, if edge { INK } else { col }, a);
        }
    }
}

/// A neon tube along `pts`: a hard glow halo, a dark mount line (so it still reads on the bright floors: ice,
/// cream canvas, sand), the tube, and its white-hot core.
fn tube<S: Surface + ?Sized>(s: &mut S, pts: &[P2], col: V3, on: f64) {
    px::polyline(s, pts, 9.0, col, 0.22 * on);
    px::polyline(s, pts, 6.0, INK, 0.5 * on);
    px::polyline(s, pts, 4.0, col, on);
    px::polyline(s, pts, 1.5, mixc(col, WHITE, 0.85), on);
}

/// A neon tube in the air (the shell, the hit): no dark mount, which would read as soot there.
fn tube_air<S: Surface + ?Sized>(s: &mut S, pts: &[P2], col: V3, on: f64) {
    px::polyline(s, pts, 9.0, col, 0.22 * on);
    px::polyline(s, pts, 4.0, col, on);
    px::polyline(s, pts, 1.5, mixc(col, WHITE, 0.85), on);
}

/// A brass tone for a face lit `d` (-1 to 1).
fn brass_tone(d: f64) -> V3 {
    if d > 0.62 {
        B_LIGHT
    } else if d > 0.25 {
        B_MID
    } else if d > -0.15 {
        B_DARK
    } else {
        B_DEEP
    }
}

// ---------------------------------------------------------------- small 3D for the shells (screen frame)
type V3s = [f64; 3];

fn sub(a: V3s, b: V3s) -> V3s {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn crs(a: V3s, b: V3s) -> V3s {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: V3s, b: V3s) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: V3s) -> V3s {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Up and to the left, toward the viewer (x right, y down, z out of the screen).
fn light() -> V3s {
    unit([-0.45, -0.7, 0.6])
}

/// A solid drawn on the screen round `c`: `verts` in its own frame (x along `dir`, y across, z out of the screen)
/// turned by `roll` about its x, `faces` as corner lists; flat-shaded faces, far ones first, with a dark edge
/// and an ink outline round the whole. `tone` gives a face's colour from how lit it is and its index.
fn solid<S: Surface + ?Sized>(
    s: &mut S,
    c: P2,
    dir: P2,
    roll: f64,
    verts: &[V3s],
    faces: &[Vec<usize>],
    tone: &dyn Fn(f64, usize) -> V3,
    edge: Option<V3>,
    two_sided: &[usize],
) {
    let (u, v) = (dir, (-dir.1, dir.0));
    let (cr, sr) = (dmath::cos(roll), dmath::sin(roll));
    let p3: Vec<V3s> = verts
        .iter()
        .map(|q| {
            let (y, z) = (q[1] * cr - q[2] * sr, q[1] * sr + q[2] * cr);
            [q[0] * u.0 + y * v.0, q[0] * u.1 + y * v.1, z]
        })
        .collect();
    let scr = |i: usize| (c.0 + p3[i][0], c.1 + p3[i][1]);
    let mut vis: Vec<(f64, usize, V3s)> = Vec::new();
    for (fi, f) in faces.iter().enumerate() {
        if f.len() < 3 {
            continue;
        }
        let mut n = unit(crs(sub(p3[f[1]], p3[f[0]]), sub(p3[f[2]], p3[f[0]])));
        let cen = f
            .iter()
            .fold([0.0; 3], |a, &i| [a[0] + p3[i][0], a[1] + p3[i][1], a[2] + p3[i][2]]);
        let cen = [
            cen[0] / f.len() as f64,
            cen[1] / f.len() as f64,
            cen[2] / f.len() as f64,
        ];
        if two_sided.contains(&fi) {
            if n[2] < 0.0 {
                n = [-n[0], -n[1], -n[2]];
            }
        } else {
            if dot(n, cen) < 0.0 {
                n = [-n[0], -n[1], -n[2]];
            }
            if n[2] <= 0.02 {
                continue;
            }
        }
        vis.push((cen[2], fi, n));
    }
    vis.sort_by(|a, b| a.0.total_cmp(&b.0));
    // the ink outline: every face drawn a little bigger in ink first
    for &(_, fi, _) in &vis {
        let pts: Vec<P2> = faces[fi]
            .iter()
            .map(|&i| {
                let q = scr(i);
                let (dx, dy) = (q.0 - c.0, q.1 - c.1);
                let l = dmath::hypot(dx, dy).max(1e-6);
                (q.0 + dx / l * 1.4, q.1 + dy / l * 1.4)
            })
            .collect();
        px::poly(s, &pts, INK, 1.0);
    }
    let l = light();
    for &(_, fi, n) in &vis {
        let pts: Vec<P2> = faces[fi].iter().map(|&i| scr(i)).collect();
        px::poly(s, &pts, tone(dot(n, l), fi), 1.0);
        if let Some(e) = edge {
            px::polyline(s, &closed(&pts), 1.0, e, 0.9);
        }
    }
}

// ---------------------------------------------------------------- what is on the ring at a frame
struct Fly {
    sh: ShellRow,
    s: f64,
    c: P2,
    dir: P2,
    rp: f64,
    r: f64,
    lock: f64,
    t_lock: f64,
}

struct Landed {
    age: f64,
    x: f64,
    z: f64,
    r: f64,
    big: f64,
    seed: u64,
}

struct Crater {
    x: f64,
    z: f64,
    r: f64,
    age: f64,
    left: f64,
    seed: u64,
}

struct Blast {
    age: f64,
    x: f64,
    z: f64,
    ang: f64,
    half: f64,
    reach: f64,
    seed: u64,
}

struct Launch {
    age: f64,
    x: f64,
    z: f64,
    seed: u64,
}

impl EuphoniumLook {
    fn ev_flying(&self, p: &PictureCtx, cam: &Cam, t: f64) -> Vec<Fly> {
        let beat = p.show.grid.beat;
        self.live_shells(p, t)
            .into_iter()
            .filter(|sh| !sh.ts.is_some_and(|ts| t >= ts) && !self.giant(sh.salvo) && !self.bomb(sh.salvo))
            .filter_map(|sh| {
                let s = (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6);
                if !(0.0..1.0).contains(&s) {
                    return None;
                }
                let (x, z, y, _) = shell_pos(&sh, t);
                let c = at(cam, x, z, y);
                let b = shell_pos(&sh, t - 0.03);
                let pb = at(cam, b.0, b.1, b.2);
                let (dx, dy) = (c.0 - pb.0, c.1 - pb.1);
                let l = dmath::hypot(dx, dy);
                let dir = if l > 1e-6 { (dx / l, dy / l) } else { (1.0, 0.0) };
                let t_lock = sh.t1 - 0.5 * beat;
                Some(Fly {
                    sh,
                    s,
                    c,
                    dir,
                    rp: (0.2 * bold::px_per_unit(cam, x, z, y)).max(4.0),
                    r: self.splash_of(sh.salvo, "mortar"),
                    lock: ((t - t_lock) / 0.08).clamp(0.0, 1.0),
                    t_lock,
                })
            })
            .collect()
    }

    fn ev_lands(&self, t: f64, p: &PictureCtx) -> Vec<Landed> {
        self.lands_within(p, t, 0.6)
            .filter(|l| !self.giant(l.salvo) && !self.bomb(l.salvo))
            .map(|l| Landed {
                age: t - l.t,
                x: l.x,
                z: l.z,
                r: self.splash_of(l.salvo, &l.kind),
                big: if l.hit != 0 { 1.0 } else { 0.75 },
                seed: (l.t * 1000.0) as u64 + l.j as u64,
            })
            .collect()
    }

    fn ev_craters(&self, p: &PictureCtx, t: f64) -> Vec<Crater> {
        recent(p, self.k, t, 8.0)
            .filter(|e| e.kind == "fx_crater")
            .filter_map(|e| {
                let age = t - e.t;
                let left = 1.0 - age / e.f(6).max(1e-6);
                (left > 0.0).then(|| Crater {
                    x: e.f(3),
                    z: e.f(4),
                    r: e.f(5) * bold::ease_out((age / 0.2).min(1.0)) * (0.55 + 0.45 * (left * 5.0).min(1.0)),
                    age,
                    left,
                    seed: spot_seed(e.f(3), e.f(4)),
                })
            })
            .collect()
    }

    fn ev_blasts(&self, p: &PictureCtx, t: f64) -> Vec<Blast> {
        recent(p, self.k, t, 1.6)
            .filter(|e| e.kind == "fx_arc")
            .map(|e| Blast {
                age: t - e.t,
                x: e.f(3),
                z: e.f(4),
                ang: e.f(5),
                half: e.f(6),
                reach: (e.f(8) + 0.5) * 0.8,
                seed: (e.t * 1000.0) as u64,
            })
            .collect()
    }

    fn ev_launches(&self, p: &PictureCtx, t: f64) -> Vec<Launch> {
        let i0 = self.salvos.partition_point(|s| s.t < t - 0.5);
        self.salvos[i0..]
            .iter()
            .take_while(|s| s.t <= t)
            .filter(|s| !self.giant(s.salvo) && !self.bomb(s.salvo))
            .map(|s| {
                let q = p.run.p(p.sim_i(s.t), self.k);
                Launch {
                    age: t - s.t,
                    x: q[0],
                    z: q[1],
                    seed: (s.t * 1000.0) as u64,
                }
            })
            .collect()
    }

    /// The try-outs' marks on the floor, under the balls (`canvas_overlay`): craters, scorch, landing rings,
    /// shadows and the marks of the shells in the air.
    pub(super) fn ev_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (f.cam, f.t.min(p.t_ko));
        let st = style();
        for c in self.ev_craters(p, t) {
            crater(st, arr, cam, &c, t);
        }
        for b in self.ev_blasts(p, t) {
            scorch(st, arr, cam, &b);
        }
        for l in self.ev_lands(t, p) {
            land_floor(st, arr, cam, &l);
        }
        let fly = self.ev_flying(p, cam, t);
        for fl in &fly {
            shadow(st, arr, cam, fl);
        }
        for fl in &fly {
            mark(st, arr, cam, fl, t);
        }
    }

    /// The try-outs over the picture: the bell's puff, the blast, the landings and the shells.
    pub(super) fn ev_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (cam, t) = (f.cam, f.t.min(p.t_ko));
        let st = style();
        for c in self.ev_craters(p, t) {
            crater_top(st, img, cam, &c, t, drawn);
        }
        for l in self.ev_launches(p, t) {
            launch(st, img, cam, &l);
        }
        for b in self.ev_blasts(p, t) {
            if b.age < 0.42 {
                blast(st, img, cam, &b);
            }
        }
        for fl in self.ev_flying(p, cam, t) {
            shell(st, img, cam, &fl, t);
        }
    }
}

impl EuphoniumLook {
    /// The landings, on top of everything (the hit's flash and the HP ring would hide them at a ball's middle).
    pub(super) fn ev_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        let (cam, t) = (f.cam, f.t.min(p.t_ko));
        let st = style();
        for l in self.ev_lands(t, p) {
            burst(st, img, cam, &l);
        }
    }
}

// ---------------------------------------------------------------- shadows
fn shadow(st: u8, s: &mut Img<f32>, cam: &Cam, fl: &Fly) {
    let (x, z) = (fl.sh.x1, fl.sh.z1);
    let _ = (x, z);
    // the shadow sits under the shell (straight below it), growing as it falls
    let (sx, sz, _, _) = shell_pos(&fl.sh, fl.sh.t0 + fl.s * (fl.sh.t1 - fl.sh.t0));
    let rr = 0.12 + 0.3 * fl.s;
    let a = 0.25 + 0.25 * fl.s;
    match st {
        3 => {
            let poly = circ(cam, sx, sz, 0.01, 16, 0.0, |_| rr);
            cell_bands(s, &[(poly, SHADOW)], false, a);
        }
        2 => px::poly(s, &circ(cam, sx, sz, 0.01, 6, 0.3, |_| rr), SHADOW, a),
        4 => px::poly(s, &circ(cam, sx, sz, 0.01, 8, 0.0, |_| rr), SHADOW, a),
        _ => px::poly(s, &circ(cam, sx, sz, 0.01, 24, 0.0, |_| rr), SHADOW, a),
    }
}

// ---------------------------------------------------------------- the mark
fn mark(st: u8, s: &mut Img<f32>, cam: &Cam, fl: &Fly, t: f64) {
    let (mx, mz, r) = (fl.sh.x1, fl.sh.z1, fl.r);
    let locked = fl.lock > 0.0;
    let since = t - fl.t_lock;
    let flash = locked && since < 0.1;
    match st {
        1 => {
            if !locked {
                // a dashed gold target turning, four ticks pointing in
                let off = tq(t, 12.0) * 0.9;
                for i in 0..12 {
                    let a0 = off + i as f64 * TAU / 12.0;
                    let pts: Vec<P2> = (0..=4)
                        .map(|k| polar(cam, mx, mz, a0 + 0.6 * TAU / 12.0 * k as f64 / 4.0, r, 0.02))
                        .collect();
                    px::ink_polyline(s, &pts, 2.0, GOLD, 1.0);
                }
                for i in 0..4 {
                    let a = PI / 4.0 + i as f64 * PI / 2.0;
                    let tri = [
                        polar(cam, mx, mz, a - 0.11, r * 1.04, 0.02),
                        polar(cam, mx, mz, a + 0.11, r * 1.04, 0.02),
                        polar(cam, mx, mz, a, r * (0.84 - 0.12 * fl.s), 0.02),
                    ];
                    px::ink_poly(s, &tri, GOLD, 1.0);
                }
            } else {
                let col = if flash { WHITE } else { RED };
                let ring = closed(&circ(cam, mx, mz, 0.02, 40, 0.0, |_| r));
                px::ink_polyline(s, &ring, 4.0, col, 1.0);
                for i in 0..4 {
                    let a = PI / 4.0 + i as f64 * PI / 2.0;
                    px::ink_line(
                        s,
                        polar(cam, mx, mz, a, r * 0.3, 0.02),
                        polar(cam, mx, mz, a, r * 0.78, 0.02),
                        2.5,
                        col,
                        1.0,
                    );
                }
            }
        }
        2 => {
            let oct = closed(&circ(cam, mx, mz, 0.02, 8, PI / 8.0, |_| r));
            let (lt, dk) = if locked {
                (if flash { WHITE } else { [255.0, 120.0, 110.0] }, RED_DK)
            } else {
                (B_LIGHT, B_DARK)
            };
            if locked {
                px::poly(s, &oct, RED, 0.22);
            }
            px::polyline(s, &oct, 4.0, B_EDGE, 1.0);
            px::polyline(s, &oct, 2.0, if locked { RED } else { B_MID }, 1.0);
            let spin = if locked { 0.0 } else { tq(t, 12.0) * 0.5 };
            let d = if locked { r * 0.86 } else { r * (1.5 - 0.4 * fl.s) };
            for i in 0..8 {
                let a = spin + i as f64 * TAU / 8.0;
                let (b1, b2, bm, tip) = (
                    polar(cam, mx, mz, a - 0.09 * r / d.max(0.3) * 1.3, d + 0.24, 0.02),
                    polar(cam, mx, mz, a + 0.09 * r / d.max(0.3) * 1.3, d + 0.24, 0.02),
                    polar(cam, mx, mz, a, d + 0.24, 0.02),
                    polar(cam, mx, mz, a, d, 0.02),
                );
                px::poly(s, &[b1, b2, tip], B_EDGE, 1.0);
                px::poly(s, &[b1, bm, tip], lt, 1.0);
                px::poly(s, &[bm, b2, tip], dk, 1.0);
                px::polyline(s, &[b1, tip, b2], 1.0, B_EDGE, 1.0);
            }
        }
        3 => {
            let ring = circ(cam, mx, mz, 0.02, 64, 0.0, |_| r);
            let mut cells: Vec<(i64, i64)> = ring.iter().map(|&q| to_cell(q)).collect();
            cells.dedup();
            let col = if locked { if flash { WHITE } else { RED } } else { GOLD };
            for (n, &(gx, gy)) in cells.iter().enumerate() {
                if locked || n % 2 == 0 {
                    cell(s, gx, gy, col, 1.0);
                }
            }
            // corner brackets round it, and a plus in the middle that blinks
            let (x0, y0, x1, y1) = bbox(&ring);
            let pull = if locked { 1 } else { 0 };
            let (a0, b0) = to_cell((x0, y0));
            let (a1, b1) = to_cell((x1, y1));
            let (a0, b0, a1, b1) = (a0 - 1 + pull, b0 - 1 + pull, a1 + 1 - pull, b1 + 1 - pull);
            for (cx, cy, sx, sy) in [(a0, b0, 1, 1), (a1, b0, -1, 1), (a0, b1, 1, -1), (a1, b1, -1, -1)] {
                for k in 0..3 {
                    cell(s, cx + sx * k, cy, INK, 1.0);
                    cell(s, cx, cy + sy * k, INK, 1.0);
                }
                for k in 0..3 {
                    // a lit cell inside each ink cell row
                    let _ = k;
                }
                cell(s, cx + sx, cy + sy, col, 1.0);
            }
            let (gx, gy) = to_cell(at(cam, mx, mz, 0.02));
            if locked || (tq(t, 6.0) * 6.0) as i64 % 2 == 0 {
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    cell(s, gx + dx, gy + dy, col, 1.0);
                }
            }
        }
        4 => {
            let n = 16usize;
            let h = if locked { 0.11 } else { 0.05 };
            let (ri, ro) = (r * 0.84, r);
            let lit = (tq(t, 12.0) * 12.0) as usize % n;
            let mid = at(cam, mx, mz, 0.0);
            let mut segs: Vec<(f64, usize)> = (0..n)
                .map(|i| {
                    let a = (i as f64 + 0.5) * TAU / n as f64;
                    (polar(cam, mx, mz, a, r, 0.0).1, i)
                })
                .collect();
            segs.sort_by(|a, b| a.0.total_cmp(&b.0));
            if locked {
                px::poly(s, &circ(cam, mx, mz, 0.01, 24, 0.0, |_| ri), RED, 0.2);
            }
            for (sy, i) in segs {
                let a0 = i as f64 * TAU / n as f64 + 0.03;
                let a1 = (i + 1) as f64 * TAU / n as f64 - 0.03;
                let near = sy > mid.1;
                let hot = (i + n - lit) % n < 3;
                let (top, side) = if locked {
                    (if flash { WHITE } else { RED }, RED_DK)
                } else if hot {
                    (B_LIGHT, B_DARK)
                } else {
                    (B_MID, B_DEEP)
                };
                let rs = if near { ro } else { ri };
                let side_q = [
                    polar(cam, mx, mz, a0, rs, 0.0),
                    polar(cam, mx, mz, a1, rs, 0.0),
                    polar(cam, mx, mz, a1, rs, h),
                    polar(cam, mx, mz, a0, rs, h),
                ];
                let top_q = [
                    polar(cam, mx, mz, a0, ri, h),
                    polar(cam, mx, mz, a0, ro, h),
                    polar(cam, mx, mz, a1, ro, h),
                    polar(cam, mx, mz, a1, ri, h),
                ];
                px::poly(s, &side_q, side, 1.0);
                px::poly(s, &top_q, top, 1.0);
                px::polyline(s, &closed(&top_q), 1.0, B_EDGE, 1.0);
            }
        }
        5 => {
            // the mark heats up as the shell falls: a dial of twelve ticks fills in
            let h = if locked { 1.0 } else { 0.15 + 0.65 * fl.s };
            let ring = closed(&circ(cam, mx, mz, 0.02, 40, 0.0, |_| r));
            px::polyline(s, &ring, 5.0, HEAT[0], 1.0);
            px::polyline(s, &ring, 2.5, heat(h), 1.0);
            let filled = if locked { 12 } else { (fl.s * 12.0) as usize };
            for i in 0..12 {
                let a = -PI / 2.0 + i as f64 * TAU / 12.0;
                let col = if i < filled { heat(h) } else { HEAT[0] };
                let (q0, q1) = (
                    polar(cam, mx, mz, a, r * 0.84, 0.02),
                    polar(cam, mx, mz, a, r * 0.66, 0.02),
                );
                px::line(s, q0, q1, 4.0, HEAT[0], 1.0);
                px::line(s, q0, q1, 2.0, col, 1.0);
            }
            if locked {
                let inner = closed(&circ(cam, mx, mz, 0.02, 32, 0.0, |_| r * 0.5));
                px::polyline(s, &inner, 4.0, HEAT[0], 1.0);
                px::polyline(s, &inner, 2.0, HEAT[3], 1.0);
            }
        }
        _ => {
            let col = if locked { N_PINK } else { N_AMBER };
            // a neon sign buzzing on when it locks: on, off, on
            let on = if locked && (0.04..0.09).contains(&since) {
                0.25
            } else {
                1.0
            };
            tube(s, &closed(&circ(cam, mx, mz, 0.02, 40, 0.0, |_| r)), col, on);
            let off = if locked { 0.0 } else { tq(t, 12.0) * 1.1 };
            for i in 0..8 {
                let a0 = off + i as f64 * TAU / 8.0;
                let pts: Vec<P2> = (0..=3)
                    .map(|k| polar(cam, mx, mz, a0 + 0.45 * TAU / 8.0 * k as f64 / 3.0, r * 0.6, 0.02))
                    .collect();
                tube(s, &pts, col, on);
            }
            for i in 0..4 {
                let a = PI / 4.0 + i as f64 * PI / 2.0;
                let d0 = if locked { r * 0.72 } else { r * 1.1 };
                tube(
                    s,
                    &[
                        polar(cam, mx, mz, a, d0, 0.02),
                        polar(cam, mx, mz, a, d0 + r * 0.22, 0.02),
                    ],
                    col,
                    on,
                );
            }
        }
    }
}

// ---------------------------------------------------------------- the landing on the floor
fn land_floor(st: u8, s: &mut Img<f32>, cam: &Cam, l: &Landed) {
    if l.age >= 0.24 {
        return;
    }
    let u = bold::ease_out(tq(l.age, 15.0) / 0.24);
    let rr = l.r * l.big * (0.35 + 0.95 * u);
    match st {
        1 => px::ink_polyline(s, &closed(&circ(cam, l.x, l.z, 0.02, 40, 0.0, |_| rr)), 2.0, WHITE, 1.0),
        2 => {
            let hex = closed(&circ(cam, l.x, l.z, 0.02, 6, 0.0, |_| rr));
            px::polyline(s, &hex, 4.0, B_EDGE, 1.0);
            px::polyline(s, &hex, 2.0, B_LIGHT, 1.0);
        }
        3 => {
            let ring = circ(cam, l.x, l.z, 0.02, 48, 0.0, |_| rr);
            let mut cells: Vec<(i64, i64)> = ring.iter().map(|&q| to_cell(q)).collect();
            cells.dedup();
            for (gx, gy) in cells {
                cell(s, gx, gy, WHITE, 1.0);
            }
        }
        4 => {
            if l.age < 0.08 {
                px::poly(s, &circ(cam, l.x, l.z, 0.02, 6, 0.0, |_| l.r * 0.7 * l.big), WHITE, 1.0);
            }
            let hex = closed(&circ(cam, l.x, l.z, 0.02, 12, 0.0, |_| rr));
            px::polyline(s, &hex, 3.0, B_LIGHT, 1.0);
        }
        5 => {
            // a white-hot splat that cools in steps
            let pts: Vec<P2> = (0..16)
                .map(|i| {
                    let a = i as f64 * TAU / 16.0;
                    let d = l.r * l.big * if i % 2 == 0 { 0.95 } else { 0.55 } * (0.8 + 0.4 * px::rnd(l.seed, i));
                    polar(cam, l.x, l.z, a, d * (0.5 + 0.5 * u), 0.02)
                })
                .collect();
            px::poly(s, &pts, heat(1.0 - l.age / 0.24 * 0.6), 1.0);
        }
        _ => tube(s, &closed(&circ(cam, l.x, l.z, 0.02, 40, 0.0, |_| rr)), N_YELLOW, 1.0),
    }
}

// ---------------------------------------------------------------- the crater on the floor
fn wob(seed: u64, a: f64, ts: f64) -> f64 {
    let ph = (seed % 97) as f64 * 0.37;
    1.0 + 0.07 * dmath::sin(3.0 * a + ts * 2.2 + ph) + 0.05 * dmath::sin(5.0 * a - ts * 3.1 + ph * 2.0)
}

fn crater(st: u8, s: &mut Img<f32>, cam: &Cam, c: &Crater, t: f64) {
    let (x, z, r, left) = (c.x, c.z, c.r, c.left);
    let ts = tq(t, 12.0);
    let seed = c.seed;
    match st {
        1 => {
            // a cel-shaded pool: a dark rim, gold, and a bright middle that shrinks as it sets
            let rim = circ(cam, x, z, 0.015, 28, 0.0, |a| r * wob(seed, a, ts));
            let cooled = left < 0.35;
            if cooled {
                // set: a dark stain inside an ink line, fading out
                px::poly(s, &rim, B_DEEP, 0.45);
                px::polyline(s, &closed(&rim), 2.6, INK, 1.0);
                let inner = circ(cam, x, z, 0.015, 28, 0.0, |a| r * 0.82 * wob(seed, a, ts));
                px::polyline(s, &closed(&inner), 2.0, B_DARK, 1.0);
            } else {
                px::ink_poly(s, &rim, B_DARK, 1.0);
                px::poly(
                    s,
                    &circ(cam, x, z, 0.015, 28, 0.0, |a| r * 0.78 * wob(seed, a, ts)),
                    B_MID,
                    1.0,
                );
                let core = 0.62 * ((left - 0.35) / 0.65).clamp(0.0, 1.0);
                if core > 0.12 {
                    let off = 0.12 * r;
                    px::poly(
                        s,
                        &circ(cam, x - off, z - off, 0.015, 20, 0.0, |a| {
                            r * core * wob(seed + 7, a, ts)
                        }),
                        B_LIGHT,
                        1.0,
                    );
                }
                // two glints
                for i in 0..2u64 {
                    let a = px::rnd(seed, i) * TAU + ts * 0.5;
                    let d = r * (0.3 + 0.25 * i as f64);
                    let q = polar(cam, x, z, a, d, 0.015);
                    px::line(s, (q.0 - 3.0, q.1), (q.0 + 3.0, q.1), 1.5, WHITE, 1.0);
                }
            }
        }
        2 => {
            // a faceted pool: a fan of flat triangles, darkening from the rim in as it sets
            let n = 10usize;
            let rr: Vec<f64> = (0..n).map(|i| r * (0.86 + 0.2 * px::rnd(seed, i as u64))).collect();
            let pts: Vec<P2> = (0..n)
                .map(|i| polar(cam, x, z, i as f64 * TAU / n as f64 + 0.2, rr[i], 0.015))
                .collect();
            let mid = at(cam, x, z, 0.015);
            let inner: Vec<P2> = (0..n)
                .map(|i| polar(cam, x, z, (i as f64 + 0.5) * TAU / n as f64 + 0.2, rr[i] * 0.5, 0.015))
                .collect();
            let la = -2.3;
            let fa = if left < 0.4 { 0.38 } else { 1.0 };
            for i in 0..n {
                let j = (i + 1) % n;
                let a = (i as f64 + 0.5) * TAU / n as f64 + 0.2;
                let d = dmath::cos(a - la);
                // outer facets (between the rim and the inner ring), then the inner ones
                let set = left < 0.4 || (left < 0.7 && i % 2 == 0);
                let tone_o = if set {
                    mixc(brass_tone(d - 0.6), B_DEEP, 0.6)
                } else {
                    brass_tone(d - 0.3)
                };
                px::poly(s, &[pts[i], pts[j], inner[i]], tone_o, fa);
                let prev = (i + n - 1) % n;
                px::poly(s, &[pts[i], inner[i], inner[prev]], mixc(tone_o, B_DEEP, 0.3), fa);
                let tone_i = if left < 0.4 { B_DEEP } else { brass_tone(d + 0.2) };
                px::poly(s, &[mid, inner[prev], inner[i]], tone_i, fa);
            }
            px::polyline(s, &closed(&pts), 2.0, B_EDGE, 1.0);
            for i in 0..n {
                px::line(s, pts[i], inner[i], 1.0, B_EDGE, 0.8);
            }
            // a glint sliding over the facets
            let g = (t / 0.7 + px::rnd(seed, 9)).fract();
            if g < 0.4 && left > 0.3 {
                let a = la + PI + (g - 0.2) * 2.0;
                let q = polar(cam, x, z, a, r * 0.45, 0.015);
                px::poly(
                    s,
                    &[(q.0, q.1 - 4.0), (q.0 + 2.0, q.1), (q.0, q.1 + 4.0), (q.0 - 2.0, q.1)],
                    WHITE,
                    1.0,
                );
            }
        }
        3 => {
            // a tile pool; it blinks before it goes, like an old game's pick-up
            if left < 0.2 && (tq(t, 8.0) * 8.0) as i64 % 2 == 1 {
                return;
            }
            let outer = circ(cam, x, z, 0.015, 24, 0.0, |a| r * wob(seed, a, tq(t, 6.0)));
            let mid = circ(cam, x, z, 0.015, 24, 0.0, |a| r * 0.72 * wob(seed, a, tq(t, 6.0)));
            let core_r = 0.45 * ((left - 0.3) / 0.7).clamp(0.0, 1.0);
            if left < 0.3 {
                // set: a checkered stain inside its ink edge, the old games' see-through
                cell_bands_ex(s, &[(outer, B_DARK)], true, 1.0, true);
                return;
            }
            let mut bands = vec![(outer, B_DARK), (mid, B_MID)];
            if core_r > 0.1 {
                bands.push((
                    circ(cam, x - 0.1 * r, z - 0.1 * r, 0.015, 16, 0.0, |_| r * core_r),
                    B_LIGHT,
                ));
            }
            cell_bands(s, &bands, true, 1.0);
        }
        4 => {
            // a low-poly pit: a broken lip of floor slabs pushed up round a faceted dish with molten brass at the
            // bottom. Lit from the upper left like everything else, so the dish's upper-left wall is in shade and
            // its lower-right wall catches the light (the other way round from a dome). It sets dark, then fades.
            const ROCK_L: V3 = [184.0, 168.0, 160.0];
            const ROCK_M: V3 = [120.0, 106.0, 110.0];
            const ROCK_D: V3 = [66.0, 54.0, 66.0];
            let n = 11usize;
            let set = left < 0.35;
            let fade = if set { (left / 0.35).clamp(0.0, 1.0) } else { 1.0 };
            if fade < 0.04 {
                return;
            }
            let to_l = (-0.6, -0.8);
            let ppu = bold::px_per_unit(cam, x, z, 0.0).max(1.0);
            let mid = at(cam, x, z, 0.0);
            let lit = |q0: P2, q1: P2, inward: bool| {
                let (mx, my) = ((q0.0 + q1.0) / 2.0 - mid.0, (q0.1 + q1.1) / 2.0 - mid.1);
                let l = dmath::hypot(mx, my).max(1e-6);
                let k = (mx * to_l.0 + my * to_l.1) / l;
                if inward { -k } else { k }
            };
            let ang = |i: usize| i as f64 * TAU / n as f64 + 0.25 * px::rnd(seed, i as u64 + 40);
            let ring = |i: usize, d: f64, y: f64| polar(cam, x, z, ang(i % n), d, y);
            let lift = 0.09 * fade;
            let pit: Vec<P2> = (0..n).map(|i| ring(i, r * 0.74, 0.0)).collect();
            let crest: Vec<P2> = (0..n).map(|i| ring(i, r * 0.9, lift)).collect();
            let outer: Vec<P2> = (0..n)
                .map(|i| ring(i, r * (1.1 + 0.22 * px::rnd(seed, i as u64 + 70)), 0.0))
                .collect();
            // the dish
            let pa = if set { 0.7 * fade } else { 1.0 };
            for i in 0..n {
                let (q0, q1) = (pit[i], pit[(i + 1) % n]);
                let k = lit(q0, q1, true);
                let tone = if set {
                    if k > 0.2 { B_DARK } else { B_DEEP }
                } else if k > 0.45 {
                    B_LIGHT
                } else if k > 0.0 {
                    B_MID
                } else if k > -0.5 {
                    B_DARK
                } else {
                    B_DEEP
                };
                px::poly(s, &[mid, q0, q1], tone, pa);
            }
            // molten brass at the bottom, shrinking as it sets
            let hot = ((left - 0.35) / 0.65).clamp(0.0, 1.0);
            if hot > 0.05 {
                let off = (0.08 * r * ppu, 0.06 * r * ppu);
                let c0 = (mid.0 + off.0, mid.1 + off.1);
                let core: Vec<P2> = (0..6)
                    .map(|i| {
                        let a = i as f64 * TAU / 6.0 + 0.4;
                        let q = polar(cam, x, z, a, r * 0.42 * (0.4 + 0.6 * hot), 0.0);
                        (q.0 - mid.0 + c0.0, q.1 - mid.1 + c0.1)
                    })
                    .collect();
                px::poly(s, &core, GOLD, 1.0);
                px::polyline(s, &closed(&core), 1.2, B_DARK, 1.0);
                let g = (c0.0 - 0.12 * r * ppu, c0.1 - 0.08 * r * ppu);
                px::poly(
                    s,
                    &[(g.0 - 2.0, g.1), (g.0, g.1 - 2.0), (g.0 + 2.0, g.1), (g.0, g.1 + 2.0)],
                    WHITE,
                    hot,
                );
            }
            // the lip: far slabs first
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &b| {
                let ya = crest[a].1 + crest[(a + 1) % n].1;
                let yb = crest[b].1 + crest[(b + 1) % n].1;
                ya.total_cmp(&yb)
            });
            let tone = |k: f64| {
                if k > 0.35 {
                    ROCK_L
                } else if k > -0.25 {
                    ROCK_M
                } else {
                    ROCK_D
                }
            };
            for i in order {
                let j = (i + 1) % n;
                let inner = [pit[i], pit[j], crest[j], crest[i]];
                let out = [crest[i], crest[j], outer[j], outer[i]];
                px::poly(s, &inner, tone(lit(pit[i], pit[j], true)), fade);
                px::poly(s, &out, tone(lit(outer[i], outer[j], false)), fade);
                px::polyline(s, &[outer[i], crest[i], pit[i]], 1.0, INK, 0.55 * fade);
            }
            px::polyline(s, &closed(&outer), 1.5, INK, fade);
            px::polyline(s, &closed(&crest), 1.0, ROCK_L, 0.8 * fade);
        }
        5 => {
            // it cools down the heat ladder: white, yellow, orange, red, then a dark crust with glowing cracks
            let h = left * 1.05;
            let bands = [(1.0, h - 0.34), (0.74, h - 0.17), (0.46, h)];
            for (k, (rf, hh)) in bands.iter().enumerate() {
                let poly = circ(cam, x, z, 0.015, 24, 0.0, |a| r * rf * wob(seed + k as u64, a, ts));
                if k == 0 {
                    px::poly(
                        s,
                        &circ(cam, x, z, 0.015, 24, 0.0, |a| r * 1.06 * wob(seed, a, ts)),
                        HEAT[0],
                        1.0,
                    );
                }
                if *hh > 0.05 {
                    px::poly(s, &poly, heat(*hh), 1.0);
                } else if k == 0 {
                    px::poly(s, &poly, HEAT[0], 1.0);
                }
            }
            if left < 0.45 {
                for i in 0..5u64 {
                    let a = px::rnd(seed, i) * TAU;
                    let q0 = polar(cam, x, z, a, r * 0.1, 0.015);
                    let q1 = polar(cam, x, z, a + 0.25 * (px::rnd(seed, i + 9) - 0.5), r * 0.55, 0.015);
                    let q2 = polar(cam, x, z, a - 0.2, r * 0.85, 0.015);
                    px::polyline(s, &[q0, q1, q2], 1.5, heat(0.55 + left * 0.6), 1.0);
                }
            }
        }
        _ => {
            // a dark pool with a neon rim; the neon flickers out as it goes, like a dying sign
            let rim = circ(cam, x, z, 0.015, 28, 0.0, |a| r * wob(seed, a, ts));
            px::poly(s, &rim, [26.0, 12.0, 34.0], 0.62);
            let on = if left > 0.3 {
                1.0
            } else {
                let k = (t * 14.0 * (1.5 - left)).floor() as u64;
                if px::rnd(seed, k) < 0.25 + 2.0 * left {
                    1.0
                } else {
                    0.15
                }
            };
            tube(s, &closed(&rim), N_AMBER, on);
            let wig: Vec<P2> = (0..=6)
                .map(|i| {
                    let a = -2.4 + i as f64 * 0.25;
                    polar(
                        cam,
                        x,
                        z,
                        a,
                        r * (0.55 + 0.06 * if i % 2 == 0 { 1.0 } else { -1.0 }),
                        0.015,
                    )
                })
                .collect();
            tube(s, &wig, N_YELLOW, on * (left * 3.0).min(1.0));
        }
    }
}

/// What a crater shows above the floor: a bubble now and then.
fn crater_top(st: u8, img: &mut Pic, cam: &Cam, c: &Crater, t: f64, drawn: &[DrawnBall]) {
    if c.left < 0.35 {
        return;
    }
    let w = (c.age / 0.8 + px::rnd(c.seed, 5)).fract();
    let n = (c.age / 0.8 + px::rnd(c.seed, 5)).floor() as u64;
    if w > 0.45 {
        return;
    }
    let a = px::rnd(c.seed, n + 30) * TAU;
    let d = c.r * 0.5 * px::rnd(c.seed, n + 60);
    let q = polar(cam, c.x, c.z, a, d, 0.02);
    if drawn.iter().any(|b| dmath::hypot(q.0 - b.s.0, q.1 - b.s.1) < b.rp) {
        return;
    }
    let u = tq(w, 12.0) / 0.45;
    match st {
        1 => px::ink_ring(img, q, 2.0 + 5.0 * u, 1.0, B_LIGHT, 1.0),
        3 => {
            let (gx, gy) = to_cell(q);
            if u < 0.5 {
                cell(img, gx, gy, B_LIGHT, 1.0);
            } else {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    cell(img, gx + dx, gy + dy, B_LIGHT, 1.0);
                }
            }
        }
        5 => {
            let up = 14.0 * u;
            sq(img, (q.0, q.1 - up), 1.0, heat(0.9 - u * 0.4), 1.0);
            sq(img, (q.0 + 3.0, q.1 - up * 0.7 - 2.0), 1.0, heat(0.8), 1.0);
        }
        _ => {}
    }
    let _ = t;
}

// ---------------------------------------------------------------- the blast's scorch on the floor
fn fan_pts(cam: &Cam, b: &Blast, wide: f64, y: f64, d0: f64, dist: &dyn Fn(usize, f64) -> f64) -> Vec<P2> {
    let (ca, sa) = (dmath::cos(b.ang), dmath::sin(b.ang));
    let mut pts = vec![at(cam, b.x + d0 * ca + 0.2 * sa, b.z + d0 * sa - 0.2 * ca, y)];
    for j in 0..=24usize {
        let w = j as f64 / 24.0;
        let a = b.ang + b.half * wide * (2.0 * w - 1.0);
        pts.push(polar(cam, b.x, b.z, a, dist(j, w).max(d0), y));
    }
    pts.push(at(cam, b.x + d0 * ca - 0.2 * sa, b.z + d0 * sa + 0.2 * ca, y));
    pts
}

fn scorch(st: u8, s: &mut Img<f32>, cam: &Cam, b: &Blast) {
    if !(0.1..1.4).contains(&b.age) {
        return;
    }
    let a = if b.age < 0.8 { 0.34 } else { 0.18 };
    let reach = b.reach * 0.92;
    let pts = fan_pts(cam, b, 0.95, 0.012, 0.6, &|j, w| {
        let bow = 0.55 + 0.45 * dmath::cos((w - 0.5) * PI);
        reach * bow * if j % 2 == 0 { 1.0 } else { 0.86 }
    });
    if st == 3 {
        cell_bands(s, &[(pts.clone(), SHADOW)], false, a);
    } else {
        px::poly(s, &pts, SHADOW, a);
    }
    if st == 5 && b.age < 0.7 {
        // its far edge still glowing
        let edge: Vec<P2> = pts[1..pts.len() - 1].to_vec();
        px::polyline(s, &edge, 2.0, heat(0.62 - b.age * 0.5), 1.0);
    }
}

// ---------------------------------------------------------------- the point-blank blast
fn blast(st: u8, img: &mut Pic, cam: &Cam, b: &Blast) {
    let ag = tq(b.age, 15.0);
    let grow = bold::ease_out((ag / 0.1).min(1.0));
    let shrink = ((ag - 0.26) / 0.16).clamp(0.0, 1.0);
    let step = (ag * 15.0) as u64;
    let lick = |j: usize, layer: u64| 0.8 + 0.2 * px::rnd(b.seed + step * 31, j as u64 + 40 * layer);
    let bow = |w: f64| 0.5 + 0.5 * dmath::cos((w - 0.5) * PI);
    let d0 = 0.62 + shrink * b.reach * 0.6;
    let reach = |len: f64, j: usize, w: f64, layer: u64| {
        let tooth = if j.is_multiple_of(2) { 1.0 } else { 0.7 };
        0.62 + (b.reach - 0.62) * grow * len * tooth * lick(j, layer) * bow(w)
    };
    match st {
        1 | 5 => {
            let cols: [V3; 4] = if st == 1 {
                [F_RED, F_ORANGE, F_YELLOW, WHITE]
            } else {
                [HEAT[2], HEAT[3], HEAT[4], HEAT[5]]
            };
            for (layer, (col, len, wide)) in [
                (cols[0], 1.0, 1.0),
                (cols[1], 0.8, 0.8),
                (cols[2], 0.58, 0.55),
                (cols[3], 0.34, 0.3),
            ]
            .into_iter()
            .enumerate()
            {
                let pts = fan_pts(cam, b, wide, 0.45, d0, &|j, w| reach(len, j, w, layer as u64));
                if layer == 0 {
                    if st == 1 {
                        px::ink_poly(img, &pts, col, 1.0);
                    } else {
                        let mut c = pts.clone();
                        c.push(pts[0]);
                        px::polyline(img, &c, 3.0, HEAT[1], 1.0);
                        px::poly(img, &pts, col, 1.0);
                    }
                } else {
                    px::poly(img, &pts, col, 1.0);
                }
            }
            // square embers
            for i in 0..8u64 {
                let w = ((ag * 3.0 + px::rnd(b.seed, i)) % 1.0).abs();
                let a = b.ang + b.half * 0.8 * (px::rnd(b.seed, i + 9) * 2.0 - 1.0);
                let q = polar(cam, b.x, b.z, a, 0.8 + b.reach * w, 0.5 + 0.5 * w);
                sq(img, q, 1.5, if i % 2 == 0 { cols[2] } else { cols[1] }, 1.0);
            }
        }
        2 => {
            // a fan of long cut-glass spikes, each split light and dark
            for i in 0..7u64 {
                let w = (i as f64 + 0.5) / 7.0;
                let a = b.ang + b.half * 0.92 * (2.0 * w - 1.0);
                let len =
                    (0.62 + (b.reach - 0.62) * grow * (0.7 + 0.3 * px::rnd(b.seed, i)) * bow(w)) * (1.0 - 0.6 * shrink);
                let da = 0.11;
                let (b1, b2, bm) = (
                    polar(cam, b.x, b.z, a - da, d0, 0.45),
                    polar(cam, b.x, b.z, a + da, d0, 0.45),
                    polar(cam, b.x, b.z, a, d0, 0.45),
                );
                let tip = polar(cam, b.x, b.z, a, len.max(d0 + 0.1), 0.45);
                px::poly(img, &[b1, b2, tip], RED_DK, 1.0);
                px::poly(img, &[b1, bm, tip], F_YELLOW, 1.0);
                px::poly(img, &[bm, b2, tip], F_ORANGE, 1.0);
                px::polyline(img, &[b1, tip, b2], 1.0, RED_DK, 1.0);
                let tip_in = polar(cam, b.x, b.z, a, d0 + (len - d0) * 0.35, 0.45);
                px::poly(img, &[b1, bm, tip_in], WHITE, 1.0);
            }
        }
        3 => {
            // blocky flame tiles
            let bands = |len: f64, layer: u64| {
                fan_pts(cam, b, 1.0 - 0.2 * layer as f64, 0.45, d0, &|j, w| {
                    reach(len, j, w, layer)
                })
            };
            let polys = vec![
                (bands(1.0, 0), F_RED),
                (bands(0.78, 1), F_ORANGE),
                (bands(0.55, 2), F_YELLOW),
                (bands(0.3, 3), WHITE),
            ];
            cell_bands(img, &polys, true, 1.0);
        }
        4 => {
            // low-poly flame spikes lying on the air: each a pyramid with a lit face and a dark one
            for i in 0..5u64 {
                let w = (i as f64 + 0.5) / 5.0;
                let a = b.ang + b.half * 0.85 * (2.0 * w - 1.0);
                let len = (0.62 + (b.reach - 0.62) * grow * (0.75 + 0.25 * px::rnd(b.seed + step, i)) * bow(w))
                    * (1.0 - 0.6 * shrink);
                let base = |da: f64, y: f64| polar(cam, b.x, b.z, a + da, d0, y);
                let tip = polar(cam, b.x, b.z, a, len.max(d0 + 0.1), 0.45);
                let (l, r, top, bot) = (base(-0.16, 0.45), base(0.16, 0.45), base(0.0, 0.7), base(0.0, 0.22));
                px::ink_poly(img, &[l, top, r, bot, tip], F_RED, 1.0);
                px::poly(img, &[l, top, tip], F_YELLOW, 1.0);
                px::poly(img, &[top, r, tip], F_ORANGE, 1.0);
                px::poly(img, &[l, bot, tip], F_RED, 1.0);
            }
        }
        _ => {
            let on = if (0.06..0.1).contains(&b.age) { 0.3 } else { 1.0 };
            let outer = fan_pts(cam, b, 1.0, 0.45, d0, &|j, w| reach(1.0, j, w, 0));
            tube_air(img, &closed(&outer), N_PINK, on);
            let inner = fan_pts(cam, b, 0.6, 0.45, d0, &|j, w| reach(0.6, j, w, 1));
            tube_air(img, &closed(&inner), N_YELLOW, on);
        }
    }
}

// ---------------------------------------------------------------- the bell's puff as a shell leaves
fn launch(st: u8, img: &mut Pic, cam: &Cam, l: &Launch) {
    let ag = tq(l.age, 12.0);
    if ag >= 0.42 {
        return;
    }
    let u = ag / 0.42;
    let y = R * 2.0 + 0.8 * bold::ease_out(u);
    let c = at(cam, l.x, l.z, y);
    let ppu = bold::px_per_unit(cam, l.x, l.z, y);
    match st {
        1 => {
            if ag < 0.09 {
                px::ink_star(img, at(cam, l.x, l.z, R * 1.8), 12.0, 5.0, 8, 0.3, WHITE, 1.0);
            }
            let rr = (0.18 + 0.32 * bold::ease_out(u)) * ppu;
            px::ink_ring(img, c, rr, 3.0 * (1.0 - 0.5 * u), WHITE, 1.0);
            for i in 0..3u64 {
                let a = px::rnd(l.seed, i) * TAU;
                let q = (c.0 + dmath::cos(a) * rr * 1.3, c.1 + dmath::sin(a) * rr * 0.6 - 4.0 * u);
                px::ink_disc(img, q, 4.0 * (1.0 - u) + 1.0, SMOKE, 1.0);
            }
        }
        2 => {
            if ag < 0.09 {
                let q = at(cam, l.x, l.z, R * 1.8);
                px::poly(
                    img,
                    &[(q.0, q.1 - 9.0), (q.0 + 5.0, q.1), (q.0, q.1 + 9.0), (q.0 - 5.0, q.1)],
                    WHITE,
                    1.0,
                );
            }
            for i in 0..6u64 {
                let a = i as f64 * TAU / 6.0 + px::rnd(l.seed, i);
                let d = (6.0 + 26.0 * bold::ease_out(u)) * (0.7 + 0.3 * px::rnd(l.seed, i + 7));
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.7);
                let k = 4.0 * (1.0 - u) + 1.5;
                let tri = [(q.0, q.1 - k), (q.0 + k, q.1 + k * 0.7), (q.0 - k, q.1 + k * 0.7)];
                px::poly(img, &tri, if i % 2 == 0 { B_LIGHT } else { B_DARK }, 1.0);
                px::polyline(img, &closed(&tri), 1.0, B_EDGE, 1.0);
            }
        }
        3 => {
            if ag < 0.09 {
                let (gx, gy) = to_cell(at(cam, l.x, l.z, R * 1.8));
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    cell(img, gx + dx, gy + dy, WHITE, 1.0);
                }
            }
            for i in 0..4i64 {
                let a = i as f64 * TAU / 4.0 + 0.6;
                let d = 4.0 + 18.0 * u;
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6);
                let (gx, gy) = to_cell(q);
                let big = u < 0.5;
                cell(img, gx, gy, if big { SMOKE } else { SMOKE_DK }, 1.0);
                if big {
                    cell(img, gx + 1, gy, SMOKE, 1.0);
                    cell(img, gx, gy + 1, SMOKE_DK, 1.0);
                    cell(img, gx + 1, gy + 1, SMOKE_DK, 1.0);
                }
            }
        }
        4 => {
            for i in 0..2u64 {
                let q = (c.0 + (i as f64 - 0.5) * 12.0 * (1.0 + u), c.1 - 6.0 * u * i as f64);
                let rr = (5.0 + 5.0 * u) * (1.0 - 0.3 * i as f64);
                let hex: Vec<P2> = (0..6)
                    .map(|k| {
                        let a = k as f64 * TAU / 6.0 + 0.3;
                        (q.0 + rr * dmath::cos(a), q.1 + rr * dmath::sin(a))
                    })
                    .collect();
                px::ink_poly(img, &hex, SMOKE_DK, 1.0);
                let top = [hex[3], hex[4], hex[5], hex[0]];
                px::poly(img, &top, SMOKE, 1.0);
            }
        }
        5 => {
            if ag < 0.1 {
                px::disc(img, at(cam, l.x, l.z, R * 1.8), 9.0, HEAT[5], 1.0);
                px::ring(img, at(cam, l.x, l.z, R * 1.8), 11.0, 3.0, HEAT[3], 1.0);
            }
            for i in 0..6u64 {
                let a = -PI / 2.0 + (px::rnd(l.seed, i) - 0.5) * 2.4;
                let d = 30.0 * u * (0.6 + 0.4 * px::rnd(l.seed, i + 3));
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d + 30.0 * u * u);
                sq(img, q, 1.0, heat(0.9 - u * 0.5), 1.0);
            }
            sq(img, (c.0, c.1 - 4.0), 4.0 * (1.0 - u) + 1.0, SMOKE_DK, 1.0);
        }
        _ => {
            let rr = (0.15 + 0.35 * bold::ease_out(u)) * ppu;
            let ring: Vec<P2> = (0..=16)
                .map(|k| {
                    let a = k as f64 * TAU / 16.0;
                    (c.0 + rr * dmath::cos(a), c.1 + rr * 0.55 * dmath::sin(a))
                })
                .collect();
            tube_air(img, &ring, N_AMBER, 1.0 - u * 0.5);
        }
    }
}

// ---------------------------------------------------------------- the landing above the floor
fn burst<S: Surface + ?Sized>(st: u8, img: &mut S, cam: &Cam, l: &Landed) {
    let ag = tq(l.age, 12.0);
    let u = ag / 0.55;
    if u >= 1.0 {
        return;
    }
    let c = at(cam, l.x, l.z, 0.15);
    let ppu = bold::px_per_unit(cam, l.x, l.z, 0.15);
    let size = l.r * l.big * ppu;
    match st {
        1 => {
            // BOOM: a jagged comic star that grows in three steps, then three puffs; brass drops fly
            if u < 0.5 {
                let rr = size
                    * 0.85
                    * (0.75 + 0.25 * (u / 0.15).min(1.0))
                    * (1.0 - ((u - 0.35) / 0.15).clamp(0.0, 1.0) * 0.5);
                let pts: Vec<P2> = (0..14)
                    .map(|i| {
                        let a = i as f64 * TAU / 14.0 + l.seed as f64 * 0.01;
                        let k = if i % 2 == 0 { 1.0 } else { 0.55 } * (0.8 + 0.35 * px::rnd(l.seed, i));
                        (c.0 + dmath::cos(a) * rr * k, c.1 + dmath::sin(a) * rr * k * 0.8)
                    })
                    .collect();
                px::ink_poly(img, &pts, F_YELLOW, 1.0);
                let inner: Vec<P2> = pts
                    .iter()
                    .map(|q| (c.0 + (q.0 - c.0) * 0.62, c.1 + (q.1 - c.1) * 0.62))
                    .collect();
                px::poly(img, &inner, F_ORANGE, 1.0);
                let core: Vec<P2> = pts
                    .iter()
                    .map(|q| (c.0 + (q.0 - c.0) * 0.32, c.1 + (q.1 - c.1) * 0.32))
                    .collect();
                px::poly(img, &core, WHITE, 1.0);
            } else {
                for i in 0..3u64 {
                    let a = px::rnd(l.seed, i + 20) * TAU;
                    let q = (
                        c.0 + dmath::cos(a) * size * 0.45,
                        c.1 + dmath::sin(a) * size * 0.3 - 10.0 * u,
                    );
                    px::ink_disc(img, q, size * 0.2 * (1.2 - u), SMOKE, 1.0);
                }
            }
            for i in 0..8u64 {
                let a = px::rnd(l.seed, i + 30) * TAU;
                let d = size * (0.4 + 0.8 * u) * (0.6 + 0.4 * px::rnd(l.seed, i + 50));
                let y = 1.6 * 4.0 * u * (1.0 - u) * (0.5 + 0.5 * px::rnd(l.seed, i + 70)) * ppu;
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6 - y);
                px::ink_disc(img, q, 3.0 * (1.0 - 0.5 * u), B_MID, 1.0);
                px::disc(img, (q.0 - 1.0, q.1 - 1.0), 1.0, B_LIGHT, 1.0);
            }
        }
        2 => {
            if u < 0.18 {
                let rr = size * (0.4 + 0.6 * u / 0.18);
                let pts: Vec<P2> = (0..12)
                    .map(|i| {
                        let a = i as f64 * TAU / 12.0;
                        let k = if i % 2 == 0 { 1.0 } else { 0.25 };
                        (c.0 + dmath::cos(a) * rr * k, c.1 + dmath::sin(a) * rr * k * 0.8)
                    })
                    .collect();
                px::poly(img, &pts, WHITE, 1.0);
            }
            for i in 0..12u64 {
                let a = px::rnd(l.seed, i + 30) * TAU;
                let d = size * (0.2 + 0.9 * u) * (0.6 + 0.4 * px::rnd(l.seed, i + 50));
                let y = 1.8 * 4.0 * u * (1.0 - u) * (0.4 + 0.6 * px::rnd(l.seed, i + 70)) * ppu;
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6 - y);
                let k = 5.0 * (1.0 - 0.6 * u);
                let rot = a + ag * 9.0 * (1.0 + px::rnd(l.seed, i));
                let tri: Vec<P2> = (0..3)
                    .map(|m| {
                        let aa = rot + m as f64 * TAU / 3.0;
                        (
                            q.0 + dmath::cos(aa) * k * if m == 0 { 1.4 } else { 1.0 },
                            q.1 + dmath::sin(aa) * k,
                        )
                    })
                    .collect();
                let lit = dmath::sin(rot * 2.0) > 0.0;
                px::poly(img, &tri, if lit { B_LIGHT } else { B_DARK }, 1.0);
                px::polyline(img, &closed(&tri), 1.0, B_EDGE, 1.0);
            }
        }
        3 => {
            // an 8-bit explosion in frames: a white blob, a yellow ring, an orange broken ring, grey smoke
            let (gx, gy) = to_cell(c);
            let n = (size / G * 0.9).max(3.0) as i64;
            let frame = (u * 6.0) as i64;
            for dy in -n..=n {
                for dx in -n..=n {
                    let d = (dx.abs() + dy.abs()) as f64 / n as f64;
                    let col = match frame {
                        0 => (d < 0.4).then_some(WHITE),
                        1 => (d < 0.4).then_some(WHITE).or((d < 0.7).then_some(F_YELLOW)),
                        2 => (d < 0.3).then_some(F_YELLOW).or((d < 0.85).then_some(F_ORANGE)),
                        3 => ((0.5..1.0).contains(&d) && (dx + dy) % 2 == 0).then_some(F_RED),
                        _ => ((0.6..1.1).contains(&d) && (dx * 3 + dy * 5).rem_euclid(4) == 0).then_some(SMOKE_DK),
                    };
                    if let Some(col) = col {
                        cell(img, gx + dx, gy + dy - if frame >= 4 { frame - 3 } else { 0 }, col, 1.0);
                    }
                }
            }
            for i in 0..6u64 {
                let a = px::rnd(l.seed, i + 30) * TAU;
                let d = size * (0.3 + 0.9 * u);
                let y = 1.4 * 4.0 * u * (1.0 - u) * ppu;
                cell(
                    img,
                    to_cell((c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6 - y)).0,
                    to_cell((c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6 - y)).1,
                    B_MID,
                    1.0,
                );
            }
        }
        4 => {
            // a crown of flat-shaded spikes rises and falls; cubes of brass tumble out
            if u < 0.1 {
                px::poly(img, &circ(cam, l.x, l.z, 0.05, 6, 0.0, |_| l.r * 0.5), WHITE, 1.0);
            }
            let up = dmath::sin(PI * (u / 0.7).min(1.0));
            let n = 10usize;
            let mut spikes: Vec<(f64, usize)> = (0..n)
                .map(|i| (polar(cam, l.x, l.z, i as f64 * TAU / n as f64, l.r * 0.5, 0.0).1, i))
                .collect();
            spikes.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, i) in spikes {
                let a = i as f64 * TAU / n as f64 + px::rnd(l.seed, 1);
                let rb = l.r * (0.3 + 0.3 * bold::ease_out(u)) * l.big;
                let h = 0.9 * up * l.big * (0.6 + 0.4 * px::rnd(l.seed, i as u64 + 3));
                if h < 0.03 {
                    continue;
                }
                let (b1, b2, bm) = (
                    polar(cam, l.x, l.z, a - 0.2, rb, 0.02),
                    polar(cam, l.x, l.z, a + 0.2, rb, 0.02),
                    polar(cam, l.x, l.z, a, rb + 0.08, 0.02),
                );
                let tip = polar(cam, l.x, l.z, a, rb + 0.25, h);
                px::ink_poly(img, &[b1, bm, b2, tip], B_DARK, 1.0);
                px::poly(
                    img,
                    &[b1, bm, tip],
                    if dmath::cos(a + 2.3) > 0.0 { B_LIGHT } else { B_MID },
                    1.0,
                );
            }
            for i in 0..5u64 {
                let a = px::rnd(l.seed, i + 30) * TAU;
                let d = l.r * (0.3 + 1.0 * u) * (0.6 + 0.4 * px::rnd(l.seed, i + 50));
                let y = 1.8 * 4.0 * u * (1.0 - u) * (0.5 + 0.5 * px::rnd(l.seed, i + 70)) + 0.05;
                let q = polar(cam, l.x, l.z, a, d, y);
                let k = 4.0 * (1.0 - 0.4 * u);
                let rot = ag * 8.0 + i as f64;
                let (cr, sr) = (dmath::cos(rot) * k, dmath::sin(rot) * k);
                // a little cube: its top and two sides
                let top = [
                    (q.0, q.1 - k),
                    (q.0 + cr, q.1 - k + sr * 0.5),
                    (q.0 + cr - sr, q.1 - k + sr * 0.5 + cr * 0.5),
                    (q.0 - sr, q.1 - k + cr * 0.5),
                ];
                let side = [top[3], top[2], (top[2].0, top[2].1 + k), (top[3].0, top[3].1 + k)];
                let side2 = [top[2], top[1], (top[1].0, top[1].1 + k), (top[2].0, top[2].1 + k)];
                px::ink_poly(img, &[top[0], top[1], side2[2], side[2], side[3], top[3]], B_DEEP, 1.0);
                px::poly(img, &side, B_DARK, 1.0);
                px::poly(img, &side2, B_MID, 1.0);
                px::poly(img, &top, B_LIGHT, 1.0);
            }
        }
        5 => {
            // a molten splash: droplets down the heat ladder, sparks that fall
            for i in 0..12u64 {
                let a = i as f64 * TAU / 12.0 + px::rnd(l.seed, 1);
                let d = size * (0.25 + 0.55 * bold::ease_out(u)) * (0.7 + 0.3 * px::rnd(l.seed, i + 5));
                let y = 0.9 * dmath::sin(PI * (u / 0.75).min(1.0)) * (0.6 + 0.4 * px::rnd(l.seed, i + 3)) * l.big * ppu;
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6 - y);
                let k = 3.0 * (1.0 - 0.5 * u);
                px::poly(
                    img,
                    &[(q.0, q.1 - k * 1.6), (q.0 + k, q.1), (q.0, q.1 + k), (q.0 - k, q.1)],
                    heat(0.95 - u * 0.6 - 0.15 * (i % 3) as f64),
                    1.0,
                );
            }
            for i in 0..14u64 {
                let a = px::rnd(l.seed, i + 30) * TAU;
                let d = size * 1.6 * u * (0.5 + 0.5 * px::rnd(l.seed, i + 50));
                let y = (2.5 * u - 5.0 * u * u) * (0.5 + 0.5 * px::rnd(l.seed, i + 70)) * ppu;
                let q = (c.0 + dmath::cos(a) * d, c.1 + dmath::sin(a) * d * 0.6 - y);
                sq(img, q, 1.0, heat(1.0 - u * 0.7), 1.0);
            }
        }
        _ => {
            // neon spokes fly out, a ring with them
            let on = if (0.2..0.24).contains(&l.age) { 0.35 } else { 1.0 };
            for i in 0..8u64 {
                let a = i as f64 * TAU / 8.0 + 0.2;
                let d0 = size * (0.35 + 1.3 * bold::ease_out(u));
                let d1 = d0 + size * 0.7 * (1.0 - u);
                let p0 = (c.0 + dmath::cos(a) * d0, c.1 + dmath::sin(a) * d0 * 0.6);
                let p1 = (c.0 + dmath::cos(a) * d1, c.1 + dmath::sin(a) * d1 * 0.6);
                tube_air(img, &[p0, p1], if i % 2 == 0 { N_YELLOW } else { N_PINK }, on);
            }
            if u < 0.5 {
                let rr = size * 0.95 * (1.0 - 0.6 * u);
                let star: Vec<P2> = (0..=8)
                    .map(|k| {
                        let a = k as f64 * TAU / 8.0;
                        let kk = if k % 2 == 0 { 1.0 } else { 0.4 };
                        (c.0 + dmath::cos(a) * rr * kk, c.1 + dmath::sin(a) * rr * kk * 0.7)
                    })
                    .collect();
                tube_air(img, &star, N_YELLOW, on);
            }
        }
    }
}

// ---------------------------------------------------------------- the shell in the air
/// The 8-bit cannonball: ink, light, brass, dark.
const SPRITE: [&str; 7] = [
    "..KKK..", ".KLLMK.", "KLLMMMK", "KLMMMDK", "KMMMDDK", ".KMDDK.", "..KKK..",
];

fn shell(st: u8, img: &mut Pic, cam: &Cam, fl: &Fly, t: f64) {
    let (c, dir, rp) = (fl.c, fl.dir, fl.rp);
    let back = |dt: f64| {
        let q = shell_pos(&fl.sh, t - dt);
        (q.3 > 0.0).then(|| at(cam, q.0, q.1, q.2))
    };
    let nrm = (-dir.1, dir.0);
    match st {
        1 => {
            // speed lines, two comic puffs, and a brass cannonball in three tones with its band
            for i in [-1.0f64, 0.0, 1.0] {
                let o = (nrm.0 * i * rp * 0.6, nrm.1 * i * rp * 0.6);
                let l0 = rp * 1.5;
                let l1 = rp * (3.4 - 0.7 * i.abs());
                px::ink_line(
                    img,
                    (c.0 - dir.0 * l0 + o.0, c.1 - dir.1 * l0 + o.1),
                    (c.0 - dir.0 * l1 + o.0, c.1 - dir.1 * l1 + o.1),
                    1.5,
                    WHITE,
                    1.0,
                );
            }
            for (n, dt) in [0.11, 0.2].into_iter().enumerate() {
                if let Some(q) = back(dt) {
                    px::ink_disc(img, q, rp * (0.55 - 0.18 * n as f64), SMOKE, 1.0);
                }
            }
            px::disc(img, c, rp + 1.6, INK, 1.0);
            px::disc(img, c, rp, B_DARK, 1.0);
            px::disc(img, (c.0 - rp * 0.18, c.1 - rp * 0.18), rp * 0.8, B_MID, 1.0);
            let spin = tq(t, 12.0) * 14.0 + fl.sh.j as f64;
            let (sa, ca) = (dmath::sin(spin), dmath::cos(spin));
            px::line(
                img,
                (c.0 - ca * rp * 0.95, c.1 - sa * rp * 0.95),
                (c.0 + ca * rp * 0.95, c.1 + sa * rp * 0.95),
                2.0,
                B_DEEP,
                1.0,
            );
            px::disc(img, (c.0 - rp * 0.4, c.1 - rp * 0.42), rp * 0.26, B_LIGHT, 1.0);
            px::disc(img, (c.0 - rp * 0.48, c.1 - rp * 0.5), rp * 0.1, WHITE, 1.0);
        }
        2 => {
            for (n, dt) in [0.06, 0.12, 0.18].into_iter().enumerate() {
                if let Some(q) = back(dt) {
                    let k = rp * (0.5 - 0.12 * n as f64);
                    let rot = t * 10.0 + n as f64;
                    let tri: Vec<P2> = (0..3)
                        .map(|m| {
                            let a = rot + m as f64 * TAU / 3.0;
                            (q.0 + dmath::cos(a) * k, q.1 + dmath::sin(a) * k)
                        })
                        .collect();
                    px::poly(img, &tri, if n % 2 == 0 { B_LIGHT } else { B_DARK }, 1.0);
                    px::polyline(img, &closed(&tri), 1.0, B_EDGE, 1.0);
                }
            }
            let k = rp * 0.95;
            let verts = [
                [1.6 * k, 0.0, 0.0],
                [-1.15 * k, 0.0, 0.0],
                [0.0, k, 0.0],
                [0.0, -k, 0.0],
                [0.0, 0.0, k],
                [0.0, 0.0, -k],
            ];
            let faces: Vec<Vec<usize>> = vec![
                vec![0, 2, 4],
                vec![0, 4, 3],
                vec![0, 3, 5],
                vec![0, 5, 2],
                vec![1, 4, 2],
                vec![1, 3, 4],
                vec![1, 5, 3],
                vec![1, 2, 5],
            ];
            let roll = tq(t, 12.0) * 9.0 + fl.sh.j as f64;
            solid(
                img,
                c,
                dir,
                roll,
                &verts,
                &faces,
                &|d, _| brass_tone(d),
                Some(B_EDGE),
                &[],
            );
        }
        3 => {
            // stepped along its arc at 15 steps a second, on the cell grid; three square puffs behind
            let ts = tq(t, 15.0);
            let q = shell_pos(&fl.sh, ts);
            let cq = at(cam, q.0, q.1, q.2);
            for (n, dt) in [0.08, 0.16, 0.24].into_iter().enumerate() {
                let b = shell_pos(&fl.sh, ts - dt);
                if b.3 > 0.0 {
                    let (gx, gy) = to_cell(at(cam, b.0, b.1, b.2));
                    let col = if n == 0 { SMOKE } else { SMOKE_DK };
                    cell(img, gx, gy, col, 1.0);
                    if n == 0 {
                        cell(img, gx + 1, gy, col, 1.0);
                        cell(img, gx, gy + 1, col, 1.0);
                        cell(img, gx + 1, gy + 1, SMOKE_DK, 1.0);
                    }
                }
            }
            let (gx, gy) = to_cell(cq);
            for (row, line) in SPRITE.iter().enumerate() {
                for (col, ch) in line.chars().enumerate() {
                    let c = match ch {
                        'K' => INK,
                        'L' => B_LIGHT,
                        'M' => B_MID,
                        'D' => B_DARK,
                        _ => continue,
                    };
                    cell(img, gx + col as i64 - 3, gy + row as i64 - 3, c, 1.0);
                }
            }
        }
        4 => {
            // a finned mortar bomb, flat-shaded, nose first, rolling; two low-poly puffs behind
            for (n, dt) in [0.1, 0.18].into_iter().enumerate() {
                if let Some(q) = back(dt) {
                    let rr = rp * (0.5 - 0.15 * n as f64);
                    let hex: Vec<P2> = (0..6)
                        .map(|k| {
                            let a = k as f64 * TAU / 6.0 + 0.3;
                            (q.0 + rr * dmath::cos(a), q.1 + rr * dmath::sin(a))
                        })
                        .collect();
                    px::ink_poly(img, &hex, SMOKE_DK, 1.0);
                    px::poly(img, &[hex[3], hex[4], hex[5], hex[0]], SMOKE, 1.0);
                }
            }
            let k = rp * 0.95;
            let rings = [
                (-1.5, 0.22),
                (-1.0, 0.5),
                (-0.2, 0.66),
                (0.6, 0.58),
                (1.15, 0.32),
                (1.45, 0.0),
            ];
            let sides = 8usize;
            let mut verts: Vec<V3s> = Vec::new();
            for &(x, r) in &rings {
                for s in 0..sides {
                    let a = s as f64 * TAU / sides as f64;
                    verts.push([x * k, r * k * dmath::cos(a), r * k * dmath::sin(a)]);
                }
            }
            let idx = |ri: usize, s: usize| ri * sides + s % sides;
            let mut faces: Vec<Vec<usize>> = Vec::new();
            for ri in 0..rings.len() - 1 {
                for s in 0..sides {
                    if rings[ri + 1].1 == 0.0 {
                        faces.push(vec![idx(ri, s), idx(ri, s + 1), idx(ri + 1, 0)]);
                    } else {
                        faces.push(vec![idx(ri, s), idx(ri, s + 1), idx(ri + 1, s + 1), idx(ri + 1, s)]);
                    }
                }
            }
            faces.push((0..sides).map(|s| idx(0, s)).collect());
            let body = faces.len();
            // four fins at the tail
            let mut fins = Vec::new();
            for f in 0..4 {
                let a = f as f64 * PI / 2.0 + PI / 4.0;
                let b0 = verts.len();
                for &(x, r) in &[(-1.62, 0.18), (-0.95, 0.42), (-1.0, 0.95), (-1.7, 0.95)] {
                    verts.push([x * k, r * k * dmath::cos(a), r * k * dmath::sin(a)]);
                }
                fins.push(faces.len());
                faces.push(vec![b0, b0 + 1, b0 + 2, b0 + 3]);
            }
            let roll = tq(t, 12.0) * 7.0 + fl.sh.j as f64;
            let band = |fi: usize| fi < body && (2 * sides..3 * sides).contains(&fi);
            solid(
                img,
                c,
                dir,
                roll,
                &verts,
                &faces,
                &|d, fi| {
                    if band(fi) {
                        mixc(brass_tone(d), RED_DK, 0.55)
                    } else if fi >= body {
                        mixc(brass_tone(d.abs() * 0.6), B_DARK, 0.3)
                    } else {
                        brass_tone(d)
                    }
                },
                None,
                &fins,
            );
        }
        5 => {
            // a white-hot drop with a streak down the heat ladder; drips fall off it
            let mut pts = vec![c];
            for i in 1..=6 {
                if let Some(q) = back(0.022 * i as f64) {
                    pts.push(q);
                }
            }
            for i in (1..pts.len()).rev() {
                let w = rp * 1.7 * (1.0 - i as f64 / 7.0);
                px::line(img, pts[i - 1], pts[i], w + 2.0, HEAT[1], 1.0);
            }
            for i in (1..pts.len()).rev() {
                let w = rp * 1.7 * (1.0 - i as f64 / 7.0);
                px::line(img, pts[i - 1], pts[i], w, heat(0.95 - i as f64 * 0.12), 1.0);
            }
            for k in 1..=3 {
                let te = tq(t, 8.0) - k as f64 * 0.125;
                if te <= fl.sh.t0 {
                    continue;
                }
                let q = shell_pos(&fl.sh, te);
                let u = t - te;
                let y = q.2 - 4.9 * u * u * 2.0;
                if y > 0.02 {
                    sq(img, at(cam, q.0, q.1, y), 1.5, heat(0.75 - 0.12 * k as f64), 1.0);
                }
            }
            let f = (dir.0 * rp * 0.25, dir.1 * rp * 0.25);
            px::disc(img, c, rp + 1.5, HEAT[1], 1.0);
            px::disc(img, c, rp, HEAT[3], 1.0);
            px::disc(img, (c.0 + f.0, c.1 + f.1), rp * 0.72, HEAT[4], 1.0);
            px::disc(img, (c.0 + f.0 * 1.6, c.1 + f.1 * 1.6), rp * 0.42, HEAT[5], 1.0);
        }
        _ => {
            // a hollow neon ring, a bright dot in it, two streaks behind
            for i in [-1.0f64, 1.0] {
                let o = (nrm.0 * i * rp * 0.45, nrm.1 * i * rp * 0.45);
                tube_air(
                    img,
                    &[
                        (c.0 - dir.0 * rp * 1.3 + o.0, c.1 - dir.1 * rp * 1.3 + o.1),
                        (c.0 - dir.0 * rp * 3.4 + o.0, c.1 - dir.1 * rp * 3.4 + o.1),
                    ],
                    N_AMBER,
                    1.0,
                );
            }
            let rot = tq(t, 12.0) * 3.0;
            let ring: Vec<P2> = (0..=10)
                .map(|k| {
                    let a = rot + k as f64 * TAU / 10.0;
                    (c.0 + rp * 0.9 * dmath::cos(a), c.1 + rp * 0.9 * dmath::sin(a))
                })
                .collect();
            px::disc(img, c, rp * 0.9, [30.0, 14.0, 40.0], 0.7);
            tube_air(img, &ring, N_AMBER, 1.0);
            px::disc(img, c, 2.0, N_YELLOW, 1.0);
        }
    }
}
