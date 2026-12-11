//! EUPHONIUM's second form in the bold picture (the engine's `bf_sim::brain::euphonium`, design
//! `docs/studio/2026-12-09-euphonium-rework-design.md`): the looks Aedan picked for each of its attacks, drawn
//! only for a EUPHONIUM whose fight gives it form 2 ([`EuphoniumLook::form2`]). This file holds what the looks
//! share, the shell with its mark and its crater (molten brass) and the point-blank blast (dragon breath);
//! `form2_moves.rs` holds the marching band (full parade) and the big one (the great bell), `form2_switch.rs`
//! the switch (brass tubing) and its bomb.
//!
//! What it reads of the recording: `fx_shell` (how big a salvo's shell is: its landing mark, splash and slug
//! follow it), `fx_crater`, `fx_arc` (the blast out of the bell), `band` / `band_hit` / `fx_band_end`,
//! `switch_call` / `switch` / `switch_off`, `big_one` / `big_boom`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::{BRASS, BRASS_HI, EuphoniumLook, ShellRow, shell_pos};

/// Fire, embers, white heat, soot and iron, as colours and as light.
pub(super) const FIRE: V3 = [255.0, 150.0, 40.0];
pub(super) const EMBER: V3 = [255.0, 84.0, 30.0];
pub(super) const HOT: V3 = [255.0, 250.0, 226.0];
pub(super) const SOOT: V3 = [52.0, 40.0, 48.0];
pub(super) const RED: V3 = [255.0, 70.0, 48.0];
pub(super) const FIRE_L: V3 = [1.7, 0.85, 0.2];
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

/// A flat ring of radius `r` round the ring-frame point `(x, z)` at height `y`, on the screen.
pub(super) fn world_ring(cam: &Cam, x: f64, z: f64, y: f64, r: f64, n: u32) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = f64::from(i) * TAU / f64::from(n);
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

/// A number that stays the same for a spot on the floor.
pub(super) fn spot_seed(x: f64, z: f64) -> u64 {
    ((x * 1000.0).round() as i64 * 7919 + (z * 1000.0).round() as i64 * 104_729).unsigned_abs()
}

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

/// The band on the march at a frame's time: its axis, its way, where the rank is, the lane left open, the
/// marchers' places across, and how old it is.
pub(super) struct Rank {
    pub axis: usize,
    pub way: f64,
    pub pos: f64,
    pub gap: f64,
    pub slots: Vec<f64>,
    pub age: f64,
    /// Where it set off, and how fast it marches.
    pub from: f64,
    pub speed: f64,
}

impl Rank {
    pub(super) fn at(&self, s: f64) -> [f64; 2] {
        let mut q = [0.0, 0.0];
        q[self.axis] = self.pos;
        q[1 - self.axis] = s;
        q
    }
}

/// How much bigger than form 1's slug the big shell is drawn.
const SLUG: f64 = 1.55;

/// How far from the middle a rank shows.
pub(super) fn scene_half() -> f64 {
    2.75
}

impl EuphoniumLook {
    /// Whether this fight's EUPHONIUM is the reworked one: a rework fight that gives it form 2 (the engine's
    /// `brain::euphonium::FORM`).
    pub(super) fn form2_setup(&mut self, p: &PictureCtx, k: usize) {
        let rules = &p.rec.rules;
        let form = match rules.get("forms") {
            Some(Value::List(forms)) => forms.get(k).cloned(),
            _ => None,
        };
        self.form2 = rules.get("rework") == Some(&Value::Int(1)) && form == Some(Value::Int(2));
    }

    /// The size of a salvo's shell (its splash and its style), when the engine sent one.
    pub(super) fn size(&self, salvo: i64) -> Option<(f64, i64)> {
        self.sizes
            .binary_search_by(|s| s.0.cmp(&salvo))
            .ok()
            .map(|i| (self.sizes[i].1, self.sizes[i].2))
    }

    /// A shell's splash: its own, or the roster's for its kind.
    pub(super) fn splash_of(&self, salvo: i64, kind: &str) -> f64 {
        self.size(salvo).map_or_else(|| self.splash(kind), |s| s.0)
    }

    /// The band, if it is on the march at `t`.
    pub(super) fn rank(&self, p: &PictureCtx, t: f64) -> Option<Rank> {
        let mut out = None;
        for e in recent(p, self.k, t, 4.0) {
            match e.kind.as_str() {
                "band" => {
                    let age = t - e.t;
                    out = Some(Rank {
                        axis: e.i(3).clamp(0, 1) as usize,
                        way: e.f(4),
                        pos: e.f(5) + e.f(4) * e.f(6) * age,
                        gap: e.f(7),
                        slots: (8..e.fields.len() + 2).map(|i| e.f(i)).collect(),
                        age,
                        from: e.f(5),
                        speed: e.f(6),
                    });
                }
                "fx_band_end" => out = None,
                _ => {}
            }
        }
        out.filter(|r| r.pos.abs() <= scene_half() + 0.2)
    }

    /// Whether a salvo is the big one.
    pub(super) fn giant(&self, salvo: i64) -> bool {
        self.size(salvo).is_some_and(|s| s.1 == 3)
    }

    /// The second form's marks on the floor.
    pub(super) fn form2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !self.form2 {
            return;
        }
        if super::ev::on() {
            // the try-out looks draw the shell's marks on the floor themselves (`canvas_overlay`)
            self.moves_canvas(p, ic, c);
            self.switch_canvas(p, ic, c);
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let beat = p.show.grid.beat;
        // the marks of the shells in the air
        for sh in self.live_shells(p, t) {
            let s = (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6);
            if self.giant(sh.salvo) || !(0.0..1.0).contains(&s) || sh.ts.is_some_and(|ts| t >= ts) {
                continue;
            }
            let r = self.splash_of(sh.salvo, "mortar");
            let lock = ((t - (sh.t1 - 0.5 * beat)) / 0.08).clamp(0.0, 1.0);
            floor::disc(ic, c, sh.x1, sh.z1, r * 0.95, GOLD_L, 0.2 + 0.2 * s + 0.4 * lock);
        }
        // the landings
        for l in self.lands_within(p, t, 0.6) {
            if self.giant(l.salvo) {
                continue;
            }
            let age = t - l.t;
            let r = self.splash_of(l.salvo, &l.kind);
            let big = if l.hit != 0 { 1.0 } else { 0.7 };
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
        for e in recent(p, k, t, 8.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_crater" => {
                    let (x, z, r, secs) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let left = 1.0 - age / secs.max(1e-6);
                    if left <= 0.0 {
                        continue;
                    }
                    // a pool of molten brass that shines, and shrinks as it sets
                    let grow = bold::ease_out((age / 0.25).min(1.0)) * (left * 4.0).min(1.0);
                    pool(ic, c, x, z, r * grow, t, 0.85, [1.7, 1.35, 0.15], 1.0);
                }
                "fx_arc" => {
                    let (x, z, ang, half, r1) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(8) + 0.5);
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
                _ => {}
            }
        }
        self.moves_canvas(p, ic, c);
        self.switch_canvas(p, ic, c);
    }

    /// The second form's marks over the picture.
    pub(super) fn form2_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !self.form2 {
            return;
        }
        if super::ev::on() {
            // the try-out looks: the band and the switch as merged, then the standard attack their own way
            let t = f.t.min(p.t_ko);
            self.moves_ink(p, img, f, drawn);
            self.switch_ink(p, img, f, drawn);
            self.ev_ink(p, img, f, drawn);
            for sh in self.live_shells(p, t) {
                let s = (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6);
                if self.giant(sh.salvo) && (0.0..1.0).contains(&s) && !sh.ts.is_some_and(|ts| t >= ts) {
                    self.giant_shell(img, f.cam, &sh, t);
                }
            }
            self.switch_bombs(p, img, f, drawn);
            self.big_boom(p, img, f);
            return;
        }
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let beat = p.show.grid.beat;
        let flick = (f.f / 2) as u64;
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        // ---- what lies on the floor: craters, then the marks of the shells in the air
        for e in recent(p, k, t, 8.0).filter(|e| e.kind == "fx_crater") {
            let age = t - e.t;
            let (x, z, r, secs) = (e.f(3), e.f(4), e.f(5), e.f(6));
            let left = 1.0 - age / secs.max(1e-6);
            if left <= 0.0 {
                continue;
            }
            let a = (left * 4.0).min(1.0);
            let seed = spot_seed(x, z);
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
        let shells = self.live_shells(p, t);
        let flying: Vec<(&ShellRow, f64)> = shells
            .iter()
            .filter(|sh| !sh.ts.is_some_and(|ts| t >= ts))
            .map(|sh| (sh, (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6)))
            .filter(|(_, s)| (0.0..1.0).contains(s))
            .collect();
        for (sh, s) in flying.iter().filter(|(sh, _)| !self.giant(sh.salvo)) {
            let r = self.splash_of(sh.salvo, "mortar");
            let (x, z) = (sh.x1, sh.z1);
            let lock = ((t - (sh.t1 - 0.5 * beat)) / 0.08).clamp(0.0, 1.0);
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
        // ---- the bell blast
        for e in recent(p, k, t, 1.0).filter(|e| e.kind == "fx_arc") {
            self.blast_ink(p, img, cam, e, t, flick, foe);
        }
        // ---- the band, the switch, the big one's mark
        self.moves_ink(p, img, f, drawn);
        self.switch_ink(p, img, f, drawn);
        // ---- the landings
        for l in self.lands_within(p, t, 0.6) {
            if self.giant(l.salvo) {
                continue;
            }
            let age = t - l.t;
            let r = self.splash_of(l.salvo, &l.kind);
            let big = if l.hit != 0 { 1.0 } else { 0.7 };
            let seed = (l.t * 1000.0) as u64 + l.j as u64;
            let at = bold::at(cam, l.x, l.z, 0.12);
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
        // ---- the shells in the air
        for (sh, _) in &flying {
            if self.bomb(sh.salvo) {
                continue;
            }
            if self.giant(sh.salvo) {
                self.giant_shell(img, cam, sh, t);
                continue;
            }
            let (x, z, y, _) = shell_pos(sh, t);
            let c = bold::at(cam, x, z, y);
            let rp = (0.17 * bold::px_per_unit(cam, x, z, y)).max(3.2) * SLUG;
            let back = shell_pos(sh, t - 0.03);
            let pb = bold::at(cam, back.0, back.1, back.2);
            let dir = (c.0 - pb.0, c.1 - pb.1);
            let dl = dmath::hypot(dir.0, dir.1).max(1e-6);
            let (ux, uy) = (dir.0 / dl, dir.1 / dl);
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
        self.switch_bombs(p, img, f, drawn);
        // ---- the big one's landing stands over everything
        self.big_boom(p, img, f);
    }

    /// The point-blank blast over the picture.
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
