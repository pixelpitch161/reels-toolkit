//! SOPRILLO SAX's try-outs in the bold picture: what the engine's workbench (`bf_sim::brain::soprillo`) sends,
//! drawn so each idea of its brainstorm page looks as it would in the app. A first pass: the looks proper are the
//! second page's job, once the mechanics are picked. It goes with the workbench when the picks are built.
//!
//! The floor is bright, so marks are dark ink, gold, canary yellow and red with inked outlines, not added light.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::A;

use super::look::{CANARY, GOLD, SoprilloSaxLook};

/// How far back the try-outs' events are looked for, in seconds.
const BACK: f64 = 9.0;
/// The red of a locked mark.
const RED: V3 = [255.0, 72.0, 48.0];
/// The pink of the waltz.
const ROSE: V3 = [255.0, 120.0, 170.0];
/// A stone.
const STONE: V3 = [120.0, 112.0, 126.0];
/// Light that darkens the floor, and warm light.
const DARKEN: V3 = [-0.55, -0.55, -0.45];
const WARM: V3 = [1.3, 1.05, 0.2];
/// The speeds the engine flies it at (the rocket, the spring, the stone), for marks between two events.
const STONE_SPEED: f64 = 15.0;

/// The fighter's events of the last `back` seconds.
fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

fn dir(a: f64) -> [f64; 2] {
    [dmath::cos(a), dmath::sin(a)]
}

/// A flat arc of radius `r` round the ring-frame point `(x, z)` at height `y`, from angle `a0` to `a1`, on the
/// screen.
#[allow(clippy::too_many_arguments)]
fn world_arc(cam: &Cam, x: f64, z: f64, y: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            bold::at(cam, x + r * dmath::cos(a), z + r * dmath::sin(a), y)
        })
        .collect()
}

fn world_ring(cam: &Cam, x: f64, z: f64, y: f64, r: f64) -> Vec<(f64, f64)> {
    world_arc(cam, x, z, y, r, 0.0, TAU, 40)
}

/// SMALL WORLD's half-size `age` seconds after its `world` event (closing, held, opening), if the ropes are in.
pub(super) fn world_a(e: &Event, age: f64) -> Option<f64> {
    let (close, hold, open, small, full) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7));
    if age < 0.0 || age > close + hold + open {
        None
    } else if age < close {
        Some(full + (small - full) * age / close)
    } else if age < close + hold {
        Some(small)
    } else {
        Some(small + (full - small) * (age - close - hold) / open)
    }
}

/// Where a lane from `p0` along `u` leaves the ring.
fn to_rope(p0: [f64; 2], u: [f64; 2]) -> [f64; 2] {
    let mut far = 4.0 * A;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            let d = (A.copysign(u[ax]) - p0[ax]) / u[ax];
            if d > 0.0 {
                far = far.min(d);
            }
        }
    }
    [p0[0] + u[0] * far, p0[1] + u[1] * far]
}

/// A little saxophone standing at the ring-frame point `at`, `h` high, its bell toward `u`: a gold tube with a
/// black mouthpiece and a bell.
fn little_sax(img: &mut Pic, cam: &Cam, at: [f64; 2], u: [f64; 2], h: f64, a: f64) {
    if h < 0.05 {
        return;
    }
    let foot = bold::at(cam, at[0] + u[0] * 0.1 * h, at[1] + u[1] * 0.1 * h, 0.04);
    let top = bold::at(cam, at[0] - u[0] * 0.12 * h, at[1] - u[1] * 0.12 * h, h);
    let neck = bold::at(cam, at[0] - u[0] * 0.1 * h, at[1] - u[1] * 0.1 * h, h * 0.86);
    let bell = bold::at(cam, at[0] + u[0] * 0.3 * h, at[1] + u[1] * 0.3 * h, 0.16 * h);
    let w = (bold::px_per_unit(cam, at[0], at[1], 0.0) * 0.11 * h).max(2.5);
    px::ink_line(img, top, foot, w, GOLD, a);
    px::ink_line(img, foot, bell, w * 1.2, GOLD, a);
    px::ink_disc(img, bell, w * 1.25, GOLD, a);
    px::disc(img, bell, w * 0.7, [96.0, 60.0, 20.0], a);
    px::ink_line(img, top, neck, w * 0.9, [20.0, 18.0, 24.0], a);
}

impl SoprilloSaxLook {
    /// Both balls as the try-outs leave them at `t`.
    pub(super) fn lab_state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64) {
        let k = self.k;
        let t = t.min(p.t_ko);
        if kk != k {
            // the enemy: shrunk, squeezed by the ring, its ears ringing
            for e in recent(p, k, t, 12.0) {
                let age = t - e.t;
                match e.kind.as_str() {
                    "shrink" if e.i(3) == 1 => {
                        let (secs, x) = (e.f(4), e.f(5));
                        let over = recent(p, k, t, age).any(|o| o.kind == "shrink_end" && o.t > e.t);
                        if !over && age < secs + 0.05 {
                            let u = bold::ease_out((age / 0.25).min(1.0));
                            let pop = if age < 0.25 {
                                0.12 * dmath::sin(age * 50.0) * (1.0 - u)
                            } else {
                                0.0
                            };
                            st.scale *= 1.0 + (x - 1.0) * u + pop;
                        }
                    }
                    "shrink_end" if age < 0.25 => {
                        st.scale *= 1.0 + 0.18 * dmath::sin(PI * age / 0.25);
                    }
                    "float" => {
                        // in the bubble: off the floor, bobbing
                        let over = recent(p, k, t, age).any(|o| o.kind == "pop" && o.t > e.t);
                        if !over && age < e.f(3) + 0.05 {
                            let u = bold::ease_out((age / 0.3).min(1.0));
                            st.lift += u * (0.5 + 0.07 * dmath::sin(t * 4.0));
                            st.air_bias = 1.0;
                            st.scale *= 1.0 + 0.08 * u;
                        }
                    }
                    "toy_wind" if age < e.f(5) => {
                        st.sx = Some(1.0 + 0.06 * dmath::sin(t * 40.0));
                    }
                    "toy" => {
                        // a wound-up toy waddles
                        let over = recent(p, k, t, age).any(|o| o.kind == "toy_end" && o.t > e.t);
                        if !over && age < e.f(3) {
                            let w = dmath::sin(t * TAU / (0.5 * p.show.grid.beat));
                            st.sx = Some(1.0 + 0.07 * w);
                            st.sy = Some(1.0 - 0.07 * w);
                        }
                    }
                    "repeat" if age < e.f(3) => {
                        st.sx = Some(0.86);
                        st.sy = Some(1.1);
                    }
                    "marks_pop" if age < 0.25 => {
                        let q = dmath::sin(PI * age / 0.25);
                        st.sx = Some(1.0 + 0.3 * q);
                        st.sy = Some(1.0 - 0.25 * q);
                    }
                    "ring_snap" if e.i(6) == 1 && age < 0.3 => {
                        let q = dmath::sin(PI * age / 0.3);
                        st.sx = Some(1.0 - 0.3 * q);
                        st.sy = Some(1.0 + 0.22 * q);
                    }
                    "blast" if e.i(6) == 1 => {
                        let over = recent(p, k, t, age).any(|o| o.kind == "ringing_end" && o.t > e.t);
                        if !over && age < e.f(7) {
                            st.sx = Some(1.0 + 0.05 * dmath::sin(t * 46.0));
                            st.sy = Some(1.0 - 0.05 * dmath::sin(t * 46.0));
                        }
                    }
                    _ => {}
                }
            }
            return;
        }
        let (mut base, mut small) = (1.0, 1.0);
        for e in recent(p, k, t, 1e9) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_size" => base = e.f(3),
                "tiny" => small = 1.0 + (e.f(4) - 1.0) * bold::ease_out((age / 0.2).min(1.0)),
                "tiny_end" => small = small + (1.0 - small) * bold::ease_out((age / 0.2).min(1.0)),
                _ => {}
            }
        }
        st.scale *= base * small;
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_crouch" if age < e.f(3) => {
                    let q = bold::ease_out(age / e.f(3));
                    st.sx = Some(1.0 + 0.3 * q);
                    st.sy = Some(1.0 - 0.3 * q);
                }
                "fx_leap" if age < e.f(3) => {
                    let u = age / e.f(3);
                    st.lift += e.f(4) * 4.0 * u * (1.0 - u);
                    st.air_bias = 1.0;
                    let q = (1.0 - 2.0 * u).abs();
                    st.sx = Some(1.0 - 0.12 * q);
                    st.sy = Some(1.0 + 0.16 * q);
                }
                "stomp" if age < 0.12 => {
                    st.sx = Some(1.3);
                    st.sy = Some(0.72);
                }
                "fx_rocket" if age < e.f(3) => {
                    // it pulls back like a slingshot, and shivers
                    let q = age / e.f(3);
                    st.sx = Some(1.0 + 0.25 * q);
                    st.sy = Some(1.0 - 0.22 * q);
                    st.scale *= 1.0 + 0.04 * dmath::sin(t * 60.0) * q;
                }
                "latch" => {
                    let off = recent(p, k, t, age).any(|o| o.kind == "unlatch" && o.t > e.t);
                    if !off && age < e.f(5) + 0.1 {
                        st.scale *= 1.0 + 0.1 * dmath::sin(t * 50.0).abs();
                        st.air_bias = 1.0;
                    }
                }
                _ => {}
            }
        }
    }

    /// The try-outs' marks on the floor.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let lk = super::vis::looks(p);
        let me = c.fs[k].p;
        let beat = p.show.grid.beat;
        let mut rocket_lane: Option<([f64; 2], f64, f64)> = None;
        let mut sling_lane: Option<([f64; 2], f64, f64)> = None;
        for e in recent(p, k, t, BACK).filter(|e| !super::vis::takes(lk, &e.kind)) {
            let age = t - e.t;
            match e.kind.as_str() {
                "rocket_lock" => rocket_lane = Some(([e.f(3), e.f(4)], e.f(5), e.t)),
                "rocket" => {
                    rocket_lane = None;
                    // each leg leaves a scorched line that fades
                    if age < 0.9 {
                        let a = [e.f(3), e.f(4)];
                        let b = to_rope(a, dir(e.f(5)));
                        floor::lane(ic, c, a, b, 0.2, DARKEN, 0.9 * (1.0 - age / 0.9));
                        if age < 0.12 {
                            floor::lane(ic, c, a, b, 0.3, WARM, 1.4);
                        }
                    }
                }
                "rocket_end" => rocket_lane = None,
                "ring_snap" if age < 0.5 => {
                    let (x, z, r, hit) = (e.f(3), e.f(4), e.f(5), e.i(6) == 1);
                    let u = age / 0.5;
                    if hit {
                        floor::band(ic, c, Family::Quake, x, z, r * (0.4 + 1.2 * u), 1.0 - u, c.t, WARM, 1.5);
                        floor::shade(ic, c, x, z, r, 0.6 * (1.0 - u));
                    } else {
                        floor::ring(ic, c, x, z, r * (1.0 - 0.7 * u), 0.08, DARKEN, 0.8 * (1.0 - u));
                    }
                }
                "spring" if age < 0.4 => {
                    let u = age / 0.4;
                    floor::band(
                        ic,
                        c,
                        Family::Strings,
                        e.f(3),
                        e.f(4),
                        0.3 + 1.1 * u,
                        1.0 - u,
                        c.t,
                        WARM,
                        1.5,
                    );
                }
                "fx_shrink" => {
                    // rings that close in on the soprillo from the edge of its reach
                    let (secs, reach) = (e.f(3), e.f(4));
                    if age < secs {
                        let u = age / secs;
                        floor::ring(ic, c, me[0], me[1], reach, 0.07, DARKEN, 0.5 + 0.5 * u);
                        for i in 0..3 {
                            let w = (u * 1.6 + f64::from(i) / 3.0).fract();
                            floor::ring(
                                ic,
                                c,
                                me[0],
                                me[1],
                                reach * (1.0 - 0.85 * w),
                                0.06,
                                WARM,
                                1.2 * (1.0 - w),
                            );
                        }
                    }
                }
                "shrink" if age < 0.35 => {
                    let u = age / 0.35;
                    floor::disc(ic, c, me[0], me[1], 3.3 * (1.0 - u), WARM, 0.8 * (1.0 - u));
                }
                "blast_lock" => {
                    let (x, z, aim, half, reach, secs) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
                    if age < secs {
                        let u = dir(aim);
                        let b = [x + u[0] * reach, z + u[1] * reach];
                        floor::dashes(ic, c, [x, z], b, half, 0.5, c.t * 7.0, DARKEN, 0.9);
                    }
                }
                "blast" if age < 0.45 => {
                    let (x, z, aim) = (e.f(3), e.f(4), e.f(5));
                    let u = age / 0.45;
                    for i in 0..3 {
                        let r = 0.4 + 3.4 * bold::ease_out(u) - 0.5 * f64::from(i);
                        if r > 0.2 {
                            floor::sector(ic, c, Family::Noise, x, z, r, 1.0 - u, c.t, WARM, 1.7, aim, 0.32);
                        }
                    }
                }
                "fx_leap" => {
                    // the landing mark under it: it closes as it comes down
                    let (secs, r) = (e.f(3), e.f(8));
                    if age < secs {
                        floor::target(ic, c, me[0], me[1], r, age / secs, WARM);
                        floor::shade(ic, c, me[0], me[1], r * (0.5 + 0.5 * age / secs), 0.35);
                    }
                }
                "stomp" if age < 0.45 => {
                    let (x, z, r) = (e.f(3), e.f(4), e.f(5));
                    let u = age / 0.45;
                    let big = 1.0 + 0.35 * e.i(7) as f64;
                    floor::band(
                        ic,
                        c,
                        Family::Quake,
                        x,
                        z,
                        r * (0.6 + 1.6 * big * u),
                        1.0 - u,
                        c.t,
                        WARM,
                        1.5,
                    );
                    floor::shade(ic, c, x, z, r, 0.55 * (1.0 - u));
                }
                "family" => {
                    // the six lanes: each lights a beat before its sax blows, flashes, and stays scorched a moment
                    let (ax, side, first, step) = (e.i(3) as usize, e.f(4), e.i(5), e.i(6));
                    let (wind, gap) = (e.f(7), e.f(8));
                    let w = 2.0 * A / 6.0;
                    for j in 0..6 {
                        let i = first + step * j;
                        let t_fire = e.t + wind + gap * j as f64;
                        let centre = -A + w * (i as f64 + 0.5);
                        let (mut a, mut b) = ([0.0, 0.0], [0.0, 0.0]);
                        a[ax] = side * A;
                        a[1 - ax] = centre;
                        b[ax] = -side * A;
                        b[1 - ax] = centre;
                        let left = t_fire - t;
                        if left > 0.0 && left < beat {
                            let u = 1.0 - left / beat;
                            floor::dashes(ic, c, a, b, w / 2.0, 0.6, c.t * 6.0, DARKEN, 0.3 + 0.6 * u);
                        } else if left <= 0.0 && left > -0.1 {
                            floor::lane(ic, c, a, b, w / 2.0, WARM, 1.6);
                        } else if left <= -0.1 && left > -0.6 {
                            floor::lane(ic, c, a, b, w / 2.0, DARKEN, 0.6 * (1.0 + (left + 0.1) / 0.5));
                        }
                    }
                }
                "fx_zip" if age < 0.3 => {
                    let u = age / 0.3;
                    floor::band(
                        ic,
                        c,
                        Family::Strings,
                        e.f(3),
                        e.f(4),
                        0.2 + 0.7 * u,
                        1.0 - u,
                        c.t,
                        WARM,
                        1.3,
                    );
                }
                "world" => {
                    // the floor outside the ropes goes dark
                    if let Some(a_now) = world_a(e, age)
                        && a_now < A - 1e-3
                    {
                        let (h, m) = ((A - a_now) / 2.0, (A + a_now) / 2.0);
                        for side in [-1.0, 1.0] {
                            floor::lane(ic, c, [side * m, -A], [side * m, A], h, DARKEN, 0.9);
                            floor::lane(ic, c, [-a_now, side * m], [a_now, side * m], h, DARKEN, 0.9);
                        }
                    }
                }
                "toy_bonk" | "world_zap" | "world_squeeze" if age < 0.3 => {
                    let u = age / 0.3;
                    floor::band(
                        ic,
                        c,
                        Family::Strings,
                        e.f(3),
                        e.f(4),
                        0.2 + 0.8 * u,
                        1.0 - u,
                        c.t,
                        WARM,
                        1.4,
                    );
                }
                "waltz_slam" if age < 0.45 => {
                    let u = age / 0.45;
                    floor::band(
                        ic,
                        c,
                        Family::Quake,
                        e.f(3),
                        e.f(4),
                        0.4 + 1.8 * u,
                        1.0 - u,
                        c.t,
                        WARM,
                        1.5,
                    );
                }
                "sling_lock" => sling_lane = Some(([e.f(3), e.f(4)], e.f(5), e.t)),
                "sling_shot" => sling_lane = None,
                "sling_hit" if age < 0.6 => {
                    let u = age / 0.6;
                    if e.i(5) == 1 {
                        for (n, lag) in [0.0, 0.12].into_iter().enumerate() {
                            let w = (age - lag) / 0.5;
                            if (0.0..1.0).contains(&w) {
                                let rr = 0.4 + 2.4 * bold::ease_out(w);
                                let k_in = 1.6 - 0.4 * n as f64;
                                floor::band(ic, c, Family::Quake, e.f(3), e.f(4), rr, 1.0 - w, c.t, WARM, k_in);
                            }
                        }
                        floor::shade(ic, c, e.f(3), e.f(4), 1.2, 0.7 * (1.0 - u));
                    }
                }
                _ => {}
            }
        }
        if let Some((a, aim, t0)) = rocket_lane
            && t - t0 < 1.0
        {
            let b = to_rope(a, dir(aim));
            floor::dashes(ic, c, a, b, 0.42, 0.45, c.t * 9.0, DARKEN, 0.85);
        }
        if let Some((a, aim, t0)) = sling_lane
            && t - t0 < 1.2
        {
            let b = to_rope(a, dir(aim));
            floor::lane(ic, c, a, b, 0.3, DARKEN, 0.75);
        }
    }

    /// The try-outs' marks over the picture.
    #[allow(clippy::too_many_lines)]
    pub(super) fn lab_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let lk = super::vis::looks(p);
        let t = f.t.min(p.t_ko);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let (pos, th) = (f.fs[k].p, f.fs[k].th);
        let beat = p.show.grid.beat;
        let ppu = bold::px_per_unit(cam, pos[0], pos[1], 0.0);
        let seed_of = |e: &Event| (e.t * 1000.0) as u64;

        // the things that last from one event to another
        let mut latched: Option<(f64, f64)> = None;
        let mut flying: Option<([f64; 2], f64)> = None;
        let mut lap: Option<(f64, Vec<[f64; 2]>)> = None;
        let mut lap_gone: Option<(f64, Vec<[f64; 2]>)> = None;
        let mut lap_ring: Option<([f64; 2], f64)> = None;
        let mut shrunk: Option<(f64, f64)> = None;
        let mut ringing: Option<(f64, f64)> = None;
        let mut zips: Vec<([f64; 2], f64)> = Vec::new();
        let mut tiny: Option<(f64, f64)> = None;
        let mut waltz: Option<(f64, f64)> = None;
        let mut reach: Option<f64> = None;
        let mut whirl: Option<(f64, f64, i64)> = None;
        let mut sling_aim: Option<([f64; 2], f64)> = None;
        let mut stone: Option<([f64; 2], f64, f64)> = None;
        let mut family: Option<&Event> = None;
        // round 2
        let mut world: Option<&Event> = None;
        let mut key: Option<(f64, f64, bool)> = None;
        let mut bub: Option<([f64; 2], [f64; 2], f64, f64)> = None;
        let mut bub_born = 0.0;
        let mut float: Option<(f64, f64)> = None;
        let mut warn: Option<(f64, f64)> = None;
        let mut tape: Option<&Event> = None;
        let mut fast = false;
        let mut wires: Vec<([f64; 2], [f64; 2], f64, f64)> = Vec::new();
        let mut marks = 0i64;

        for e in recent(p, k, t, BACK).filter(|e| !super::vis::takes(lk, &e.kind)) {
            let age = t - e.t;
            match e.kind.as_str() {
                // ---- EARWORM
                "latch" => latched = Some((e.t, e.f(5))),
                "unlatch" => {
                    latched = None;
                    if age < 0.35 {
                        let at = bold::at(cam, e.f(3), e.f(4), 0.6);
                        let why = e.i(5);
                        let col = if why == 1 { RED } else { CANARY };
                        if why != 0 {
                            px::ink_star(img, at, 16.0 + 70.0 * age, 7.0, 9, e.t * 5.0, col, 1.0 - age / 0.35);
                        }
                        px::chips(img, at, age, 0.35, 8, 46.0, seed_of(e), col);
                    }
                }
                "worm_miss" if age < 0.25 => {
                    if let Some(d) = me {
                        px::chips(img, d.s, age, 0.25, 4, 26.0, seed_of(e), bold::WHITE);
                    }
                }
                // ---- POCKET ROCKET
                "fx_rocket" => {
                    let secs = e.f(3);
                    if age < secs
                        && let Some(d) = me
                    {
                        // sparks fizz behind it while it winds up
                        let back = bold::at(cam, pos[0] - 0.5 * dmath::cos(th), pos[1] - 0.5 * dmath::sin(th), 0.5);
                        let n = 2 + (6.0 * age / secs) as u64;
                        px::chips(
                            img,
                            back,
                            (age * 7.0).fract() * 0.15,
                            0.15,
                            n,
                            30.0,
                            f.f as u64,
                            bold::GOLD,
                        );
                        px::ink_ring(img, d.s, d.rp * (1.5 - 0.4 * age / secs), 2.5, CANARY, age / secs);
                    }
                }
                "rocket_lock" => {
                    if let Some(o) = foe
                        && age < 0.6
                    {
                        px::brackets(img, o.s, o.rp * 1.15, 3.5, RED, 1.0);
                    }
                }
                "rocket" => flying = Some(([e.f(3), e.f(4)], e.t)),
                "rocket_end" => {
                    flying = None;
                    if age < 0.5 {
                        let at = bold::at(cam, e.f(3), e.f(4), 0.4);
                        px::chips(img, at, age, 0.5, 9, 50.0, seed_of(e), bold::INK);
                        // it sits dazed: little stars turn over its head
                        if let Some(d) = me {
                            for i in 0..3 {
                                let a = t * 6.0 + f64::from(i) * TAU / 3.0;
                                let q = (
                                    d.s.0 + d.rp * 0.8 * dmath::cos(a),
                                    d.s.1 - d.rp * 1.2 + 5.0 * dmath::sin(a),
                                );
                                px::ink_star(img, q, 6.0, 2.5, 5, a, bold::GOLD, 1.0);
                            }
                        }
                    }
                }
                // ---- RUN RINGS
                "fx_lap" => {
                    lap = Some((e.t, Vec::new()));
                    lap_gone = None;
                    lap_ring = Some(([e.f(6), e.f(7)], e.f(4)));
                }
                "fx_lap_pt" => {
                    if let Some(l) = &mut lap {
                        l.1.push([e.f(3), e.f(4)]);
                    }
                }
                "ring_snap" => {
                    let pts = lap.take().map(|l| l.1).unwrap_or_default();
                    let (x, z, r, hit) = (e.f(3), e.f(4), e.f(5), e.i(6) == 1);
                    if age < 0.4 {
                        // the drawn ring snaps shut: it pulls tight on what is inside
                        let u = bold::ease_out((age / 0.14).min(1.0));
                        let tight = if hit { 0.62 / r.max(0.3) } else { 0.1 };
                        let s = 1.0 + (tight - 1.0) * u;
                        let line: Vec<(f64, f64)> = pts
                            .iter()
                            .chain(pts.first())
                            .map(|q| bold::at(cam, x + (q[0] - x) * s, z + (q[1] - z) * s, 0.06))
                            .collect();
                        let a = 1.0 - (age / 0.4) * (age / 0.4);
                        px::ink_polyline(img, &line, 5.0, if hit { CANARY } else { bold::WHITE }, a);
                        let at = bold::at(cam, x, z, 0.5);
                        if hit && age > 0.1 {
                            let w = (age - 0.1) / 0.3;
                            px::ink_star(img, at, 20.0 + 80.0 * w, 9.0, 10, e.t * 3.0, bold::WHITE, 1.0 - w);
                            px::chips(img, at, age - 0.1, 0.3, 12, 70.0, seed_of(e), CANARY);
                        }
                    }
                }
                "ring_break" => {
                    if let Some(l) = lap.take() {
                        lap_gone = Some((e.t, l.1));
                    }
                }
                // ---- COMES RIGHT BACK
                "spring" => {
                    flying = Some(([e.f(3), e.f(4)], e.t));
                    if age < 0.3 {
                        // the rope gives and throws it: a zigzag coil at the rope
                        let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                        let u = age / 0.3;
                        let coil: Vec<(f64, f64)> = (0..=8)
                            .map(|i| {
                                let s = f64::from(i) / 8.0;
                                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                                (
                                    at.0 - e.f(5) * 46.0 * s * (1.0 - u) + side * 9.0 * e.f(6),
                                    at.1 - e.f(6) * 30.0 * s * (1.0 - u) + side * 9.0 * e.f(5),
                                )
                            })
                            .collect();
                        px::ink_polyline(img, &coil, 3.0, bold::WHITE, 1.0 - u);
                        px::ink_star(img, at, 12.0 + 40.0 * u, 5.0, 8, e.t * 4.0, CANARY, 1.0 - u);
                    }
                }
                "spring_end" => flying = None,
                // ---- the styles
                "fx_dart" if age < 0.2 => {
                    let u = age / 0.2;
                    let q0 = bold::at(cam, e.f(3), e.f(4), 0.45);
                    let q1 = bold::at(cam, e.f(5), e.f(6), 0.45);
                    let from = (q0.0 + (q1.0 - q0.0) * u, q0.1 + (q1.1 - q0.1) * u);
                    px::line(img, from, q1, 6.0 * (1.0 - u), CANARY, 0.8 * (1.0 - u));
                    px::line(img, from, q1, 2.0, bold::WHITE, 1.0 - u);
                    px::chips(img, q0, age, 0.2, 3, 18.0, seed_of(e), bold::INK);
                }
                // ---- YOUR OWN SIZE
                "fx_shrink" => {
                    let secs = e.f(3);
                    reach = (age < secs).then_some(e.f(4));
                    if age < secs
                        && let Some(d) = me
                    {
                        // it puffs itself up to its full 33 centimetres
                        let u = age / secs;
                        px::ink_ring(img, d.s, d.rp * (1.2 + 0.5 * u), 2.0 + 2.0 * u, CANARY, 0.5 + 0.5 * u);
                    }
                }
                "shrink" => {
                    reach = None;
                    if e.i(3) == 1 {
                        shrunk = Some((e.t, e.f(4)));
                    }
                    if age < 0.3
                        && let Some(d) = me
                    {
                        px::ink_ring(
                            img,
                            d.s,
                            d.rp * (1.0 + 6.0 * age),
                            4.0 * (1.0 - age / 0.3),
                            CANARY,
                            1.0 - age / 0.3,
                        );
                    }
                }
                "shrink_end" => {
                    shrunk = None;
                    if age < 0.3
                        && let Some(o) = foe
                    {
                        px::ink_ring(img, o.s, o.rp * (0.7 + 1.5 * age), 3.0, bold::WHITE, 1.0 - age / 0.3);
                        px::chips(img, o.s, age, 0.3, 8, 50.0, seed_of(e), CANARY);
                    }
                }
                // ---- EARS RINGING
                "fx_blast" => {
                    // the breath in: two lines from its bell that swing with its aim until it locks
                    let secs = e.f(3);
                    let locked = recent(p, k, t, age).any(|o| o.kind == "blast_lock" && o.t >= e.t);
                    if age < secs && !locked {
                        let u = age / secs;
                        for sg in [-1.0, 1.0] {
                            let d = dir(th + sg * 0.26);
                            let q0 = bold::at(cam, pos[0] + d[0] * 0.3, pos[1] + d[1] * 0.3, 0.05);
                            let q1 = bold::at(cam, pos[0] + d[0] * 3.4, pos[1] + d[1] * 3.4, 0.05);
                            px::ink_line(img, q0, q1, 2.0, CANARY, 0.4 + 0.6 * u);
                        }
                    }
                }
                "blast_lock" => {
                    let (aim, half, far, secs) = (e.f(5), e.f(6), e.f(7), e.f(8));
                    if age < secs {
                        let n = [-dmath::sin(aim), dmath::cos(aim)];
                        let d = dir(aim);
                        for sg in [-1.0, 1.0] {
                            let q0 = bold::at(cam, e.f(3) + n[0] * sg * half, e.f(4) + n[1] * sg * half, 0.05);
                            let q1 = bold::at(
                                cam,
                                e.f(3) + d[0] * far + n[0] * sg * half,
                                e.f(4) + d[1] * far + n[1] * sg * half,
                                0.05,
                            );
                            px::ink_line(img, q0, q1, 3.0, RED, 1.0);
                        }
                    }
                }
                "blast" => {
                    if e.i(6) == 1 {
                        ringing = Some((e.t, e.f(7)));
                    }
                    if age < 0.35 {
                        // the shriek: jagged arcs racing out of the bell
                        let (x, z, aim) = (e.f(3), e.f(4), e.f(5));
                        let u = age / 0.35;
                        for i in 0..4 {
                            let r = 0.3 + 3.6 * bold::ease_out(u) - 0.45 * f64::from(i);
                            if r > 0.25 {
                                let arc: Vec<(f64, f64)> = (0..=14)
                                    .map(|j| {
                                        let a = aim - 0.3 + 0.6 * f64::from(j) / 14.0;
                                        let rr = r + if j % 2 == 0 { 0.09 } else { -0.09 };
                                        bold::at(cam, x + rr * dmath::cos(a), z + rr * dmath::sin(a), 0.5)
                                    })
                                    .collect();
                                px::ink_polyline(img, &arc, 4.0 - 0.7 * f64::from(i), bold::WHITE, 1.0 - u);
                            }
                        }
                    }
                }
                "ringing_end" => ringing = None,
                // ---- OCTAVE LEAP
                "fx_leap" => {
                    let secs = e.f(3);
                    if age < secs {
                        // the mark under it, red once it has locked, and an 8 over its head on the way up
                        let locked = secs - age < 0.3 * beat;
                        let ring = world_ring(cam, pos[0], pos[1], 0.03, e.f(8));
                        px::ink_polyline(img, &ring, 3.0, if locked { RED } else { CANARY }, 1.0);
                        if age < 0.25 {
                            let from = bold::at(cam, e.f(6), e.f(7), 0.1);
                            px::chips(img, from, age, 0.25, 6, 36.0, seed_of(e), bold::WHITE);
                            for i in 0..2 {
                                let y = from.1 - 14.0 - 16.0 * f64::from(i) - 60.0 * age;
                                let v = [(from.0 - 10.0, y + 8.0), (from.0, y), (from.0 + 10.0, y + 8.0)];
                                px::ink_polyline(img, &v, 3.0, CANARY, 1.0 - age / 0.25);
                            }
                        }
                    }
                }
                "stomp" if age < 0.4 => {
                    let (x, z, hit, n) = (e.f(3), e.f(4), e.i(6) == 1, e.i(7));
                    let at = bold::at(cam, x, z, 0.2);
                    let u = age / 0.4;
                    let big = 1.0 + 0.3 * n as f64;
                    if hit {
                        px::ink_star(
                            img,
                            at,
                            big * (18.0 + 70.0 * u),
                            8.0,
                            10,
                            e.t * 3.0,
                            bold::WHITE,
                            1.0 - u,
                        );
                    }
                    let ring = world_ring(cam, x, z, 0.04, e.f(5) * (0.8 + 1.4 * big * bold::ease_out(u)));
                    px::ink_polyline(img, &ring, 4.0 * (1.0 - u) + 0.5, CANARY, 1.0 - u);
                    px::chips(img, at, age, 0.4, 8 + 3 * n as u64, 50.0 * big, seed_of(e), bold::INK);
                }
                // ---- THE WHOLE FAMILY
                "family" => family = Some(e),
                // ---- 33 CENTIMETRES
                "tiny" => {
                    tiny = Some((e.t, e.f(3)));
                    fast = e.i(7) >= 4;
                    marks = 0;
                    wires.clear();
                    zips.clear();
                    zips.push(([e.f(5), e.f(6)], e.t));
                    if age < 0.3
                        && let Some(d) = me
                    {
                        px::ink_ring(img, d.s, 60.0 * (1.0 - age / 0.3) + d.rp, 3.0, CANARY, 1.0);
                    }
                }
                "fx_zip" => {
                    zips.push(([e.f(3), e.f(4)], e.t));
                    if age < 0.2 {
                        let at = bold::at(cam, e.f(3), e.f(4), 0.4);
                        px::ink_star(
                            img,
                            at,
                            8.0 + 30.0 * age / 0.2,
                            4.0,
                            6,
                            e.t * 9.0,
                            bold::WHITE,
                            1.0 - age / 0.2,
                        );
                    }
                }
                "tiny_end" => {
                    tiny = None;
                    if age < 0.3
                        && let Some(d) = me
                    {
                        px::ink_ring(img, d.s, d.rp * (0.4 + 3.0 * age), 3.0, CANARY, 1.0 - age / 0.3);
                    }
                }
                // ---- the fast speck's tripwires and tally
                "wire" => wires.push(([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.t, e.f(7))),
                "wire_hit" => {
                    let q = [e.f(3), e.f(4)];
                    // the wire that went off is the one the point lies on
                    let on = |w: &([f64; 2], [f64; 2], f64, f64)| {
                        let (ax, ay, bx, by) = (w.0[0], w.0[1], w.1[0], w.1[1]);
                        let (vx, vy) = (bx - ax, by - ay);
                        let n2 = (vx * vx + vy * vy).max(1e-9);
                        let u = (((q[0] - ax) * vx + (q[1] - ay) * vy) / n2).clamp(0.0, 1.0);
                        dmath::hypot(ax + u * vx - q[0], ay + u * vy - q[1]) < 0.03
                    };
                    if let Some(i) = wires.iter().position(on) {
                        wires.remove(i);
                    }
                    if age < 0.22 {
                        let at = bold::at(cam, q[0], q[1], 0.3);
                        px::ink_star(
                            img,
                            at,
                            8.0 + 36.0 * age / 0.22,
                            4.0,
                            6,
                            e.t * 7.0,
                            CANARY,
                            1.0 - age / 0.22,
                        );
                    }
                }
                "mark" => marks = e.i(3),
                "marks_pop" => {
                    marks = 0;
                    if age < 0.45 {
                        let (u, n) = (age / 0.45, e.i(5).min(16) as f64);
                        let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                        px::ink_star(
                            img,
                            at,
                            30.0 + (90.0 + 8.0 * n) * u,
                            14.0,
                            12,
                            e.t * 3.0,
                            bold::WHITE,
                            1.0 - u,
                        );
                        px::ink_star(img, at, 16.0 + (50.0 + 4.0 * n) * u, 7.0, 8, e.t * 5.0, CANARY, 1.0 - u);
                        px::ink_ring(img, at, 20.0 + 160.0 * u, 5.0 * (1.0 - u), CANARY, 1.0 - u);
                        px::chips(
                            img,
                            at,
                            age,
                            0.45,
                            10 + e.i(5).min(16) as u64,
                            120.0,
                            seed_of(e),
                            CANARY,
                        );
                    }
                }
                // ---- SMALL WORLD
                "world" => world = Some(e),
                "world_end" => world = None,
                "world_squeeze" if age < 0.3 => {
                    let u = age / 0.3;
                    let at = bold::at(cam, e.f(3), e.f(4), 0.4);
                    px::ink_star(img, at, 20.0 + 90.0 * u, 10.0, 10, e.t * 3.0, bold::WHITE, 1.0 - u);
                    px::chips(img, at, age, 0.3, 10, 70.0, seed_of(e), CANARY);
                }
                "world_zap" if age < 0.22 => {
                    let u = age / 0.22;
                    let at = bold::at(cam, e.f(3), e.f(4), 0.4);
                    px::ink_star(img, at, 10.0 + 44.0 * u, 5.0, 7, e.t * 7.0, CANARY, 1.0 - u);
                    px::chips(img, at, age, 0.22, 5, 40.0, seed_of(e), bold::WHITE);
                }
                // ---- WIND-UP TOY
                "toy_wind" => key = Some((e.t, e.f(5), true)),
                "toy" => key = Some((e.t, e.f(3), false)),
                "toy_end" | "toy_miss" => key = None,
                "toy_bonk" if age < 0.3 => {
                    let u = age / 0.3;
                    let at = bold::at(cam, e.f(3), e.f(4), 0.4);
                    px::ink_star(img, at, 14.0 + 60.0 * u, 7.0, 8, e.t * 5.0, bold::WHITE, 1.0 - u);
                    px::chips(img, at, age, 0.3, 7, 60.0, seed_of(e), GOLD);
                }
                // ---- HELIUM
                "fx_bubble" => {
                    if age < e.f(3)
                        && let Some(d) = me
                    {
                        // the bubble swells at its bell
                        let u = age / e.f(3);
                        let q = (
                            d.s.0 + d.rp * 1.15 * dmath::cos(th),
                            d.s.1 - d.rp * 1.15 * dmath::sin(th) * 0.5,
                        );
                        px::ink_ring(img, q, 3.0 + 0.45 * ppu * u, 2.0, bold::WHITE, 0.9);
                    }
                }
                "bubble" => {
                    bub = Some(([e.f(3), e.f(4)], [e.f(3), e.f(4)], e.t, e.t));
                    bub_born = e.t;
                }
                "fx_bub_pt" => {
                    if let Some(b) = &mut bub {
                        *b = (b.1, [e.f(3), e.f(4)], b.3, e.t);
                    }
                }
                "bubble_miss" => {
                    bub = None;
                    if age < 0.25 {
                        let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                        px::chips(img, at, age, 0.25, 8, 45.0, seed_of(e), bold::WHITE);
                    }
                }
                "float" => {
                    bub = None;
                    float = Some((e.t, e.f(3)));
                }
                "pop" => {
                    float = None;
                    if age < 0.35 {
                        let u = age / 0.35;
                        let at = bold::at(cam, e.f(3), e.f(4), 0.6);
                        px::ink_star(img, at, 24.0 + 90.0 * u, 12.0, 11, e.t * 3.0, bold::WHITE, 1.0 - u);
                        px::chips(img, at, age, 0.35, 14, 100.0, seed_of(e), bold::WHITE);
                    }
                }
                // ---- ON REPEAT
                "fx_repeat" => warn = Some((e.t, e.f(3))),
                "repeat" => {
                    warn = None;
                    tape = Some(e);
                }
                "repeat_end" => {
                    tape = None;
                    if age < 0.35 {
                        let u = age / 0.35;
                        let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                        px::ink_star(img, at, 22.0 + 90.0 * u, 11.0, 10, e.t * 3.0, bold::WHITE, 1.0 - u);
                        px::chips(img, at, age, 0.35, 10, 80.0, seed_of(e), CANARY);
                    }
                }
                "repeat_break" => {
                    warn = None;
                    tape = None;
                }
                // ---- WALTZING
                "waltz" => waltz = Some((e.t, e.f(3))),
                "waltz_slam" if age < 0.35 => {
                    let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                    let u = age / 0.35;
                    px::ink_star(img, at, 20.0 + 80.0 * u, 9.0, 10, e.t * 3.0, bold::WHITE, 1.0 - u);
                    px::chips(img, at, age, 0.35, 10, 60.0, seed_of(e), ROSE);
                }
                "waltz_end" | "waltz_miss" => waltz = None,
                // ---- DAVID AND GOLIATH
                "sling" => {
                    whirl = Some((e.t, e.f(4), e.i(3)));
                    sling_aim = None;
                    stone = None;
                }
                "sling_lock" => sling_aim = Some(([e.f(3), e.f(4)], e.f(5))),
                "sling_shot" => {
                    whirl = None;
                    sling_aim = None;
                    stone = Some(([e.f(3), e.f(4)], e.f(5), e.t));
                }
                "sling_hit" => {
                    stone = None;
                    if age < 0.5 {
                        let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                        let u = age / 0.5;
                        if e.i(5) == 1 {
                            px::ink_star(img, at, 30.0 + 130.0 * u, 14.0, 12, e.t * 3.0, bold::WHITE, 1.0 - u);
                            px::ink_star(img, at, 16.0 + 60.0 * u, 7.0, 8, e.t * 5.0, CANARY, 1.0 - u);
                            px::chips(img, at, age, 0.5, 18, 110.0, seed_of(e), STONE);
                        } else {
                            px::chips(img, at, age, 0.3, 6, 40.0, seed_of(e), STONE);
                        }
                    }
                }
                _ => {}
            }
        }

        // ---- EARWORM: it sits on the enemy and trills into its ear
        if let Some((t0, secs)) = latched
            && t - t0 < secs + 0.1
            && let (Some(d), Some(o)) = (me, foe)
        {
            let age = t - t0;
            // notes fly off the enemy's far side, one a trill, and jagged lines buzz between the two
            for i in 0..4 {
                let born = (age / (0.25 * beat)).floor() - f64::from(i);
                if born < 0.0 {
                    continue;
                }
                let a_n = age - born * 0.25 * beat;
                if a_n < 0.5 {
                    let ang = born * 2.4 + 0.7;
                    let far = o.rp * (1.1 + 1.6 * a_n);
                    let q = (
                        o.s.0 + far * dmath::cos(ang),
                        o.s.1 - far * dmath::sin(ang).abs() - 10.0,
                    );
                    px::note(img, q, CANARY, 1.0 - a_n / 0.5);
                }
            }
            let (dx, dy) = (o.s.0 - d.s.0, o.s.1 - d.s.1);
            let len = dmath::hypot(dx, dy).max(1.0);
            let (ux, uy) = (dx / len, dy / len);
            for sg in [-1.0, 1.0] {
                let zig: Vec<(f64, f64)> = (0..=5)
                    .map(|j| {
                        let s = d.rp * 0.6 + (o.rp * 0.9) * f64::from(j) / 5.0;
                        let w = sg * (6.0 + 3.0 * f64::from(j)) + if (j + f.f as i32) % 2 == 0 { 4.0 } else { -4.0 };
                        (d.s.0 + ux * s - uy * w, d.s.1 + uy * s + ux * w)
                    })
                    .collect();
                px::ink_polyline(img, &zig, 2.0, bold::WHITE, 0.95);
            }
            // how long it has left: an arc round it that runs out
            let left = (1.0 - age / secs).clamp(0.0, 1.0);
            px::ink_arc(
                img,
                d.s,
                d.rp * 1.35,
                3.0,
                -PI / 2.0,
                -PI / 2.0 + TAU * left,
                CANARY,
                1.0,
            );
        }

        // ---- the rocket and the spring: speed lines and a flame behind it
        if let Some((from, t0)) = flying
            && let Some(d) = me
            && t - t0 < 1.2
        {
            let q0 = bold::at(cam, from[0], from[1], 0.45);
            let (dx, dy) = (d.s.0 - q0.0, d.s.1 - q0.1);
            let len = dmath::hypot(dx, dy);
            if len > 4.0 {
                let (ux, uy) = (dx / len, dy / len);
                let tail = len.min(170.0);
                let back = (d.s.0 - ux * tail, d.s.1 - uy * tail);
                px::line(img, back, d.s, d.rp * 1.1, bold::GOLD, 0.45);
                px::line(
                    img,
                    (d.s.0 - ux * tail * 0.55, d.s.1 - uy * tail * 0.55),
                    d.s,
                    d.rp * 0.6,
                    bold::WHITE,
                    0.8,
                );
                px::speed_lines(img, d.s, d.rp, (ux, uy), 70.0, 6, bold::INK, 0.9);
            }
        }

        // ---- RUN RINGS: the line it draws on the floor behind it
        if let (Some(_), Some((c, r))) = (&lap, lap_ring) {
            // where the ring will close: thin dashes ahead of it
            for j in 0..16 {
                let a0 = f64::from(j) * TAU / 16.0 + t * 0.8;
                let dash = world_arc(cam, c[0], c[1], 0.04, r, a0, a0 + TAU / 40.0, 3);
                px::polyline(img, &dash, 2.0, bold::INK, 0.55);
            }
        }
        if let Some((_, pts)) = &lap
            && pts.len() > 1
        {
            let mut line: Vec<(f64, f64)> = pts.iter().map(|q| bold::at(cam, q[0], q[1], 0.05)).collect();
            line.push(bold::at(cam, pos[0], pos[1], 0.05));
            px::ink_polyline(img, &line, 4.5, CANARY, 1.0);
            // the open end: where it has to get back to
            let q0 = line[0];
            px::ink_disc(img, q0, 6.0 + 2.0 * dmath::sin(t * 14.0), RED, 1.0);
        }
        if let Some((t0, pts)) = &lap_gone {
            let age = t - t0;
            if age < 0.3 && pts.len() > 1 {
                let line: Vec<(f64, f64)> = pts.iter().map(|q| bold::at(cam, q[0], q[1], 0.05)).collect();
                px::polyline(img, &line, 3.0, bold::INK, 0.7 * (1.0 - age / 0.3));
            }
        }

        // ---- YOUR OWN SIZE: the reach while it winds up, and the shrunk enemy's clock
        if let Some(r) = reach {
            let ring = world_ring(cam, pos[0], pos[1], 0.04, r);
            px::ink_polyline(img, &ring, 2.5, CANARY, 0.9);
        }
        if let Some((t0, secs)) = shrunk
            && let Some(o) = foe
        {
            let age = t - t0;
            if age < secs {
                let left = 1.0 - age / secs;
                px::ink_arc(
                    img,
                    o.s,
                    o.rp * 1.4 + 6.0,
                    3.5,
                    -PI / 2.0,
                    -PI / 2.0 + TAU * left,
                    CANARY,
                    1.0,
                );
                // four arrows that squeeze it
                for i in 0..4 {
                    let a = f64::from(i) * PI / 2.0 + PI / 4.0;
                    let pulse = 4.0 * dmath::sin(t * 8.0);
                    let far = o.rp * 1.4 + 26.0 + pulse;
                    let q0 = (o.s.0 + far * dmath::cos(a), o.s.1 + far * dmath::sin(a));
                    let q1 = (
                        o.s.0 + (far - 16.0) * dmath::cos(a),
                        o.s.1 + (far - 16.0) * dmath::sin(a),
                    );
                    px::ink_arrow(img, q0, q1, 3.0, 8.0, CANARY, if age < 0.6 { 1.0 } else { 0.55 });
                }
            }
        }

        // ---- EARS RINGING: zigzags off the enemy's head and its clock
        if let Some((t0, secs)) = ringing
            && let Some(o) = foe
        {
            let age = t - t0;
            if age < secs {
                for sg in [-1.0, 1.0] {
                    for i in 0..3 {
                        let x0 = o.s.0 + sg * (o.rp * 1.05 + 9.0 * f64::from(i));
                        let h = o.rp * (0.5 - 0.1 * f64::from(i));
                        let wob = 3.0 * dmath::sin(t * 30.0 + f64::from(i));
                        let zig: Vec<(f64, f64)> = (0..=4)
                            .map(|j| {
                                let y = o.s.1 - h + 2.0 * h * f64::from(j) / 4.0;
                                (x0 + if j % 2 == 0 { -3.5 } else { 3.5 } + wob, y)
                            })
                            .collect();
                        px::ink_polyline(img, &zig, 2.0, bold::WHITE, 1.0);
                    }
                }
                let left = 1.0 - age / secs;
                px::ink_arc(
                    img,
                    o.s,
                    o.rp * 1.5 + 30.0,
                    3.0,
                    -PI / 2.0,
                    -PI / 2.0 + TAU * left,
                    RED,
                    1.0,
                );
            }
        }

        // ---- THE WHOLE FAMILY: six saxes in size order along the rope, each blowing its lane
        if let Some(e) = family {
            let (ax, side, first, step) = (e.i(3) as usize, e.f(4), e.i(5), e.i(6));
            let (wind, gap) = (e.f(7), e.f(8));
            let w = 2.0 * A / 6.0;
            let age = t - e.t;
            let total = wind + gap * 5.0 + 0.6;
            if age < total {
                for j in 0..6 {
                    let i = first + step * j;
                    let t_fire = e.t + wind + gap * j as f64;
                    let mut at = [0.0, 0.0];
                    at[ax] = side * (A + 0.12);
                    at[1 - ax] = -A + w * (i as f64 + 0.5);
                    let mut u = [0.0, 0.0];
                    u[ax] = -side;
                    // each stands up a beat before it blows and sinks after
                    let up = bold::ease_out(((t - (t_fire - beat)) / 0.2).clamp(0.0, 1.0));
                    let down = ((t - t_fire - 0.35) / 0.2).clamp(0.0, 1.0);
                    let h = (0.5 + 0.22 * j as f64) * up * (1.0 - down);
                    let kick = if (t - t_fire).abs() < 0.08 { 1.15 } else { 1.0 };
                    little_sax(img, cam, at, u, h * kick, 1.0);
                    let since = t - t_fire;
                    if (0.0..0.22).contains(&since) {
                        // its note: a bar of gold right across the ring, fatter for the bigger horn
                        let fade = 1.0 - since / 0.22;
                        let half = w * (0.2 + 0.05 * j as f64) * fade;
                        let n = [-u[1], u[0]];
                        let far = 2.0 * A + 0.1;
                        let quad = [
                            bold::at(cam, at[0] + n[0] * half, at[1] + n[1] * half, 0.3),
                            bold::at(cam, at[0] - n[0] * half, at[1] - n[1] * half, 0.3),
                            bold::at(
                                cam,
                                at[0] + u[0] * far - n[0] * half,
                                at[1] + u[1] * far - n[1] * half,
                                0.3,
                            ),
                            bold::at(
                                cam,
                                at[0] + u[0] * far + n[0] * half,
                                at[1] + u[1] * far + n[1] * half,
                                0.3,
                            ),
                        ];
                        px::ink_poly(
                            img,
                            &quad,
                            if since < 0.07 { bold::WHITE } else { bold::GOLD },
                            fade.max(0.3),
                        );
                    }
                }
            }
        }

        // ---- SMALL WORLD: the ropes, where they are now
        if let Some(e) = world
            && let Some(a) = world_a(e, t - e.t)
            && a < A - 1e-3
        {
            let closing = t - e.t < e.f(3);
            for y in [0.22, 0.5] {
                let c: Vec<(f64, f64)> = [(-a, -a), (a, -a), (a, a), (-a, a), (-a, -a)]
                    .iter()
                    .map(|q| bold::at(cam, q.0, q.1, y))
                    .collect();
                px::ink_polyline(img, &c, if closing { 4.0 } else { 3.0 }, CANARY, 1.0);
            }
            for q in [(-a, -a), (a, -a), (a, a), (-a, a)] {
                let (lo, hi) = (bold::at(cam, q.0, q.1, 0.0), bold::at(cam, q.0, q.1, 0.62));
                px::ink_line(img, lo, hi, 5.0, bold::WHITE, 1.0);
                px::ink_disc(img, hi, 4.0, CANARY, 1.0);
            }
            if closing {
                // the ropes on the move: ticks that run in from the old ropes
                let u = (t - e.t) / e.f(3);
                for side in [-1.0, 1.0] {
                    for i in 0..3 {
                        let z = (f64::from(i) - 1.0) * a * 0.6;
                        let out = a + (A - a) * 0.5;
                        px::ink_arrow(
                            img,
                            bold::at(cam, side * out, z, 0.3),
                            bold::at(cam, side * (a + 0.08), z, 0.3),
                            3.0,
                            8.0,
                            CANARY,
                            0.5 + 0.5 * u,
                        );
                        px::ink_arrow(
                            img,
                            bold::at(cam, z, side * out, 0.3),
                            bold::at(cam, z, side * (a + 0.08), 0.3),
                            3.0,
                            8.0,
                            CANARY,
                            0.5 + 0.5 * u,
                        );
                    }
                }
            }
        }

        // ---- WIND-UP TOY: the key in the enemy's back, turning
        if let Some((t0, secs, winding)) = key
            && t - t0 < secs + 0.05
            && let Some(o) = foe
        {
            let age = t - t0;
            // it turns fast while it is wound, then with the march, slower as it runs down
            let left = 1.0 - age / secs;
            let spin = if winding {
                age * 26.0
            } else {
                -(secs * 9.0) * (1.0 - left * left)
            };
            let root = (o.s.0, o.s.1 - o.rp * 0.9);
            let top = (o.s.0, o.s.1 - o.rp * 1.75);
            px::ink_line(img, root, top, 6.0, GOLD, 1.0);
            let w = o.rp * 0.6 * dmath::cos(spin);
            for sg in [-1.0, 1.0] {
                let wing = (top.0 + sg * w, top.1 - 2.0);
                px::ink_line(img, top, wing, 5.0, GOLD, 1.0);
                px::ink_ring(
                    img,
                    wing,
                    (o.rp * 0.3 * dmath::cos(spin).abs()).max(3.0),
                    4.0,
                    GOLD,
                    1.0,
                );
            }
            if !winding {
                px::arc(
                    img,
                    o.s,
                    o.rp + 9.0,
                    3.0,
                    -PI / 2.0,
                    -PI / 2.0 + TAU * left,
                    bold::WHITE,
                    1.0,
                );
                if (age / (0.5 * beat)).fract() < 0.5 {
                    px::note(
                        img,
                        (
                            o.s.0 + o.rp * 1.2,
                            o.s.1 - o.rp * 1.2 - 14.0 * (age / (0.5 * beat)).fract(),
                        ),
                        GOLD,
                        1.0,
                    );
                }
            }
        }

        // ---- HELIUM: the bubble on its way, and the enemy inside it
        if let Some((p0, p1, t_a, t_b)) = bub {
            // it drifts on from its last two drawn points
            let dtp = (t_b - t_a).max(1e-3);
            let u = ((t - t_b) / dtp).clamp(0.0, 1.5);
            let at = bold::at(cam, p1[0] + (p1[0] - p0[0]) * u, p1[1] + (p1[1] - p0[1]) * u, 0.55);
            // it swells for its first beat
            let grown = 0.45 + 0.55 * ((t - bub_born) / beat).clamp(0.0, 1.0);
            let r = 0.5 * ppu * grown * (1.0 + 0.05 * dmath::sin(t * 9.0));
            px::disc(img, at, r, bold::WHITE, 0.16);
            px::ink_ring(img, at, r, 2.5, bold::WHITE, 0.95);
            px::arc(img, at, r * 0.72, 3.0, -2.4, -1.5, bold::WHITE, 0.95);
        }
        if let Some((t0, secs)) = float
            && t - t0 < secs + 0.05
            && let Some(o) = foe
        {
            let age = t - t0;
            let r = o.rp * 1.22;
            px::disc(img, o.s, r, bold::WHITE, 0.14);
            px::ink_ring(img, o.s, r, 3.0, bold::WHITE, 0.95);
            px::arc(img, o.s, r * 0.76, 4.0, -2.4, -1.5, bold::WHITE, 0.95);
            // its string hangs down and sways
            let string: Vec<(f64, f64)> = (0..=6)
                .map(|i| {
                    let v = f64::from(i) / 6.0;
                    (
                        o.s.0 + 5.0 * dmath::sin(t * 4.0 + v * 4.0) * v,
                        o.s.1 + r + v * o.rp * 0.9,
                    )
                })
                .collect();
            px::ink_polyline(img, &string, 2.0, bold::WHITE, 0.95);
            let left = 1.0 - age / secs;
            px::arc(img, o.s, r + 9.0, 3.0, -PI / 2.0, -PI / 2.0 + TAU * left, CANARY, 1.0);
        }

        // ---- ON REPEAT: the tape symbol over the enemy, and the way back
        let rewind = |img: &mut Pic, c: (f64, f64), sz: f64, a: f64| {
            for dx in [0.0, sz * 1.1] {
                let x = c.0 - sz * 1.05 + dx;
                px::ink_poly(
                    img,
                    &[(x, c.1), (x + sz, c.1 - sz * 0.8), (x + sz, c.1 + sz * 0.8)],
                    CANARY,
                    a,
                );
            }
        };
        if let Some((t0, secs)) = warn
            && t - t0 < secs + 0.3
            && let Some(o) = foe
        {
            let age = t - t0;
            let u = (age / secs).min(1.0);
            px::ink_ring(img, o.s, o.rp * (1.9 - 0.7 * u), 3.0, CANARY, 0.6 + 0.4 * u);
            if (age * 8.0).fract() < 0.6 {
                rewind(img, (o.s.0, o.s.1 - o.rp * 1.6), 9.0, 1.0);
            }
        }
        if let Some(e) = tape
            && t - e.t < e.f(3) + 0.05
        {
            let age = t - e.t;
            let n = (e.fields.len() - 4) / 2;
            let u = (age / e.f(3)).min(1.0);
            // the way back, as dots: the ones behind it are gone
            let pts: Vec<(f64, f64)> = (0..n)
                .map(|i| bold::at(cam, e.f(4 + 2 * i), e.f(5 + 2 * i), 0.1))
                .collect();
            let done = (u * (n.max(1) - 1) as f64) as usize;
            if pts.len() > done + 1 {
                px::ink_polyline(img, &pts[done..], 2.0, bold::WHITE, 0.8);
            }
            for (i, q) in pts.iter().enumerate().skip(done) {
                px::ink_disc(img, *q, if i + 1 == n { 6.0 } else { 3.0 }, CANARY, 1.0);
            }
            if let Some(o) = foe {
                rewind(img, (o.s.0, o.s.1 - o.rp * 1.6), 11.0, 1.0);
                // the picture tears a little, like a tape wound back
                for i in 0..3 {
                    let y = o.s.1 - o.rp + 2.0 * o.rp * ((t * 7.0 + f64::from(i) * 0.37).fract());
                    px::line(
                        img,
                        (o.s.0 - o.rp * 1.3, y),
                        (o.s.0 + o.rp * 1.3, y),
                        2.0,
                        bold::WHITE,
                        0.7,
                    );
                }
            }
        }

        // ---- the fast speck's tripwires and its tally round the enemy
        for w in &wires {
            let age = t - w.2;
            if age < w.3 {
                let (a, b) = (bold::at(cam, w.0[0], w.0[1], 0.06), bold::at(cam, w.1[0], w.1[1], 0.06));
                let armed = age > 0.3 * beat;
                let fade = ((w.3 - age) / 0.25).min(1.0);
                if armed {
                    px::ink_line(img, a, b, 2.5, CANARY, fade);
                } else {
                    px::line(img, a, b, 2.5, CANARY, 0.45);
                }
            }
        }
        if marks > 0
            && let Some(o) = foe
        {
            for i in 0..marks.min(24) {
                let a = -PI / 2.0 + TAU * i as f64 / 16.0;
                let far = o.rp + 10.0 + if i >= 16 { 9.0 } else { 0.0 };
                let q = (o.s.0 + far * dmath::cos(a), o.s.1 + far * dmath::sin(a));
                px::ink_disc(img, q, 3.5, CANARY, 1.0);
            }
        }

        // ---- 33 CENTIMETRES: the speck's trail from bounce to bounce, and its clock
        if let Some((t0, secs)) = tiny {
            let age = t - t0;
            if age < secs + 0.05 {
                let mut line: Vec<(f64, f64)> = zips
                    .iter()
                    .filter(|z| t - z.1 < if fast { 0.3 } else { 0.45 })
                    .map(|z| bold::at(cam, z.0[0], z.0[1], 0.45))
                    .collect();
                if let Some(d) = me {
                    line.push(d.s);
                    if line.len() > 1 && fast {
                        // at this speed it is a streak of light
                        px::polyline(img, &line, 13.0, CANARY, 0.45);
                        px::polyline(img, &line, 6.0, CANARY, 0.9);
                        px::polyline(img, &line, 2.5, bold::WHITE, 1.0);
                    } else if line.len() > 1 {
                        px::polyline(img, &line, 7.0, CANARY, 0.55);
                        px::polyline(img, &line, 2.5, bold::WHITE, 0.95);
                    }
                    // a ring round the speck so the eye can follow it
                    px::ink_ring(img, d.s, d.rp + 9.0, 2.5, CANARY, 1.0);
                    let left = 1.0 - age / secs;
                    px::arc(
                        img,
                        d.s,
                        d.rp + 16.0,
                        3.0,
                        -PI / 2.0,
                        -PI / 2.0 + TAU * left,
                        bold::WHITE,
                        1.0,
                    );
                }
            }
        }

        // ---- WALTZING: one two three over the pair, and notes round them
        if let Some((t0, bar)) = waltz
            && let (Some(d), Some(o)) = (me, foe)
        {
            let age = t - t0;
            if age < bar * 4.0 + 0.1 {
                let mid = ((d.s.0 + o.s.0) / 2.0, d.s.1.min(o.s.1) - o.rp * 1.5);
                let count = ((age / bar).fract() * 3.0).floor() as i32;
                for i in 0..3 {
                    let q = (mid.0 + 22.0 * f64::from(i - 1), mid.1);
                    let on = i == count;
                    px::ink_disc(
                        img,
                        q,
                        if on { 9.0 } else { 5.0 },
                        if on && i == 0 { RED } else { ROSE },
                        1.0,
                    );
                }
                for i in 0..3 {
                    let a = age * 3.0 + f64::from(i) * TAU / 3.0;
                    let q = (o.s.0 + o.rp * 1.5 * dmath::cos(a), o.s.1 + o.rp * 1.1 * dmath::sin(a));
                    px::note(img, q, ROSE, 1.0);
                }
                px::ink_line(img, d.s, o.s, 3.0, ROSE, 0.9);
            }
        }

        // ---- DAVID AND GOLIATH: the sling whirls, locks and lets go
        if let Some((t0, secs, n)) = whirl
            && let Some(d) = me
        {
            let age = t - t0;
            if age < secs + 0.05 {
                let u = (age / secs).min(1.0);
                // faster and faster, a wider circle each turn
                let a = TAU * (1.2 * u + 2.6 * u * u) * 1.5;
                let r = d.rp * (1.25 + 0.5 * u);
                let q = (d.s.0 + r * dmath::cos(a), d.s.1 + r * 0.55 * dmath::sin(a) - d.rp * 0.2);
                for back in 1..5 {
                    let ab = a - 0.22 * f64::from(back) * (0.5 + u);
                    let qb = (
                        d.s.0 + r * dmath::cos(ab),
                        d.s.1 + r * 0.55 * dmath::sin(ab) - d.rp * 0.2,
                    );
                    px::disc(img, qb, 5.0, STONE, 0.5 - 0.1 * f64::from(back));
                }
                px::ink_line(img, d.s, q, 2.0, [90.0, 60.0, 30.0], 1.0);
                px::ink_disc(img, q, 6.5, STONE, 1.0);
                // which stone it is: pips over its head
                for i in 0..3 {
                    let pip = (d.s.0 + 13.0 * f64::from(i - 1), d.s.1 - d.rp * 1.9);
                    px::ink_disc(
                        img,
                        pip,
                        4.0,
                        if i64::from(i) >= n - 1 { STONE } else { bold::INK },
                        1.0,
                    );
                }
            }
        }
        if let Some((from, aim)) = sling_aim {
            let u = dir(aim);
            let b = to_rope(from, u);
            px::ink_line(
                img,
                bold::at(cam, from[0], from[1], 0.3),
                bold::at(cam, b[0], b[1], 0.3),
                2.0,
                RED,
                0.9,
            );
            if let Some(o) = foe {
                px::brackets(img, o.s, o.rp * 1.15, 3.5, RED, 1.0);
            }
        }
        if let Some((from, aim, t0)) = stone {
            let age = t - t0;
            let u = dir(aim);
            let far = STONE_SPEED * age;
            let at = [from[0] + u[0] * far, from[1] + u[1] * far];
            if at[0].abs() < A + 0.3 && at[1].abs() < A + 0.3 {
                let q = bold::at(cam, at[0], at[1], 0.5);
                let tail = bold::at(cam, at[0] - u[0] * far.min(1.6), at[1] - u[1] * far.min(1.6), 0.5);
                px::line(img, tail, q, 7.0, bold::WHITE, 0.7);
                px::speed_lines(img, q, 9.0, (q.0 - tail.0, q.1 - tail.1), 60.0, 5, bold::INK, 0.9);
                px::ink_disc(img, q, 0.1 * ppu, STONE, 1.0);
            }
        }
    }
}
