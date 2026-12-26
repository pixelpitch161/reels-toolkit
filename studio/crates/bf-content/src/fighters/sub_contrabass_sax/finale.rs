//! The end of its fights, from the character round (Aedan's picks of 2026-12-14):
//!
//! - ZC19, the victory stomp: once it has won and come to the middle, it stomps laps of the middle in giant
//!   steps, one a beat, with a rest between laps, and every step leaves a wet lacquer print that dries away;
//! - ZC21, its own confetti: black lacquer flakes with pale edges, gold keys and leather pads, in place of the
//!   arena's coloured paper ([`bf_picture::look::Look::own_confetti`]);
//! - ZC24, it melts: it does not shatter ([`bf_picture::look::Look::shatters`]); at its K.O. the ball sinks into
//!   a spreading pool of its black lacquer with its gold keys floating on it, and for the glide home the pool
//!   gathers back into the ball.
//!
//! The marks on the floor come from `Look::canvas_overlay` ([`SubContrabassSaxLook::finale_floor`]), the rest
//! from `Look::after_grade` ([`SubContrabassSaxLook::finale_air`]) and `Look::state`
//! ([`SubContrabassSaxLook::finale_state`]). Every arena: the black reads by its pale rim, brighter where the
//! arena's floor is dark ([`dark_floor`]).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::attacks::{arc_pts, inside};
use super::lacquer::{dark_floor, step_drops, step_ripple};
use super::look::{KEYS, LACQUER, SubContrabassSaxLook};

/// The pale light a wet black surface catches.
const SHEEN: V3 = [200.0, 192.0, 230.0];
/// The same on a dark floor, where it has to carry the shape alone.
const BRIGHT: V3 = [226.0, 220.0, 248.0];
/// lacquer with the lights in it, for floors as dark as the lacquer itself (a shade brighter than 13 METRES's flood:
/// a puddle is small and has to carry the shape alone)
const LIT_LACQUER: V3 = [112.0, 100.0, 148.0];
const WHITE: V3 = bold::WHITE;
const INK: V3 = bold::INK;
/// A pad's leather.
const PAD: V3 = [196.0, 160.0, 120.0];

/// The lap: a circle through the middle of the ring, this wide (radius) ...
const LAP_R: f64 = 0.75;
/// ... round this middle, so it sets off from the ring's middle and comes back to it.
const LAP_C: [f64; 2] = [0.53, -0.53];
/// Steps a lap.
const LAP_STEPS: usize = 8;
/// Beats of rest after a lap.
const LAP_REST: usize = 4;
/// How high a giant step lifts the ball, in world units.
const STEP_LIFT: f64 = 0.24;
/// How long a print stays wet, in seconds.
const PRINT_S: f64 = 3.2;
/// How long it takes to sink into its pool, in seconds.
const MELT_S: f64 = 0.6;

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The lap's `j`-th point (0 and `LAP_STEPS` are the ring's middle).
fn lap_point(j: usize) -> [f64; 2] {
    let a0 = dmath::atan2(-LAP_C[1], -LAP_C[0]);
    let a = a0 + TAU * j as f64 / LAP_STEPS as f64;
    [LAP_C[0] + LAP_R * dmath::cos(a), LAP_C[1] + LAP_R * dmath::sin(a)]
}

/// Where the stomping ball is: its place and its lift, and how long ago it last landed.
struct Stomp {
    p: [f64; 2],
    lift: f64,
    since: f64,
}

impl SubContrabassSaxLook {
    fn won(&self, p: &PictureCtx) -> bool {
        p.win == self.k && p.t_ko.is_finite()
    }

    fn lost(&self, p: &PictureCtx) -> bool {
        p.lose == self.k && p.t_ko.is_finite()
    }

    /// The first beat of the laps: the first beat after it has come to the middle (the ring glides the winner
    /// there over 1.8 s from the end of the hit-stop).
    fn lap_t0(&self, p: &PictureCtx) -> f64 {
        let b = p.show.grid.beat;
        ((p.t_hs + 1.8) / b).ceil() * b
    }

    /// The laps it has time for: each ends in the middle, half a second before the glide home.
    fn laps(&self, p: &PictureCtx) -> usize {
        let b = p.show.grid.beat;
        let cycle = (LAP_STEPS + LAP_REST) as f64 * b;
        let room = p.show.grid.t_glide - 0.5 - self.lap_t0(p) - LAP_STEPS as f64 * b;
        if room < 0.0 { 0 } else { (room / cycle) as usize + 1 }
    }

    /// Every landing of the laps so far: its time and its place.
    fn landings(&self, p: &PictureCtx, t: f64) -> Vec<(f64, [f64; 2])> {
        let b = p.show.grid.beat;
        let t0 = self.lap_t0(p);
        let mut out = Vec::new();
        for c in 0..self.laps(p) {
            for j in 1..=LAP_STEPS {
                let tl = t0 + ((c * (LAP_STEPS + LAP_REST) + j) as f64) * b;
                if tl > t {
                    return out;
                }
                out.push((tl, lap_point(j)));
            }
        }
        out
    }

    /// ZC19: where the stomp has the winner at `t` (from `from`, where the ring has it), or `None` outside the
    /// laps.
    fn stomp_at(&self, p: &PictureCtx, t: f64, from: [f64; 2]) -> Option<Stomp> {
        if !self.won(p) {
            return None;
        }
        let b = p.show.grid.beat;
        let t0 = self.lap_t0(p);
        let n = self.laps(p);
        if t < t0 || n == 0 {
            return None;
        }
        let beats = (t - t0) / b;
        let cycle = (LAP_STEPS + LAP_REST) as f64;
        let c = (beats / cycle) as usize;
        if c >= n {
            return None;
        }
        let u = beats - c as f64 * cycle;
        let mid = lap_point(0);
        if u >= LAP_STEPS as f64 {
            // the rest: it settles back to where the ring would have it
            let w = ease(u - LAP_STEPS as f64);
            let since = (u - LAP_STEPS as f64) * b;
            return Some(Stomp {
                p: [mid[0] + (from[0] - mid[0]) * w, mid[1] + (from[1] - mid[1]) * w],
                lift: 0.0,
                since,
            });
        }
        // step j (1-based) lands at the end of beat j - 1 of the lap: it stands for the first 40 % of the beat
        let j = u as usize + 1;
        let fr = u - (j - 1) as f64;
        let a = if j == 1 { from } else { lap_point(j - 1) };
        let z = lap_point(j);
        let v = ((fr - 0.4) / 0.6).clamp(0.0, 1.0);
        let e = ease(v);
        Some(Stomp {
            p: [a[0] + (z[0] - a[0]) * e, a[1] + (z[1] - a[1]) * e],
            lift: STEP_LIFT * dmath::sin(PI * v),
            since: if j == 1 && fr < 0.4 { 1.0 } else { fr * b },
        })
    }

    /// ZC19 and ZC24 on the ball, from `Look::state` in the tail.
    pub(super) fn finale_state(&self, p: &PictureCtx, st: &mut BallState, t: f64, gl: f64) {
        if let Some(s) = self.stomp_at(p, t, st.p) {
            st.p = [s.p[0] + (st.p[0] - s.p[0]) * gl, s.p[1] + (st.p[1] - s.p[1]) * gl];
            st.lift += s.lift * (1.0 - gl);
            // it lands hard: squashed for a moment about its bottom
            if s.lift == 0.0 && s.since < 0.14 {
                let k = 1.0 - s.since / 0.14;
                st.sx = Some(1.0 + 0.10 * k);
                st.sy = Some(1.0 - 0.14 * k);
            }
        }
        if self.lost(p) {
            let g = &p.show.grid;
            let age = t - p.t_hs;
            if (0.0..MELT_S).contains(&age) {
                // ZC24: it sinks into its pool, flattening about its bottom, its K.O. glow going out
                let u = (age / MELT_S) * (age / MELT_S);
                st.shattered = false;
                st.vis = true;
                st.scale = 1.0;
                st.sy = Some(1.0 - 0.86 * u);
                st.sx = Some(1.0 + 0.42 * u);
                st.glow = 1.0 - u;
            } else if t >= g.t_glide - 0.12 && t < g.t_glide + 0.3 {
                // ... and rises out of it again for the glide home
                let u = ease((t - (g.t_glide - 0.12)) / 0.42);
                st.sy = Some(0.3 + 0.7 * u);
                st.sx = Some(1.25 - 0.25 * u);
            }
        }
    }

    /// ZC24: its HP number is not drawn while it melts.
    pub(super) fn finale_hides_hp(&self, p: &PictureCtx, t: f64) -> bool {
        self.lost(p) && t >= p.t_hs && t < p.show.grid.t_glide
    }

    /// ZC19's prints and ripples and ZC24's pool with its keys, on the floor under the balls.
    pub(super) fn finale_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<f32>) {
        let (cam, t) = (f.cam, f.t);
        if self.won(p) && t >= p.t_hs {
            for (tl, q) in self.landings(p, t) {
                let age = t - tl;
                if age < PRINT_S {
                    print(img, cam, q, age, dark_floor(p, q, t), (tl * 100.0) as u64);
                }
                if age < 0.45 {
                    step_ripple(img, cam, q[0], q[1], age);
                }
            }
        }
        if self.lost(p) && t >= p.t_hs {
            self.pool(p, img, cam, t);
        }
    }

    /// ZC19's hopping drops and ZC21's confetti over the picture, and ZC24's first splash.
    pub(super) fn finale_air(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>) {
        let (cam, t) = (f.cam, f.t);
        if self.won(p) && t >= p.t_hs {
            for (tl, q) in self.landings(p, t) {
                let age = t - tl;
                if age < 0.4 {
                    step_drops(img, cam, q[0], q[1], age, (tl * 1000.0) as u64);
                }
            }
        }
        if self.won(p) {
            confetti(img, t - p.t_ko);
        }
        if self.lost(p) {
            let age = t - p.t_hs;
            if (0.0..0.55).contains(&age) {
                let c = p.p_ko[self.k];
                splash(img, cam, c, age, (p.t_ko * 1000.0) as u64, dark_floor(p, c, t));
            }
        }
    }

    /// ZC24: the pool it melted into: it spreads as it sinks, shines with its keys afloat, and from the
    /// reassembly gathers back under the ball.
    fn pool<S: Surface + ?Sized>(&self, p: &PictureCtx, img: &mut S, cam: &Cam, t: f64) {
        let g = &p.show.grid;
        let age = t - p.t_hs;
        let end = g.t_glide - 0.12;
        if t >= end + 0.3 {
            return;
        }
        let spread = 0.32 + 0.78 * bold::ease_out((age / 0.8).min(1.0));
        let back = ease((t - g.t_reassemble) / (end - g.t_reassemble));
        let r = spread * (1.0 - back) + 0.3 * back;
        let fade = if t > end { 1.0 - (t - end) / 0.3 } else { 1.0 };
        let c = p.p_ko[self.k];
        let dark = dark_floor(p, c, t);
        let seed = (p.t_ko * 100.0) as u64;
        let ph = [px::rnd(seed, 1) * TAU, px::rnd(seed, 2) * TAU];
        let n = 40;
        let edge: Vec<(f64, f64)> = (0..n)
            .map(|i| {
                let a = TAU * i as f64 / n as f64;
                let rr = r * (1.0 + 0.10 * dmath::sin(3.0 * a + ph[0]) + 0.06 * dmath::sin(5.0 * a + ph[1]));
                let q = hold([c[0] + rr * dmath::cos(a), c[1] + rr * dmath::sin(a)]);
                bold::at(cam, q[0], q[1], 0.01)
            })
            .collect();
        px::poly(img, &edge, if dark { LIT_LACQUER } else { LACQUER }, fade);
        if dark {
            // a pool darker than nothing round it: the lights it mirrors carry it, a pale sheet over its far side
            let (cx, cy) = bold::at(cam, c[0], c[1], 0.01);
            let lit: Vec<(f64, f64)> = edge
                .iter()
                .map(|&(x, y)| (cx + (x - cx) * 0.7, cy - 2.0 + (y - cy) * 0.55))
                .collect();
            px::poly(img, &lit, SHEEN, 0.32 * fade);
        }
        let mut ring = edge.clone();
        ring.push(edge[0]);
        if dark {
            // on a floor darker than itself it is lit: an ink line under a bright rim, as 13 METRES's flood
            px::polyline(img, &ring, 3.6, INK, 0.6 * fade);
        }
        px::polyline(
            img,
            &ring,
            if dark { 2.0 } else { 1.3 },
            if dark { BRIGHT } else { SHEEN },
            0.85 * fade,
        );
        // the window of light on its far side
        let glint: Vec<(f64, f64)> = arc_pts(c[0], c[1], r * 0.62, PI * 1.15, PI * 1.55, 10)
            .iter()
            .map(|q| bold::at(cam, q[0], q[1], 0.012))
            .collect();
        px::polyline(img, &glint, if dark { 2.2 } else { 1.6 }, WHITE, 0.8 * fade);
        // its keys and a pad afloat, bobbing, drawn in to the middle as it gathers
        if age > 0.35 {
            let show = ((age - 0.35) / 0.3).min(1.0) * fade;
            for i in 0..7u64 {
                let a = TAU * (i as f64 / 7.0) + 0.5 * px::rnd(seed, i + 10);
                let rr = r * (0.25 + 0.45 * px::rnd(seed, i + 20)) * (1.0 - 0.6 * back);
                let q = [c[0] + rr * dmath::cos(a), c[1] + rr * dmath::sin(a)];
                let s = bold::at(cam, q[0], q[1], 0.02);
                let s = (s.0, s.1 + 0.8 * dmath::sin(t * 3.1 + i as f64 * 1.7));
                if i == 6 {
                    px::disc(img, s, 2.6, INK, show);
                    px::disc(img, s, 1.9, PAD, show);
                } else {
                    px::disc(img, s, 2.4, INK, show);
                    px::disc(img, s, 1.7, KEYS, show);
                    px::disc(img, (s.0 - 0.6, s.1 - 0.6), 0.6, WHITE, show);
                }
            }
        }
    }
}

fn hold(q: [f64; 2]) -> [f64; 2] {
    let a = bf_picture::scene::A;
    [q[0].clamp(-a, a), q[1].clamp(-a, a)]
}

/// ZC19: a wet print where a step landed, `age` seconds ago: a round pool of lacquer the size of the ball's
/// footing with a pale rim and a glint, drying away from its edge.
fn print<S: Surface + ?Sized>(img: &mut S, cam: &Cam, q: [f64; 2], age: f64, dark: bool, seed: u64) {
    if !inside(q[0], q[1]) {
        return;
    }
    let dry = ((age - (PRINT_S - 1.3)) / 1.3).clamp(0.0, 1.0);
    let r = 0.34 * (1.0 - dry * dry);
    if r < 0.03 {
        return;
    }
    let wob = px::rnd(seed, 3) * TAU;
    let n = 24;
    let edge: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            let rr = r * (1.0 + 0.09 * dmath::sin(3.0 * a + wob));
            bold::at(cam, q[0] + rr * dmath::cos(a), q[1] + rr * dmath::sin(a), 0.01)
        })
        .collect();
    px::poly(img, &edge, if dark { LIT_LACQUER } else { LACQUER }, 1.0);
    let mut ring = edge.clone();
    ring.push(edge[0]);
    px::polyline(
        img,
        &ring,
        if dark { 1.5 } else { 1.1 },
        if dark { BRIGHT } else { SHEEN },
        0.85,
    );
    let glint: Vec<(f64, f64)> = arc_pts(q[0], q[1], r * 0.55, PI * 1.2, PI * 1.5, 6)
        .iter()
        .map(|p| bold::at(cam, p[0], p[1], 0.012))
        .collect();
    px::polyline(img, &glint, 1.2, WHITE, 0.75);
}

/// ZC21: its confetti, `dt` seconds after the K.O.: flakes of black lacquer (pale-edged, turning over as they
/// fall), gold keys and leather pads, over the whole frame for five seconds.
fn confetti(img: &mut Pic, dt: f64) {
    if !(0.0..5.0).contains(&dt) {
        return;
    }
    let (_, h) = img.size();
    for q in 0..120u64 {
        let (a, b, c) = (px::rnd(0x5AC0, q), px::rnd(0x5AC1, q), px::rnd(0x5AC2, q));
        let x = a * 380.0 - 10.0 + 14.0 * dmath::sin(dt * 2.0 + c * 20.0);
        let y = -20.0 - b * 300.0 + dt * (90.0 + 60.0 * c);
        if y < -6.0 || y > h as f64 + 6.0 {
            continue;
        }
        let spin = dmath::sin(dt * 8.0 + c * 30.0);
        match q % 6 {
            3 | 4 => {
                px::disc(img, (x, y), 3.6, INK, 1.0);
                px::disc(img, (x, y), 2.8, KEYS, 1.0);
                px::disc(img, (x - 0.9, y - 0.9), 0.9, WHITE, 0.9);
            }
            5 => {
                px::disc(img, (x, y), 3.2, INK, 1.0);
                px::disc(img, (x, y), 2.4, PAD, 1.0);
            }
            _ => {
                // a flake turning over: as wide as it is long when flat, a sliver edge-on
                let ang = dt * (3.0 + 4.0 * c) + q as f64;
                let (u, v) = ((dmath::cos(ang), dmath::sin(ang)), (-dmath::sin(ang), dmath::cos(ang)));
                let (hl, hw) = (3.6, 2.3 * (0.25 + 0.75 * spin.abs()));
                let quad = |k: f64| {
                    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                        .iter()
                        .map(|&(s1, s2)| {
                            (
                                x + (u.0 * hl * s1 + v.0 * hw * s2) * k,
                                y + (u.1 * hl * s1 + v.1 * hw * s2) * k,
                            )
                        })
                        .collect::<Vec<_>>()
                };
                px::poly(img, &quad(1.3), BRIGHT, 0.9);
                px::poly(img, &quad(1.0), LACQUER, 1.0);
                if spin > 0.6 {
                    px::line(img, quad(0.6)[0], quad(0.6)[1], 0.8, WHITE, 0.8);
                }
            }
        }
    }
}

/// ZC24: drops of lacquer thrown up as the ball starts to sink.
fn splash(img: &mut Pic, cam: &Cam, c: [f64; 2], age: f64, seed: u64, dark: bool) {
    let w = age / 0.55;
    for j in 0..12u64 {
        let a = TAU * (j as f64 / 12.0) + 0.4 * px::rnd(seed, j);
        let rr = 0.45 + (0.5 + 0.5 * px::rnd(seed, j + 30)) * w;
        let q = [c[0] + rr * dmath::cos(a), c[1] + rr * dmath::sin(a)];
        if !inside(q[0], q[1]) {
            continue;
        }
        let up = (0.25 + 0.3 * px::rnd(seed, j + 50)) * dmath::sin(PI * w);
        let s = bold::at(cam, q[0], q[1], up);
        if dark {
            px::disc(img, s, 2.7 - w, BRIGHT, 1.0 - w * w);
        }
        px::disc(img, s, 2.0 - w, if dark { LIT_LACQUER } else { LACQUER }, 1.0 - w * w);
        px::disc(
            img,
            (s.0 - 0.6, s.1 - 0.6),
            0.6,
            if j % 3 == 0 { KEYS } else { SHEEN },
            1.0 - w * w,
        );
    }
}
