//! TRY-OUTS (never merged as they are): the two looks Aedan picked from the round 1 sketches for SUB-CONTRABASS
//! SAX's standard attack, switched with the environment variable `BF_SUBSAX_LK=ZR4` or `BF_SUBSAX_LK=ZR21` when a
//! fight is drawn. Unset, it looks as merged. Picture only: the fight, its events and its sound do not change.
//!
//! - ZR4 Liquid lacquer: its black lacquer as a glossy liquid. The fronts are black waves with a pale sheen rim
//!   and a white highlight, leaving a wet trail; they splash round the enemy; TIMBER is a glossy horn that drips,
//!   its lane a puddle that gathers, and it lands in a pool with sheets and drops of lacquer.
//! - ZR21 Patent drawing: the 1846 patent drawing come to life, white lines on blueprint blue. The volley draws a
//!   blueprint panel on the floor (grid, dashed edges, the 76 degree spread, a lambda dimension), TIMBER is a
//!   hatched blue horn with a part number, a dashed lane that goes solid when it locks and a dashed swing arc, and
//!   it lands with its plan and a length dimension.
//!
//! Both draw the fronts on the floor under the balls (they wash under the enemy, not pile on it), keep one mark
//! for TIMBER's lane, drop the falling ghosts and the dust, and mark a footfall without a ring round its own
//! ball. The ropes and the specials are left as they are.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::attacks::{arc_pts, inside, runs};
use super::look::{KEYS, LACQUER, SubContrabassSaxLook};
use super::shared::{BACK, BLUE, CHALK, Fall, dir, recent};

/// The look picked with `BF_SUBSAX_LK` (4 or 21), or 0 for the merged look.
pub(super) fn style() -> u8 {
    static S: OnceLock<u8> = OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("BF_SUBSAX_LK")
            .ok()
            .and_then(|v| v.trim().trim_start_matches("ZR").parse::<u8>().ok())
            .filter(|n| *n == ZR4 || *n == ZR21)
            .unwrap_or(0)
    })
}

/// Whether a try-out look is on.
pub(super) fn on() -> bool {
    style() != 0
}

const ZR4: u8 = 4;
const ZR21: u8 = 21;

/// The pale light a wet black surface catches (it keeps the lacquer's shape on a dark floor).
const SHEEN: V3 = [200.0, 192.0, 230.0];
const WHITE: V3 = bold::WHITE;
/// The bright rim of a wave's crest.
const BRIGHT: V3 = [226.0, 220.0, 248.0];
/// The 26 HERTZ fronts' reach when no front is out yet.
const REACH: f64 = 5.4;

fn hold(q: [f64; 2]) -> [f64; 2] {
    [q[0].clamp(-A, A), q[1].clamp(-A, A)]
}

/// A band on the floor between radii `r0` and `r1` of the sector round `(x, z)` (aim `ang`, half-width `half`),
/// on the screen; every point held inside the ropes, so the band thins to nothing past them.
#[allow(clippy::too_many_arguments)]
fn band(cam: &Cam, x: f64, z: f64, ang: f64, half: f64, r0: f64, r1: f64, y: f64, n: usize) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(2 * n + 2);
    for i in 0..=n {
        let a = ang - half + 2.0 * half * i as f64 / n as f64;
        let q = hold([x + r1 * dmath::cos(a), z + r1 * dmath::sin(a)]);
        out.push(bold::at(cam, q[0], q[1], y));
    }
    for i in (0..=n).rev() {
        let a = ang - half + 2.0 * half * i as f64 / n as f64;
        let q = hold([x + r0 * dmath::cos(a), z + r0 * dmath::sin(a)]);
        out.push(bold::at(cam, q[0], q[1], y));
    }
    out
}

/// A quad on the floor along `u` from `a`, `len` long and `half` to either side, held inside the ropes.
fn lane_quad(cam: &Cam, a: [f64; 2], u: [f64; 2], len: f64, half: f64, y: f64) -> Vec<(f64, f64)> {
    let n = [-u[1], u[0]];
    [(0.0, -1.0), (len, -1.0), (len, 1.0), (0.0, 1.0)]
        .iter()
        .map(|&(s, w)| {
            let q = hold([a[0] + u[0] * s + n[0] * w * half, a[1] + u[1] * s + n[1] * w * half]);
            bold::at(cam, q[0], q[1], y)
        })
        .collect()
}

/// A closed outline of screen points.
fn outline<S: Surface + ?Sized>(img: &mut S, pts: &[(f64, f64)], w: f64, col: V3, a: f64) {
    if pts.len() < 2 {
        return;
    }
    let mut c = pts.to_vec();
    c.push(pts[0]);
    px::polyline(img, &c, w, col, a);
}

/// A dashed line on the floor from `p` to `q` (ring frame): dashes `on` long with gaps `off`, run along by `phase`
/// (in dashes), only inside the ropes.
#[allow(clippy::too_many_arguments)]
fn dashed<S: Surface + ?Sized>(
    img: &mut S,
    cam: &Cam,
    p: [f64; 2],
    q: [f64; 2],
    y: f64,
    on: f64,
    off: f64,
    phase: f64,
    w: f64,
    col: V3,
    a: f64,
) {
    let len = dmath::hypot(q[0] - p[0], q[1] - p[1]);
    if len < 1e-6 {
        return;
    }
    let u = [(q[0] - p[0]) / len, (q[1] - p[1]) / len];
    let per = on + off;
    let mut s = -(phase.fract()) * per;
    while s < len {
        let (s0, s1) = (s.max(0.0), (s + on).min(len));
        if s1 > s0 {
            let (a0, a1) = (
                [p[0] + u[0] * s0, p[1] + u[1] * s0],
                [p[0] + u[0] * s1, p[1] + u[1] * s1],
            );
            if inside(a0[0], a0[1]) && inside(a1[0], a1[1]) {
                px::line(
                    img,
                    bold::at(cam, a0[0], a0[1], y),
                    bold::at(cam, a1[0], a1[1], y),
                    w,
                    col,
                    a,
                );
            }
        }
        s += per;
    }
}

/// `s` written centred on `c`, `scale` pixels a font pixel, in `col` inside a dark outline.
fn words<S: Surface + ?Sized>(img: &mut S, s: &str, scale: u32, c: (f64, f64), col: V3, a: f64) {
    if a <= 0.0 {
        return;
    }
    let m = font::text_mask(s, scale.max(1));
    let rm = font::dilate(&m, 1);
    let (x0, y0) = (c.0 - m.w as f64 / 2.0, c.1 - m.h as f64 / 2.0);
    for (mask, off, col) in [(&rm, 1.0, bold::INK), (&m, 0.0, col)] {
        for y in 0..mask.h {
            for x in 0..mask.w {
                if mask.px(x, y)[0] != 0 {
                    img.mix(
                        (x0 + x as f64 - off).round() as i32,
                        (y0 + y as f64 - off).round() as i32,
                        col,
                        a,
                    );
                }
            }
        }
    }
}

/// The Greek lambda, `h` pixels high, centred on `c`.
fn lambda<S: Surface + ?Sized>(img: &mut S, c: (f64, f64), h: f64, col: V3, a: f64) {
    let (x, y) = c;
    for (w, cc) in [(2.6, bold::INK), (1.0, col)] {
        px::line(img, (x - h * 0.25, y - h * 0.5), (x + h * 0.32, y + h * 0.5), w, cc, a);
        px::line(img, (x + h * 0.02, y - h * 0.02), (x - h * 0.32, y + h * 0.5), w, cc, a);
    }
}

/// An arrowhead at `p` pointing away from `from`.
fn head<S: Surface + ?Sized>(img: &mut S, p: (f64, f64), from: (f64, f64), size: f64, col: V3, a: f64) {
    let d = dmath::atan2(p.1 - from.1, p.0 - from.0);
    for s in [-0.5, 0.5] {
        let b = (p.0 - size * dmath::cos(d + s), p.1 - size * dmath::sin(d + s));
        px::line(img, p, b, 1.0, col, a);
    }
}

/// How the whole horn is drawn.
#[derive(Clone, Copy, PartialEq)]
enum Skin {
    Gloss,
    Plan,
}

/// The whole horn standing on `base`, `len` long, tipped `tilt` from upright toward `u` (the geometry of
/// `shared::tower`), as a horn with a flared bell at its top and keys down its body, in a skin: glossy black
/// lacquer or a blueprint drawing.
#[allow(clippy::too_many_arguments)]
fn horn<S: Surface + ?Sized>(
    img: &mut S,
    cam: &Cam,
    base: [f64; 2],
    u: [f64; 2],
    tilt: f64,
    len: f64,
    t: f64,
    skin: Skin,
) {
    if len < 0.08 {
        return;
    }
    let (wide, y0) = (0.42, R * 0.9);
    let at = horn_at(cam, base, u, tilt, y0);
    // its half-width a way `s` along it: a tube that flares into the bell over its last third
    let full = 2.9_f64.max(len);
    let wf = |s: f64| {
        let v = (s - (full - 1.1)) / 1.1;
        wide * (0.42 + if v > 0.0 { 0.85 * v * v } else { 0.0 })
    };
    let n = 14;
    let ss: Vec<f64> = (0..=n).map(|i| len * f64::from(i) / f64::from(n)).collect();
    let mut body: Vec<(f64, f64)> = ss.iter().map(|&s| at(s, -wf(s), 0.0)).collect();
    body.extend(ss.iter().rev().map(|&s| at(s, wf(s), 0.0)));
    match skin {
        Skin::Gloss => {
            px::ink_poly(img, &body, LACQUER, 1.0);
            outline(img, &body, 1.0, SHEEN, 0.6);
            let hl: Vec<(f64, f64)> = ss
                .iter()
                .filter(|&&s| s > len * 0.05 && s < len * 0.6)
                .map(|&s| at(s, -wf(s) * 0.45, 0.0))
                .collect();
            px::polyline(img, &hl, 1.6, WHITE, 0.9);
            let hl2: Vec<(f64, f64)> = ss
                .iter()
                .filter(|&&s| s > len * 0.7)
                .map(|&s| at(s, -wf(s) * 0.55, 0.0))
                .collect();
            px::polyline(img, &hl2, 1.4, WHITE, 0.6);
        }
        Skin::Plan => {
            px::ink_poly(img, &body, BLUE, 1.0);
            outline(img, &body, 1.0, CHALK, 1.0);
            let m = ((len / 0.12) as usize).max(2);
            for i in 0..m {
                let s = len * (0.03 + 0.94 * i as f64 / m as f64);
                let s2 = (s + 0.09).min(len);
                px::line(
                    img,
                    at(s, -wf(s) * 0.85, 0.0),
                    at(s2, wf(s2) * 0.85, 0.0),
                    0.8,
                    CHALK,
                    0.5,
                );
            }
            px::line(img, at(0.0, 0.0, 0.0), at(len, 0.0, 0.0), 0.8, CHALK, 0.35);
        }
    }
    // the keys: short rods across the body with a cup at their end
    for i in 0..5 {
        let s = len * (0.14 + 0.1 * f64::from(i));
        if s > len - 0.05 {
            continue;
        }
        let w = wf(s);
        let (a0, a1) = (at(s, -w * 0.15, 0.0), at(s, w * 0.95, 0.0));
        match skin {
            Skin::Gloss => {
                px::line(img, a0, a1, 2.0, KEYS, 1.0);
                px::ink_disc(img, a1, 2.2, KEYS, 1.0);
                px::disc(img, (a1.0 - 0.7, a1.1 - 0.7), 0.7, WHITE, 0.9);
            }
            Skin::Plan => {
                px::line(img, a0, a1, 1.0, CHALK, 1.0);
                px::disc(img, a1, 2.2, BLUE, 1.0);
                px::ring(img, a1, 2.2, 1.0, CHALK, 1.0);
            }
        }
    }
    // the bell's mouth at the top, open toward its back (seen from above while it stands)
    let w = wf(len);
    let mouth: Vec<(f64, f64)> = (0..24)
        .map(|i| {
            let a = TAU * f64::from(i) / 24.0;
            at(len, w * dmath::cos(a), w * 0.75 * dmath::sin(a))
        })
        .collect();
    let inner: Vec<(f64, f64)> = (0..24)
        .map(|i| {
            let a = TAU * f64::from(i) / 24.0;
            at(len, w * 0.7 * dmath::cos(a), w * 0.5 * dmath::sin(a))
        })
        .collect();
    match skin {
        Skin::Gloss => {
            px::ink_poly(img, &mouth, KEYS, 1.0);
            px::poly(img, &inner, [96.0, 64.0, 24.0], 1.0);
            let glint: Vec<(f64, f64)> = mouth[13..18].to_vec();
            px::polyline(img, &glint, 1.5, WHITE, 0.9);
            // it drips while it stands and falls
            if tilt < PI / 2.0 - 0.05 {
                let lip = at(len * 0.97, 0.0, 0.0);
                for j in 0..3 {
                    let ph = (t * 1.3 + f64::from(j) / 3.0).fract();
                    let x = lip.0 + w * 20.0 * (f64::from(j) - 1.0) * 0.5;
                    let y = lip.1 + 3.0;
                    let l = 2.0 + 9.0 * ph;
                    px::line(img, (x, y), (x, y + l), 1.4, LACQUER, 1.0 - ph * 0.5);
                    px::disc(img, (x, y + l), 1.6, LACQUER, 1.0 - ph * 0.5);
                    px::disc(img, (x - 0.5, y + l - 0.6), 0.6, SHEEN, 0.8 * (1.0 - ph));
                }
            }
        }
        Skin::Plan => {
            px::ink_poly(img, &mouth, BLUE, 1.0);
            outline(img, &mouth, 1.2, CHALK, 1.0);
            outline(img, &inner, 0.8, CHALK, 0.8);
            // its part number
            if len > 0.6 {
                let p0 = at(len * 0.4, wf(len * 0.4) * 0.6, 0.0);
                let p1 = (p0.0 + 16.0, p0.1 - 13.0);
                px::line(img, p0, p1, 1.0, CHALK, 1.0);
                px::line(img, p1, (p1.0 + 5.0, p1.1), 1.0, CHALK, 1.0);
                px::disc(img, p0, 1.3, CHALK, 1.0);
                words(img, "12", 1, (p1.0 + 12.0, p1.1), CHALK, 1.0);
            }
        }
    }
}

/// The screen point `s` along the horn, `side` across it and `up` off its back (as in `shared::tower`).
fn horn_at(cam: &Cam, base: [f64; 2], u: [f64; 2], tilt: f64, y0: f64) -> impl Fn(f64, f64, f64) -> (f64, f64) + '_ {
    let (sn, cs) = (dmath::sin(tilt), dmath::cos(tilt));
    let o = bold::at(cam, base[0], base[1], 0.0);
    let ex = bold::at(cam, base[0] + 1.0, base[1], 0.0);
    let ez = bold::at(cam, base[0], base[1] + 1.0, 0.0);
    let (ay, by) = (ex.1 - o.1, ez.1 - o.1);
    let flat = dmath::hypot(ay, by).max(1e-9);
    let mut right = [by / flat, -ay / flat];
    let across = [-u[1], u[0]];
    if right[0] * across[0] + right[1] * across[1] < 0.0 {
        right = [-right[0], -right[1]];
    }
    let mix = [across[0] * sn + right[0] * cs, across[1] * sn + right[1] * cs];
    let len_n = dmath::hypot(mix[0], mix[1]).max(1e-9);
    let n = [mix[0] / len_n, mix[1] / len_n];
    let y0 = y0 * cs + 0.2 * sn;
    let tall = 1.0 + 0.5 * cs;
    move |s: f64, side: f64, up: f64| {
        bold::at(
            cam,
            base[0] + u[0] * (sn * s - cs * up) + n[0] * side,
            base[1] + u[1] * (sn * s - cs * up) + n[1] * side,
            y0 + cs * s * tall + sn * up,
        )
    }
}

/// The latest hit of `how` by fighter `k` at `t`, and its age.
fn last_hit<'a>(p: &'a PictureCtx, k: usize, t: f64, how: &str, within: f64) -> Option<(f64, &'a Event)> {
    recent(p, k, t, within)
        .filter(|e| e.kind == "hit" && bold::how(e) == how)
        .last()
        .map(|e| (t - e.t, e))
}

/// One 26 HERTZ front at `age`: its centre, aim, half-width, radius, reach and strength (fading as it goes).
struct Front {
    x: f64,
    z: f64,
    ang: f64,
    half: f64,
    r: f64,
    reach: f64,
    al: f64,
    seed: u64,
}

fn front(e: &Event, age: f64) -> Option<Front> {
    let (x, z, ang, half, speed, reach) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
    let r = 0.15 + speed * age;
    if r >= reach || age < 0.0 {
        return None;
    }
    let u = r / reach;
    Some(Front {
        x,
        z,
        ang,
        half,
        r,
        reach,
        al: 1.0 - u * u * u,
        seed: (e.t * 1000.0) as u64,
    })
}

impl SubContrabassSaxLook {
    /// The try-out's marks on the floor, under the balls (from `Look::canvas_overlay`).
    pub(super) fn restyle_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<f32>) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let (me, th) = (f.fs[k].p, f.fs[k].th);
        let st = style();
        if st == ZR21 {
            self.plan_panel(p, img, cam, t);
        }
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_aim" if st == ZR4 => lacquer_aim(img, cam, e, age, p.show.grid.beat),
                "fx_front" => {
                    if let Some(fr) = front(e, age) {
                        if st == ZR4 {
                            lacquer_front(img, cam, &fr);
                        } else {
                            plan_front(img, cam, &fr);
                        }
                    }
                }
                "timber" if st == ZR4 => lacquer_pool(img, cam, e, age),
                "timber" => plan_footprint(img, cam, e, age),
                "fx_step" if e.f(6) <= 1.4 && st == ZR4 => lacquer_step(img, cam, e, age),
                "fx_step" if e.f(6) <= 1.4 => plan_step(img, cam, e, age),
                _ => {}
            }
        }
        if st == ZR21 {
            self.plan_lambda(p, img, cam, t);
        }
        if let Some(fl) = self.fall(p, t, me, th)
            && fl.landed.is_none()
        {
            if st == ZR4 {
                lacquer_lane(img, cam, &fl, t);
            } else {
                plan_lane(img, cam, &fl, t);
            }
        }
    }

    /// The try-out's marks over the picture (from `Look::after_grade`).
    pub(super) fn restyle_air(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let (me, th) = (f.fs[k].p, f.fs[k].th);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let st = style();
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" if st == ZR4 => {
                    if let Some(fr) = front(e, age) {
                        lacquer_spray(img, cam, &fr, age, drawn);
                    }
                }
                "timber" if st == ZR4 => lacquer_splash(img, cam, e, age),
                "timber" => plan_debris(img, cam, e, age),
                "fx_step" if e.f(6) <= 1.4 && st == ZR4 => lacquer_hop(img, cam, e, age),
                _ => {}
            }
        }
        if let Some(fl) = self.fall(p, t, me, th) {
            if st == ZR21 && fl.landed.is_none() {
                plan_swing(img, cam, &fl);
            }
            let u = dir(fl.aim);
            let skin = if st == ZR4 { Skin::Gloss } else { Skin::Plan };
            horn(img, cam, fl.base, u, fl.tilt, fl.show, t, skin);
        }
        if let (Some((age, _)), Some(d)) = (last_hit(p, k, t, "front", 1.0), foe) {
            if st == ZR4 && age < 0.5 {
                lacquer_crown(img, d, age, (t * 10.0) as u64);
            } else if st == ZR21 && age < 0.55 {
                plan_callout(img, d, age);
            }
        }
    }

    /// ZR21: the blueprint panel the volley draws on the floor, from the aim until its last front is out.
    fn plan_panel(&self, p: &PictureCtx, img: &mut Img<f32>, cam: &Cam, t: f64) {
        let aims: Vec<&Event> = recent(p, self.k, t, BACK).filter(|e| e.kind == "fx_aim").collect();
        for (i, aim) in aims.iter().enumerate() {
            let next = aims.get(i + 1).map_or(f64::INFINITY, |e| e.t);
            self.plan_panel_of(p, img, cam, t, aim, next);
        }
    }

    /// One volley's panel: `aim` is its aim, `next` when the next aim starts (its fronts are the ones between).
    fn plan_panel_of(&self, p: &PictureCtx, img: &mut Img<f32>, cam: &Cam, t: f64, aim: &Event, next: f64) {
        let k = self.k;
        let beat = p.show.grid.beat;
        let age = t - aim.t;
        let (half, secs, n) = (aim.f(6), aim.f(7), aim.i(8));
        let fronts: Vec<&Event> = recent(p, k, t, BACK)
            .filter(|e| e.kind == "fx_front" && e.t >= aim.t - 1e-6 && e.t < next)
            .collect();
        let reach = fronts.first().map_or(REACH, |e| e.f(8));
        // the panel stays while it aims and while a front of this volley is still on the floor, then fades
        let aim_end = secs + (n - 1).max(0) as f64 * 0.5 * beat + 0.05;
        let on_floor = |tt: f64| -> Vec<f64> {
            fronts
                .iter()
                .filter_map(|e| front(e, tt - e.t))
                .filter(|fr| {
                    arc_pts(fr.x, fr.z, fr.r, fr.ang - fr.half, fr.ang + fr.half, 12)
                        .iter()
                        .any(|q| inside(q[0], q[1]))
                })
                .map(|fr| fr.r)
                .collect()
        };
        let live = on_floor(t);
        let aiming = age < aim_end && next > t;
        let a = if aiming || !live.is_empty() {
            1.0
        } else if !on_floor(t - 0.12).is_empty() {
            0.66
        } else if !on_floor(t - 0.24).is_empty() {
            0.33
        } else {
            return;
        };
        let grow = if aiming {
            0.6 + 1.0 * bold::ease_out((age / secs.max(1e-6)).min(1.0))
        } else {
            0.0
        };
        let last = if live.is_empty() { on_floor(t - 0.24) } else { live };
        let rr = last.iter().map(|r| r + 0.3).fold(grow, f64::max).min(reach);
        // drawn from the first front's mouth, or the aim's own mouth and bearing before it fires
        let (cx, cz, ang) = match fronts.first() {
            Some(e) => (e.f(3), e.f(4), e.f(5)),
            None => (aim.f(3), aim.f(4), aim.f(5)),
        };
        let panel = band(cam, cx, cz, ang, half * 1.04, 0.12, rr, 0.01, 28);
        px::poly(img, &panel, BLUE, 0.82 * a);
        // the grid, inside the panel only
        let inside_panel = |q: [f64; 2]| {
            let (dx, dz) = (q[0] - cx, q[1] - cz);
            let d = dmath::hypot(dx, dz);
            let da = (dmath::atan2(dz, dx) - ang + PI).rem_euclid(TAU) - PI;
            d > 0.14 && d < rr && da.abs() < half * 1.02 && inside(q[0], q[1])
        };
        let mut g = -A;
        while g <= A + 1e-9 {
            for axis in 0..2 {
                let mut run: Vec<(f64, f64)> = Vec::new();
                let mut s = -A;
                while s <= A + 1e-9 {
                    let q = if axis == 0 { [g, s] } else { [s, g] };
                    if inside_panel(q) {
                        run.push(bold::at(cam, q[0], q[1], 0.01));
                    } else if run.len() > 1 {
                        px::polyline(img, &run, 1.0, CHALK, 0.22 * a);
                        run.clear();
                    } else {
                        run.clear();
                    }
                    s += 0.05;
                }
                if run.len() > 1 {
                    px::polyline(img, &run, 1.0, CHALK, 0.22 * a);
                }
            }
            g += 0.4;
        }
        // dashed edges and the spread
        for sg in [-1.0, 1.0] {
            let d = dir(ang + sg * half);
            let q1 = [cx + d[0] * rr, cz + d[1] * rr];
            dashed(img, cam, [cx, cz], q1, 0.015, 0.16, 0.1, t * 1.5, 1.0, CHALK, a);
        }
        for run in runs(cam, &arc_pts(cx, cz, 0.62, ang - half, ang + half, 12), 0.015, &[]) {
            px::polyline(img, &run, 1.0, CHALK, a);
        }
        if rr > 1.1 {
            let lq = [cx + 0.92 * dmath::cos(ang), cz + 0.92 * dmath::sin(ang)];
            if inside(lq[0], lq[1]) {
                let c = bold::at(cam, lq[0], lq[1], 0.015);
                words(img, "76", 1, c, CHALK, a);
                px::ring(img, (c.0 + 7.5, c.1 - 3.5), 1.3, 0.8, CHALK, a);
            }
        }
    }

    /// ZR21: the wavelength between the first two fronts of a volley, as a dimension.
    fn plan_lambda(&self, p: &PictureCtx, img: &mut Img<f32>, cam: &Cam, t: f64) {
        let fr: Vec<Front> = recent(p, self.k, t, BACK)
            .filter(|e| e.kind == "fx_front")
            .filter_map(|e| front(e, t - e.t))
            .collect();
        for w in fr.windows(2) {
            let (o, i) = (&w[0], &w[1]);
            if i.r < 0.7 || o.al < 0.3 {
                continue;
            }
            let a = o.ang + o.half * 0.6;
            let (qo, qi) = (
                [o.x + o.r * dmath::cos(a), o.z + o.r * dmath::sin(a)],
                [i.x + i.r * dmath::cos(a), i.z + i.r * dmath::sin(a)],
            );
            if !(inside(qo[0], qo[1]) && inside(qi[0], qi[1])) {
                continue;
            }
            let (so, si) = (bold::at(cam, qo[0], qo[1], 0.02), bold::at(cam, qi[0], qi[1], 0.02));
            px::line(img, so, si, 1.0, CHALK, o.al);
            head(img, so, si, 4.0, CHALK, o.al);
            head(img, si, so, 4.0, CHALK, o.al);
            let m = ((so.0 + si.0) / 2.0, (so.1 + si.1) / 2.0);
            lambda(img, (m.0 + 6.0, m.1 + 2.0), 8.0, CHALK, o.al);
            break;
        }
    }
}

// ---- ZR4 liquid lacquer

/// The aim: lacquer pools at the bell, ripples run out through it toward the enemy.
fn lacquer_aim<S: Surface + ?Sized>(img: &mut S, cam: &Cam, e: &Event, age: f64, beat: f64) {
    let (x, z, th, half, secs, n) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.i(8));
    let hold_t = secs + (n - 1).max(0) as f64 * 0.5 * beat;
    if age > hold_t + 0.4 {
        return;
    }
    let u = bold::ease_out((age / secs.max(1e-6)).min(1.0));
    let a = if age > hold_t { 1.0 - (age - hold_t) / 0.4 } else { 1.0 };
    let r = 0.12 + 0.22 * u;
    let pool: Vec<(f64, f64)> = arc_pts(x, z, r, 0.0, TAU, 28)
        .iter()
        .map(|q| {
            let q = hold(*q);
            bold::at(cam, q[0], q[1], 0.01)
        })
        .collect();
    px::poly(img, &pool, LACQUER, a);
    outline(img, &pool, 1.0, SHEEN, 0.6 * a);
    for run in runs(cam, &arc_pts(x, z, r * 0.7, PI * 1.05, PI * 1.45, 8), 0.012, &[]) {
        px::polyline(img, &run, 1.5, WHITE, 0.85 * a);
    }
    if age < secs {
        for i in 0..3 {
            let rr = 0.3 + ((age * 1.6 + f64::from(i) * 0.33) % 1.0) * 1.2;
            for run in runs(
                cam,
                &arc_pts(x, z, rr, th - half * 0.7, th + half * 0.7, 10),
                0.012,
                &[],
            ) {
                px::polyline(img, &run, 1.0, SHEEN, 0.6 * u * (1.0 - rr / 1.6));
            }
        }
    }
}

/// A front on the floor: a black wave with a pale sheen rim and white highlights, a wet trail behind it.
fn lacquer_front<S: Surface + ?Sized>(img: &mut S, cam: &Cam, fr: &Front) {
    let (x, z, ang, half, r, al) = (fr.x, fr.z, fr.ang, fr.half, fr.r, fr.al);
    if r > 0.6 {
        px::poly(
            img,
            &band(cam, x, z, ang, half * 0.97, (r - 1.2).max(0.15), r - 0.26, 0.01, 22),
            LACQUER,
            0.3 * al,
        );
    }
    let body = band(cam, x, z, ang, half, (r - 0.4).max(0.1), r, 0.015, 26);
    px::ink_poly(img, &body, LACQUER, al);
    for run in runs(
        cam,
        &arc_pts(x, z, (r - 0.4).max(0.1), ang - half, ang + half, 22),
        0.015,
        &[],
    ) {
        px::polyline(img, &run, 1.0, SHEEN, 0.4 * al);
    }
    for run in runs(
        cam,
        &arc_pts(x, z, r - 0.04, ang - half * 0.98, ang + half * 0.98, 26),
        0.015,
        &[],
    ) {
        px::polyline(img, &run, 2.0, BRIGHT, al);
    }
    for (a0, a1, w) in [(-0.7, -0.1, 1.0), (0.15, 0.5, 0.7)] {
        for run in runs(
            cam,
            &arc_pts(x, z, r - 0.16, ang + half * a0, ang + half * a1, 10),
            0.015,
            &[],
        ) {
            px::polyline(img, &run, 1.5, WHITE, w * al);
        }
    }
}

/// Drops and gold flakes flung off a front's crest.
fn lacquer_spray(img: &mut Pic, cam: &Cam, fr: &Front, age: f64, drawn: &[DrawnBall]) {
    for j in 0..7u64 {
        let a = fr.ang + fr.half * 0.92 * (2.0 * px::rnd(fr.seed, j) - 1.0);
        let ph = (age * 2.8 + px::rnd(fr.seed, j + 40)).fract();
        let rr = fr.r - 0.05 + 0.25 * ph;
        let (wx, wz) = (fr.x + rr * dmath::cos(a), fr.z + rr * dmath::sin(a));
        if !inside(wx, wz) {
            continue;
        }
        let q = bold::at(cam, wx, wz, 0.08 + 0.3 * dmath::sin(PI * ph));
        if drawn.iter().any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp) {
            continue;
        }
        if j % 3 == 0 {
            px::disc(img, q, 1.2, KEYS, fr.al * (1.0 - ph));
            px::disc(img, q, 0.5, WHITE, fr.al * (1.0 - ph));
        } else {
            px::disc(img, q, 1.8 - ph, LACQUER, fr.al);
            px::disc(img, (q.0 - 0.6, q.1 - 0.6), 0.6, SHEEN, fr.al);
        }
    }
}

/// A front washes round the enemy: a crown of lacquer rises round its foot and drops fly off it.
fn lacquer_crown(img: &mut Pic, d: &DrawnBall, age: f64, _seed: u64) {
    let w = age / 0.5;
    let (cx, cy, r) = (d.s.0, d.s.1 + d.rp * 0.55, d.rp * 1.05);
    let rise = dmath::sin(PI * w.min(1.0));
    for j in 0..11 {
        let a = PI * (0.08 + 0.84 * f64::from(j) / 10.0);
        let (bx, by) = (cx + r * dmath::cos(a) * (1.0 + 0.3 * w), cy + r * 0.38 * dmath::sin(a));
        let h = d.rp * (0.55 + 0.35 * px::rnd(j as u64, 7)) * rise;
        let lean = 4.0 * dmath::cos(a) * w;
        let tip = (bx + lean, by - h);
        px::line(img, (bx, by), tip, 3.2, LACQUER, 1.0 - w * 0.6);
        px::line(
            img,
            (bx - 0.8, by),
            (tip.0 - 0.8, tip.1 + 1.0),
            1.0,
            SHEEN,
            0.8 * (1.0 - w),
        );
        px::disc(img, (tip.0 + lean * 0.6, tip.1 - 3.0 - 6.0 * w), 1.8, LACQUER, 1.0 - w);
        px::disc(
            img,
            (tip.0 + lean * 0.6 - 0.6, tip.1 - 3.6 - 6.0 * w),
            0.6,
            WHITE,
            1.0 - w,
        );
    }
}

/// TIMBER's lane before it lands: the lacquer gathers into a puddle where it will fall, its edges glinting and,
/// once it is locked, running with light toward the bell's end.
fn lacquer_lane<S: Surface + ?Sized>(img: &mut S, cam: &Cam, fl: &Fall, t: f64) {
    let u = dir(fl.aim);
    let kk = if fl.locked {
        1.0
    } else {
        (fl.show / fl.len.max(1e-6)).min(1.0)
    };
    let quad = lane_quad(
        cam,
        fl.foot,
        u,
        fl.len * (0.4 + 0.6 * kk),
        fl.half * (0.5 + 0.5 * kk),
        0.01,
    );
    px::poly(img, &quad, LACQUER, 0.4 + 0.5 * kk);
    let edge_a = if fl.locked { 1.0 } else { 0.5 };
    px::line(img, quad[0], quad[1], 1.2, SHEEN, edge_a);
    px::line(img, quad[3], quad[2], 1.2, SHEEN, edge_a);
    px::line(img, quad[1], quad[2], 1.2, SHEEN, edge_a);
    if fl.locked {
        for i in 0..2 {
            let ph = (t * 2.2 + f64::from(i) * 0.5).fract();
            for (p0, p1) in [(quad[0], quad[1]), (quad[3], quad[2])] {
                let s0 = (ph - 0.12).max(0.0);
                let m0 = (p0.0 + (p1.0 - p0.0) * s0, p0.1 + (p1.1 - p0.1) * s0);
                let m1 = (p0.0 + (p1.0 - p0.0) * ph, p0.1 + (p1.1 - p0.1) * ph);
                px::line(img, m0, m1, 1.6, WHITE, 1.0);
            }
        }
    }
}

/// Where TIMBER landed: a pool of lacquer the shape of the horn that spreads, shines, then dries away from its
/// edges.
fn lacquer_pool<S: Surface + ?Sized>(img: &mut S, cam: &Cam, e: &Event, age: f64) {
    let (x, z, ang, len) = (e.f(3), e.f(4), e.f(5), e.f(6));
    if age >= 1.8 {
        return;
    }
    let u = dir(ang);
    let spread = 0.4 + 0.3 * bold::ease_out((age / 0.25).min(1.0));
    let dry = ((age - 0.7) / 1.1).clamp(0.0, 1.0);
    let wide = spread * (1.0 - dry * dry);
    if wide < 0.03 {
        return;
    }
    let quad = lane_quad(cam, [x - u[0] * 0.1, z - u[1] * 0.1], u, len + 0.2, wide, 0.01);
    let tip = hold([x + u[0] * len, z + u[1] * len]);
    let blob: Vec<(f64, f64)> = arc_pts(tip[0], tip[1], wide * 1.35, 0.0, TAU, 24)
        .iter()
        .map(|q| {
            let q = hold(*q);
            bold::at(cam, q[0], q[1], 0.01)
        })
        .collect();
    px::poly(img, &quad, LACQUER, 1.0);
    px::poly(img, &blob, LACQUER, 1.0);
    px::line(img, quad[0], quad[1], 1.2, SHEEN, 0.8);
    px::line(img, quad[3], quad[2], 1.2, SHEEN, 0.8);
    outline(img, &blob, 1.2, SHEEN, 0.8);
    let n = [-u[1], u[0]];
    let s0 = [
        x + u[0] * len * 0.15 + n[0] * wide * 0.4,
        z + u[1] * len * 0.15 + n[1] * wide * 0.4,
    ];
    let s1 = [
        x + u[0] * len * 0.7 + n[0] * wide * 0.4,
        z + u[1] * len * 0.7 + n[1] * wide * 0.4,
    ];
    if inside(s0[0], s0[1]) && inside(s1[0], s1[1]) {
        px::line(
            img,
            bold::at(cam, s0[0], s0[1], 0.012),
            bold::at(cam, s1[0], s1[1], 0.012),
            1.5,
            WHITE,
            0.9,
        );
    }
}

/// TIMBER lands: sheets of lacquer rise off both sides of the lane and drops fly from the bell's end.
fn lacquer_splash(img: &mut Pic, cam: &Cam, e: &Event, age: f64) {
    let (x, z, ang, len, hit) = (e.f(3), e.f(4), e.f(5), e.f(6), e.i(7) == 1);
    let u = dir(ang);
    let n = [-u[1], u[0]];
    let seed = (e.t * 1000.0) as u64;
    let tip = bold::at(cam, x + u[0] * len, z + u[1] * len, 0.2);
    if age < 0.75 {
        // a sheet of lacquer rises off each side of the lane and falls back
        let w = age / 0.75;
        let rise = dmath::sin(PI * w);
        for side in [-1.0, 1.0] {
            let m = 12;
            let mut low: Vec<(f64, f64)> = Vec::new();
            let mut top: Vec<(f64, f64)> = Vec::new();
            for j in 0..=m {
                let s = len * (0.08 + 0.9 * f64::from(j) / f64::from(m));
                let wob = 0.75 + 0.25 * dmath::sin(f64::from(j) * 1.9 + seed as f64);
                let b = hold([x + u[0] * s + n[0] * side * 0.45, z + u[1] * s + n[1] * side * 0.45]);
                let o = hold([
                    b[0] + n[0] * side * (0.15 + 0.45 * w),
                    b[1] + n[1] * side * (0.15 + 0.45 * w),
                ]);
                low.push(bold::at(cam, b[0], b[1], 0.02));
                top.push(bold::at(cam, o[0], o[1], 0.5 * rise * wob));
            }
            let mut sheet = low.clone();
            sheet.extend(top.iter().rev());
            px::poly(img, &sheet, LACQUER, 1.0 - w * 0.4);
            px::polyline(img, &top, 1.5, BRIGHT, 1.0 - w);
            for (j, q) in top.iter().enumerate().step_by(3) {
                let d = (q.0, q.1 - 4.0 - 10.0 * w - 3.0 * px::rnd(seed, j as u64));
                px::disc(img, d, 1.8, LACQUER, 1.0 - w);
                px::disc(img, (d.0 - 0.6, d.1 - 0.6), 0.6, WHITE, 1.0 - w);
            }
        }
    }
    if age < 0.9 {
        let w = age / 0.9;
        for j in 0..14u64 {
            let a = TAU * px::rnd(seed, j + 50);
            let v = 25.0 + 45.0 * px::rnd(seed, j + 70);
            let q = (
                tip.0 + dmath::cos(a) * v * w,
                tip.1 + dmath::sin(a) * v * w * 0.55 - 60.0 * dmath::sin(PI * w) * px::rnd(seed, j + 90),
            );
            px::disc(img, q, 2.4 - w, LACQUER, 1.0 - w);
            px::disc(
                img,
                (q.0 - 0.7, q.1 - 0.7),
                0.7,
                if j % 4 == 0 { KEYS } else { WHITE },
                1.0 - w,
            );
        }
    }
    if age < 0.16 {
        let size = if hit { 32.0 } else { 18.0 };
        px::ink_star(img, tip, size + 150.0 * age, 11.0, 10, e.t * 7.0, WHITE, 1.0);
    }
}

/// A footfall: a ripple in the lacquer under it (drawn under the ball, not a ring round it).
fn lacquer_step<S: Surface + ?Sized>(img: &mut S, cam: &Cam, e: &Event, age: f64) {
    let (x, z) = (e.f(3), e.f(4));
    if age >= 0.45 {
        return;
    }
    let w = age / 0.45;
    for (lag, k) in [(0.0, 1.0), (0.1, 0.6)] {
        let ww = ((age - lag) / 0.35).clamp(0.0, 1.0);
        if ww <= 0.0 || ww >= 1.0 {
            continue;
        }
        let rr = R * (0.9 + 0.9 * bold::ease_out(ww));
        for run in runs(cam, &arc_pts(x, z, rr, PI * 0.05, PI * 0.95, 20), 0.01, &[]) {
            px::polyline(img, &run, 1.2, SHEEN, k * (1.0 - ww) * (1.0 - w * 0.3));
        }
    }
}

/// A footfall: drops of lacquer hop off the floor beside it.
fn lacquer_hop(img: &mut Pic, cam: &Cam, e: &Event, age: f64) {
    let (x, z) = (e.f(3), e.f(4));
    if age >= 0.4 {
        return;
    }
    let w = age / 0.4;
    let seed = (e.t * 1000.0) as u64;
    for j in 0..6u64 {
        let a = TAU * (j as f64 / 6.0) + px::rnd(seed, j);
        let rr = R * 1.25 + 0.25 * px::rnd(seed, j + 9);
        let q = [x + rr * dmath::cos(a), z + rr * dmath::sin(a)];
        if inside(q[0], q[1]) {
            let at = bold::at(cam, q[0], q[1], 0.35 * dmath::sin(PI * w));
            px::disc(img, at, 1.8, LACQUER, 1.0 - w * w);
            px::disc(img, (at.0 - 0.6, at.1 - 0.6), 0.6, SHEEN, 1.0 - w * w);
        }
    }
}

// ---- ZR21 patent drawing

/// A front: a white line on the blueprint with ticks at its ends.
fn plan_front<S: Surface + ?Sized>(img: &mut S, cam: &Cam, fr: &Front) {
    let (x, z, ang, half, r, al) = (fr.x, fr.z, fr.ang, fr.half, fr.r, fr.al);
    for run in runs(cam, &arc_pts(x, z, r, ang - half, ang + half, 26), 0.02, &[]) {
        px::polyline(img, &run, 2.0, CHALK, al);
    }
    for sg in [-1.0, 1.0] {
        let d = dir(ang + sg * half);
        let (q0, q1) = (
            [x + d[0] * (r - 0.14), z + d[1] * (r - 0.14)],
            [x + d[0] * (r + 0.14), z + d[1] * (r + 0.14)],
        );
        if inside(q0[0], q0[1]) && inside(q1[0], q1[1]) {
            px::line(
                img,
                bold::at(cam, q0[0], q0[1], 0.02),
                bold::at(cam, q1[0], q1[1], 0.02),
                1.2,
                CHALK,
                al,
            );
        }
    }
    let _ = fr.reach;
}

/// A hit by a front: a dashed callout round the enemy with a leader to the note.
fn plan_callout(img: &mut Pic, d: &DrawnBall, age: f64) {
    let a = 1.0 - (age / 0.55) * (age / 0.55);
    let r = d.rp * 1.05 + 5.0;
    for i in 0..14 {
        let a0 = TAU * f64::from(i) / 14.0;
        px::arc(img, d.s, r, 1.4, a0, a0 + TAU / 28.0, CHALK, a);
    }
    let p0 = (d.s.0 + r * 0.71, d.s.1 - r * 0.71);
    let p1 = (p0.0 + 12.0, p0.1 - 12.0);
    px::line(img, p0, p1, 1.0, CHALK, a);
    px::line(img, p1, (p1.0 + 6.0, p1.1), 1.0, CHALK, a);
    words(img, "26 HZ", 1, (p1.0 + 22.0, p1.1), CHALK, a);
}

/// TIMBER's lane before it lands: a dashed outline that runs while it aims, then a solid blue plan the moment it
/// locks, with a centre line.
fn plan_lane<S: Surface + ?Sized>(img: &mut S, cam: &Cam, fl: &Fall, t: f64) {
    let u = dir(fl.aim);
    let n = [-u[1], u[0]];
    let kk = if fl.locked {
        1.0
    } else {
        (fl.show / fl.len.max(1e-6)).min(1.0)
    };
    let (a, h, len) = (fl.foot, fl.half, fl.len);
    let c = |s: f64, w: f64| [a[0] + u[0] * s + n[0] * w * h, a[1] + u[1] * s + n[1] * w * h];
    if fl.locked {
        let quad = lane_quad(cam, a, u, len, h, 0.01);
        px::poly(img, &quad, BLUE, 0.6);
        outline(img, &quad, 1.5, CHALK, 1.0);
        // a centre line: long dash, short dash
        dashed(
            img,
            cam,
            c(0.0, 0.0),
            c(len, 0.0),
            0.012,
            0.22,
            0.08,
            0.0,
            1.0,
            CHALK,
            0.9,
        );
    } else {
        let quad = lane_quad(cam, a, u, len, h, 0.01);
        px::poly(img, &quad, BLUE, 0.22 * kk);
        let al = 0.45 + 0.5 * kk;
        for (p0, p1) in [
            (c(0.0, -1.0), c(len, -1.0)),
            (c(0.0, 1.0), c(len, 1.0)),
            (c(len, -1.0), c(len, 1.0)),
        ] {
            dashed(img, cam, p0, p1, 0.012, 0.14, 0.1, t * 2.0, 1.2, CHALK, al);
        }
    }
}

/// TIMBER's swing: a dashed arc from the horn's top to where its end will land, with an arrowhead.
fn plan_swing(img: &mut Pic, cam: &Cam, fl: &Fall) {
    let u = dir(fl.aim);
    let len = fl.len;
    let from = fl.tilt.max(0.0);
    if from >= PI / 2.0 - 0.02 {
        return;
    }
    let a = if fl.locked { 0.95 } else { 0.45 };
    let pts: Vec<(f64, f64)> = (0..=24)
        .map(|i| {
            let th = from + (PI / 2.0 - from) * f64::from(i) / 24.0;
            horn_at(cam, fl.foot, u, th, R * 0.9)(len * 1.04, 0.0, 0.0)
        })
        .collect();
    for (i, w) in pts.windows(2).enumerate() {
        if i % 2 == 0 {
            px::line(img, w[0], w[1], 1.4, CHALK, a);
        }
    }
    let m = pts.len();
    head(img, pts[m - 1], pts[m - 3], 6.0, CHALK, a);
}

/// Where TIMBER landed: its plan on the floor and a dimension of its length beside it.
fn plan_footprint<S: Surface + ?Sized>(img: &mut S, cam: &Cam, e: &Event, age: f64) {
    let (x, z, ang, len) = (e.f(3), e.f(4), e.f(5), e.f(6));
    if age >= 1.7 {
        return;
    }
    let a = 1.0 - ((age - 1.0) / 0.7).clamp(0.0, 1.0);
    let u = dir(ang);
    let n = [-u[1], u[0]];
    let quad = lane_quad(cam, [x, z], u, len, 0.48, 0.01);
    px::poly(img, &quad, BLUE, 0.75 * a);
    outline(img, &quad, 1.2, CHALK, a);
    // the dimension goes on whichever side has room
    let side = if inside(x + n[0] * 1.0, z + n[1] * 1.0) && inside(x + u[0] * len + n[0], z + u[1] * len + n[1]) {
        1.0
    } else {
        -1.0
    };
    let off = 0.85 * side;
    let (d0, d1) = (
        [x + n[0] * off, z + n[1] * off],
        [x + u[0] * len + n[0] * off, z + u[1] * len + n[1] * off],
    );
    if !(inside(d0[0], d0[1]) && inside(d1[0], d1[1])) {
        return;
    }
    let grow = bold::ease_out((age / 0.3).min(1.0));
    let d1g = [d0[0] + (d1[0] - d0[0]) * grow, d0[1] + (d1[1] - d0[1]) * grow];
    let (s0, s1) = (bold::at(cam, d0[0], d0[1], 0.012), bold::at(cam, d1g[0], d1g[1], 0.012));
    px::line(img, s0, s1, 1.0, CHALK, a);
    for (q, s) in [(d0, s0), (d1g, s1)] {
        let (e0, e1) = (
            [q[0] - n[0] * 0.12, q[1] - n[1] * 0.12],
            [q[0] + n[0] * 0.12, q[1] + n[1] * 0.12],
        );
        let _ = s;
        px::line(
            img,
            bold::at(cam, e0[0], e0[1], 0.012),
            bold::at(cam, e1[0], e1[1], 0.012),
            1.0,
            CHALK,
            a,
        );
    }
    head(img, s1, s0, 4.0, CHALK, a);
    head(img, s0, s1, 4.0, CHALK, a);
    if grow > 0.95 {
        let m = ((s0.0 + s1.0) / 2.0, (s0.1 + s1.1) / 2.0 - 7.0);
        words(img, &format!("{len:.1} M"), 1, m, CHALK, a);
    }
}

/// TIMBER lands: a white burst at the bell's end, and drawing parts (rules and blue chips) thrown off it.
fn plan_debris(img: &mut Pic, cam: &Cam, e: &Event, age: f64) {
    let (x, z, ang, len, hit) = (e.f(3), e.f(4), e.f(5), e.f(6), e.i(7) == 1);
    let u = dir(ang);
    let seed = (e.t * 1000.0) as u64;
    let tip = bold::at(cam, x + u[0] * len, z + u[1] * len, 0.2);
    if age < 0.7 {
        let w = age / 0.7;
        for j in 0..12u64 {
            let a = TAU * px::rnd(seed, j + 50);
            let v = 25.0 + 40.0 * px::rnd(seed, j + 70);
            let q = (
                tip.0 + dmath::cos(a) * v * w,
                tip.1 + dmath::sin(a) * v * w * 0.6 - 40.0 * dmath::sin(PI * w) * px::rnd(seed, j + 90),
            );
            if j % 3 == 0 {
                px::ink_disc(img, q, 2.0, BLUE, 1.0 - w);
            } else {
                let rot = a + 8.0 * w * (px::rnd(seed, j) - 0.5);
                let l = 4.0 + 3.0 * px::rnd(seed, j + 3);
                let d = (dmath::cos(rot) * l, dmath::sin(rot) * l);
                px::line(img, (q.0 - d.0, q.1 - d.1), (q.0 + d.0, q.1 + d.1), 1.2, CHALK, 1.0 - w);
            }
        }
    }
    if age < 0.16 {
        let size = if hit { 32.0 } else { 18.0 };
        px::ink_star(img, tip, size + 150.0 * age, 11.0, 10, e.t * 7.0, CHALK, 1.0);
    }
}

/// A footfall: a survey mark left where it stood (blue, a white ring and a cross), seen once it walks on.
fn plan_step<S: Surface + ?Sized>(img: &mut S, cam: &Cam, e: &Event, age: f64) {
    let (x, z) = (e.f(3), e.f(4));
    if age >= 1.0 || !inside(x, z) {
        return;
    }
    let a = 1.0 - ((age - 0.6) / 0.4).clamp(0.0, 1.0);
    let c = bold::at(cam, x, z, 0.01);
    let ppu = bold::px_per_unit(cam, x, z, 0.0);
    let r = 0.2 * ppu;
    px::disc(img, c, r, BLUE, 0.85 * a);
    px::ring(img, c, r, 1.0, CHALK, a);
    px::line(img, (c.0 - r - 3.0, c.1), (c.0 + r + 3.0, c.1), 1.0, CHALK, a);
    px::line(
        img,
        (c.0, c.1 - r * 0.6 - 2.0),
        (c.0, c.1 + r * 0.6 + 2.0),
        1.0,
        CHALK,
        a,
    );
}
