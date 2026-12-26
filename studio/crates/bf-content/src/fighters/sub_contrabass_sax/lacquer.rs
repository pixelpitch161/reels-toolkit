//! SUB-CONTRABASS SAX's standard attack in liquid lacquer (ZR4, Aedan's pick of 2026-12-11): its black lacquer as a
//! glossy liquid. The 26 HERTZ fronts are black waves with a pale sheen rim and a white highlight, leaving a wet
//! trail, drawn on the floor under the balls so they wash under the enemy (never pile on it) and throw up a crown
//! of lacquer when they hit; TIMBER is a glossy horn with a flared gold bell and keys that drips as it stands, its
//! lane one puddle that gathers (no ghosts, no dust), and it lands with sheets and drops of lacquer, leaving a pool
//! that dries from its edges; a footfall is a ripple under its own ball and a few hopping drops.
//!
//! Floor marks come from `Look::canvas_overlay` ([`SubContrabassSaxLook::lacquer_floor`]), the rest from
//! `Look::after_grade` ([`SubContrabassSaxLook::lacquer_air`]). Every arena: the black reads by its pale sheen,
//! which turns brighter where the arena's floor is dark ([`dark_floor`]).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::attacks::{arc_pts, inside, runs};
use super::look::{BIG_STEP, KEYS, LACQUER, SubContrabassSaxLook};
use super::shared::{BACK, Fall, dir, recent};

/// The pale light a wet black surface catches (it keeps the lacquer's shape on a dark floor).
const SHEEN: V3 = [200.0, 192.0, 230.0];
const WHITE: V3 = bold::WHITE;
/// The bright rim of a wave's crest.
const BRIGHT: V3 = [226.0, 220.0, 248.0];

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

/// The whole horn standing on `base`, `len` long, tipped `tilt` from upright toward `u` (the geometry of
/// `shared::tower`), as a glossy black horn with a flared gold bell at its top and keys down its body; on a dark
/// floor its sheen is brighter so its shape still reads.
#[allow(clippy::too_many_arguments)]
fn horn<S: Surface + ?Sized>(
    img: &mut S,
    cam: &Cam,
    base: [f64; 2],
    u: [f64; 2],
    tilt: f64,
    len: f64,
    t: f64,
    dark: bool,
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
    px::ink_poly(img, &body, LACQUER, 1.0);
    if dark {
        outline(img, &body, 1.5, BRIGHT, 0.9);
    } else {
        outline(img, &body, 1.0, SHEEN, 0.6);
    }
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
    if dark {
        // the far edge catches the light too
        let hl3: Vec<(f64, f64)> = ss
            .iter()
            .filter(|&&s| s > len * 0.1 && s < len * 0.85)
            .map(|&s| at(s, wf(s) * 0.7, 0.0))
            .collect();
        px::polyline(img, &hl3, 1.2, SHEEN, 0.7);
    }
    // the keys: short rods across the body with a cup at their end
    for i in 0..5 {
        let s = len * (0.14 + 0.1 * f64::from(i));
        if s > len - 0.05 {
            continue;
        }
        let w = wf(s);
        let (a0, a1) = (at(s, -w * 0.15, 0.0), at(s, w * 0.95, 0.0));
        px::line(img, a0, a1, 2.0, KEYS, 1.0);
        px::ink_disc(img, a1, 2.2, KEYS, 1.0);
        px::disc(img, (a1.0 - 0.7, a1.1 - 0.7), 0.7, WHITE, 0.9);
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

/// One 26 HERTZ front at `age`: its centre, aim, half-width, radius and strength (fading as it goes).
struct Front {
    x: f64,
    z: f64,
    ang: f64,
    half: f64,
    r: f64,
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
        al: 1.0 - u * u * u,
        seed: (e.t * 1000.0) as u64,
    })
}

impl SubContrabassSaxLook {
    /// Its standard attack's marks on the floor, under the balls (from `Look::canvas_overlay`): the aim's pool, the
    /// fronts, TIMBER's pool, the footfalls' ripples and the lane TIMBER is about to fall in.
    pub(super) fn lacquer_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<f32>) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let (me, th) = (f.fs[k].p, f.fs[k].th);
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_aim" => lacquer_aim(img, cam, e, age, p.show.grid.beat),
                "fx_front" => {
                    if let Some(fr) = front(e, age) {
                        lacquer_front(img, cam, &fr);
                    }
                }
                "timber" => lacquer_pool(img, cam, e, age),
                "fx_step" if e.f(6) <= BIG_STEP => lacquer_step(img, cam, e, age),
                _ => {}
            }
        }
        if let Some(fl) = self.fall(p, t, me, th)
            && fl.landed.is_none()
        {
            let u = dir(fl.aim);
            let mid = [fl.foot[0] + u[0] * fl.len * 0.5, fl.foot[1] + u[1] * fl.len * 0.5];
            lacquer_lane(img, cam, &fl, t, dark_floor(p, mid, t));
        }
    }

    /// Its standard attack over the picture (from `Look::after_grade`): drops off the fronts, TIMBER's splash, the
    /// footfalls' drops, the horn itself and the crown round an enemy a front hits.
    pub(super) fn lacquer_air(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let (me, th) = (f.fs[k].p, f.fs[k].th);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" => {
                    if let Some(fr) = front(e, age) {
                        lacquer_spray(img, cam, &fr, age, drawn);
                    }
                }
                "timber" => lacquer_splash(img, cam, e, age),
                "fx_step" if e.f(6) <= BIG_STEP => lacquer_hop(img, cam, e, age),
                _ => {}
            }
        }
        if let Some(fl) = self.fall(p, t, me, th) {
            let u = dir(fl.aim);
            let mid = [fl.base[0] + u[0] * 0.6, fl.base[1] + u[1] * 0.6];
            horn(img, cam, fl.base, u, fl.tilt, fl.show, t, dark_floor(p, mid, t));
        }
        if let (Some((age, _)), Some(d)) = (last_hit(p, k, t, "front", 1.0), foe)
            && age < 0.5
        {
            lacquer_crown(img, d, age, (t * 10.0) as u64);
        }
    }
}

/// Whether the arena's floor round ring-frame `q` is dark (Neon Grid, Rock Festival, Black and Gold): black
/// lacquer needs a brighter sheen there. Never in the original arena.
pub(super) fn dark_floor(p: &PictureCtx, q: [f64; 2], t: f64) -> bool {
    p.venue_floor(q[0], q[1], 0.6, t)
        .is_some_and(|c| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] < 70.0)
}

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
fn lacquer_lane<S: Surface + ?Sized>(img: &mut S, cam: &Cam, fl: &Fall, t: f64, dark: bool) {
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
    // on a dark floor the puddle is told by a brighter rim and a gleam down its middle
    let (edge_w, edge_c, edge_a) = match (dark, fl.locked) {
        (true, _) => (1.6, BRIGHT, 0.9),
        (false, true) => (1.2, SHEEN, 1.0),
        (false, false) => (1.2, SHEEN, 0.5),
    };
    px::line(img, quad[0], quad[1], edge_w, edge_c, edge_a);
    px::line(img, quad[3], quad[2], edge_w, edge_c, edge_a);
    px::line(img, quad[1], quad[2], edge_w, edge_c, edge_a);
    if dark {
        let a = |f: f64| {
            (
                quad[0].0 + (quad[3].0 - quad[0].0) * 0.3 + (quad[1].0 - quad[0].0) * f,
                quad[0].1 + (quad[3].1 - quad[0].1) * 0.3 + (quad[1].1 - quad[0].1) * f,
            )
        };
        px::line(img, a(0.1), a(0.75), 1.4, WHITE, 0.55 * kk);
    }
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
    step_ripple(img, cam, e.f(3), e.f(4), age);
}

/// A footfall at `(x, z)`, `age` seconds ago: the ripple in the lacquer under it.
pub(super) fn step_ripple<S: Surface + ?Sized>(img: &mut S, cam: &Cam, x: f64, z: f64, age: f64) {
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
    step_drops(img, cam, e.f(3), e.f(4), age, (e.t * 1000.0) as u64);
}

/// A footfall at `(x, z)`, `age` seconds ago: drops of lacquer hop off the floor beside it.
pub(super) fn step_drops(img: &mut Pic, cam: &Cam, x: f64, z: f64, age: f64, seed: u64) {
    if age >= 0.4 {
        return;
    }
    let w = age / 0.4;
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
