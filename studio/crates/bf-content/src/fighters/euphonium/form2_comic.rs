//! The Euphonium's standard attack in the comic-book look (EV1, Aedan's pick on 2026-12-11), drawn the same way as
//! the French Horn's comic flame: ink outlines and three flat tones, no soft light on the floor.
//!
//! - The shell: a round brass cannonball (three flat tones, a dark band, an ink outline) with speed lines.
//! - Its mark: a dashed gold target with four ticks that creeps after the enemy; half a beat before it lands it
//!   snaps to a solid red ring with a crosshair and a white flash (the lock).
//! - The landing: a jagged BOOM star with an ink edge (drawn over the hit flash and health ring), three comic puffs
//!   and flying brass drops, and a white ring on the floor.
//! - The crater: a cel-shaded pool whose bright middle shrinks as it sets, then a dark stain inside an ink line.
//! - The launch: a comic smoke ring at the bell. The bell blast: a four-band comic flame with square embers.
//!
//! Hard-edged shadows, floor shapes under the balls (`canvas_overlay`). The giant shell of NOT A TUBA and the switch
//! bomb are drawn elsewhere (form2.rs, form2_switch.rs). Looks only: the fight, its events and its sound are the
//! rework's.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{self, R_BALL as R};

use super::form2::{recent, spot_seed};
use super::{EuphoniumLook, ShellRow, shell_pos};

type P2 = (f64, f64);

// ---------------------------------------------------------------- colours
pub(super) const INK: V3 = [22.0, 14.0, 30.0];
pub(super) const WHITE: V3 = [255.0, 252.0, 244.0];
pub(super) const SHADOW: V3 = [24.0, 14.0, 40.0];
/// Ash: the scorch on a dark floor.
pub(super) const ASH: V3 = [128.0, 116.0, 120.0];
pub(super) const RED: V3 = [240.0, 60.0, 52.0];
pub(super) const GOLD: V3 = [255.0, 214.0, 96.0];
/// Brass in four flat tones, light to deep, and the edge between facets.
pub(super) const B_LIGHT: V3 = [255.0, 230.0, 146.0];
pub(super) const B_MID: V3 = [234.0, 168.0, 54.0];
pub(super) const B_DARK: V3 = [156.0, 96.0, 28.0];
pub(super) const B_DEEP: V3 = [94.0, 54.0, 24.0];
/// Flame.
pub(super) const F_RED: V3 = [230.0, 62.0, 34.0];
pub(super) const F_ORANGE: V3 = [255.0, 140.0, 32.0];
pub(super) const F_YELLOW: V3 = [255.0, 218.0, 70.0];
pub(super) const SMOKE: V3 = [214.0, 208.0, 200.0];

/// A time cut into `fps` steps: hand-drawn frames.
pub(super) fn tq(t: f64, fps: f64) -> f64 {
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

// ---------------------------------------------------------------- small 3D for the shells (screen frame)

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
    fn comic_flying(&self, p: &PictureCtx, cam: &Cam, t: f64) -> Vec<Fly> {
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

    fn comic_lands(&self, t: f64, p: &PictureCtx) -> Vec<Landed> {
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

    fn comic_craters(&self, p: &PictureCtx, t: f64) -> Vec<Crater> {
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

    fn comic_blasts(&self, p: &PictureCtx, t: f64) -> Vec<Blast> {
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

    fn comic_launches(&self, p: &PictureCtx, t: f64) -> Vec<Launch> {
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
    pub(super) fn comic_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (f.cam, f.t.min(p.t_ko));
        for c in self.comic_craters(p, t) {
            crater(arr, cam, &c, t);
        }
        for b in self.comic_blasts(p, t) {
            // on a dark floor (Neon Grid, Rock Festival, Black and Gold) the scorch is ash, not shadow
            let floor = p.venue_floor(b.x, b.z, 0.6, t).unwrap_or(scene::CANVAS);
            let dark = 0.3 * floor[0] + 0.55 * floor[1] + 0.15 * floor[2] < 70.0;
            scorch(arr, cam, &b, dark);
        }
        for l in self.comic_lands(t, p) {
            land_floor(arr, cam, &l);
        }
        // the specials' floor (EC7): the band, the great bell, the switch bomb's shadow
        self.moves_floor(p, cam, t, arr);
        self.switch_floor(p, cam, t, arr);
        let fly = self.comic_flying(p, cam, t);
        for fl in &fly {
            shadow(arr, cam, fl);
        }
        for fl in &fly {
            mark(arr, cam, fl, t);
        }
    }

    /// The try-outs over the picture: the bell's puff, the blast, the landings and the shells.
    pub(super) fn comic_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (cam, t) = (f.cam, f.t.min(p.t_ko));
        for c in self.comic_craters(p, t) {
            crater_top(img, cam, &c, t, drawn);
        }
        for l in self.comic_launches(p, t) {
            launch(img, cam, &l);
        }
        for b in self.comic_blasts(p, t) {
            if b.age < 0.42 {
                blast(img, cam, &b);
            }
        }
        for fl in self.comic_flying(p, cam, t) {
            shell(img, cam, &fl, t);
        }
    }
}

impl EuphoniumLook {
    /// The landings, on top of everything (the hit's flash and the HP ring would hide them at a ball's middle).
    pub(super) fn comic_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        let (cam, t) = (f.cam, f.t.min(p.t_ko));
        for l in self.comic_lands(t, p) {
            burst(img, cam, &l);
        }
        self.comic_bong(p, img, f);
    }
}

// ---------------------------------------------------------------- shadows
fn shadow(s: &mut Img<f32>, cam: &Cam, fl: &Fly) {
    // the shadow sits under the shell (straight below it), growing as it falls
    let (sx, sz, _, _) = shell_pos(&fl.sh, fl.sh.t0 + fl.s * (fl.sh.t1 - fl.sh.t0));
    let rr = 0.12 + 0.3 * fl.s;
    let a = 0.25 + 0.25 * fl.s;
    px::poly(s, &circ(cam, sx, sz, 0.01, 24, 0.0, |_| rr), SHADOW, a);
}

// ---------------------------------------------------------------- the mark
fn mark(s: &mut Img<f32>, cam: &Cam, fl: &Fly, t: f64) {
    let (mx, mz, r) = (fl.sh.x1, fl.sh.z1, fl.r);
    let locked = fl.lock > 0.0;
    let since = t - fl.t_lock;
    let flash = locked && since < 0.1;
    {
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
}

// ---------------------------------------------------------------- the landing on the floor
fn land_floor(s: &mut Img<f32>, cam: &Cam, l: &Landed) {
    if l.age >= 0.24 {
        return;
    }
    let u = bold::ease_out(tq(l.age, 15.0) / 0.24);
    let rr = l.r * l.big * (0.35 + 0.95 * u);
    px::ink_polyline(s, &closed(&circ(cam, l.x, l.z, 0.02, 40, 0.0, |_| rr)), 2.0, WHITE, 1.0);
}

// ---------------------------------------------------------------- the crater on the floor
fn wob(seed: u64, a: f64, ts: f64) -> f64 {
    let ph = (seed % 97) as f64 * 0.37;
    1.0 + 0.07 * dmath::sin(3.0 * a + ts * 2.2 + ph) + 0.05 * dmath::sin(5.0 * a - ts * 3.1 + ph * 2.0)
}

fn crater(s: &mut Img<f32>, cam: &Cam, c: &Crater, t: f64) {
    let (x, z, r, left) = (c.x, c.z, c.r, c.left);
    let ts = tq(t, 12.0);
    let seed = c.seed;
    {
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
}

/// What a crater shows above the floor: a bubble now and then.
fn crater_top(img: &mut Pic, cam: &Cam, c: &Crater, t: f64, drawn: &[DrawnBall]) {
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
    px::ink_ring(img, q, 2.0 + 5.0 * u, 1.0, B_LIGHT, 1.0);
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

fn scorch(s: &mut Img<f32>, cam: &Cam, b: &Blast, dark: bool) {
    if !(0.1..1.4).contains(&b.age) {
        return;
    }
    let a: f64 = if b.age < 0.8 { 0.34 } else { 0.18 };
    let reach = b.reach * 0.92;
    let pts = fan_pts(cam, b, 0.95, 0.012, 0.6, &|j, w| {
        let bow = 0.55 + 0.45 * dmath::cos((w - 0.5) * PI);
        reach * bow * if j % 2 == 0 { 1.0 } else { 0.86 }
    });
    if dark {
        px::poly(s, &pts, ASH, (a * 1.5).min(0.5));
    } else {
        px::poly(s, &pts, SHADOW, a);
    }
    // a burnt edge that cools down the comic flame's colours, and char streaks out from the bell: a dark scorch
    // alone vanishes on the dark floors (Neon Grid, Black and Gold)
    let fade = if b.age < 1.1 { 1.0 } else { 0.6 };
    let edge_col = if b.age < 0.5 {
        F_ORANGE
    } else if b.age < 0.9 {
        F_RED
    } else {
        B_DARK
    };
    px::polyline(s, &pts[1..pts.len() - 1], 2.0, edge_col, fade);
    for i in 0..5u64 {
        let w = (i as f64 + 0.5) / 5.0;
        let ang = b.ang + b.half * 0.8 * (2.0 * w - 1.0);
        let q0 = polar(cam, b.x, b.z, ang, 0.8 + 0.15 * px::rnd(b.seed, i), 0.012);
        let q1 = polar(cam, b.x, b.z, ang, reach * (0.55 + 0.3 * px::rnd(b.seed, i + 7)), 0.012);
        px::line(s, q0, q1, 1.5, B_DARK, 0.85 * fade);
    }
}

// ---------------------------------------------------------------- the point-blank blast
fn blast(img: &mut Pic, cam: &Cam, b: &Blast) {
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
    {
        let cols: [V3; 4] = [F_RED, F_ORANGE, F_YELLOW, WHITE];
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
                px::ink_poly(img, &pts, col, 1.0);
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
}

// ---------------------------------------------------------------- the bell's puff as a shell leaves
fn launch(img: &mut Pic, cam: &Cam, l: &Launch) {
    let ag = tq(l.age, 12.0);
    if ag >= 0.42 {
        return;
    }
    let u = ag / 0.42;
    let y = R * 2.0 + 0.8 * bold::ease_out(u);
    let c = at(cam, l.x, l.z, y);
    let ppu = bold::px_per_unit(cam, l.x, l.z, y);
    {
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
}

// ---------------------------------------------------------------- the landing above the floor
/// A jagged comic BOOM star of `n` points round `c`, `rr` its reach: yellow with an ink edge, orange inside, a
/// white core. Shared with the specials (the band's hits, the great bell's landing, the switch).
pub(super) fn boom_star<S: Surface + ?Sized>(img: &mut S, c: P2, rr: f64, n: u64, seed: u64) {
    let pts: Vec<P2> = (0..n)
        .map(|i| {
            let a = i as f64 * TAU / n as f64 + seed as f64 * 0.01;
            let k = if i % 2 == 0 { 1.0 } else { 0.55 } * (0.8 + 0.35 * px::rnd(seed, i));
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
}

/// A flat comic puff: a smoke disc with an ink edge and a lit bump on its top left.
pub(super) fn puff<S: Surface + ?Sized>(img: &mut S, c: P2, r: f64) {
    if r < 0.8 {
        return;
    }
    px::ink_disc(img, c, r, SMOKE, 1.0);
    px::disc(img, (c.0 - r * 0.3, c.1 - r * 0.32), r * 0.45, WHITE, 1.0);
}

/// A world ring at height `y` as screen points (closed).
pub(super) fn ring_pts(cam: &Cam, x: f64, z: f64, y: f64, r: f64, n: usize) -> Vec<P2> {
    closed(&circ(cam, x, z, y, n, 0.0, |_| r))
}

/// A flat disc on the floor round `(x, z)` (a hard shadow or stain).
pub(super) fn floor_disc(s: &mut Img<f32>, cam: &Cam, x: f64, z: f64, r: f64, col: V3, a: f64) {
    px::poly(s, &circ(cam, x, z, 0.01, 28, 0.0, |_| r), col, a);
}
fn burst<S: Surface + ?Sized>(img: &mut S, cam: &Cam, l: &Landed) {
    let ag = tq(l.age, 12.0);
    let u = ag / 0.55;
    if u >= 1.0 {
        return;
    }
    let c = at(cam, l.x, l.z, 0.15);
    let ppu = bold::px_per_unit(cam, l.x, l.z, 0.15);
    let size = l.r * l.big * ppu;
    {
        // BOOM: a jagged comic star that grows in three steps, then three puffs; brass drops fly
        if u < 0.5 {
            let rr =
                size * 0.85 * (0.75 + 0.25 * (u / 0.15).min(1.0)) * (1.0 - ((u - 0.35) / 0.15).clamp(0.0, 1.0) * 0.5);
            boom_star(img, c, rr, 14, l.seed);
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
}

// ---------------------------------------------------------------- the shell in the air

fn shell(img: &mut Pic, cam: &Cam, fl: &Fly, t: f64) {
    let (c, dir, rp) = (fl.c, fl.dir, fl.rp);
    let back = |dt: f64| {
        let q = shell_pos(&fl.sh, t - dt);
        (q.3 > 0.0).then(|| at(cam, q.0, q.1, q.2))
    };
    let nrm = (-dir.1, dir.0);
    {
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
}

// ---------------------------------------------------------------- the euphonium in the ball (EC2)
/// How far the bell leans toward its mark at most, in degrees.
const LEAN_MAX: f64 = 48.0;
/// The lean is drawn in steps of this many degrees (each step is a sprite of its own).
const LEAN_STEP: f64 = 4.0;
/// How long the kick of a shot lasts, in seconds.
const KICK_T: f64 = 0.26;
/// How far the ball kicks back, in ring units.
const KICK_D: f64 = 0.13;

/// The kick of a shot `age` seconds old: up fast, back slowly, 0 to 1.
fn kick(age: f64) -> f64 {
    if !(0.0..KICK_T).contains(&age) {
        0.0
    } else if age < 0.035 {
        age / 0.035
    } else {
        let u = 1.0 - (age - 0.035) / (KICK_T - 0.035);
        u * u
    }
}

impl EuphoniumLook {
    /// A standard salvo's shells as they leave: `(x0, z0, x1, z1)` of the first.
    fn shot_of(&self, p: &PictureCtx, salvo: i64, t_fire: f64) -> Option<ShellRow> {
        self.live_shells(p, t_fire + 0.02)
            .into_iter()
            .find(|sh| sh.salvo == salvo)
    }

    /// Where the bell aims at `t`: the next shell's mark in the half second before it leaves, the newest shell's
    /// mark while one is in the air, the enemy otherwise.
    fn aim_at(&self, p: &PictureCtx, t: f64) -> (f64, f64) {
        let std_shot = |salvo: i64| !self.giant(salvo) && !self.bomb(salvo);
        let i = self.salvos.partition_point(|s| s.t <= t);
        if let Some(next) = self.salvos.get(i)
            && next.t - t < 0.5
            && std_shot(next.salvo)
            && let Some(sh) = self.shot_of(p, next.salvo, next.t)
        {
            return (sh.x1, sh.z1);
        }
        if let Some(sh) = self
            .live_shells(p, t)
            .into_iter()
            .filter(|sh| std_shot(sh.salvo) && !sh.ts.is_some_and(|ts| t >= ts))
            .max_by(|a, b| a.t0.total_cmp(&b.t0))
        {
            return (sh.x1, sh.z1);
        }
        let q = p.run.p(p.sim_i(t), 1 - self.k);
        (q[0], q[1])
    }

    /// The bell's lean toward where it aims at `t`, in degrees of the sprite's roll (positive leans it left).
    fn lean_once(&self, p: &PictureCtx, t: f64) -> f64 {
        let cam = p.camera(t);
        let (tx, tz) = self.aim_at(p, t);
        let q = p.run.p(p.sim_i(t), self.k);
        let b = at(&cam, q[0], q[1], R);
        let m = at(&cam, tx, tz, 0.0);
        let rp = (R * bold::px_per_unit(&cam, q[0], q[1], R)).max(4.0);
        -LEAN_MAX * dmath::tanh((m.0 - b.0) / (3.0 * rp))
    }

    /// EC2: the bell leans toward its mark (the enemy between shots), swings smoothly, jolts upright when a shell
    /// leaves and settles back upright after the K.O. In whole steps of [`LEAN_STEP`].
    pub(super) fn comic_lean(&self, p: &PictureCtx, t: f64) -> f64 {
        let t0 = p.show.grid.t_fight;
        if t < t0 || t >= p.t_hs {
            return 0.0;
        }
        let tc = t.min(p.t_ko);
        // a fifth of a second of looking, averaged: the bell swings instead of snapping
        let n = 6;
        let lean = (0..n)
            .map(|i| self.lean_once(p, (tc - 0.04 * i as f64).max(t0)))
            .sum::<f64>()
            / n as f64;
        let i = self.salvos.partition_point(|s| s.t <= tc);
        let jolt = i.checked_sub(1).map_or(0.0, |j| {
            if self.giant(self.salvos[j].salvo) {
                0.0
            } else {
                kick(tc - self.salvos[j].t)
            }
        });
        let settle = ((t - t0) / 0.4).min(1.0) * (1.0 - ((t - p.t_ko) / 0.6).clamp(0.0, 1.0));
        let lean = lean * (1.0 - 0.75 * jolt) * settle;
        (lean / LEAN_STEP).round() * LEAN_STEP
    }

    /// EC2: the ball kicks back from a standard shell as it leaves (away from its mark) and squashes, then rolls
    /// back. Returns `(dx, dz, squash)`; the squash is 0 to 1.
    pub(super) fn comic_kick(&self, p: &PictureCtx, t: f64) -> (f64, f64, f64) {
        let tc = t.min(p.t_ko);
        let i = self.salvos.partition_point(|s| s.t <= tc);
        let Some(s) = i.checked_sub(1).map(|j| &self.salvos[j]) else {
            return (0.0, 0.0, 0.0);
        };
        let k = kick(tc - s.t);
        if k <= 0.0 || self.giant(s.salvo) || self.bomb(s.salvo) {
            return (0.0, 0.0, 0.0);
        }
        let Some(sh) = self.shot_of(p, s.salvo, s.t) else {
            return (0.0, 0.0, k);
        };
        let (dx, dz) = (sh.x1 - sh.x0, sh.z1 - sh.z0);
        let l = dmath::hypot(dx, dz);
        if l < 1e-6 {
            return (0.0, 0.0, k);
        }
        (-dx / l * KICK_D * k, -dz / l * KICK_D * k, k)
    }
}
