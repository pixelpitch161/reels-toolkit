//! EUPHONIUM's second form in the bold picture, the special moves: MARCHING ORDERS' marching band (full parade)
//! and NOT A TUBA's big one (the great bell). See `form2.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::form2::{GOLD_L, RED, Rank, SOOT, floor_line, recent, scene_half, world_ring};
use super::{BRASS, BRASS_HI, EuphoniumLook, ShellRow, shell_pos};

/// The dark of a shako.
const DARK: V3 = [40.0, 30.0, 44.0];
/// Red light.
const RED_L: V3 = [1.5, 0.25, 0.15];

/// A bell standing on the screen point `foot` (the middle of its mouth): `w` its mouth's half-width, `h` its
/// height, leaning by `rot`.
fn bell(img: &mut Pic, foot: (f64, f64), w: f64, h: f64, rot: f64, alpha: f64) {
    let (cr, sr) = (dmath::cos(rot), dmath::sin(rot));
    let at = |x: f64, y: f64| (foot.0 + x * w * cr + y * h * sr, foot.1 - y * h * cr + x * w * sr);
    let shape = [
        at(-1.0, 0.0),
        at(-0.72, 0.12),
        at(-0.5, 0.5),
        at(-0.36, 0.86),
        at(-0.2, 1.0),
        at(0.2, 1.0),
        at(0.36, 0.86),
        at(0.5, 0.5),
        at(0.72, 0.12),
        at(1.0, 0.0),
    ];
    // the clapper swings the other way
    px::ink_disc(img, at(-0.5 * dmath::sin(rot * 2.5), -0.1), w * 0.2, SOOT, alpha);
    px::ink_poly(img, &shape, BRASS, alpha);
    px::polyline(
        img,
        &[at(-0.82, 0.08), at(-0.5, 0.3), at(-0.36, 0.6), at(-0.25, 0.9)],
        w * 0.12,
        BRASS_HI,
        alpha,
    );
    px::line(img, at(-0.9, 0.05), at(0.9, 0.05), w * 0.1, bold::deep(BRASS), alpha);
    px::line(img, at(-0.44, 0.62), at(0.44, 0.62), w * 0.05, bold::deep(BRASS), alpha);
    px::ink_ring(img, at(0.0, 1.1), w * 0.14, w * 0.07, BRASS, alpha);
}

impl EuphoniumLook {
    /// The big one's shell in flight, if it is: the shell, how long it flies and when its mark stops following.
    fn big_flight(&self, p: &PictureCtx, t: f64) -> Option<(ShellRow, f64, f64, f64)> {
        let e = recent(p, self.k, t, 6.0).filter(|e| e.kind == "big_one").last()?;
        let (salvo, flight, lock) = (e.i(3), e.f(4), e.f(5));
        let age = t - e.t;
        if age >= flight {
            return None;
        }
        let sh = self.live_shells(p, t).into_iter().find(|s| s.salvo == salvo)?;
        Some((sh, age, flight, lock))
    }

    /// The band's and the big one's marks on the floor.
    pub(super) fn moves_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let tint = bold::light(p.col[k]);
        // ---- the band
        if let Some(rk) = self.rank(p, t) {
            let lim = scene_half();
            let ahead = (rk.pos + rk.way * 1.4).clamp(-lim, lim);
            let lane_tint = [-0.45, -0.45, -0.35];
            for &s in &rk.slots {
                let (a, mut b) = (rk.at(s), rk.at(s));
                b[rk.axis] = ahead;
                floor::lane(ic, c, a, b, 0.42, lane_tint, 0.6);
                let mut from = rk.at(s);
                from[rk.axis] = rk.from;
                floor::lane(ic, c, from, a, 0.4, tint, 0.3);
            }
            let (mut a, mut b) = (rk.at(rk.gap), rk.at(rk.gap));
            a[rk.axis] = -rk.way * lim;
            b[rk.axis] = rk.way * lim;
            let lit_lane = [1.6, 1.3, 0.5];
            floor::dashes(ic, c, a, b, 0.3, 0.5, rk.age * 3.0, lit_lane, 1.3);
        }
        for e in recent(p, k, t, 8.0).filter(|e| e.kind == "big_boom") {
            let age = t - e.t;
            let (x, z, r) = (e.f(3), e.f(4), e.f(5));
            // the toll: brass rings run across the whole ring
            for n in 0..4 {
                let u = (age - 0.13 * f64::from(n)) / 0.75;
                if (0.0..1.0).contains(&u) {
                    let rr = 0.4 + 3.8 * bold::ease_out(u);
                    floor::band(
                        ic,
                        c,
                        Family::Brass,
                        x,
                        z,
                        rr,
                        1.0 - u,
                        c.t,
                        tint,
                        2.1 - 0.3 * f64::from(n),
                    );
                }
            }
            let left = 1.0 - age / 2.0;
            if left > 0.0 {
                floor::shade(ic, c, x, z, r * 0.55, 0.5 * (left * 3.0).min(1.0));
                floor::ring(ic, c, x, z, r * 0.58, 0.05, GOLD_L, left);
            }
        }
        // ---- the big one on its way: the lights go down round where it will land
        if let Some((sh, age, flight, lock)) = self.big_flight(p, t) {
            let rad = self.splash_of(sh.salvo, "mortar");
            let s = age / flight;
            let locked = age >= lock;
            let at = [sh.x1, sh.z1];
            let l = if locked { RED_L } else { GOLD_L };
            floor::disc(ic, c, at[0], at[1], rad * 0.95, l, 0.18 + 0.25 * s);
        }
    }

    /// The band's and the big one's marks over the picture (all but the big one's landing).
    pub(super) fn moves_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        // ---- the big one's mark
        if let Some((sh, age, flight, lock)) = self.big_flight(p, t) {
            let rad = self.splash_of(sh.salvo, "mortar");
            let (x, z) = (sh.x1, sh.z1);
            let s = age / flight;
            let locked = age >= lock;
            let since = age - lock;
            let near = bold::ease_in(s);
            let mid = bold::at(cam, x, z, 0.02);
            let half =
                rad * bold::px_per_unit(cam, x, z, 0.02) * 0.5 * (1.0 + 0.25 * (1.0 - (since / 0.2).clamp(0.0, 1.0)));
            let c0 = if locked { RED } else { bold::GOLD };
            floor_line(img, drawn, &world_ring(cam, x, z, 0.02, rad, 48), 3.0, c0, 1.0, true);
            floor_line(
                img,
                drawn,
                &world_ring(cam, x, z, 0.02, rad * 0.55, 36),
                2.0,
                if locked { RED } else { BRASS },
                1.0,
                true,
            );
            px::polyline(
                img,
                &world_ring(cam, x, z, 0.02, rad * (2.2 - 1.2 * near), 48),
                2.0,
                bold::WHITE,
                0.4 + 0.6 * s,
            );
            for i in 0..12 {
                let ang = f64::from(i) * TAU / 12.0 + if locked { 0.0 } else { t * 0.9 };
                let (ca, sa) = (dmath::cos(ang), dmath::sin(ang));
                let r0 = rad * if i % 3 == 0 { 0.72 } else { 0.84 };
                let q0 = bold::at(cam, x + ca * r0, z + sa * r0, 0.02);
                let q1 = bold::at(cam, x + ca * rad, z + sa * rad, 0.02);
                floor_line(img, drawn, &[q0, q1], 2.5, c0, 1.0, true);
            }
            if locked {
                px::brackets(img, mid, half, 3.0, RED, 1.0);
            }
        }
        // ---- the band
        if let Some(rk) = self.rank(p, t) {
            self.band_ink(p, img, cam, &rk, t, drawn);
        }
        for e in recent(p, k, t, 0.3).filter(|e| e.kind == "band_hit") {
            // a marcher walks into the enemy
            let age = t - e.t;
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
    }

    /// The full parade: the marchers and what goes with them.
    fn band_ink(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, rk: &Rank, t: f64, drawn: &[DrawnBall]) {
        let col = p.col[self.k];
        let gold = bold::pale(col);
        let beat = p.show.grid.beat;
        let step = (t - p.show.grid.t_fight) / (beat / 2.0);
        let lim = scene_half();
        let mut men: Vec<(usize, [f64; 2])> = rk.slots.iter().map(|&s| rk.at(s)).enumerate().collect();
        // far ones first
        men.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
        let ahead = |q: [f64; 2], d: f64| {
            let mut o = q;
            o[rk.axis] += rk.way * d;
            o
        };
        // the lane left open: chevrons on the floor run the way the band marches
        for n in 0..4 {
            let along = (rk.pos + rk.way * (0.6 + 0.9 * (f64::from(n) + (rk.age * 2.0).fract()))).clamp(-lim, lim);
            let mut tip = rk.at(rk.gap);
            tip[rk.axis] = along;
            let arm = |side: f64| {
                let mut a = tip;
                a[rk.axis] -= rk.way * 0.3;
                a[1 - rk.axis] += side * 0.3;
                bold::at(cam, a[0], a[1], 0.02)
            };
            if along.abs() < lim {
                floor_line(
                    img,
                    drawn,
                    &[arm(-1.0), bold::at(cam, tip[0], tip[1], 0.02), arm(1.0)],
                    2.5,
                    bold::GOLD,
                    1.0,
                    true,
                );
            }
        }
        // confetti comes down where the band has passed
        for i in 0..44u64 {
            let along = -lim + 2.0 * lim * px::rnd(7, i);
            let tp = rk.age - (along - rk.from) * rk.way / rk.speed.max(1e-6);
            if !(0.0..1.3).contains(&tp) {
                continue;
            }
            let w = tp / 1.3;
            let mut q = [0.0, 0.0];
            q[rk.axis] = along;
            q[1 - rk.axis] = (px::rnd(11, i) - 0.5) * 5.2 + 0.1 * dmath::sin(tp * 9.0 + i as f64);
            let at = bold::at(cam, q[0], q[1], 1.7 * (1.0 - w * w) + 0.02);
            let th = tp * 12.0 + i as f64;
            let shade = [col, bold::GOLD, bold::WHITE, gold][(i % 4) as usize];
            px::line(
                img,
                at,
                (at.0 + 4.0 * dmath::cos(th), at.1 + 4.0 * dmath::sin(th)),
                2.2,
                shade,
                (3.0 * (1.0 - w)).min(1.0),
            );
        }
        for (i, q) in men {
            let fwd3 = ahead(q, 0.4);
            let (c0, c1) = (bold::at(cam, q[0], q[1], 0.36), bold::at(cam, fwd3[0], fwd3[1], 0.36));
            let fl = dmath::hypot(c1.0 - c0.0, c1.1 - c0.1).max(1e-6);
            let fwd = ((c1.0 - c0.0) / fl, (c1.1 - c0.1) / fl);
            let ppu = bold::px_per_unit(cam, q[0], q[1], 0.36);
            let st = step + 0.5 * (i % 2) as f64;
            let into = st.fract();
            let bob = 0.1 * dmath::sin(st * PI).abs();
            let c = bold::at(cam, q[0], q[1], 0.36 + bob);
            let rp = 0.36 * ppu;
            px::ink_disc(img, c, rp, col, 1.0);
            px::disc(img, (c.0 - rp * 0.3, c.1 - rp * 0.3), rp * 0.3, bold::pale(col), 0.9);
            for sgn in [-1.0, 1.0] {
                px::line(
                    img,
                    (c.0 - rp * 0.62 * sgn, c.1 - rp * 0.62),
                    (c.0 + rp * 0.62 * sgn, c.1 + rp * 0.62),
                    2.4,
                    bold::WHITE,
                    1.0,
                );
            }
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
                bold::GOLD,
                1.0,
            );
            // the plume streams back
            let back = -fwd.0.signum() * if fwd.0.abs() < 0.2 { 0.4 } else { 1.0 };
            let sway = 0.12 * dmath::sin(st * PI);
            let plume = [
                (c.0, c.1 - rp * 2.0),
                (c.0 + rp * (0.25 * back + sway), c.1 - rp * 2.7),
                (c.0 + rp * (0.65 * back + sway), c.1 - rp * 3.1),
                (c.0 + rp * (1.1 * back + sway), c.1 - rp * 3.0),
            ];
            px::ink_polyline(img, &plume, 3.4, bold::WHITE, 1.0);
            px::ink_disc(img, plume[3], 2.6, col, 1.0);
            match i % 4 {
                0 => {
                    // the bass drum, struck on the step
                    let front = (c.0 + fwd.0 * rp * 0.95, c.1 + fwd.1 * rp * 0.95);
                    px::ink_disc(img, front, rp * 0.64, bold::WHITE, 1.0);
                    px::ring(img, front, rp * 0.64, 2.2, col, 1.0);
                    let hit = into < 0.25;
                    let mallet = if hit {
                        front
                    } else {
                        (front.0 - rp * 0.5, front.1 - rp * 0.8)
                    };
                    px::ink_disc(img, mallet, rp * 0.2, DARK, 1.0);
                    if hit {
                        px::ring(img, front, rp * (0.7 + 1.2 * into), 2.0, bold::WHITE, 1.0 - into / 0.25);
                    }
                }
                1 => {
                    // cymbals that clap on the step
                    let m = (c.0 + fwd.0 * rp * 0.9, c.1 + fwd.1 * rp * 0.9 - rp * 0.5);
                    let gap = 0.5 * rp * dmath::sin(st * PI).abs();
                    for sgn in [-1.0, 1.0] {
                        let mx = m.0 + sgn * (gap + 1.5);
                        let dish: Vec<(f64, f64)> = (0..10)
                            .map(|j| {
                                let a = f64::from(j) * TAU / 10.0;
                                (mx + dmath::cos(a) * rp * 0.14, m.1 + dmath::sin(a) * rp * 0.62)
                            })
                            .collect();
                        px::ink_poly(img, &dish, bold::GOLD, 1.0);
                    }
                    if gap < rp * 0.12 {
                        px::glint(img, m, 9.0, bold::WHITE, 1.0);
                    }
                }
                2 => {
                    // the colours
                    let foot = (c.0, c.1 - rp * 0.9);
                    let top = (c.0, c.1 - rp * 4.4);
                    px::ink_line(img, foot, top, 2.5, DARK, 1.0);
                    let wave = 2.5 * dmath::sin(t * 12.0);
                    let flag = [
                        top,
                        (top.0 + back * rp * 1.9, top.1 + rp * 0.4 + wave),
                        (top.0, top.1 + rp * 0.95),
                    ];
                    px::ink_poly(img, &flag, col, 1.0);
                    px::ink_disc(img, top, 2.6, bold::GOLD, 1.0);
                }
                _ => {
                    // a horn over the shoulder
                    let m = (c.0 + fwd.0 * rp * 0.55, c.1 + fwd.1 * rp * 0.55 - rp * 0.95);
                    px::ink_disc(img, m, rp * 0.52, bold::GOLD, 1.0);
                    px::disc(img, m, rp * 0.3, DARK, 0.85);
                }
            }
        }
    }

    /// The big one in the air.
    pub(super) fn giant_shell(&self, img: &mut Pic, cam: &Cam, sh: &ShellRow, t: f64) {
        let (x, z, y, _) = shell_pos(sh, t);
        let c = bold::at(cam, x, z, y);
        let rp = (0.17 * bold::px_per_unit(cam, x, z, y)).max(3.2) * 3.0;
        // a great brass bell, swinging as it falls
        let rot = 0.3 * dmath::sin(t * 8.0);
        let (w, h) = (rp * 1.5, rp * 2.6);
        bell(
            img,
            (c.0 - h * 0.5 * dmath::sin(rot), c.1 + h * 0.5 * dmath::cos(rot)),
            w,
            h,
            rot,
            1.0,
        );
    }

    /// The big one's landing, over everything.
    pub(super) fn big_boom(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let gold = bold::pale(p.col[k]);
        for e in recent(p, k, t, 1.4).filter(|e| e.kind == "big_boom") {
            let age = t - e.t;
            let (x, z, r) = (e.f(3), e.f(4), e.f(5));
            let seed = (e.t * 1000.0) as u64;
            let foot = bold::at(cam, x, z, 0.03);
            let ppu = bold::px_per_unit(cam, x, z, 0.03);
            let u = age / 1.1;
            if u >= 1.0 {
                continue;
            }
            // the bell stands where it fell, ringing; its rings run out
            for n in 0..3 {
                let w = (age - 0.12 * f64::from(n)) / 0.5;
                if (0.0..1.0).contains(&w) {
                    let ring = world_ring(cam, x, z, 0.03, r * (0.3 + 1.4 * bold::ease_out(w)), 48);
                    px::ink_polyline(
                        img,
                        &ring,
                        4.0 - f64::from(n),
                        if n == 1 { p.col[k] } else { gold },
                        1.0 - w,
                    );
                }
            }
            let stay = (age / 0.75).min(1.0);
            let alpha = ((1.0 - u) / 0.3).min(1.0);
            let squash = 1.0 - 0.28 * (1.0 - bold::ease_out((age / 0.12).min(1.0)));
            let rot = 0.2 * dmath::sin(age * 38.0) * (1.0 - stay);
            bell(
                img,
                (foot.0, foot.1 - 30.0 * (u - 0.7).max(0.0)),
                ppu * 0.9 * (2.0 - squash),
                ppu * 1.55 * squash,
                rot,
                alpha,
            );
            if age < 0.14 {
                px::ink_star(img, foot, 30.0 + 400.0 * age, 14.0, 12, e.t * 7.0, bold::WHITE, 1.0);
            }
            px::chips(img, foot, age, 0.6, 16, 90.0, seed, BRASS);
            px::chips(img, foot, age, 0.5, 8, 54.0, seed + 7, DARK);
        }
    }
}
