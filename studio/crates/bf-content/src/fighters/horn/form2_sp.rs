//! The FRENCH HORN's second form in the picture, its specials (`bf_sim::brain::horn::specials`): the backdraft,
//! the rocket rip's lanes (its flight is the afterburner's, in `form2.rs`) and FLASHOVER. Bold look only, drawn
//! from their events alone.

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
const TELL: V3 = [1.5, 0.32, 0.2];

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

impl HornLook {
    /// The specials over the ring.
    #[allow(clippy::too_many_lines)]
    pub(super) fn r3_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let me = f.fs[k].p;
        let js = jets(p, k, t, 0.9);
        let th = js.last().map_or(0.0, |j| j.th);
        let u = dirw(th);
        let evs: Vec<&Event> = recent(p, k, t, 6.5).collect();
        if !evs
            .iter()
            .any(|e| matches!(e.kind.as_str(), "backdraft" | "bd_go" | "flash"))
        {
            return;
        }
        let mut fld = Field::new();
        let mut sm = Field::new();
        let mut hz = Field::new();
        let mouth = add(me, u, R * 0.8 + 0.66);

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
                _ => {}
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
                _ => {}
            }
        }
    }

    /// The light the specials throw on the floor, the ring and the fighters.
    pub(super) fn r3_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        let t = t.min(p.t_ko);
        let fl = 0.8 + 0.2 * dmath::sin(t * 43.0) * dmath::sin(t * 19.0 + 1.0);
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
                "flash" => {
                    let total = e.f(3) + e.f(4) + e.f(5) + e.f(6);
                    if age < total {
                        let w = ss(0.0, e.f(3) + 0.6, age) * ((total - age) / e.f(6)).min(1.0);
                        for (x, z) in [(-2.0, -2.0), (2.0, -2.0), (-2.0, 2.0), (2.0, 2.0)] {
                            l.point(scene::to_world(x, z, 1.0), [1.0, 0.45, 0.12].map(|c| c * fl * w), 2.4);
                        }
                    }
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
        let mut flash: Option<(f64, f64)> = None;
        for e in recent(p, self.k, t, 14.0) {
            let age = t - e.t;
            if e.kind == "flash" {
                let (catch, shrink, hold, fade) = (e.f(3), e.f(4), e.f(5), e.f(6));
                let total = catch + shrink + hold + fade;
                if age > catch && age < total + 3.0 {
                    let safe = e.f(7) + (e.f(8) - e.f(7)) * ((age - catch) / shrink).clamp(0.0, 1.0);
                    flash = Some((safe, (1.0 - (age - total).max(0.0) / 3.0).clamp(0.0, 1.0)));
                }
            }
        }
        if flash.is_none() {
            return;
        }
        for (j, a) in alb.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j], c.szp[j]);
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
        let evs: Vec<&Event> = recent(p, k, t, 14.0).collect();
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
                "rip_lock" if age < e.f(8) + 0.05 => {
                    let (from, to) = ([e.f(4), e.f(5)], [e.f(6), e.f(7)]);
                    floor::lane(ic, c, from, to, 0.6, [0.5, 0.1, 0.06], 0.6);
                    floor::dashes(ic, c, from, to, 0.5, 0.45, t * 7.0, TELL, 0.8);
                    floor::lane(ic, c, from, to, 0.05, [1.6, 1.3, 1.0], 0.9);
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
                _ => {}
            }
        }
    }
}
