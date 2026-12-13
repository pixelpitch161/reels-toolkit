//! SUB-CONTRABASS SAX's 13 METRES in liquid lacquer (ZM1, Aedan's pick of 2026-12-11), to match its standard
//! attack: black lacquer floods out from the calm circle to the ropes as it starts, a bright swell runs out through
//! it on every shake, an enemy out in it wades (a pale ring round its foot) and throws up black drops when a shake
//! hits it, and the calm circle stays dry, edged by a pale sheen line with a white glint on its far side.
//!
//! The floor comes from `Look::canvas_overlay` ([`SubContrabassSaxLook::flood_floor`], under the balls), the drops
//! from `Look::after_grade` ([`SubContrabassSaxLook::flood_air`]). Every arena: the lacquer covers the arena's floor
//! outside the calm circle and reads by its pale sheen, brighter where the floor is dark.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::attacks::{arc_pts, inside, runs};
use super::look::{LACQUER, SubContrabassSaxLook};
use super::shared::{BACK, recent};

/// The pale light a wet black surface catches, and its brighter rim on a dark floor.
const SHEEN: V3 = [200.0, 192.0, 230.0];
const BRIGHT: V3 = [226.0, 220.0, 248.0];
const WHITE: V3 = bold::WHITE;
/// The dark of a drop's edge.
const INK: V3 = [18.0, 15.0, 22.0];
/// The lacquer on a dark floor, where black cannot show: wet and lit, a glossy dark violet.
const LIT_LACQUER: V3 = [90.0, 82.0, 116.0];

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
    /// Every shake that hit the enemy: its age and where.
    hits: Vec<(f64, [f64; 2])>,
}

impl SubContrabassSaxLook {
    fn far_now(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<Far> {
        let k = self.k;
        let t = f.t.min(p.t_ko);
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
        Some(Far {
            age,
            r0,
            kin,
            on: age < secs,
            me: f.fs[k].p,
            foe: f.fs[1 - k].p,
            ticks,
            hits,
        })
    }

    /// 13 METRES on the floor, under the balls (from `Look::canvas_overlay`).
    pub(super) fn flood_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<f32>) {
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
        flood(img, cam, &mask, &s, dark);
    }

    /// 13 METRES over the picture (from `Look::after_grade`): drops thrown up off an enemy a shake hits.
    pub(super) fn flood_air(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>) {
        let Some(s) = self.far_now(p, f) else {
            return;
        };
        for &(age, q) in &s.hits {
            if age < 0.5 {
                drops(img, f.cam, q, age / 0.5, 7, (q[0] * 977.0 + q[1] * 131.0).abs() as u64);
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

/// The black lacquer laid outside the calm circle (out to `reach`), with two soft reflections of the lights; on a
/// dark floor it is lit and its reflections are brighter.
fn lacquer<S: Surface + ?Sized>(img: &mut S, cam: &Cam, m: &Mask, s: &Far, reach: f64, dark: bool) {
    let mut c = Clip { s: img, m };
    let body = if dark { LIT_LACQUER } else { LACQUER };
    px::poly(&mut c, &disc_pts(cam, s.me, reach, 0.01, 72), body, 0.93 * s.kin);
    let k = bold::px_per_unit(cam, 0.0, 0.0, 0.0);
    for (p0, p1) in [([-2.6, -2.2], [1.9, -2.8]), ([-2.8, 0.6], [0.3, -2.9])] {
        px::line(
            &mut c,
            bold::at(cam, p0[0], p0[1], 0.01),
            bold::at(cam, p1[0], p1[1], 0.01),
            0.5 * k,
            WHITE,
            if dark { 0.16 } else { 0.06 } * s.kin,
        );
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

/// The lacquer floods out from the calm circle to the ropes; a swell runs out through it on every shake and
/// the enemy wades in it.
fn flood(img: &mut Img<f32>, cam: &Cam, m: &Mask, s: &Far, dark: bool) {
    let reach = s.r0 + 7.0 * bold::ease_out(s.age / 0.35);
    lacquer(img, cam, m, s, reach, dark);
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
