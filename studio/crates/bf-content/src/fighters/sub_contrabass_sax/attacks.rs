//! SUB-CONTRABASS SAX's main attacks in the picture (the looks Aedan picked on Dec 9, 2026): 26 HERTZ is the
//! BLACK TIDE, TIMBER a DEMOLITION, the giant steps throw SHOCK RINGS and the humming ropes glow RED HOT. All of
//! it is drawn from the events of `bf_sim::brain::subsax`; `specials.rs` has the three specials.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R, ROPE_Y};

use super::look::{KEYS, LACQUER, SubContrabassSaxLook};
use super::shared::{DARKEN, Fall, RED, dir, recent, tower, world_arc};

/// Fire, the yellow of its heart, dust, and a wire glowing red.
pub(super) const FIRE: V3 = [255.0, 112.0, 36.0];
const EMBER: V3 = [255.0, 214.0, 84.0];
const DUST: V3 = [228.0, 210.0, 186.0];
const HOT: V3 = [255.0, 66.0, 40.0];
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

/// A puff of dust.
pub(super) fn puff(img: &mut Pic, c: (f64, f64), r: f64, a: f64) {
    if r < 1.0 || a <= 0.0 {
        return;
    }
    px::disc(img, c, r + 2.0, [70.0, 58.0, 66.0], a * 0.8);
    px::disc(img, c, r, DUST, a);
    px::disc(img, (c.0 - r * 0.25, c.1 - r * 0.25), r * 0.55, bold::WHITE, a * 0.7);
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

    /// TIMBER before it lands: the lane it is about to fall in, dark on the floor.
    pub(super) fn timber_lane(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        let (me, th) = (c.fs[self.k].p, c.fs[self.k].th);
        if let Some(fl) = self.fall(p, t, me, th)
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
        }
    }

    /// The ropes glow red while they hum: their heat on the floor's edge.
    pub(super) fn hum_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        if let Some((until, _)) = self.hum_at(p, t) {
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
    }

    /// The ropes while they hum.
    pub(super) fn hum_now(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64) {
        if let Some((until, _)) = self.hum_at(p, t) {
            hum_ink(img, cam, t, ((until - t) / 0.25).min(1.0));
        }
    }
}

// ---- 26 HERTZ, the black tide

/// The bell's cone while it creeps: two edges and the breath going in.
pub(super) fn aim_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, mouth: [f64; 2], th: f64, beat: f64) {
    let (half, secs, n) = (e.f(6), e.f(7), e.i(8));
    let hold = secs + (n - 1).max(0) as f64 * 0.5 * beat;
    if age < hold {
        let u = (age / secs.max(1e-6)).min(1.0);
        let a = if age < secs { 0.35 + 0.65 * u } else { 0.5 };
        let reach = 1.2 + 2.4 * bold::ease_out(u);
        for sg in [-1.0, 1.0] {
            let d = dir(th + sg * half);
            let q0 = bold::at(cam, mouth[0] + d[0] * 0.15, mouth[1] + d[1] * 0.15, 0.05);
            let q1 = bold::at(cam, mouth[0] + d[0] * reach, mouth[1] + d[1] * reach, 0.05);
            px::ink_line(img, q0, q1, 2.5, bold::GOLD, a);
        }
        if age < secs {
            for i in 0..3 {
                let r = 1.5 - ((age * 2.4 + f64::from(i) * 0.45) % 1.35);
                let arc = world_arc(cam, mouth[0], mouth[1], 0.05, r, th - half * 0.8, th + half * 0.8, 10);
                px::polyline(img, &arc, 1.5, bold::WHITE, 0.7 * u);
            }
        }
    }
}

/// A wavefront on the floor: the floor shakes behind it, twice.
pub(super) fn front_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64) {
    let (x, z, ang, half, speed, reach) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
    let r = 0.15 + speed * age;
    if r >= reach {
        return;
    }
    let fade = 1.0 - (r / reach) * (r / reach);
    for (back, k) in [(0.35, 1.6), (0.9, 0.8)] {
        if r > back + 0.2 {
            floor::sector(ic, c, Family::Quake, x, z, r - back, fade, c.t, DARKEN, k, ang, half);
        }
    }
}

/// A wavefront: a wave of black lacquer with a gold crest that leaves the floor wet behind it.
pub(super) fn front_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64) {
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

// ---- TIMBER, a demolition

/// Where it fell: a scorched lane, and the floor jumping round the bell's end.
pub(super) fn timber_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64) {
    let (x, z, ang, len) = (e.f(3), e.f(4), e.f(5), e.f(6));
    let u = dir(ang);
    let b = [x + u[0] * len, z + u[1] * len];
    if age < 1.8 {
        floor::lane(ic, c, [x, z], b, 0.78, DARKEN, 0.95 * (1.0 - age / 1.8));
        for lag in [0.0, 0.1, 0.2] {
            let w = (age - lag) / 0.5;
            if (0.0..1.0).contains(&w) {
                let rr = 0.4 + 2.0 * bold::ease_out(w);
                floor::band(ic, c, Family::Quake, b[0], b[1], rr, 1.0 - w, c.t, DARKEN, 1.2);
            }
        }
    }
}

/// TIMBER while it rises, falls and lies: black and yellow hazard tape round the lane, crawling once it is
/// locked, the ghosts of where the falling horn just was (it is heavy), and the horn.
pub(super) fn timber_live_ink(img: &mut Pic, cam: &Cam, fl: &Fall, t: f64) {
    let u = dir(fl.aim);
    let n = [-u[1], u[0]];
    let wide = 0.42;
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
        if fl.tilt > 0.1 {
            for (back, al) in [(0.48, 0.2), (0.32, 0.34), (0.16, 0.5)] {
                if fl.tilt - back > 0.0 {
                    tower(img, cam, fl.base, u, fl.tilt - back, fl.show, y0, wide, al);
                }
            }
        }
    }
    tower(img, cam, fl.base, u, fl.tilt, fl.show, y0, wide, 1.0);
}

/// TIMBER's landing: the floor cracks out from the lane, and dust rolls off both sides.
pub(super) fn timber_land_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, drawn: &[DrawnBall]) {
    let (x, z, ang, len, hit) = (e.f(3), e.f(4), e.f(5), e.f(6), e.i(7) == 1);
    let u = dir(ang);
    let n = [-u[1], u[0]];
    let seed = (e.t * 1000.0) as u64;
    let w_at = |s: f64, w: f64| [x + u[0] * s + n[0] * w, z + u[1] * s + n[1] * w];
    let tip = bold::at(cam, x + u[0] * len, z + u[1] * len, 0.2);
    if age >= 1.8 {
        return;
    }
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

// ---- the footfalls: shock rings

pub(super) fn step_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64) {
    let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
    if age < 0.4 {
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
}

/// A footfall: two gold rings off the foot, and the floor's grit hops.
pub(super) fn step_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, drawn: &[DrawnBall]) {
    let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
    let seed = (e.t * 1000.0) as u64;
    if age >= 0.45 {
        return;
    }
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

// ---- the ropes hum: red hot

/// The ropes glow like a heater's wire, and the air over them shimmers.
fn hum_ink(img: &mut Pic, cam: &Cam, t: f64, a: f64) {
    for (idx, (ax, sg)) in SIDES.into_iter().enumerate() {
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

/// A rope bites the enemy: it sizzles.
pub(super) fn hum_hit_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, foe: Option<&DrawnBall>, t: f64) {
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
