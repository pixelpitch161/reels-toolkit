//! EUPHONIUM's rework try-outs in the bold picture: what the engine's workbench (`bf_sim::brain::euphonium`)
//! sends, drawn with the Euphonium's own brass so each idea of its page looks as it would in the app. It goes
//! with the workbench once the picks are built.
//!
//! - `fx_shell`: how big a try-out's shell is (its landing mark, boom, crater and slug follow it).
//! - `fx_arc`: the point-blank blast out of the bell.
//! - `fx_crater`: a crater that stays and slows.
//! - `band` / `band_hit` / `fx_band_end`: the rank of marchers and the lane left open.
//! - `order` / `fx_order_end`: the enemy's marching route and the flag it is marched to.
//! - `switch_call` / `switch` / `switch_off`: the Euphonium calls fire on its own feet and changes places.
//! - `mirror` / `mirror_back`: the mirror round the ball, and its answers.
//! - `drill`: fire at will.
//! - `big_one` / `big_boom`: the giant shell's mark and its landing.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::{BRASS, BRASS_HI, EuphoniumLook};

/// How far back the try-outs' events are looked for, in seconds.
const BACK: f64 = 8.0;
/// The dark of a shako and of a flag's pole.
const DARK: V3 = [40.0, 30.0, 44.0];
/// The red of a locked mark.
const RED: V3 = [255.0, 84.0, 56.0];

/// The fighter's events of the last `back` seconds.
fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

/// A flat ring of radius `r` round the ring-frame point `(x, z)` at height `y`, on the screen.
fn world_ring(cam: &Cam, x: f64, z: f64, y: f64, r: f64) -> Vec<(f64, f64)> {
    (0..=40)
        .map(|i| {
            let a = f64::from(i) * TAU / 40.0;
            bold::at(cam, x + r * dmath::cos(a), z + r * dmath::sin(a), y)
        })
        .collect()
}

/// One marcher of the band at `(x, z)`: a brass ball in a tall hat, bobbing on its step.
fn marcher(img: &mut Pic, cam: &Cam, x: f64, z: f64, step: f64, col: V3, gold: V3) {
    let bob = 0.1 * dmath::sin(step * PI).abs();
    let c = bold::at(cam, x, z, 0.36 + bob);
    let rp = 0.36 * bold::px_per_unit(cam, x, z, 0.36);
    px::ink_disc(img, c, rp, col, 1.0);
    px::disc(img, (c.0 - rp * 0.3, c.1 - rp * 0.3), rp * 0.3, BRASS_HI, 0.9);
    let hat = [
        (c.0 - rp * 0.62, c.1 - rp * 0.7),
        (c.0 + rp * 0.62, c.1 - rp * 0.7),
        (c.0 + rp * 0.5, c.1 - rp * 2.0),
        (c.0 - rp * 0.5, c.1 - rp * 2.0),
    ];
    px::ink_poly(img, &hat, DARK, 1.0);
    px::line(
        img,
        (c.0 - rp * 0.56, c.1 - rp * 0.98),
        (c.0 + rp * 0.56, c.1 - rp * 0.98),
        2.0,
        gold,
        1.0,
    );
    px::ink_disc(img, (c.0, c.1 - rp * 2.25), rp * 0.3, gold, 1.0);
}

/// Chevrons marching round a ball, `n` of them, a step on every 8th: under orders.
fn chevrons(img: &mut Pic, p: &PictureCtx, d: &DrawnBall, t: f64, col: V3, size: f64) {
    let grid = (t - p.show.grid.t_fight) / (p.show.grid.beat / 2.0);
    let (step, into) = (grid.floor(), grid.fract());
    let hop = (1.0 - into / 0.3).max(0.0);
    for i in 0..4 {
        let a = (step + bold::ease_out(into / 0.3) - 1.0) * TAU / 8.0 + f64::from(i) * TAU / 4.0;
        let (ca, sa) = (dmath::cos(a), dmath::sin(a));
        let r = d.rp * 1.75 + 3.0 * hop;
        let c = (d.s.0 + ca * r, d.s.1 + sa * r * 0.92);
        let (tx, ty) = (-sa, ca);
        let tip = (c.0 + tx * 4.5 * size, c.1 + ty * 4.5 * size);
        let arm = |sgn: f64| {
            (
                c.0 - tx * 3.0 * size + ca * 4.5 * size * sgn,
                c.1 - ty * 3.0 * size + sa * 4.5 * size * sgn,
            )
        };
        px::ink_polyline(img, &[arm(-1.0), tip, arm(1.0)], 2.5, col, 1.0);
    }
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

impl EuphoniumLook {
    /// The try-outs' size of a salvo's shell (its splash and its style), when the workbench sent one.
    pub(super) fn size(&self, salvo: i64) -> Option<(f64, i64)> {
        self.sizes
            .binary_search_by(|s| s.0.cmp(&salvo))
            .ok()
            .map(|i| (self.sizes[i].1, self.sizes[i].2))
    }

    /// A shell's splash: its try-out's, or the roster's for its kind.
    pub(super) fn splash_of(&self, salvo: i64, kind: &str) -> f64 {
        self.size(salvo).map_or_else(|| self.splash(kind), |s| s.0)
    }

    /// How much bigger than a mortar shell a try-out's slug is drawn.
    pub(super) fn slug_size(&self, salvo: i64) -> f64 {
        match self.size(salvo).map(|s| s.1) {
            Some(1) => 1.55,
            Some(2) => 0.72,
            Some(3) => 3.0,
            _ => 1.0,
        }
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

    /// The try-outs' marks on the floor.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let tint = bold::light(p.col[k]);
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_arc" if self.vis.b == 0 => {
                    // point blank: stacked brass bands out of the bell, the floor shaking behind them
                    let (x, z, ang, half) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let (r0, r1, secs) = (e.f(7), e.f(8), e.f(9));
                    let u = age / secs.max(1e-6);
                    if (0.0..1.0).contains(&u) {
                        let r = r0 + (r1 - r0) * bold::ease_out(u);
                        floor::sector(ic, c, Family::Brass, x, z, r, 1.0 - u * u, c.t, tint, 1.9, ang, half);
                        if r > 0.9 {
                            let fade = 0.8 * (1.0 - u);
                            floor::sector(ic, c, Family::Quake, x, z, r - 0.5, fade, c.t, tint, 1.0, ang, half);
                        }
                    }
                }
                "fx_crater" if self.vis.a == 0 => {
                    // a crater that stays: a dark dent with a lit rim, crumbling in as it runs out
                    let (x, z, r, secs) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let left = 1.0 - age / secs.max(1e-6);
                    if left > 0.0 {
                        let k_in = (age / 0.12).min(1.0) * (left * 4.0).min(1.0);
                        floor::shade(ic, c, x, z, r, 0.62 * k_in);
                        floor::shade(ic, c, x, z, r * 0.55, 0.4 * k_in);
                        floor::ring(ic, c, x, z, r * 1.02, 0.045, tint, 0.9 * k_in);
                    }
                }
                "order" => {
                    // the route the enemy is marched along, dashes running to the flag
                    let (from, to, secs) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7));
                    if age < secs && !self.order_broken(p, e.t, t) {
                        floor::lane(ic, c, from, to, 0.34, [-0.5, -0.5, -0.4], 0.55);
                        floor::dashes(ic, c, from, to, 0.2, 0.42, age * 4.0, tint, 1.4);
                    }
                }
                "big_boom" if self.vis.n == 0 => {
                    // the big one lands: three brass bands race out and the floor stays scorched
                    let (x, z, r) = (e.f(3), e.f(4), e.f(5));
                    for (n, lag) in [0.0, 0.08, 0.16].into_iter().enumerate() {
                        let u = (age - lag) / 0.5;
                        if (0.0..1.0).contains(&u) {
                            let rr = r * (0.25 + 1.05 * bold::ease_out(u));
                            floor::band(ic, c, Family::Brass, x, z, rr, 1.0 - u, c.t, tint, 2.2 - 0.5 * n as f64);
                        }
                    }
                    let left = 1.0 - age / 2.2;
                    if left > 0.0 {
                        floor::shade(ic, c, x, z, r * 0.8, 0.6 * left.min(1.0));
                        floor::shade(ic, c, x, z, r * 0.4, 0.4 * left.min(1.0));
                        floor::ring(ic, c, x, z, r * 0.82, 0.05, tint, left);
                    }
                }
                _ => {}
            }
        }
        // the band: the lane left open is lit, the floor ahead of every marcher darkens
        if let (0, Some(rk)) = (self.vis.m, self.rank(p, t)) {
            let lim = scene_half();
            let ahead = (rk.pos + rk.way * 1.4).clamp(-lim, lim);
            for &s in &rk.slots {
                let (a, mut b) = (rk.at(s), rk.at(s));
                b[rk.axis] = ahead;
                floor::lane(ic, c, a, b, 0.42, [-0.45, -0.45, -0.35], 0.6);
            }
            let (mut a, mut b) = (rk.at(rk.gap), rk.at(rk.gap));
            a[rk.axis] = -rk.way * lim;
            b[rk.axis] = rk.way * lim;
            floor::dashes(ic, c, a, b, 0.3, 0.5, rk.age * 3.0, [1.6, 1.3, 0.5], 1.3);
        }
    }

    /// Whether the orders given at `t0` were broken by `t`.
    fn order_broken(&self, p: &PictureCtx, t0: f64, t: f64) -> bool {
        recent(p, self.k, t, t - t0 + 1e-6).any(|e| e.kind == "fx_order_end" && e.t >= t0)
    }

    /// The try-outs' marks over the picture.
    pub(super) fn lab_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let col = p.col[k];
        let gold = bold::pale(col);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let beat = p.show.grid.beat;
        let mut switch_off = None;
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_arc" if self.vis.b == 0 => {
                    // the muzzle flash at the bell and its streaks
                    let (x, z, ang, half, r1, secs) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(8), e.f(9));
                    let u = age / secs.max(1e-6);
                    if (0.0..1.0).contains(&u) {
                        let at = bold::at(cam, x + 0.7 * dmath::cos(ang), z + 0.7 * dmath::sin(ang), R);
                        if u < 0.45 {
                            px::ink_star(img, at, 16.0 + 26.0 * u, 6.0, 9, e.t * 5.0, bold::WHITE, 1.0);
                        }
                        for i in 0..7 {
                            let a = ang + half * (f64::from(i) / 3.0 - 1.0) * 0.9;
                            let (r_in, r_out) = (
                                0.8 + (r1 - 0.8) * bold::ease_out(u) * 0.55,
                                0.8 + (r1 - 0.8) * bold::ease_out(u),
                            );
                            let q0 = bold::at(cam, x + r_in * dmath::cos(a), z + r_in * dmath::sin(a), 0.3);
                            let q1 = bold::at(cam, x + r_out * dmath::cos(a), z + r_out * dmath::sin(a), 0.3);
                            px::ink_line(img, q0, q1, 2.5, if i % 2 == 0 { gold } else { BRASS }, 1.0 - u);
                        }
                    }
                }
                "fx_crater" if self.vis.a == 0 => {
                    // its broken rim, inked so it reads on the bright floor
                    let (x, z, r, secs) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let left = 1.0 - age / secs.max(1e-6);
                    if left > 0.0 {
                        let a = (left * 4.0).min(1.0);
                        for i in 0..6 {
                            let a0 = f64::from(i) * TAU / 6.0 + e.t;
                            let pts: Vec<(f64, f64)> = (0..=5)
                                .map(|j| {
                                    let ang = a0 + f64::from(j) * 0.14;
                                    bold::at(cam, x + r * dmath::cos(ang), z + r * dmath::sin(ang), 0.02)
                                })
                                .collect();
                            px::ink_polyline(img, &pts, 1.5, bold::deep(col), 0.85 * a);
                        }
                    }
                }
                "band_hit" if age < 0.3 => {
                    let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                    px::ink_star(
                        img,
                        at,
                        10.0 + 40.0 * age,
                        5.0,
                        8,
                        e.t * 7.0,
                        bold::WHITE,
                        1.0 - age / 0.3,
                    );
                    px::chips(img, at, age, 0.3, 6, 24.0, (e.t * 1000.0) as u64, BRASS);
                }
                "order" => {
                    let (to, secs) = ([e.f(5), e.f(6)], e.f(7));
                    let broken = self.order_broken(p, e.t, t);
                    if age < secs && !broken {
                        // the flag it is marched to, and the chevrons that march it
                        let foot = bold::at(cam, to[0], to[1], 0.0);
                        let top = bold::at(cam, to[0], to[1], 1.3 * bold::ease_out(age / 0.15));
                        px::ink_line(img, foot, top, 2.5, DARK, 1.0);
                        let wave = 2.0 * dmath::sin(t * 14.0);
                        let flag = [top, (top.0 + 15.0, top.1 + 5.0 + wave), (top.0, top.1 + 11.0)];
                        px::ink_poly(img, &flag, col, 1.0);
                        if let Some(d) = foe {
                            chevrons(img, p, d, t, gold, 1.3);
                        }
                    }
                }
                "fx_order_end" if age < 0.3 => {
                    if let Some(d) = foe {
                        px::chips(img, d.s, age, 0.3, 8, 26.0, (e.t * 1000.0) as u64, gold);
                    }
                }
                "switch_off" => switch_off = Some(e.t),
                "switch_call" if self.vis.i == 0 => {
                    // it calls fire on its own feet: a broken amber ring winds up round it, and a line to the enemy
                    let secs = e.f(3);
                    let off = switch_off.is_some_and(|ts| ts >= e.t);
                    if age < secs && !off {
                        let u = age / secs;
                        if let Some(d) = me {
                            for i in 0..4 {
                                let a0 = t * (3.0 + 9.0 * u) + f64::from(i) * TAU / 4.0;
                                px::ink_arc(img, d.s, d.rp * 1.3, 2.5, a0, a0 + 0.5 + 0.7 * u, gold, 1.0);
                            }
                            if let Some(o) = foe {
                                for i in 0..4 {
                                    let a0 = -t * (3.0 + 9.0 * u) + f64::from(i) * TAU / 4.0;
                                    px::ink_arc(img, o.s, o.rp * 1.3, 2.5, a0, a0 + 0.5 + 0.7 * u, gold, u);
                                }
                                let n = 9;
                                for i in 0..n {
                                    let w = (f64::from(i) + (t * 3.0).fract()) / f64::from(n);
                                    let q = (d.s.0 + (o.s.0 - d.s.0) * w, d.s.1 + (o.s.1 - d.s.1) * w);
                                    px::ink_disc(img, q, 1.6 + 1.6 * u, gold, 0.9 * u);
                                }
                            }
                        }
                    }
                }
                "switch" if age < 0.35 && self.vis.i == 0 => {
                    // they change places: a flash where each one was, and two arcs crossing between them
                    let u = age / 0.35;
                    let a = bold::at(cam, e.f(3), e.f(4), R);
                    let b = bold::at(cam, e.f(5), e.f(6), R);
                    for q in [a, b] {
                        px::ink_star(img, q, 14.0 + 30.0 * u, 5.0, 6, e.t * 3.0, bold::WHITE, 1.0 - u);
                        px::ink_ring(img, q, 10.0 + 34.0 * bold::ease_out(u), 2.0, gold, 1.0 - u);
                    }
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    for sgn in [-1.0, 1.0] {
                        let arc: Vec<(f64, f64)> = (0..=14)
                            .map(|i| {
                                let w = f64::from(i) / 14.0;
                                let bow = dmath::sin(w * PI) * 0.22 * sgn;
                                (a.0 + dx * w - dy * bow, a.1 + dy * w + dx * bow)
                            })
                            .collect();
                        px::ink_polyline(img, &arc, 3.0 * (1.0 - u) + 0.5, gold, 1.0 - u);
                    }
                }
                "mirror" => {
                    // the mirror: a turning six-sided glass round the ball that glints
                    let secs = e.f(3);
                    if let (true, Some(d)) = (age < secs, me) {
                        let fresh = bold::ease_out(age / 0.15);
                        let left = ((secs - age) / 0.4).min(1.0);
                        let r = d.rp * (1.9 - 0.45 * fresh);
                        let hexa: Vec<(f64, f64)> = (0..=6)
                            .map(|i| {
                                let a = t * 1.6 + f64::from(i) * TAU / 6.0;
                                (d.s.0 + r * dmath::cos(a), d.s.1 + r * dmath::sin(a) * 0.94)
                            })
                            .collect();
                        px::ink_polyline(img, &hexa, 3.0, bold::WHITE, left);
                        px::polyline(img, &hexa, 1.2, gold, left);
                        let g = (t * 2.3).fract();
                        let i = ((t * 2.3).floor() as i64).rem_euclid(6) as usize;
                        let q = (
                            hexa[i].0 + (hexa[i + 1].0 - hexa[i].0) * g,
                            hexa[i].1 + (hexa[i + 1].1 - hexa[i].1) * g,
                        );
                        px::glint(img, q, 7.0, bold::WHITE, left);
                    }
                }
                "mirror_back" if age < 0.22 => {
                    if let Some(d) = me {
                        let u = age / 0.22;
                        px::ink_ring(
                            img,
                            d.s,
                            d.rp * (1.5 + 1.2 * u),
                            3.0 * (1.0 - u) + 0.5,
                            bold::WHITE,
                            1.0 - u,
                        );
                    }
                }
                "drill" => {
                    // fire at will: chevrons race round it for as long as it lasts
                    if let (true, Some(d)) = (age < e.f(3), me) {
                        let fresh = (1.0 - age / 0.5).max(0.0);
                        chevrons(img, p, d, t, gold, 1.0 + 0.6 * fresh);
                    }
                }
                "big_one" if self.vis.n == 0 => {
                    // the big one's mark: it follows the enemy, then locks red with brackets round it
                    let (salvo, flight, lock) = (e.i(3), e.f(4), e.f(5));
                    if age < flight
                        && let Some(sh) = self.live_shells(p, t).into_iter().find(|s| s.salvo == salvo)
                    {
                        let locked = age >= lock;
                        let s = age / flight;
                        let rad = self.splash_of(salvo, "mortar");
                        let c0 = if locked { RED } else { gold };
                        px::ink_polyline(img, &world_ring(cam, sh.x1, sh.z1, 0.02, rad), 3.0, c0, 1.0);
                        let close = rad * (2.2 - 1.2 * bold::ease_in(s));
                        px::polyline(
                            img,
                            &world_ring(cam, sh.x1, sh.z1, 0.02, close),
                            2.0,
                            bold::WHITE,
                            0.4 + 0.6 * s,
                        );
                        for i in 0..8 {
                            let a = f64::from(i) * TAU / 8.0 + if locked { 0.0 } else { t * 2.0 };
                            let (ca, sa) = (dmath::cos(a), dmath::sin(a));
                            let q0 = bold::at(cam, sh.x1 + ca * rad * 0.7, sh.z1 + sa * rad * 0.7, 0.02);
                            let q1 = bold::at(cam, sh.x1 + ca * rad, sh.z1 + sa * rad, 0.02);
                            px::ink_line(img, q0, q1, 2.5, c0, 1.0);
                        }
                        if locked {
                            let mid = bold::at(cam, sh.x1, sh.z1, 0.02);
                            let since = age - lock;
                            let pulse = 1.0 + 0.25 * (1.0 - (since / 0.2).min(1.0));
                            let half = rad * bold::px_per_unit(cam, sh.x1, sh.z1, 0.02) * 0.5 * pulse;
                            px::brackets(img, mid, half, 3.0, RED, 1.0);
                            px::ink_cross(img, mid, 7.0, 2.5, RED, 1.0);
                        }
                    }
                }
                "big_boom" if age < 0.6 && self.vis.n == 0 => {
                    let (x, z, r) = (e.f(3), e.f(4), e.f(5));
                    let u = age / 0.6;
                    let at = bold::at(cam, x, z, 0.2);
                    if u < 0.4 {
                        px::ink_star(img, at, 30.0 + 90.0 * u, 14.0, 12, e.t * 7.0, bold::WHITE, 1.0);
                    } else {
                        px::star(img, at, 66.0, 20.0, 12, e.t * 7.0, gold, 1.6 * (1.0 - u));
                    }
                    for (n, lag) in [0.0, 0.1, 0.2].into_iter().enumerate() {
                        let w = (age - lag) / 0.4;
                        if (0.0..1.0).contains(&w) {
                            let ring = world_ring(cam, x, z, 0.03, r * (0.3 + 0.95 * bold::ease_out(w)));
                            px::ink_polyline(img, &ring, 4.0 - n as f64, if n == 1 { col } else { gold }, 1.0 - w);
                        }
                    }
                    px::chips(img, at, age, 0.6, 18, 70.0, (e.t * 1000.0) as u64, BRASS);
                    px::chips(img, at, age, 0.5, 10, 44.0, (e.t * 1000.0) as u64 + 7, DARK);
                }
                _ => {}
            }
        }
        // the band: a rank of marchers in tall hats, stepping on the 8ths
        if let (0, Some(rk)) = (self.vis.m, self.rank(p, t)) {
            let step = (t - p.show.grid.t_fight) / (beat / 2.0);
            let mut men: Vec<[f64; 2]> = rk.slots.iter().map(|&s| rk.at(s)).collect();
            // far ones first
            men.sort_by(|a, b| b[1].total_cmp(&a[1]));
            for (i, q) in men.iter().enumerate() {
                marcher(img, cam, q[0], q[1], step + 0.5 * (i % 2) as f64, col, gold);
            }
        }
    }
}

/// How far from the middle a rank shows.
pub(super) fn scene_half() -> f64 {
    2.75
}
