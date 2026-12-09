//! EUPHONIUM's visual treatments (the rework's second page): three complete looks for each picked attack,
//! switched by the lab codes that begin with `L` (the engine's workbench passes them on in its `fx_look` event).
//! This file holds what they share, the shell with its crater and the bell blast; `vis2.rs` holds the marching
//! band, the switch and the big one. It goes with the workbench once the picks are built.
//!
//! - shell and crater: `LA1` comet, `LA2` molten brass, `LA3` earthshaker.
//! - bell blast: `LB1` buckshot, `LB2` sound barrier, `LB3` dragon breath.
//! - marching band: `LM1` full parade, `LM2` shield wall, `LM3` ghost regiment.
//! - the switch: `LI1` smoke bomb, `LI2` lightning, `LI3` trapdoors.
//! - the big one: `LN1` meteor, `LN2` great bell, `LN3` bombing run.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::{BRASS, BRASS_HI, EuphoniumLook, SMOKE, ShellRow, shell_pos};

/// Which treatment each attack wears (0: the plain one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Vis {
    /// The shell and its crater.
    pub a: u8,
    /// The bell blast.
    pub b: u8,
    /// The marching band.
    pub m: u8,
    /// The switch.
    pub i: u8,
    /// The big one.
    pub n: u8,
}

/// Fire, embers, white heat, soot and iron, as colours and as light.
pub(super) const FIRE: V3 = [255.0, 150.0, 40.0];
pub(super) const EMBER: V3 = [255.0, 84.0, 30.0];
pub(super) const HOT: V3 = [255.0, 250.0, 226.0];
pub(super) const SOOT: V3 = [52.0, 40.0, 48.0];
pub(super) const IRON: V3 = [84.0, 78.0, 98.0];
pub(super) const RED: V3 = [255.0, 70.0, 48.0];
pub(super) const FIRE_L: V3 = [1.7, 0.85, 0.2];
pub(super) const HOT_L: V3 = [1.6, 1.5, 1.3];
pub(super) const GOLD_L: V3 = [1.55, 1.2, 0.55];

/// The Bayer value of a canvas pixel.
pub(super) fn bayer(c: &CanvasCtx<'_>, j: usize) -> f64 {
    BAYER[c.ys[j] % 4][c.xs[j] % 4]
}

/// `v` (0 to 1) cut into the canvas's three dithered steps.
fn q3(v: f64, b: f64) -> f64 {
    (v.clamp(0.0, 1.0) * 3.0 + b * 0.9).floor() / 3.0
}

/// Adds light, in steps.
pub(super) fn lit(light: &mut V3, tint: V3, v: f64, b: f64) {
    let q = q3(v, b);
    if q > 0.0 {
        for ch in 0..3 {
            light[ch] += q * tint[ch];
        }
    }
}

/// Darkens to `1 - k` where `v` is 1, in steps.
pub(super) fn dark(light: &mut V3, v: f64, b: f64, k: f64) {
    let q = q3(v, b);
    if q > 0.0 {
        let m = 1.0 - k.min(1.0) * q;
        for ch in light.iter_mut() {
            *ch *= m;
        }
    }
}

/// From angle `b` the short way round to `a`.
pub(super) fn adiff(a: f64, b: f64) -> f64 {
    (a - b + PI).rem_euclid(TAU) - PI
}

/// The whole floor darker, but for a round pool of radius `r` (soft over half a unit).
pub(super) fn dim_but(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], r: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let d = dmath::hypot(c.sxp[j] - at[0], c.szp[j] - at[1]);
        dark(light, (d - r) / 0.5, bayer(c, j), k);
    }
}

/// Light over the whole floor.
pub(super) fn flash(ic: &mut [V3], c: &CanvasCtx<'_>, tint: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        lit(light, tint, k, bayer(c, j));
    }
}

/// A wedge from `at` toward `ang`, `half` wide to either side, out to `r1`: darkened by `k_dark`, then lit.
#[allow(clippy::too_many_arguments)]
pub(super) fn wedge(
    ic: &mut [V3],
    c: &CanvasCtx<'_>,
    at: [f64; 2],
    ang: f64,
    half: f64,
    r1: f64,
    k_dark: f64,
    tint: V3,
    k: f64,
) {
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d > r1 + 0.05 {
            continue;
        }
        let off = adiff(dmath::atan2(dz, dx), ang).abs();
        if off > half {
            continue;
        }
        let b = bayer(c, j);
        // streaky: harder along some rays
        let ray = 0.6 + 0.4 * dmath::sin(off * 23.0 + ang * 7.0).abs();
        let v = ((half - off) / 0.12).min(1.0) * ((r1 - d) / 0.35).clamp(0.0, 1.0);
        if k_dark > 0.0 {
            dark(light, v * ray, b, k_dark);
        }
        if k > 0.0 {
            lit(light, tint, v * k, b);
        }
    }
}

/// A wobbling pool round `(x, z)`: the floor darkened, then lit with a shimmer.
#[allow(clippy::too_many_arguments)]
fn pool(ic: &mut [V3], c: &CanvasCtx<'_>, x: f64, z: f64, r: f64, t: f64, k_dark: f64, tint: V3, k: f64) {
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - x, c.szp[j] - z);
        let d = dmath::hypot(dx, dz);
        if d > r * 1.15 {
            continue;
        }
        let v = (pool_r(r, dmath::atan2(dz, dx), t) - d) / 0.1;
        if v <= 0.0 {
            continue;
        }
        let b = bayer(c, j);
        dark(light, v, b, k_dark);
        let shimmer = 0.86 + 0.14 * dmath::sin((dx - dz) * 7.0 + t * 4.0);
        lit(light, tint, v.min(1.0) * k * shimmer, b);
    }
}

/// The pool's edge at an angle.
fn pool_r(r: f64, ang: f64, t: f64) -> f64 {
    r * (0.9 + 0.06 * dmath::sin(3.0 * ang + t * 2.2) + 0.04 * dmath::sin(5.0 * ang - t * 3.1))
}

/// Glowing cracks out of `(x, z)` on the floor: `n` rays of fire light to `r`.
#[allow(clippy::too_many_arguments)]
pub(super) fn glow_rays(ic: &mut [V3], c: &CanvasCtx<'_>, x: f64, z: f64, r: f64, n: f64, seed: f64, tint: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - x, c.szp[j] - z);
        let d = dmath::hypot(dx, dz);
        if d > r {
            continue;
        }
        let ang = dmath::atan2(dz, dx);
        let s = dmath::sin(ang * n * 0.5 + seed + 0.6 * dmath::sin(d * 5.0 + seed)).abs();
        let v = ((s - 0.9) / 0.1).max(0.0) * (1.0 - d / r);
        lit(light, tint, v * k, bayer(c, j));
    }
}

/// A flat ring of radius `r` round the ring-frame point `(x, z)` at height `y`, on the screen.
pub(super) fn world_ring(cam: &Cam, x: f64, z: f64, y: f64, r: f64, n: u32) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = f64::from(i) * TAU / f64::from(n);
            bold::at(cam, x + r * dmath::cos(a), z + r * dmath::sin(a), y)
        })
        .collect()
}

/// An arc of that ring from `a0` to `a1`.
pub(super) fn world_arc(cam: &Cam, x: f64, z: f64, y: f64, r: f64, a0: f64, a1: f64) -> Vec<(f64, f64)> {
    (0..=10)
        .map(|i| {
            let a = a0 + (a1 - a0) * f64::from(i) / 10.0;
            bold::at(cam, x + r * dmath::cos(a), z + r * dmath::sin(a), y)
        })
        .collect()
}

/// Whether a screen point is on one of the balls.
fn on_ball(drawn: &[DrawnBall], q: (f64, f64)) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * 0.96)
}

/// A line that lies on the floor: it is not drawn across the balls standing on it.
pub(super) fn floor_line(img: &mut Pic, drawn: &[DrawnBall], pts: &[(f64, f64)], w: f64, col: V3, a: f64, ink: bool) {
    let mut run: Vec<(f64, f64)> = Vec::new();
    let mut put = |run: &mut Vec<(f64, f64)>| {
        if run.len() > 1 {
            if ink {
                px::ink_polyline(img, run, w, col, a);
            } else {
                px::polyline(img, run, w, col, a);
            }
        }
        run.clear();
    };
    for pair in pts.windows(2) {
        // cut every stretch in four so a line stops close to a ball's edge
        for i in 0..4 {
            let w0 = f64::from(i) / 4.0;
            let q = (
                pair[0].0 + (pair[1].0 - pair[0].0) * w0,
                pair[0].1 + (pair[1].1 - pair[0].1) * w0,
            );
            if on_ball(drawn, q) {
                put(&mut run);
            } else {
                run.push(q);
            }
        }
    }
    if let Some(&last) = pts.last()
        && !on_ball(drawn, last)
    {
        run.push(last);
    }
    put(&mut run);
}

/// A flame tongue standing on the floor at the angle `a` of the ring of radius `r` round `(x, z)`: `h` high,
/// leaning out by `lean`.
#[allow(clippy::too_many_arguments)]
pub(super) fn tongue(
    img: &mut Pic,
    cam: &Cam,
    x: f64,
    z: f64,
    r: f64,
    a: f64,
    wide: f64,
    h: f64,
    lean: f64,
    col: V3,
    alpha: f64,
) {
    if h <= 0.01 || alpha <= 0.0 {
        return;
    }
    let pt = |ang: f64, rr: f64, y: f64| bold::at(cam, x + rr * dmath::cos(ang), z + rr * dmath::sin(ang), y);
    let half = wide / r.max(0.2);
    let tri = [pt(a - half, r, 0.02), pt(a + half, r, 0.02), pt(a, r + lean, h)];
    px::ink_poly(img, &tri, col, alpha);
}

/// A jagged line between two screen points: `n` stretches thrown up to `amp` pixels off the straight line.
pub(super) fn jag(seed: u64, a: (f64, f64), b: (f64, f64), n: u64, amp: f64) -> Vec<(f64, f64)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dmath::hypot(dx, dy).max(1e-6);
    let (nx, ny) = (-dy / len, dx / len);
    (0..=n)
        .map(|i| {
            let w = i as f64 / n as f64;
            let off = if i == 0 || i == n {
                0.0
            } else {
                (px::rnd(seed, i) * 2.0 - 1.0) * amp
            };
            (a.0 + dx * w + nx * off, a.1 + dy * w + ny * off)
        })
        .collect()
}

/// A number that stays the same for a spot on the floor.
pub(super) fn spot_seed(x: f64, z: f64) -> u64 {
    ((x * 1000.0).round() as i64 * 7919 + (z * 1000.0).round() as i64 * 104_729).unsigned_abs()
}

/// The cracks of a landing at `(x, z)`: jagged lines on the floor out to about `r`, `grow` of the way.
#[allow(clippy::too_many_arguments)]
pub(super) fn cracks(
    img: &mut Pic,
    cam: &Cam,
    drawn: &[DrawnBall],
    x: f64,
    z: f64,
    r: f64,
    n: u64,
    grow: f64,
    w: f64,
    alpha: f64,
) {
    let seed = spot_seed(x, z);
    for i in 0..n {
        let a0 = (i as f64 + 0.6 * px::rnd(seed, i)) * TAU / n as f64;
        let len = r * (1.0 + 0.7 * px::rnd(seed, i + 20)) * grow;
        let mut pts = vec![bold::at(cam, x, z, 0.02)];
        let mut ang = a0;
        for s in 1..=4u64 {
            ang += (px::rnd(seed, i * 8 + s + 40) - 0.5) * 0.7;
            let d = len * s as f64 / 4.0;
            pts.push(bold::at(
                cam,
                x + d * dmath::cos(a0) + 0.12 * d * dmath::cos(ang),
                z + d * dmath::sin(a0) + 0.12 * d * dmath::sin(ang),
                0.02,
            ));
        }
        floor_line(img, drawn, &pts, w, SOOT, alpha, false);
        if i % 2 == 0 && grow > 0.6 {
            // a branch off its middle
            let b0 = pts[2];
            let ab = a0 + 0.8;
            let d = len * 0.5;
            let b1 = bold::at(
                cam,
                x + d * dmath::cos(a0) + 0.3 * len * dmath::cos(ab),
                z + d * dmath::sin(a0) + 0.3 * len * dmath::sin(ab),
                0.02,
            );
            floor_line(img, drawn, &[b0, b1], (w - 1.0).max(1.0), SOOT, alpha, false);
        }
    }
}

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

impl EuphoniumLook {
    /// Reads the treatments' codes from the workbench's `fx_look` event.
    pub(super) fn vis_setup(&mut self, p: &PictureCtx, k: usize) {
        self.vis = Vis::default();
        let Some(e) = p.rec.events.iter().find(|e| e.kind == "fx_look" && e.who() == Some(k)) else {
            return;
        };
        let Some(Value::Str(codes)) = e.fields.get(1) else {
            return;
        };
        for code in codes.split(',') {
            let n = code.get(2..).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
            match code.get(..2) {
                Some("LA") => self.vis.a = n,
                Some("LB") => self.vis.b = n,
                Some("LM") => self.vis.m = n,
                Some("LI") => self.vis.i = n,
                Some("LN") => self.vis.n = n,
                _ => {}
            }
        }
    }

    /// Whether a salvo is the big one.
    pub(super) fn giant(&self, salvo: i64) -> bool {
        self.size(salvo).is_some_and(|s| s.1 == 3)
    }

    /// The treatment a salvo's shell wears (0: the plain one): the big one's for the big one, the shell's for
    /// every other shell that is not NOT A TUBA's.
    pub(super) fn worn(&self, salvo: i64) -> u8 {
        if self.barrage_salvos.contains(&salvo) {
            0
        } else if self.giant(salvo) {
            self.vis.n
        } else {
            self.vis.a
        }
    }

    /// The treatments' marks on the floor.
    pub(super) fn vis_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let v = self.vis;
        if v == Vis::default() {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let beat = p.show.grid.beat;
        if v.a != 0 {
            // the marks of the shells in the air
            for sh in self.live_shells(p, t) {
                let s = (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6);
                if self.giant(sh.salvo)
                    || self.worn(sh.salvo) == 0
                    || !(0.0..1.0).contains(&s)
                    || sh.ts.is_some_and(|ts| t >= ts)
                {
                    continue;
                }
                let r = self.splash_of(sh.salvo, "mortar");
                let lock = ((t - (sh.t1 - 0.5 * beat)) / 0.08).clamp(0.0, 1.0);
                match v.a {
                    1 => {
                        floor::ring(ic, c, sh.x1, sh.z1, r, 0.07, FIRE_L, 0.5 + 0.5 * s);
                        floor::disc(ic, c, sh.x1, sh.z1, r * 0.92, FIRE_L, 0.45 * lock);
                    }
                    2 => floor::disc(ic, c, sh.x1, sh.z1, r * 0.95, GOLD_L, 0.2 + 0.2 * s + 0.4 * lock),
                    _ => floor::shade(ic, c, sh.x1, sh.z1, r, 0.2 + 0.25 * lock),
                }
            }
            // the landings
            for l in self.lands_within(p, t, 0.6) {
                if self.giant(l.salvo) || self.worn(l.salvo) == 0 {
                    continue;
                }
                let age = t - l.t;
                let r = self.splash_of(l.salvo, &l.kind);
                let big = if l.hit != 0 { 1.0 } else { 0.7 };
                match v.a {
                    1 => {
                        let u = age / 0.5;
                        if u < 1.0 {
                            floor::shade(ic, c, l.x, l.z, r * 0.7, 0.5 * (1.0 - u));
                            floor::ring(
                                ic,
                                c,
                                l.x,
                                l.z,
                                r * (0.3 + 1.0 * bold::ease_out(u)) * big,
                                0.13,
                                FIRE_L,
                                1.3 * (1.0 - u),
                            );
                        }
                    }
                    2 => {
                        let u = age / 0.55;
                        if u < 1.0 {
                            let tint = bold::light(p.col[k]);
                            floor::band(
                                ic,
                                c,
                                Family::Brass,
                                l.x,
                                l.z,
                                r * (0.3 + 1.1 * bold::ease_out(u)) * big,
                                1.0 - u,
                                t,
                                tint,
                                1.3,
                            );
                        }
                    }
                    _ => {
                        let u = age / 0.5;
                        if u < 1.0 {
                            let tint = bold::light(p.col[k]);
                            floor::band(
                                ic,
                                c,
                                Family::Quake,
                                l.x,
                                l.z,
                                r * (0.3 + 1.3 * bold::ease_out(u)) * big,
                                1.0 - u,
                                t,
                                tint,
                                1.5,
                            );
                            floor::shade(ic, c, l.x, l.z, r * 0.6, 0.45 * (1.0 - u));
                        }
                    }
                }
            }
        }
        for e in recent(p, k, t, 8.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_crater" if v.a != 0 => {
                    let (x, z, r, secs) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let left = 1.0 - age / secs.max(1e-6);
                    if left <= 0.0 {
                        continue;
                    }
                    let k_in = (age / 0.12).min(1.0) * (left * 4.0).min(1.0);
                    match v.a {
                        1 => {
                            // embers: a burnt dent whose rim glows and cools
                            floor::shade(ic, c, x, z, r, 0.62 * k_in);
                            floor::shade(ic, c, x, z, r * 0.5, 0.35 * k_in);
                            let heat = left * left.sqrt() * (0.8 + 0.2 * dmath::sin(t * 9.0 + x * 5.0));
                            floor::ring(ic, c, x, z, r * 0.98, 0.08, FIRE_L, 1.2 * heat * k_in);
                            glow_rays(ic, c, x, z, r * 0.9, 9.0, x * 3.0 + z, FIRE_L, 1.1 * heat * k_in);
                        }
                        2 => {
                            // a pool of molten brass that shines, and shrinks as it sets
                            let grow = bold::ease_out((age / 0.25).min(1.0)) * (left * 4.0).min(1.0);
                            pool(ic, c, x, z, r * grow, t, 0.85, [1.7, 1.35, 0.15], 1.0);
                        }
                        _ => {
                            // broken ground
                            floor::shade(ic, c, x, z, r * 0.95, 0.45 * k_in);
                            floor::shade(ic, c, x, z, r * 0.45, 0.35 * k_in);
                        }
                    }
                }
                "fx_arc" if v.b != 0 => {
                    let (x, z, ang, half, r1) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(8) + 0.5);
                    match v.b {
                        1 => {
                            if age < 0.12 {
                                wedge(
                                    ic,
                                    c,
                                    [x, z],
                                    ang,
                                    half * 0.8,
                                    r1 * 0.7,
                                    0.0,
                                    FIRE_L,
                                    1.2 * (1.0 - age / 0.12),
                                );
                            }
                        }
                        2 => {
                            let u = age / 0.34;
                            if u < 1.0 {
                                let r = 0.6 + (r1 - 0.6) * bold::ease_out(u);
                                floor::sector(
                                    ic,
                                    c,
                                    Family::Air,
                                    x,
                                    z,
                                    r,
                                    1.0 - u,
                                    c.t,
                                    [1.4, 1.4, 1.5],
                                    1.8,
                                    ang,
                                    half,
                                );
                                wedge(ic, c, [x, z], ang, half, r, 0.3 * (1.0 - u), HOT_L, 0.0);
                            }
                        }
                        _ => {
                            // the fan's light, then the scorch it leaves, its edge glowing for a while
                            let r1 = r1 * 0.8;
                            if age < 0.42 {
                                let grow = bold::ease_out((age / 0.12).min(1.0));
                                wedge(
                                    ic,
                                    c,
                                    [x, z],
                                    ang,
                                    half,
                                    r1 * grow,
                                    0.0,
                                    FIRE_L,
                                    1.1 * (1.0 - age / 0.42),
                                );
                            }
                            if (0.1..2.2).contains(&age) {
                                let left = 1.0 - (age - 0.1) / 2.1;
                                wedge(
                                    ic,
                                    c,
                                    [x, z],
                                    ang,
                                    half * 0.95,
                                    r1 * 0.95,
                                    0.5 * left.min(0.6) / 0.6,
                                    FIRE_L,
                                    0.0,
                                );
                                let glow = (1.0 - age / 0.9).max(0.0);
                                floor::sector(ic, c, Family::Noise, x, z, r1 * 0.9, glow, c.t, FIRE_L, 1.2, ang, half);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        self.vis2_canvas(p, ic, c);
        self.vis3_canvas(p, ic, c);
    }

    /// The treatments' marks over the picture.
    pub(super) fn vis_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let v = self.vis;
        if v == Vis::default() {
            return;
        }
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let col = p.col[k];
        let beat = p.show.grid.beat;
        let flick = (f.f / 2) as u64;
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        // ---- what lies on the floor: craters, then the marks of the shells in the air
        if v.a != 0 {
            for e in recent(p, k, t, 8.0).filter(|e| e.kind == "fx_crater") {
                let age = t - e.t;
                let (x, z, r, secs) = (e.f(3), e.f(4), e.f(5), e.f(6));
                let left = 1.0 - age / secs.max(1e-6);
                if left <= 0.0 {
                    continue;
                }
                let a = (left * 4.0).min(1.0);
                let seed = spot_seed(x, z);
                match v.a {
                    1 => {
                        // a broken glowing rim, small flames on it at first, embers going up
                        let hot = if left > 0.6 { FIRE } else { EMBER };
                        for i in 0..7 {
                            let a0 = f64::from(i) * TAU / 7.0 + x;
                            floor_line(
                                img,
                                drawn,
                                &world_arc(cam, x, z, 0.02, r, a0, a0 + 0.55),
                                2.0,
                                hot,
                                0.9 * a,
                                true,
                            );
                        }
                        let burn = 1.0 - age / (secs * 0.55);
                        if burn > 0.0 {
                            for i in 0..6u64 {
                                let ang = i as f64 * TAU / 6.0 + x * 2.0;
                                let h = 0.34 * burn * (0.5 + 0.5 * px::rnd(seed + flick, i));
                                let q = bold::at(cam, x + r * dmath::cos(ang), z + r * dmath::sin(ang), 0.02);
                                if !on_ball(drawn, q) {
                                    tongue(
                                        img,
                                        cam,
                                        x,
                                        z,
                                        r,
                                        ang,
                                        0.09,
                                        h,
                                        0.0,
                                        if i % 2 == 0 { FIRE } else { EMBER },
                                        1.0,
                                    );
                                }
                            }
                        }
                        for i in 0..3u64 {
                            let w = ((age + i as f64 * 0.37) / 1.1).fract();
                            let ang = px::rnd(seed, i + 9) * TAU;
                            let d = r * 0.6 * px::rnd(seed, i + 13);
                            let q = bold::at(cam, x + d * dmath::cos(ang), z + d * dmath::sin(ang), 0.1 + 0.9 * w);
                            px::disc(img, q, 1.8, if i == 0 { HOT } else { FIRE }, (1.0 - w) * a * left);
                        }
                    }
                    2 => {
                        // the pool's rim, a glint sliding over it, a bubble now and then
                        let grow = bold::ease_out((age / 0.25).min(1.0)) * a;
                        let rim: Vec<(f64, f64)> = (0..=32)
                            .map(|i| {
                                let ang = f64::from(i) * TAU / 32.0;
                                let rr = pool_r(r * grow, ang, t);
                                bold::at(cam, x + rr * dmath::cos(ang), z + rr * dmath::sin(ang), 0.02)
                            })
                            .collect();
                        floor_line(img, drawn, &rim, 2.0, bold::deep(BRASS), 0.95, false);
                        for i in 0..2u64 {
                            let ang = t * (0.9 + 0.5 * i as f64) + px::rnd(seed, i) * TAU;
                            let d = r * grow * (0.3 + 0.3 * i as f64);
                            let q = bold::at(cam, x + d * dmath::cos(ang), z + d * dmath::sin(ang), 0.02);
                            if !on_ball(drawn, q) {
                                px::glint(img, q, 5.0, bold::WHITE, a);
                            }
                        }
                        let w = (age / 0.8 + px::rnd(seed, 5)).fract();
                        let n = (age / 0.8 + px::rnd(seed, 5)).floor() as u64;
                        let ang = px::rnd(seed, n + 30) * TAU;
                        let d = r * grow * 0.55 * px::rnd(seed, n + 60);
                        let q = bold::at(cam, x + d * dmath::cos(ang), z + d * dmath::sin(ang), 0.02);
                        if w < 0.5 && !on_ball(drawn, q) {
                            px::ring(img, q, 1.5 + 9.0 * w, 1.5, BRASS_HI, a * (1.0 - w * 2.0));
                        }
                    }
                    _ => {
                        // the cracks stay, round a broken rim
                        cracks(
                            img,
                            cam,
                            drawn,
                            x,
                            z,
                            r,
                            7,
                            bold::ease_out((age / 0.15).min(1.0)),
                            2.0 + 1.5 * (1.0 - (age / 0.3).min(1.0)),
                            0.9 * a,
                        );
                        let rim: Vec<(f64, f64)> = (0..=8u64)
                            .map(|i| {
                                let ang = (i % 8) as f64 * TAU / 8.0 + 0.3;
                                let rr = r * (0.8 + 0.25 * px::rnd(seed, (i % 8) + 70));
                                bold::at(cam, x + rr * dmath::cos(ang), z + rr * dmath::sin(ang), 0.02)
                            })
                            .collect();
                        floor_line(img, drawn, &rim, 2.0, SOOT, 0.85 * a, false);
                    }
                }
            }
        }
        let shells = self.live_shells(p, t);
        let flying: Vec<(&ShellRow, f64)> = shells
            .iter()
            .filter(|sh| self.worn(sh.salvo) != 0 && !sh.ts.is_some_and(|ts| t >= ts))
            .map(|sh| (sh, (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6)))
            .filter(|(_, s)| (0.0..1.0).contains(s))
            .collect();
        for (sh, s) in flying.iter().filter(|(sh, _)| !self.giant(sh.salvo)) {
            let r = self.splash_of(sh.salvo, "mortar");
            let (x, z) = (sh.x1, sh.z1);
            let lock = ((t - (sh.t1 - 0.5 * beat)) / 0.08).clamp(0.0, 1.0);
            let near = bold::ease_in(*s);
            match v.a {
                1 => {
                    // a ring of fire that closes in; it flares up when it stops following
                    let c0 = if lock > 0.0 { HOT } else { EMBER };
                    floor_line(
                        img,
                        drawn,
                        &world_ring(cam, x, z, 0.02, r, 32),
                        2.5 + 1.5 * lock,
                        c0,
                        1.0,
                        true,
                    );
                    px::polyline(
                        img,
                        &world_ring(cam, x, z, 0.02, r * (2.2 - 1.2 * near), 32),
                        1.5,
                        FIRE,
                        0.4 + 0.6 * near,
                    );
                    for i in 0..10u64 {
                        let ang = i as f64 * TAU / 10.0 + t * 1.5 * (1.0 - lock);
                        let h = (0.14 + 0.2 * lock) * (0.5 + 0.5 * px::rnd(flick + sh.salvo as u64, i));
                        let q = bold::at(cam, x + r * dmath::cos(ang), z + r * dmath::sin(ang), 0.02);
                        if !on_ball(drawn, q) {
                            tongue(
                                img,
                                cam,
                                x,
                                z,
                                r,
                                ang,
                                0.07,
                                h,
                                0.03,
                                if i % 2 == 0 { FIRE } else { EMBER },
                                1.0,
                            );
                        }
                    }
                }
                2 => {
                    // gold ripples run in to the ring; it doubles when it stops following
                    for i in 0..3 {
                        let w = (t * 1.6 + f64::from(i) / 3.0).fract();
                        let ring = world_ring(cam, x, z, 0.02, r * (1.0 + 1.1 * (1.0 - w)), 32);
                        floor_line(img, drawn, &ring, 1.5, BRASS, w * (0.5 + 0.5 * s), false);
                    }
                    floor_line(
                        img,
                        drawn,
                        &world_ring(cam, x, z, 0.02, r, 32),
                        2.5 + 1.5 * lock,
                        bold::GOLD,
                        1.0,
                        true,
                    );
                    if lock > 0.0 {
                        floor_line(
                            img,
                            drawn,
                            &world_ring(cam, x, z, 0.02, r * (1.0 - 0.45 * lock), 28),
                            2.0,
                            BRASS_HI,
                            lock,
                            true,
                        );
                    }
                    let mid = bold::at(cam, x, z, 0.02);
                    if !on_ball(drawn, mid) {
                        px::ink_disc(img, mid, 2.5 + 1.5 * s, bold::GOLD, 1.0);
                    }
                }
                _ => {
                    // heavy dashes turn round the spot and close to a full ring when it stops following
                    let c0 = bold::deep(col);
                    if lock >= 1.0 {
                        floor_line(img, drawn, &world_ring(cam, x, z, 0.02, r, 32), 3.5, c0, 1.0, true);
                    } else {
                        for i in 0..8 {
                            let a0 = f64::from(i) * TAU / 8.0 + t * 1.3;
                            floor_line(
                                img,
                                drawn,
                                &world_arc(cam, x, z, 0.02, r, a0, a0 + 0.42 + 0.36 * lock),
                                3.0,
                                c0,
                                1.0,
                                true,
                            );
                        }
                    }
                    for i in 0..4 {
                        let ang = f64::from(i) * TAU / 4.0;
                        let (ca, sa) = (dmath::cos(ang), dmath::sin(ang));
                        let (r0, r1) = (r * (1.55 - 0.75 * near), r * (1.9 - 0.75 * near));
                        let q0 = bold::at(cam, x + ca * r0, z + sa * r0, 0.02);
                        let q1 = bold::at(cam, x + ca * r1, z + sa * r1, 0.02);
                        floor_line(img, drawn, &[q0, q1], 3.0, SOOT, 0.9, false);
                    }
                }
            }
        }
        // ---- the bell blast
        if v.b != 0 {
            for e in recent(p, k, t, 1.0).filter(|e| e.kind == "fx_arc") {
                self.blast_ink(p, img, cam, e, t, flick, foe);
            }
        }
        // ---- the band, the switch, the big one's mark
        self.vis2_ink(p, img, f, drawn);
        self.vis3_ink(p, img, f, drawn);
        // ---- the landings
        if v.a != 0 {
            for l in self.lands_within(p, t, 0.6) {
                if self.giant(l.salvo) || self.worn(l.salvo) == 0 {
                    continue;
                }
                let age = t - l.t;
                let r = self.splash_of(l.salvo, &l.kind);
                let big = if l.hit != 0 { 1.0 } else { 0.7 };
                let seed = (l.t * 1000.0) as u64 + l.j as u64;
                let at = bold::at(cam, l.x, l.z, 0.12);
                match v.a {
                    1 => {
                        let u = age / 0.5;
                        if u >= 1.0 {
                            continue;
                        }
                        // a burst of fire: tongues race out and die down, embers go up
                        let rr = r * (0.25 + 0.85 * bold::ease_out(u)) * big;
                        for i in 0..12u64 {
                            let ang = i as f64 * TAU / 12.0 + px::rnd(seed, i);
                            let h = 0.62 * (1.0 - u) * (0.6 + 0.4 * px::rnd(seed + flick, i)) * big;
                            tongue(
                                img,
                                cam,
                                l.x,
                                l.z,
                                rr,
                                ang,
                                0.11,
                                h,
                                0.1,
                                if i % 2 == 0 { FIRE } else { EMBER },
                                (2.0 * (1.0 - u)).min(1.0),
                            );
                        }
                        if u < 0.35 {
                            let s1 = (12.0 + 60.0 * u) * big;
                            px::ink_star(img, at, s1, s1 * 0.45, 10, l.t * 7.0, HOT, 1.0);
                        } else {
                            px::star(img, at, 30.0 * big, 12.0 * big, 10, l.t * 7.0, FIRE, 1.6 * (1.0 - u));
                        }
                        for i in 0..10u64 {
                            let ang = px::rnd(seed, i + 30) * TAU;
                            let d = r * (0.2 + 0.9 * u) * px::rnd(seed, i + 50);
                            let q = bold::at(
                                cam,
                                l.x + d * dmath::cos(ang),
                                l.z + d * dmath::sin(ang),
                                0.2 + 1.3 * u * (0.4 + 0.6 * px::rnd(seed, i + 70)),
                            );
                            px::disc(img, q, 2.0, if i % 3 == 0 { HOT } else { FIRE }, 1.0 - u);
                        }
                    }
                    2 => {
                        let u = age / 0.55;
                        if u >= 1.0 {
                            continue;
                        }
                        // a crown of brass leaps up and falls back; drops fly out
                        let rr = r * (0.3 + 0.45 * bold::ease_out(u)) * big;
                        let up = dmath::sin(PI * (u / 0.75).min(1.0));
                        for i in 0..12u64 {
                            let ang = i as f64 * TAU / 12.0 + px::rnd(seed, 1);
                            let h = 0.8 * up * (0.65 + 0.35 * px::rnd(seed, i + 3)) * big;
                            tongue(
                                img,
                                cam,
                                l.x,
                                l.z,
                                rr,
                                ang,
                                0.12,
                                h,
                                0.18,
                                if i % 3 == 0 { BRASS_HI } else { BRASS },
                                1.0,
                            );
                        }
                        for i in 0..10u64 {
                            let ang = px::rnd(seed, i + 30) * TAU;
                            let d = r * (0.3 + 1.35 * u * (0.5 + 0.5 * px::rnd(seed, i + 50))) * big;
                            let y = 1.5 * 4.0 * u * (1.0 - u) * (0.5 + 0.5 * px::rnd(seed, i + 70));
                            let q = bold::at(cam, l.x + d * dmath::cos(ang), l.z + d * dmath::sin(ang), 0.05 + y);
                            px::ink_disc(img, q, 3.4 * (1.0 - 0.5 * u), BRASS, 1.0);
                            px::disc(img, (q.0 - 1.0, q.1 - 1.0), 1.2, BRASS_HI, 1.0);
                        }
                        if u < 0.22 {
                            px::ink_star(img, at, 10.0 + 50.0 * u, 5.0, 8, l.t * 7.0, bold::WHITE, 1.0);
                        }
                    }
                    _ => {
                        let u = age / 0.5;
                        if u >= 1.0 {
                            continue;
                        }
                        // the floor breaks: cracks run out, dust rolls away, slabs fly
                        if self.vis_no_crater(p, l.t) {
                            cracks(
                                img,
                                cam,
                                drawn,
                                l.x,
                                l.z,
                                r * big,
                                7,
                                bold::ease_out((u / 0.3).min(1.0)),
                                3.0 - 1.5 * u,
                                1.0 - u,
                            );
                        }
                        for i in 0..10u64 {
                            let ang = i as f64 * TAU / 10.0 + px::rnd(seed, i);
                            let d = r * (0.4 + 1.0 * bold::ease_out(u)) * big;
                            let q = bold::at(cam, l.x + d * dmath::cos(ang), l.z + d * dmath::sin(ang), 0.1 + 0.3 * u);
                            px::disc(img, q, 7.0 + 5.0 * u, SMOKE, 0.75 * (1.0 - u));
                        }
                        if u < 0.25 {
                            px::ink_star(img, at, 10.0 + 40.0 * u, 6.0, 7, l.t * 7.0, bold::WHITE, 1.0);
                        }
                        px::chips(img, at, age, 0.5, 9, 40.0 * big, seed, IRON);
                        px::chips(img, at, age, 0.45, 5, 26.0 * big, seed + 5, bold::deep(col));
                    }
                }
            }
        }
        // ---- the shells in the air
        for (sh, _) in &flying {
            if self.bomb(sh.salvo) {
                continue;
            }
            if self.giant(sh.salvo) {
                self.giant_shell(p, img, cam, sh, t, flick);
                continue;
            }
            let (x, z, y, _) = shell_pos(sh, t);
            let c = bold::at(cam, x, z, y);
            let rp = (0.17 * bold::px_per_unit(cam, x, z, y)).max(3.2) * self.slug_size(sh.salvo);
            let back = shell_pos(sh, t - 0.03);
            let pb = bold::at(cam, back.0, back.1, back.2);
            let dir = (c.0 - pb.0, c.1 - pb.1);
            let dl = dmath::hypot(dir.0, dir.1).max(1e-6);
            let (ux, uy) = (dir.0 / dl, dir.1 / dl);
            match v.a {
                1 => {
                    // a comet: a white-hot head and a tail of fire that cools to smoke
                    for i in (1..=7u64).rev() {
                        let q = shell_pos(sh, t - 0.024 * i as f64);
                        if q.3 <= 0.0 {
                            continue;
                        }
                        let wob = (px::rnd(flick + sh.salvo as u64, i) - 0.5) * 2.5;
                        let cq = bold::at(cam, q.0, q.1, q.2);
                        let tail = match i {
                            1 | 2 => FIRE,
                            3 | 4 => EMBER,
                            _ => SOOT,
                        };
                        px::disc(
                            img,
                            (cq.0 + wob, cq.1 + wob),
                            rp * (1.3 - 0.13 * i as f64),
                            tail,
                            1.0 - i as f64 / 9.0,
                        );
                    }
                    px::ink_disc(img, c, rp * 1.2, FIRE, 1.0);
                    px::disc(img, c, rp * 0.78, HOT, 1.0);
                }
                2 => {
                    // a drop of molten brass, drops falling off behind it
                    for i in 1..=3u64 {
                        let q = shell_pos(sh, t - 0.05 * i as f64);
                        if q.3 > 0.0 {
                            px::ink_disc(
                                img,
                                bold::at(cam, q.0, q.1, q.2),
                                rp * (0.5 - 0.1 * i as f64),
                                BRASS,
                                1.0,
                            );
                        }
                    }
                    let ang = dmath::atan2(uy, ux);
                    let mut drop = vec![(c.0 - ux * rp * 2.7, c.1 - uy * rp * 2.7)];
                    for i in 0..=10 {
                        let a = ang - 2.0 + 4.0 * f64::from(i) / 10.0;
                        drop.push((c.0 + rp * 1.2 * dmath::cos(a), c.1 + rp * 1.2 * dmath::sin(a)));
                    }
                    px::ink_poly(img, &drop, BRASS, 1.0);
                    px::disc(img, (c.0 - rp * 0.35, c.1 - rp * 0.4), rp * 0.4, BRASS_HI, 1.0);
                }
                _ => {
                    // an iron ball with a brass band, lines of speed on its way down
                    if back.2 > y {
                        px::speed_lines(img, c, rp * 1.3, (ux, uy), 16.0, 5, SOOT, 0.85);
                    }
                    px::ink_disc(img, c, rp * 1.3, IRON, 1.0);
                    let spin = t * 9.0;
                    let band = (dmath::cos(spin) * rp * 1.2, dmath::sin(spin) * rp * 1.2);
                    px::line(
                        img,
                        (c.0 - band.0, c.1 - band.1),
                        (c.0 + band.0, c.1 + band.1),
                        2.2,
                        BRASS,
                        1.0,
                    );
                    px::disc(img, (c.0 - rp * 0.45, c.1 - rp * 0.45), rp * 0.3, BRASS_HI, 0.9);
                }
            }
        }
        self.vis3_bombs(p, img, f, drawn);
        // ---- the big one's landing stands over everything
        self.vis2_boom(p, img, f, drawn);
    }

    /// Whether no crater followed a landing at `t0` (a fight without the craters try-out), so the earthshaker's
    /// cracks have to be drawn by the landing itself.
    fn vis_no_crater(&self, p: &PictureCtx, t0: f64) -> bool {
        !bold::events_in(p, self.k, &["fx_crater"], t0 - 0.02, t0 + 0.06).any(|_| true)
    }

    /// The bell blast's treatments over the picture.
    #[allow(clippy::too_many_arguments)]
    fn blast_ink(
        &self,
        p: &PictureCtx,
        img: &mut Pic,
        cam: &Cam,
        e: &Event,
        t: f64,
        flick: u64,
        foe: Option<&DrawnBall>,
    ) {
        let age = t - e.t;
        let (x, z, ang, half, r1) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(8) + 0.5);
        let (ca, sa) = (dmath::cos(ang), dmath::sin(ang));
        let seed = (e.t * 1000.0) as u64;
        let bell = |d: f64, y: f64| bold::at(cam, x + d * ca, z + d * sa, y);
        let fan = |a: f64, d: f64, y: f64| bold::at(cam, x + d * dmath::cos(a), z + d * dmath::sin(a), y);
        let col = p.col[self.k];
        match self.vis.b {
            1 => {
                // buckshot: a tongue of fire out of the bell, a spread of brass shot, smoke that hangs
                if age < 0.2 {
                    let w = age / 0.2;
                    let len = 1.9 * (1.0 - w * w) + 0.2;
                    let wide = 0.42 * (1.0 - 0.5 * w);
                    let side = |s: f64, wd: f64, d: f64| {
                        bold::at(cam, x + d * ca - s * wd * sa, z + d * sa + s * wd * ca, 0.5)
                    };
                    let lick = |n: u64| 0.75 + 0.5 * px::rnd(seed + flick, n);
                    let flame = [
                        side(-1.0, wide, 0.7),
                        side(-1.0, wide * 0.75 * lick(1), 0.7 + len * 0.5),
                        bell(0.7 + len * (0.8 + 0.2 * lick(2)), 0.5),
                        side(1.0, wide * 0.75 * lick(3), 0.7 + len * 0.5),
                        side(1.0, wide, 0.7),
                    ];
                    px::ink_poly(img, &flame, FIRE, 1.0);
                    let core = [
                        side(-1.0, wide * 0.5, 0.7),
                        bell(0.7 + len * 0.6, 0.5),
                        side(1.0, wide * 0.5, 0.7),
                    ];
                    px::poly(img, &core, HOT, 1.0);
                    px::ink_star(img, bell(0.75, 0.5), 18.0 - 8.0 * w, 7.0, 8, e.t * 5.0, HOT, 1.0);
                }
                if age < 0.55 {
                    let w = (age / 0.45).min(1.0);
                    let fade = ((0.46 - age) / 0.12).clamp(0.0, 1.0);
                    for i in 0..18u64 {
                        let a = ang + half * (px::rnd(seed, i) * 2.0 - 1.0) * 0.9;
                        let d = 0.75 + (r1 * 0.72 - 0.75) * bold::ease_out(w) * (0.55 + 0.45 * px::rnd(seed, i + 20));
                        let q = fan(a, d, 0.45);
                        let q0 = fan(a, (d - 0.55 * (1.0 - w)).max(0.7), 0.45);
                        px::line(img, q0, q, 2.0, BRASS_HI, 0.85 * fade);
                        px::ink_disc(img, q, 3.6, BRASS, fade);
                        if i % 5 == 0 {
                            px::glint(img, q, 5.0, bold::WHITE, fade);
                        }
                    }
                }
                if age < 0.8 {
                    let u = age / 0.8;
                    for i in 0..5u64 {
                        let a = ang + (px::rnd(seed, i + 40) - 0.5) * 1.2;
                        let q = fan(a, 0.8 + 0.5 * u * px::rnd(seed, i + 50), 0.5 + 0.8 * u);
                        px::disc(img, q, 6.0 + 9.0 * u, SMOKE, 0.7 * (1.0 - u));
                    }
                }
                if let Some(d) = foe {
                    px::chips(img, d.s, age, 0.3, 8, 28.0, seed, BRASS_HI);
                }
            }
            2 => {
                // the sound barrier: white shock arcs race out of the bell, a ring of vapour round it
                for i in 0..4 {
                    let w = ((age - 0.035 * f64::from(i)) / 0.28).clamp(0.0, 1.0);
                    if w <= 0.0 || age > 0.4 {
                        continue;
                    }
                    let rr = 0.75 + (r1 - 0.75) * bold::ease_out(w);
                    let span = half * (0.5 + 0.17 * f64::from(i));
                    let arc: Vec<(f64, f64)> = (0..=12)
                        .map(|j| fan(ang - span + 2.0 * span * f64::from(j) / 12.0, rr, 0.45))
                        .collect();
                    px::ink_polyline(
                        img,
                        &arc,
                        4.5 - f64::from(i),
                        bold::WHITE,
                        (1.6 * (1.0 - age / 0.4)).min(1.0),
                    );
                }
                let (cb, cf) = (bell(0.7, R), bell(1.2, R));
                let fwd = (cf.0 - cb.0, cf.1 - cb.1);
                let fl = dmath::hypot(fwd.0, fwd.1).max(1e-6);
                let (ux, uy) = (fwd.0 / fl, fwd.1 / fl);
                for n in 0..2 {
                    let w = (age - 0.06 * f64::from(n)) / 0.3;
                    if !(0.0..1.0).contains(&w) {
                        continue;
                    }
                    let rad = 12.0 + 30.0 * bold::ease_out(w);
                    let mid = (
                        cb.0 + ux * 26.0 * w * f64::from(n + 1),
                        cb.1 + uy * 26.0 * w * f64::from(n + 1),
                    );
                    let ring: Vec<(f64, f64)> = (0..=20)
                        .map(|j| {
                            let th = f64::from(j) * TAU / 20.0;
                            let (cs, sn) = (dmath::cos(th) * rad, dmath::sin(th) * rad * 0.38);
                            (mid.0 - uy * cs + ux * sn, mid.1 + ux * cs + uy * sn)
                        })
                        .collect();
                    px::ink_polyline(img, &ring, 3.0 * (1.0 - w) + 1.0, bold::WHITE, 1.0 - w);
                }
                if let (Some(d), true) = (foe, age < 0.3) {
                    let w = age / 0.3;
                    px::ink_ring(
                        img,
                        d.s,
                        d.rp * (1.1 + 0.9 * w),
                        3.0 * (1.0 - w) + 0.5,
                        bold::WHITE,
                        1.0 - w,
                    );
                }
            }
            _ => {
                // dragon breath: a fan of flame, white at its root, that licks out and is gone
                let reach = r1 * 0.8;
                if age < 0.42 {
                    let grow = bold::ease_out((age / 0.12).min(1.0));
                    let fade = ((0.42 - age) / 0.14).min(1.0);
                    let root = ((age - 0.26) / 0.16).clamp(0.0, 1.0);
                    for (layer, (shade, len, wide)) in [(EMBER, 1.0, 1.0), (FIRE, 0.8, 0.78), (HOT, 0.5, 0.42)]
                        .into_iter()
                        .enumerate()
                    {
                        let d0 = 0.62 + root * reach * 0.55 * len;
                        let mut pts = vec![bold::at(cam, x + d0 * ca + 0.2 * sa, z + d0 * sa - 0.2 * ca, 0.45)];
                        for j in 0..=24u64 {
                            let w = j as f64 / 24.0;
                            let a = ang + half * wide * (2.0 * w - 1.0);
                            let tooth = if j % 2 == 0 { 1.0 } else { 0.7 };
                            let lick = 0.78 + 0.22 * px::rnd(seed + flick * 31, j + 40 * layer as u64);
                            let bow = 0.5 + 0.5 * dmath::cos((w - 0.5) * PI);
                            pts.push(fan(
                                a,
                                (0.62 + (reach - 0.62) * grow * len * tooth * lick * bow).max(d0),
                                0.45,
                            ));
                        }
                        pts.push(bold::at(cam, x + d0 * ca - 0.2 * sa, z + d0 * sa + 0.2 * ca, 0.45));
                        if layer == 0 {
                            px::ink_poly(img, &pts, shade, fade);
                        } else {
                            px::poly(img, &pts, shade, fade);
                        }
                    }
                    for i in 0..8u64 {
                        let w = ((age * 3.0 + px::rnd(seed, i)) % 1.0).abs();
                        let a = ang + half * 0.8 * (px::rnd(seed, i + 9) * 2.0 - 1.0);
                        px::disc(
                            img,
                            fan(a, 0.8 + reach * w, 0.5 + 0.5 * w),
                            2.4,
                            if i % 2 == 0 { HOT } else { FIRE },
                            fade * (1.0 - w),
                        );
                    }
                }
                if (0.3..0.75).contains(&age) {
                    px::chips(img, bell(reach * 0.6, 0.4), age - 0.3, 0.45, 10, 46.0, seed, EMBER);
                }
                if let (Some(d), true) = (foe, age < 0.3) {
                    px::chips(img, d.s, age, 0.3, 6, 24.0, seed + 3, bold::pale(col));
                }
            }
        }
    }
}
