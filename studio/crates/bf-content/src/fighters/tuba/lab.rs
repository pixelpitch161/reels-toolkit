//! TUBA's rework try-outs in the bold picture: what the engine's workbench (`bf_sim::brain::tuba`) sends as
//! `fx_*` events, drawn with the Tuba's own brass, floor rings and painter items, so each idea of the Tuba's page
//! looks as it would in the app. It goes with the workbench once the picks are built.
//!
//! - `fx_ring`: a ring on the floor (a stomp's shock, a landing mark, the subsonic pull, dust, a clang).
//! - `fx_arc`: a blast that goes one way (the gust, a bass wave).
//! - `fx_shot` / `fx_stop`: a smoke ring or a bass note in flight.
//! - `fx_pen` / `fx_pen_end`: the brass pen.
//! - `fx_hop`: the tuba in the air (a stomp's hop, the belly flop).

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::V3;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{self, R_BALL as R};

use super::bold::{draw_plate, mix, screen_right};
use super::{BRASS, BRASS_HI, TubaLook, ring_pts};

/// How far back the try-outs' events are looked for, in seconds.
const BACK: f64 = 8.0;
/// The pen: how many plates stand in its ring, how tall, and how long one takes to come up and to fall.
const PEN_PLATES: usize = 14;
const PEN_H: f64 = 1.15;
const PEN_UP: f64 = 0.16;
const PEN_DOWN: f64 = 0.3;
/// The smoke of a smoke ring.
const SMOKE: V3 = [232.0, 232.0, 244.0];

/// One painter item of the try-outs.
pub(super) enum LItem {
    /// A plate of the pen (as BRASS WALL's).
    Plate([f64; 2], [f64; 2], [f64; 2], f64, f64, V3),
    /// A smoke ring: where, which way it flies, its radius.
    Smoke([f64; 2], [f64; 2], f64),
    /// A bass note: where, which way it flies, how far through its bob it is.
    Note([f64; 2], [f64; 2], f64),
}

/// A thing in flight at a frame's time.
struct Flying {
    p: [f64; 2],
    v: [f64; 2],
    r: f64,
    style: i64,
    age: f64,
}

/// The fighter's events of the last `back` seconds, with their places in the recording.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = (usize, &Event)> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1]
        .iter()
        .enumerate()
        .filter(move |(_, e)| e.who() == Some(k))
        .map(move |(i, e)| (i0 + i, e))
}

impl TubaLook {
    /// The smoke rings and bass notes in the air at `t`.
    fn lab_flying(&self, p: &PictureCtx, t: f64) -> Vec<Flying> {
        let k = self.k;
        let i1 = p.ev_t.partition_point(|&te| te <= t);
        let mut out = Vec::new();
        for (i, e) in recent(p, k, t, BACK) {
            if e.kind != "fx_shot" {
                continue;
            }
            let (id, secs) = (e.i(3), e.f(10));
            let age = t - e.t;
            if age > secs {
                continue;
            }
            let stopped = p.rec.events[i + 1..i1]
                .iter()
                .any(|s| s.kind == "fx_stop" && s.who() == Some(k) && s.i(3) == id);
            if stopped {
                continue;
            }
            let u = (age / secs.max(1e-6)).clamp(0.0, 1.0);
            out.push(Flying {
                p: [e.f(4) + e.f(6) * age, e.f(5) + e.f(7) * age],
                v: [e.f(6), e.f(7)],
                r: e.f(8) + (e.f(9) - e.f(8)) * u,
                style: e.i(11),
                age,
            });
        }
        out
    }

    /// The pen standing at `t`: its event, and how long ago it ended (`None`: it still stands).
    pub(super) fn lab_pen<'a>(&self, p: &'a PictureCtx, t: f64) -> Option<(&'a Event, Option<f64>)> {
        let k = self.k;
        let i1 = p.ev_t.partition_point(|&te| te <= t);
        let (i, e) = recent(p, k, t, 12.0).filter(|(_, e)| e.kind == "fx_pen").last()?;
        let end = p.rec.events[i + 1..i1]
            .iter()
            .find(|s| s.kind == "fx_pen_end" && s.who() == Some(k))
            .map(|s| t - s.t);
        if end.is_some_and(|d| d > PEN_DOWN) {
            return None;
        }
        Some((e, end))
    }

    /// The tuba's hop at `t`: how far through it (0 to 1), its height and whether it is the belly flop.
    fn lab_hop(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64, bool, f64)> {
        recent(p, self.k, t, 4.0)
            .filter(|(_, e)| e.kind == "fx_hop")
            .last()
            .map(|(_, e)| ((t - e.t) / e.f(3).max(1e-6), e.f(4), e.i(5) == 1, t - e.t - e.f(3)))
    }

    /// The hop lifts the ball; the landing squashes it.
    pub(super) fn lab_state(&self, p: &PictureCtx, st: &mut BallState, t: f64) {
        let Some((u, h, flop, after)) = self.lab_hop(p, t) else {
            return;
        };
        if (0.0..1.0).contains(&u) {
            st.lift += if flop {
                // up fast, hang over its shadow, and down like a stone
                let up = bold::ease_out(u / 0.16);
                let down = bold::ease_in((u - 0.9) / 0.1);
                h * up * (1.0 - down) + 0.06 * dmath::sin(t * 9.0) * up
            } else {
                h * dmath::sin(dmath::PI * u)
            };
            st.air_bias = 1.0;
        } else if (0.0..0.2).contains(&after) {
            let q = 1.0 - after / 0.2;
            st.sx = Some(1.0 + 0.3 * q);
            st.sy = Some(1.0 - 0.28 * q);
        }
    }

    /// The try-outs on the floor.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let k = self.k;
        if c.t >= p.t_ko {
            return;
        }
        let tint = bold::light(p.col[k]);
        let gold = bold::light(bold::GOLD);
        for (_, e) in recent(p, k, c.t, BACK) {
            let age = c.t - e.t;
            match e.kind.as_str() {
                "fx_ring" if !(self.vis.u != 0 && e.i(8) <= 1) => {
                    let (x, z, r0, r1, secs, style) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.i(8));
                    let u = age / secs.max(1e-6);
                    if !(0.0..1.0).contains(&u) {
                        continue;
                    }
                    match style {
                        // a shock ring: the floor lifts in tiles, and a second ring follows
                        0 => {
                            for (lag, kk) in [(0.0, 1.5), (0.22, 0.8)] {
                                let w = u - lag;
                                if w > 0.0 {
                                    let r = r0 + (r1 - r0) * bold::ease_out(w);
                                    floor::band(ic, c, Family::Quake, x, z, r, 1.0 - w, c.t, tint, kk);
                                }
                            }
                        }
                        // a landing mark: the floor under it darkens and the mark closes in
                        1 => {
                            floor::shade(ic, c, x, z, r1, 0.4 * (u * 4.0).min(1.0));
                            floor::target(ic, c, x, z, r1, u, gold);
                        }
                        // a pull: rings fall in to the middle, and dashes race in from all round
                        2 => {
                            for j in 0..3 {
                                let ph = (age * 2.4 + f64::from(j) / 3.0).rem_euclid(1.0);
                                let r = r0 + (r1 - r0) * ph;
                                floor::ring(ic, c, x, z, r, 0.06, tint, 0.9 * dmath::sin(dmath::PI * ph));
                            }
                            for j in 0..8 {
                                let a = dmath::TAU * f64::from(j) / 8.0 + 0.3;
                                let from = [x + dmath::cos(a) * r0, z + dmath::sin(a) * r0];
                                let to = [x + dmath::cos(a) * 0.5, z + dmath::sin(a) * 0.5];
                                floor::dashes(ic, c, from, to, 0.05, 0.4, c.t * 7.0 + f64::from(j) * 0.4, tint, 0.7);
                            }
                        }
                        // dust
                        3 => {
                            let r = r0 + (r1 - r0) * bold::ease_out(u);
                            floor::band(ic, c, Family::Air, x, z, r, 1.0 - u, c.t, [1.0, 1.0, 1.0], 0.9);
                        }
                        // a clang: brass rings
                        _ => {
                            let r = r0 + (r1 - r0) * bold::ease_out(u);
                            floor::band(ic, c, Family::Brass, x, z, r, 1.0 - u, c.t, tint, 1.2);
                        }
                    }
                }
                "fx_arc" if !(self.vis.g != 0 && e.i(10) == 0) => {
                    let (x, z, ang, half) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let (r0, r1, secs, style) = (e.f(7), e.f(8), e.f(9), e.i(10));
                    let u = age / secs.max(1e-6);
                    if !(0.0..1.0).contains(&u) {
                        continue;
                    }
                    if style == 1 {
                        // a bass wave: stacked brass bands, the floor shaking behind them
                        let r = r0 + (r1 - r0) * u;
                        floor::sector(ic, c, Family::Brass, x, z, r, 1.0 - u * u, c.t, tint, 1.7, ang, half);
                        if r > 0.7 {
                            floor::sector(
                                ic,
                                c,
                                Family::Quake,
                                x,
                                z,
                                r - 0.55,
                                0.8 * (1.0 - u),
                                c.t,
                                tint,
                                0.9,
                                ang,
                                half,
                            );
                        }
                    } else {
                        // a gust: puffs of air, three deep
                        for (lag, kk) in [(0.0, 1.3), (0.15, 0.9), (0.3, 0.6)] {
                            let w = u - lag;
                            if w > 0.0 {
                                let r = r0 + (r1 - r0) * bold::ease_out(w);
                                floor::sector(
                                    ic,
                                    c,
                                    Family::Air,
                                    x,
                                    z,
                                    r,
                                    1.0 - w,
                                    c.t,
                                    [1.1, 1.1, 1.25],
                                    kk,
                                    ang,
                                    half,
                                );
                            }
                        }
                    }
                }
                "fx_hop" if e.i(5) == 1 && self.vis.u == 0 => {
                    // the belly flop: the tuba's shadow, growing as it hangs, with a ring that follows it
                    let u = age / e.f(3).max(1e-6);
                    if (0.0..1.0).contains(&u) {
                        let at = c.fs[k].p;
                        let r = e.f(8);
                        floor::shade(ic, c, at[0], at[1], r * (0.55 + 0.4 * u), 0.5);
                        floor::ring(
                            ic,
                            c,
                            at[0],
                            at[1],
                            r,
                            0.05,
                            tint,
                            0.5 + 0.4 * dmath::sin(c.t * 14.0).abs(),
                        );
                    }
                }
                _ => {}
            }
        }
        if let Some((e, end)) = self.lab_pen(p, c.t)
            && self.vis.b == 0
        {
            // the pen's ring on the floor
            let fade = end.map_or(1.0, |d| 1.0 - d / PEN_DOWN);
            floor::ring(ic, c, e.f(3), e.f(4), e.f(5), 0.05, gold, 0.8 * fade);
        }
        for s in self.lab_flying(p, c.t) {
            floor::shade(ic, c, s.p[0], s.p[1], s.r * 0.8, 0.28);
        }
    }

    /// The pen's plates and the things in flight, among what stands in the ring.
    pub(super) fn lab_items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        if !f.in_fight || f.t >= p.t_ko {
            return out;
        }
        let k = self.k;
        let depth = |x: f64, z: f64| f.cam.depth(&[scene::to_world(x, z, 0.3)])[0];
        if let Some((e, end)) = self.lab_pen(p, f.t)
            && self.vis.b == 0
        {
            let (cx, cz, rad, half) = (e.f(3), e.f(4), e.f(5), e.f(7));
            let age = f.t - e.t;
            // the door: the plates on the tuba's side drop while it breathes in
            let me = f.fs[k].p;
            let gap = dmath::atan2(me[1] - cz, me[0] - cx);
            let fresh = self.oom_at(f.t).is_some_and(|o| o.t0 >= e.t - 1e-6);
            let open = self.inhaling(f.t).filter(|_| fresh).map_or(0.0, |(_, kk)| kk);
            let right = screen_right(f.cam, cx, cz);
            let clang = bold::since(p, k, &["clang"], f.t, 0.2);
            for j in 0..PEN_PLATES {
                let a = gap + dmath::TAU * (j as f64 + 0.5) / PEN_PLATES as f64;
                let off = ((a - gap + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI).abs();
                let door = if off < half { open } else { 0.0 };
                let dir = [dmath::cos(a), dmath::sin(a)];
                // they shoot up out of the floor one after another round the ring, and tip outward when it ends
                let up = bold::ease_out((age - 0.012 * j as f64) / PEN_UP);
                let (tip, gone) = end.map_or((0.0, 0.0), |d| {
                    (
                        bold::ease_in(d / (PEN_DOWN * 0.6)),
                        ((d - PEN_DOWN * 0.6) / (PEN_DOWN * 0.4)).clamp(0.0, 1.0),
                    )
                });
                let tip = tip.max(door);
                let h = PEN_H * up * (1.0 - gone) * (1.0 - 0.75 * door);
                if h < 0.03 {
                    continue;
                }
                let at = [cx + dir[0] * rad, cz + dir[1] * rad];
                let flash = clang.map_or(0.0, |(ago, q)| {
                    let d = dmath::hypot(q.f(3) - at[0], q.f(4) - at[1]);
                    if d < 0.7 { 1.0 - ago / 0.2 } else { 0.0 }
                });
                let fresh = (1.0 - (age - PEN_UP) / 0.12).clamp(0.0, 1.0) * up;
                let col = mix(mix(BRASS, BRASS_HI, fresh), bold::WHITE, flash);
                out.push((depth(at[0], at[1]), Box::new(LItem::Plate(at, dir, right, h, tip, col))));
            }
        }
        for s in self.lab_flying(p, f.t) {
            let n = dmath::hypot(s.v[0], s.v[1]).max(1e-9);
            let d = [s.v[0] / n, s.v[1] / n];
            let item = if s.style == 1 {
                LItem::Note(s.p, d, s.age)
            } else {
                LItem::Smoke(s.p, d, s.r)
            };
            out.push((depth(s.p[0], s.p[1]), Box::new(item)));
        }
        out
    }

    /// Draws one of the try-outs' painter items; `false` when the payload is not one.
    pub(super) fn lab_draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) -> bool {
        let cam = f.cam;
        let col = p.col[self.k];
        match payload.downcast_ref::<LItem>() {
            Some(&LItem::Plate(c, out, right, h, tip, pc)) => draw_plate(fr, cam, c, out, right, h, tip, pc),
            Some(&LItem::Smoke(c, d, r)) => {
                // an upright ring facing the way it flies, a thinner one inside it, wobbling as it grows
                let y = (r + 0.08).max(R);
                let axis = scene::to_world(d[0], d[1], 0.0);
                let wob = 1.0 + 0.05 * dmath::sin(f.t * 17.0);
                let centre = scene::to_world(c[0], c[1], y);
                let mut ring = ring_pts(centre, axis, r * wob, 22);
                ring.push(ring[0]);
                bold::thick_line(fr, cam, &ring, SMOKE, 7);
                // the puff it leaves behind
                let trail = scene::to_world(c[0] - d[0] * 0.5, c[1] - d[1] * 0.5, y);
                let mut puff = ring_pts(trail, axis, r * 0.5, 14);
                puff.push(puff[0]);
                fr.line(cam, &puff, SMOKE, 2);
                let back = scene::to_world(c[0] - d[0] * 0.16, c[1] - d[1] * 0.16, y);
                let mut inner = ring_pts(back, axis, r * 0.72 / wob, 18);
                inner.push(inner[0]);
                fr.line(cam, &inner, bold::pale(col), 2);
            }
            Some(&LItem::Note(c, d, age)) => {
                // a fat note: its head, a stem and a flag that trails behind
                let y = R * 0.8 + 0.1 * dmath::sin(age * 16.0).abs();
                let head = scene::to_world(c[0], c[1], y);
                bold::blob(fr, cam, head, 0.3, col);
                let right = screen_right(cam, c[0], c[1]);
                let stem = |s: f64, v: f64| scene::to_world(c[0] + right[0] * s, c[1] + right[1] * s, y + v);
                bold::thick_line(fr, cam, &[stem(0.24, 0.05), stem(0.24, 0.95)], BRASS_HI, 3);
                let flag = scene::to_world(
                    c[0] + right[0] * 0.24 - d[0] * 0.34,
                    c[1] + right[1] * 0.24 - d[1] * 0.34,
                    y + 0.66,
                );
                bold::thick_line(fr, cam, &[stem(0.24, 0.95), flag], BRASS_HI, 3);
            }
            None => return false,
        }
        true
    }

    /// The try-outs' crisp marks over the graded picture.
    pub(super) fn lab_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let k = self.k;
        let (cam, t) = (f.cam, f.t);
        let col = bold::pale(p.col[k]);
        let st = &f.fs[k];
        let beat = p.show.grid.beat;
        for (_, e) in recent(p, k, t, 2.0 * beat + 0.5) {
            let age = t - e.t;
            let seed = (e.t * 977.0) as u64;
            match e.kind.as_str() {
                "stomp" | "flop" => {
                    let big = e.kind == "flop";
                    let life = if big { 0.55 } else { 0.4 };
                    let c = bold::at(cam, e.f(3), e.f(4), 0.1);
                    if age < life {
                        let u = age / life;
                        let n = if big { 22 } else { 14 };
                        px::chips(img, c, age, life, n, if big { 110.0 } else { 70.0 }, seed, col);
                        if u < 0.35 {
                            let v = u / 0.35;
                            let out = bold::ease_out(v);
                            let k_ = if big { 1.6 } else { 1.0 };
                            px::star(
                                img,
                                c,
                                k_ * (14.0 + 34.0 * out),
                                k_ * (5.0 + 10.0 * out),
                                8,
                                0.2,
                                bold::WHITE,
                                1.0 - v,
                            );
                        }
                    }
                    if big && age < 2.0 * beat {
                        // winded: three little stars go round its head until it has its breath back
                        if let Some(d) = drawn.iter().find(|d| d.k == k) {
                            let fade = (1.0 - age / (2.0 * beat)).clamp(0.0, 1.0).sqrt();
                            for j in 0..3 {
                                let a = t * 6.0 + dmath::TAU * f64::from(j) / 3.0;
                                let c = (
                                    d.s.0 + dmath::cos(a) * d.rp * 0.9,
                                    d.s.1 - d.rp * 1.25 + dmath::sin(a) * d.rp * 0.25,
                                );
                                px::star(img, c, 7.0, 3.0, 5, a, bold::GOLD, fade);
                            }
                        }
                    }
                }
                "clang" if age < 0.25 => {
                    let u = age / 0.25;
                    let c = bold::at(cam, e.f(3), e.f(4), R);
                    let out = bold::ease_out(u);
                    px::star(
                        img,
                        c,
                        10.0 + 26.0 * out,
                        4.0 + 8.0 * out,
                        6,
                        u * 0.5,
                        bold::GOLD,
                        1.0 - u,
                    );
                    px::ring(img, c, 12.0 + 40.0 * out, 2.5 * (1.0 - u) + 0.5, bold::WHITE, 1.0 - u);
                }
                "fx_stop" if age < 0.28 => {
                    let u = age / 0.28;
                    let c = bold::at(cam, e.f(4), e.f(5), R);
                    if e.i(6) == 1 {
                        px::ring(
                            img,
                            c,
                            10.0 + 44.0 * bold::ease_out(u),
                            3.0 * (1.0 - u) + 0.5,
                            bold::WHITE,
                            1.0 - u,
                        );
                        px::chips(img, c, age, 0.28, 9, 46.0, seed, col);
                    } else {
                        px::ring(img, c, 6.0 + 16.0 * u, 1.5, bold::WHITE, 0.6 * (1.0 - u));
                    }
                }
                "gust" if age < 0.3 && st.vis && self.vis.g == 0 => {
                    // streaks of air shoot out of the bell
                    let th = e.f(3);
                    let m = super::mouth_of(st.p, st.th);
                    let u = age / 0.3;
                    for j in 0..9u64 {
                        let a = th + (px::rnd(j, seed) - 0.5) * 1.3;
                        let d0 = 0.3 + 2.6 * bold::ease_out(u) * (0.6 + 0.4 * px::rnd(j, 5));
                        let d1 = d0 + 0.5;
                        let y = R * (0.5 + 0.8 * px::rnd(j, 11));
                        let at = |d: f64| bold::at(cam, m[0] + dmath::cos(a) * d, m[1] + dmath::sin(a) * d, y);
                        px::ink_line(img, at(d0), at(d1), 2.0, bold::WHITE, 1.0 - u);
                    }
                }
                "bass_note" | "bass_wave" | "puff" if age < 0.3 && st.vis => {
                    // the bell kicks: a ring pops off its mouth
                    let m = super::mouth_of(st.p, st.th);
                    let u = age / 0.3;
                    let c = bold::at(cam, m[0], m[1], R);
                    px::ink_ring(
                        img,
                        c,
                        9.0 + 22.0 * bold::ease_out(u),
                        3.0 * (1.0 - u) + 0.8,
                        BRASS_HI,
                        1.0 - u,
                    );
                }
                _ => {}
            }
        }
    }
}
