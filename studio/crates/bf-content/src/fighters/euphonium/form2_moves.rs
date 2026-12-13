//! EUPHONIUM's second form in the bold picture, the special moves: MARCHING ORDERS' marching band (full parade)
//! and NOT A TUBA's big one (the great bell). See `form2.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::comic::{
    B_DARK, B_DEEP, B_LIGHT, B_MID, GOLD, INK, SHADOW, WHITE, boom_star, floor_disc, puff, ring_pts, tq,
};
use super::form2::{RED, Rank, floor_line, recent, scene_half, world_ring};
use super::{BRASS, EuphoniumLook, ShellRow, shell_pos};

/// The dark of a shako.
const DARK: V3 = [40.0, 30.0, 44.0];

/// A bell standing on the screen point `foot` (the middle of its mouth): `w` its mouth's half-width, `h` its
/// height, leaning by `rot`. In the comic look: an ink edge, three flat tones of brass, a light stripe down its
/// left side and a dark mouth.
fn bell(img: &mut Pic, foot: (f64, f64), w: f64, h: f64, rot: f64, alpha: f64) {
    let (cr, sr) = (dmath::cos(rot), dmath::sin(rot));
    let at = |x: f64, y: f64| (foot.0 + x * w * cr + y * h * sr, foot.1 - y * h * cr + x * w * sr);
    let outline = |k: f64, dx: f64| -> Vec<(f64, f64)> {
        [
            (-1.0, 0.0),
            (-0.72, 0.12),
            (-0.5, 0.5),
            (-0.36, 0.86),
            (-0.2, 1.0),
            (0.2, 1.0),
            (0.36, 0.86),
            (0.5, 0.5),
            (0.72, 0.12),
            (1.0, 0.0),
        ]
        .iter()
        .map(|&(x, y)| at(x * k + dx, y * (0.04 + 0.96 * k)))
        .collect()
    };
    // the clapper swings the other way, under the mouth
    px::ink_disc(img, at(-0.5 * dmath::sin(rot * 2.5), -0.1), w * 0.2, B_DEEP, alpha);
    px::ink_poly(img, &outline(1.0, 0.0), B_DARK, alpha);
    px::poly(img, &outline(0.8, -0.14), B_MID, alpha);
    px::poly(
        img,
        &[
            at(-0.8, 0.07),
            at(-0.54, 0.2),
            at(-0.4, 0.56),
            at(-0.27, 0.86),
            at(-0.16, 0.86),
            at(-0.26, 0.5),
            at(-0.4, 0.16),
        ],
        B_LIGHT,
        alpha,
    );
    // the lip and the waist band, the crown's loop
    px::line(img, at(-0.96, 0.03), at(0.96, 0.03), w * 0.16, B_DEEP, alpha);
    px::line(img, at(-0.9, 0.08), at(0.9, 0.08), w * 0.06, B_MID, alpha);
    px::line(img, at(-0.46, 0.62), at(0.46, 0.62), w * 0.07, B_DEEP, alpha);
    px::ink_ring(img, at(0.0, 1.1), w * 0.14, w * 0.07, B_MID, alpha);
    px::disc(img, at(-0.42, 0.36), w * 0.08, WHITE, alpha);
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

    /// The band's and the big one's marks on the floor, hard-edged under the balls (comic look,
    /// `canvas_overlay`): the marchers' shadows and the dashes of the lane they leave open; the great bell's
    /// shadow growing as it falls; where it lands, a dent and rings of brass that run out in steps.
    pub(super) fn moves_floor(&self, p: &PictureCtx, cam: &Cam, t: f64, arr: &mut Img<f32>) {
        let k = self.k;
        // ---- the band
        if let Some(rk) = self.rank(p, t) {
            let lim = scene_half();
            for &s in &rk.slots {
                let q = rk.at(s);
                floor_disc(arr, cam, q[0], q[1], 0.3, SHADOW, 0.4);
            }
            // the lane left open: gold dashes running the way the band marches
            let run = (tq(rk.age, 12.0) * 2.0).fract();
            for n in -8..8 {
                let a0 = rk.pos + rk.way * 0.45 * (f64::from(n) + run);
                let a1 = a0 + rk.way * 0.22;
                if a0.abs() > lim || a1.abs() > lim {
                    continue;
                }
                let (mut q0, mut q1) = (rk.at(rk.gap), rk.at(rk.gap));
                q0[rk.axis] = a0;
                q1[rk.axis] = a1;
                let (s0, s1) = (bold::at(cam, q0[0], q0[1], 0.01), bold::at(cam, q1[0], q1[1], 0.01));
                px::line(arr, s0, s1, 4.0, INK, 0.9);
                px::line(arr, s0, s1, 2.0, GOLD, 1.0);
            }
        }
        // ---- the big one on its way: its shadow grows where it will land
        if let Some((sh, age, flight, _)) = self.big_flight(p, t) {
            let rad = self.splash_of(sh.salvo, "mortar");
            let s = tq(age, 12.0) / flight;
            floor_disc(arr, cam, sh.x1, sh.z1, rad * (0.2 + 0.5 * s), SHADOW, 0.25 + 0.3 * s);
        }
        for e in recent(p, k, t, 8.0).filter(|e| e.kind == "big_boom") {
            let age = tq(t - e.t, 12.0);
            let (x, z, r) = (e.f(3), e.f(4), e.f(5));
            // the dent: a dark stain with an ink edge, then gone in two steps
            let left = 1.0 - age / 2.0;
            if left > 0.0 {
                let a = if left > 0.5 { 0.5 } else { 0.25 };
                floor_disc(arr, cam, x, z, r * 0.55, SHADOW, a);
                px::polyline(arr, &ring_pts(cam, x, z, 0.01, r * 0.58, 32), 2.0, INK, 2.0 * a);
            }
            // the toll: rings of brass run across the ring
            for n in 0..4 {
                let u = (age - 0.13 * f64::from(n)) / 0.75;
                if (0.0..1.0).contains(&u) {
                    let pts = ring_pts(cam, x, z, 0.01, 0.4 + 3.8 * bold::ease_out(u), 64);
                    let w = 3.0 - 0.5 * f64::from(n);
                    px::polyline(arr, &pts, w + 2.0, INK, 0.8 * (1.0 - u));
                    px::polyline(arr, &pts, w, if n % 2 == 0 { GOLD } else { B_MID }, 1.0 - u);
                }
            }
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
            let outer = world_ring(cam, x, z, 0.02, rad, 48);
            if locked {
                floor_line(img, drawn, &outer, 3.0, c0, 1.0, true);
                if since < 0.1 {
                    // the lock: a white flash
                    px::ink_ring(img, mid, half * (1.2 + 6.0 * since), 3.0, WHITE, 1.0);
                }
            } else {
                // dashed and turning until it locks
                let off = (tq(t, 12.0) * 4.0) as usize % 4;
                for (i, seg) in outer.windows(2).enumerate() {
                    if (i + off) % 4 < 2 {
                        floor_line(img, drawn, seg, 3.0, c0, 1.0, true);
                    }
                }
            }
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
            let seed = (e.t * 1000.0) as u64;
            let ag = tq(age, 12.0);
            if ag < 0.17 {
                boom_star(img, at, 12.0 + 6.0 * (ag / 0.08).min(1.0), 10, seed);
            } else {
                for i in 0..3u64 {
                    let a = px::rnd(seed, i) * TAU;
                    puff(
                        img,
                        (at.0 + dmath::cos(a) * 9.0, at.1 + dmath::sin(a) * 6.0 - 12.0 * ag),
                        5.0 * (1.3 - ag / 0.3),
                    );
                }
            }
            px::chips(img, at, age, 0.3, 6, 24.0, seed, BRASS);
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
            self.marcher(img, cam, col, q, ahead(q, 0.4), i, step + 0.5 * (i % 2) as f64, t);
        }
    }

    /// One marcher of the band at the ring-frame point `q`, walking toward `fwd3`, the `i`th of the rank (what it
    /// carries), `st` steps along. Shared by MARCHING ORDERS and the victory parade (EC8).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn marcher(
        &self,
        img: &mut Pic,
        cam: &Cam,
        col: V3,
        q: [f64; 2],
        fwd3: [f64; 2],
        i: usize,
        st: f64,
        t: f64,
    ) {
        let (c0, c1) = (bold::at(cam, q[0], q[1], 0.36), bold::at(cam, fwd3[0], fwd3[1], 0.36));
        let fl = dmath::hypot(c1.0 - c0.0, c1.1 - c0.1).max(1e-6);
        let fwd = ((c1.0 - c0.0) / fl, (c1.1 - c0.1) / fl);
        let ppu = bold::px_per_unit(cam, q[0], q[1], 0.36);
        let into = st.fract();
        let bob = 0.1 * dmath::sin(st * PI).abs();
        let c = bold::at(cam, q[0], q[1], 0.36 + bob);
        let rp = 0.36 * ppu;
        // a kick of dust at the heel on each step
        if into < 0.3 {
            let heel = (c.0 - fwd.0 * rp * 0.7, c.1 + rp * 0.85 - bob * ppu);
            puff(img, heel, 1.0 + 3.0 * (1.0 - into / 0.3));
        }
        // the bandsman: three flat tones and an ink edge, a white sash with a gold buckle
        px::ink_disc(img, c, rp, bold::deep(col), 1.0);
        px::disc(img, (c.0 - rp * 0.14, c.1 - rp * 0.14), rp * 0.8, col, 1.0);
        px::disc(img, (c.0 - rp * 0.42, c.1 - rp * 0.42), rp * 0.24, bold::pale(col), 1.0);
        px::line(
            img,
            (c.0 - rp * 0.66, c.1 - rp * 0.6),
            (c.0 + rp * 0.66, c.1 + rp * 0.6),
            2.6,
            WHITE,
            1.0,
        );
        px::ink_disc(img, c, 1.8, GOLD, 1.0);
        let hat = [
            (c.0 - rp * 0.62, c.1 - rp * 0.7),
            (c.0 + rp * 0.62, c.1 - rp * 0.7),
            (c.0 + rp * 0.5, c.1 - rp * 2.0),
            (c.0 - rp * 0.5, c.1 - rp * 2.0),
        ];
        px::ink_poly(img, &hat, DARK, 1.0);
        px::line(
            img,
            (c.0 - rp * 0.42, c.1 - rp * 0.8),
            (c.0 - rp * 0.36, c.1 - rp * 1.85),
            1.4,
            [86.0, 72.0, 96.0],
            1.0,
        );
        px::line(
            img,
            (c.0 - rp * 0.75, c.1 - rp * 0.68),
            (c.0 + rp * 0.75, c.1 - rp * 0.68),
            2.0,
            INK,
            1.0,
        );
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

    /// The big one in the air.
    pub(super) fn giant_shell(&self, img: &mut Pic, cam: &Cam, sh: &ShellRow, t: f64) {
        let (x, z, y, _) = shell_pos(sh, t);
        let c = bold::at(cam, x, z, y);
        let rp = (0.17 * bold::px_per_unit(cam, x, z, y)).max(3.2) * 3.0;
        // a great brass bell, swinging as it falls, speed lines behind it
        let rot = 0.3 * dmath::sin(tq(t, 12.0) * 8.0);
        let (w, h) = (rp * 1.5, rp * 2.6);
        let b = shell_pos(sh, t - 0.04);
        let back = bold::at(cam, b.0, b.1, b.2);
        let (dx, dy) = (c.0 - back.0, c.1 - back.1);
        if dmath::hypot(dx, dy) > 0.5 {
            px::speed_lines(img, (c.0, c.1 + h * 0.5), w * 1.1, (dx, dy), 28.0, 7, INK, 0.9);
            px::speed_lines(
                img,
                (c.0 + 1.0, c.1 + h * 0.5 + 1.0),
                w * 1.1,
                (dx, dy),
                26.0,
                7,
                WHITE,
                1.0,
            );
        }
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
            // after the BONG (drawn over everything, `comic_bong`): comic puffs roll out round its foot
            let ag = tq(age, 12.0);
            if (0.16..0.75).contains(&ag) {
                let w = (ag - 0.16) / 0.59;
                for i in 0..9u64 {
                    let a = f64::from(i as u32) * TAU / 9.0 + px::rnd(seed, i);
                    let d = ppu * r * (0.55 + 0.6 * bold::ease_out(w)) * (0.8 + 0.4 * px::rnd(seed, i + 40));
                    puff(
                        img,
                        (foot.0 + dmath::cos(a) * d, foot.1 + dmath::sin(a) * d * 0.45 - 10.0 * w),
                        ppu * 0.12 * (1.0 - w) + 1.0,
                    );
                }
            }
            px::chips(img, foot, age, 0.6, 16, 90.0, seed, BRASS);
            px::chips(img, foot, age, 0.5, 8, 54.0, seed + 7, DARK);
        }
    }

    /// The big one's BONG, over everything (`after_post`): a great comic star where the bell lands.
    pub(super) fn comic_bong(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        for e in recent(p, k, t, 0.3).filter(|e| e.kind == "big_boom") {
            let ag = tq(t - e.t, 12.0);
            if ag >= 0.17 {
                continue;
            }
            let (x, z, r) = (e.f(3), e.f(4), e.f(5));
            let c = bold::at(cam, x, z, 0.3);
            let ppu = bold::px_per_unit(cam, x, z, 0.3);
            boom_star(
                img,
                c,
                r * ppu * (0.9 + 0.5 * (ag / 0.08).min(1.0)),
                18,
                (e.t * 1000.0) as u64,
            );
        }
    }
}

// ---------------------------------------------------------------- the victory parade (EC8)
/// How fast the parade marches (ring units a second) and the lap's half size.
const PARADE_V: f64 = 2.0;
const LAP: f64 = 2.0;
/// The band behind the Euphonium: how many, the room before the first and between the others (ring units).
const PARADE_N: usize = 5;
const PARADE_LEAD: f64 = 1.3;
const PARADE_GAP: f64 = 0.72;
/// The lap's mean radius, to turn ring units along it into its angle.
const LAP_R: f64 = 2.15;

/// The lap's point at angle `a`: a rounded square inside the ropes.
fn lap_at(a: f64) -> [f64; 2] {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    let r = LAP / dmath::pow(c * c * c * c + s * s * s * s, 0.25);
    [r * c, r * s]
}

/// Ticker tape in the band's colours.
const TAPE: [V3; 4] = [GOLD, WHITE, [230.0, 62.0, 34.0], B_LIGHT];

impl EuphoniumLook {
    /// EC8: how far into the victory parade `t` is, in seconds, or `None`: the second form's Euphonium has won by
    /// a K.O., from the end of the hit-stop until a little after it glides home.
    pub(super) fn parade_age(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        let won = self.form2 && p.win == self.k && p.t_ko.is_finite();
        (won && t >= p.t_hs && t < p.show.grid.t_glide + 0.4).then_some(t - p.t_hs)
    }

    /// The lap's angle `age` seconds in: it sets off from where the K.O. was, anticlockwise.
    fn parade_angle(&self, p: &PictureCtx, age: f64) -> f64 {
        let q = p.p_ko[self.k];
        dmath::atan2(q[1], q[0]) + PARADE_V / LAP_R * age
    }

    /// EC8: the Euphonium leads the lap, hopping on each step, then glides home with the rest (`gl`).
    pub(super) fn parade_state(&self, p: &PictureCtx, st: &mut BallState, t: f64, gl: f64) {
        let Some(age) = self.parade_age(p, t) else {
            return;
        };
        let lap = lap_at(self.parade_angle(p, age));
        let w = bold::ease_out((age / 0.5).min(1.0));
        let from = p.p_ko[self.k];
        let on = [from[0] + (lap[0] - from[0]) * w, from[1] + (lap[1] - from[1]) * w];
        st.p = [on[0] + (st.p[0] - on[0]) * gl, on[1] + (st.p[1] - on[1]) * gl];
        let step = age / (p.show.grid.beat / 2.0);
        st.lift += 0.07 * dmath::sin(step * PI).abs() * w * (1.0 - gl);
    }

    /// EC8: the marchers' shadows on the floor (`canvas_overlay`).
    pub(super) fn parade_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let Some(age) = self.parade_age(p, f.t) else {
            return;
        };
        for (q, _, a) in self.parade_men(p, age, f.t) {
            if a > 0.0 {
                floor_disc(arr, f.cam, q[0], q[1], 0.3, SHADOW, 0.4);
            }
        }
    }

    /// The band in the parade: where each marcher is, where it heads, and whether it shows (1), has just fallen
    /// in or out (a puff, below 0) or not yet (0).
    fn parade_men(&self, p: &PictureCtx, age: f64, t: f64) -> Vec<([f64; 2], [f64; 2], f64)> {
        let head = self.parade_angle(p, age);
        let out = p.show.grid.t_glide - 0.15;
        (0..PARADE_N)
            .map(|n| {
                let back = (PARADE_LEAD + PARADE_GAP * n as f64) / LAP_R;
                let a = head - back;
                let fall_in = age - (0.2 + 0.14 * n as f64);
                let shows = if t >= out {
                    -(t - out)
                } else if fall_in < 0.0 {
                    0.0
                } else if fall_in < 0.2 {
                    -fall_in - 1e-3
                } else {
                    1.0
                };
                (lap_at(a), lap_at(a + 0.25), shows)
            })
            .collect()
    }

    /// EC8 over the picture: the band marching behind it, notes out of its bell on the beat, ticker tape.
    pub(super) fn parade_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let Some(age) = self.parade_age(p, f.t) else {
            return;
        };
        let (cam, t) = (f.cam, f.t);
        let col = p.col[self.k];
        let beat = p.show.grid.beat;
        let step = age / (beat / 2.0);
        let fade = 1.0 - ((t - p.show.grid.t_glide) / 0.4).clamp(0.0, 1.0);
        // ticker tape coming down over the whole ring
        for i in 0..64u64 {
            let x = (px::rnd(3, i) - 0.5) * 5.8;
            let z = (px::rnd(5, i) - 0.5) * 5.8;
            let fall = 1.4 + 1.2 * px::rnd(9, i);
            let u = (age - 0.9 * px::rnd(13, i)) / fall;
            if u < 0.0 {
                continue;
            }
            let h = 4.2 * (1.0 - u.fract());
            let c = bold::at(cam, x + 0.15 * dmath::sin(t * 3.0 + i as f64), z, h);
            let spin = (tq(t, 12.0) * 2.5 + px::rnd(17, i)).fract();
            let (hw, hh) = if spin < 0.5 { (1.2, 3.0) } else { (3.0, 1.2) };
            px::poly(
                img,
                &[
                    (c.0 - hw, c.1 - hh),
                    (c.0 + hw, c.1 - hh),
                    (c.0 + hw, c.1 + hh),
                    (c.0 - hw, c.1 + hh),
                ],
                TAPE[(i % 4) as usize],
                fade,
            );
        }
        // the band falls in behind it, one by one, and marches out of sight in a puff at the end
        let mut men: Vec<_> = self.parade_men(p, age, t).into_iter().enumerate().collect();
        // far ones first
        men.sort_by(|a, b| b.1.0[1].total_cmp(&a.1.0[1]));
        for (n, (q, ahead, shows)) in men {
            let c = bold::at(cam, q[0], q[1], 0.36);
            if shows > 0.0 {
                self.marcher(img, cam, col, q, ahead, n, step + 0.5 * (n % 2) as f64, t);
            } else if shows < 0.0 && shows > -0.2 {
                let u = -shows / 0.2;
                let ppu = bold::px_per_unit(cam, q[0], q[1], 0.36);
                for j in 0..3u64 {
                    let a = j as f64 * TAU / 3.0 + n as f64;
                    puff(
                        img,
                        (
                            c.0 + dmath::cos(a) * ppu * 0.25 * (0.5 + u),
                            c.1 + dmath::sin(a) * ppu * 0.15 - 6.0 * u,
                        ),
                        ppu * 0.2 * (1.0 - u) + 1.0,
                    );
                }
            }
        }
        // its bell up: a note out of it on every beat
        if let Some(d) = drawn.iter().find(|d| d.k == self.k) {
            for b in 0..3 {
                let born = (age / beat).floor() - f64::from(b);
                let since = age / beat - born;
                if born < 0.0 || since > 2.5 {
                    continue;
                }
                let u = since / 2.5;
                let sway = 6.0 * dmath::sin(since * 3.0 + b as f64);
                let at = (d.s.0 + sway + d.rp * 0.35, d.s.1 - d.rp * (1.1 + 1.6 * u));
                px::note(img, at, B_LIGHT, fade * (1.0 - u * u));
            }
        }
    }
}
