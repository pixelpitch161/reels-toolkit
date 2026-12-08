//! TUBA's visual treatments (the rework's second page): three complete looks for each picked attack, switched by
//! the lab codes that begin with `V` (the engine's workbench passes them on in its `fx_look` event). This file
//! holds what they share, the changes to the balls and everything on the floor; `vis_ink.rs` holds what stands in
//! the ring and the crisp marks over the picture. It goes with the workbench once the picks are built.
//!
//! - swallow: `VA1` cyclone, `VA2` lights out, `VA3` big band.
//! - gust: `VG1` hurricane, `VG2` brass shout, `VG3` bell cannon.
//! - rampage: `VO1` freight train, `VO2` bull, `VO3` brass meteor.
//! - brass pen: `VB1` portcullis, `VB2` brass coil, `VB3` shining cell.
//! - belly flop: `VU1` meteor, `VU2` big top, `VU3` subsonic boom.

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::camera::V3;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{self, A, R_BALL as R};

use super::bold::rope_point;
use super::lab::recent;
use super::{TubaLook, bayer, inhale_light, mouth_of, q3, unit};

/// Which treatment each attack wears (0: the plain one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Vis {
    /// The swallow.
    pub a: u8,
    /// The swallow's breath kept inside its cone (0: not; 1 wind tunnel, 2 twister, 3 riptide), on the cyclone.
    pub(super) cone: u8,
    /// The gust.
    pub g: u8,
    /// The rampage.
    pub o: u8,
    /// The brass pen.
    pub b: u8,
    /// The belly flop.
    pub u: u8,
}

/// Fire, embers and white heat, as colours and as light.
pub(super) const FIRE: V3 = [255.0, 150.0, 40.0];
pub(super) const EMBER: V3 = [255.0, 84.0, 30.0];
pub(super) const HOT: V3 = [255.0, 250.0, 226.0];
const FIRE_L: V3 = [1.7, 0.85, 0.2];
const HOT_L: V3 = [1.6, 1.5, 1.3];
const GOLD_L: V3 = [1.55, 1.2, 0.55];

/// From angle `b` the short way round to `a`.
pub(super) fn adiff(a: f64, b: f64) -> f64 {
    (a - b + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI
}

/// The rope side (as the picture numbers them) nearest to a point.
fn side_near(p: [f64; 2]) -> usize {
    if p[1].abs() >= p[0].abs() {
        if p[1] >= 0.0 { 0 } else { 2 }
    } else if p[0] >= 0.0 {
        1
    } else {
        3
    }
}

/// Adds light, cut into the canvas's three dithered steps.
fn lit(light: &mut V3, tint: V3, v: f64, b: f64) {
    let q = q3(v.clamp(0.0, 1.0), b);
    if q > 0.0 {
        for ch in 0..3 {
            light[ch] += q * tint[ch];
        }
    }
}

/// Darkens to `1 - k` where `v` is 1, in the same steps.
fn dark(light: &mut V3, v: f64, b: f64, k: f64) {
    let q = q3(v.clamp(0.0, 1.0), b);
    if q > 0.0 {
        let m = 1.0 - k.min(1.0) * q;
        for ch in light.iter_mut() {
            *ch *= m;
        }
    }
}

/// The whole floor darker, but for a round pool of radius `r` (soft over half a unit).
fn dim_but(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], r: f64, k: f64) {
    for (j, light) in ic.iter_mut().enumerate() {
        let d = dmath::hypot(c.sxp[j] - at[0], c.szp[j] - at[1]);
        dark(light, (d - r) / 0.5, bayer(c.xs[j], c.ys[j]), k);
    }
}

/// A filled wedge of light from `at` toward `ang`, `half` wide to either side, between `r0` and `r1`.
#[allow(clippy::too_many_arguments)]
fn wedge(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], ang: f64, half: f64, r0: f64, r1: f64, tint: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d < r0 || d > r1 {
            continue;
        }
        let off = adiff(dmath::atan2(dz, dx), ang).abs();
        if off > half {
            continue;
        }
        let v = ((half - off) / 0.12).min(1.0) * ((r1 - d) / 0.3).min(1.0);
        lit(light, tint, v * k, bayer(c.xs[j], c.ys[j]));
    }
}

/// A wedge burnt into the floor, with glowing edges while `glow` is above 0.
#[allow(clippy::too_many_arguments)]
fn scorch_wedge(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], ang: f64, half: f64, r1: f64, k: f64, glow: f64) {
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d > r1 + 0.1 {
            continue;
        }
        let off = adiff(dmath::atan2(dz, dx), ang).abs();
        if off > half + 0.06 {
            continue;
        }
        let b = bayer(c.xs[j], c.ys[j]);
        // streaky: burnt harder along some rays
        let ray = 0.6 + 0.4 * dmath::sin(off * 23.0 + ang * 7.0).abs();
        let inside = ((half - off) / 0.1).clamp(0.0, 1.0) * ((r1 - d) / 0.4).clamp(0.0, 1.0);
        dark(light, inside * ray, b, k);
        if glow > 0.0 {
            let edge = (1.0 - (half - off).abs() / 0.07).max(1.0 - (r1 - d).abs() / 0.12);
            lit(light, FIRE_L, edge * glow, b);
        }
    }
}

/// Cracks in the floor round `at`: dark jagged lines out to `r`, lit from inside while `glow` is above 0.
#[allow(clippy::too_many_arguments)]
fn cracks(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], r: f64, n: u64, seed: u64, k: f64, glow: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d > r || d < 0.05 {
            continue;
        }
        let ang = dmath::atan2(dz, dx);
        let mut v: f64 = 0.0;
        for i in 0..n {
            let a0 = dmath::TAU * (i as f64 + 0.7 * bold::px::rnd(seed, i)) / n as f64;
            let len = r * (0.55 + 0.45 * bold::px::rnd(seed, i + 40));
            if d > len {
                continue;
            }
            // each crack wanders as it runs out, and forks once
            let bend = 0.22 * dmath::sin(d * 4.3 + i as f64 * 1.9) + 0.1 * dmath::sin(d * 11.0 + i as f64);
            let fork = if d > len * 0.5 {
                0.28 * (d - len * 0.5) / len
            } else {
                0.0
            };
            for a in [a0 + bend, a0 + bend + fork * 2.2] {
                let across = (adiff(ang, a).abs() * d).min(1.0);
                let w = 0.055 * (1.0 - d / len) + 0.018;
                v = v.max(1.0 - across / w);
            }
        }
        if v > 0.0 {
            let b = bayer(c.xs[j], c.ys[j]);
            dark(light, v * 1.4, b, 0.8 * k);
            if glow > 0.0 {
                lit(light, FIRE_L, v * glow * (1.0 - d / r), b);
            }
        }
    }
}

/// The breath's true half-angle: the engine pulls 40 degrees to either side of the bell.
pub(super) const CONE_HALF: f64 = 0.698;

/// The breath drawn only where it pulls: the cone from the ball at `at` toward `th` out to `far`, a shade
/// darker than the floor with a bright rim, and lines that start at its far end and run in to the bell.
/// `kind` 1: straight streaks down nine rays; 2: slanted bands that turn like a twister; 3: chevrons.
#[allow(clippy::too_many_arguments)]
fn cone_floor(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], th: f64, far: f64, k: f64, t: f64, kind: u8) {
    if k <= 0.0 || far <= R {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d < R * 0.95 || d > far {
            continue;
        }
        let a = adiff(dmath::atan2(dz, dx), th);
        if a.abs() > CONE_HALF {
            continue;
        }
        let b = bayer(c.xs[j], c.ys[j]);
        let w = a / CONE_HALF;
        let u = (d - R) / (far - R);
        dark(light, 1.0, b, (0.42 - 0.2 * u) * k);
        // the rim: its two sides and the far end the lines start from
        let side = d * (CONE_HALF - a.abs());
        if side < 0.05 || far - d < 0.06 {
            lit(light, [1.3, 1.4, 1.8], 1.6 * k, b);
            continue;
        }
        let (v, tint): (f64, V3) = match kind {
            1 => {
                let rc = (w * 0.5 + 0.5) * 9.0;
                let ray = rc.floor();
                let off = (rc - ray - 0.5).abs() * (2.0 * CONE_HALF / 9.0) * d;
                let s = (dmath::pow(u, 0.7) * 2.2 + t * 3.4 + bold::px::rnd(ray as u64, 5)).rem_euclid(1.0);
                (
                    if off < 0.045 && s < 0.55 { 1.0 - s / 0.55 } else { 0.0 },
                    [1.4, 1.5, 1.9],
                )
            }
            2 => {
                let band = dmath::cos(dmath::TAU * w + u * 11.0 + t * 13.0);
                let back = dmath::cos(-dmath::TAU * w + u * 11.0 + t * 13.0);
                (
                    ((band - 0.45) * 2.4).max(0.0) + ((back - 0.8) * 2.0).max(0.0),
                    [1.0, 1.5, 1.9],
                )
            }
            _ => {
                let s = ((u + 0.24 * w.abs()) * 3.4 + t * 3.8).rem_euclid(1.0);
                (
                    if s < 0.34 {
                        (1.0 - s / 0.34) * (1.25 - 0.6 * u)
                    } else {
                        0.0
                    },
                    [2.3, 1.5, 0.35],
                )
            }
        };
        if v > 0.0 {
            lit(light, tint, v * 2.2 * k, b);
        }
    }
}

/// Whirlpool arms round `at`, turning inward.
#[allow(clippy::too_many_arguments)]
fn spiral(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], r: f64, th: f64, t: f64, tint: V3, k: f64) {
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d > r {
            continue;
        }
        let ang = dmath::atan2(dz, dx);
        let arm = dmath::cos(3.0 * ang + 4.6 * d + t * 15.0);
        // bold in front of the bell, faint behind it
        let front = if adiff(ang, th).abs() < 0.9 { 1.0 } else { 0.32 };
        let v = (arm - 0.25) * 2.6 * (1.0 - d / r).sqrt() * front;
        lit(light, tint, v * k, bayer(c.xs[j], c.ys[j]));
    }
}

/// A dark lane from `a` to `b` (a skid, a burn).
fn dark_lane(ic: &mut [V3], c: &CanvasCtx<'_>, a: [f64; 2], b: [f64; 2], half_w: f64, k: f64) {
    let (vx, vz) = (b[0] - a[0], b[1] - a[1]);
    let len2 = vx * vx + vz * vz;
    if len2 <= 1e-9 || k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        let u = (((x - a[0]) * vx + (z - a[1]) * vz) / len2).clamp(0.0, 1.0);
        let d = dmath::hypot(x - a[0] - u * vx, z - a[1] - u * vz);
        dark(light, 1.0 - d / half_w, bayer(c.xs[j], c.ys[j]), k);
    }
}

/// A lane of fire from `a` to `b`: it flickers along its length.
fn fire_lane(ic: &mut [V3], c: &CanvasCtx<'_>, a: [f64; 2], b: [f64; 2], half_w: f64, t: f64, k: f64) {
    let (vx, vz) = (b[0] - a[0], b[1] - a[1]);
    let len2 = vx * vx + vz * vz;
    if len2 <= 1e-9 || k <= 0.0 {
        return;
    }
    let len = len2.sqrt();
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        let u = (((x - a[0]) * vx + (z - a[1]) * vz) / len2).clamp(0.0, 1.0);
        let d = dmath::hypot(x - a[0] - u * vx, z - a[1] - u * vz);
        let lick = 0.7 + 0.3 * dmath::sin(u * len * 9.0 - t * 31.0) * dmath::sin(u * len * 4.1 + t * 17.0);
        let v = (1.0 - d / (half_w * lick)).max(0.0);
        let bb = bayer(c.xs[j], c.ys[j]);
        lit(light, FIRE_L, v * k, bb);
        lit(light, HOT_L, (v - 0.6) * 2.0 * k, bb);
    }
}

/// One charge of the rampage: its `dash` event, where it began, when it ended and the ram that ended it.
pub(super) struct Charge<'a> {
    pub e: &'a Event,
    pub from: [f64; 2],
    pub dir: [f64; 2],
    pub t_end: f64,
    pub hit: Option<&'a Event>,
}

impl TubaLook {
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
                Some("VA") if n >= 4 => {
                    self.vis.a = 1;
                    self.vis.cone = n - 3;
                }
                Some("VA") => self.vis.a = n,
                Some("VG") => self.vis.g = n,
                Some("VO") => self.vis.o = n,
                Some("VB") => self.vis.b = n,
                Some("VU") => self.vis.u = n,
                _ => {}
            }
        }
    }

    /// The rampage's charges that began in the last `back` seconds.
    pub(super) fn charges<'a>(&self, p: &'a PictureCtx, t: f64, back: f64) -> Vec<Charge<'a>> {
        let k = self.k;
        let beat = p.show.grid.beat;
        recent(p, k, t, back)
            .filter(|(_, e)| e.kind == "dash" && e.fields.len() >= 4)
            .map(|(_, e)| {
                let hit = bold::events_in(p, k, &["hit:ram"], e.t, e.t + 1.1 * beat).next();
                Charge {
                    e,
                    from: p.run.p(p.sim_i(e.t), k),
                    dir: [e.f(3), e.f(4)],
                    t_end: hit.map_or(e.t + 1.05 * beat, |h| h.t),
                    hit,
                }
            })
            .collect()
    }

    /// When and where the enemy spat at `t_spit` meets the rope as a cannonball (a second on, where it then is,
    /// when it meets none).
    pub(super) fn cannon_of(&self, p: &PictureCtx, t_spit: f64) -> (f64, [f64; 2]) {
        match bold::events_in(p, self.k, &["hit:cannon"], t_spit, t_spit + 1.0).next() {
            Some(h) => (h.t, [h.f(5), h.f(6)]),
            None => (t_spit + 1.0, p.run.p(p.sim_i(t_spit + 1.0), 1 - self.k)),
        }
    }

    /// The rampage's wind-up at `t`: how far through it (0 to 1).
    pub(super) fn winding(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        let beat = p.show.grid.beat;
        recent(p, self.k, t, 0.75 * beat)
            .filter(|(_, e)| e.kind == "tell" && (e.f(3) - 0.75 * beat).abs() < 0.02)
            .last()
            .map(|(_, e)| ((t - e.t) / (0.75 * beat)).clamp(0.0, 1.0))
    }

    /// The belly flop in the air at `t`: its `fx_hop` event and how far through it.
    pub(super) fn flopping<'a>(&self, p: &'a PictureCtx, t: f64) -> Option<(&'a Event, f64)> {
        let (_, e) = recent(p, self.k, t, 3.0)
            .filter(|(_, e)| e.kind == "fx_hop" && e.i(5) == 1)
            .last()?;
        let u = (t - e.t) / e.f(3).max(1e-6);
        (0.0..1.0).contains(&u).then_some((e, u))
    }

    /// The treatments' changes to the balls.
    pub(super) fn vis_state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64) {
        let k = self.k;
        let v = self.vis;
        let g = &p.show.grid;
        let beat = g.beat;
        if kk == k {
            // the swallow: the tuba with its mouth full
            let full = self.holding(t);
            if full > 0.0 {
                match v.a {
                    1 => st.scale *= 1.0 + 0.15 * full + 0.03 * full * dmath::sin(t * 38.0),
                    2 => st.glow += 0.9 * full,
                    3 => {
                        let ph = ((t - g.t_fight) / beat * 2.0).rem_euclid(1.0);
                        st.scale *= 1.0 + 0.13 * full * (1.0 - ph) * (1.0 - ph);
                    }
                    _ => {}
                }
            }
            // the gust: the bell kicks
            if v.g == 3
                && let Some((age, _)) = bold::since(p, k, &["gust"], t, 0.16)
            {
                let q = 1.0 - age / 0.16;
                st.sx = Some(1.0 - 0.14 * q);
                st.sy = Some(1.0 + 0.1 * q);
            }
            // the rampage
            if let Some(u) = self.winding(p, t) {
                match v.o {
                    1 => {
                        st.sx = Some(1.0 + 0.05 * dmath::sin(t * 60.0) * u);
                    }
                    2 => {
                        st.sx = Some(1.0 + 0.07 * dmath::sin(t * 75.0) * u);
                        st.sy = Some(1.0 - 0.05 * u);
                        st.glow += 0.6 * u;
                    }
                    3 => {
                        st.scale *= 1.0 - 0.12 * u;
                        st.glow += 1.2 * u;
                    }
                    _ => {}
                }
            }
            if v.o != 0 && self.charges(p, t, 0.6).iter().any(|c| t < c.t_end) {
                st.sx = Some(1.12);
                st.sy = Some(0.92);
                if v.o == 3 {
                    st.glow += 1.4;
                }
            }
            // the belly flop
            if let Some((_, u)) = self.flopping(p, t) {
                match v.u {
                    1 => st.lift *= 1.8,
                    2 => st.th += 13.0 * u * (1.0 - bold::ease_in((u - 0.85) / 0.15)),
                    _ => {}
                }
            }
            return;
        }
        // the enemy
        if v.a == 1
            && let Some((reach, kq)) = self.inhaling(t)
            && st.vis
        {
            // stretched toward the bell while the breath has it
            let (me, th, _) = self.mouth(p, t);
            let rel = [st.p[0] - me[0], st.p[1] - me[1]];
            let d = dmath::hypot(rel[0], rel[1]);
            if d < reach + 2.2 * R && adiff(dmath::atan2(rel[1], rel[0]), th).abs() < 0.75 {
                let pull = 0.22 * kq * (1.0 - d / (reach + 2.2 * R)).max(0.2);
                let across = (rel[0] / d.max(1e-6)).abs();
                st.sx = Some(1.0 + pull * (2.0 * across - 1.0));
                st.sy = Some(1.0 - pull * (2.0 * across - 1.0));
            }
        }
        if let Some((age, _)) = bold::since(p, k, &["hit:gust"], t, 0.5) {
            match v.g {
                1 => {
                    // bowled over
                    st.th += 16.0 * age * (1.0 - age / 0.5);
                    st.lift += 0.4 * dmath::sin(dmath::PI * age / 0.5);
                }
                2 if age < 0.2 => {
                    let q = 1.0 - age / 0.2;
                    st.sx = Some(1.0 - 0.3 * q);
                    st.sy = Some(1.0 + 0.24 * q);
                }
                _ => {}
            }
        }
        if let Some((age, _)) = bold::since(p, k, &["hit:flop"], t, 0.6) {
            match v.u {
                1 => st.lift += 0.7 * dmath::sin(dmath::PI * (age / 0.45).min(1.0)),
                2 => {
                    // a pancake that springs back
                    let q = if age < 0.3 {
                        1.0
                    } else {
                        -0.35 * dmath::sin(dmath::PI * (age - 0.3) / 0.3) + (1.0 - (age - 0.3) / 0.1).max(0.0)
                    };
                    st.sx = Some(1.0 + 0.5 * q);
                    st.sy = Some(1.0 - 0.6 * q);
                }
                3 => st.lift += 1.1 * dmath::sin(dmath::PI * (age / 0.6).min(1.0)),
                _ => {}
            }
        }
    }

    /// The breath on the floor, in the swallow's treatment (the plain cone's place).
    pub(super) fn vis_breath(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, reach: f64, kk: f64) {
        let st = &c.fs[self.k];
        let m = mouth_of(st.p, st.th);
        let far = R * 2.0 + reach;
        if self.vis.cone != 0 {
            cone_floor(ic, c, st.p, st.th, far, kk, c.t, self.vis.cone);
            return;
        }
        let (tint, gain, dim): (V3, f64, f64) = match self.vis.a {
            1 => ([0.8, 0.95, 1.3], 1.2, 0.75),
            2 => ([1.25, 1.15, 1.5], 0.0, 0.0),
            _ => ([1.45, 1.15, 0.6], 1.0, 0.45),
        };
        for (j, light) in ic.iter_mut().enumerate() {
            let b = bayer(c.xs[j], c.ys[j]);
            let (br, dk) = inhale_light(c.sxp[j], c.szp[j], st.p, st.th, reach, kk, c.t, b);
            if self.vis.a == 2 {
                // lights out: the hall goes dark and the breath is a beam
                let m_ = if dk > 0.0 { 1.0 + 1.5 * dk } else { 1.0 - 0.62 * kk };
                for (v, &w) in light.iter_mut().zip(&tint) {
                    *v = *v * m_ + dk * 1.1 * w;
                }
            } else {
                for (v, &w) in light.iter_mut().zip(&tint) {
                    *v *= 1.0 - dim * dk;
                    *v += br * gain * w;
                }
            }
        }
        match self.vis.a {
            1 => spiral(ic, c, m, far, st.th, c.t, [1.0, 1.2, 1.6], 2.0 * kk),
            2 => {
                for s in [-1.0, 1.0] {
                    let a = st.th + 0.78 * s;
                    let to = [st.p[0] + dmath::cos(a) * far, st.p[1] + dmath::sin(a) * far];
                    floor::lane(ic, c, st.p, to, 0.05, [1.4, 1.3, 1.6], kk);
                }
            }
            _ => {
                // five stave lines run into the bell
                for j in -2..=2 {
                    let a = st.th + 0.15 * f64::from(j);
                    let from = [st.p[0] + dmath::cos(a) * far, st.p[1] + dmath::sin(a) * far];
                    floor::lane(ic, c, from, m, 0.035, GOLD_L, 0.9 * kk);
                }
            }
        }
        let _ = p;
    }

    /// Everything else the treatments put on the floor.
    pub(super) fn vis_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let k = self.k;
        let o = 1 - k;
        let v = self.vis;
        let t = c.t;
        if t >= p.t_ko {
            return;
        }
        let beat = p.show.grid.beat;
        let tint = bold::light(p.col[k]);
        let gold = bold::light(bold::GOLD);
        // ---- the heavyweight: every footfall leaves a dent and a puff
        for (_, e) in recent(p, k, t, 0.8) {
            if e.kind == "fx_step" {
                let age = t - e.t;
                let side = if e.i(5) == 1 { 0.2 } else { -0.2 };
                let me = p.run.p(p.sim_i(e.t), k);
                let vel = {
                    let b4 = p.run.p(p.sim_i(e.t - 0.05), k);
                    unit(dmath::atan2(me[1] - b4[1], me[0] - b4[0]))
                };
                let at = [e.f(3) - vel[1] * side, e.f(4) + vel[0] * side];
                floor::shade(ic, c, at[0], at[1], 0.3, 0.3 * (1.0 - age / 0.8));
                if age < 0.28 {
                    let u = age / 0.28;
                    floor::band(
                        ic,
                        c,
                        Family::Air,
                        at[0],
                        at[1],
                        0.25 + 0.4 * u,
                        1.0 - u,
                        t,
                        [1.0, 1.0, 1.1],
                        0.55,
                    );
                }
            }
        }
        // ---- the swallow: the carry and the spit
        if v.a != 0 {
            for q in &self.pahs {
                let age = t - q.t;
                if q.caught == 0 || !(0.0..4.0).contains(&age) || q.t > p.t_ko {
                    continue;
                }
                let (_, _, m) = self.bold_mouth(p, q.t);
                let (t_hit, end) = self.cannon_of(p, q.t);
                let since = t - t_hit;
                match v.a {
                    1 => {
                        // dust rolls off the bell, and the floor lifts where the cannonball meets the rope
                        let w = age / 0.5;
                        if w < 1.0 {
                            floor::band(
                                ic,
                                c,
                                Family::Air,
                                m[0],
                                m[1],
                                0.3 + 1.9 * bold::ease_out(w),
                                1.0 - w,
                                t,
                                [1.1, 1.1, 1.2],
                                1.3,
                            );
                        }
                        for (lag, kq) in [(0.0, 1.6), (0.2, 1.0)] {
                            let w = since / 0.55 - lag;
                            if (0.0..1.0).contains(&w) {
                                let r = 0.3 + 2.4 * bold::ease_out(w);
                                floor::band(ic, c, Family::Quake, end[0], end[1], r, 1.0 - w, t, tint, kq);
                            }
                        }
                    }
                    2 => {
                        // the cannonball burns a track across the floor, and a patch where it lands
                        let mut path = vec![m];
                        let t_now = t.min(t_hit);
                        let mut tj = q.t + 0.04;
                        while tj < t_now && path.len() < 12 {
                            path.push(p.run.p(p.sim_i(tj), o));
                            tj += 0.07;
                        }
                        path.push(if t < t_hit { c.fs[o].p } else { end });
                        let burn = 0.55 * (1.0 - age / 4.0);
                        let fire = 1.6 * (1.0 - (age - (t_hit - q.t)).max(0.0) / 0.8).max(0.0);
                        for w in path.windows(2) {
                            dark_lane(ic, c, w[0], w[1], 0.2, burn);
                            if fire > 0.0 {
                                fire_lane(ic, c, w[0], w[1], 0.26, t, fire);
                            }
                        }
                        if since >= 0.0 {
                            floor::shade(ic, c, end[0], end[1], 0.8, 0.55 * (1.0 - since / 3.0).max(0.0));
                            if since < 0.7 {
                                floor::disc(ic, c, end[0], end[1], 0.7, FIRE_L, 1.3 * (1.0 - since / 0.7));
                            }
                        }
                    }
                    _ => {
                        for (lag, kq) in [(0.0, 1.5), (0.16, 1.1), (0.32, 0.7)] {
                            let w = age / 0.6 - lag;
                            if (0.0..1.0).contains(&w) {
                                let r = 0.3 + 2.6 * bold::ease_out(w);
                                floor::sector(ic, c, Family::Brass, m[0], m[1], r, 1.0 - w, t, tint, kq, q.angle, 1.1);
                            }
                        }
                        let w = since / 0.5;
                        if (0.0..1.0).contains(&w) {
                            floor::band(
                                ic,
                                c,
                                Family::Brass,
                                end[0],
                                end[1],
                                0.3 + 2.0 * bold::ease_out(w),
                                1.0 - w,
                                t,
                                gold,
                                1.5,
                            );
                        }
                    }
                }
            }
            // while it carries the enemy
            if let Some((h, q)) = self.ride(t, 0.0) {
                let at = c.fs[k].p;
                let u = ((t - h.t_gulp) / (h.t_spit - h.t_gulp).max(1e-6)).clamp(0.0, 1.0);
                match v.a {
                    1 => {
                        // the whirlpool closes on the bell as it gulps
                        let w = (t - h.t_gulp) / 0.2;
                        if w < 1.0 {
                            let m = mouth_of(at, c.fs[k].th);
                            floor::ring(ic, c, m[0], m[1], 2.2 * (1.0 - w), 0.1, [0.9, 1.05, 1.4], 1.0 - w);
                        }
                    }
                    2 => {
                        // the aim is a hot thin line that tightens
                        let end = rope_point(at, q.angle);
                        let d = unit(q.angle);
                        let from = [at[0] + d[0] * R, at[1] + d[1] * R];
                        floor::lane(ic, c, from, end, 0.12 - 0.08 * u, [1.7, 0.5, 0.4], 0.7 + 0.6 * u);
                        dim_but(ic, c, at, 1.6, 0.4);
                    }
                    _ => {
                        // the oom and the pah pump out of it on the half beat
                        let ph = ((t - p.show.grid.t_fight) / beat * 2.0).rem_euclid(1.0);
                        floor::band(
                            ic,
                            c,
                            Family::Brass,
                            at[0],
                            at[1],
                            0.6 + 1.3 * ph,
                            1.0 - ph,
                            t,
                            tint,
                            1.1,
                        );
                    }
                }
            }
        }
        // ---- the gust
        if v.g != 0 {
            for (_, e) in recent(p, k, t, 3.0) {
                if e.kind != "fx_arc" || e.i(10) != 0 {
                    continue;
                }
                let at = [e.f(3), e.f(4)];
                let (ang, half, r0, r1, secs) = (e.f(5), e.f(6), e.f(7), e.f(8), e.f(9));
                let age = t - e.t;
                let u = age / secs.max(1e-6);
                match v.g {
                    1 => {
                        // a wall of wind: the floor lifts in tiles behind its bright front, and dust hangs after
                        if u < 1.0 {
                            let r = r0 + (r1 - r0) * bold::ease_out(u);
                            wedge(
                                ic,
                                c,
                                at,
                                ang,
                                half,
                                (r - 0.45).max(0.0),
                                r,
                                [1.2, 1.25, 1.5],
                                1.5 * (1.0 - u * u),
                            );
                            floor::sector(
                                ic,
                                c,
                                Family::Quake,
                                at[0],
                                at[1],
                                (r - 0.5).max(0.2),
                                1.0,
                                t,
                                [1.0, 1.0, 1.2],
                                1.3,
                                ang,
                                half,
                            );
                            floor::sector(
                                ic,
                                c,
                                Family::Quake,
                                at[0],
                                at[1],
                                (r - 1.1).max(0.2),
                                0.7,
                                t,
                                [1.0, 1.0, 1.2],
                                0.8,
                                ang,
                                half,
                            );
                        } else if age < 0.9 {
                            let w = (age - secs) / (0.9 - secs);
                            floor::sector(
                                ic,
                                c,
                                Family::Air,
                                at[0],
                                at[1],
                                r1 + 0.3 * w,
                                1.0 - w,
                                t,
                                [1.1, 1.1, 1.25],
                                1.0,
                                ang,
                                half,
                            );
                            floor::sector(
                                ic,
                                c,
                                Family::Air,
                                at[0],
                                at[1],
                                r1 * 0.6,
                                1.0 - w,
                                t,
                                [1.1, 1.1, 1.25],
                                0.7,
                                ang,
                                half,
                            );
                        }
                    }
                    2 => {
                        // a shout: the floor in front flashes gold and brass bands roll out
                        if age < 0.3 {
                            wedge(ic, c, at, ang, half, r0, r1, GOLD_L, 1.1 * (1.0 - age / 0.3));
                        }
                        for (lag, kq) in [(0.0, 1.6), (0.18, 1.2), (0.36, 0.8)] {
                            let w = age / 0.5 - lag;
                            if (0.0..1.0).contains(&w) {
                                let r = r0 + (r1 - r0) * bold::ease_out(w);
                                floor::sector(ic, c, Family::Brass, at[0], at[1], r, 1.0 - w, t, tint, kq, ang, half);
                            }
                        }
                    }
                    _ => {
                        // a cannon: one white flash, then the burn it leaves, its edges glowing
                        if age < 0.1 {
                            wedge(ic, c, at, ang, half, r0, r1, HOT_L, 2.0 * (1.0 - age / 0.1));
                        }
                        let fade = (1.0 - age / 3.0).clamp(0.0, 1.0);
                        let glow = (1.0 - age / 0.8).max(0.0) * (0.75 + 0.25 * dmath::sin(t * 40.0));
                        scorch_wedge(ic, c, at, ang, half, r1 * 0.92, 0.6 * fade, glow);
                    }
                }
            }
        }
        // ---- the rampage
        if v.o != 0 {
            if let Some(u) = self.winding(p, t) {
                let me = c.fs[k].p;
                let foe = c.fs[o].p;
                let aim = dmath::atan2(foe[1] - me[1], foe[0] - me[0]);
                let d = unit(aim);
                match v.o {
                    1 => {
                        wedge(ic, c, me, aim, 0.32, R, 3.2, [1.5, 1.4, 1.0], 0.4 + 0.6 * u);
                        self.rails(ic, c, me, d, 1.0, bold::ease_out(u));
                    }
                    2 => {
                        floor::disc(ic, c, me[0], me[1], 1.05 + 0.12 * dmath::sin(t * 30.0), FIRE_L, 1.5 * u);
                        let to = rope_point(me, aim);
                        floor::dashes(ic, c, me, to, 0.1, 0.35, t * 9.0, FIRE_L, 1.2 * u);
                    }
                    _ => {
                        for j in 0..3 {
                            let ph = (u * 2.0 + f64::from(j) / 3.0).rem_euclid(1.0);
                            floor::ring(
                                ic,
                                c,
                                me[0],
                                me[1],
                                0.6 + 1.5 * (1.0 - ph),
                                0.06,
                                gold,
                                dmath::sin(dmath::PI * ph),
                            );
                        }
                        let to = rope_point(me, aim);
                        floor::lane(ic, c, me, to, 0.03, gold, 0.9 * u);
                    }
                }
            }
            for ch in self.charges(p, t, 4.0) {
                let age = t - ch.e.t;
                let live = t < ch.t_end;
                let now = if live { c.fs[k].p } else { p.run.p(p.sim_i(ch.t_end), k) };
                let since = (t - ch.t_end).max(0.0);
                let hit = ch.hit.filter(|_| !live);
                match v.o {
                    1 => {
                        // the track stays down a moment after it has passed
                        if live {
                            wedge(
                                ic,
                                c,
                                now,
                                dmath::atan2(ch.dir[1], ch.dir[0]),
                                0.32,
                                R,
                                3.2,
                                [1.5, 1.4, 1.0],
                                1.0,
                            );
                        }
                        self.rails(ic, c, ch.from, ch.dir, 1.0 - since / 1.4, 1.0);
                        if let Some(h) = hit
                            && since < 0.45
                        {
                            let w = since / 0.45;
                            floor::band(
                                ic,
                                c,
                                Family::Quake,
                                h.f(5),
                                h.f(6),
                                0.3 + 1.8 * bold::ease_out(w),
                                1.0 - w,
                                t,
                                tint,
                                1.4,
                            );
                        }
                    }
                    2 => {
                        dark_lane(ic, c, ch.from, now, 0.3, 0.55 * (1.0 - since / 3.5).max(0.0));
                        fire_lane(
                            ic,
                            c,
                            ch.from,
                            now,
                            0.46,
                            t,
                            if live { 2.4 } else { 2.2 * (1.0 - since / 1.3).max(0.0) },
                        );
                        if let Some(h) = hit {
                            let at = [h.f(5), h.f(6)];
                            let seed = (h.t * 977.0) as u64;
                            cracks(
                                ic,
                                c,
                                at,
                                1.7,
                                8,
                                seed,
                                (1.0 - since / 3.5).max(0.0),
                                (1.0 - since / 0.7).max(0.0) * 1.6,
                            );
                            if since < 0.4 {
                                let w = since / 0.4;
                                floor::band(
                                    ic,
                                    c,
                                    Family::Noise,
                                    at[0],
                                    at[1],
                                    0.3 + 2.0 * bold::ease_out(w),
                                    1.0 - w,
                                    t,
                                    FIRE_L,
                                    1.5,
                                );
                            }
                        }
                    }
                    _ => {
                        if age < 1.0 {
                            floor::lane(ic, c, ch.from, now, 0.2, gold, 1.6 * (1.0 - age));
                            floor::lane(ic, c, ch.from, now, 0.07, HOT_L, 1.8 * (1.0 - age));
                        }
                        if let Some(h) = hit
                            && since < 0.5
                        {
                            let w = since / 0.5;
                            let at = [h.f(5), h.f(6)];
                            floor::disc(ic, c, at[0], at[1], 1.2, HOT_L, 1.6 * (1.0 - w * 3.0).max(0.0));
                            for (lag, kq) in [(0.0, 1.6), (0.25, 1.0)] {
                                let x = w - lag;
                                if x > 0.0 {
                                    floor::band(
                                        ic,
                                        c,
                                        Family::Brass,
                                        at[0],
                                        at[1],
                                        0.3 + 2.4 * bold::ease_out(x),
                                        1.0 - x,
                                        t,
                                        gold,
                                        kq,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        // ---- the brass pen
        if v.b != 0
            && let Some((e, end)) = self.lab_pen(p, t)
        {
            let at = [e.f(3), e.f(4)];
            let rad = e.f(5);
            let age = t - e.t;
            let fade = end.map_or(1.0, |d| (1.0 - d / 0.3).max(0.0));
            let clang = bold::since(p, k, &["clang"], t, 0.4);
            match v.b {
                1 => {
                    // a groove where the bars stand, and the dust of their landing
                    for (j, light) in ic.iter_mut().enumerate() {
                        let d = dmath::hypot(c.sxp[j] - at[0], c.szp[j] - at[1]);
                        dark(light, 1.0 - (d - rad).abs() / 0.14, bayer(c.xs[j], c.ys[j]), 0.6 * fade);
                    }
                    let w = (age - 0.2) / 0.5;
                    if (0.0..1.0).contains(&w) {
                        floor::band(
                            ic,
                            c,
                            Family::Air,
                            at[0],
                            at[1],
                            rad + 0.5 * w,
                            1.0 - w,
                            t,
                            [1.1, 1.1, 1.2],
                            1.2,
                        );
                        floor::band(
                            ic,
                            c,
                            Family::Quake,
                            at[0],
                            at[1],
                            rad + 0.9 * bold::ease_out(w),
                            1.0 - w,
                            t,
                            tint,
                            1.0,
                        );
                    }
                }
                2 => {
                    floor::ring(ic, c, at[0], at[1], rad, 0.07, gold, 0.9 * fade);
                    // every bump rings inward off the tubing
                    if let Some((ago, _)) = clang {
                        let w = ago / 0.4;
                        floor::band(
                            ic,
                            c,
                            Family::Brass,
                            at[0],
                            at[1],
                            rad * (1.0 - 0.8 * w),
                            1.0 - w,
                            t,
                            tint,
                            1.3 * fade,
                        );
                    }
                }
                _ => {
                    // the cell is lit gold and the hall outside goes dim; two rings stand in it and beat
                    dim_but(ic, c, at, rad + 0.1, 0.5 * fade * (age / 0.25).min(1.0));
                    floor::disc(ic, c, at[0], at[1], rad, GOLD_L, 0.42 * fade);
                    let ph = ((t - p.show.grid.t_fight) / beat).rem_euclid(1.0);
                    for part in [0.45, 0.8] {
                        floor::ring(
                            ic,
                            c,
                            at[0],
                            at[1],
                            rad * part,
                            0.05,
                            gold,
                            (0.4 + 0.6 * (1.0 - ph)) * fade,
                        );
                    }
                    floor::ring(ic, c, at[0], at[1], rad, 0.06, HOT_L, fade);
                    if let Some((ago, q)) = clang {
                        floor::disc(ic, c, q.f(3), q.f(4), 0.55, HOT_L, 1.3 * (1.0 - ago / 0.4));
                    }
                }
            }
        }
        // ---- the belly flop
        if v.u != 0 {
            if let Some((e, u)) = self.flopping(p, t) {
                let at = c.fs[k].p;
                let r = e.f(8);
                let locked = t > e.t + e.f(3) - 0.5 * beat;
                match v.u {
                    1 => {
                        // a target that hunts and then locks
                        floor::shade(ic, c, at[0], at[1], r * (0.5 + 0.45 * u), 0.55);
                        let col = if locked { [1.8, 0.5, 0.3] } else { gold };
                        let spin = if locked { 0.0 } else { t * 2.5 };
                        floor::ring(ic, c, at[0], at[1], r, if locked { 0.09 } else { 0.05 }, col, 1.0);
                        floor::ring(ic, c, at[0], at[1], r * 0.45, 0.04, col, 0.8);
                        for j in 0..4 {
                            let a = spin + dmath::TAU * f64::from(j) / 4.0;
                            let d = unit(a);
                            let from = [at[0] + d[0] * r * 0.6, at[1] + d[1] * r * 0.6];
                            let to = [at[0] + d[0] * r * 1.3, at[1] + d[1] * r * 1.3];
                            floor::lane(ic, c, from, to, 0.05, col, 1.0);
                        }
                    }
                    2 => {
                        // a spotlight follows the shadow
                        dim_but(ic, c, at, r * 1.15, 0.6 * (u * 6.0).min(1.0));
                        floor::disc(ic, c, at[0], at[1], r * 1.15, [1.3, 1.25, 1.0], 0.5);
                        floor::shade(ic, c, at[0], at[1], r * (0.45 + 0.4 * u), 0.55);
                        floor::ring(ic, c, at[0], at[1], r * 1.15, 0.05, HOT_L, 0.9);
                    }
                    _ => {
                        // the low note comes down ahead of it: rings close on the spot and the floor there sinks
                        floor::shade(ic, c, at[0], at[1], r, 0.35 + 0.4 * u);
                        for j in 0..4 {
                            let ph = (t * 2.2 + f64::from(j) / 4.0).rem_euclid(1.0);
                            floor::ring(
                                ic,
                                c,
                                at[0],
                                at[1],
                                r * (1.9 - 1.5 * ph),
                                0.06,
                                tint,
                                dmath::sin(dmath::PI * ph),
                            );
                        }
                        floor::band(ic, c, Family::Strings, at[0], at[1], r, 1.0, t, tint, 0.9);
                    }
                }
            }
            for (_, e) in recent(p, k, t, 4.5) {
                if e.kind != "flop" {
                    continue;
                }
                let at = [e.f(3), e.f(4)];
                let r = e.f(5);
                let age = t - e.t;
                let seed = (e.t * 977.0) as u64;
                match v.u {
                    1 => {
                        // a crater: burnt, cracked, the cracks glowing for a moment
                        let fade = (1.0 - age / 4.5).max(0.0);
                        floor::shade(ic, c, at[0], at[1], r * 0.95, 0.6 * fade);
                        cracks(ic, c, at, r * 1.9, 11, seed, fade, (1.0 - age / 0.9).max(0.0) * 1.8);
                        for (lag, kq) in [(0.0, 1.7), (0.2, 1.1)] {
                            let w = age / 0.5 - lag;
                            if (0.0..1.0).contains(&w) {
                                floor::band(
                                    ic,
                                    c,
                                    Family::Quake,
                                    at[0],
                                    at[1],
                                    r * 0.5 + 3.0 * bold::ease_out(w),
                                    1.0 - w,
                                    t,
                                    FIRE_L,
                                    kq,
                                );
                            }
                        }
                        if age < 0.12 {
                            floor::disc(ic, c, at[0], at[1], r * 1.4, HOT_L, 2.0 * (1.0 - age / 0.12));
                        }
                    }
                    2 => {
                        // the floor is a trampoline: ripples run out and settle
                        for j in 0..5 {
                            let w = age / 1.1 - 0.1 * f64::from(j);
                            if (0.0..1.0).contains(&w) {
                                let rr = r * 0.4 + 3.2 * w;
                                floor::band(
                                    ic,
                                    c,
                                    Family::Strings,
                                    at[0],
                                    at[1],
                                    rr,
                                    1.0 - w,
                                    t,
                                    [1.3, 1.25, 1.0],
                                    1.3 - 0.2 * f64::from(j),
                                );
                            }
                        }
                        if age < 0.5 {
                            floor::disc(ic, c, at[0], at[1], r * 1.15, [1.3, 1.25, 1.0], 0.6 * (1.0 - age / 0.5));
                        }
                    }
                    _ => {
                        // the whole floor shakes out in tiles, wave after wave
                        for (lag, kq) in [(0.0, 1.8), (0.14, 1.4), (0.28, 1.0), (0.42, 0.7)] {
                            let w = age / 1.0 - lag;
                            if (0.0..1.0).contains(&w) {
                                floor::band(
                                    ic,
                                    c,
                                    Family::Quake,
                                    at[0],
                                    at[1],
                                    r * 0.4 + 6.5 * w,
                                    1.0 - w * 0.8,
                                    t,
                                    tint,
                                    kq,
                                );
                            }
                        }
                        if age < 0.2 {
                            let w = 1.0 - age / 0.2;
                            for light in ic.iter_mut() {
                                for (ch, &tn) in light.iter_mut().zip(&tint) {
                                    *ch += 0.45 * w * tn;
                                }
                            }
                        }
                        floor::shade(ic, c, at[0], at[1], r, 0.5 * (1.0 - age / 2.0).max(0.0));
                    }
                }
            }
        }
    }

    /// The freight train's rails: two lines and their sleepers from `from` along `d` to the ropes.
    fn rails(&self, ic: &mut [V3], c: &CanvasCtx<'_>, from: [f64; 2], d: [f64; 2], k: f64, grow: f64) {
        let end = rope_point(from, dmath::atan2(d[1], d[0]));
        let len = dmath::hypot(end[0] - from[0], end[1] - from[1]) * grow.clamp(0.0, 1.0);
        if len < 0.1 || k <= 0.0 {
            return;
        }
        let k = k.min(1.0);
        let n = [-d[1], d[0]];
        let to = [from[0] + d[0] * len, from[1] + d[1] * len];
        // the sleepers, then the two rails
        let mut s = 0.18;
        while s < len {
            let m = [from[0] + d[0] * s, from[1] + d[1] * s];
            let a = [m[0] - n[0] * 0.44, m[1] - n[1] * 0.44];
            let b = [m[0] + n[0] * 0.44, m[1] + n[1] * 0.44];
            dark_lane(ic, c, a, b, 0.07, 0.6 * k);
            s += 0.4;
        }
        for side in [-0.3, 0.3] {
            let a = [from[0] + n[0] * side, from[1] + n[1] * side];
            let b = [to[0] + n[0] * side, to[1] + n[1] * side];
            dark_lane(ic, c, a, b, 0.075, 0.95 * k);
            floor::lane(ic, c, a, b, 0.025, [1.5, 1.5, 1.7], 1.2 * k);
        }
    }

    /// The camera's jolt for one of its events, in the treatments.
    pub(super) fn vis_shake(&self, e: &Event) -> Option<f64> {
        let v = self.vis;
        match (e.kind.as_str(), super::how(e)) {
            ("gust", _) if v.g != 0 => Some([0.0, 1.2, 0.9, 1.8][usize::from(v.g.min(3))]),
            ("hit", "ram") if v.o != 0 => Some([0.0, 1.8, 2.2, 2.0][usize::from(v.o.min(3))]),
            ("flop", _) if v.u != 0 => Some([0.0, 3.0, 1.8, 2.4][usize::from(v.u.min(3))]),
            ("fx_pen", _) if v.b == 1 => Some(0.6),
            ("hit", "cannon") if v.a != 0 => Some(2.6),
            ("hit", "shove") => Some(0.5),
            _ => None,
        }
    }

    /// More jolts: the portcullis landing, the boom's second wave.
    pub(super) fn vis_shake_more(&self, e: &Event) -> Vec<(f64, f64)> {
        match e.kind.as_str() {
            "fx_pen" if self.vis.b == 1 => vec![(e.t + 0.2, 1.6)],
            "flop" if self.vis.u == 3 => vec![(e.t + 0.14, 1.6), (e.t + 0.28, 1.0)],
            _ => Vec::new(),
        }
    }

    /// The ropes take the big moments too.
    pub(super) fn vis_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let k = self.k;
        let v = self.vis;
        let mut out = Vec::new();
        let lim = A - 0.05;
        let edge = |side: usize, at: [f64; 2]| -> (f64, f64) {
            match side {
                0 => (at[0], lim),
                1 => (lim, at[1]),
                2 => (at[0], -lim),
                _ => (-lim, at[1]),
            }
        };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k) && e.t < p.t_ko) {
            match e.kind.as_str() {
                "flop" if matches!(v.u, 1 | 3) => {
                    for side in 0..4 {
                        let (x, z) = edge(side, [e.f(3), e.f(4)]);
                        out.push(RopeEv {
                            t: e.t + 0.08,
                            side,
                            x,
                            z,
                            spd: if v.u == 1 { 4.5 } else { 3.0 },
                        });
                    }
                }
                "fx_arc" if v.g == 1 && e.i(10) == 0 => {
                    // the wind reaches the ropes it blows at
                    let at = [e.f(3), e.f(4)];
                    let end = rope_point(at, e.f(5));
                    let side = side_near(end);
                    let (x, z) = edge(side, end);
                    out.push(RopeEv {
                        t: e.t + 0.22,
                        side,
                        x,
                        z,
                        spd: 3.4,
                    });
                }
                "hit" if v.a != 0 && super::how(e) == "cannon" => {
                    let at = [e.f(5), e.f(6)];
                    let side = side_near(at);
                    let (x, z) = edge(side, at);
                    out.push(RopeEv {
                        t: e.t + 0.02,
                        side,
                        x,
                        z,
                        spd: 4.2,
                    });
                }
                _ => {}
            }
        }
        let _ = scene::A;
        out
    }
}
