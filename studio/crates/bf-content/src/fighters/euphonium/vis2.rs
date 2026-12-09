//! EUPHONIUM's visual treatments, second half: the marching band (`LM1` full parade, `LM2` shield wall, `LM3`
//! ghost regiment), the switch (`LI1` smoke bomb, `LI2` lightning, `LI3` trapdoors) and the big one (`LN1`
//! meteor, `LN2` great bell, `LN3` bombing run). See `vis.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::lab::{Rank, scene_half};
use super::vis::{
    EMBER, FIRE, FIRE_L, GOLD_L, HOT, HOT_L, IRON, RED, SOOT, bayer, dark, dim_but, flash, floor_line, glow_rays, jag,
    recent, spot_seed, tongue, world_arc, world_ring,
};
use super::{BRASS, BRASS_HI, EuphoniumLook, SMOKE, ShellRow, shell_pos};

/// The dark of a shako.
const DARK: V3 = [40.0, 30.0, 44.0];
/// A ghost and its outline.
const GHOST: V3 = [176.0, 240.0, 255.0];
const GHOST_D: V3 = [52.0, 80.0, 124.0];
/// Red light.
const RED_L: V3 = [1.5, 0.25, 0.15];
/// Half a trapdoor's side.
const HATCH: f64 = 0.85;
/// The blue of a bolt's glow.
const VOLT: V3 = [96.0, 190.0, 255.0];

/// A square of the floor round `(x, z)` darkened.
fn square(ic: &mut [V3], c: &CanvasCtx<'_>, x: f64, z: f64, half: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let d = (c.sxp[j] - x).abs().max((c.szp[j] - z).abs());
        dark(light, (half - d) / 0.06, bayer(c, j), k);
    }
}

/// A cloud of smoke at the screen point `c`, `v` of its life gone: puffs that billow out, rise and thin.
fn cloud(img: &mut Pic, c: (f64, f64), v: f64, seed: u64, size: f64) {
    if !(0.0..1.0).contains(&v) {
        return;
    }
    let out = bold::ease_out(v);
    for i in 0..9u64 {
        let ang = i as f64 * TAU / 8.0 + px::rnd(seed, i);
        let dist = if i == 8 { 0.0 } else { size * (0.25 + 0.8 * out) };
        let q = (
            c.0 + dmath::cos(ang) * dist,
            c.1 + dmath::sin(ang) * dist * 0.8 - 16.0 * v,
        );
        let rad = size * (0.66 - 0.28 * v) * (0.8 + 0.3 * px::rnd(seed, i + 9));
        if v < 0.55 {
            px::ink_disc(img, q, rad, SMOKE, 1.0);
            px::disc(
                img,
                (q.0 - rad * 0.25, q.1 - rad * 0.3),
                rad * 0.5,
                [232.0, 226.0, 216.0],
                1.0,
            );
        } else {
            px::disc(img, q, rad, SMOKE, (1.0 - v) / 0.45);
        }
    }
}

/// A bolt of lightning along `pts`: a blue glow, outlined, with a white core `w` pixels wide.
fn bolt(img: &mut Pic, pts: &[(f64, f64)], w: f64, alpha: f64) {
    px::ink_polyline(img, pts, w + 2.5, VOLT, alpha);
    px::polyline(img, pts, w, bold::WHITE, alpha);
}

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

    /// The second half's marks on the floor.
    pub(super) fn vis2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let v = self.vis;
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let tint = bold::light(p.col[k]);
        // ---- the band
        if v.m != 0
            && let Some(rk) = self.rank(p, t)
        {
            let lim = scene_half();
            let ahead = (rk.pos + rk.way * 1.4).clamp(-lim, lim);
            let lane_tint = if v.m == 3 {
                [-0.5, -0.35, -0.1]
            } else {
                [-0.45, -0.45, -0.35]
            };
            for &s in &rk.slots {
                let (a, mut b) = (rk.at(s), rk.at(s));
                b[rk.axis] = ahead;
                floor::lane(ic, c, a, b, 0.42, lane_tint, 0.6);
                let mut from = rk.at(s);
                from[rk.axis] = rk.from;
                match v.m {
                    1 => floor::lane(ic, c, from, a, 0.4, tint, 0.3),
                    2 => {
                        // the shields gouge the floor
                        for side in [-0.3, 0.3] {
                            let (mut g0, mut g1) = (from, a);
                            g0[1 - rk.axis] += side;
                            g1[1 - rk.axis] += side;
                            floor::lane(ic, c, g0, g1, 0.07, [-0.7, -0.7, -0.6], 0.8);
                        }
                    }
                    _ => {
                        floor::shade(ic, c, a[0], a[1], 0.45, 0.3);
                        floor::ring(ic, c, a[0], a[1], 0.44, 0.05, [0.4, 0.9, 1.3], 0.9);
                    }
                }
            }
            let (mut a, mut b) = (rk.at(rk.gap), rk.at(rk.gap));
            a[rk.axis] = -rk.way * lim;
            b[rk.axis] = rk.way * lim;
            let lit_lane = if v.m == 3 { [0.6, 1.2, 1.6] } else { [1.6, 1.3, 0.5] };
            floor::dashes(ic, c, a, b, 0.3, 0.5, rk.age * 3.0, lit_lane, 1.3);
        }
        let mut switch_off = None;
        for e in recent(p, k, t, 8.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "switch_off" => switch_off = Some(e.t),
                "switch_call" if v.i == 3 => {
                    // a trapdoor draws itself under each of them
                    let secs = e.f(3);
                    if age < secs && !switch_off.is_some_and(|ts| ts >= e.t) {
                        let u = age / secs;
                        for who in [k, 1 - k] {
                            let q = p.run.p(p.sim_i(t), who);
                            square(ic, c, q[0], q[1], HATCH, 0.15 + 0.25 * u);
                        }
                    }
                }
                "switch" if v.i == 3 && age < 0.55 => {
                    for q in [[e.f(3), e.f(4)], [e.f(5), e.f(6)]] {
                        square(ic, c, q[0], q[1], HATCH, 0.85 * (1.0 - age / 0.55));
                    }
                }
                "switch" if v.i == 2 && age < 1.5 => {
                    for q in [[e.f(3), e.f(4)], [e.f(5), e.f(6)]] {
                        floor::shade(ic, c, q[0], q[1], 0.55, 0.5 * (1.0 - age / 1.5));
                        floor::disc(ic, c, q[0], q[1], 1.0, HOT_L, 1.0 - age / 0.25);
                    }
                }
                "big_boom" if v.n != 0 => {
                    let (x, z, r) = (e.f(3), e.f(4), e.f(5));
                    match v.n {
                        1 => {
                            flash(ic, c, HOT_L, 0.6 * (1.0 - age / 0.1));
                            let left = 1.0 - age / 2.6;
                            if left > 0.0 {
                                floor::shade(ic, c, x, z, r * 0.85, 0.65 * (left * 3.0).min(1.0));
                                floor::shade(ic, c, x, z, r * 0.4, 0.4 * (left * 3.0).min(1.0));
                                glow_rays(ic, c, x, z, r * 0.85, 14.0, x * 3.0 + z, FIRE_L, 1.4 * left * left);
                                floor::ring(ic, c, x, z, r * 0.86, 0.07, FIRE_L, 1.2 * left);
                            }
                            let u = age / 0.5;
                            if u < 1.0 {
                                floor::ring(
                                    ic,
                                    c,
                                    x,
                                    z,
                                    r * (0.3 + 1.3 * bold::ease_out(u)),
                                    0.2,
                                    FIRE_L,
                                    1.6 * (1.0 - u),
                                );
                            }
                        }
                        2 => {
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
                        _ => {
                            flash(ic, c, HOT_L, 0.8 * (1.0 - age / 0.12));
                            let u = age / 0.6;
                            if u < 1.0 {
                                floor::band(
                                    ic,
                                    c,
                                    Family::Quake,
                                    x,
                                    z,
                                    r * (0.3 + 1.3 * bold::ease_out(u)),
                                    1.0 - u,
                                    c.t,
                                    tint,
                                    1.8,
                                );
                            }
                            let left = 1.0 - age / 2.4;
                            if left > 0.0 {
                                floor::shade(ic, c, x, z, r * 0.8, 0.6 * (left * 3.0).min(1.0));
                                floor::shade(ic, c, x, z, r * 0.4, 0.4 * (left * 3.0).min(1.0));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // ---- the big one on its way: the lights go down round where it will land
        if v.n != 0
            && let Some((sh, age, flight, lock)) = self.big_flight(p, t)
        {
            let rad = self.splash_of(sh.salvo, "mortar");
            let s = age / flight;
            let locked = age >= lock;
            let at = [sh.x1, sh.z1];
            match v.n {
                1 => {
                    dim_but(ic, c, at, rad * 1.05, 0.42 * bold::ease_out((age / 0.5).min(1.0)));
                    floor::disc(
                        ic,
                        c,
                        at[0],
                        at[1],
                        rad * 0.95,
                        FIRE_L,
                        0.2 + 0.35 * s + if locked { 0.25 } else { 0.0 },
                    );
                    floor::ring(ic, c, at[0], at[1], rad, 0.09, FIRE_L, 1.0);
                }
                2 => {
                    let l = if locked { RED_L } else { GOLD_L };
                    floor::disc(ic, c, at[0], at[1], rad * 0.95, l, 0.18 + 0.25 * s);
                }
                _ => {
                    dim_but(ic, c, at, rad * 1.05, 0.5 * bold::ease_out((age / 0.4).min(1.0)));
                    if locked {
                        floor::disc(ic, c, at[0], at[1], rad, RED_L, 0.4);
                    } else {
                        floor::disc(ic, c, at[0], at[1], rad, [0.7, 0.7, 0.6], 0.35);
                    }
                }
            }
        }
    }

    /// The second half's marks over the picture (all but the big one's landing).
    pub(super) fn vis2_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let v = self.vis;
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let col = p.col[k];
        let gold = bold::pale(col);
        let beat = p.show.grid.beat;
        let flick = (f.f / 2) as u64;
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        // ---- the big one's mark
        if v.n != 0
            && let Some((sh, age, flight, lock)) = self.big_flight(p, t)
        {
            let rad = self.splash_of(sh.salvo, "mortar");
            let (x, z) = (sh.x1, sh.z1);
            let s = age / flight;
            let locked = age >= lock;
            let since = age - lock;
            let near = bold::ease_in(s);
            let mid = bold::at(cam, x, z, 0.02);
            let half =
                rad * bold::px_per_unit(cam, x, z, 0.02) * 0.5 * (1.0 + 0.25 * (1.0 - (since / 0.2).clamp(0.0, 1.0)));
            match v.n {
                1 => {
                    let c0 = if locked { HOT } else { EMBER };
                    floor_line(
                        img,
                        drawn,
                        &world_ring(cam, x, z, 0.02, rad, 48),
                        if locked { 4.5 } else { 3.0 },
                        c0,
                        1.0,
                        true,
                    );
                    px::polyline(
                        img,
                        &world_ring(cam, x, z, 0.02, rad * (2.2 - 1.2 * near), 48),
                        2.0,
                        FIRE,
                        0.4 + 0.6 * s,
                    );
                    for i in 0..18u64 {
                        let ang = i as f64 * TAU / 18.0 + if locked { 0.0 } else { t * 1.2 };
                        let h = if locked { 0.46 } else { 0.2 } * (0.5 + 0.5 * px::rnd(flick, i));
                        let q = bold::at(cam, x + rad * dmath::cos(ang), z + rad * dmath::sin(ang), 0.02);
                        if !drawn.iter().any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp) {
                            tongue(
                                img,
                                cam,
                                x,
                                z,
                                rad,
                                ang,
                                0.1,
                                h,
                                0.04,
                                if i % 2 == 0 { FIRE } else { EMBER },
                                1.0,
                            );
                        }
                    }
                    if locked {
                        px::brackets(img, mid, half, 3.0, RED, 1.0);
                    }
                }
                2 => {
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
                _ => {
                    let c0 = if locked { RED } else { bold::WHITE };
                    let c1 = if locked { RED } else { gold };
                    floor_line(img, drawn, &world_ring(cam, x, z, 0.02, rad, 48), 2.0, c0, 1.0, true);
                    for i in 0..4 {
                        let a0 = f64::from(i) * TAU / 4.0 + if locked { TAU / 8.0 - 0.3 } else { t * 2.2 };
                        floor_line(
                            img,
                            drawn,
                            &world_arc(cam, x, z, 0.02, rad * 1.1, a0, a0 + 0.6),
                            3.0,
                            c1,
                            1.0,
                            true,
                        );
                    }
                    // the count: a light goes out every half beat
                    let tick = beat / 2.0;
                    let n = (flight / tick).round().max(1.0) as u64;
                    let lit = ((flight - age) / tick).ceil() as u64;
                    for i in 0..n {
                        let ang = -PI / 2.0 + i as f64 * TAU / n as f64;
                        let q = bold::at(
                            cam,
                            x + rad * 1.27 * dmath::cos(ang),
                            z + rad * 1.27 * dmath::sin(ang),
                            0.02,
                        );
                        if i < lit {
                            px::ink_disc(img, q, 3.8, c1, 1.0);
                        } else {
                            px::disc(img, q, 2.4, SOOT, 0.9);
                        }
                    }
                    if locked {
                        px::line(img, (mid.0, 0.0), mid, 7.0, RED, 0.22);
                        px::line(img, (mid.0, 0.0), mid, 2.5, RED, 0.85);
                        px::brackets(img, mid, half, 3.0, RED, 1.0);
                        px::ink_cross(img, mid, 7.0, 2.5, RED, 1.0);
                    }
                }
            }
        }
        // ---- the switch
        let mut switch_off = None;
        if (1..=3).contains(&v.i) {
            for e in recent(p, k, t, 8.0) {
                let age = t - e.t;
                let seed = (e.t * 1000.0) as u64;
                match e.kind.as_str() {
                    "switch_off" => switch_off = Some(e.t),
                    "switch_call" => {
                        let secs = e.f(3);
                        let (Some(d), Some(o)) = (me, foe) else { continue };
                        if age >= secs || switch_off.is_some_and(|ts| ts >= e.t) {
                            continue;
                        }
                        let u = age / secs;
                        let way = (o.s.0 - d.s.0, o.s.1 - d.s.1);
                        let wl = dmath::hypot(way.0, way.1).max(1e-6);
                        let (ux, uy) = (way.0 / wl, way.1 / wl);
                        let a = (d.s.0 + ux * d.rp, d.s.1 + uy * d.rp);
                        let b = (o.s.0 - ux * o.rp, o.s.1 - uy * o.rp);
                        match v.i {
                            1 => {
                                // a fuse burns from it to the enemy
                                let spark = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                                px::ink_line(img, spark, b, 2.2, [156.0, 124.0, 92.0], 1.0);
                                for i in 0..6 {
                                    let w = u * f64::from(i) / 6.0;
                                    px::disc(img, (a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w), 1.8, SOOT, 0.5);
                                }
                                px::ink_star(
                                    img,
                                    spark,
                                    8.0 + 4.0 * px::rnd(flick, 1),
                                    3.0,
                                    6,
                                    flick as f64,
                                    HOT,
                                    1.0,
                                );
                                px::chips(img, spark, (age * 7.0).fract() * 0.14, 0.14, 5, 15.0, flick, FIRE);
                                for i in 0..4u64 {
                                    let ang = t * 3.0 + i as f64 * TAU / 4.0;
                                    let q = (
                                        d.s.0 + dmath::cos(ang) * d.rp * 1.1,
                                        d.s.1 + d.rp * 0.8 + dmath::sin(ang) * d.rp * 0.3,
                                    );
                                    px::disc(img, q, 3.0 + 6.0 * u, SMOKE, 0.75);
                                }
                            }
                            2 => {
                                // lightning gathers between them
                                if !flick.is_multiple_of(3) || u > 0.6 {
                                    bolt(
                                        img,
                                        &jag(flick * 17 + seed, a, b, 11, 5.0 + 9.0 * u),
                                        1.0 + 1.5 * u,
                                        0.7 + 0.3 * u,
                                    );
                                    px::polyline(img, &jag(flick * 29 + seed, a, b, 8, 9.0 + 12.0 * u), 1.2, VOLT, 0.9);
                                }
                                for (n, ball) in [d, o].into_iter().enumerate() {
                                    for i in 0..3u64 {
                                        let a0 = px::rnd(flick + n as u64 * 7, i) * TAU;
                                        let rr = ball.rp * 1.3;
                                        let q0 = (ball.s.0 + rr * dmath::cos(a0), ball.s.1 + rr * dmath::sin(a0));
                                        let q1 = (
                                            ball.s.0 + rr * dmath::cos(a0 + 0.9),
                                            ball.s.1 + rr * dmath::sin(a0 + 0.9),
                                        );
                                        px::polyline(
                                            img,
                                            &jag(flick * 3 + i, q0, q1, 4, 5.0),
                                            1.6,
                                            if i == 0 { bold::WHITE } else { VOLT },
                                            0.5 + 0.5 * u,
                                        );
                                    }
                                }
                            }
                            _ => {
                                // the trapdoors' frames close, a seam down the middle
                                let g = bold::ease_out((u * 2.5).min(1.0));
                                for who in [k, 1 - k] {
                                    let q = p.run.p(p.sim_i(t), who);
                                    let corner = |i: usize| {
                                        let (sx, sz) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
                                        [q[0] + sx * HATCH, q[1] + sz * HATCH]
                                    };
                                    for i in 0..4 {
                                        let (c0, c1) = (corner(i), corner(i + 1));
                                        for (from, to) in [(c0, c1), (c1, c0)] {
                                            let end = [
                                                from[0] + (to[0] - from[0]) * 0.5 * g,
                                                from[1] + (to[1] - from[1]) * 0.5 * g,
                                            ];
                                            let line = [
                                                bold::at(cam, from[0], from[1], 0.02),
                                                bold::at(cam, end[0], end[1], 0.02),
                                            ];
                                            floor_line(img, drawn, &line, 2.5, bold::GOLD, 1.0, true);
                                        }
                                    }
                                    if g >= 1.0 {
                                        let seam = [
                                            bold::at(cam, q[0], q[1] - HATCH, 0.02),
                                            bold::at(cam, q[0], q[1] + HATCH, 0.02),
                                        ];
                                        floor_line(img, drawn, &seam, 2.0, SOOT, 0.9, false);
                                    }
                                }
                            }
                        }
                    }
                    "switch" => {
                        let (wa, wb) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                        let (a, b) = (bold::at(cam, wa[0], wa[1], R), bold::at(cam, wb[0], wb[1], R));
                        match v.i {
                            1 => {
                                // both vanish in a cloud of smoke
                                let w = age / 0.75;
                                for (n, q) in [a, b].into_iter().enumerate() {
                                    cloud(img, q, w, seed + n as u64 * 31, 36.0);
                                    if age < 0.1 {
                                        px::ink_star(img, q, 16.0 + 160.0 * age, 7.0, 8, e.t * 3.0, HOT, 1.0);
                                    }
                                }
                            }
                            2 => {
                                // two bolts cross, an after-image of each where it was
                                let w = age / 0.45;
                                if w < 1.0 {
                                    for (q, who) in [(a, k), (b, 1 - k)] {
                                        px::disc(img, q, 30.0, p.col[who], 0.5 * (1.0 - w));
                                        px::ring(img, q, 30.0 + 26.0 * w, 2.5, bold::WHITE, 1.0 - w);
                                        px::chips(img, q, age, 0.45, 8, 34.0, seed + who as u64, VOLT);
                                    }
                                    for n in 0..2u64 {
                                        let pts = jag(seed + n * 11 + flick * 5, a, b, 12, 16.0);
                                        bolt(img, &pts, 3.5 * (1.0 - w) + 1.0, (2.0 * (1.0 - w)).min(1.0));
                                    }
                                }
                                if age < 1.5 {
                                    for q in [wa, wb] {
                                        for i in 0..6u64 {
                                            let ang = i as f64 * TAU / 6.0 + px::rnd(spot_seed(q[0], q[1]), i);
                                            let line = [
                                                bold::at(
                                                    cam,
                                                    q[0] + 0.2 * dmath::cos(ang),
                                                    q[1] + 0.2 * dmath::sin(ang),
                                                    0.02,
                                                ),
                                                bold::at(
                                                    cam,
                                                    q[0] + 0.6 * dmath::cos(ang),
                                                    q[1] + 0.6 * dmath::sin(ang),
                                                    0.02,
                                                ),
                                            ];
                                            floor_line(img, drawn, &line, 2.0, SOOT, 0.9 * (1.0 - age / 1.5), false);
                                        }
                                    }
                                }
                            }
                            _ => {
                                // the trapdoors swing open, light shoots up out of them, and they shut
                                let w = age / 0.55;
                                if w >= 1.0 {
                                    continue;
                                }
                                let th = 1.9 * dmath::sin(PI * (w / 0.85).min(1.0)).min(1.0);
                                for (n, q) in [wa, wb].into_iter().enumerate() {
                                    let frame = [
                                        bold::at(cam, q[0] - HATCH, q[1] - HATCH, 0.02),
                                        bold::at(cam, q[0] + HATCH, q[1] - HATCH, 0.02),
                                        bold::at(cam, q[0] + HATCH, q[1] + HATCH, 0.02),
                                        bold::at(cam, q[0] - HATCH, q[1] + HATCH, 0.02),
                                        bold::at(cam, q[0] - HATCH, q[1] - HATCH, 0.02),
                                    ];
                                    floor_line(img, drawn, &frame, 2.5, bold::GOLD, 1.0 - w, true);
                                    for sx in [-1.0, 1.0] {
                                        // each door turns on its outer edge: shut over the hole, up, and over
                                        let x0 = q[0] + sx * HATCH;
                                        let x1 = x0 - sx * HATCH * dmath::cos(th);
                                        let y1 = 0.02 + HATCH * dmath::sin(th);
                                        let flap = [
                                            bold::at(cam, x0, q[1] - HATCH, 0.02),
                                            bold::at(cam, x0, q[1] + HATCH, 0.02),
                                            bold::at(cam, x1, q[1] + HATCH, y1),
                                            bold::at(cam, x1, q[1] - HATCH, y1),
                                        ];
                                        px::ink_poly(img, &flap, BRASS, (2.0 * (1.0 - w)).min(1.0));
                                    }
                                    for i in 0..10u64 {
                                        let s0 = seed + n as u64 * 100;
                                        let (dx, dz) =
                                            ((px::rnd(s0, i) - 0.5) * 1.1, (px::rnd(s0, i + 20) - 0.5) * 1.1);
                                        let y = 0.2 + 2.4 * w * (0.4 + 0.6 * px::rnd(s0, i + 40));
                                        let star = bold::at(cam, q[0] + dx, q[1] + dz, y);
                                        px::glint(
                                            img,
                                            star,
                                            5.0 + 3.0 * px::rnd(s0, i + 60),
                                            if i % 2 == 0 { bold::WHITE } else { bold::GOLD },
                                            1.0 - w,
                                        );
                                    }
                                    let puff = world_ring(cam, q[0], q[1], 0.05, 0.85 + 0.7 * w, 32);
                                    px::ink_polyline(img, &puff, 2.5 * (1.0 - w) + 0.5, bold::GOLD, 1.0 - w);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // ---- the band
        if v.m != 0
            && let Some(rk) = self.rank(p, t)
        {
            self.band_ink(p, img, cam, &rk, t, drawn);
        }
        if v.m == 3 {
            for e in recent(p, k, t, 0.4).filter(|e| e.kind == "band_hit") {
                let w = (t - e.t) / 0.35;
                if w < 1.0 {
                    let at = bold::at(cam, e.f(3), e.f(4), 0.5);
                    px::ring(img, at, 12.0 + 36.0 * w, 3.0 * (1.0 - w) + 1.0, GHOST, 1.0 - w);
                    px::chips(img, at, t - e.t, 0.35, 7, 30.0, (e.t * 1000.0) as u64, GHOST);
                }
            }
        }
    }

    /// The band's treatments: the marchers and what goes with them.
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
        if self.vis.m != 3 {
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
        } else {
            // lanterns hang over it
            for n in 0..7 {
                let mut q = rk.at(rk.gap);
                q[rk.axis] = -lim + 0.4 + 0.8 * f64::from(n);
                let at = bold::at(cam, q[0], q[1], 0.55 + 0.08 * dmath::sin(t * 3.0 + f64::from(n)));
                px::ink_disc(img, at, 2.6, GHOST, 1.0);
                px::glint(img, at, 7.0, bold::WHITE, 0.9);
            }
        }
        if self.vis.m == 1 {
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
        }
        for (i, q) in men {
            let fwd3 = ahead(q, 0.4);
            let (c0, c1) = (bold::at(cam, q[0], q[1], 0.36), bold::at(cam, fwd3[0], fwd3[1], 0.36));
            let fl = dmath::hypot(c1.0 - c0.0, c1.1 - c0.1).max(1e-6);
            let fwd = ((c1.0 - c0.0) / fl, (c1.1 - c0.1) / fl);
            let ppu = bold::px_per_unit(cam, q[0], q[1], 0.36);
            let st = step + 0.5 * (i % 2) as f64;
            let into = st.fract();
            match self.vis.m {
                1 => {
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
                2 => {
                    // a tower shield, a helmet behind it, dust at its foot on every stomp
                    let drop = 4.0 * (1.0 - (into / 0.2).min(1.0));
                    let c = (c0.0, c0.1 - 0.2 * ppu + drop);
                    let (w, top, low, tip) = (0.5 * ppu, c.1 - 0.72 * ppu, c.1 + 0.22 * ppu, c.1 + 0.56 * ppu);
                    if into < 0.35 {
                        let behind = ahead(q, -0.35);
                        for side in [-0.35, 0.35] {
                            let mut d = behind;
                            d[1 - rk.axis] += side;
                            px::disc(
                                img,
                                bold::at(cam, d[0], d[1], 0.08 + 0.3 * into),
                                4.0 + 12.0 * into,
                                SMOKE,
                                0.75 * (1.0 - into / 0.35),
                            );
                        }
                    }
                    px::ink_disc(img, (c.0, top - 0.1 * ppu), 0.2 * ppu, DARK, 1.0);
                    px::ink_disc(img, (c.0, top - 0.33 * ppu), 2.8, bold::GOLD, 1.0);
                    let shield = [
                        (c.0 - w, top),
                        (c.0 + w, top),
                        (c.0 + w, low),
                        (c.0, tip),
                        (c.0 - w, low),
                    ];
                    px::ink_poly(img, &shield, BRASS, 1.0);
                    let inner: Vec<(f64, f64)> = shield
                        .iter()
                        .chain(std::iter::once(&shield[0]))
                        .map(|q| {
                            (
                                c.0 + (q.0 - c.0) * 0.78,
                                c.1 - 0.1 * ppu + (q.1 - c.1 + 0.1 * ppu) * 0.8,
                            )
                        })
                        .collect();
                    px::polyline(img, &inner, 2.0, bold::deep(BRASS), 1.0);
                    px::line(
                        img,
                        (c.0 - w * 0.6, top + 0.1 * ppu),
                        (c.0 - w * 0.6, low - 0.08 * ppu),
                        2.5,
                        BRASS_HI,
                        0.9,
                    );
                    let boss = (c.0, c.1 - 0.14 * ppu);
                    px::ink_disc(img, boss, 0.17 * ppu, col, 1.0);
                    px::glint(img, (boss.0 - 2.0, boss.1 - 2.0), 4.0, bold::WHITE, 1.0);
                }
                _ => {
                    // a ghost: see-through, floating, trailing after-images
                    let y = 0.5 + 0.09 * dmath::sin(t * 4.0 + i as f64 * 1.7);
                    let c = bold::at(cam, q[0], q[1], y);
                    let rp = 0.38 * ppu;
                    for j in (1..=3).rev() {
                        let b = ahead(q, -0.24 * f64::from(j));
                        px::ring(
                            img,
                            bold::at(cam, b[0], b[1], y),
                            rp,
                            1.6,
                            GHOST,
                            0.6 - 0.16 * f64::from(j),
                        );
                    }
                    for j in 0..3 {
                        let tail = (
                            c.0 + (f64::from(j) - 1.0) * rp * 0.6,
                            c.1 + rp * 0.92 + 2.5 * dmath::sin(t * 8.0 + f64::from(j) * 2.0),
                        );
                        px::disc(img, tail, rp * 0.36, GHOST, 0.62);
                        px::ring(img, tail, rp * 0.36, 1.4, GHOST_D, 0.9);
                    }
                    px::disc(img, c, rp, GHOST, 0.62);
                    px::ring(img, c, rp, 1.8, GHOST_D, 0.95);
                    for sgn in [-1.0, 1.0] {
                        px::disc(
                            img,
                            (c.0 + sgn * rp * 0.34 + fwd.0 * rp * 0.2, c.1 - rp * 0.08),
                            rp * 0.17,
                            GHOST_D,
                            1.0,
                        );
                    }
                    let hat = [
                        (c.0 - rp * 0.62, c.1 - rp * 0.74),
                        (c.0 + rp * 0.62, c.1 - rp * 0.74),
                        (c.0 + rp * 0.5, c.1 - rp * 2.0),
                        (c.0 - rp * 0.5, c.1 - rp * 2.0),
                        (c.0 - rp * 0.62, c.1 - rp * 0.74),
                    ];
                    px::poly(img, &hat[..4], GHOST, 0.45);
                    px::polyline(img, &hat, 1.8, GHOST_D, 0.95);
                    px::glint(img, (c.0, c.1 - rp * 2.25), 5.0, bold::WHITE, 0.9);
                }
            }
        }
    }

    /// The big one in the air.
    pub(super) fn giant_shell(&self, _p: &PictureCtx, img: &mut Pic, cam: &Cam, sh: &ShellRow, t: f64, flick: u64) {
        let (x, z, y, _) = shell_pos(sh, t);
        let c = bold::at(cam, x, z, y);
        let rp = (0.17 * bold::px_per_unit(cam, x, z, y)).max(3.2) * 3.0;
        let back = shell_pos(sh, t - 0.03);
        let pb = bold::at(cam, back.0, back.1, back.2);
        let dl = dmath::hypot(c.0 - pb.0, c.1 - pb.1).max(1e-6);
        let (ux, uy) = ((c.0 - pb.0) / dl, (c.1 - pb.1) / dl);
        match self.vis.n {
            1 => {
                // a ball of fire with a long burning tail
                for i in (1..=10u64).rev() {
                    let q = shell_pos(sh, t - 0.03 * i as f64);
                    if q.3 <= 0.0 {
                        continue;
                    }
                    let cq = bold::at(cam, q.0, q.1, q.2);
                    let wob = (px::rnd(flick, i) - 0.5) * 5.0;
                    let tail = match i {
                        1 | 2 => FIRE,
                        3..=5 => EMBER,
                        _ => SOOT,
                    };
                    px::disc(
                        img,
                        (cq.0 + wob, cq.1 - wob),
                        rp * (1.35 - 0.1 * i as f64),
                        tail,
                        0.95 - i as f64 / 13.0,
                    );
                }
                let ang = dmath::atan2(-uy, -ux);
                for j in 0..7u64 {
                    let th = ang + (j as f64 - 3.0) * 0.4;
                    let len = rp * (1.8 + 0.8 * px::rnd(flick, j + 20));
                    let tri = [
                        (
                            c.0 + rp * 1.05 * dmath::cos(th - 0.26),
                            c.1 + rp * 1.05 * dmath::sin(th - 0.26),
                        ),
                        (c.0 + len * dmath::cos(th), c.1 + len * dmath::sin(th)),
                        (
                            c.0 + rp * 1.05 * dmath::cos(th + 0.26),
                            c.1 + rp * 1.05 * dmath::sin(th + 0.26),
                        ),
                    ];
                    px::poly(img, &tri, if j % 2 == 0 { FIRE } else { EMBER }, 1.0);
                }
                px::ink_disc(img, c, rp * 1.15, EMBER, 1.0);
                px::disc(img, c, rp * 0.9, FIRE, 1.0);
                px::disc(img, (c.0 - rp * 0.12, c.1 - rp * 0.12), rp * 0.55, HOT, 1.0);
            }
            2 => {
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
            _ => {
                // an iron bomb, nose first
                let (a, b) = (rp * 1.7, rp * 0.95);
                let tail = (c.0 - ux * a * 0.85, c.1 - uy * a * 0.85);
                for sgn in [-1.0, 1.0] {
                    let fin = [
                        tail,
                        (
                            tail.0 - ux * a * 0.75 - uy * b * 1.25 * sgn,
                            tail.1 - uy * a * 0.75 + ux * b * 1.25 * sgn,
                        ),
                        (tail.0 - ux * a * 0.75, tail.1 - uy * a * 0.75),
                    ];
                    px::ink_poly(img, &fin, BRASS, 1.0);
                }
                let body: Vec<(f64, f64)> = (0..16)
                    .map(|i| {
                        let th = f64::from(i) * TAU / 16.0;
                        let (ex, ey) = (dmath::cos(th) * a, dmath::sin(th) * b);
                        (c.0 + ex * ux - ey * uy, c.1 + ex * uy + ey * ux)
                    })
                    .collect();
                px::ink_poly(img, &body, IRON, 1.0);
                let stripe = (c.0 + ux * a * 0.45, c.1 + uy * a * 0.45);
                px::line(
                    img,
                    (stripe.0 - uy * b * 0.78, stripe.1 + ux * b * 0.78),
                    (stripe.0 + uy * b * 0.78, stripe.1 - ux * b * 0.78),
                    3.5,
                    RED,
                    1.0,
                );
                px::disc(
                    img,
                    (c.0 - rp * 0.3, c.1 - rp * 0.35),
                    rp * 0.28,
                    [176.0, 170.0, 196.0],
                    0.9,
                );
            }
        }
    }

    /// The big one's landing, over everything.
    pub(super) fn vis2_boom(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        if self.vis.n == 0 {
            return;
        }
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let flick = (f.f / 2) as u64;
        let gold = bold::pale(p.col[k]);
        for e in recent(p, k, t, 1.4).filter(|e| e.kind == "big_boom") {
            let age = t - e.t;
            let (x, z, r) = (e.f(3), e.f(4), e.f(5));
            let seed = (e.t * 1000.0) as u64;
            let foot = bold::at(cam, x, z, 0.03);
            let ppu = bold::px_per_unit(cam, x, z, 0.03);
            match self.vis.n {
                1 => {
                    let u = age / 1.0;
                    if u >= 1.0 {
                        continue;
                    }
                    // a ring of flames races out, a pillar of fire stands up and falls, embers rain
                    let rr = r * (0.25 + 0.85 * bold::ease_out((u / 0.5).min(1.0)));
                    for i in 0..22u64 {
                        let ang = i as f64 * TAU / 22.0 + px::rnd(seed, i);
                        let h = 1.3 * (1.0 - u) * (0.55 + 0.45 * px::rnd(seed + flick, i));
                        tongue(
                            img,
                            cam,
                            x,
                            z,
                            rr,
                            ang,
                            0.2,
                            h,
                            0.25,
                            if i % 2 == 0 { FIRE } else { EMBER },
                            (2.5 * (1.0 - u)).min(1.0),
                        );
                    }
                    let rise = bold::ease_out((u / 0.22).min(1.0)) * (1.0 - u).max(0.0);
                    for (shade, wide, tall) in [(EMBER, 1.0, 1.0), (FIRE, 0.7, 0.82), (HOT, 0.38, 0.6)] {
                        let hw = ppu * 0.62 * wide * (1.0 - 0.4 * u);
                        let hh = ppu * 2.9 * tall * rise;
                        let lick = |n: u64| 0.8 + 0.4 * px::rnd(seed + flick, n);
                        let pillar = [
                            (foot.0 - hw, foot.1),
                            (foot.0 - hw * 0.8 * lick(1), foot.1 - hh * 0.45),
                            (foot.0 - hw * 0.4 * lick(2), foot.1 - hh * 0.8),
                            (foot.0 + hw * 0.1 * (lick(3) - 1.0), foot.1 - hh),
                            (foot.0 + hw * 0.4 * lick(4), foot.1 - hh * 0.8),
                            (foot.0 + hw * 0.8 * lick(5), foot.1 - hh * 0.45),
                            (foot.0 + hw, foot.1),
                        ];
                        if hh > 2.0 {
                            if wide >= 1.0 {
                                px::ink_poly(img, &pillar, shade, (2.5 * (1.0 - u)).min(1.0));
                            } else {
                                px::poly(img, &pillar, shade, (2.5 * (1.0 - u)).min(1.0));
                            }
                        }
                    }
                    if u < 0.16 {
                        let s1 = 40.0 + 800.0 * u;
                        px::ink_star(img, foot, s1, s1 * 0.4, 14, e.t * 7.0, HOT, 1.0);
                    }
                    for i in 0..24u64 {
                        let ang = px::rnd(seed, i + 30) * TAU;
                        let d = r * (0.2 + 1.0 * u) * px::rnd(seed, i + 60);
                        let yy = 0.3 + 2.6 * (1.0 - (1.0 - u) * (1.0 - u)) * (0.3 + 0.7 * px::rnd(seed, i + 90));
                        let q = bold::at(cam, x + d * dmath::cos(ang), z + d * dmath::sin(ang), yy);
                        px::disc(img, q, 2.4, if i % 3 == 0 { HOT } else { FIRE }, 1.0 - u);
                    }
                    px::chips(img, foot, age, 0.7, 20, 100.0, seed, EMBER);
                }
                2 => {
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
                _ => {
                    let u = age / 1.3;
                    if u >= 1.0 {
                        continue;
                    }
                    // a mushroom of smoke and fire stands up over the spot
                    let alpha = ((1.0 - u) / 0.35).min(1.0);
                    let ink = u < 0.65;
                    let puff = |img: &mut Pic, q: (f64, f64), rad: f64, shade: V3| {
                        if ink {
                            px::ink_disc(img, q, rad, shade, 1.0);
                        } else {
                            px::disc(img, q, rad, shade, alpha);
                        }
                    };
                    let ring = world_ring(
                        cam,
                        x,
                        z,
                        0.03,
                        r * (0.3 + 1.1 * bold::ease_out((u / 0.35).min(1.0))),
                        48,
                    );
                    px::ink_polyline(img, &ring, 3.5 * (1.0 - u) + 0.5, bold::WHITE, (1.0 - u / 0.5).max(0.0));
                    for i in 0..12u64 {
                        let ang = i as f64 * TAU / 12.0 + px::rnd(seed, i);
                        let d = r * (0.3 + 0.75 * bold::ease_out((u / 0.5).min(1.0)));
                        let q = bold::at(cam, x + d * dmath::cos(ang), z + d * dmath::sin(ang), 0.12);
                        px::disc(img, q, 9.0 + 8.0 * u, SMOKE, 0.8 * alpha);
                    }
                    let top = 2.5 * bold::ease_out((u / 0.45).min(1.0));
                    for j in 0..6 {
                        let w = f64::from(j) / 6.0;
                        let q = bold::at(cam, x, z, 0.15 + top * w);
                        let shade = if u < 0.5 && j < 2 {
                            FIRE
                        } else if u < 0.4 && j < 4 {
                            EMBER
                        } else {
                            SMOKE
                        };
                        puff(
                            img,
                            (q.0 + 3.0 * dmath::sin(age * 9.0 + f64::from(j)), q.1),
                            ppu * (0.46 - 0.05 * f64::from(j)),
                            shade,
                        );
                    }
                    let cap = bold::at(cam, x, z, 0.15 + top);
                    let spread = ppu * 0.85 * (0.35 + 0.65 * bold::ease_out((u / 0.6).min(1.0)));
                    for i in 0..8u64 {
                        let ang = i as f64 * TAU / 7.0;
                        let (dx, dy) = if i == 7 {
                            (0.0, -0.25)
                        } else {
                            (dmath::cos(ang), dmath::sin(ang) * 0.42)
                        };
                        let q = (cap.0 + dx * spread, cap.1 + dy * spread);
                        let under = dy > 0.15 && u < 0.5;
                        puff(
                            img,
                            q,
                            ppu * 0.5 * (0.85 + 0.3 * px::rnd(seed, i + 40)),
                            if under { FIRE } else { SMOKE },
                        );
                        if ink && !under {
                            px::disc(
                                img,
                                (q.0 - ppu * 0.12, q.1 - ppu * 0.14),
                                ppu * 0.2,
                                [232.0, 226.0, 216.0],
                                1.0,
                            );
                        }
                    }
                    if age < 0.14 {
                        px::ink_star(img, foot, 40.0 + 500.0 * age, 16.0, 12, e.t * 7.0, HOT, 1.0);
                    }
                    px::chips(img, foot, age, 0.6, 16, 90.0, seed, IRON);
                }
            }
        }
    }
}
