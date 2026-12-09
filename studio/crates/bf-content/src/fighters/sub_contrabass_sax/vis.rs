//! SUB-CONTRABASS SAX's looks for the second page of its brainstorm: three treatments of each picked attack,
//! switched by pick codes in the pair rule `lab` (`YA1` to `YY3`, read in the look's `setup_as`). They draw the
//! same workbench events as the plain picture in `lab.rs` and never change the fight. This file has the shared
//! tools and the looks of 26 HERTZ (`YA`), TIMBER (`YT`), the footfalls (`YS`) and the ropes' hum (`YR`);
//! `vis2.rs` has 13 METRES, WORLD RECORD and 164 YEARS. Both go with the workbench when the picks are built.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, POST, POST_H, R_BALL as R, ROPE_Y};

use super::lab::{BACK, DARKEN, Fall, RED, WARM, dir, recent, tower};
use super::look::{KEYS, LACQUER, SubContrabassSaxLook};

/// Fire, the yellow of its heart, dust, and a wire glowing red.
pub(super) const FIRE: V3 = [255.0, 112.0, 36.0];
pub(super) const EMBER: V3 = [255.0, 214.0, 84.0];
pub(super) const DUST: V3 = [228.0, 210.0, 186.0];
pub(super) const HOT: V3 = [255.0, 66.0, 40.0];
/// Light the colour of fire.
const BLAZE: V3 = [1.4, 0.45, 0.08];

/// Whether the ring-frame point is on the floor.
pub(super) fn inside(x: f64, z: f64) -> bool {
    x.abs() <= A && z.abs() <= A
}

/// Whether the screen point `q` is on a drawn ball (`pad` times its radius).
pub(super) fn on_ball(drawn: &[DrawnBall], q: (f64, f64), pad: f64) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * pad)
}

/// The points of an arc of radius `r` round `(x, z)` in the ring frame.
pub(super) fn arc_pts(x: f64, z: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            [x + r * dmath::cos(a), z + r * dmath::sin(a)]
        })
        .collect()
}

/// A line on the floor at height `y` as stretches on the screen: only what is inside the ropes and not on a ball
/// of `drawn`.
pub(super) fn runs(cam: &Cam, pts: &[[f64; 2]], y: f64, drawn: &[DrawnBall]) -> Vec<Vec<(f64, f64)>> {
    let (mut out, mut cur) = (Vec::new(), Vec::new());
    for q in pts {
        let s = bold::at(cam, q[0], q[1], y);
        if inside(q[0], q[1]) && !on_ball(drawn, s, 1.0) {
            cur.push(s);
        } else if cur.len() > 1 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.clear();
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// A tongue of flame standing on the screen point `c`, `h` pixels high and `w` wide.
pub(super) fn flame(img: &mut Pic, c: (f64, f64), h: f64, w: f64, seed: f64, t: f64) {
    if h < 3.0 {
        return;
    }
    let sway = dmath::sin(t * 21.0 + seed * 2.3) * w * 0.32;
    let shape = |k: f64| {
        let (h, w, sway) = (h * k, w * k, sway * k);
        [
            (c.0 - w * 0.5, c.1),
            (c.0 - w * 0.42 + sway * 0.3, c.1 - h * 0.45),
            (c.0 + sway, c.1 - h),
            (c.0 + w * 0.4 + sway * 0.3, c.1 - h * 0.4),
            (c.0 + w * 0.5, c.1),
        ]
    };
    px::ink_poly(img, &shape(1.0), FIRE, 1.0);
    px::poly(img, &shape(0.58), EMBER, 1.0);
}

/// The side of a dance floor square.
const TILE: f64 = 0.75;

/// The squares a footfall at `(x, z)` lights: each one's middle, how many squares out it is, and whether it is
/// a gold one.
fn tiles(x: f64, z: f64) -> Vec<(f64, f64, i32, bool)> {
    let (ix, iz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    let mut out = Vec::new();
    for dx in -2..=2_i32 {
        for dz in -2..=2_i32 {
            let (tx, tz) = ((f64::from(ix + dx) + 0.5) * TILE, (f64::from(iz + dz) + 0.5) * TILE);
            if tx.abs() < A && tz.abs() < A {
                out.push((tx, tz, dx.abs().max(dz.abs()), (ix + dx + iz + dz).rem_euclid(2) == 0));
            }
        }
    }
    out
}

/// One square of floor, `h` either side of `(cx, cz)`: its light multiplied by `mul`, then `add` added.
fn tile(ic: &mut [V3], c: &CanvasCtx<'_>, cx: f64, cz: f64, h: f64, mul: f64, add: V3) {
    for (j, light) in ic.iter_mut().enumerate() {
        if (c.sxp[j] - cx).abs() < h && (c.szp[j] - cz).abs() < h {
            for ch in 0..3 {
                light[ch] = light[ch] * mul + add[ch];
            }
        }
    }
}

/// A puff of dust.
pub(super) fn puff(img: &mut Pic, c: (f64, f64), r: f64, a: f64) {
    if r < 1.0 || a <= 0.0 {
        return;
    }
    px::disc(img, c, r + 2.0, [70.0, 58.0, 66.0], a * 0.8);
    px::disc(img, c, r, DUST, a);
    px::disc(img, (c.0 - r * 0.25, c.1 - r * 0.25), r * 0.55, bold::WHITE, a * 0.7);
}

/// A bolt of lightning from `p` to `q` on the screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn bolt(img: &mut Pic, p: (f64, f64), q: (f64, f64), seed: u64, amp: f64, w: f64, col: V3, a: f64) {
    let n = 7;
    let len = dmath::hypot(q.0 - p.0, q.1 - p.1).max(1e-6);
    let (nx, ny) = (-(q.1 - p.1) / len, (q.0 - p.0) / len);
    let pts: Vec<(f64, f64)> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let off = if i == 0 || i == n {
                0.0
            } else {
                amp * (2.0 * px::rnd(seed, i as u64) - 1.0)
            };
            (p.0 + (q.0 - p.0) * u + nx * off, p.1 + (q.1 - p.1) * u + ny * off)
        })
        .collect();
    px::ink_polyline(img, &pts, w, col, a);
    px::polyline(img, &pts, (w * 0.4).max(1.0), bold::WHITE, a);
}

/// A jagged crack on the floor from `from` toward `ang`, `len` long, as ring-frame points.
pub(super) fn jag(from: [f64; 2], ang: f64, len: f64, seed: u64) -> Vec<[f64; 2]> {
    let n = ((len / 0.16).ceil() as usize).max(2);
    let d = dir(ang);
    (0..=n)
        .map(|i| {
            let s = len * i as f64 / n as f64;
            let side = if i == 0 {
                0.0
            } else {
                0.09 * (2.0 * px::rnd(seed, i as u64) - 1.0) + if i % 2 == 0 { 0.05 } else { -0.05 }
            };
            [from[0] + d[0] * s - d[1] * side, from[1] + d[1] * s + d[0] * side]
        })
        .collect()
}

/// A point `s` along the tower's middle line, as `lab::tower` stands it.
fn tower_pt(cam: &Cam, base: [f64; 2], u: [f64; 2], tilt: f64, s: f64, y0: f64) -> (f64, f64) {
    let (sn, cs) = (dmath::sin(tilt), dmath::cos(tilt));
    bold::at(
        cam,
        base[0] + u[0] * sn * s,
        base[1] + u[1] * sn * s,
        y0 * cs + 0.2 * sn + cs * s * (1.0 + 0.5 * cs),
    )
}

/// A point of a rope: side `sg` of axis `ax`, `s` along it, at height `y`.
fn rope_pt(cam: &Cam, ax: usize, sg: f64, s: f64, y: f64) -> (f64, f64) {
    let mut q = [0.0, 0.0];
    q[ax] = sg * A;
    q[1 - ax] = s;
    bold::at(cam, q[0], q[1], y)
}

const SIDES: [(usize, f64); 4] = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)];

impl SubContrabassSaxLook {
    /// Until when the ropes hum at `t`, and for how long a hum lasts.
    fn hum_at(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
        let mut out: Option<(f64, f64)> = None;
        for e in recent(p, self.k, t, 3.0) {
            if e.kind == "fx_hum" {
                out = Some((e.t + e.f(3), e.f(3)));
            }
        }
        out.filter(|o| t < o.0)
    }

    /// The looks' marks on the floor.
    pub(super) fn vis_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let lk = self.looks;
        if lk.iter().all(|l| *l == 0) {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let (me, th) = (c.fs[k].p, c.fs[k].th);
        let beat = p.show.grid.beat;
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" if lk[0] > 0 => front_canvas(ic, c, e, age, lk[0]),
                "timber" if lk[1] > 0 => timber_canvas(ic, c, e, age, lk[1]),
                "fx_step" if e.f(6) <= 1.4 && lk[2] > 0 => step_canvas(ic, c, e, age, lk[2]),
                "fx_step" if e.f(6) > 1.4 && lk[5] > 0 => self.stomp_canvas(ic, c, e, age, lk[5]),
                "far" if lk[4] > 0 => self.far_canvas(ic, c, e, age, me, lk[4], beat),
                "record" if lk[5] > 0 => self.record_canvas(ic, c, e, age, me, lk[5], beat),
                _ => {}
            }
        }
        // TIMBER: where it is about to fall
        if lk[1] > 0
            && let Some(fl) = self.fall(p, t, me, th)
            && fl.landed.is_none()
        {
            let u = dir(fl.aim);
            let b = [fl.foot[0] + u[0] * fl.len, fl.foot[1] + u[1] * fl.len];
            let kk = if fl.locked {
                1.0
            } else {
                0.5 * (fl.show / fl.len.max(1e-6))
            };
            floor::lane(ic, c, fl.foot, b, fl.half, DARKEN, 0.9 * kk);
            match lk[1] {
                2 => floor::lane(ic, c, fl.foot, b, fl.half * 0.7, WARM, 0.8 * kk),
                3 => {
                    let flick = 0.7 + 0.3 * dmath::sin(t * 31.0);
                    floor::lane(ic, c, fl.foot, b, fl.half * 0.7, BLAZE, 0.6 * kk * flick);
                }
                _ => {}
            }
        }
        // the ropes glow red: their heat on the floor's edge
        if lk[3] == 3
            && let Some((until, _)) = self.hum_at(p, t)
        {
            let a = ((until - t) / 0.25).min(1.0);
            for (ax, sg) in SIDES {
                let (mut q0, mut q1) = ([0.0, 0.0], [0.0, 0.0]);
                q0[ax] = sg * (A - 0.08);
                q1[ax] = sg * (A - 0.08);
                q0[1 - ax] = -A;
                q1[1 - ax] = A;
                floor::lane(ic, c, q0, q1, 0.42, BLAZE, 0.75 * a);
            }
        }
        if lk[6] > 1 {
            self.years_canvas(p, ic, c, t, me, th, lk[6]);
        }
    }

    /// The looks' marks over the picture.
    pub(super) fn vis_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let lk = self.looks;
        if lk.iter().all(|l| *l == 0) {
            return;
        }
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let (pos, th) = (f.fs[k].p, f.fs[k].th);
        let beat = p.show.grid.beat;
        // 164 YEARS as an old film tints the whole picture, so it goes first and everything else is drawn on it
        if lk[6] > 0 {
            self.years_ink(p, img, f, drawn, lk[6]);
        }
        let mut record: Option<&Event> = None;
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" if lk[0] > 0 => front_ink(img, cam, e, age, lk[0], t),
                "timber" if lk[1] > 0 => timber_land_ink(img, cam, e, age, lk[1], drawn, t),
                "fx_step" if e.f(6) <= 1.4 && lk[2] > 0 => step_ink(img, cam, e, age, lk[2], drawn),
                "fx_step" if e.f(6) > 1.4 && lk[5] > 0 => self.stomp_ink(img, cam, e, age, lk[5], drawn),
                "hum_hit" if lk[3] > 0 && age < 0.35 => hum_hit_ink(img, cam, e, age, lk[3], foe, t),
                "far" if lk[4] > 0 => self.far_ink(img, f, e, age, lk[4], beat, drawn),
                "record" => record = Some(e),
                _ => {}
            }
        }
        if lk[1] > 0
            && let Some(fl) = self.fall(p, t, pos, th)
        {
            timber_live_ink(img, cam, &fl, lk[1], t);
        }
        if lk[3] > 0
            && let Some((until, secs)) = self.hum_at(p, t)
        {
            let a = ((until - t) / 0.25).min(1.0);
            hum_ink(img, cam, t, a, 1.0 - (until - t) / secs.max(1e-6), lk[3]);
        }
        if let (Some(e), Some(d)) = (record, me)
            && lk[5] > 0
        {
            self.record_ink(p, img, e, t, d, lk[5]);
        }
    }
}

// ---- 26 HERTZ

fn front_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64, look: u8) {
    let (x, z, ang, half, speed, reach) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
    let r = 0.15 + speed * age;
    if r >= reach {
        return;
    }
    let fade = 1.0 - (r / reach) * (r / reach);
    let trail: &[(f64, f64)] = match look {
        1 => &[(0.3, 1.5)],
        2 => &[(0.0, 1.3)],
        _ => &[(0.35, 1.6), (0.9, 0.8)],
    };
    for &(back, k) in trail {
        if r > back + 0.2 {
            floor::sector(ic, c, Family::Quake, x, z, r - back, fade, c.t, DARKEN, k, ang, half);
        }
    }
}

fn front_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, look: u8, t: f64) {
    let (x, z, ang, half, speed, reach) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
    let r = 0.15 + speed * age;
    if r >= reach {
        return;
    }
    let u = r / reach;
    let al = 1.0 - u * u * u;
    let seed = (e.t * 1000.0) as u64;
    let arc = |rr: f64, y: f64, trim: f64| {
        runs(
            cam,
            &arc_pts(x, z, rr, ang - half * trim, ang + half * trim, 24),
            y,
            &[],
        )
    };
    match look {
        1 => {
            // BASS DROP: a white wall of air, a gold echo and a dark one behind it, and the floor's grit jumping
            if r > 0.4 {
                for run in arc(r - 0.21, 0.04, 0.96) {
                    px::ink_polyline(img, &run, 4.5 - 1.5 * u, bold::GOLD, al);
                }
            }
            for run in arc(r, 0.07, 1.0) {
                px::ink_polyline(img, &run, 10.0 - 5.0 * u, bold::WHITE, al);
            }
            for j in 0..6u64 {
                let a = ang + half * (2.0 * px::rnd(seed, j) - 1.0);
                let rr = r - 0.1 - 0.35 * px::rnd(seed, j + 20);
                let ph = (age * 3.4 + px::rnd(seed, j + 40)).fract();
                let (wx, wz) = (x + rr * dmath::cos(a), z + rr * dmath::sin(a));
                if rr > 0.4 && inside(wx, wz) {
                    let q = bold::at(cam, wx, wz, 0.45 * dmath::sin(PI * ph) * (1.0 - u));
                    px::ink_disc(img, q, 2.6, if j % 3 == 0 { KEYS } else { LACQUER }, al);
                }
            }
            if age < 0.16 {
                let w = age / 0.16;
                px::ink_ring(
                    img,
                    bold::at(cam, x, z, R),
                    18.0 + 70.0 * w,
                    5.0 * (1.0 - w) + 1.0,
                    bold::WHITE,
                    1.0 - w,
                );
            }
        }
        2 => {
            // EQUALISER: the wave is a row of level bars standing on the floor, jumping as they cross the ring
            let nb = 15u64;
            let slot = (t * 13.0).floor() as u64;
            for run in arc(r, 0.02, 1.0) {
                px::polyline(img, &run, 2.5, LACQUER, 0.85 * al);
            }
            for j in 0..nb {
                let w = (j as f64 + 0.5) / nb as f64;
                let a = ang - half + 2.0 * half * w;
                let (wx, wz) = (x + r * dmath::cos(a), z + r * dmath::sin(a));
                if !inside(wx, wz) {
                    continue;
                }
                let lvl = (0.35 + 0.65 * dmath::sin(PI * w)) * (0.45 + 0.55 * px::rnd(slot.wrapping_add(seed), j));
                let h = (0.22 + 1.2 * lvl) * (1.0 - u * u);
                let wide = (0.12 * bold::px_per_unit(cam, wx, wz, 0.0)).max(3.5);
                let (p0, p1) = (bold::at(cam, wx, wz, 0.02), bold::at(cam, wx, wz, h));
                px::ink_line(img, p0, p1, wide, KEYS, al);
                px::line(
                    img,
                    bold::at(cam, wx, wz, h * 0.7),
                    p1,
                    (wide - 2.0).max(1.5),
                    bold::WHITE,
                    al,
                );
                let pk = bold::at(cam, wx, wz, h + 0.14);
                px::ink_line(
                    img,
                    (pk.0 - wide * 0.5, pk.1),
                    (pk.0 + wide * 0.5, pk.1),
                    2.0,
                    bold::GOLD,
                    al,
                );
            }
        }
        _ => {
            // BLACK TIDE: a wave of black lacquer with a gold crest that leaves the floor wet behind it
            if r > 0.5 {
                for run in arc(r - 0.32, 0.03, 0.95) {
                    px::polyline(img, &run, 5.0, LACQUER, 0.8 * al);
                }
            }
            for run in arc(r, 0.06, 1.0) {
                px::ink_polyline(img, &run, 15.0 - 8.0 * u, LACQUER, al);
            }
            for run in arc(r + 0.09, 0.2, 0.98) {
                px::polyline(img, &run, 3.5 - 1.5 * u, bold::GOLD, al);
            }
            for j in 0..9u64 {
                let a = ang + half * 0.95 * (2.0 * px::rnd(seed, j) - 1.0);
                let ph = (age * 3.6 + px::rnd(seed, j + 40)).fract();
                let rr = r + 0.15 + 0.3 * ph;
                let (wx, wz) = (x + rr * dmath::cos(a), z + rr * dmath::sin(a));
                if inside(wx, wz) {
                    let q = bold::at(cam, wx, wz, 0.12 + 0.35 * dmath::sin(PI * ph));
                    px::ink_disc(img, q, 2.8 - 1.2 * ph, bold::GOLD, al);
                }
            }
        }
    }
}

// ---- TIMBER

fn timber_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64, look: u8) {
    let (x, z, ang, len) = (e.f(3), e.f(4), e.f(5), e.f(6));
    let u = dir(ang);
    let b = [x + u[0] * len, z + u[1] * len];
    match look {
        1 if age < 1.8 => {
            floor::lane(ic, c, [x, z], b, 0.78, DARKEN, 0.95 * (1.0 - age / 1.8));
            for lag in [0.0, 0.1, 0.2] {
                let w = (age - lag) / 0.5;
                if (0.0..1.0).contains(&w) {
                    let rr = 0.4 + 2.0 * bold::ease_out(w);
                    floor::band(ic, c, Family::Quake, b[0], b[1], rr, 1.0 - w, c.t, DARKEN, 1.2);
                }
            }
        }
        2 if age < 0.6 => {
            let w = age / 0.6;
            floor::lane(ic, c, [x, z], b, 0.8, DARKEN, 0.9 * (1.0 - w));
            floor::lane(ic, c, [x, z], b, 0.55, WARM, 1.5 * (1.0 - w));
            floor::band(
                ic,
                c,
                Family::Brass,
                b[0],
                b[1],
                0.3 + 2.2 * bold::ease_out(w),
                1.0 - w,
                c.t,
                WARM,
                1.6,
            );
        }
        3 if age < 2.6 => {
            floor::lane(ic, c, [x, z], b, 0.7, DARKEN, 0.95 * (1.0 - age / 2.6));
            if age < 1.2 {
                let flick = 0.7 + 0.3 * dmath::sin(c.t * 33.0);
                floor::lane(ic, c, [x, z], b, 0.5, BLAZE, 1.1 * (1.0 - age / 1.2) * flick);
            }
        }
        _ => {}
    }
}

/// TIMBER while it rises, falls and lies: the warning on the floor, what trails the falling horn, and the horn.
fn timber_live_ink(img: &mut Pic, cam: &Cam, fl: &Fall, look: u8, t: f64) {
    let u = dir(fl.aim);
    let n = [-u[1], u[0]];
    let wide = if fl.big { 0.52 } else { 0.42 };
    let q = |s: f64, w: f64| {
        bold::at(
            cam,
            fl.foot[0] + u[0] * s + n[0] * w * fl.half,
            fl.foot[1] + u[1] * s + n[1] * w * fl.half,
            0.04,
        )
    };
    let y0 = R * 0.9;
    if fl.landed.is_none() {
        let blink = dmath::sin(fl.to_land * 14.0) > 0.0;
        match look {
            1 => {
                // DEMOLITION: black and yellow hazard tape round the lane, crawling once it is locked
                let nd = (fl.len / 0.28).ceil().max(2.0) as usize;
                let crawl = if fl.locked { (t * 7.0) as usize } else { 0 };
                for i in 0..nd {
                    let (s0, s1) = (
                        0.2 + (fl.len - 0.2) * i as f64 / nd as f64,
                        0.2 + (fl.len - 0.2) * (i + 1) as f64 / nd as f64,
                    );
                    let col = if (i + crawl) % 2 == 0 { bold::GOLD } else { LACQUER };
                    for w in [-1.0, 1.0] {
                        px::ink_line(img, q(s0, w), q(s1, w), 4.5, col, 1.0);
                    }
                }
                px::ink_line(img, q(fl.len, -1.0), q(fl.len, 1.0), 4.5, bold::GOLD, 1.0);
                if fl.locked && blink {
                    px::ink_cross(img, q(fl.len * 0.6, 0.0), 10.0, 3.5, RED, 1.0);
                }
            }
            2 => {
                // GOLDEN SWEEP: a gold frame with arrows running down the lane
                let col = if fl.locked && blink { bold::WHITE } else { bold::GOLD };
                let quad = [q(0.2, -1.0), q(fl.len, -1.0), q(fl.len, 1.0), q(0.2, 1.0), q(0.2, -1.0)];
                px::ink_polyline(img, &quad, 3.5, col, 1.0);
                let run = if fl.locked { 2.6 } else { 1.0 };
                for i in 0..3 {
                    let s = 0.4 + ((t * run + f64::from(i) / 3.0).fract()) * (fl.len - 0.5);
                    px::ink_polyline(
                        img,
                        &[q(s - 0.2, -0.62), q(s, 0.0), q(s - 0.2, 0.62)],
                        3.5,
                        bold::GOLD,
                        1.0,
                    );
                }
            }
            _ => {
                // METEOR: the lane's edge burns
                let col = if fl.locked && blink { EMBER } else { FIRE };
                let quad = [q(0.2, -1.0), q(fl.len, -1.0), q(fl.len, 1.0), q(0.2, 1.0), q(0.2, -1.0)];
                px::ink_polyline(img, &quad, 3.5, col, 1.0);
                if fl.locked {
                    for i in 0..8 {
                        let s = 0.3 + (fl.len - 0.4) * f64::from(i) / 7.0;
                        let w = if i % 2 == 0 { -1.0 } else { 1.0 };
                        flame(img, q(s, w), 12.0, 8.0, f64::from(i), t);
                    }
                }
            }
        }
        if fl.tilt > 0.1 {
            let frac = fl.tilt / (PI / 2.0);
            match look {
                1 => {
                    // it is heavy: two ghosts of where it just was
                    for (back, al) in [(0.48, 0.2), (0.32, 0.34), (0.16, 0.5)] {
                        if fl.tilt - back > 0.0 {
                            tower(img, cam, fl.base, u, fl.tilt - back, fl.show, y0, wide, al);
                        }
                    }
                }
                2 => {
                    // the fan of gold its top sweeps through
                    let mut fan = vec![tower_pt(cam, fl.base, u, 0.0, 0.0, y0)];
                    let mut edge = Vec::new();
                    for i in 0..=8 {
                        let th = fl.tilt * f64::from(i) / 8.0;
                        let tip = tower_pt(cam, fl.base, u, th, fl.len, y0);
                        fan.push(tip);
                        edge.push(tip);
                    }
                    px::poly(img, &fan, bold::GOLD, 0.42);
                    px::ink_polyline(img, &edge, 3.5, bold::GOLD, 1.0);
                    for i in 1..4 {
                        let th = fl.tilt * f64::from(i) / 4.0;
                        px::line(
                            img,
                            fan[0],
                            tower_pt(cam, fl.base, u, th, fl.len, y0),
                            1.5,
                            bold::WHITE,
                            0.55,
                        );
                    }
                }
                _ => {
                    // it burns as it comes down
                    for j in 1..=7 {
                        let s = fl.len * f64::from(j) / 7.2;
                        let c = tower_pt(cam, fl.base, u, fl.tilt, s, y0);
                        let h = (16.0 + 30.0 * frac) * (0.7 + 0.3 * px::rnd(j as u64, (t * 15.0) as u64));
                        flame(img, c, h, h * 0.55, f64::from(j), t);
                    }
                }
            }
        }
    }
    tower(img, cam, fl.base, u, fl.tilt, fl.show, y0, wide, 1.0);
    if look == 3 && fl.landed.is_none() && fl.tilt > 0.1 {
        let tip = tower_pt(cam, fl.base, u, fl.tilt, fl.len, y0);
        px::ink_star(img, tip, 13.0, 5.0, 8, t * 9.0, EMBER, 1.0);
    }
}

/// TIMBER's landing.
fn timber_land_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, look: u8, drawn: &[DrawnBall], t: f64) {
    let (x, z, ang, len, hit) = (e.f(3), e.f(4), e.f(5), e.f(6), e.i(7) == 1);
    let u = dir(ang);
    let n = [-u[1], u[0]];
    let seed = (e.t * 1000.0) as u64;
    let w_at = |s: f64, w: f64| [x + u[0] * s + n[0] * w, z + u[1] * s + n[1] * w];
    let tip = bold::at(cam, x + u[0] * len, z + u[1] * len, 0.2);
    match look {
        1 if age < 1.8 => {
            // DEMOLITION: the floor cracks out from the lane, and dust rolls off both sides
            let al = 1.0 - age / 1.8;
            for j in 0..9u64 {
                let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                let from = w_at(len * (0.08 + 0.105 * j as f64), side * 0.6);
                let a = ang + side * (PI / 2.0 + 0.9 * (px::rnd(seed, j) - 0.5));
                let grow = (age / 0.12).min(1.0);
                let pts = jag(from, a, (0.8 + 0.9 * px::rnd(seed, j + 30)) * grow, seed + j);
                for run in runs(cam, &pts, 0.02, drawn) {
                    px::polyline(img, &run, 4.5, LACQUER, al);
                }
            }
            if age < 0.9 {
                let w = age / 0.9;
                for j in 0..12u64 {
                    let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                    let s = len * (0.05 + 0.085 * j as f64);
                    let q = w_at(s, side * (0.55 + 0.75 * bold::ease_out(w)));
                    if inside(q[0], q[1]) {
                        let at = bold::at(cam, q[0], q[1], 0.12 + 0.35 * w);
                        let r = (0.2 + 0.36 * w) * bold::px_per_unit(cam, q[0], q[1], 0.1);
                        puff(img, at, r * (0.8 + 0.4 * px::rnd(seed, j + 60)), 1.0 - w);
                    }
                }
            }
            if age < 0.5 {
                for i in 0..5 {
                    let q = w_at(len * (0.15 + 0.2 * f64::from(i)), 0.0);
                    px::chips(
                        img,
                        bold::at(cam, q[0], q[1], 0.1),
                        age,
                        0.5,
                        7,
                        56.0,
                        seed + i as u64,
                        LACQUER,
                    );
                }
                px::chips(img, tip, age, 0.5, 12, 80.0, seed + 9, KEYS);
            }
            if age < 0.2 {
                let size = if hit { 34.0 } else { 20.0 };
                px::ink_star(img, tip, size + 160.0 * age, 12.0, 10, e.t * 7.0, bold::WHITE, 1.0);
            }
        }
        2 if age < 0.9 => {
            // GOLDEN SWEEP: two lines of gold leave the lane sideways, and its keys ring off as notes
            if age < 0.4 {
                let w = age / 0.4;
                for side in [-1.0, 1.0] {
                    let off = side * (0.6 + 2.0 * bold::ease_out(w));
                    let pts: Vec<[f64; 2]> = (0..=10)
                        .map(|i| w_at(0.1 + (len - 0.1) * f64::from(i) / 10.0, off))
                        .collect();
                    for run in runs(cam, &pts, 0.04, &[]) {
                        px::ink_polyline(img, &run, 6.0 * (1.0 - w) + 1.0, bold::GOLD, 1.0 - w * w);
                    }
                }
            }
            let w = age / 0.9;
            for j in 0..9u64 {
                let q = w_at(len * (0.1 + 0.1 * j as f64), 0.5 * (px::rnd(seed, j) - 0.5));
                let rise = bold::at(cam, q[0], q[1], 0.3 + 1.7 * bold::ease_out(w));
                let sway = 7.0 * dmath::sin(t * 9.0 + j as f64);
                let c = (rise.0 + sway, rise.1);
                if j % 2 == 0 {
                    let al = 1.0 - w;
                    px::ink_line(img, (c.0 + 6.0, c.1), (c.0 + 6.0, c.1 - 24.0), 3.0, bold::GOLD, al);
                    px::ink_line(
                        img,
                        (c.0 + 6.0, c.1 - 24.0),
                        (c.0 + 15.0, c.1 - 17.0),
                        3.0,
                        bold::GOLD,
                        al,
                    );
                    px::ink_disc(img, c, 7.0, bold::GOLD, al);
                } else {
                    px::glint(img, c, 7.0 * (1.0 - w) + 2.0, bold::GOLD, 1.0 - w);
                }
            }
            if age < 0.5 {
                px::chips(img, tip, age, 0.5, 14, 80.0, seed + 9, KEYS);
            }
            if age < 0.25 {
                let size = if hit { 34.0 } else { 20.0 };
                px::ink_star(img, tip, size + 140.0 * age, 12.0, 12, e.t * 7.0, bold::GOLD, 1.0);
            }
        }
        3 if age < 1.2 => {
            // METEOR: the lane stands in flames while the horn lies in it, and embers climb out of it
            let w = age / 1.2;
            let slot = (t * 14.0) as u64;
            for j in 0..11u64 {
                let side = if j % 2 == 0 { 0.38 } else { -0.38 };
                let q = w_at(len * (0.05 + 0.09 * j as f64), side);
                if inside(q[0], q[1]) {
                    let ppu = bold::px_per_unit(cam, q[0], q[1], 0.0);
                    let h = (0.55 + 0.5 * px::rnd(slot, j)) * ppu * (1.0 - w * w);
                    flame(img, bold::at(cam, q[0], q[1], 0.05), h, h * 0.5, j as f64, t);
                }
            }
            for j in 0..16u64 {
                let q = w_at(len * px::rnd(seed, j), 0.9 * (px::rnd(seed, j + 20) - 0.5));
                let up = (age * 1.4 + px::rnd(seed, j + 40)) % 1.5;
                if inside(q[0], q[1]) {
                    px::disc(
                        img,
                        bold::at(cam, q[0], q[1], 0.2 + up),
                        2.2,
                        EMBER,
                        (1.0 - up / 1.5) * (1.0 - w),
                    );
                }
            }
            if age < 0.22 {
                let size = if hit { 34.0 } else { 20.0 };
                px::ink_star(img, tip, size + 150.0 * age, 12.0, 10, e.t * 7.0, EMBER, 1.0);
            }
            if age < 0.5 {
                px::chips(img, tip, age, 0.5, 12, 80.0, seed + 9, FIRE);
            }
        }
        _ => {}
    }
}

// ---- the footfalls

fn step_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64, look: u8) {
    let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
    match look {
        1 if age < 3.0 => floor::shade(ic, c, x, z, 0.46, 0.8 * (1.0 - age / 3.0)),
        2 if age < 0.4 => {
            let u = age / 0.4;
            floor::band(
                ic,
                c,
                Family::Quake,
                x,
                z,
                reach * (0.35 + 0.65 * bold::ease_out(u)),
                1.0 - u,
                c.t,
                DARKEN,
                1.2,
            );
            floor::shade(ic, c, x, z, 0.5, 0.5 * (1.0 - u));
        }
        3 if age < 0.62 => {
            // DANCE FLOOR: the tile it stepped on lights, then the squares round it, ring by ring
            for (tx, tz, ring, gold) in tiles(x, z) {
                let w = (age - 0.07 * f64::from(ring)) / 0.42;
                if (0.0..1.0).contains(&w) {
                    let k = (1.0 - w * w) * (1.0 - 0.18 * f64::from(ring));
                    if gold {
                        tile(ic, c, tx, tz, TILE * 0.46, 1.0 - 0.8 * k, [1.5 * k, 1.05 * k, 0.12 * k]);
                    } else {
                        tile(ic, c, tx, tz, TILE * 0.46, 1.0 - 0.72 * k, [0.5 * k, 0.0, 0.42 * k]);
                    }
                }
            }
        }
        _ => {}
    }
}

fn step_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, look: u8, drawn: &[DrawnBall]) {
    let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
    let seed = (e.t * 1000.0) as u64;
    match look {
        1 if age < 3.0 => {
            // CRATERS: every step leaves a dent with cracks round it
            let al = 1.0 - age / 3.0;
            for j in 0..6u64 {
                let a = j as f64 * TAU / 6.0 + px::rnd(seed, j);
                let from = [x + 0.26 * dmath::cos(a), z + 0.26 * dmath::sin(a)];
                let pts = jag(
                    from,
                    a,
                    (0.3 + 0.35 * px::rnd(seed, j + 9)) * (age / 0.1).min(1.0),
                    seed + j,
                );
                for run in runs(cam, &pts, 0.02, drawn) {
                    px::polyline(img, &run, 2.5, LACQUER, al);
                }
            }
            if age < 0.4 {
                let w = age / 0.4;
                for j in 0..7u64 {
                    let a = j as f64 * TAU / 7.0 + 0.4;
                    let rr = 0.4 + 0.5 * bold::ease_out(w);
                    let q = [x + rr * dmath::cos(a), z + rr * dmath::sin(a)];
                    let at = bold::at(cam, q[0], q[1], 0.08 + 0.2 * w);
                    if inside(q[0], q[1]) && !on_ball(drawn, at, 0.9) {
                        puff(
                            img,
                            at,
                            (0.09 + 0.13 * w) * bold::px_per_unit(cam, q[0], q[1], 0.0),
                            1.0 - w,
                        );
                    }
                }
            }
        }
        2 if age < 0.45 => {
            // SHOCK RINGS: two gold rings off the foot, and the floor's grit hops
            let w = age / 0.45;
            for (lag, wd) in [(0.0, 4.5), (0.09, 3.0)] {
                let ww = (age - lag) / 0.36;
                if (0.0..1.0).contains(&ww) {
                    let rr = reach * (0.3 + 1.0 * bold::ease_out(ww));
                    for run in runs(cam, &arc_pts(x, z, rr, 0.0, TAU, 44), 0.03, drawn) {
                        px::ink_polyline(img, &run, wd * (1.0 - ww) + 0.8, bold::GOLD, 1.0 - ww * ww);
                    }
                }
            }
            for j in 0..9u64 {
                let a = j as f64 * TAU / 9.0 + px::rnd(seed, j);
                let rr = 0.75 + 0.45 * px::rnd(seed, j + 9);
                let q = [x + rr * dmath::cos(a), z + rr * dmath::sin(a)];
                if inside(q[0], q[1]) {
                    let at = bold::at(cam, q[0], q[1], 0.5 * dmath::sin(PI * w));
                    px::ink_disc(img, at, 2.6, if j % 2 == 0 { LACQUER } else { KEYS }, 1.0 - w * w);
                }
            }
        }
        3 if age < 0.62 => {
            // DANCE FLOOR: each lit square's bright edge, and a sparkle off the gold ones
            for (tx, tz, ring, gold) in tiles(x, z) {
                let w = (age - 0.07 * f64::from(ring)) / 0.42;
                if !(0.0..1.0).contains(&w) {
                    continue;
                }
                let h = TILE * 0.46;
                let corners = [
                    [tx - h, tz - h],
                    [tx + h, tz - h],
                    [tx + h, tz + h],
                    [tx - h, tz + h],
                    [tx - h, tz - h],
                ];
                let col = if gold { bold::GOLD } else { [255.0, 90.0, 200.0] };
                for run in runs(cam, &corners, 0.03, drawn) {
                    px::polyline(img, &run, if gold { 2.5 } else { 1.8 }, col, 1.0 - w * w);
                }
                if gold && w < 0.5 {
                    let at = bold::at(cam, tx, tz, 0.1 + 0.9 * w);
                    if !on_ball(drawn, at, 1.0) {
                        px::glint(img, at, 7.0 * (1.0 - w) + 2.0, bold::WHITE, 1.0 - w * 2.0);
                    }
                }
            }
        }
        _ => {}
    }
}

// ---- the ropes hum

fn hum_ink(img: &mut Pic, cam: &Cam, t: f64, a: f64, w: f64, look: u8) {
    let slot = (t * 15.0).floor() as u64;
    for (idx, (ax, sg)) in SIDES.into_iter().enumerate() {
        match look {
            1 => {
                // PLUCKED STRINGS: each rope is a string in a standing wave, with its still points marked
                for (y, amp0) in [(ROPE_Y[1], 0.2), (ROPE_Y[2], 0.12)] {
                    let amp = amp0 * (1.0 - 0.55 * w) * a;
                    let wave = |sign: f64| -> Vec<(f64, f64)> {
                        (0..=42)
                            .map(|i| {
                                let s = -A + 2.0 * A * f64::from(i) / 42.0;
                                let env = dmath::sin(1.5 * PI * (s + A) / A).abs();
                                rope_pt(cam, ax, sg, s, y + sign * amp * env)
                            })
                            .collect()
                    };
                    px::ink_polyline(img, &wave(1.0), 2.5, bold::GOLD, a);
                    px::ink_polyline(img, &wave(-1.0), 2.5, bold::GOLD, a);
                    px::polyline(img, &wave(dmath::sin(t * 60.0)), 1.5, bold::WHITE, 0.8 * a);
                    for node in [1.0, 2.0] {
                        let s = -A + 2.0 * A * node / 3.0;
                        px::ink_disc(img, rope_pt(cam, ax, sg, s, y), 3.5, bold::GOLD, a);
                    }
                }
            }
            2 => {
                // ELECTRIC FENCE: current runs along the ropes and sparks drop off them
                for (y, sd) in [(ROPE_Y[1], 0u64), (ROPE_Y[2], 7)] {
                    let pts: Vec<(f64, f64)> = (0..=26)
                        .map(|i| {
                            let s = -A + 2.0 * A * f64::from(i) / 26.0;
                            let j = 0.11 * (2.0 * px::rnd(slot * 31 + idx as u64 * 5 + sd, i as u64) - 1.0);
                            rope_pt(cam, ax, sg, s, y + j)
                        })
                        .collect();
                    px::ink_polyline(img, &pts, 3.0, bold::GOLD, a);
                    px::polyline(img, &pts, 1.3, bold::WHITE, a);
                }
                for j in 0..3u64 {
                    let s = A * (2.0 * px::rnd(idx as u64 * 11 + j, 3) - 1.0);
                    let drop = (t * 2.2 + px::rnd(idx as u64 * 11 + j, 5)).fract();
                    px::glint(
                        img,
                        rope_pt(cam, ax, sg, s, ROPE_Y[1] * (1.0 - drop)),
                        5.0,
                        bold::WHITE,
                        a * (1.0 - drop),
                    );
                }
            }
            _ => {
                // RED HOT: the ropes glow like a heater's wire, and the air over them shimmers
                for y in ROPE_Y {
                    let pts = [rope_pt(cam, ax, sg, -A, y), rope_pt(cam, ax, sg, A, y)];
                    px::polyline(img, &pts, 5.5, HOT, 0.9 * a);
                    px::polyline(img, &pts, 2.8, EMBER, a);
                    px::polyline(
                        img,
                        &pts,
                        1.0,
                        bold::WHITE,
                        a * (0.5 + 0.5 * dmath::sin(t * 30.0).abs()),
                    );
                }
                for j in 0..5u64 {
                    let s = A * (2.0 * px::rnd(idx as u64 * 13 + j, 1) - 1.0) * 0.92;
                    let rise = (t * 0.9 + px::rnd(idx as u64 * 13 + j, 2)).fract();
                    let line: Vec<(f64, f64)> = (0..=4)
                        .map(|i| {
                            let y = ROPE_Y[2] + 0.1 + 0.5 * rise + 0.07 * f64::from(i);
                            let q = rope_pt(cam, ax, sg, s, y);
                            (q.0 + 2.5 * dmath::sin(t * 14.0 + f64::from(i) * 1.7 + j as f64), q.1)
                        })
                        .collect();
                    px::polyline(img, &line, 1.5, bold::WHITE, 0.6 * (1.0 - rise) * a);
                }
            }
        }
    }
    if look == 2 {
        for (i, (sx, sz)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            let q = bold::at(cam, sx * POST, sz * POST, POST_H);
            px::glint(img, q, 5.0 + 6.0 * px::rnd(slot, i as u64), bold::WHITE, a);
        }
    }
}

fn hum_hit_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, look: u8, foe: Option<&DrawnBall>, t: f64) {
    let (x, z) = (e.f(3), e.f(4));
    let (ax, sg, s) = if x.abs() > z.abs() {
        (0, x.signum(), z)
    } else {
        (1, z.signum(), x)
    };
    let w = age / 0.35;
    let seed = (e.t * 1000.0) as u64;
    let at_rope = rope_pt(cam, ax, sg, s, ROPE_Y[1]);
    let body = foe.map_or(at_rope, |o| o.s);
    match look {
        1 => {
            // the string snaps back at whoever leant on it
            let push = 0.7 * (1.0 - w) * dmath::cos(w * 9.0);
            let pts: Vec<(f64, f64)> = (-8..=8)
                .map(|i| {
                    let ds = f64::from(i) / 8.0;
                    let mut q = [0.0, 0.0];
                    q[ax] = sg * (A - push * (1.0 - ds.abs()));
                    q[1 - ax] = (s + ds * 1.1).clamp(-A, A);
                    bold::at(cam, q[0], q[1], ROPE_Y[1])
                })
                .collect();
            px::ink_polyline(img, &pts, 4.5, bold::WHITE, 1.0 - w * w);
            px::ink_star(img, at_rope, 14.0 + 50.0 * age, 5.0, 8, e.t * 3.0, bold::GOLD, 1.0 - w);
            for j in 0..3 {
                let c = (
                    body.0 + 16.0 * (f64::from(j) - 1.0),
                    body.1 - 20.0 - 46.0 * w - 6.0 * f64::from(j),
                );
                px::note(img, c, bold::GOLD, 1.0 - w);
            }
        }
        2 => {
            // the fence earths itself through the enemy
            let slot = (t * 20.0) as u64;
            bolt(img, at_rope, body, seed + slot, 13.0, 5.0, bold::GOLD, 1.0 - w * w);
            if let Some(o) = foe {
                px::ink_ring(
                    img,
                    o.s,
                    o.rp * (1.08 + 0.25 * w),
                    4.0 * (1.0 - w) + 1.0,
                    bold::WHITE,
                    1.0 - w,
                );
                for j in 0..3u64 {
                    let a = px::rnd(seed + slot, j) * TAU;
                    let tip = (o.s.0 + o.rp * 1.7 * dmath::cos(a), o.s.1 + o.rp * 1.7 * dmath::sin(a));
                    let from = (o.s.0 + o.rp * dmath::cos(a), o.s.1 + o.rp * dmath::sin(a));
                    bolt(img, from, tip, seed + slot + j, 5.0, 2.5, bold::GOLD, 1.0 - w);
                }
            }
            px::chips(img, at_rope, age, 0.35, 9, 44.0, seed, bold::WHITE);
        }
        _ => {
            // it sizzles
            px::ink_star(img, at_rope, 13.0 + 44.0 * age, 5.0, 8, e.t * 3.0, FIRE, 1.0 - w);
            for j in 0..5 {
                let c = (
                    body.0 + 11.0 * (f64::from(j) - 2.0) + 4.0 * dmath::sin(t * 12.0 + f64::from(j)),
                    body.1 - 14.0 - 60.0 * w - 5.0 * f64::from(j),
                );
                puff(img, c, 5.0 + 7.0 * w, 1.0 - w);
            }
            px::chips(img, at_rope, age, 0.35, 9, 40.0, seed, EMBER);
        }
    }
}
