//! Try-outs for 13 METRES (Aedan's picks of 2026-12-11 from the ZM sketches, not for merging as they are): ZM1
//! lacquer flood, ZM2 black mirror, ZM4 standing waves, ZM10 subwoofer cone and ZM24 low-poly heave, one at a time
//! behind `BF_SUBSAX_FAR` (unset: today's look in `specials.rs`). The floor parts come from `Look::canvas_overlay`
//! ([`SubContrabassSaxLook::far13_floor`], under the balls), the drops and puffs from `Look::after_grade`
//! ([`SubContrabassSaxLook::far13_air`]).
//!
//! Every arena: the lacquer and the cone cover the arena's floor outside the calm circle and read by their pale
//! sheen (brighter where the floor is dark); the heave only shades the arena's own floor.

use std::sync::OnceLock;

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R, ROPE_Y};

use super::attacks::{arc_pts, inside, runs};
use super::look::{KEYS, LACQUER, SubContrabassSaxLook};
use super::shared::{BACK, recent};

/// The pale light a wet black surface catches, and its brighter rim on a dark floor.
const SHEEN: V3 = [200.0, 192.0, 230.0];
const BRIGHT: V3 = [226.0, 220.0, 248.0];
const WHITE: V3 = bold::WHITE;
const BLACK: V3 = [0.0, 0.0, 0.0];
/// The dark of a drop's edge.
const INK: V3 = [18.0, 15.0, 22.0];

/// The five looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Zm {
    Flood,
    Mirror,
    Waves,
    Cone,
    Heave,
}

/// The look `BF_SUBSAX_FAR` asks for (ZM1, ZM2, ZM4, ZM10, ZM24), if any.
pub(super) fn style() -> Option<Zm> {
    static S: OnceLock<Option<Zm>> = OnceLock::new();
    *S.get_or_init(|| {
        match std::env::var("BF_SUBSAX_FAR")
            .unwrap_or_default()
            .to_uppercase()
            .as_str()
        {
            "ZM1" => Some(Zm::Flood),
            "ZM2" => Some(Zm::Mirror),
            "ZM4" => Some(Zm::Waves),
            "ZM10" => Some(Zm::Cone),
            "ZM24" => Some(Zm::Heave),
            _ => None,
        }
    })
}

/// 13 METRES at one moment.
struct Far {
    /// Seconds since it began, how long it lasts, the calm circle's radius.
    age: f64,
    r0: f64,
    /// Fading in and out (0 to 1), and whether the floor still shakes.
    kin: f64,
    on: bool,
    /// The sax (the calm circle's centre) and the enemy.
    me: [f64; 2],
    foe: [f64; 2],
    /// Every shake so far: its age.
    ticks: Vec<f64>,
    /// How many shakes so far, and 1 right on a shake falling to 0 a quarter beat later.
    n: usize,
    thump: f64,
    /// Every shake that hit the enemy: its age and where.
    hits: Vec<(f64, [f64; 2])>,
}

impl SubContrabassSaxLook {
    fn far_now(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<Far> {
        let k = self.k;
        let t = f.t.min(p.t_ko);
        let beat = p.show.grid.beat;
        let e: &Event = recent(p, k, t, BACK).filter(|e| e.kind == "far").last()?;
        let (age, secs, r0) = (t - e.t, e.f(3), e.f(4));
        if age >= secs + 1.0 {
            return None;
        }
        let kin = (age / 0.25).min(1.0) * ((secs + 0.35 - age) / 0.35).clamp(0.0, 1.0);
        let mut ticks = Vec::new();
        let mut hits = Vec::new();
        for ev in recent(p, k, t, age + 1e-6) {
            if ev.t + 1e-9 < e.t {
                continue;
            }
            if ev.kind == "fx_tick" {
                ticks.push(t - ev.t);
            } else if ev.kind == "hit" && bold::how(ev) == "rumble" {
                hits.push((t - ev.t, [ev.f(5), ev.f(6)]));
            }
        }
        let half = 0.25 * beat;
        let thump = ticks.last().map_or(0.0, |&a| (1.0 - a / half).max(0.0));
        Some(Far {
            age,
            r0,
            kin,
            on: age < secs,
            me: f.fs[k].p,
            foe: f.fs[1 - k].p,
            n: ticks.len(),
            ticks,
            thump,
            hits,
        })
    }

    /// 13 METRES on the floor, under the balls (from `Look::canvas_overlay`).
    pub(super) fn far13_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<f32>, zm: Zm) {
        let Some(s) = self.far_now(p, f) else {
            return;
        };
        if s.kin <= 0.0 {
            return;
        }
        let cam = f.cam;
        let t = f.t.min(p.t_ko);
        let dark = dark_floor(p, s.me, t) || dark_floor(p, [-s.me[0] * 0.3, -s.me[1] * 0.3], t);
        let (w, h) = img.size();
        let mask = Mask::outside(cam, w, h, s.me, s.r0);
        match zm {
            Zm::Flood => flood(img, cam, &mask, &s, dark),
            Zm::Mirror => mirror(img, cam, &mask, &s, p, self.k, t, dark),
            Zm::Waves => waves(img, cam, &mask, &s, dark),
            Zm::Cone => cone(img, cam, &mask, &s, dark),
            Zm::Heave => heave(img, cam, &s, dark),
        }
    }

    /// 13 METRES over the picture (from `Look::after_grade`): drops thrown up by the lacquer, the cone's puffs.
    pub(super) fn far13_air(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall], zm: Zm) {
        let Some(s) = self.far_now(p, f) else {
            return;
        };
        let cam = f.cam;
        for &(age, q) in &s.hits {
            match zm {
                Zm::Flood if age < 0.5 => drops(img, cam, q, age / 0.5, 7, (q[0] * 977.0 + q[1] * 131.0).abs() as u64),
                Zm::Cone if age < 0.4 => {
                    let v = age / 0.4;
                    for run in runs(
                        cam,
                        &arc_pts(q[0], q[1], 0.4 + 0.9 * v, 0.0, TAU, 40),
                        0.3 + 0.6 * v,
                        &[],
                    ) {
                        px::polyline(img, &run, 2.0, WHITE, 1.0 - v);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Whether the arena's floor round ring-frame `q` is dark. Never in the original arena.
fn dark_floor(p: &PictureCtx, q: [f64; 2], t: f64) -> bool {
    p.venue_floor(q[0], q[1], 0.6, t)
        .is_some_and(|c| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] < 70.0)
}

/// Which pixels are on the ring's floor outside the calm circle.
struct Mask {
    w: usize,
    h: usize,
    on: Vec<bool>,
}

impl Mask {
    fn outside(cam: &Cam, w: usize, h: usize, me: [f64; 2], r0: f64) -> Self {
        let mut m = Mask {
            w,
            h,
            on: vec![false; w * h],
        };
        let mut pts: Vec<(f64, f64)> = [(-A, -A), (A, -A), (A, A), (-A, A), (-A, -A)]
            .iter()
            .map(|&(x, z)| bold::at(cam, x, z, 0.0))
            .collect();
        for q in arc_pts(me[0], me[1], r0, 0.0, TAU, 72) {
            let q = hold(q);
            pts.push(bold::at(cam, q[0], q[1], 0.0));
        }
        px::poly(&mut m, &pts, WHITE, 1.0);
        m
    }
    fn at(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && self.on[y as usize * self.w + x as usize]
    }
}

impl Surface for Mask {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: i32, y: i32, _col: V3, _a: f64) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.on[y as usize * self.w + x as usize] = true;
        }
    }
    fn add(&mut self, _x: i32, _y: i32, _col: V3, _a: f64) {}
    fn dim(&mut self, _x: i32, _y: i32, _k: f64) {}
    fn grey(&mut self, _x: i32, _y: i32, _k: f64) {}
}

/// A picture cut to a mask: what is drawn through it lands only where the mask is on.
struct Clip<'a, S: Surface + ?Sized> {
    s: &'a mut S,
    m: &'a Mask,
}

impl<S: Surface + ?Sized> Surface for Clip<'_, S> {
    fn size(&self) -> (usize, usize) {
        self.s.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.m.at(x, y) {
            self.s.mix(x, y, col, a);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.m.at(x, y) {
            self.s.add(x, y, col, a);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if self.m.at(x, y) {
            self.s.dim(x, y, k);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if self.m.at(x, y) {
            self.s.grey(x, y, k);
        }
    }
}

fn hold(q: [f64; 2]) -> [f64; 2] {
    [q[0].clamp(-A, A), q[1].clamp(-A, A)]
}

/// The whole ring's floor on the screen.
fn floor_quad(cam: &Cam, y: f64) -> Vec<(f64, f64)> {
    [(-A, -A), (A, -A), (A, A), (-A, A)]
        .iter()
        .map(|&(x, z)| bold::at(cam, x, z, y))
        .collect()
}

/// A ring of radius `r` round `c` on the floor, held inside the ropes, on the screen.
fn disc_pts(cam: &Cam, c: [f64; 2], r: f64, y: f64, n: usize) -> Vec<(f64, f64)> {
    arc_pts(c[0], c[1], r, 0.0, TAU, n)
        .into_iter()
        .map(|q| {
            let q = hold(q);
            bold::at(cam, q[0], q[1], y)
        })
        .collect()
}

/// The ring-frame angle round `c` whose point on a circle sits highest on the screen (the far side).
fn far_side(cam: &Cam, c: [f64; 2], r: f64) -> f64 {
    (0..32)
        .map(|i| TAU * f64::from(i) / 32.0)
        .min_by(|&a, &b| {
            let ya = bold::at(cam, c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a), 0.0).1;
            let yb = bold::at(cam, c[0] + r * dmath::cos(b), c[1] + r * dmath::sin(b), 0.0).1;
            ya.total_cmp(&yb)
        })
        .unwrap_or(0.0)
}

/// The circle of radius `r` round `c` on the floor, cut at the ropes.
fn circle<S: Surface + ?Sized>(img: &mut S, cam: &Cam, c: [f64; 2], r: f64, w: f64, col: V3, a: f64) {
    for run in runs(cam, &arc_pts(c[0], c[1], r, 0.0, TAU, 96), 0.012, &[]) {
        px::polyline(img, &run, w, col, a);
    }
}

/// The black lacquer laid outside the calm circle (out to `reach`), with two soft reflections of the lights.
fn lacquer<S: Surface + ?Sized>(img: &mut S, cam: &Cam, m: &Mask, s: &Far, reach: f64, gloss: bool) {
    let mut c = Clip { s: img, m };
    if reach >= 4.0 * A {
        px::poly(&mut c, &floor_quad(cam, 0.01), LACQUER, 0.93 * s.kin);
    } else {
        px::poly(&mut c, &disc_pts(cam, s.me, reach, 0.01, 72), LACQUER, 0.93 * s.kin);
    }
    if gloss {
        let k = bold::px_per_unit(cam, 0.0, 0.0, 0.0);
        for (p0, p1) in [([-2.6, -2.2], [1.9, -2.8]), ([-2.8, 0.6], [0.3, -2.9])] {
            px::line(
                &mut c,
                bold::at(cam, p0[0], p0[1], 0.01),
                bold::at(cam, p1[0], p1[1], 0.01),
                0.5 * k,
                WHITE,
                0.06 * s.kin,
            );
        }
    }
}

/// The calm circle's edge in lacquer: a pale sheen line on a dark ink line, with a white glint on its far side.
fn lac_edge<S: Surface + ?Sized>(img: &mut S, cam: &Cam, s: &Far, dark: bool) {
    circle(img, cam, s.me, s.r0, 4.0, INK, 0.5 * s.kin);
    circle(img, cam, s.me, s.r0, 2.0, if dark { BRIGHT } else { SHEEN }, s.kin);
    let a = far_side(cam, s.me, s.r0) - 0.5;
    for run in runs(
        cam,
        &arc_pts(s.me[0], s.me[1], s.r0, a - 0.45, a + 0.45, 12),
        0.012,
        &[],
    ) {
        px::polyline(img, &run, 2.0, WHITE, 0.9 * s.kin);
    }
}

/// ZM1: the lacquer floods out from the calm circle to the ropes; a swell runs out through it on every shake and
/// the enemy wades in it.
fn flood(img: &mut Img<f32>, cam: &Cam, m: &Mask, s: &Far, dark: bool) {
    let reach = s.r0 + 7.0 * bold::ease_out(s.age / 0.35);
    lacquer(img, cam, m, s, reach, true);
    {
        let mut c = Clip { s: &mut *img, m };
        for &age in &s.ticks {
            if age > 0.95 {
                continue;
            }
            let r = s.r0 + 0.1 + age * 3.6;
            if r > reach {
                continue;
            }
            let al = (1.0 - age / 0.95) * s.kin;
            circle(&mut c, cam, s.me, r, 6.0, SHEEN, 0.25 * al);
            circle(&mut c, cam, s.me, r, 1.8, WHITE, 0.9 * al);
        }
    }
    lac_edge(img, cam, s, dark);
    if s.on && dmath::hypot(s.foe[0] - s.me[0], s.foe[1] - s.me[1]) > s.r0 {
        circle(img, cam, s.foe, R * 1.25, 2.0, SHEEN, 0.85 * s.kin);
    }
}

/// ZM2: a black mirror; the enemy and the ropes are reflected in it and wobble on every shake, a light sweeps across
/// it and ripples run out from the enemy when it is hit.
#[allow(clippy::too_many_arguments)]
fn mirror(img: &mut Img<f32>, cam: &Cam, m: &Mask, s: &Far, p: &PictureCtx, k: usize, t: f64, dark: bool) {
    lacquer(img, cam, m, s, 9.0 * A, false);
    {
        let mut c = Clip { s: &mut *img, m };
        let wob = s.thump * 6.0;
        // the ropes, upside down in the lacquer
        for &ry in &ROPE_Y {
            let side = [(-A, -A), (A, -A), (A, A), (-A, A), (-A, -A)];
            let pts: Vec<(f64, f64)> = side
                .windows(2)
                .flat_map(|w| {
                    (0..=12).map(move |i| {
                        let u = f64::from(i) / 12.0;
                        (w[0].0 + (w[1].0 - w[0].0) * u, w[0].1 + (w[1].1 - w[0].1) * u)
                    })
                })
                .map(|(x, z)| {
                    let q = bold::at(cam, x, z, -ry);
                    (q.0 + wob * dmath::sin(t * 60.0 + q.1 * 0.2), q.1)
                })
                .collect();
            px::polyline(&mut c, &pts, 1.4, [217.0, 212.0, 232.0], 0.45 * s.kin);
        }
        // the enemy, upside down, its rows pushed side to side on a shake
        let col = p.cfg[1 - k].color.map(f64::from);
        let lit = col.map(|v| v + (255.0 - v) * 0.35);
        let ctr = bold::at(cam, s.foe[0], s.foe[1], -R);
        let rp = R * bold::px_per_unit(cam, s.foe[0], s.foe[1], -R);
        let (w, h) = c.size();
        let (y0, y1) = ((ctr.1 - rp).floor() as i32, (ctr.1 + rp).ceil() as i32);
        for y in y0.max(0)..=y1.min(h as i32 - 1) {
            let dy = f64::from(y) + 0.5 - ctr.1;
            let half = (rp * rp - dy * dy).max(0.0).sqrt();
            if half <= 0.0 {
                continue;
            }
            let off = wob * dmath::sin(t * 60.0 + f64::from(y) * 0.35);
            let (xa, xb) = ((ctr.0 - half + off).floor() as i32, (ctr.0 + half + off).ceil() as i32);
            for x in xa.max(0)..=xb.min(w as i32 - 1) {
                let dx = f64::from(x) + 0.5 - ctr.0 - off;
                let edge = (dx * dx + dy * dy).sqrt() > rp - 2.5;
                c.mix(
                    x,
                    y,
                    if edge { col } else { lit },
                    (if edge { 0.8 } else { 0.6 }) * s.kin * (1.0 - 0.5 * (dy / rp).max(0.0)),
                );
            }
        }
        // a light sweeping across the mirror
        let sw = ((t * 0.7) % 1.6) * 8.0 - 5.0;
        let kk = bold::px_per_unit(cam, 0.0, 0.0, 0.0);
        px::line(
            &mut c,
            bold::at(cam, sw - 2.0, -3.2, 0.01),
            bold::at(cam, sw + 1.5, 3.2, 0.01),
            0.35 * kk,
            WHITE,
            0.09 * s.kin,
        );
        // ripples from the enemy on each hit
        for &(age, q) in &s.hits {
            if age >= 0.6 {
                continue;
            }
            let al = (1.0 - age / 0.6) * s.kin;
            for j in 0..3 {
                let r = 0.25 + age * 2.2 + f64::from(j) * 0.28;
                circle(&mut c, cam, q, r, 1.5, WHITE, al * (0.9 - 0.25 * f64::from(j)));
            }
        }
    }
    lac_edge(img, cam, s, dark);
}

/// ZM4: glossy crests stand still on the lacquer; every other one lights on a shake, then the others.
fn waves(img: &mut Img<f32>, cam: &Cam, m: &Mask, s: &Far, dark: bool) {
    lacquer(img, cam, m, s, 9.0 * A, false);
    {
        let mut c = Clip { s: &mut *img, m };
        let par = s.n % 2;
        for j in 0..12usize {
            let r = s.r0 + 0.25 + j as f64 * 0.42;
            let lit = j % 2 == par;
            let w = if lit { 2.0 + 2.5 * s.thump } else { 1.0 };
            circle(
                &mut c,
                cam,
                s.me,
                r,
                if lit { 7.0 } else { 3.0 },
                SHEEN,
                if lit { 0.3 } else { 0.12 } * s.kin,
            );
            circle(&mut c, cam, s.me, r, w, WHITE, if lit { 0.95 } else { 0.25 } * s.kin);
        }
    }
    lac_edge(img, cam, s, dark);
}

/// ZM10: the ring is a speaker cone; its rings pump in on every shake, a rubber surround runs along the ropes, and
/// the calm circle is the glossy black dust cap with a gold rim. On a dark floor its ring edges catch more light.
fn cone(img: &mut Img<f32>, cam: &Cam, m: &Mask, s: &Far, dark: bool) {
    let pump = if s.on { 1.0 - 0.12 * s.thump } else { 1.0 };
    let kk = bold::px_per_unit(cam, 0.0, 0.0, 0.0);
    {
        let mut c = Clip { s: &mut *img, m };
        px::poly(&mut c, &floor_quad(cam, 0.01), [28.0, 25.0, 34.0], 0.8 * s.kin);
        for j in 0..12 {
            let r = s.r0 + (0.25 + f64::from(j) * 0.42) * pump;
            for run in runs(cam, &arc_pts(s.me[0], s.me[1], r, 0.0, TAU, 96), 0.012, &[]) {
                px::polyline(&mut c, &run, 3.0, BLACK, 0.45 * s.kin);
                let up: Vec<(f64, f64)> = run.iter().map(|q| (q.0, q.1 - 1.5)).collect();
                let (lc, la) = if dark {
                    (BRIGHT, 0.75)
                } else {
                    ([143.0, 135.0, 168.0], 0.5)
                };
                px::polyline(&mut c, &up, if dark { 1.5 } else { 1.2 }, lc, la * s.kin);
            }
        }
        // the rubber surround along the ropes
        let inset = 0.22 * pump + 0.05;
        let sur: Vec<(f64, f64)> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .iter()
            .map(|&(x, z)| bold::at(cam, x * (A - inset), z * (A - inset), 0.02))
            .collect();
        px::polyline(&mut c, &sur, 0.32 * kk, [62.0, 56.0, 74.0], s.kin);
        let top: Vec<(f64, f64)> = sur.iter().map(|q| (q.0, q.1 - 0.08 * kk)).collect();
        px::polyline(
            &mut c,
            &top,
            if dark { 2.0 } else { 1.5 },
            if dark { BRIGHT } else { [170.0, 162.0, 196.0] },
            0.85 * s.kin,
        );
    }
    // the dust cap
    px::poly(img, &disc_pts(cam, s.me, s.r0, 0.012, 72), LACQUER, 0.85 * s.kin);
    circle(img, cam, s.me, s.r0, 2.5, KEYS, s.kin);
    let a = far_side(cam, s.me, s.r0) - 0.5;
    for run in runs(
        cam,
        &arc_pts(s.me[0], s.me[1], s.r0 * 0.8, a - 0.55, a + 0.55, 16),
        0.012,
        &[],
    ) {
        px::polyline(img, &run, 3.0, WHITE, 0.75 * s.kin);
    }
}

/// ZM24: the floor outside the calm circle is cut into triangles that heave on every shake, highest near the
/// enemy; only the arena's own floor is shaded (light and dark facets, thin edges).
fn heave(img: &mut Img<f32>, cam: &Cam, s: &Far, dark: bool) {
    const ST: f64 = 0.6;
    const N: i32 = 10;
    let jolt = s.ticks.last().map_or(0.0, |&a| dmath::exp(-a * 6.0)) * if s.on { 1.0 } else { 0.0 };
    let n = s.n as u64;
    let hgt = |i: i32, j: i32| -> f64 {
        let q = [-A + f64::from(i) * ST, -A + f64::from(j) * ST];
        let d = dmath::hypot(q[0] - s.me[0], q[1] - s.me[1]);
        if d < s.r0 {
            return 0.0;
        }
        let near = (1.0 - dmath::hypot(q[0] - s.foe[0], q[1] - s.foe[1]) / 2.4).max(0.0);
        let seed = (i * 31 + j * 17) as u64 + n * 7;
        (0.08 + jolt * (0.35 + 1.1 * near)) * px::rnd(seed, 3) * ((d - s.r0) / 0.6).min(1.0)
    };
    // the light falls from the far side of the ring
    let fa = far_side(cam, [0.0, 0.0], 2.0);
    let lx = [dmath::cos(fa), dmath::sin(fa)];
    let mut tris: Vec<(f64, [[f64; 3]; 3])> = Vec::new();
    for i in 0..N {
        for j in 0..N {
            let v = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                .map(|(x, z)| [-A + f64::from(x) * ST, -A + f64::from(z) * ST, hgt(x, z)]);
            for tri in [[v[0], v[1], v[2]], [v[0], v[2], v[3]]] {
                let c = [
                    (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0,
                    (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0,
                ];
                if dmath::hypot(c[0] - s.me[0], c[1] - s.me[1]) < s.r0 + 0.15 {
                    continue;
                }
                tris.push((bold::at(cam, c[0], c[1], 0.0).1, tri));
            }
        }
    }
    tris.sort_by(|a, b| a.0.total_cmp(&b.0));
    let base = if dark { 0.12 } else { -0.08 };
    for (_, tri) in &tris {
        let u = [tri[1][0] - tri[0][0], tri[1][1] - tri[0][1], tri[1][2] - tri[0][2]];
        let v = [tri[2][0] - tri[0][0], tri[2][1] - tri[0][1], tri[2][2] - tri[0][2]];
        let nv = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let l = dmath::hypot(dmath::hypot(nv[0], nv[1]), nv[2]).max(1e-9);
        let up = if nv[2] < 0.0 { -1.0 } else { 1.0 };
        let lit = (0.5 + 2.2 * up * (nv[0] * lx[0] + nv[1] * lx[1]) / l).clamp(0.0, 1.0);
        let sh = base + 0.8 * (lit - 0.5);
        let pts: Vec<(f64, f64)> = tri.iter().map(|q| bold::at(cam, q[0], q[1], q[2])).collect();
        px::poly(img, &pts, if sh > 0.0 { WHITE } else { BLACK }, sh.abs() * s.kin);
        let mut ring = pts.clone();
        ring.push(pts[0]);
        px::polyline(
            img,
            &ring,
            0.8,
            if dark { SHEEN } else { BLACK },
            if dark { 0.18 } else { 0.25 } * s.kin,
        );
    }
    circle(img, cam, s.me, s.r0, 2.5, if dark { BRIGHT } else { INK }, 0.6 * s.kin);
}

/// A few drops of lacquer thrown up from ring-frame `q`, `v` 0 to 1 through the throw.
fn drops(img: &mut Pic, cam: &Cam, q: [f64; 2], v: f64, n: u64, seed: u64) {
    if v <= 0.0 || v >= 1.0 {
        return;
    }
    for i in 0..n {
        let a = px::rnd(seed, i) * TAU;
        let sp = 0.6 * (0.5 + 0.7 * px::rnd(seed, i + 20));
        let up = 0.7 + 0.8 * px::rnd(seed, i + 40);
        let (x, z) = (q[0] + dmath::cos(a) * sp * v, q[1] + dmath::sin(a) * sp * v);
        if !inside(x, z) {
            continue;
        }
        let hh = (up * v * 2.2 - 2.6 * v * v).max(0.0);
        let c = bold::at(cam, x, z, hh);
        let r = (2.2 * (1.0 - 0.4 * v)).max(1.5);
        px::disc(img, c, r + 1.0, INK, 1.0);
        px::disc(img, c, r, LACQUER, 1.0);
        px::disc(img, (c.0 - r * 0.35, c.1 - r * 0.35), r * 0.4, WHITE, 0.9);
    }
}
