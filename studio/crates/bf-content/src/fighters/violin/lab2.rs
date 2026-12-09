//! VIOLIN's rework, round 2, in the picture: the nine specials of `bf_sim::brain::violin2`, built on the rope
//! bowing (`BA1`). Everything is still the violin's own: ropes that ring and give like strings, plucked notes as
//! bright beads, rosin, the floor ringing like a violin's top plate with sand gathering on its still lines.
//!
//! - BP1 the slingshot: the run back, the rope giving and ringing, the flight with its V of sound, the impact.
//! - BP2 pizzicato volley: each pluck shakes the rope; five beads of light with tails and a shimmer.
//! - BP3 the snap: two kinks of light race round the ropes (the ropes really give), slap, and meet.
//! - BT1 tremolo storm: the rope a blur of light under a sawing bow, a train of ripples (`vl_wave` style 1).
//! - BT2 double stop: two strokes round a corner (the `BA1` strokes and waves) and a flash where it turns.
//! - BT3 the ringing floor: the pattern in sand, the swinging zones that brighten to the beat and throw.
//! - BS1 all four strings: the ropes left ringing behind the lap, four walls closing, the clash in the middle.
//! - BS2 the string snaps: the strain and fraying, the top rope gone, two lashing ends, the rope back.
//! - BS3 the crushing bow: a whole rope ground at full weight, the torn wave (`vl_wave` style 3), the slam.

use bf_core::dmath::{self, PI, TAU};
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
const SNAP_SPEED: f64 = 14.0;
const PLATE_HOT: f64 = 0.3;
const WHIP_SWING: f64 = 1.5;
const WHIP_T: f64 = 0.5;
const SAND: V3 = [255.0, 238.0, 206.0];

/// The ring's rope side (an index into `scene::ROPE_SIDES`) of rope `ax`/`side`.
fn side_index(ax: usize, side: f64) -> usize {
    match (ax, side > 0.0) {
        (1, true) => 0,
        (0, true) => 1,
        (1, false) => 2,
        _ => 3,
    }
}

/// The rope point `s` round the ropes from the corner (-A, -A), counter-clockwise, and its rope.
fn perim_pt(s: f64) -> (W2, usize, f64) {
    let s = s.rem_euclid(8.0 * A);
    let l = 2.0 * A;
    if s < l {
        ([s - A, -A], 1, -1.0)
    } else if s < 2.0 * l {
        ([A, s - l - A], 0, 1.0)
    } else if s < 3.0 * l {
        ([A - (s - 2.0 * l), A], 1, 1.0)
    } else {
        ([-A, A - (s - 3.0 * l)], 0, -1.0)
    }
}

/// The floor's swing at `p` for pattern `(n, m)`, from -1 to 1.
fn plate_amp(p: W2, n: f64, m: f64) -> f64 {
    let x = (p[0] + A) / (2.0 * A);
    let y = (p[1] + A) / (2.0 * A);
    let (n, m) = (n * PI, m * PI);
    0.5 * (dmath::cos(n * x) * dmath::cos(m * y) - dmath::cos(m * x) * dmath::cos(n * y))
}

/// The rope of leg `i` of the lap (counter-clockwise from the corner (-A, -A)).
fn lap_rope(i: usize) -> (usize, f64) {
    [(1, -1.0), (0, 1.0), (1, 1.0), (0, -1.0)][i % 4]
}

/// A broken end, `age` after the snap: its fixed end, its length, and which way it points.
fn whip(ax: usize, side: f64, at: f64, anchor: f64, age: f64) -> (W2, f64, W2) {
    let mut base = [0.0; 2];
    base[ax] = side * A;
    base[1 - ax] = anchor;
    let l = (at - anchor).abs();
    let mut along = [0.0; 2];
    along[1 - ax] = (at - anchor).signum();
    let mut inward = [0.0; 2];
    inward[ax] = -side;
    let ease = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let phi = if age < 0.0 {
        0.0
    } else if age < WHIP_T {
        WHIP_SWING * ease(age / WHIP_T)
    } else {
        WHIP_SWING * (1.0 - ease((age - WHIP_T) / WHIP_T))
    };
    let u = [
        along[0] * dmath::cos(phi) + inward[0] * dmath::sin(phi),
        along[1] * dmath::cos(phi) + inward[1] * dmath::sin(phi),
    ];
    (base, l, u)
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
                // ---- BP2 pizzicato volley
                "vl_pluck" => {
                    let (c, ax, side) = ([e.f(4), e.f(5)], e.i(6) as usize, e.f(7));
                    if age < 0.6 {
                        let kk = 1.0 - age / 0.6;
                        // the plucked stretch shivers, short and high
                        let a = rope_pt(ax, side, c[1 - ax] - 1.3);
                        let b = rope_pt(ax, side, c[1 - ax] + 1.3);
                        for (j, &y) in ROPE_Y.iter().enumerate() {
                            string_lit(
                                arr,
                                depth,
                                cam,
                                a,
                                y,
                                b,
                                y,
                                1.0,
                                0.1 * kk,
                                t,
                                [17.0, 15.0, 19.0][j],
                                col,
                                kk,
                            );
                        }
                        if age < 0.12 {
                            let kk = 1.0 - age / 0.12;
                            wglow(arr, depth, cam, c, ROPE_Y[1], 0.45, hot, 0.8 * kk);
                            wglow(arr, depth, cam, c, ROPE_Y[1], 0.15, WHITE, kk);
                        }
                    }
                }
                "vl_note" => {
                    let (id, p0, v) = (e.i(3), [e.f(4), e.f(5)], [e.f(6), e.f(7)]);
                    let end_t = self.note_end(p, id, e.t);
                    if t > end_t {
                        continue;
                    }
                    let head = add(p0, v, t - e.t);
                    let u = unit(v);
                    let y = 0.55;
                    // the tail, thinning
                    let tl = ((t - e.t) * len(v)).min(1.6);
                    let n = 8;
                    for j in 0..n {
                        let s0 = j as f64 / n as f64;
                        let s1 = (j + 1) as f64 / n as f64;
                        let q0 = add(head, u, -tl * (1.0 - s0));
                        let q1 = add(head, u, -tl * (1.0 - s1));
                        path_light(arr, depth, cam, &[(q0, y), (q1, y)], 2.0 + 8.0 * s1, hot, 0.75 * s1);
                    }
                    wglow(arr, depth, cam, head, y, 0.5, hot, 0.9);
                    wglow(arr, depth, cam, head, y, 0.17, WHITE, 1.0);
                    // two motes round it: the note shimmers as it flies
                    for i in 0..2 {
                        let a0 = t * 26.0 + PI * i as f64 + id as f64;
                        let q = add(add(head, perp(u), 0.2 * dmath::cos(a0)), u, 0.08 * dmath::sin(a0));
                        let at = vfx::at(cam, q[0], q[1], y + 0.14 * dmath::sin(a0));
                        vfx::dot(arr, depth, at.s, at.z - 0.06, WHITE, 0.9);
                    }
                }
                "vl_note_hit" => {
                    let c = [e.f(4), e.f(5)];
                    sparks(arr, depth, cam, c, 0.55, age, 0.35, 12, 5.0, seed_of(e, 3), hot, None);
                    if age < 0.15 {
                        wglow(arr, depth, cam, c, 0.55, 0.9, hot, 0.8 * (1.0 - age / 0.15));
                    }
                }
                "vl_note_end" => {
                    let c = [e.f(4), e.f(5)];
                    sparks(arr, depth, cam, c, 0.55, age, 0.25, 6, 3.0, seed_of(e, 3), hot, None);
                    if age < 0.12 {
                        wglow(arr, depth, cam, c, 0.55, 0.5, hot, 0.6 * (1.0 - age / 0.12));
                    }
                }
                // ---- BP3 the snap
                "vl_snap_wind" => {
                    let (ax, side, at, wind) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6));
                    if age < wind {
                        let q = age / wind;
                        let c = rope_pt(ax, side, at);
                        // the top rope pulled up off the others, tighter and tighter
                        let lift = 0.55 * q;
                        let pts: Vec<(W2, f64)> = (0..=24)
                            .map(|i| {
                                let s = i as f64 / 24.0;
                                let along = at - 1.6 + 3.2 * s;
                                let w = 1.0 - (2.0 * s - 1.0).abs();
                                (rope_pt(ax, side, along), ROPE_Y[2] + lift * w)
                            })
                            .collect();
                        path_light(arr, depth, cam, &pts, 6.0, hot, 0.4 + 0.4 * q);
                        path_solid(arr, depth, cam, &pts, 2.0, WHITE, 0.9);
                        wglow(arr, depth, cam, c, ROPE_Y[2] + lift, 0.3, WHITE, 0.5 + 0.5 * q);
                    }
                }
                "vl_snap" => {
                    let (s0, sp) = (e.f(3), e.f(4));
                    let half = 4.0 * A;
                    let d = age * sp;
                    if d > half + 0.5 {
                        continue;
                    }
                    for sgn in [-1.0, 1.0] {
                        let s = s0 + sgn * d.min(half);
                        let (c, ax, side) = perim_pt(s);
                        let kk = 1.0 - ss(half, half + 0.5, d);
                        for &y in &ROPE_Y {
                            rope_hot(p, arr, depth, cam, ax, side, y, t, c, 0.55, hot, kk);
                        }
                        // the kink's light, and the ringing tail it leaves behind it
                        wglow(arr, depth, cam, c, ROPE_Y[1], 0.55, hot, 0.8 * kk);
                        wglow(arr, depth, cam, c, ROPE_Y[1], 0.18, WHITE, kk);
                        for j in 1..7 {
                            let sb = s - sgn * 0.35 * j as f64;
                            if (sb - s0) * sgn < 0.0 {
                                break;
                            }
                            let (cb, _, _) = perim_pt(sb);
                            let at = vfx::at(cam, cb[0], cb[1], ROPE_Y[1] + 0.06 * dmath::sin(t * 60.0 + j as f64));
                            vfx::dot(arr, depth, at.s, at.z - 0.05, WHITE, 0.6 * kk * (1.0 - j as f64 / 7.0));
                        }
                    }
                }
                "vl_slap" => {
                    let (c, ax, side) = ([e.f(3), e.f(4)], e.i(5) as usize, e.f(6));
                    let rp = rope_pt(ax, side, c[1 - ax]);
                    if age < 0.3 {
                        let kk = 1.0 - age / 0.3;
                        // the rope cracks inward like a whip on the enemy
                        let mut inward = [0.0; 2];
                        inward[ax] = -side;
                        for &y in &ROPE_Y {
                            let pts: Vec<(W2, f64)> = (0..=16)
                                .map(|i| {
                                    let s = i as f64 / 16.0;
                                    let along = c[1 - ax] - 1.2 + 2.4 * s;
                                    let z = (2.0 * s - 1.0) / 0.45;
                                    let w = dmath::exp(-(z * z));
                                    (add(rope_pt(ax, side, along), inward, 0.55 * w * kk), y)
                                })
                                .collect();
                            path_light(arr, depth, cam, &pts, 5.0, hot, 0.6 * kk);
                            path_solid(arr, depth, cam, &pts, 1.6, WHITE, kk);
                        }
                    }
                    sparks(
                        arr,
                        depth,
                        cam,
                        add(rp, [0.0; 2], 0.0),
                        0.7,
                        age,
                        0.4,
                        18,
                        7.0,
                        seed_of(e, 3),
                        hot,
                        Some((dmath::atan2(c[1] - rp[1], c[0] - rp[0]), 0.8)),
                    );
                    if age < 0.18 {
                        wglow(arr, depth, cam, c, 0.6, 1.3, hot, 0.85 * (1.0 - age / 0.18));
                    }
                }
                "vl_snap_meet" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.8, age, 0.45, 22, 6.0, seed_of(e, 3), hot, None);
                    if age < 0.2 {
                        wglow(arr, depth, cam, c, 0.8, 1.2, hot, 0.9 * (1.0 - age / 0.2));
                        wglow(arr, depth, cam, c, 0.8, 0.35, WHITE, 1.0 - age / 0.2);
                    }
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
                // ---- BT2 double stop: the turn of the corner
                "vl_dstop" => {
                    let c = [e.f(3), e.f(4)];
                    let corner = [c[0].signum() * A, c[1].signum() * A];
                    sparks(
                        arr,
                        depth,
                        cam,
                        corner,
                        0.8,
                        age,
                        0.5,
                        20,
                        5.0,
                        seed_of(e, 3),
                        hot,
                        None,
                    );
                    rosin(
                        arr,
                        depth,
                        cam,
                        t,
                        e.t,
                        e.t + 0.08,
                        &|_tb| (corner, 0.8),
                        [-c[0].signum() * 0.4, -c[1].signum() * 0.4],
                        seed_of(e, 5),
                        250.0,
                    );
                    if age < 0.25 {
                        wglow(arr, depth, cam, corner, 0.9, 1.0, hot, 0.9 * (1.0 - age / 0.25));
                        wglow(arr, depth, cam, corner, 0.9, 0.3, WHITE, 1.0 - age / 0.25);
                    }
                }
                // ---- BT3 the ringing floor: the sand
                "vl_plate" => {
                    let (n, m, fire_at, beat) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let next = around(p, k, "vl_plate", t, 0.0, 2.0).1.map_or(e.t + beat, |x| x.t);
                    let off = around(p, k, "vl_plate_off", t, 4.0, 0.0).0.is_some_and(|x| x.t >= e.t);
                    if t > next + 0.05 || off {
                        continue;
                    }
                    let settle = ss(0.0, 0.32, age);
                    for i in 0..170u64 {
                        let s = seed_of(e, i);
                        let p0 = [(rnd(s, 1) * 2.0 - 1.0) * (A - 0.1), (rnd(s, 2) * 2.0 - 1.0) * (A - 0.1)];
                        // the grain runs downhill to the nearest still line
                        let mut q = p0;
                        for _ in 0..7 {
                            let a0 = plate_amp(q, n, m);
                            let h = 0.04;
                            let ax_ = plate_amp([q[0] + h, q[1]], n, m);
                            let ay_ = plate_amp([q[0], q[1] + h], n, m);
                            let gx = (ax_ * ax_ - a0 * a0) / h;
                            let gy = (ay_ * ay_ - a0 * a0) / h;
                            let g = dmath::hypot(gx, gy);
                            if g < 1e-6 {
                                break;
                            }
                            let step = (a0 * a0 / g).min(0.18);
                            q = [q[0] - gx / g * step, q[1] - gy / g * step];
                        }
                        let pos = lerp(p0, q, settle);
                        // hopping while it travels, and on the throw where the floor swings
                        let swing = plate_amp(pos, n, m).abs();
                        let jump = if t >= fire_at && t < fire_at + 0.2 {
                            (t - fire_at) / 0.2
                        } else {
                            -1.0
                        };
                        let hop = 0.06 * (1.0 - settle) * dmath::sin(age * 40.0 + i as f64).abs()
                            + if jump >= 0.0 {
                                0.35 * swing * dmath::sin(PI * jump)
                            } else {
                                0.0
                            };
                        let at = vfx::at(cam, pos[0], pos[1], 0.02 + hop);
                        let kk = 0.55 + 0.45 * rnd(s, 3);
                        vfx::pix(arr, depth, at.s, at.z - 0.04, SAND, 0.85 * kk);
                        if rnd(s, 4) > 0.6 {
                            vfx::dot(arr, depth, at.s, at.z - 0.04, SAND, 0.35 * kk);
                        }
                    }
                }
                "vl_plate_hit" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        0.2,
                        age,
                        0.45,
                        20,
                        4.5,
                        seed_of(e, 3),
                        SAND,
                        Some((0.0, PI)),
                    );
                    if age < 0.2 {
                        wglow(arr, depth, cam, c, 0.3, 1.1, hot, 0.8 * (1.0 - age / 0.2));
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
                // ---- BS2 the string snaps
                "vl_crush" => {
                    let (ax, side, at, dur) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6));
                    if age < dur {
                        let q = age / dur;
                        let c = rope_pt(ax, side, at);
                        // the rope strains: brighter, tighter, faster; it frays
                        let a = rope_pt(ax, side, at - 1.6);
                        let b = rope_pt(ax, side, at + 1.6);
                        for (j, &y) in ROPE_Y.iter().enumerate() {
                            let k2 = if j == 2 { 1.0 } else { 0.6 };
                            string_lit(
                                arr,
                                depth,
                                cam,
                                a,
                                y,
                                b,
                                y,
                                2.0,
                                (0.05 + 0.1 * q) * k2,
                                t,
                                30.0 + 40.0 * q,
                                col,
                                (0.5 + 0.5 * q) * k2,
                            );
                        }
                        let slot = (t * 18.0).floor();
                        let s = seed_of(e, slot as u64);
                        sparks(
                            arr,
                            depth,
                            cam,
                            c,
                            ROPE_Y[2],
                            (t * 18.0 - slot) / 18.0,
                            0.055,
                            4,
                            5.0 * q + 1.0,
                            s,
                            mix(GOLD, WHITE, 0.4),
                            None,
                        );
                        wglow(
                            arr,
                            depth,
                            cam,
                            c,
                            ROPE_Y[2],
                            0.25 + 0.25 * q,
                            mix(hot, GOLD, 0.3 * q),
                            0.5 + 0.4 * q,
                        );
                    }
                }
                "vl_break" => {
                    let (ax, side, at) = (e.i(3) as usize, e.f(4), e.f(5));
                    let c = rope_pt(ax, side, at);
                    sparks(
                        arr,
                        depth,
                        cam,
                        c,
                        ROPE_Y[2],
                        age,
                        0.5,
                        34,
                        9.0,
                        seed_of(e, 3),
                        mix(GOLD, WHITE, 0.4),
                        None,
                    );
                    if age < 0.2 {
                        wglow(arr, depth, cam, c, ROPE_Y[2], 1.5, hot, 0.95 * (1.0 - age / 0.2));
                        wglow(arr, depth, cam, c, ROPE_Y[2], 0.45, WHITE, 1.0 - age / 0.2);
                    }
                    if age <= 2.0 * WHIP_T + 0.05 {
                        for anchor in [-A, A] {
                            // a ghost or two behind for the blur, then the end itself
                            for (lagt, kk) in [(0.07, 0.25), (0.035, 0.45), (0.0, 1.0)] {
                                let pts = self.whip_pts(ax, side, at, anchor, age - lagt);
                                if lagt > 0.0 {
                                    path_light(arr, depth, cam, &pts, 5.0, hot, 0.5 * kk);
                                } else {
                                    path_light(arr, depth, cam, &pts, 6.0, hot, 0.55);
                                    path_solid(arr, depth, cam, &pts, 2.6, mix(col, WHITE, 0.75), 1.0);
                                    path_solid(arr, depth, cam, &pts, 1.0, WHITE, 1.0);
                                    if let Some(&(tip, y)) = pts.last() {
                                        // the tip cracks at the far end of the lash
                                        let crack = 1.0 - ((age - WHIP_T) / 0.08).abs();
                                        wglow(
                                            arr,
                                            depth,
                                            cam,
                                            tip,
                                            y,
                                            0.25 + 0.6 * crack.max(0.0),
                                            WHITE,
                                            0.6 + 0.4 * crack.max(0.0),
                                        );
                                        if crack > 0.0 {
                                            sparks(
                                                arr,
                                                depth,
                                                cam,
                                                tip,
                                                y,
                                                age - WHIP_T + 0.08,
                                                0.3,
                                                10,
                                                6.0,
                                                seed_of(e, 9 + anchor as u64),
                                                hot,
                                                None,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                "vl_whip_hit" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.6, age, 0.45, 24, 8.0, seed_of(e, 3), hot, None);
                    if age < 0.2 {
                        wglow(arr, depth, cam, c, 0.6, 1.4, hot, 0.9 * (1.0 - age / 0.2));
                    }
                }
                "vl_restring" => {
                    let (ax, side) = (e.i(3) as usize, e.f(4));
                    if age < 0.7 {
                        let kk = 1.0 - age / 0.7;
                        let a = rope_pt(ax, side, -A);
                        let b = rope_pt(ax, side, A);
                        string_lit(
                            arr,
                            depth,
                            cam,
                            a,
                            ROPE_Y[2],
                            b,
                            ROPE_Y[2],
                            1.0,
                            0.14 * kk,
                            t,
                            12.0,
                            col,
                            kk,
                        );
                        // light runs along it as it is strung tight again
                        let q = (age / 0.18).min(1.0);
                        for sgn in [-1.0, 1.0] {
                            let c = rope_pt(ax, side, sgn * A * (1.0 - q));
                            wglow(arr, depth, cam, c, ROPE_Y[2], 0.3, WHITE, 0.8 * kk);
                        }
                    }
                }
                // ---- BS3 the crushing bow
                "vl_press" => {
                    let (ax, side, dur) = (e.i(3) as usize, e.f(4), e.f(5));
                    if age < dur {
                        let q = age / dur;
                        let c = rope_pt(ax, side, me[1 - ax]);
                        // grinding: the bowed rope glows hot, the scratch throws dark grit and sparks
                        let slot = (t * 20.0).floor();
                        let s = seed_of(e, slot as u64);
                        let mut away = [0.0; 2];
                        away[ax] = -side;
                        sparks(
                            arr,
                            depth,
                            cam,
                            c,
                            ROPE_Y[1],
                            (t * 20.0 - slot) / 20.0,
                            0.05,
                            6,
                            6.0,
                            s,
                            mix(GOLD, WHITE, 0.3),
                            Some((dmath::atan2(away[1], away[0]), 1.1)),
                        );
                        wglow(
                            arr,
                            depth,
                            cam,
                            c,
                            ROPE_Y[1],
                            0.5 + 0.3 * q,
                            mix(hot, GOLD, 0.25),
                            0.5 + 0.4 * q,
                        );
                        // the whole rope groans: a slow, heavy swing
                        rope_ring(
                            arr,
                            depth,
                            cam,
                            ax,
                            side,
                            1.0,
                            0.05 + 0.08 * q,
                            t,
                            6.0,
                            col,
                            0.4 + 0.5 * q,
                        );
                    }
                }
                "vl_slam" => {
                    let c = [e.f(3), e.f(4)];
                    sparks(arr, depth, cam, c, 0.6, age, 0.6, 40, 10.0, seed_of(e, 3), hot, None);
                    sparks(arr, depth, cam, c, 0.6, age, 0.4, 14, 6.0, seed_of(e, 4), GOLD, None);
                    if age < 0.3 {
                        let kk = 1.0 - age / 0.3;
                        wglow(arr, depth, cam, c, 0.6, 2.0, hot, kk);
                        wglow(arr, depth, cam, c, 0.6, 0.6, WHITE, kk);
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

    /// When note `id` ends.
    fn note_end(&self, p: &PictureCtx, id: i64, t0: f64) -> f64 {
        let i0 = p.ev_t.partition_point(|&te| te < t0);
        let i1 = p.ev_t.partition_point(|&te| te <= t0 + 1.5);
        p.rec.events[i0..i1]
            .iter()
            .find(|e| (e.kind == "vl_note_hit" || e.kind == "vl_note_end") && e.who() == Some(self.k) && e.i(3) == id)
            .map_or(t0 + 1.5, |e| e.t)
    }

    fn trem_end(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        around(p, self.k, "vl_trem_end", e.t, 0.0, 6.0).1.map(|x| x.t)
    }

    /// A broken end as points: it trails behind its own swing, so it bends like a whip, and sags toward its tip.
    fn whip_pts(&self, ax: usize, side: f64, at: f64, anchor: f64, age: f64) -> Vec<(W2, f64)> {
        let n = 22;
        let (base, l, _) = whip(ax, side, at, anchor, age);
        let mut pts = Vec::with_capacity(n + 1);
        let mut q = base;
        pts.push((q, ROPE_Y[2]));
        for i in 1..=n {
            let s = i as f64 / n as f64;
            // further along, the rope is where the whip pointed a moment ago
            let (_, _, u) = whip(ax, side, at, anchor, age - 0.09 * s);
            q = add(q, u, l / n as f64);
            let y = ROPE_Y[2] - 0.55 * s * s + 0.15 * dmath::sin(PI * s) * ss(0.0, 0.2, age);
            pts.push(([q[0].clamp(-A, A), q[1].clamp(-A, A)], y.max(0.08)));
        }
        pts
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn r2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.5));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.4);
        let white = [1.6, 1.55, 1.7];
        let sand = SAND.map(|v| v / 255.0 * 1.25);
        for e in recent(p, k, t, 4.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "vl_sling_hit" | "vl_whip_hit" | "vl_slam" | "vl_meet" | "vl_slap" if age < 0.5 => {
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
                "vl_volley" => {
                    let (ax, side, at, gap) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6));
                    if age < 5.0 * gap {
                        let mut a = rope_pt(ax, side, at - 0.9);
                        let mut b = rope_pt(ax, side, at + 0.9);
                        a[ax] -= side * 0.2;
                        b[ax] -= side * 0.2;
                        floor::lane(ic, c, a, b, 0.3, tint, 0.4 * (1.0 - age / (5.0 * gap)));
                    }
                }
                "vl_note" => {
                    let end_t = self.note_end(p, e.i(3), e.t);
                    if t < end_t {
                        let head = add([e.f(4), e.f(5)], [e.f(6), e.f(7)], t - e.t);
                        floor::disc(ic, c, head[0], head[1], 0.4, tint, 0.45);
                    }
                }
                "vl_dstop" if age < 0.6 => {
                    let corner = [e.f(3).signum() * A, e.f(4).signum() * A];
                    for j in 0..3 {
                        let r = 0.4 + age * 4.0 + j as f64 * 0.45;
                        floor::ring(ic, c, corner[0], corner[1], r, 0.05, tint, 0.6 * (1.0 - age / 0.6));
                    }
                }
                "vl_plate" => {
                    let (n, m, fire_at, beat) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let next = around(p, k, "vl_plate", t, 0.0, 2.0).1.map_or(e.t + beat, |x| x.t);
                    let off = around(p, k, "vl_plate_off", t, 4.0, 0.0).0.is_some_and(|x| x.t >= e.t);
                    if t > next + 0.05 || off {
                        continue;
                    }
                    let come = ss(0.0, 0.3, age);
                    // the swinging zones brighten toward the throw, flash at it, and settle
                    let warn = ss(e.t, fire_at, t);
                    let flash = if t >= fire_at {
                        (1.0 - (t - fire_at) / 0.2).max(0.0)
                    } else {
                        0.0
                    };
                    let shimmer = 0.75 + 0.25 * dmath::sin(t * 40.0);
                    for (j, light) in ic.iter_mut().enumerate() {
                        let pos = [c.sxp[j], c.szp[j]];
                        if pos[0].abs() > A || pos[1].abs() > A {
                            continue;
                        }
                        let amp = plate_amp(pos, n, m);
                        let aa = amp.abs();
                        // the still lines, in sand
                        let z = aa / 0.055;
                        let line = dmath::exp(-(z * z)) * come;
                        // the zones that will throw
                        let zone = ss(PLATE_HOT - 0.06, PLATE_HOT + 0.04, aa);
                        let zk = zone * (0.15 + 0.4 * warn * shimmer + 0.75 * flash);
                        // the swing itself, faint, rippling
                        let ripple = 0.12 * aa * (0.5 + 0.5 * dmath::sin(t * 30.0 + aa * 9.0)) * come;
                        for ch in 0..3 {
                            light[ch] += line * sand[ch] * 0.9
                                + zk * (tint[ch] * 0.7 + white[ch] * 0.3 * flash)
                                + ripple * tint[ch];
                        }
                    }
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
                "vl_press" if age < e.f(5) => {
                    let (ax, side) = (e.i(3) as usize, e.f(4));
                    let q = age / e.f(5);
                    let mut a = rope_pt(ax, side, -A);
                    let mut b = rope_pt(ax, side, A);
                    a[ax] -= side * 0.3;
                    b[ax] -= side * 0.3;
                    floor::lane(ic, c, a, b, 0.35, tint, 0.25 + 0.35 * q);
                }
                "vl_crush" if age < e.f(6) => {
                    let (ax, side, at) = (e.i(3) as usize, e.f(4), e.f(5));
                    let q = age / e.f(6);
                    let cc = rope_pt(ax, side, at);
                    floor::disc(
                        ic,
                        c,
                        cc[0] - if ax == 0 { side * 0.3 } else { 0.0 },
                        cc[1] - if ax == 1 { side * 0.3 } else { 0.0 },
                        0.5 + 0.4 * q,
                        tint,
                        0.3 + 0.4 * q,
                    );
                }
                "vl_break" if age < 2.0 * WHIP_T => {
                    // the floor under each lash lights as it sweeps
                    let (ax, side, at) = (e.i(3) as usize, e.f(4), e.f(5));
                    for anchor in [-A, A] {
                        let (base, l, u) = whip(ax, side, at, anchor, age);
                        floor::lane(ic, c, base, add(base, u, l), 0.12, tint, 0.45);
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
                "vl_sling_hit" | "vl_slam" | "vl_whip_hit" | "vl_break" | "vl_snap_meet" if age < 0.25 => {
                    let (x, y) = if e.kind == "vl_break" {
                        let q = rope_pt(e.i(3) as usize, e.f(4), e.f(5));
                        (q[0], q[1])
                    } else {
                        (e.f(3), e.f(4))
                    };
                    lamp(l, [x, y], 0.8, 2.0 * (1.0 - age / 0.25), 1.6);
                }
                "vl_meet" if age < 0.4 => lamp(l, [0.0, 0.0], 0.9, 2.6 * (1.0 - age / 0.4), 2.4),
                "vl_snap" => {
                    let d = age * SNAP_SPEED;
                    if d < 4.0 * A {
                        for sgn in [-1.0, 1.0] {
                            let (c, _, _) = perim_pt(e.f(3) + sgn * d);
                            lamp(l, c, 0.8, 1.0, 1.0);
                        }
                    }
                }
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
                "vl_break" if age < 0.3 => {
                    let s = scr(rope_pt(e.i(3) as usize, e.f(4), e.f(5)), ROPE_Y[2]);
                    fr.glow(s.0, s.1, 46.0, mix(GOLD, WHITE, 0.5), 0.9 * (1.0 - age / 0.3));
                }
                "vl_note" => {
                    let end_t = self.note_end(p, e.i(3), e.t);
                    if t < end_t {
                        let head = add([e.f(4), e.f(5)], [e.f(6), e.f(7)], t - e.t);
                        let s = scr(head, 0.55);
                        fr.glow(s.0, s.1, 16.0, mix(col, WHITE, 0.6), 0.5);
                    }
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
                "vl_pluck" => {
                    let (x, z, ax, side) = (e.f(4), e.f(5), e.i(6) as usize, e.f(7));
                    out.push(RopeEv {
                        t: e.t,
                        side: side_index(ax, side),
                        x,
                        z,
                        spd: 3.6,
                    });
                }
                "vl_snap" => {
                    let (s0, sp) = (e.f(3), e.f(4));
                    let half = 4.0 * A;
                    let n = (half / sp * 30.0).ceil() as usize;
                    for i in 0..=n {
                        let dt = i as f64 / 30.0;
                        for sgn in [-1.0, 1.0] {
                            let (c, ax, side) = perim_pt(s0 + sgn * (dt * sp).min(half));
                            out.push(RopeEv {
                                t: e.t + dt,
                                side: side_index(ax, side),
                                x: c[0],
                                z: c[1],
                                spd: 3.0,
                            });
                        }
                    }
                }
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
                "vl_break" | "vl_restring" => {
                    let (ax, side) = (e.i(3) as usize, e.f(4));
                    let along = if e.kind == "vl_break" { e.f(5) } else { 0.0 };
                    let c = rope_pt(ax, side, along);
                    out.push(RopeEv {
                        t: e.t,
                        side: side_index(ax, side),
                        x: c[0],
                        z: c[1],
                        spd: 4.5,
                    });
                }
                _ => {}
            }
        }
        out
    }

    /// The broken top rope is gone (dropped onto the bottom one) from the snap until it is strung again.
    pub(super) fn r2_rope_press(&self, p: &PictureCtx, s: usize, y: f64, t: f64, yy: &mut [f64]) {
        if (y - ROPE_Y[2]).abs() > 1e-6 {
            return;
        }
        let (b, _) = around(p, self.k, "vl_break", t, 2.5, 0.0);
        let Some(b) = b else {
            return;
        };
        if side_index(b.i(3) as usize, b.f(4)) != s {
            return;
        }
        let (r, _) = around(p, self.k, "vl_restring", t, 2.5, 0.0);
        let back = r.filter(|r| r.t >= b.t).map_or(0.0, |r| ss(0.0, 0.18, t - r.t));
        if back >= 1.0 {
            return;
        }
        for h in yy.iter_mut() {
            *h = *h + (ROPE_Y[0] - *h) * (1.0 - back);
        }
    }
}
