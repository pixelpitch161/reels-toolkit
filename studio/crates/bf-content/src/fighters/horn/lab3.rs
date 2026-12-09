//! FRENCH HORN's rework, round 3, in the picture: the specials of `bf_sim::brain::horn3`, built on the
//! flamethrower and drawn as they would look in the app. It goes with the workbench once the picks are built.

use super::*;

/// The blue flame: a white core through ice blue to a violet rim.
pub(super) const BLUE: [Band; 7] = [
    (1.62, [255.0, 255.0, 255.0], 1.0),
    (1.14, [196.0, 240.0, 255.0], 1.0),
    (0.80, [96.0, 192.0, 255.0], 1.0),
    (0.56, [44.0, 112.0, 255.0], 1.0),
    (0.38, [70.0, 56.0, 226.0], 0.96),
    (0.26, [76.0, 30.0, 150.0], 0.8),
    (0.18, [30.0, 14.0, 70.0], 0.5),
];
const OIL: V3 = [140.0, 96.0, 22.0];
const OIL_LT: V3 = [255.0, 220.0, 130.0];
const TELL: V3 = [1.5, 0.32, 0.2];

/// A ball of fire in the air at `q`, `y` high, moving along `v` (and `vy` upward), with its tail behind it.
#[allow(clippy::too_many_arguments)]
fn fireball(fld: &mut Field, cam: &Cam, q: W2, y: f64, v: W2, vy: f64, size: f64, t: f64, seed: u64) {
    let a = vfx::at(cam, q[0].clamp(-A, A), q[1].clamp(-A, A), y);
    fld.splat(a.s, 0.3 * size * a.ppu, 2.3, a.z - 0.1);
    for j in 1..7u64 {
        let back = j as f64 * 0.034;
        let wob = (rnd(seed + j, (t * 30.0) as u64) - 0.5) * 0.14;
        let qq = [q[0] - v[0] * back + wob, q[1] - v[1] * back - wob];
        let b = vfx::at(cam, qq[0].clamp(-A, A), qq[1].clamp(-A, A), (y - vy * back).max(0.05));
        fld.splat(
            b.s,
            (0.27 - 0.03 * j as f64) * size * b.ppu,
            1.15 - 0.15 * j as f64,
            b.z,
        );
    }
}

/// A blast at `c`, `age` seconds old: a white flash, a ball of fire that rolls up and out, pale smoke after.
#[allow(clippy::too_many_arguments)]
fn blast(fld: &mut Field, sm: &mut Field, hz: &mut Field, cam: &Cam, c: W2, age: f64, seed: u64, big: f64) {
    if age < 0.5 {
        for j in 0..18u64 {
            let (an, el) = (rnd(seed, j * 4) * TAU, rnd(seed, j * 4 + 1) * 1.25);
            let far = (0.25 + 0.75 * rnd(seed, j * 4 + 2)) * 0.85 * big * (1.0 - dmath::exp(-9.0 * age));
            let q = inside(add(c, dirw(an), far * dmath::cos(el)));
            let a = vfx::at(cam, q[0], q[1], 0.45 + far * dmath::sin(el) + 0.7 * age);
            let heat = dmath::pow((1.0 - age / 0.5).max(0.0), 0.9) * 1.35;
            fld.splat(a.s, (0.24 + 0.5 * age) * big * a.ppu, heat, a.z - 0.3);
        }
        if age < 0.09 {
            let a = vfx::at(cam, c[0], c[1], 0.6);
            fld.splat(a.s, big * a.ppu, 3.0 * (1.0 - age / 0.09), a.z - 0.9);
        }
        let a = vfx::at(cam, c[0], c[1], 1.3);
        hz.oval(a.s, a.ppu, 1.3 * a.ppu, 0.7 * (1.0 - age / 0.5), a.z);
    }
    if age > 0.1 && age < 1.1 {
        let sa = age - 0.1;
        for j in 0..8u64 {
            let an = rnd(seed + 7, j * 3) * TAU;
            let rr = (0.15 + 0.5 * rnd(seed + 7, j * 3 + 1)) * big;
            let q = inside(add(c, dirw(an), rr * (0.6 + 0.6 * sa)));
            let a = vfx::at(cam, q[0], q[1], 0.5 + (1.3 + rnd(seed + 7, j * 3 + 2)) * sa * 1.4);
            sm.splat(
                a.s,
                (0.3 + 0.36 * sa) * big * a.ppu,
                0.7 * (1.0 - sa) * ss(0.0, 0.12, sa),
                a.z - 0.2,
            );
        }
    }
}

/// A pool of fire on the floor.
#[allow(clippy::too_many_arguments)]
fn pool_fire(fld: &mut Field, sm: &mut Field, cam: &Cam, c: W2, r: f64, t: f64, seed: u64, strength: f64) {
    standing_fire(fld, Some(sm), cam, c, t, seed, 1.5 * r / 0.5, strength, None);
    for j in 0..5u64 {
        let q = add(c, dirw(j as f64 * TAU / 5.0 + rnd(seed, 40 + j)), r * 0.62);
        standing_fire(
            fld,
            None,
            cam,
            inside(q),
            t,
            seed * 7 + j,
            1.15 * r / 0.5,
            strength,
            None,
        );
    }
}

/// The fire as one unbroken stream: every point of it left the bell a moment ago and keeps the way it was sent.
#[allow(clippy::too_many_arguments)]
fn stream(
    fld: &mut Field,
    cam: &Cam,
    js: &[Jet],
    t: f64,
    life: f64,
    rad: (f64, f64),
    heat: (f64, f64),
    want: impl Fn(&Jet) -> bool,
) {
    let lim = A - 0.06;
    let mut pairs: Vec<(Jet, Jet)> = js.windows(2).map(|w| (w[0], w[1])).collect();
    if let Some(&last) = js.last() {
        if t - last.t < 0.05 {
            pairs.push((last, Jet { t, ..last }));
        }
    }
    for (a, b) in pairs {
        if !(a.on && b.on && want(&b)) || b.t - a.t > 0.06 {
            continue;
        }
        let mut dth = b.th - a.th;
        while dth > PI {
            dth -= TAU;
        }
        while dth < -PI {
            dth += TAU;
        }
        for m in 0..6 {
            let q = m as f64 / 6.0;
            let age = t - (a.t + (b.t - a.t) * q);
            if age < 0.0 || age > life {
                continue;
            }
            let s = age / life;
            let u = dirw(a.th + dth * q);
            let d = R + 0.04 + PUFF_SPEED * b.rk * (1.0 - dmath::exp(-PUFF_DRAG * age)) / PUFF_DRAG;
            let mut c = add(add(lerp(a.o, b.o, q), u, d), b.v, 0.35 * age);
            let mut up = 0.0;
            for x in &mut c {
                if x.abs() > lim {
                    up += (x.abs() - lim) * 0.8;
                    *x = lim * x.signum();
                }
            }
            let at = vfx::at(cam, c[0], c[1], 0.6 + age * age + up);
            fld.splat(
                at.s,
                (rad.0 + (rad.1 - rad.0) * s) * at.ppu,
                heat.0 + (heat.1 - heat.0) * s,
                at.z,
            );
        }
    }
}

/// A warning on the floor in the shape of a slice: filled, with bands that run outward, and a bright edge.
#[allow(clippy::too_many_arguments)]
fn sector(ic: &mut [V3], c: &CanvasCtx<'_>, from: W2, th0: f64, half: f64, r0: f64, r1: f64, tint: V3, k: f64, t: f64) {
    let u = dirw(th0);
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        if x.abs() > A || z.abs() > A {
            continue;
        }
        let rel = [x - from[0], z - from[1]];
        let d = dmath::hypot(rel[0], rel[1]);
        if d < r0 || d > r1 {
            continue;
        }
        let an = dmath::atan2((rel[0] * u[1] - rel[1] * u[0]).abs(), rel[0] * u[0] + rel[1] * u[1]);
        if an > half {
            continue;
        }
        let edge = (half - an) * d < 0.07 || d - r0 < 0.07 || r1 - d < 0.07;
        let band = if dmath::fmod(d * 2.6 - t * 5.0 + 100.0, 1.0) < 0.45 {
            1.0
        } else {
            0.4
        };
        let v = k * if edge { 1.5 } else { 0.42 * band };
        for i in 0..3 {
            light[i] += tint[i] * v;
        }
    }
}

/// Where the tip of the whip is, `tau` seconds from its crack (and `wait` since it was drawn): how far round
/// (-1 drawn back, 0 on the mark, 1 past it), how far its tip trails, and how much of its length is out.
fn whip_at(tau: f64, wait: f64) -> (f64, f64, f64) {
    if tau < -0.16 {
        let q = ((tau + wait) / (wait - 0.16).max(0.02)).clamp(0.0, 1.0);
        let q = q * q * (3.0 - 2.0 * q);
        (-0.35 - 0.65 * q, 0.25, 0.2 + 0.35 * q)
    } else if tau < 0.0 {
        let x = (tau + 0.16) / 0.16;
        let g = -1.0 + x * x;
        (g, 0.25 + 1.1 * (1.0 - g.abs()), 0.55 + 0.45 * x)
    } else {
        let x = (tau / 0.14).min(1.0);
        let g = 1.0 - (1.0 - x) * (1.0 - x);
        (g, 0.25 + 1.1 * (1.0 - g), 1.0 - 0.35 * x)
    }
}

/// The lash of the whip: points from the bell out to its tip.
fn lash(me: W2, base: f64, lag: f64, dirn: f64, reach: f64, t: f64) -> Vec<(W2, f64)> {
    (0..=26)
        .map(|i| {
            let s = i as f64 / 26.0;
            let an = base - dirn * lag * s * s + 0.1 * dmath::sin(t * 11.0 + s * 7.0) * s;
            (add(me, dirw(an), R + 0.35 + s * reach), s)
        })
        .collect()
}

impl HornLook {
    /// The specials over the ring.
    #[allow(clippy::too_many_lines)]
    pub(super) fn r3_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let me = f.fs[k].p;
        let foe = f.fs[o].p;
        let js = jets(p, k, t, 0.9);
        let th = js.last().map_or(0.0, |j| j.th);
        let u = dirw(th);
        let evs: Vec<&Event> = recent(p, k, t, 6.5).collect();
        if !evs.iter().any(|e| {
            matches!(
                e.kind.as_str(),
                "backdraft"
                    | "bd_go"
                    | "blue"
                    | "fwall"
                    | "fireball"
                    | "fb_burst"
                    | "pool"
                    | "spin"
                    | "rain_up"
                    | "rain_land"
                    | "flash"
                    | "oil"
                    | "oil_aim"
                    | "oiled"
                    | "whip_tell"
                    | "whip_go"
            )
        }) {
            return;
        }
        let tick = (t * 14.0) as u64;
        let mut fld = Field::new();
        let mut cold = Field::new();
        let mut sm = Field::new();
        let mut hz = Field::new();
        let mouth = add(me, u, R * 0.8 + 0.66);

        // ---- which fireballs are still flying, and where
        let mut balls: Vec<(i64, f64, W2, W2)> = Vec::new();
        let mut oiled: Option<(f64, f64)> = None;
        let mut lit: Option<f64> = None;
        let mut slick: Option<(f64, W2, f64, f64, f64, f64)> = None;
        for e in &evs {
            match e.kind.as_str() {
                "fx_fb" if t - e.t < 0.12 => {
                    let id = e.i(3);
                    let v = (id, e.t, [e.f(4), e.f(5)], [e.f(6), e.f(7)]);
                    match balls.iter_mut().find(|b| b.0 == id) {
                        Some(b) => *b = v,
                        None => balls.push(v),
                    }
                }
                "fb_burst" => balls.retain(|b| b.0 != e.i(3)),
                "oiled" => {
                    oiled = Some((e.t, e.f(3)));
                    lit = None;
                }
                "ignite" => lit = Some(e.t),
                "oil" => slick = Some((e.t, [e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(9))),
                "slick_lit" => slick = slick.map(|s| (s.0, s.1, s.2, s.3, s.4, e.t - s.0)),
                _ => {}
            }
        }

        // ---- everything that burns
        for e in &evs {
            let age = t - e.t;
            let sd = seed_of(e, 0);
            match e.kind.as_str() {
                // the hand is in the bell: fire licks out round it, and smoke leaks
                "backdraft" if age < e.f(3) => {
                    let q = age / e.f(3);
                    for j in 0..10u64 {
                        let ph = dmath::fmod(t * (3.0 + 4.0 * q) + j as f64 / 10.0, 1.0);
                        let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                        let c = add(
                            add(mouth, perp(u), side * (0.14 + (0.25 + 0.2 * q) * ph)),
                            u,
                            0.1 - 0.3 * ph,
                        );
                        let a = vfx::at(cam, c[0], c[1], 0.6 + (0.5 + 0.5 * q) * ph);
                        fld.splat(
                            a.s,
                            (0.15 + 0.13 * q) * (1.0 - 0.5 * ph) * a.ppu,
                            (0.8 + 1.1 * q) * (1.0 - ph),
                            a.z - 0.1,
                        );
                        if j % 3 == 0 {
                            let a2 = vfx::at(cam, c[0], c[1], 0.9 + 1.2 * ph);
                            sm.splat(a2.s, (0.12 + 0.2 * ph) * a2.ppu, 0.5 * (1.0 - ph), a2.z);
                        }
                    }
                }
                "bd_go" if age < 1.3 => {
                    let (c, th0, reach, half) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7));
                    if age < 0.6 {
                        let front = reach * (1.0 - dmath::exp(-age * 10.0));
                        for j in 0..70u64 {
                            let an = th0 + (rnd(sd, j * 3) - 0.5) * 2.0 * half;
                            let fr_ = 0.25 + 0.75 * rnd(sd, j * 3 + 1);
                            let q = inside(add(c, dirw(an), R + 0.2 + front * fr_));
                            let lift = 0.5 + 0.7 * age + rnd(sd, j * 3 + 2) * age * 2.6;
                            let a = vfx::at(cam, q[0], q[1], lift);
                            let heat = dmath::pow((1.0 - age / 0.6).max(0.0), 0.8) * (0.6 + 1.0 * fr_);
                            fld.splat(a.s, (0.2 + 0.85 * age + 0.2 * fr_) * a.ppu, heat, a.z - 0.2);
                        }
                        if age < 0.1 {
                            let m = add(c, dirw(th0), R + 0.5);
                            let a = vfx::at(cam, m[0], m[1], 0.6);
                            fld.splat(a.s, 1.2 * a.ppu, 3.2 * (1.0 - age / 0.1), a.z - 0.9);
                        }
                        let m = add(c, dirw(th0), reach * 0.5);
                        let a = vfx::at(cam, m[0], m[1], 1.2);
                        hz.oval(a.s, 2.0 * a.ppu, 1.6 * a.ppu, 0.8 * (1.0 - age / 0.6), a.z);
                    }
                    if age > 0.25 {
                        let sa = (age - 0.25) / 1.05;
                        for j in 0..12u64 {
                            let an = th0 + (rnd(sd + 3, j * 3) - 0.5) * 2.0 * half;
                            let q = inside(add(c, dirw(an), 0.8 + reach * rnd(sd + 3, j * 3 + 1)));
                            let a = vfx::at(cam, q[0], q[1], 0.6 + 1.8 * sa * (0.6 + rnd(sd + 3, j * 3 + 2)));
                            sm.splat(a.s, (0.3 + 0.4 * sa) * a.ppu, 0.6 * (1.0 - sa) * ss(0.0, 0.15, sa), a.z);
                        }
                    }
                }
                "fwall" => {
                    let (a_, b_, rise, life) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), e.f(8));
                    if age < rise + life {
                        let n = (len(sub(b_, a_)) / 0.27).ceil().max(2.0) as u64;
                        let up = age >= rise;
                        let st = if up {
                            0.82 * ss(0.0, 0.22, age - rise) * ((rise + life - age) / 0.5).min(1.0)
                        } else {
                            0.55
                        };
                        for i in 0..n {
                            let s = (i as f64 + 0.5) / n as f64;
                            if !up && (s - 0.5).abs() * 2.0 > age / rise {
                                continue;
                            }
                            let c = lerp(a_, b_, s);
                            let wave = 0.5 + 0.5 * dmath::sin(i as f64 * 0.8 - t * 5.5);
                            let size = if up { 2.0 + 0.7 * wave } else { 0.6 };
                            let smoke = if i % 3 == 0 && up { Some(&mut sm) } else { None };
                            standing_fire(&mut fld, smoke, cam, c, t, sd + i, size, st, None);
                            if up {
                                // tall tongues that travel along it
                                let ph = dmath::fmod(t * 1.9 + rnd(sd + i, 9), 1.0);
                                let a = vfx::at(cam, c[0], c[1], 0.5 + (0.9 + 0.8 * wave) * ph);
                                fld.splat(a.s, (0.2 - 0.1 * ph) * a.ppu, 0.7 * (1.0 - ph) * st, a.z);
                                if i % 4 == 0 {
                                    let h = vfx::at(cam, c[0], c[1], 1.6);
                                    hz.oval(h.s, 0.4 * h.ppu, 0.9 * h.ppu, 0.5 * st, h.z);
                                }
                            }
                        }
                    }
                }
                "fb_burst" if age < 1.1 => {
                    blast(&mut fld, &mut sm, &mut hz, cam, [e.f(4), e.f(5)], age, sd, 0.8);
                }
                "rain_land" if age < 1.1 => {
                    blast(&mut fld, &mut sm, &mut hz, cam, [e.f(4), e.f(5)], age, sd, 1.0);
                }
                "ignite" if age < 1.1 => {
                    blast(&mut fld, &mut sm, &mut hz, cam, [e.f(3), e.f(4)], age, sd, 1.35);
                }
                "pool" if age < e.f(6) => {
                    let keep = e.f(6);
                    let st = ss(0.0, 0.15, age) * ((keep - age) / 0.4).min(1.0);
                    pool_fire(&mut fld, &mut sm, cam, [e.f(3), e.f(4)], e.f(5), t, sd, st);
                }
                "rain_up" => {
                    let (mark, fall, from) = ([e.f(4), e.f(5)], e.f(6), [e.f(7), e.f(8)]);
                    if age < 0.3 {
                        // up out of the bell and out of sight
                        fireball(&mut fld, cam, from, 0.9 + 26.0 * age, [0.0, 0.0], 26.0, 0.9, t, sd);
                    }
                    let left = fall - age;
                    if left > 0.0 && left < 0.3 {
                        fireball(&mut fld, cam, mark, 0.3 + 24.0 * left, [0.0, 0.0], -24.0, 1.1, t, sd);
                    }
                }
                "flash" => {
                    let (catch, shrink, hold, fade) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let (r0, r1) = (e.f(7), e.f(8));
                    if age < catch + shrink + hold + fade {
                        let safe = r0 + (r1 - r0) * ((age - catch) / shrink).clamp(0.0, 1.0);
                        let alive = if age > catch + shrink + hold {
                            1.0 - (age - catch - shrink - hold) / fade
                        } else {
                            1.0
                        };
                        // the ropes catch from the corners in
                        let cov = (age / catch).min(1.0);
                        for side in 0..4u64 {
                            for i in 0..24u64 {
                                let s = (i as f64 + 0.5) / 24.0;
                                if s.min(1.0 - s) * 2.0 > cov {
                                    continue;
                                }
                                let v = -A + 2.0 * A * s;
                                let q = match side {
                                    0 => [v, -A],
                                    1 => [v, A],
                                    2 => [-A, v],
                                    _ => [A, v],
                                };
                                let ph = dmath::fmod(t * 2.3 + rnd(side * 100 + i, 0), 1.0);
                                let a = vfx::at(cam, q[0], q[1], 0.42 + 1.0 * ph);
                                fld.splat(a.s, (0.2 - 0.1 * ph) * a.ppu, (1.0 - ph) * 0.95 * alive, a.z);
                            }
                        }
                        // the floor burns from the ropes in
                        if age > catch {
                            let g = 0.47;
                            for ix in -6..=6i64 {
                                for iz in -6..=6i64 {
                                    let s2 = ((ix + 7) * 31 + (iz + 7)) as u64;
                                    let c = [
                                        ix as f64 * g + (rnd(s2, 0) - 0.5) * 0.3,
                                        iz as f64 * g + (rnd(s2, 1) - 0.5) * 0.3,
                                    ];
                                    let d = len(c);
                                    if d < safe + 0.22 || c[0].abs() > A - 0.08 || c[1].abs() > A - 0.08 {
                                        continue;
                                    }
                                    let breathe = 0.75 + 0.25 * dmath::sin(t * 2.6 + rnd(s2, 3) * TAU);
                                    let st = (0.3 + 0.36 * ss(0.0, 0.5, d - safe - 0.22)) * alive * breathe;
                                    let smoke = if s2 % 5 == 0 { Some(&mut sm) } else { None };
                                    standing_fire(&mut fld, smoke, cam, c, t, s2, 1.15 + 0.6 * rnd(s2, 2), st, None);
                                }
                            }
                        }
                    }
                }
                "whip_tell" => {
                    let (th0, wait, r1, half, dirn) = (e.f(4), e.f(5), e.f(7), e.f(8), e.f(9));
                    let tau = age - wait;
                    if tau < 0.5 {
                        let reach = r1 - R - 0.35;
                        let fade = if tau > 0.14 {
                            (1.0 - (tau - 0.14) / 0.36).max(0.0)
                        } else {
                            1.0
                        };
                        let (g, lag, out) = whip_at(tau, wait);
                        let tip = th0 + dirn * (half + 0.25) * g;
                        for (c, s) in lash(me, tip + dirn * lag, lag, dirn, reach * out, t) {
                            let c = inside(c);
                            let a = vfx::at(cam, c[0], c[1], 0.62 + 0.4 * dmath::sin(s * PI));
                            fld.splat(a.s, (0.27 - 0.14 * s) * a.ppu, (2.1 - 0.8 * s) * fade, a.z);
                        }
                        // the fire it leaves hanging where the tip went by
                        for j in 0..34u64 {
                            let ti = -0.16 + 0.3 * j as f64 / 33.0;
                            let since = tau - ti;
                            if !(0.0..0.42).contains(&since) {
                                continue;
                            }
                            let (gi, _, oi) = whip_at(ti, wait);
                            let rr = R + 0.35 + reach * oi * (0.8 + 0.2 * rnd(seed_of(e, 5), j));
                            let c = inside(add(me, dirw(th0 + dirn * (half + 0.25) * gi), rr));
                            let a = vfx::at(cam, c[0], c[1], 0.6 + 0.9 * since);
                            fld.splat(a.s, (0.2 + 0.4 * since) * a.ppu, 1.25 * (1.0 - since / 0.42), a.z);
                        }
                    }
                }
                _ => {}
            }
        }
        for &(id, te, pos, v) in &balls {
            let q = add(pos, v, t - te);
            fireball(&mut fld, cam, inside(q), 0.62, v, 0.0, 1.0, t, id as u64);
        }
        // the blue flame is one hard lance
        stream(&mut cold, cam, &js, t, PUFF_LIFE * 0.9, (0.1, 0.2), (2.3, 1.0), |j| {
            j.blue
        });
        // the ring of fire: one whirling arm, and the fire it leaves standing round the Horn
        if let Some(e) = evs.iter().rev().find(|e| e.kind == "spin") {
            let (t0, t1) = (e.t + e.f(3), e.t + e.f(3) + e.f(4));
            if t > t0 && t < t1 + 0.9 {
                stream(&mut fld, cam, &js, t, PUFF_LIFE, (0.16, 0.5), (2.0, 0.75), |j| {
                    j.t >= t0 && j.t <= t1 + 0.05
                });
                for w in js.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    if !(a.on && b.on) || b.t < t0 || b.t > t1 + 0.05 {
                        continue;
                    }
                    let mut dth = b.th - a.th;
                    while dth > PI {
                        dth -= TAU;
                    }
                    while dth < -PI {
                        dth += TAU;
                    }
                    for m in 0..3 {
                        let q = m as f64 / 3.0;
                        let since = t - (a.t + (b.t - a.t) * q) - 0.28;
                        if !(0.0..0.6).contains(&since) {
                            continue;
                        }
                        let c = add(lerp(a.o, b.o, q), dirw(a.th + dth * q), 3.45);
                        if c[0].abs() > A - 0.1 || c[1].abs() > A - 0.1 {
                            continue;
                        }
                        let sd = (b.t * 1000.0) as u64 + m;
                        standing_fire(&mut fld, None, cam, c, t, sd, 1.6, 1.0 - since / 0.6, None);
                    }
                }
            }
        }
        // an enemy that was oiled and lit stays alight
        if let (Some((t0, dur)), Some(tl)) = (oiled, lit) {
            if t < t0 + dur {
                let k_ = ss(0.0, 0.2, t - tl) * ((t0 + dur - t) / 0.4).min(1.0);
                let front = vfx::at(cam, foe[0], foe[1], R).z - R * 0.9;
                for j in 0..16u64 {
                    let ph = dmath::fmod(t * (1.6 + 0.7 * rnd(j, 1)) + rnd(j, 2), 1.0);
                    let q = add(foe, dirw(rnd(j, 3) * TAU + t * 0.6), 0.18 + 0.4 * rnd(j, 4));
                    let a = vfx::at(cam, q[0], q[1], R * 1.0 + 0.2 + ph * 1.5);
                    fld.splat(
                        a.s,
                        (0.3 - 0.16 * ph) * a.ppu,
                        (1.0 - ph) * 1.05 * k_ * ss(0.0, 0.1, ph),
                        front,
                    );
                }
            }
        }
        // the oil on the floor goes up from the bell outward
        if let Some((t0, from, th0, reach, _, lit_at)) = slick {
            let since = t - t0 - lit_at;
            if lit_at > 0.0 && (0.0..0.5).contains(&since) {
                let front = reach * (since / 0.25).min(1.0);
                for j in 0..14u64 {
                    let d = 0.9 + (reach - 0.9) * j as f64 / 13.0;
                    if d > front {
                        continue;
                    }
                    let c = inside(add(from, dirw(th0 + (rnd(j, 7) - 0.5) * 0.3), d));
                    standing_fire(&mut fld, None, cam, c, t, 900 + j, 1.5, 1.0 - since / 0.5, None);
                }
            }
        }
        vfx::haze(arr, &hz, t, 2.0);
        vfx::smoke(arr, depth, &sm, t, FUME_DK, FUME_LT, 0.42);
        vfx::burn(
            arr,
            depth,
            &fld,
            t,
            &Flame {
                cell: 7.0,
                rough: 0.5,
                ..Flame::fire((0.0, -30.0))
            },
        );
        let (a0, a1) = (
            vfx::at(cam, me[0], me[1], 0.6),
            vfx::at(cam, me[0] + u[0], me[1] + u[1], 0.6),
        );
        vfx::burn(
            arr,
            depth,
            &cold,
            t,
            &Flame {
                bands: &BLUE,
                cell: 5.0,
                rough: 0.22,
                halo: [70.0, 130.0, 255.0],
                ..Flame::fire(((a1.s.0 - a0.s.0) * 5.0, (a1.s.1 - a0.s.1) * 5.0))
            },
        );

        // ---- sparks, flashes and what is not fire
        for e in &evs {
            let age = t - e.t;
            let sd = seed_of(e, 1);
            match e.kind.as_str() {
                "backdraft" if age < e.f(3) => {
                    // the stopper: a hand-shaped plug in the mouth, and the pressure behind it
                    let q = age / e.f(3);
                    let m = vfx::at(cam, mouth[0], mouth[1], 0.6);
                    let pulse = 0.6 + 0.4 * dmath::sin(t * (14.0 + 30.0 * q));
                    glow(
                        arr,
                        depth,
                        m.s,
                        10.0 + 18.0 * q,
                        m.z - 0.1,
                        [255.0, 196.0, 110.0],
                        (0.6 + 1.1 * q) * pulse,
                    );
                    let n = (age / 0.11).floor();
                    spray(
                        arr,
                        depth,
                        cam,
                        mouth,
                        0.6,
                        age - n * 0.11,
                        sd + n as u64,
                        5 + (10.0 * q) as u64,
                        4.5 + 5.0 * q,
                        Some((th + if n as u64 % 2 == 0 { 1.4 } else { -1.4 }, 0.5)),
                        SPARK_HOT,
                        0.3,
                    );
                }
                "bd_go" if age < 0.8 => {
                    let c = [e.f(3), e.f(4)];
                    spray(
                        arr,
                        depth,
                        cam,
                        add(c, dirw(e.f(5)), R + 0.4),
                        0.6,
                        age,
                        sd,
                        60,
                        13.0,
                        Some((e.f(5), e.f(7))),
                        SPARK_HOT,
                        0.8,
                    );
                    if age < 0.12 {
                        let m = vfx::at(cam, c[0] + dirw(e.f(5))[0], c[1] + dirw(e.f(5))[1], 0.6);
                        glow(
                            arr,
                            depth,
                            m.s,
                            46.0,
                            m.z - 1.0,
                            [255.0, 244.0, 210.0],
                            2.0 * (1.0 - age / 0.12),
                        );
                    }
                }
                "blue" if age < e.f(3) => {
                    // a white-hot core down the middle of the lance, and sparks where it meets a rope
                    let far = wall_dist(me, u).min(6.1);
                    let end = add(me, u, (far - 0.05).max(1.0));
                    let (s0, s1) = (vfx::at(cam, mouth[0], mouth[1], 0.6), vfx::at(cam, end[0], end[1], 0.6));
                    let fl = 0.75 + 0.25 * dmath::sin(t * 80.0);
                    let mid = (s0.s.0 + (s1.s.0 - s0.s.0) * 0.8, s0.s.1 + (s1.s.1 - s0.s.1) * 0.8);
                    vfx::seg(
                        arr,
                        depth,
                        s0.s,
                        mid,
                        s0.z.min(s1.z) - 0.05,
                        1.0,
                        [236.0, 250.0, 255.0],
                        0.9 * fl,
                    );
                    if far < 6.0 {
                        let n = (age / 0.07).floor();
                        let back = dmath::atan2(-u[1], -u[0]);
                        spray(
                            arr,
                            depth,
                            cam,
                            end,
                            0.6,
                            age - n * 0.07,
                            sd + n as u64,
                            9,
                            6.0,
                            Some((back, 1.2)),
                            SPARK_VOLT,
                            0.35,
                        );
                        glow(arr, depth, s1.s, 13.0, s1.z - 0.3, [150.0, 200.0, 255.0], 1.1 * fl);
                    }
                }
                "fwall" if age < e.f(7) => {
                    // the fuse: sparks run out from the middle to both ropes
                    let (a_, b_) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let q = age / e.f(7);
                    let n = (age / 0.08).floor();
                    for end in [0.5 + 0.5 * q, 0.5 - 0.5 * q] {
                        let c = lerp(a_, b_, end);
                        spray(
                            arr,
                            depth,
                            cam,
                            c,
                            0.1,
                            age - n * 0.08,
                            sd + n as u64,
                            7,
                            4.0,
                            None,
                            SPARK_HOT,
                            0.3,
                        );
                        let s = vfx::at(cam, c[0], c[1], 0.1);
                        glow(arr, depth, s.s, 8.0, s.z - 0.2, [255.0, 220.0, 150.0], 1.0);
                    }
                }
                "fireball" if age < 0.16 => {
                    let s = vfx::at(cam, e.f(4), e.f(5), 0.62);
                    glow(
                        arr,
                        depth,
                        s.s,
                        15.0,
                        s.z - 0.2,
                        [255.0, 232.0, 150.0],
                        1.6 * (1.0 - age / 0.16),
                    );
                }
                "fb_bank" if age < 0.5 => {
                    let c = [e.f(4), e.f(5)];
                    spray(arr, depth, cam, c, 0.6, age, sd, 16, 6.0, None, SPARK_HOT, 0.45);
                }
                "fb_burst" | "rain_land" if age < 0.7 => {
                    let c = [e.f(4), e.f(5)];
                    spray(arr, depth, cam, c, 0.5, age, sd, 24, 6.5, None, SPARK_HOT, 0.7);
                }
                "rain_up" if age < 0.2 => {
                    let s = vfx::at(cam, e.f(7), e.f(8), 1.0);
                    glow(
                        arr,
                        depth,
                        s.s,
                        18.0,
                        s.z - 0.6,
                        [255.0, 226.0, 140.0],
                        1.4 * (1.0 - age / 0.2),
                    );
                    spray(
                        arr,
                        depth,
                        cam,
                        [e.f(7), e.f(8)],
                        1.0,
                        age,
                        sd,
                        8,
                        3.0,
                        None,
                        SPARK_HOT,
                        0.3,
                    );
                }
                "oil" if age < 0.7 => {
                    // the oil itself: drops thrown out in a fan, that fall and splash
                    let (c, th0, reach, half) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7));
                    for j in 0..150u64 {
                        let an = th0 + (rnd(sd, j * 4) - 0.5) * 2.0 * half;
                        let far = reach * (0.3 + 0.7 * rnd(sd, j * 4 + 1));
                        let tf = 0.2 + 0.28 * rnd(sd, j * 4 + 2);
                        if age > tf {
                            continue;
                        }
                        let pos = |a: f64| -> At {
                            let s = a / tf;
                            let q = inside(add(c, dirw(an), R + 0.5 + far * s));
                            vfx::at(cam, q[0], q[1], 0.6 + 1.1 * s - 1.7 * s * s + 0.02)
                        };
                        let (h, tl) = (pos(age), pos((age - 0.045).max(0.0)));
                        vfx::seg(arr, depth, tl.s, h.s, h.z, 2.0, OIL, 1.0);
                        vfx::dot(arr, depth, h.s, h.z - 0.01, if j % 3 == 0 { OIL_LT } else { OIL }, 1.0);
                    }
                }
                "ignite" if age < 0.8 => {
                    let c = [e.f(3), e.f(4)];
                    spray(arr, depth, cam, c, 0.7, age, sd, 46, 9.0, None, SPARK_HOT, 0.8);
                    if age < 0.12 {
                        let s = vfx::at(cam, c[0], c[1], 0.7);
                        glow(
                            arr,
                            depth,
                            s.s,
                            50.0,
                            s.z - 1.0,
                            [255.0, 246.0, 214.0],
                            2.2 * (1.0 - age / 0.12),
                        );
                    }
                }
                "whip_go" if age < 0.6 => {
                    // the crack: where the tip turns over
                    let (c0, th0) = ([e.f(4), e.f(5)], e.f(6));
                    let tip = if e.i(8) == 1 {
                        [e.f(9), e.f(10)]
                    } else {
                        inside(add(c0, dirw(th0), 4.7))
                    };
                    let at_ = age;
                    {
                        spray(arr, depth, cam, tip, 0.65, at_, sd, 34, 10.0, None, SPARK_HOT, 0.5);
                        if at_ < 0.09 {
                            let s = vfx::at(cam, tip[0], tip[1], 0.65);
                            glow(
                                arr,
                                depth,
                                s.s,
                                30.0,
                                s.z - 0.9,
                                [255.0, 250.0, 226.0],
                                2.2 * (1.0 - at_ / 0.09),
                            );
                            for j in 0..8 {
                                let a = j as f64 / 8.0 * TAU + 0.3;
                                let ln = 10.0 + 14.0 * (at_ / 0.09);
                                let b = (s.s.0 + dmath::cos(a) * ln, s.s.1 + dmath::sin(a) * ln * 0.7);
                                vfx::streak(arr, depth, s.s, b, s.z - 0.9, [255.0, 244.0, 200.0], 1.0);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for &(id, te, pos, v) in &balls {
            let q = inside(add(pos, v, t - te));
            let s = vfx::at(cam, q[0], q[1], 0.62);
            glow(arr, depth, s.s, 11.0, s.z - 0.3, [255.0, 220.0, 130.0], 0.8);
            // embers shaken off it
            for j in 0..5u64 {
                let ph = dmath::fmod(t * 4.0 + j as f64 / 5.0 + rnd(id as u64, j), 1.0);
                let b = add(q, v, -0.09 * ph * 3.0);
                let e0 = vfx::at(
                    cam,
                    b[0].clamp(-A, A),
                    b[1].clamp(-A, A),
                    0.62 + 0.5 * ph + 0.2 * rnd(id as u64 + j, tick),
                );
                vfx::pix(
                    arr,
                    depth,
                    e0.s,
                    e0.z,
                    if ph < 0.5 {
                        [255.0, 236.0, 160.0]
                    } else {
                        [240.0, 120.0, 30.0]
                    },
                    1.0 - ph,
                );
            }
        }
        // oil runs off an oiled enemy until it is lit
        if let Some((t0, dur)) = oiled {
            if t < t0 + dur && lit.is_none() {
                for j in 0..10u64 {
                    let ph = dmath::fmod(t * 1.7 + rnd(j, 11), 1.0);
                    let an = rnd(j, 12) * TAU;
                    let q = add(foe, dirw(an), 0.9 + 0.16 * rnd(j, 13));
                    let (a0, a1) = (
                        vfx::at(cam, q[0], q[1], 0.9 - 0.9 * ph * ph),
                        vfx::at(cam, q[0], q[1], 0.9 - 0.9 * ph * ph + 0.1),
                    );
                    vfx::seg(arr, depth, a1.s, a0.s, a0.z, 2.0, OIL, 0.95);
                    if j % 3 == 0 {
                        vfx::pix(arr, depth, a0.s, a0.z - 0.01, OIL_LT, 1.0);
                    }
                }
                let s = vfx::at(cam, foe[0], foe[1], R);
                let pulse = 0.7 + 0.3 * dmath::sin(t * 9.0);
                glow(arr, depth, s.s, 30.0, s.z - 1.2, [255.0, 190.0, 60.0], 0.55 * pulse);
            }
        }
    }

    /// The light the specials throw on the floor, the ring and the fighters.
    pub(super) fn r3_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        let t = t.min(p.t_ko);
        let fl = 0.8 + 0.2 * dmath::sin(t * 43.0) * dmath::sin(t * 19.0 + 1.0);
        let mut pools = 0;
        for e in recent(p, k, t, 6.5) {
            let age = t - e.t;
            match e.kind.as_str() {
                "bd_go" if age < 0.4 => {
                    let w = 1.0 - age / 0.4;
                    for d in [1.2, 2.8] {
                        let q = add([e.f(3), e.f(4)], dirw(e.f(5)), d);
                        l.point(
                            scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), 0.9),
                            [3.2, 2.1, 0.8].map(|c| c * w),
                            2.2,
                        );
                    }
                }
                "fwall" if age > e.f(7) && age < e.f(7) + e.f(8) => {
                    let (a_, b_) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let left = ((e.f(7) + e.f(8) - age) / 0.5).min(1.0);
                    for s in [0.2, 0.5, 0.8] {
                        let q = lerp(a_, b_, s);
                        l.point(
                            scene::to_world(q[0], q[1], 0.9),
                            [1.9, 0.85, 0.22].map(|c| c * fl * left),
                            1.7,
                        );
                    }
                }
                "fx_fb" if age < 0.04 => {
                    l.point(
                        scene::to_world(e.f(4), e.f(5), 0.7),
                        [2.0, 1.1, 0.3].map(|c| c * fl),
                        1.1,
                    );
                }
                "fb_burst" | "rain_land" if age < 0.3 => {
                    let w = 1.0 - age / 0.3;
                    l.point(
                        scene::to_world(e.f(4), e.f(5), 0.8),
                        [2.8, 1.7, 0.6].map(|c| c * w),
                        1.8,
                    );
                }
                "ignite" if age < 0.4 => {
                    let w = 1.0 - age / 0.4;
                    l.point(
                        scene::to_world(e.f(3), e.f(4), 0.9),
                        [3.4, 2.2, 0.9].map(|c| c * w),
                        2.6,
                    );
                }
                "pool" if age < e.f(6) => {
                    pools += 1;
                    if pools <= 6 {
                        let left = ((e.f(6) - age) / 0.4).min(1.0);
                        l.point(
                            scene::to_world(e.f(3), e.f(4), 0.5),
                            [1.6, 0.65, 0.16].map(|c| c * fl * left),
                            1.0,
                        );
                    }
                }
                "flash" => {
                    let total = e.f(3) + e.f(4) + e.f(5) + e.f(6);
                    if age < total {
                        let w = ss(0.0, e.f(3) + 0.6, age) * ((total - age) / e.f(6)).min(1.0);
                        for (x, z) in [(-2.0, -2.0), (2.0, -2.0), (-2.0, 2.0), (2.0, 2.0)] {
                            l.point(scene::to_world(x, z, 1.0), [1.0, 0.45, 0.12].map(|c| c * fl * w), 2.4);
                        }
                    }
                }
                "whip_go" if age > 0.08 && age < 0.3 => {
                    let w = 1.0 - (age - 0.08) / 0.22;
                    let q = add([e.f(4), e.f(5)], dirw(e.f(6)), 3.6);
                    l.point(
                        scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), 0.8),
                        [2.8, 2.0, 1.0].map(|c| c * w),
                        2.0,
                    );
                }
                _ => {}
            }
        }
    }

    /// The glow of the lens round the brightest of it.
    pub(super) fn r3_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let fl = 0.85 + 0.15 * dmath::sin(t * 51.0);
        let scr = |x: f64, z: f64, y: f64| f.cam.wp(&[scene::to_world(x.clamp(-A, A), z.clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 6.5) {
            let age = t - e.t;
            match e.kind.as_str() {
                "bd_go" if age < 0.35 => {
                    let w = 1.0 - age / 0.35;
                    for d in [0.9, 2.2, 3.4] {
                        let u = dirw(e.f(5));
                        let s = scr(e.f(3) + u[0] * d, e.f(4) + u[1] * d, 0.8);
                        fr.glow(s.0, s.1, 40.0, [255.0, 190.0, 100.0], 0.7 * w);
                    }
                }
                "fx_fl" if age < 0.04 && e.i(8) == 1 && e.i(11) == 1 => {
                    let u = dirw(e.f(5));
                    for d in [1.2, 2.6, 4.0, 5.2] {
                        let s = scr(e.f(3) + u[0] * d, e.f(4) + u[1] * d, 0.7);
                        fr.glow(s.0, s.1, 15.0, [90.0, 160.0, 255.0], 0.3 * fl);
                    }
                }
                "fx_fb" if age < 0.04 => {
                    let s = scr(e.f(4), e.f(5), 0.62);
                    fr.glow(s.0, s.1, 18.0, [255.0, 170.0, 70.0], 0.4 * fl);
                }
                "fb_burst" | "rain_land" if age < 0.3 => {
                    let s = scr(e.f(4), e.f(5), 0.7);
                    fr.glow(s.0, s.1, 40.0, [255.0, 200.0, 120.0], 0.85 * (1.0 - age / 0.3));
                }
                "ignite" if age < 0.35 => {
                    let s = scr(e.f(3), e.f(4), 0.8);
                    fr.glow(s.0, s.1, 62.0, [255.0, 210.0, 130.0], 1.0 * (1.0 - age / 0.35));
                }
                "whip_go" if age > 0.08 && age < 0.3 => {
                    let u = dirw(e.f(6));
                    let s = scr(e.f(4) + u[0] * 4.4, e.f(5) + u[1] * 4.4, 0.7);
                    fr.glow(s.0, s.1, 36.0, [255.0, 220.0, 150.0], 0.9 * (1.0 - (age - 0.08) / 0.22));
                }
                _ => {}
            }
        }
    }

    /// What the specials leave on the floor, for the burn marks.
    pub(super) fn r3_burns(&self, p: &PictureCtx, t: f64, out: &mut Vec<(W2, f64, f64, f64, f64)>) {
        for e in recent(p, self.k, t, 7.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "bd_go" if age < 3.2 => {
                    for d in [1.3, 2.2, 3.1, 3.9] {
                        for j in -2..=2 {
                            let q = add([e.f(3), e.f(4)], dirw(e.f(5) + j as f64 * e.f(7) * 0.42), d);
                            if q[0].abs() < A && q[1].abs() < A {
                                out.push((q, 0.3, e.t + 0.1, 3.2, 0.6));
                            }
                        }
                    }
                }
                "fwall" if age < e.f(7) + e.f(8) + 1.5 => {
                    let (a_, b_) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let n = (len(sub(b_, a_)) / 0.3).ceil().max(1.0);
                    for j in 0..=(n as usize) {
                        out.push((lerp(a_, b_, j as f64 / n), 0.2, e.t + e.f(7), e.f(8) + 1.5, 0.8));
                    }
                }
                "pool" if age < e.f(6) + 1.0 => out.push(([e.f(3), e.f(4)], e.f(5) * 0.95, e.t, e.f(6) + 1.0, 0.75)),
                "whip_go" if age < 2.6 => {
                    for j in 0..12 {
                        let an = e.f(6) - 0.95 + 1.9 * j as f64 / 11.0;
                        let q = add([e.f(4), e.f(5)], dirw(an), 4.0);
                        if q[0].abs() < A && q[1].abs() < A {
                            out.push((q, 0.16, e.t + 0.1, 2.6, 0.6));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The specials in the floor's own colour: oil, and a floor that has burnt.
    pub(super) fn r3_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let t = c.t.min(p.t_ko);
        let mut slick: Option<(W2, f64, f64, f64, f64)> = None;
        let mut flash: Option<(f64, f64)> = None;
        for e in recent(p, self.k, t, 14.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "oil" if age < e.f(9) => slick = Some(([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), ss(0.1, 0.45, age))),
                "slick_lit" => slick = None,
                "flash" => {
                    let (catch, shrink, hold, fade) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let total = catch + shrink + hold + fade;
                    if age > catch && age < total + 3.0 {
                        let safe = e.f(7) + (e.f(8) - e.f(7)) * ((age - catch) / shrink).clamp(0.0, 1.0);
                        flash = Some((safe, (1.0 - (age - total).max(0.0) / 3.0).clamp(0.0, 1.0)));
                    }
                }
                _ => {}
            }
        }
        if slick.is_none() && flash.is_none() {
            return;
        }
        for (j, a) in alb.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j], c.szp[j]);
            if let Some((from, th0, reach, half, k)) = slick {
                let rel = [x - from[0], z - from[1]];
                let u = dirw(th0);
                let d = rel[0] * u[0] + rel[1] * u[1];
                let w = (rel[0] * u[1] - rel[1] * u[0]).abs();
                let edge = d * dmath::sin(half) * (0.75 + 0.5 * vfx::fbm3(x * 3.0, z * 3.0, 1.0));
                if d > 0.9 && d < reach * (0.85 + 0.3 * vfx::fbm3(x * 2.0, z * 2.0, 4.0)) && w < edge {
                    a[0] *= 1.0 - 0.15 * k;
                    a[1] *= 1.0 - 0.52 * k;
                    a[2] *= 1.0 - 0.9 * k;
                }
            }
            if let Some((safe, k)) = flash {
                let d = dmath::hypot(x, z);
                if d > safe {
                    let dk =
                        0.26 * k * ss(0.0, 0.5, d - safe) * (0.6 + 0.8 * vfx::fbm3(x * 5.0, z * 5.0, 2.0)).min(1.2);
                    for ch in a.iter_mut() {
                        *ch *= 1.0 - dk;
                    }
                }
            }
        }
    }

    /// The specials in the floor's own light: where each will land, and the floor that glows under them.
    #[allow(clippy::too_many_lines)]
    pub(super) fn r3_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let me = c.fs[k].p;
        let th = jets(p, k, t, 0.3).last().map_or(0.0, |j| j.th);
        let fl = 0.8 + 0.2 * dmath::sin(t * 37.0) * dmath::sin(t * 15.0);
        let evs: Vec<&Event> = recent(p, k, t, 14.0).collect();
        let fan = |ic: &mut [V3], from: W2, th0: f64, half: f64, r0: f64, r1: f64, tint: V3, kk: f64| {
            for j in 0..=6 {
                let an = th0 - half + 2.0 * half * j as f64 / 6.0;
                let edge = j == 0 || j == 6;
                floor::lane(
                    ic,
                    c,
                    inside(add(from, dirw(an), r0)),
                    inside(add(from, dirw(an), r1)),
                    if edge { 0.05 } else { 0.03 },
                    tint,
                    kk * if edge { 1.0 } else { 0.45 },
                );
            }
            for rr in [r0.max(0.9), r1] {
                for j in 0..10 {
                    let (a0, a1) = (
                        th0 - half + 2.0 * half * j as f64 / 10.0,
                        th0 - half + 2.0 * half * (j + 1) as f64 / 10.0,
                    );
                    floor::lane(
                        ic,
                        c,
                        inside(add(from, dirw(a0), rr)),
                        inside(add(from, dirw(a1), rr)),
                        0.04,
                        tint,
                        kk,
                    );
                }
            }
        };
        let mut lit_at: Option<f64> = None;
        let mut slick: Option<(f64, W2, f64, f64, f64, f64)> = None;
        for e in &evs {
            let age = t - e.t;
            match e.kind.as_str() {
                "backdraft" if age < e.f(3) => {
                    let locked = age >= e.f(4);
                    let pulse = 0.5 + 0.5 * dmath::sin(t * if locked { 40.0 } else { 14.0 });
                    let kk = if locked { 0.9 + 0.5 * pulse } else { 0.4 + 0.25 * pulse };
                    sector(ic, c, me, th, 0.62, 0.85, 4.3, TELL, kk, t);
                }
                "bd_go" if age < 0.5 => {
                    let w = 1.0 - age / 0.5;
                    let q = add([e.f(3), e.f(4)], dirw(e.f(5)), 2.0);
                    floor::disc(ic, c, q[0], q[1], 2.6, [1.9, 1.2, 0.45], 0.5 * w * w);
                    floor::ring(ic, c, e.f(3), e.f(4), 0.6 + 4.6 * age / 0.5, 0.16, [1.6, 1.1, 0.6], w);
                }
                "blue" if age < e.f(3) => {
                    let u = dirw(th);
                    let far = wall_dist(me, u).min(6.1);
                    floor::lane(
                        ic,
                        c,
                        add(me, u, 0.9),
                        add(me, u, far),
                        0.34,
                        [0.3, 0.62, 1.7],
                        0.75 * fl,
                    );
                    floor::lane(ic, c, add(me, u, 0.9), add(me, u, far), 0.1, [0.9, 1.3, 1.9], 0.8 * fl);
                }
                "fwall" => {
                    let (a_, b_, rise, life) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), e.f(8));
                    if age < rise {
                        let q = age / rise;
                        floor::dashes(ic, c, a_, b_, 0.05, 0.3, t * 4.0, TELL, 0.6);
                        floor::lane(
                            ic,
                            c,
                            lerp(a_, b_, 0.5 - 0.5 * q),
                            lerp(a_, b_, 0.5 + 0.5 * q),
                            0.07,
                            [1.8, 1.3, 0.5],
                            1.0,
                        );
                    } else if age < rise + life {
                        let left = ((rise + life - age) / 0.5).min(1.0);
                        floor::lane(ic, c, a_, b_, 0.62, [1.5, 0.62, 0.16], 0.5 * fl * left);
                        floor::lane(ic, c, a_, b_, 0.2, [1.8, 1.2, 0.4], 0.5 * fl * left);
                    }
                }
                "fx_fb" if age < 0.04 => floor::disc(ic, c, e.f(4), e.f(5), 0.75, [1.5, 0.85, 0.3], 0.7 * fl),
                "pool" if age < e.f(6) => {
                    let left = ((e.f(6) - age) / 0.4).min(1.0);
                    floor::disc(ic, c, e.f(3), e.f(4), e.f(5) * 1.7, [1.5, 0.65, 0.18], 0.75 * fl * left);
                }
                "fb_burst" | "rain_land" if age < 0.4 => {
                    let w = 1.0 - age / 0.4;
                    floor::ring(ic, c, e.f(4), e.f(5), 0.3 + 1.6 * age / 0.4, 0.1, [1.7, 1.1, 0.5], w);
                    floor::disc(ic, c, e.f(4), e.f(5), 1.2, [1.7, 1.0, 0.35], 1.2 * w * w);
                }
                "ignite" if age < 0.5 => {
                    let w = 1.0 - age / 0.5;
                    floor::ring(ic, c, e.f(3), e.f(4), 0.4 + 2.6 * age / 0.5, 0.14, [1.8, 1.2, 0.5], w);
                    floor::disc(ic, c, e.f(3), e.f(4), 1.8, [1.9, 1.1, 0.4], 1.3 * w * w);
                    lit_at = Some(e.t);
                }
                "spin" => {
                    let (wind, dur) = (e.f(3), e.f(4));
                    if age < wind {
                        let pulse = 0.5 + 0.5 * dmath::sin(t * 30.0);
                        floor::ring(ic, c, me[0], me[1], 3.75, 0.06, TELL, 0.6 + 0.5 * pulse);
                        floor::ring(ic, c, me[0], me[1], 3.75 * age / wind, 0.04, TELL, 0.5);
                    } else if age < wind + dur {
                        floor::disc(ic, c, me[0], me[1], 3.6, [1.3, 0.6, 0.18], 0.32 * fl);
                        floor::ring(ic, c, me[0], me[1], 3.75, 0.05, [1.6, 0.8, 0.3], 0.5 * fl);
                    }
                }
                "rip_lock" if age < e.f(8) + 0.05 => {
                    let (from, to) = ([e.f(4), e.f(5)], [e.f(6), e.f(7)]);
                    floor::lane(ic, c, from, to, 0.6, [0.5, 0.1, 0.06], 0.6);
                    floor::dashes(ic, c, from, to, 0.5, 0.45, t * 7.0, TELL, 0.8);
                    floor::lane(ic, c, from, to, 0.05, [1.6, 1.3, 1.0], 0.9);
                }
                "rain_up" if age < e.f(6) => {
                    let (x, z, fall) = (e.f(4), e.f(5), e.f(6));
                    let q = age / fall;
                    let pulse = 0.6 + 0.4 * dmath::sin(t * (10.0 + 30.0 * q));
                    floor::disc(ic, c, x, z, 0.8, TELL, (0.22 + 0.4 * q) * pulse);
                    floor::ring(ic, c, x, z, 0.8, 0.09, TELL, (0.9 + 0.8 * q) * pulse);
                    floor::ring(ic, c, x, z, 0.8 * (1.0 - q), 0.06, [1.8, 1.2, 0.5], 1.2);
                    floor::lane(ic, c, [x - 0.25, z], [x + 0.25, z], 0.03, TELL, 0.9);
                    floor::lane(ic, c, [x, z - 0.25], [x, z + 0.25], 0.03, TELL, 0.9);
                    // the light of it coming down
                    if fall - age < 0.3 {
                        floor::disc(ic, c, x, z, 1.0, [1.6, 0.9, 0.3], 1.0 - (fall - age) / 0.3);
                    }
                }
                "flash" => {
                    let (catch, shrink, hold, fade) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let total = catch + shrink + hold + fade;
                    if age < total {
                        let safe = e.f(7) + (e.f(8) - e.f(7)) * ((age - catch) / shrink).clamp(0.0, 1.0);
                        let alive = ((total - age) / fade).min(1.0);
                        if age > catch {
                            for (j, light) in ic.iter_mut().enumerate() {
                                let (x, z) = (c.sxp[j], c.szp[j]);
                                let d = dmath::hypot(x, z);
                                if d > safe {
                                    let n = vfx::fbm3(x * 4.0, z * 4.0, t * 2.2);
                                    let v = ss(0.0, 0.35, d - safe) * (0.45 + 0.9 * n) * alive;
                                    light[0] += 0.9 * v;
                                    light[1] += 0.32 * v * v;
                                    light[2] += 0.08 * v * v;
                                }
                            }
                            let pulse = 0.75 + 0.25 * dmath::sin(t * 12.0);
                            floor::ring(ic, c, 0.0, 0.0, safe, 0.07, [1.9, 1.5, 0.7], alive * pulse);
                        } else {
                            // the circle that will be left, shown while the ropes catch
                            floor::ring(
                                ic,
                                c,
                                0.0,
                                0.0,
                                e.f(8),
                                0.05,
                                [1.2, 1.3, 1.5],
                                0.4 + 0.4 * dmath::sin(t * 18.0),
                            );
                        }
                    }
                }
                "oil_aim" if age < e.f(3) => {
                    let pulse = 0.5 + 0.5 * dmath::sin(t * 22.0);
                    sector(ic, c, me, th, 0.5, 0.85, 3.9, [1.4, 0.95, 0.2], 0.6 + 0.4 * pulse, t);
                }
                "oil" => slick = Some((e.t, [e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(9))),
                "slick_lit" => slick = None,
                "whip_tell" if age < e.f(5) => {
                    let q = age / e.f(5);
                    let pulse = 0.5 + 0.5 * dmath::sin(t * (12.0 + 30.0 * q));
                    sector(
                        ic,
                        c,
                        me,
                        e.f(4),
                        e.f(8),
                        e.f(6),
                        e.f(7),
                        TELL,
                        0.45 + 0.6 * q * pulse,
                        t,
                    );
                }
                "whip_go" if age < 0.3 => {
                    let w = 1.0 - age / 0.3;
                    fan(ic, [e.f(4), e.f(5)], e.f(6), 0.95, 1.8, 4.9, [1.8, 1.2, 0.5], w);
                }
                _ => {}
            }
        }
        let _ = lit_at;
        // glints on the oil
        if let Some((t0, from, th0, reach, half, keep)) = slick {
            if t - t0 > 0.2 && t - t0 < keep {
                let u = dirw(th0);
                for (j, light) in ic.iter_mut().enumerate() {
                    let (x, z) = (c.sxp[j], c.szp[j]);
                    let rel = [x - from[0], z - from[1]];
                    let d = rel[0] * u[0] + rel[1] * u[1];
                    let w = (rel[0] * u[1] - rel[1] * u[0]).abs();
                    if d > 0.9 && d < reach && w < d * dmath::sin(half) && vfx::noise3(x * 9.0, z * 9.0, t * 1.3) > 0.74
                    {
                        light[0] += 1.2;
                        light[1] += 0.9;
                        light[2] += 0.35;
                    }
                }
            }
        }
    }
}
