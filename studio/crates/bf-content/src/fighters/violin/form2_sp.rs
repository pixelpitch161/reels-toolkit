//! VIOLIN's second form's three specials in the picture (`bf_sim::brain::violin::specials`), built on the rope
//! bowing. Everything is still the violin's own: ropes that ring and give like strings, and rosin.
//!
//! - PIZZICATO, the slingshot: the run back, the rope giving and ringing, the flight with its V of sound, the impact.
//! - TREMOLO, the tremolo storm: the rope a blur of light under a sawing bow, a train of ripples (`vl_wave` style 1).
//! - SCREECH, all four strings: the ropes left ringing behind the lap, four walls closing, the clash in the middle.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::bold::floor;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::scene::{self, A, R_BALL as R, ROPE_Y};

use super::vfx;
use super::{
    GOLD, ROSIN, ViolinLook, W2, WHITE, add, around, glow, len, lerp, mix, path_light, path_solid, perp, recent, rnd,
    rope_pt, rosin, seed_of, sparks, ss, string_lit, sub, unit, wglow,
};

// the engine's numbers (bf_sim::brain::violin2)
const SLING_SPEED: f64 = 12.0;

/// The ring's rope side (an index into `scene::ROPE_SIDES`) of rope `ax`/`side`.
fn side_index(ax: usize, side: f64) -> usize {
    match (ax, side > 0.0) {
        (1, true) => 0,
        (0, true) => 1,
        (1, false) => 2,
        _ => 3,
    }
}

/// The rope of leg `i` of the lap (counter-clockwise from the corner (-A, -A)).
fn lap_rope(i: usize) -> (usize, f64) {
    [(1, -1.0), (0, 1.0), (1, 1.0), (0, -1.0)][i % 4]
}

/// A world point on the screen.
fn at_w(cam: &Cam, w: V3) -> vfx::At {
    let pc = cam.to_cam(&[w])[0];
    let s = cam.proj(&[pc])[0];
    let ppu = if pc[2] > cam.near { cam.f / pc[2] } else { 0.0 };
    vfx::At { s, ppu, z: pc[2] }
}

/// The real rope of `ax`/`side` at height `y` (with its give), lit where it is near `c`: a hot stretch `reach` long.
#[allow(clippy::too_many_arguments)]
fn rope_hot(
    p: &PictureCtx,
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    ax: usize,
    side: f64,
    y: f64,
    t: f64,
    c: W2,
    reach: f64,
    col: V3,
    k: f64,
) {
    let s = side_index(ax, side);
    let n = 49;
    let pts = p.rope_points(s, y, t, n);
    let (a, b) = p.side_ends(s);
    let mut prev: Option<(vfx::At, f64)> = None;
    for (i, w) in pts.iter().enumerate() {
        let u = i as f64 / (n - 1) as f64;
        let base = lerp(a, b, u);
        let d = len(sub(base, c)) / reach;
        let wgt = dmath::exp(-d * d);
        let at = at_w(cam, *w);
        if let Some((pa, pw)) = prev {
            let kk = 0.5 * (wgt + pw) * k;
            if kk > 0.02 {
                let z = pa.z.min(at.z) - 0.03;
                super::beam(arr, depth, pa.s, at.s, z, 5.0, col, 0.5 * kk);
                vfx::seg(arr, depth, pa.s, at.s, z, 2.0, WHITE, (0.9 * kk).min(1.0));
            }
        }
        prev = Some((at, wgt));
    }
}

/// A whole rope ringing (`n` loops, amplitude `amp`), on all three heights.
fn rope_ring(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    ax: usize,
    side: f64,
    n: f64,
    amp: f64,
    t: f64,
    hz: f64,
    col: V3,
    k: f64,
) {
    let a = rope_pt(ax, side, -A);
    let b = rope_pt(ax, side, A);
    for (j, &y) in ROPE_Y.iter().enumerate() {
        let mut a = a;
        let mut b = b;
        a[ax] -= side * 0.01;
        b[ax] -= side * 0.01;
        string_lit(
            arr,
            depth,
            cam,
            a,
            y,
            b,
            y,
            n,
            amp,
            t,
            hz * [1.0, 1.12, 1.25][j],
            col,
            k,
        );
    }
}

impl ViolinLook {
    // ------------------------------------------------------------ over the ring

    pub(super) fn r2_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.6));
        let cam = f.cam;
        let col = p.col[k];
        let hot = mix(col, WHITE, 0.55);
        let me = f.fs[k].p;
        for e in recent(p, k, t, 4.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // ---- BP1 the slingshot
                "vl_sling_wind" => {
                    let (ax, side, wind) = (e.i(3) as usize, e.f(4), e.f(5));
                    if age < wind {
                        // the rope behind it draws tight: a hot stretch where it will land
                        let q = age / wind;
                        let c = rope_pt(ax, side, me[1 - ax]);
                        for &y in &ROPE_Y {
                            rope_hot(
                                p,
                                arr,
                                depth,
                                cam,
                                ax,
                                side,
                                y,
                                t,
                                c,
                                0.5 + 0.9 * q,
                                hot,
                                0.35 + 0.5 * q,
                            );
                        }
                        // rosin gathers round the Violin, drawn in
                        for i in 0..10u64 {
                            let s = seed_of(e, i);
                            let a0 = rnd(s, 1) * TAU + t * 3.0;
                            let r0 = 1.3 - 0.7 * ((q + rnd(s, 2)) % 1.0);
                            let at = vfx::at(
                                cam,
                                me[0] + dmath::cos(a0) * r0,
                                me[1] + dmath::sin(a0) * r0,
                                0.3 + 0.4 * rnd(s, 3),
                            );
                            vfx::dot(arr, depth, at.s, at.z - 0.05, ROSIN, 0.6 * q);
                        }
                    } else if around(p, k, "vl_sling", t, 2.0, 0.0).0.is_none_or(|s| s.t < e.t) {
                        // the run back: speed lines off the ball
                        let mut u = [0.0; 2];
                        u[ax] = side;
                        for i in 0..5 {
                            let off = (i as f64 - 2.0) * 0.16;
                            let a0 = add(add(me, perp(u), off), u, -R - 0.05);
                            let a1 = add(a0, u, -(0.6 + 0.25 * (i % 2) as f64));
                            path_light(arr, depth, cam, &[(a0, 0.45), (a1, 0.45)], 2.0, hot, 0.5);
                        }
                    }
                }
                "vl_sling" => {
                    let (p0, u, sp) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7));
                    let (end_t, _) = self.sling_end(p, e);
                    // the rope it left rings out
                    let (ax, side) = if p0[0].abs() >= p0[1].abs() {
                        (0, p0[0].signum())
                    } else {
                        (1, p0[1].signum())
                    };
                    if age < 0.9 {
                        let kk = 1.0 - age / 0.9;
                        rope_ring(arr, depth, cam, ax, side, 1.0, 0.16 * kk, t, 11.0, col, kk);
                        sparks(
                            arr,
                            depth,
                            cam,
                            p0,
                            0.6,
                            age,
                            0.35,
                            16,
                            6.0,
                            seed_of(e, 3),
                            hot,
                            Some((dmath::atan2(u[1], u[0]), 0.9)),
                        );
                        rosin(
                            arr,
                            depth,
                            cam,
                            t,
                            e.t,
                            e.t + 0.06,
                            &|_tb| (p0, 0.6),
                            u,
                            seed_of(e, 5),
                            260.0,
                        );
                    }
                    if t <= end_t + 0.15 {
                        let flown = ((t.min(end_t)) - e.t) * sp;
                        let head = add(p0, u, flown);
                        let fade = 1.0 - ss(end_t, end_t + 0.15, t);
                        // the comet ribbon from the rope to the ball
                        let tail0 = add(head, u, -(flown.min(2.6)));
                        for (y, w, a) in [(0.15, 7.0, 0.5), (0.45, 5.0, 0.45), (0.8, 3.0, 0.3)] {
                            let n = 10;
                            for j in 0..n {
                                let s0 = j as f64 / n as f64;
                                let s1 = (j + 1) as f64 / n as f64;
                                let q0 = lerp(tail0, add(head, u, -R), s0);
                                let q1 = lerp(tail0, add(head, u, -R), s1);
                                path_light(
                                    arr,
                                    depth,
                                    cam,
                                    &[(q0, y), (q1, y)],
                                    w * (0.4 + 0.6 * s1),
                                    hot,
                                    a * s1 * fade,
                                );
                            }
                        }
                        // the V of sound it pushes ahead: two arms swept back from just ahead of it
                        let nose = add(head, u, R + 0.12);
                        for sgn in [-1.0, 1.0] {
                            let arm = unit(add(perp(u), u, -1.25 * sgn).map(|v| v * sgn));
                            let tip = add(nose, arm, 1.1);
                            let pts: Vec<(W2, f64)> = (0..=10)
                                .map(|i| {
                                    let s = i as f64 / 10.0;
                                    (lerp(nose, tip, s), 0.35 + 0.05 * dmath::sin(s * 9.0 + t * 30.0))
                                })
                                .collect();
                            path_light(arr, depth, cam, &pts, 3.5, hot, 0.55 * fade);
                            path_solid(arr, depth, cam, &pts[..6], 1.0, WHITE, 0.6 * fade);
                        }
                    }
                }
                "vl_sling_hit" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.6, age, 0.5, 30, 9.0, seed_of(e, 3), hot, None);
                    sparks(arr, depth, cam, c, 0.6, age, 0.3, 12, 5.0, seed_of(e, 4), GOLD, None);
                    if age < 0.22 {
                        wglow(arr, depth, cam, c, 0.6, 1.8, hot, 0.95 * (1.0 - age / 0.22));
                        wglow(arr, depth, cam, c, 0.6, 0.5, WHITE, 1.0 - age / 0.22);
                    }
                }
                "vl_sling_land" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.6, age, 0.3, 10, 4.0, seed_of(e, 3), hot, None);
                }
                // ---- BT1 tremolo storm
                "vl_trem" => {
                    let (ax, side, dur) = (e.i(3) as usize, e.f(4), e.f(6));
                    let end = self.trem_end(p, e).unwrap_or(e.t + dur);
                    if t > end + 0.6 {
                        continue;
                    }
                    let kk = if t < end {
                        ss(0.0, 0.25, age)
                    } else {
                        1.0 - (t - end) / 0.6
                    };
                    let c = if t < end {
                        me[1 - ax]
                    } else {
                        rope_pt(ax, side, me[1 - ax])[1 - ax]
                    };
                    // the sawn stretch a blur of light, high and fast
                    let a = rope_pt(ax, side, c - 1.1);
                    let b = rope_pt(ax, side, c + 1.1);
                    for (j, &y) in ROPE_Y.iter().enumerate() {
                        string_lit(
                            arr,
                            depth,
                            cam,
                            a,
                            y,
                            b,
                            y,
                            2.0,
                            0.17 * kk,
                            t,
                            [43.0, 37.0, 41.0][j],
                            col,
                            kk,
                        );
                    }
                    if t < end {
                        let src = |_tb: f64| (rope_pt(ax, side, c), ROPE_Y[1]);
                        let mut drift = [0.0; 2];
                        drift[ax] = -side * 0.8;
                        rosin(
                            arr,
                            depth,
                            cam,
                            t,
                            (t - 0.6).max(e.t),
                            end,
                            &src,
                            drift,
                            seed_of(e, 7),
                            180.0,
                        );
                        let fl = 0.6 + 0.4 * dmath::sin(t * 50.0);
                        wglow(arr, depth, cam, rope_pt(ax, side, c), ROPE_Y[1], 0.42, hot, 0.7 * fl);
                        wglow(arr, depth, cam, rope_pt(ax, side, c), ROPE_Y[1], 0.14, WHITE, 0.9);
                    }
                }
                // ---- BS1 all four strings: the ropes left ringing behind the lap
                "vl_lap" => {
                    let (start, total) = (e.i(3) as usize, e.f(4));
                    let leg_t = total / 4.0;
                    let release = e.t + total;
                    for i in 0..4 {
                        let t_on = e.t + leg_t * (i as f64 + 1.0);
                        if t < t_on || t > release + 0.6 {
                            continue;
                        }
                        let (ax, side) = lap_rope(start + i);
                        let kk = if t < release {
                            0.55 + 0.45 * ss(t_on, release, t)
                        } else {
                            1.0 - (t - release) / 0.6
                        };
                        rope_ring(
                            arr,
                            depth,
                            cam,
                            ax,
                            side,
                            1.0 + i as f64,
                            0.06 + 0.05 * kk,
                            t,
                            14.0 + 4.0 * i as f64,
                            col,
                            kk,
                        );
                    }
                }
                "vl_meet" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.5, age, 0.6, 40, 10.0, seed_of(e, 3), hot, None);
                    sparks(arr, depth, cam, c, 0.9, age, 0.5, 16, 6.0, seed_of(e, 4), WHITE, None);
                    if age < 0.35 {
                        let kk = 1.0 - age / 0.35;
                        wglow(arr, depth, cam, c, 0.6, 2.4 * (0.5 + age), hot, 0.9 * kk);
                        wglow(arr, depth, cam, c, 0.6, 0.7, WHITE, kk);
                        // a pillar of sound going straight up where the four meet
                        for (y, w, a) in [(0.3, 9.0, 0.5), (0.9, 7.0, 0.4), (1.6, 5.0, 0.3), (2.4, 3.0, 0.2)] {
                            let at = vfx::at(cam, c[0], c[1], y * (0.4 + 0.6 * ss(0.0, 0.15, age)));
                            glow(arr, depth, at.s, w * at.ppu * 0.12, at.z - 0.1, hot, a * kk * 1.6);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// When the slingshot's flight ends, and whether it hit.
    fn sling_end(&self, p: &PictureCtx, e: &Event) -> (f64, bool) {
        let h = around(p, self.k, "vl_sling_hit", e.t, 0.0, 1.2).1;
        let l = around(p, self.k, "vl_sling_land", e.t, 0.0, 1.2).1;
        match (h, l) {
            (Some(h), Some(l)) if l.t < h.t => (l.t, false),
            (Some(h), _) => (h.t, true),
            (None, Some(l)) => (l.t, false),
            _ => (e.t + 1.0, false),
        }
    }

    fn trem_end(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        around(p, self.k, "vl_trem_end", e.t, 0.0, 6.0).1.map(|x| x.t)
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn r2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.5));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.4);
        let white = [1.6, 1.55, 1.7];
        for e in recent(p, k, t, 4.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "vl_sling_hit" | "vl_meet" if age < 0.5 => {
                    // a ring of sound runs out over the floor from the blow
                    let r = 0.3 + age * if e.kind == "vl_meet" { 9.0 } else { 6.0 };
                    let kk = 1.0 - age / 0.5;
                    floor::ring(ic, c, e.f(3), e.f(4), r, 0.07 + 0.1 * age, tint, 0.9 * kk);
                    floor::ring(ic, c, e.f(3), e.f(4), r * 0.62, 0.05, white, 0.35 * kk);
                }
                "vl_sling_wind" if age < e.f(5) => {
                    let q = age / e.f(5);
                    floor::ring(ic, c, c.fs[k].p[0], c.fs[k].p[1], 1.2 - 0.6 * q, 0.06, tint, 0.6 * q);
                }
                "vl_close" => {
                    // the four walls close: the shrinking square they leave lit behind them
                    let tm = e.f(3);
                    if t < tm + 0.1 {
                        let total = tm - e.t;
                        let h = A * (1.0 - (age / total).clamp(0.0, 1.0));
                        let kk = 0.5;
                        for (a, b) in [
                            ([-h, -h], [h, -h]),
                            ([h, -h], [h, h]),
                            ([h, h], [-h, h]),
                            ([-h, h], [-h, -h]),
                        ] {
                            floor::lane(ic, c, a, b, 0.05, white, kk);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ lamps

    pub(super) fn r2_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        let t = t.min(p.t_ko);
        let col = p.col[k].map(|v| v / 255.0);
        let lamp = |l: &mut Lights, q: W2, y: f64, s: f64, r: f64| {
            let s = 0.4 * s;
            l.point(
                scene::to_world(q[0], q[1], y),
                [col[0] * s + 0.3 * s, col[1] * s + 0.3 * s, col[2] * s + 0.4 * s],
                r * 0.8,
            );
        };
        for e in recent(p, k, t, 2.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "vl_sling" => {
                    let (end_t, _) = self.sling_end(p, e);
                    if t < end_t {
                        let head = add([e.f(3), e.f(4)], [e.f(5), e.f(6)], (t - e.t) * SLING_SPEED);
                        lamp(l, head, 0.6, 1.4, 1.3);
                    }
                }
                "vl_sling_hit" if age < 0.25 => {
                    let (x, y) = (e.f(3), e.f(4));
                    lamp(l, [x, y], 0.8, 2.0 * (1.0 - age / 0.25), 1.6);
                }
                "vl_meet" if age < 0.4 => lamp(l, [0.0, 0.0], 0.9, 2.6 * (1.0 - age / 0.4), 2.4),
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ bloom

    pub(super) fn r2_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let col = p.col[k];
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 0.6) {
            let age = t - e.t;
            match e.kind.as_str() {
                "vl_sling_hit" | "vl_slap" | "vl_whip_hit" | "vl_slam" | "vl_meet_hit" | "vl_plate_hit"
                    if age < 0.25 =>
                {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 40.0, mix(col, WHITE, 0.6), 0.85 * (1.0 - age / 0.25));
                }
                "vl_meet" if age < 0.4 => {
                    let s = scr([0.0, 0.0], 0.8);
                    fr.glow(s.0, s.1, 70.0, mix(col, WHITE, 0.6), 0.9 * (1.0 - age / 0.4));
                }
                "vl_sling" => {
                    let (end_t, _) = self.sling_end(p, e);
                    if t < end_t {
                        let head = add([e.f(3), e.f(4)], [e.f(5), e.f(6)], (t - e.t) * SLING_SPEED);
                        let s = scr(head, 0.6);
                        fr.glow(s.0, s.1, 30.0, mix(col, WHITE, 0.5), 0.55);
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn r2_shake(e: &Event) -> Option<f64> {
        for (what, s) in [
            ("sling", 1.6),
            ("slap", 1.3),
            ("whip", 1.5),
            ("plate", 0.7),
            ("note", 0.35),
        ] {
            if super::is_hit(e, what) {
                return Some(s);
            }
        }
        None
    }

    // ------------------------------------------------------------ the ropes themselves

    /// More rope events: the ropes really give where a pluck, a snap or a tremolo shakes them.
    pub(super) fn r2_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let mut out = Vec::new();
        let k = self.k;
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "vl_wave" if e.fields.len() > 6 && e.i(8) == 1 => {
                    let (ax, side) = (e.i(3) as usize, e.f(4));
                    let c = rope_pt(ax, side, 0.5 * (e.f(5) + e.f(6)));
                    out.push(RopeEv {
                        t: e.t,
                        side: side_index(ax, side),
                        x: c[0],
                        z: c[1],
                        spd: 1.6,
                    });
                }
                _ => {}
            }
        }
        out
    }
}
