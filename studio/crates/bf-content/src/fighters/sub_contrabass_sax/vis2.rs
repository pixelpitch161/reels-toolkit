//! SUB-CONTRABASS SAX's looks, second half (see `vis.rs`): 13 METRES (`YM`), WORLD RECORD (`YW`) and 164 YEARS
//! (`YY`).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::lab::{BACK, CHALK, DARKEN, RED, WARM, digits, dir, plate_c, recent, tower, world_ring};
use super::look::{KEYS, LACQUER, SubContrabassSaxLook};
use super::vis::{FIRE, arc_pts, inside, jag, on_ball, puff, runs};

/// Light that undoes `DARKEN`.
const UNDARK: V3 = [0.55, 0.55, 0.45];
/// A ribbon's red.
const RIBBON: V3 = [214.0, 44.0, 52.0];
/// A tape measure's yellow.
const TAPE: V3 = [250.0, 214.0, 62.0];

/// How far the lane from `from` along `d` runs before it meets the ropes.
fn lane_reach(from: [f64; 2], d: [f64; 2]) -> f64 {
    let mut far = 9.0_f64;
    for ax in 0..2 {
        if d[ax].abs() > 1e-6 {
            far = far.min(((A * d[ax].signum() - from[ax]) / d[ax]).max(0.0));
        }
    }
    far
}

/// Points every quarter unit from `a` to `b`, added to `out`.
fn line_pts(out: &mut Vec<[f64; 2]>, a: [f64; 2], b: [f64; 2]) {
    let len = dmath::hypot(b[0] - a[0], b[1] - a[1]);
    let n = (len / 0.25).ceil().max(1.0) as usize;
    for i in 0..=n {
        let u = i as f64 / n as f64;
        out.push([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]);
    }
}

/// An old film over the whole picture, with strength `k`.
fn film(img: &mut Pic, k: f64, t: f64) {
    let (w, h) = img.size();
    let slot = (t * 12.0).floor() as u64;
    let flick = 1.0 - 0.09 * k * px::rnd(slot, 0);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            img.grey(x, y, 0.94 * k);
            img.mix(x, y, [176.0, 128.0, 70.0], 0.2 * k);
            img.dim(x, y, flick);
        }
    }
    let (wf, hf) = (w as f64, h as f64);
    for j in 0..4u64 {
        if px::rnd(slot, 20 + j) < 0.6 {
            let x = px::rnd(slot, 10 + j) * wf;
            px::line(img, (x, 0.0), (x + 3.0, hf), 1.2, bold::WHITE, 0.3 * k);
        }
    }
    for j in 0..12u64 {
        let c = (px::rnd(slot, 40 + j) * wf, px::rnd(slot, 60 + j) * hf);
        px::disc(img, c, 1.0 + 2.5 * px::rnd(slot, 80 + j), LACQUER, 0.6 * k);
    }
    px::dim_outside(
        img,
        (wf / 2.0, hf / 2.0),
        0.4 * hf,
        0.28 * hf,
        1.0 - 0.55 * k,
        &|x, y| ((x * 7 + y * 13) % 16) as f64 / 16.0,
    );
}

impl SubContrabassSaxLook {
    // ---- 13 METRES

    #[allow(clippy::too_many_arguments)]
    pub(super) fn far_canvas(
        &self,
        ic: &mut [V3],
        c: &CanvasCtx<'_>,
        e: &Event,
        age: f64,
        me: [f64; 2],
        look: u8,
        beat: f64,
    ) {
        let (secs, r0) = (e.f(3), e.f(4));
        if age >= secs {
            return;
        }
        let k_in = (age / 0.3).min(1.0) * ((secs - age) / 0.3).min(1.0);
        let ph = (age / (0.5 * beat)).fract();
        let pulse = (1.0 - ph / 0.5).max(0.0);
        let slot = (age / (0.5 * beat)).floor() as u64;
        let calm = |q: [f64; 2], pad: f64| dmath::hypot(q[0] - me[0], q[1] - me[1]) < r0 + pad;
        match look {
            1 => {
                // EARTHQUAKE: the floor breaks into slabs that jump, between cracks
                for cx in 0..4u64 {
                    for cz in 0..4u64 {
                        let q = [-2.25 + 1.5 * cx as f64, -2.25 + 1.5 * cz as f64];
                        if calm(q, 0.55) {
                            continue;
                        }
                        let up = px::rnd(slot, cx * 4 + cz) > 0.5;
                        let tint = if up { [0.42, 0.36, 0.2] } else { DARKEN };
                        let k = if up { 0.8 * pulse } else { 0.75 * (0.45 + 0.55 * pulse) };
                        floor::lane(ic, c, [q[0] - 0.32, q[1]], [q[0] + 0.32, q[1]], 0.66, tint, k * k_in);
                    }
                }
                for line in 0..3u64 {
                    let at = -1.5 + 1.5 * line as f64;
                    for i in 0..8u64 {
                        let (s0, s1) = (-A + 0.75 * i as f64, -A + 0.75 * (i + 1) as f64);
                        let (j0, j1) = (0.16 * (px::rnd(line, i) - 0.5), 0.16 * (px::rnd(line, i + 1) - 0.5));
                        for ax in 0..2 {
                            let (mut a, mut b) = ([0.0, 0.0], [0.0, 0.0]);
                            a[ax] = at + j0;
                            b[ax] = at + j1;
                            a[1 - ax] = s0;
                            b[1 - ax] = s1;
                            if !calm([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], 0.15) {
                                floor::lane(ic, c, a, b, 0.07, DARKEN, 1.7 * k_in);
                            }
                        }
                    }
                }
                floor::disc(ic, c, me[0], me[1], r0, [0.35, 0.3, 0.12], 0.5 * k_in);
                floor::ring(ic, c, me[0], me[1], r0, 0.07, WARM, 1.1 * k_in);
            }
            2 => {
                // RIPPLES: the floor is water, and ring after ring rolls out from the calm round the sax
                for i in 0..7 {
                    let r = r0 + ((age * 1.6 + f64::from(i) * 0.7) % 4.9);
                    let fade = 1.0 - (r - r0) / 4.9;
                    floor::ring(ic, c, me[0], me[1], r - 0.17, 0.13, DARKEN, 1.2 * fade * k_in);
                }
                floor::disc(ic, c, me[0], me[1], r0, [0.3, 0.26, 0.1], 0.5 * k_in);
            }
            _ => {
                // SUBWOOFER: the lights go down and the whole floor is a speaker, pumping on every eighth
                floor::disc(ic, c, 0.0, 0.0, 9.0, DARKEN, 1.45 * k_in);
                floor::disc(ic, c, me[0], me[1], r0, UNDARK, 1.45 * k_in);
                floor::disc(
                    ic,
                    c,
                    me[0],
                    me[1],
                    r0,
                    [0.5, 0.4, 0.12],
                    0.7 * k_in * (0.55 + 0.45 * pulse),
                );
                for i in 1..=5 {
                    let r = r0 + f64::from(i) * 0.72 + 0.16 * pulse;
                    floor::ring(ic, c, me[0], me[1], r, 0.07, WARM, 1.5 * k_in * (0.45 + 0.55 * pulse));
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn far_ink(
        &self,
        img: &mut Pic,
        f: &FrameCtx<'_>,
        e: &Event,
        age: f64,
        look: u8,
        beat: f64,
        drawn: &[DrawnBall],
    ) {
        let (secs, r0) = (e.f(3), e.f(4));
        if age >= secs {
            return;
        }
        let (cam, k) = (f.cam, self.k);
        let pos = f.fs[k].p;
        let k_in = (age / 0.3).min(1.0) * ((secs - age) / 0.3).min(1.0);
        let ph = (age / (0.5 * beat)).fract();
        let pulse = (1.0 - ph / 0.5).max(0.0);
        let slot = (age / (0.5 * beat)).floor() as u64;
        // the calm circle's edge
        for run in runs(cam, &arc_pts(pos[0], pos[1], r0, 0.0, TAU, 56), 0.03, drawn) {
            px::ink_polyline(img, &run, 2.5 + 2.5 * pulse, bold::GOLD, k_in);
        }
        match look {
            1 => {
                // grit and dust jump off the cracks on every shake
                for a in 0..5u64 {
                    for b in 0..5u64 {
                        let q = [-A + 1.5 * a as f64, -A + 1.5 * b as f64];
                        let q = [q[0].clamp(-A + 0.2, A - 0.2), q[1].clamp(-A + 0.2, A - 0.2)];
                        if dmath::hypot(q[0] - pos[0], q[1] - pos[1]) < r0 + 0.35 {
                            continue;
                        }
                        let id = a * 5 + b;
                        for j in 0..3u64 {
                            let off = [
                                0.5 * (px::rnd(slot + id, j) - 0.5),
                                0.5 * (px::rnd(slot + id, j + 9) - 0.5),
                            ];
                            let h = (0.25 + 0.4 * px::rnd(id, j)) * dmath::sin(PI * ph);
                            let at = bold::at(cam, q[0] + off[0], q[1] + off[1], h);
                            if !on_ball(drawn, at, 1.0) {
                                px::ink_disc(img, at, 2.6, if j == 0 { KEYS } else { LACQUER }, k_in);
                            }
                        }
                        if ph < 0.4 && px::rnd(slot, id + 50) > 0.45 {
                            let at = bold::at(cam, q[0], q[1], 0.1 + 0.4 * ph);
                            if !on_ball(drawn, at, 1.1) {
                                let ppu = bold::px_per_unit(cam, q[0], q[1], 0.0);
                                puff(img, at, (0.1 + 0.3 * ph) * ppu, (1.0 - ph / 0.4) * k_in);
                            }
                        }
                    }
                }
            }
            2 => {
                for i in 0..7 {
                    let r = r0 + ((age * 1.6 + f64::from(i) * 0.7) % 4.9);
                    let fade = 1.0 - (r - r0) / 4.9;
                    for run in runs(cam, &arc_pts(pos[0], pos[1], r, 0.0, TAU, 72), 0.03, drawn) {
                        px::ink_polyline(img, &run, 1.5 + 4.0 * fade, bold::WHITE, k_in * (0.35 + 0.65 * fade));
                    }
                }
            }
            _ => {
                for i in 1..=5 {
                    let r = r0 + f64::from(i) * 0.72 + 0.16 * pulse;
                    for run in runs(cam, &arc_pts(pos[0], pos[1], r, 0.0, TAU, 72), 0.03, drawn) {
                        px::polyline(img, &run, 1.5 + 2.0 * pulse, bold::GOLD, k_in * (0.55 + 0.45 * pulse));
                    }
                }
                if let Some(d) = drawn.iter().find(|d| d.k == k) {
                    px::ink_ring(
                        img,
                        d.s,
                        d.rp * (1.12 + 0.1 * pulse),
                        2.0 + 3.0 * pulse,
                        bold::GOLD,
                        k_in,
                    );
                }
            }
        }
        // the enemy shakes while it is out on the floor
        if let Some(o) = drawn.iter().find(|d| d.k == 1 - k) {
            let q = f.fs[1 - k].p;
            if dmath::hypot(q[0] - pos[0], q[1] - pos[1]) > r0 {
                for i in 0..3 {
                    let y = o.s.1 + o.rp * (0.9 + 0.3 * f64::from(i));
                    let wob = 3.0 * dmath::sin(f.t * 40.0 + f64::from(i));
                    let zig: Vec<(f64, f64)> = (0..=6)
                        .map(|j| {
                            let x = o.s.0 - o.rp + o.rp * 2.0 * f64::from(j) / 6.0 + wob;
                            (x, y + if j % 2 == 0 { -3.0 } else { 3.0 })
                        })
                        .collect();
                    px::ink_polyline(img, &zig, 2.0, if look == 3 { bold::GOLD } else { LACQUER }, 0.9 * k_in);
                }
            }
        }
    }

    // ---- WORLD RECORD

    #[allow(clippy::too_many_arguments)]
    pub(super) fn record_canvas(
        &self,
        ic: &mut [V3],
        c: &CanvasCtx<'_>,
        e: &Event,
        age: f64,
        me: [f64; 2],
        look: u8,
        beat: f64,
    ) {
        let secs = e.f(3);
        if age >= secs {
            return;
        }
        let k_in = (age / 0.3).min(1.0) * ((secs - age) / 0.3).min(1.0);
        match look {
            2 => {
                // MONSTER: the ring goes red, and its shadow is as big as it is
                let ph = (age / beat).fract();
                floor::disc(ic, c, 0.0, 0.0, 9.0, [-0.22, -0.66, -0.66], 0.95 * k_in);
                floor::disc(
                    ic,
                    c,
                    0.0,
                    0.0,
                    9.0,
                    [0.55, 0.0, 0.0],
                    0.55 * k_in * (1.0 - ph) * (1.0 - ph),
                );
                floor::shade(ic, c, me[0], me[1], 2.0, 0.55 * k_in);
            }
            3 => {
                // CHAMPION: the house lights drop and it stands in a pool of gold
                floor::disc(ic, c, 0.0, 0.0, 9.0, DARKEN, 0.75 * k_in);
                floor::disc(ic, c, me[0], me[1], 2.1, UNDARK, 0.75 * k_in);
                floor::disc(ic, c, me[0], me[1], 2.1, [0.5, 0.4, 0.1], 0.45 * k_in);
                floor::ring(ic, c, me[0], me[1], 2.1, 0.07, WARM, 1.2 * k_in);
            }
            _ => {}
        }
    }

    pub(super) fn stomp_canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64, look: u8) {
        let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
        match look {
            1 => {
                if age < 0.4 {
                    let u = age / 0.4;
                    let rr = reach * (0.35 + 0.65 * bold::ease_out(u));
                    floor::band(ic, c, Family::Quake, x, z, rr, 1.0 - u, c.t, DARKEN, 1.3);
                }
                if age < 2.0 {
                    floor::shade(ic, c, x, z, 0.62, 0.65 * (1.0 - age / 2.0));
                }
            }
            2 if age < 2.5 => floor::shade(ic, c, x, z, 0.8, 0.85 * (1.0 - age / 2.5)),
            3 if age < 0.45 => {
                let u = age / 0.45;
                floor::band(
                    ic,
                    c,
                    Family::Brass,
                    x,
                    z,
                    reach * (0.3 + 0.8 * bold::ease_out(u)),
                    1.0 - u,
                    c.t,
                    WARM,
                    1.7,
                );
            }
            _ => {}
        }
    }

    pub(super) fn stomp_ink(&self, img: &mut Pic, cam: &Cam, e: &Event, age: f64, look: u8, drawn: &[DrawnBall]) {
        let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
        let seed = (e.t * 1000.0) as u64;
        let at = bold::at(cam, x, z, 0.05);
        match look {
            1 if age < 0.35 => {
                let w = age / 0.35;
                for run in runs(
                    cam,
                    &arc_pts(x, z, reach * bold::ease_out(w), 0.0, TAU, 48),
                    0.03,
                    drawn,
                ) {
                    px::ink_polyline(img, &run, 4.0 * (1.0 - w) + 0.6, TAPE, 1.0 - w);
                }
                px::chips(img, at, age, 0.35, 10, 60.0, seed, LACQUER);
            }
            2 if age < 2.5 => {
                // every footfall cracks the floor a long way out
                let al = 1.0 - age / 2.5;
                for j in 0..9u64 {
                    let a = j as f64 * TAU / 9.0 + px::rnd(seed, j);
                    let from = [x + 0.5 * dmath::cos(a), z + 0.5 * dmath::sin(a)];
                    let len = (0.8 + 0.9 * px::rnd(seed, j + 9)) * (age / 0.12).min(1.0);
                    for run in runs(cam, &jag(from, a, len, seed + j), 0.02, drawn) {
                        px::polyline(img, &run, 3.5, LACQUER, al);
                        px::polyline(img, &run, 1.2, RED, 0.8 * al * (1.0 - age / 0.6).max(0.0));
                    }
                }
                if age < 0.6 {
                    let w = age / 0.6;
                    for j in 0..9u64 {
                        let a = j as f64 * TAU / 9.0;
                        let rr = reach * (0.5 + 0.6 * bold::ease_out(w));
                        let q = [x + rr * dmath::cos(a), z + rr * dmath::sin(a)];
                        let s = bold::at(cam, q[0], q[1], 0.1 + 0.4 * w);
                        if inside(q[0], q[1]) && !on_ball(drawn, s, 0.9) {
                            puff(
                                img,
                                s,
                                (0.14 + 0.22 * w) * bold::px_per_unit(cam, q[0], q[1], 0.0),
                                1.0 - w,
                            );
                        }
                    }
                }
            }
            3 if age < 0.5 => {
                // gold flies off every footfall
                let w = age / 0.5;
                for run in runs(
                    cam,
                    &arc_pts(x, z, reach * bold::ease_out(w), 0.0, TAU, 48),
                    0.03,
                    drawn,
                ) {
                    px::ink_polyline(img, &run, 4.0 * (1.0 - w) + 0.6, bold::GOLD, 1.0 - w);
                }
                px::chips(img, at, age, 0.5, 18, 84.0, seed, KEYS);
                for j in 0..6u64 {
                    let a = j as f64 * TAU / 6.0 + px::rnd(seed, j);
                    let rr = reach * 0.8 * bold::ease_out(w);
                    let s = bold::at(
                        cam,
                        x + rr * dmath::cos(a),
                        z + rr * dmath::sin(a),
                        0.9 * dmath::sin(PI * w),
                    );
                    px::glint(img, s, 7.0, bold::GOLD, 1.0 - w);
                }
            }
            _ => {}
        }
    }

    pub(super) fn record_ink(&self, p: &PictureCtx, img: &mut Pic, e: &Event, t: f64, d: &DrawnBall, look: u8) {
        let (age, secs, top) = (t - e.t, e.f(3), e.f(4));
        if age >= secs {
            return;
        }
        let pop = bold::ease_out((age / 0.25).min(1.0)) * ((secs - age) / 0.2).min(1.0);
        match look {
            1 => {
                // TAPE MEASURE: a tape climbs beside it as it grows and stops at 2.74 metres; then the seal
                let grown = ((self.scale_at(p, t) - 1.0) / (top - 1.0).max(1e-6)).clamp(0.0, 1.0);
                let x = d.s.0 + d.rp * 1.16 + 10.0;
                let (bot, topy) = (d.s.1 + d.rp, d.s.1 - d.rp - 4.0);
                let tape = [(x - 8.0, bot), (x + 8.0, bot), (x + 8.0, topy), (x - 8.0, topy)];
                px::ink_poly(img, &tape, TAPE, pop);
                let mut y = bot - 6.0;
                let mut i = 0;
                while y > topy + 2.0 {
                    let len = if i % 5 == 0 { 11.0 } else { 6.0 };
                    px::line(img, (x - 8.0, y), (x - 8.0 + len, y), 1.6, LACQUER, pop);
                    y -= 7.0;
                    i += 1;
                }
                px::ink_line(img, (x - 22.0, topy), (x + 12.0, topy), 3.0, RED, pop);
                let c = (x + 4.0, topy - 24.0);
                let plate = [
                    (c.0 - 52.0, c.1 - 17.0),
                    (c.0 + 52.0, c.1 - 17.0),
                    (c.0 + 52.0, c.1 + 17.0),
                    (c.0 - 52.0, c.1 + 17.0),
                ];
                px::ink_poly(img, &plate, bold::WHITE, pop);
                if pop > 0.8 {
                    let col = if grown >= 1.0 { RED } else { LACQUER };
                    digits(
                        img,
                        (c.0 - 9.0, c.1),
                        &format!("{:.2}", 1.0 + 1.74 * grown),
                        22.0,
                        3.0,
                        col,
                        1.0,
                    );
                    let m = [
                        (c.0 + 30.0, c.1 + 11.0),
                        (c.0 + 30.0, c.1),
                        (c.0 + 36.0, c.1 + 6.0),
                        (c.0 + 42.0, c.1),
                        (c.0 + 42.0, c.1 + 11.0),
                    ];
                    px::polyline(img, &m, 2.5, col, 1.0);
                }
                if age > 0.5 {
                    let pop2 = bold::ease_out(((age - 0.5) / 0.2).min(1.0)) * ((secs - age) / 0.2).min(1.0);
                    let c = (d.s.0 - d.rp * 1.05 - 16.0, d.s.1 - d.rp * 0.8);
                    for sx in [-1.0, 1.0] {
                        let rib = [
                            (c.0 + sx * 2.0, c.1 + 6.0),
                            (c.0 + sx * 16.0, c.1 + 38.0 * pop2),
                            (c.0 + sx * 7.0, c.1 + 32.0 * pop2),
                            (c.0 + sx * 3.0, c.1 + 40.0 * pop2),
                        ];
                        px::ink_poly(img, &rib, RIBBON, pop2);
                    }
                    px::ink_star(img, c, 24.0 * pop2, 19.0 * pop2, 16, t * 0.6, bold::GOLD, pop2);
                    px::disc(img, c, 14.0 * pop2, RIBBON, pop2);
                    if pop2 > 0.8 {
                        digits(img, (c.0 + 1.0, c.1), "1", 15.0, 3.0, bold::WHITE, 1.0);
                    }
                }
            }
            2 => {
                // MONSTER: it glows red at the edges
                let ph = (age / p.show.grid.beat).fract();
                px::ink_ring(
                    img,
                    d.s,
                    d.rp * (1.07 + 0.05 * (1.0 - ph)),
                    3.0 + 3.0 * (1.0 - ph),
                    RED,
                    pop,
                );
                for j in 0..7 {
                    let a = PI + PI * (f64::from(j) + 0.5) / 7.0;
                    let (c, s) = (dmath::cos(a), dmath::sin(a));
                    let from = (d.s.0 + d.rp * 1.12 * c, d.s.1 + d.rp * 1.12 * s);
                    let tip = (
                        d.s.0 + d.rp * (1.38 + 0.08 * (1.0 - ph)) * c,
                        d.s.1 + d.rp * (1.38 + 0.08 * (1.0 - ph)) * s,
                    );
                    let half = d.rp * 0.1;
                    let spike = [
                        (from.0 - s * half, from.1 + c * half),
                        tip,
                        (from.0 + s * half, from.1 - c * half),
                    ];
                    px::ink_poly(img, &spike, LACQUER, pop);
                }
            }
            _ => {
                // CHAMPION: rays of gold, a crown, glitter and confetti
                for j in 0..14 {
                    let a = t * 0.8 + f64::from(j) * TAU / 14.0;
                    let far = d.rp * (1.42 + 0.12 * dmath::sin(t * 6.0 + f64::from(j) * 2.1));
                    let from = (d.s.0 + d.rp * 1.12 * dmath::cos(a), d.s.1 + d.rp * 1.12 * dmath::sin(a));
                    let tip = (d.s.0 + far * dmath::cos(a), d.s.1 + far * dmath::sin(a));
                    px::ink_line(img, from, tip, 4.0, bold::GOLD, pop);
                }
                let (y, w, h) = (d.s.1 - d.rp * 1.1, d.rp * 0.7 * pop, d.rp * 0.62 * pop);
                for (cx, cy) in [(-1.15, 1.0), (0.0, 1.2), (1.15, 1.0)] {
                    let foot = d.s.0 + w * cx * 0.62;
                    let spike = [
                        (foot - w * 0.42, y - h * 0.3),
                        (d.s.0 + w * cx, y - h * cy),
                        (foot + w * 0.42, y - h * 0.3),
                    ];
                    px::ink_poly(img, &spike, bold::GOLD, pop);
                }
                let band = [
                    (d.s.0 - w, y),
                    (d.s.0 - w, y - h * 0.36),
                    (d.s.0 + w, y - h * 0.36),
                    (d.s.0 + w, y),
                ];
                px::ink_poly(img, &band, bold::GOLD, pop);
                px::line(
                    img,
                    (d.s.0 - w, y - h * 0.18),
                    (d.s.0 + w, y - h * 0.18),
                    2.0,
                    KEYS,
                    pop,
                );
                for (cx, cy) in [(-1.15, 1.0), (0.0, 1.2), (1.15, 1.0)] {
                    px::ink_disc(img, (d.s.0 + w * cx, y - h * cy), 4.2, RIBBON, pop);
                }
                for j in 0..6 {
                    let a = t * 1.7 + f64::from(j) * TAU / 6.0;
                    let q = (d.s.0 + d.rp * 1.5 * dmath::cos(a), d.s.1 + d.rp * 1.25 * dmath::sin(a));
                    px::glint(
                        img,
                        q,
                        5.0 + 4.0 * dmath::sin(t * 9.0 + f64::from(j)).abs(),
                        bold::WHITE,
                        pop,
                    );
                }
                let (pw, ph) = img.size();
                let (pw, ph) = (pw as f64, ph as f64);
                let (y0, span) = (ph * 0.17, ph * 0.6);
                for j in 0..56u64 {
                    let x = px::rnd(7, j) * pw + 12.0 * dmath::sin(t * 3.0 + j as f64);
                    let fall = (px::rnd(9, j) + age * (0.16 + 0.2 * px::rnd(11, j))).fract();
                    let c = (x, y0 + span * fall);
                    let a = t * 7.0 + j as f64;
                    let col = [bold::GOLD, bold::WHITE, KEYS, RIBBON][(j % 4) as usize];
                    let edge = (1.0 - (2.0 * fall - 1.0).abs()).min(0.25) / 0.25;
                    px::ink_line(
                        img,
                        (c.0 - 3.5 * dmath::cos(a), c.1 - 3.5 * dmath::sin(a)),
                        (c.0 + 3.5 * dmath::cos(a), c.1 + 3.5 * dmath::sin(a)),
                        3.0,
                        col,
                        pop * edge,
                    );
                }
            }
        }
    }

    // ---- 164 YEARS

    /// The count under way at `t` (when it began, how long it is, whether it has locked), and the last time it
    /// was built.
    fn years_at<'a>(&self, p: &'a PictureCtx, t: f64) -> (Option<(f64, f64, bool)>, Option<&'a Event>) {
        let (mut on, mut built) = (None, None);
        for e in recent(p, self.k, t, BACK) {
            match e.kind.as_str() {
                "years" => on = Some((e.t, e.f(3), false)),
                "years_lock" => {
                    if let Some(y) = &mut on {
                        y.2 = true;
                    }
                }
                "built" => {
                    on = None;
                    built = Some(e);
                }
                _ => {}
            }
        }
        (on.filter(|y| t - y.0 < y.1 + 0.05), built)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn years_canvas(
        &self,
        p: &PictureCtx,
        ic: &mut [V3],
        c: &CanvasCtx<'_>,
        t: f64,
        me: [f64; 2],
        th: f64,
        look: u8,
    ) {
        let (Some((t0, _, locked)), _) = self.years_at(p, t) else {
            return;
        };
        let k_in = ((t - t0) / (1.2 * p.show.grid.beat)).min(1.0);
        let u = dir(th);
        let b = [me[0] + u[0] * 9.0, me[1] + u[1] * 9.0];
        floor::lane(ic, c, me, b, 1.0, DARKEN, 0.8 * k_in);
        if look == 3 {
            // SOME ASSEMBLY REQUIRED: a work light down the lane, red once it is locked
            let tint = if locked { [1.0, 0.25, 0.1] } else { [0.6, 0.5, 0.2] };
            floor::lane(ic, c, me, b, 0.8, tint, 0.55 * k_in);
        }
    }

    /// 164 YEARS over the picture: the count, and the moment it is built.
    pub(super) fn years_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall], look: u8) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let (pos, th) = (f.fs[k].p, f.fs[k].th);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let (on, built) = self.years_at(p, t);
        if look == 2 {
            // NEWSREEL: the whole picture is an old film until the year it is built
            let kf = match (on, built) {
                (Some((t0, _, _)), _) => ((t - t0) / 0.25).min(1.0),
                (None, Some(b)) if t - b.t < 0.2 => 1.0 - (t - b.t) / 0.2,
                _ => 0.0,
            };
            if kf > 0.0 {
                film(img, kf, t);
            }
        }
        if let Some((t0, secs, locked)) = on {
            let age = t - t0;
            let u = (age / secs).clamp(0.0, 1.0);
            let d = dir(th);
            let n = [-d[1], d[0]];
            let far = (lane_reach(pos, d) - 0.2).clamp(2.4, 8.0);
            let lp = |q: [f64; 2]| [pos[0] + d[0] * q[0] + n[0] * q[1], pos[1] + d[1] * q[0] + n[1] * q[1]];
            let year = 1846.0 + 164.0 * u;
            match look {
                1 => {
                    // DRAWN, THEN BUILT: a pen draws the whole horn along the lane, year by year
                    let cx = far - 0.72;
                    let mut lines: Vec<Vec<[f64; 2]>> = Vec::new();
                    let mut outer = Vec::new();
                    line_pts(&mut outer, [0.7, -0.72], [cx, -0.72]);
                    for i in 0..=10 {
                        let a = -PI / 2.0 + PI * f64::from(i) / 10.0;
                        outer.push([cx + 0.72 * dmath::cos(a), 0.72 * dmath::sin(a)]);
                    }
                    line_pts(&mut outer, [cx, 0.72], [0.7, 0.72]);
                    line_pts(&mut outer, [0.7, 0.72], [0.7, -0.72]);
                    lines.push(outer);
                    let mut gap = Vec::new();
                    line_pts(&mut gap, [0.7, 0.0], [cx - 0.1, 0.0]);
                    lines.push(gap);
                    lines.push(arc_pts(1.38, 0.0, 0.6, 0.0, TAU, 22));
                    lines.push(arc_pts(1.38, 0.0, 0.36, 0.0, TAU, 16));
                    if cx > 3.2 {
                        for i in 0..5 {
                            let s = 2.5 + (cx - 3.0) * f64::from(i) / 4.0;
                            lines.push(arc_pts(s, 0.36, 0.16, 0.0, TAU, 10));
                        }
                    }
                    let length = |l: &[[f64; 2]]| -> f64 {
                        l.windows(2)
                            .map(|q| dmath::hypot(q[1][0] - q[0][0], q[1][1] - q[0][1]))
                            .sum()
                    };
                    let total: f64 = lines.iter().map(|l| length(l)).sum();
                    let mut left = total * (u * 1.15).min(1.0);
                    let col = if locked { RED } else { CHALK };
                    let mut pen: Option<[f64; 2]> = None;
                    for l in &lines {
                        if left <= 0.0 {
                            break;
                        }
                        let mut part = vec![l[0]];
                        for q in l.windows(2) {
                            let seg = dmath::hypot(q[1][0] - q[0][0], q[1][1] - q[0][1]);
                            if seg > left {
                                break;
                            }
                            left -= seg;
                            part.push(q[1]);
                        }
                        if part.len() < l.len() {
                            left = 0.0;
                            pen = part.last().copied();
                        }
                        let world: Vec<[f64; 2]> = part.iter().map(|q| lp(*q)).collect();
                        for run in runs(cam, &world, 0.04, drawn) {
                            px::ink_polyline(img, &run, 3.6, col, 1.0);
                        }
                    }
                    if let Some(q) = pen {
                        let w = lp(q);
                        if inside(w[0], w[1]) {
                            let at = bold::at(cam, w[0], w[1], 0.06);
                            px::ink_line(img, at, (at.0 + 9.0, at.1 - 18.0), 4.0, bold::GOLD, 1.0);
                            px::glint(img, at, 7.0, bold::WHITE, 1.0);
                        }
                    }
                    // its length, as a drawing gives it
                    let mut dim = Vec::new();
                    line_pts(&mut dim, [0.7, -1.2], [far, -1.2]);
                    let world: Vec<[f64; 2]> = dim.iter().map(|q| lp(*q)).collect();
                    for run in runs(cam, &world, 0.04, drawn) {
                        px::polyline(img, &run, 1.5, CHALK, 0.9);
                    }
                    for s in [0.7, far] {
                        let (a, b) = (lp([s, -1.32]), lp([s, -1.08]));
                        if inside(a[0], a[1]) && inside(b[0], b[1]) {
                            px::line(
                                img,
                                bold::at(cam, a[0], a[1], 0.04),
                                bold::at(cam, b[0], b[1], 0.04),
                                2.0,
                                CHALK,
                                1.0,
                            );
                        }
                    }
                }
                2 => {
                    // the lane, a clock hand round the sax, and the year in white
                    let col = if locked { RED } else { bold::WHITE };
                    for w in [-1.0, 1.0] {
                        let from = lp([0.0, w]);
                        let reach = lane_reach(from, d);
                        let mut edge = Vec::new();
                        line_pts(&mut edge, [0.0, w], [reach, w]);
                        let world: Vec<[f64; 2]> = edge.iter().map(|q| lp(*q)).collect();
                        for run in runs(cam, &world, 0.04, &[]) {
                            px::ink_polyline(img, &run, 3.0, col, 1.0);
                        }
                    }
                    for i in 1..9 {
                        let s = f64::from(i);
                        let (a, b) = (lp([s, -1.0]), lp([s, 1.0]));
                        if inside(a[0], a[1]) && inside(b[0], b[1]) {
                            let (sa, sb) = (bold::at(cam, a[0], a[1], 0.04), bold::at(cam, b[0], b[1], 0.04));
                            px::line(img, sa, sb, 1.5, col, 0.55);
                        }
                    }
                    if let Some(dm) = me {
                        px::ring(img, dm.s, dm.rp * 1.5, 2.0, bold::WHITE, 0.7);
                        px::ink_arc(
                            img,
                            dm.s,
                            dm.rp * 1.5,
                            5.0,
                            -PI / 2.0,
                            -PI / 2.0 + TAU * u,
                            bold::WHITE,
                            1.0,
                        );
                        let a = -PI / 2.0 + TAU * u;
                        let tip = (
                            dm.s.0 + dm.rp * 1.5 * dmath::cos(a),
                            dm.s.1 + dm.rp * 1.5 * dmath::sin(a),
                        );
                        px::ink_line(img, dm.s, tip, 2.5, bold::WHITE, 0.9);
                        let c = plate_c(img, cam, pos, d, dm);
                        let col = if locked { RED } else { bold::WHITE };
                        digits(img, c, &format!("{}", year.floor() as i64), 36.0, 4.5, col, 1.0);
                    }
                }
                _ => {
                    // SOME ASSEMBLY REQUIRED: the horn arrives in lengths that drop into the lane one by one
                    let np = 7;
                    let seg = (far - 0.6) / f64::from(np);
                    let ppu = bold::px_per_unit(cam, pos[0], pos[1], 0.2);
                    for i in 0..np {
                        let arrive = secs * 0.8 * f64::from(i + 1) / f64::from(np);
                        let w = (age - (arrive - 0.34)) / 0.34;
                        if w <= 0.0 {
                            continue;
                        }
                        let w = w.min(1.0);
                        let fly = (1.0 - w) * (1.0 - w);
                        let off = if i % 2 == 0 { 2.6 } else { -2.6 } * fly;
                        let up = 0.2 + 2.8 * fly;
                        let (s0, s1) = (0.6 + seg * f64::from(i) + 0.04, 0.6 + seg * f64::from(i + 1) - 0.04);
                        let at = |s: f64, side: f64| {
                            let q = lp([s, side + off]);
                            bold::at(cam, q[0], q[1], up)
                        };
                        let quad = [at(s0, -0.6), at(s1, -0.6), at(s1, 0.6), at(s0, 0.6)];
                        px::ink_poly(img, &quad, LACQUER, 0.55 + 0.45 * w);
                        px::line(
                            img,
                            at(s0 + 0.08, -0.3),
                            at(s1 - 0.08, -0.3),
                            1.5,
                            [86.0, 80.0, 104.0],
                            0.9,
                        );
                        px::line(
                            img,
                            at(s0 + 0.08, 0.02),
                            at(s1 - 0.08, 0.02),
                            1.5,
                            [12.0, 10.0, 16.0],
                            1.0,
                        );
                        for s in [s0 + 0.05, s1 - 0.05] {
                            px::ink_line(img, at(s, -0.6), at(s, 0.6), 3.0, KEYS, 1.0);
                        }
                        px::ink_disc(img, at((s0 + s1) / 2.0, 0.32), (0.13 * ppu).max(3.0), KEYS, 1.0);
                        if i == 0 {
                            let bell = at((s0 + s1) / 2.0 + 0.1, -0.05);
                            px::ink_disc(img, (bell.0, bell.1 - 0.3 * ppu), 0.42 * ppu, LACQUER, 1.0);
                            px::ring(img, (bell.0, bell.1 - 0.3 * ppu), 0.38 * ppu, 0.07 * ppu, KEYS, 1.0);
                        }
                        let since = age - arrive;
                        if (0.0..0.2).contains(&since) {
                            let joint = at(s0, 0.0);
                            px::ink_star(
                                img,
                                joint,
                                10.0 + 60.0 * since,
                                4.0,
                                8,
                                arrive * 9.0,
                                bold::WHITE,
                                1.0 - since / 0.2,
                            );
                            px::chips(img, joint, since, 0.2, 8, 40.0, (arrive * 1000.0) as u64, KEYS);
                        }
                    }
                    if age > secs * 0.8 {
                        let col = if locked { RED } else { bold::GOLD };
                        let pulse = 0.6 + 0.4 * dmath::sin(t * 30.0).abs();
                        let frame: Vec<(f64, f64)> =
                            [[0.6, -0.72], [far, -0.72], [far, 0.72], [0.6, 0.72], [0.6, -0.72]]
                                .iter()
                                .map(|q| {
                                    let w = lp(*q);
                                    bold::at(cam, w[0], w[1], 0.2)
                                })
                                .collect();
                        px::ink_polyline(img, &frame, 3.5, col, pulse);
                    }
                }
            }
        }
        // it is built
        if let Some(b) = built {
            let age = t - b.t;
            if age < 0.7 {
                let (x, z, ang, hit) = (b.f(3), b.f(4), b.f(5), b.i(6) == 1);
                let w = age / 0.7;
                let d = dir(ang);
                let far = (lane_reach([x, z], d) - 0.2).clamp(2.4, 8.0);
                let al = 1.0 - w * w;
                if look != 2 {
                    tower(
                        img,
                        cam,
                        [x + d[0] * 0.55, z + d[1] * 0.55],
                        d,
                        PI / 2.0,
                        far - 0.55,
                        R * 0.9,
                        0.72,
                        al,
                    );
                } else if w < 0.5 {
                    let n = [-d[1], d[0]];
                    let quad: Vec<(f64, f64)> = [(0.0, -1.0), (0.0, 1.0), (far, 1.0), (far, -1.0)]
                        .iter()
                        .map(|&(s, side)| {
                            bold::at(
                                cam,
                                (x + d[0] * s + n[0] * side * 0.8).clamp(-A, A),
                                (z + d[1] * s + n[1] * side * 0.8).clamp(-A, A),
                                0.05,
                            )
                        })
                        .collect();
                    px::ink_poly(img, &quad, LACQUER, 1.0 - w * 2.0);
                }
                // a blast runs down it
                for i in 0..4 {
                    let s = age * 16.0 - f64::from(i) * 0.7;
                    if s > 0.3 && s < far {
                        let n = [-d[1], d[0]];
                        let (a, b2) = (
                            [x + d[0] * s - n[0], z + d[1] * s - n[1]],
                            [x + d[0] * s + n[0], z + d[1] * s + n[1]],
                        );
                        let col = if look == 2 { bold::WHITE } else { bold::GOLD };
                        px::ink_line(
                            img,
                            bold::at(cam, a[0], a[1], 0.3),
                            bold::at(cam, b2[0], b2[1], 0.3),
                            7.0 * (1.0 - s / far) + 1.5,
                            col,
                            1.0,
                        );
                    }
                }
                for i in 0..6 {
                    let s = 0.8 + 0.9 * f64::from(i);
                    let q = [x + d[0] * s, z + d[1] * s];
                    if inside(q[0], q[1]) {
                        let at = bold::at(cam, q[0], q[1], 0.2);
                        px::chips(img, at, age, 0.7, 7, 64.0, (b.t * 1000.0) as u64 + i as u64, KEYS);
                    }
                }
                if let (true, Some(o)) = (hit, foe) {
                    px::ink_star(
                        img,
                        o.s,
                        30.0 + 90.0 * w,
                        14.0,
                        12,
                        b.t * 7.0,
                        bold::WHITE,
                        (1.0 - w * 2.0).max(0.0),
                    );
                }
                if look == 1 && age < 0.35 {
                    // the drawing's outline goes gold as it becomes the real thing
                    let n = [-d[1], d[0]];
                    let k = age / 0.35;
                    let grow = 0.72 + 0.5 * bold::ease_out(k);
                    let pts: Vec<[f64; 2]> = [[0.7, -grow], [far, -grow], [far, grow], [0.7, grow], [0.7, -grow]]
                        .iter()
                        .map(|q| [x + d[0] * q[0] + n[0] * q[1], z + d[1] * q[0] + n[1] * q[1]])
                        .collect();
                    for run in runs(cam, &pts, 0.2, &[]) {
                        px::ink_polyline(img, &run, 7.0 * (1.0 - k) + 1.0, bold::GOLD, 1.0 - k * k);
                    }
                }
                if look == 3 {
                    // every joint spits sparks as the note goes through it
                    for i in 0..7 {
                        let s = 0.6 + (far - 0.6) * f64::from(i) / 7.0;
                        let since = age - s / 16.0;
                        if (0.0..0.22).contains(&since) {
                            let at = bold::at(cam, x + d[0] * s, z + d[1] * s, 0.3);
                            px::ink_star(
                                img,
                                at,
                                9.0 + 70.0 * since,
                                4.0,
                                8,
                                s * 3.0,
                                bold::WHITE,
                                1.0 - since / 0.22,
                            );
                            px::chips(
                                img,
                                at,
                                since,
                                0.22,
                                8,
                                60.0,
                                (b.t * 1000.0) as u64 + 40 + i as u64,
                                FIRE,
                            );
                        }
                    }
                }
                if let Some(dm) = me {
                    let c = plate_c(img, cam, [x, z], d, dm);
                    digits(
                        img,
                        c,
                        "2010",
                        40.0,
                        5.0,
                        bold::GOLD,
                        (1.0 - (w - 0.6).max(0.0) * 2.5).max(0.0),
                    );
                    if look == 1 || look == 3 {
                        let ring = world_ring(cam, x, z, 0.05, 0.6 + 2.5 * bold::ease_out(w));
                        px::ink_polyline(img, &ring, 4.0 * (1.0 - w) + 0.5, bold::GOLD, 1.0 - w);
                    }
                }
            }
        }
    }
}
