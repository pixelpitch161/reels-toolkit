//! ALTO SAX's second special try-out AU13, Satellite (`bf_sim::brain::alto::sat`), in the picture. It rises off the
//! floor, circles the ring high over the ropes and pours a column of light down on them; the column's foot chases
//! them, thumps on every beat, and when it drops back a ring of force runs out from where it lands. Four themes,
//! from `au_sat`:
//!
//! - 0 satellite: two panels of orchid light open either side of it and a beacon blinks on top; the column is
//!   white-hot with an orchid edge, a ring of light marks its orbit.
//! - 1 moon: it becomes a pale moon with a soft halo, the ring dims to night, the column is cool moonlight.
//! - 2 drone: four spinning rotor rings round it and red and green running lights; the column is a scanning beam
//!   with bands of light running down it.
//! - 3 planetarium: a pale gold star with a dome's grid and a field of stars on the dimmed floor (as the first
//!   special's AN15P); the column is gold.

use super::*;

/// One flight, from its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Sat {
    t0: f64,
    theme: i64,
    t_rise: f64,
    t_col0: f64,
    t_col1: f64,
    t_orb1: f64,
    t_down0: f64,
    t_land: f64,
    t_end: f64,
    lift: f64,
    col_r: f64,
    ro: f64,
    /// Where it is and the column's foot, 30 times a second.
    track: Vec<(f64, W2, W2)>,
    burns: Vec<(f64, W2)>,
    pulses: Vec<(f64, W2, bool)>,
    land: Option<(f64, W2, bool)>,
}

/// Fighter `k`'s flights.
pub(super) fn parse(ev: &[Event], k: usize) -> Vec<Sat> {
    let mut out: Vec<Sat> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "au_sat" => out.push(Sat {
                t0: e.t,
                theme: e.i(3),
                t_rise: e.f(4),
                t_col0: e.f(5),
                t_col1: e.f(6),
                t_orb1: e.f(7),
                t_down0: e.f(8),
                t_land: e.f(9),
                t_end: e.f(10),
                lift: e.f(11),
                col_r: e.f(12),
                ro: e.f(13),
                ..Sat::default()
            }),
            "au_col" => {
                if let Some(s) = out.last_mut() {
                    s.track.push((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)]));
                }
            }
            "au_burn" => {
                if let Some(s) = out.last_mut() {
                    s.burns.push((e.t, [e.f(3), e.f(4)]));
                }
            }
            "au_pulse" => {
                if let Some(s) = out.last_mut() {
                    s.pulses.push((e.t, [e.f(3), e.f(4)], e.i(5) == 1));
                }
            }
            "au_land" => {
                if let Some(s) = out.last_mut() {
                    s.land = Some((e.t, [e.f(3), e.f(4)], e.i(5) == 1));
                }
            }
            _ => {}
        }
    }
    out
}

/// A theme's colours: the column's core, its edge and glow, the satellite's own light.
fn pal(theme: i64, own: V3) -> (V3, V3, V3) {
    match theme {
        1 => ([240.0, 244.0, 255.0], [190.0, 200.0, 255.0], [236.0, 236.0, 255.0]),
        2 => (mix(own, WHITE, 0.55), own, [255.0, 70.0, 70.0]),
        3 => ([255.0, 246.0, 220.0], [255.0, 196.0, 104.0], [255.0, 226.0, 160.0]),
        _ => (WHITE, mix(own, WHITE, 0.2), mix(own, WHITE, 0.5)),
    }
}

/// Floor light: the warm planetarium carries no blue (it reads cream on the violet floor).
fn flo(theme: i64, c: V3, s: f64) -> V3 {
    let mut v = c.map(|x| x / 255.0 * s);
    if theme == 3 {
        v[2] = 0.0;
    }
    v
}

impl Sat {
    fn live(&self, t: f64) -> bool {
        self.t0 <= t && t < self.t_end + 0.2
    }

    /// How high it is: lower on the near side, so from the camera it stays over the ring's edge.
    fn h(&self, t: f64) -> f64 {
        let near = self.at(t).map_or(0.5, |(p, _)| {
            ((p[0] + p[1]) / (2.0 * self.ro.max(1.0)) + 0.5).clamp(0.0, 1.0)
        });
        self.lift * (1.0 - NEAR_DROP * near) * ss(self.t0, self.t_rise, t) * (1.0 - ss(self.t_down0, self.t_land, t))
    }

    /// The whole effect's strength: up as it rises, down after it lands.
    fn amp(&self, t: f64) -> f64 {
        ss(self.t0, self.t_rise, t) * (1.0 - ss(self.t_land + 0.1, self.t_end, t))
    }

    /// The column's strength, with a flare on every beat's thump.
    fn col_k(&self, t: f64) -> f64 {
        let on = ss(self.t_col0, self.t_col0 + 0.12, t) * (1.0 - ss(self.t_col1 - 0.1, self.t_col1, t));
        let thump = self
            .pulses
            .iter()
            .map(|&(tp, _, _)| t - tp)
            .filter(|a| (0.0..0.25).contains(a))
            .map(|a| 1.0 - a / 0.25)
            .fold(0.0, f64::max);
        on * (1.0 + 0.8 * thump)
    }

    /// Where it is and the column's foot at `t`.
    fn at(&self, t: f64) -> Option<(W2, W2)> {
        let n = self.track.len();
        if n == 0 {
            return None;
        }
        let i = self.track.partition_point(|s| s.0 <= t);
        if i == 0 {
            return Some((self.track[0].1, self.track[0].2));
        }
        if i >= n {
            return Some((self.track[n - 1].1, self.track[n - 1].2));
        }
        let (a, b) = (self.track[i - 1], self.track[i]);
        let s = ((t - a.0) / (b.0 - a.0).max(1e-9)).clamp(0.0, 1.0);
        Some((lerp(a.1, b.1, s), lerp(a.2, b.2, s)))
    }
}

/// How much lower it flies on the near side (a share of its height).
const NEAR_DROP: f64 = 0.35;

/// The ball's centre height (the engine's ball radius).
const RB: f64 = 0.6;

impl AltoSaxLook {
    fn sats_live(&self, t: f64) -> impl Iterator<Item = &Sat> {
        self.lab.sats.iter().filter(move |s| s.live(t))
    }

    /// How high its own ball is lifted at `t`.
    pub(crate) fn sat_lift(&self, t: f64) -> f64 {
        self.sats_live(t).map(|s| s.h(t)).fold(0.0, f64::max)
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn sat_canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for sat in self.sats_live(t) {
            let th = sat.theme;
            let amp = sat.amp(t);
            let (core, edge, _) = pal(th, self.lab.col);
            // the ring dims under it; the moon and the planetarium make it night
            let dim = match th {
                1 => 0.6,
                3 => 0.66,
                _ => 0.3,
            } * amp;
            let tick = (t * 6.0).floor() as u64;
            for (j, light) in ic.iter_mut().enumerate() {
                for v in light.iter_mut() {
                    *v *= 1.0 - dim;
                }
                if th == 3 || th == 1 {
                    // a faint field of stars; the planetarium adds the dome's grid round the middle
                    let q = [c.sxp[j], c.szp[j]];
                    let cell = ((q[0] / 0.07).floor() as i64 * 7919 + (q[1] / 0.07).floor() as i64) as u64;
                    if rnd(cell, 3) > 0.978 {
                        let tw = 0.6 + 0.4 * rnd(cell, tick);
                        let v = flo(th, mix(core, WHITE, 0.3), 0.8 * tw * amp);
                        for ch in 0..3 {
                            light[ch] += v[ch];
                        }
                    }
                    if th == 3 {
                        let dc = len(q);
                        let rr = dc / 0.9;
                        let ring = (1.0 - (rr - rr.round()).abs() * 0.9 / 0.03).max(0.0);
                        let ang = dmath::atan2(q[1], q[0]) / (PI / 6.0);
                        let spoke =
                            (1.0 - (ang - ang.round()).abs() * (PI / 6.0) * dc / 0.025).max(0.0) * ss(0.3, 0.6, dc);
                        let v = flo(3, edge, 0.16 * ring.max(spoke) * amp);
                        for ch in 0..3 {
                            light[ch] += v[ch];
                        }
                    }
                }
            }
            let Some((_, foot)) = sat.at(t) else { continue };
            // the column's pool, hot in the middle, a flash on each thump
            let ck = sat.col_k(t);
            if ck > 0.0 {
                floor::disc(ic, c, foot[0], foot[1], sat.col_r * 1.7, flo(th, edge, 0.9), 0.55 * ck);
                floor::disc(ic, c, foot[0], foot[1], sat.col_r, flo(th, core, 1.2), 0.75 * ck);
            }
            // where it burned: a scorch that fades
            for &(tb, q) in &sat.burns {
                let age = t - tb;
                if (0.0..0.6).contains(&age) {
                    floor::disc(ic, c, q[0], q[1], 0.5, flo(th, edge, 1.0), 0.4 * (1.0 - age / 0.6));
                }
            }
            if let Some((tl, q, hit)) = sat.land {
                let age = t - tl;
                if (0.0..0.7).contains(&age) {
                    let k = 1.0 - age / 0.7;
                    floor::disc(
                        ic,
                        c,
                        q[0],
                        q[1],
                        0.6 + 3.0 * age,
                        flo(th, edge, 1.1),
                        (if hit { 0.9 } else { 0.6 }) * k,
                    );
                    floor::disc(ic, c, q[0], q[1], 0.45, flo(th, core, 1.3), 0.8 * k);
                }
            }
        }
    }

    // ------------------------------------------------------------ above the floor

    /// The column from the satellite down to its foot, as a lit cone.
    fn sat_column(
        &self,
        cam: &Cam,
        fr: &mut Frame,
        arr: &mut Img<f32>,
        top: W2,
        y: f64,
        foot: W2,
        (r0, r): (f64, f64),
        col: V3,
        k: f64,
    ) {
        let mut world: Vec<V3> = Vec::new();
        for i in 0..16 {
            let a = TAU * i as f64 / 16.0;
            world.push(scene::to_world(
                top[0] + r0 * dmath::cos(a),
                top[1] + r0 * dmath::sin(a),
                y,
            ));
        }
        for i in 0..24 {
            let a = TAU * i as f64 / 24.0;
            world.push(scene::to_world(
                foot[0] + r * dmath::cos(a),
                foot[1] + r * dmath::sin(a),
                0.02,
            ));
        }
        let pts = cam.wp(&world);
        let Some(outline) = hull_of(&pts) else { return };
        let bayer = config::bayer_full();
        let mk = reeds::mask(std::slice::from_ref(&outline), &[], 1);
        let y_top = pts[..16].iter().map(|q| q.1).fold(f64::INFINITY, f64::min);
        let y_bot = pts[16..].iter().map(|q| q.1).fold(f64::NEG_INFINITY, f64::max);
        let mut lit: Img<f64> = Img::new(W, H, 1);
        for yy in 0..H {
            let s = ((yy as f64 - y_top) / (y_bot - y_top).max(1.0)).clamp(0.0, 1.0);
            let fall = 0.45 + 0.55 * s;
            for x in 0..W {
                let m = f64::from(mk.px(x, yy)[0]);
                if m > 0.0 {
                    lit.px_mut(x, yy)[0] = (m * fall * 4.0 + bayer.px(x, yy)[0] * 0.9).floor() / 4.0;
                }
            }
        }
        reeds::add(arr, &lit, col, 0.62 * k);
        let mut closed = outline.clone();
        closed.push(outline[0]);
        px::polyline(arr, &closed, 1.6, col, 0.55 * k.min(1.0));
        let g = pts[0];
        fr.glow(g.0, g.1, 10.0, mix(col, WHITE, 0.5), 0.6 * k.min(1.0));
    }

    pub(super) fn sat_over(&self, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &Img<f32>, t: f64) {
        let cam = f.cam;
        for (si, sat) in self.sats_live(t).enumerate() {
            let th = sat.theme;
            let amp = sat.amp(t);
            let (core, edge, own) = pal(th, self.lab.col);
            let seed = (sat.t0 * 1000.0) as u64 + si as u64;
            let Some((p, foot)) = sat.at(t) else { continue };
            let h = sat.h(t);
            let yc = RB + h;
            let up = (h / sat.lift.max(1e-6) / (1.0 - NEAR_DROP)).min(1.0);
            // ---- its orbit: a faint ring of light at its height, brightest behind it
            if up > 0.3 && t < sat.t_orb1 + 0.3 {
                let k = amp * ss(0.3, 0.9, up) * (1.0 - ss(sat.t_orb1, sat.t_orb1 + 0.3, t));
                let ring_col = if th == 3 { edge } else { mix(edge, WHITE, 0.3) };
                // the orbit's height round the ring, as the satellite's own (lower on the near side)
                let hy = |q: W2| {
                    let near = ((q[0] + q[1]) / (2.0 * sat.ro.max(1.0)) + 0.5).clamp(0.0, 1.0);
                    RB + sat.lift * (1.0 - NEAR_DROP * near)
                };
                let orbit: Vec<(W2, f64)> = (0..=96)
                    .map(|i| {
                        let q = dirw(TAU * i as f64 / 96.0);
                        let q = [q[0] * sat.ro, q[1] * sat.ro];
                        (q, hy(q))
                    })
                    .collect();
                path_light(arr, depth, cam, &orbit, 1.2, ring_col, 0.25 * k);
                let th_me = dmath::atan2(p[1], p[0]);
                let trail: Vec<(W2, f64)> = (0..=24)
                    .map(|i| {
                        let a = th_me - (i as f64 / 24.0) * 1.6 * self.sat_turn(sat, t);
                        let q = [sat.ro * dmath::cos(a), sat.ro * dmath::sin(a)];
                        (q, hy(q))
                    })
                    .collect();
                for (j, w) in trail.windows(2).enumerate() {
                    let kk = 1.0 - j as f64 / 24.0;
                    path_light(arr, depth, cam, w, 3.0, edge, 0.6 * k * kk);
                }
            }
            // ---- the column
            let ck = sat.col_k(t) * amp;
            if ck > 0.0 {
                self.sat_column(cam, fr, arr, p, yc - 0.3, foot, (0.3, sat.col_r * 1.15), edge, ck);
                // a white-hot core down its middle
                self.sat_column(cam, fr, arr, p, yc - 0.3, foot, (0.1, sat.col_r * 0.5), core, 0.8 * ck);
                // motes of light drifting down it
                for m in 0..10_u64 {
                    let s = (t * 1.3 + rnd(seed + m, 1)).fract();
                    let q = add(
                        lerp(p, foot, s),
                        dirw(rnd(seed + m, 2) * TAU),
                        (0.1 + 0.5 * s) * sat.col_r * rnd(seed + m, 3),
                    );
                    wglow(
                        arr,
                        depth,
                        cam,
                        q,
                        (yc - 0.3) * (1.0 - s) + 0.05,
                        0.08,
                        core,
                        0.9 * ck * dmath::sin(PI * s),
                    );
                }
                if th == 2 {
                    // the drone's scan: bands of light running down the beam
                    for m in 0..4 {
                        let s = ((t * 2.2 + m as f64 * 0.25).fract()).clamp(0.0, 1.0);
                        let q = lerp(p, foot, s);
                        let y = (yc - 0.35) * (1.0 - s) + 0.05;
                        let r = 0.16 + (sat.col_r - 0.16) * s;
                        wring(arr, depth, cam, q, y, r, 1.6, core, 0.7 * ck);
                    }
                }
                wring(arr, depth, cam, foot, 0.04, sat.col_r, 2.0, core, 0.6 * ck);
            }
            // ---- the beat's thumps: a ring running out from the foot
            for &(tp, q, hit) in &sat.pulses {
                let age = t - tp;
                if (0.0..0.35).contains(&age) {
                    let k = 1.0 - age / 0.35;
                    wring(
                        arr,
                        depth,
                        cam,
                        q,
                        0.05,
                        sat.col_r + 1.6 * age / 0.35,
                        2.4,
                        core,
                        0.8 * k,
                    );
                    if hit {
                        sparks(
                            arr,
                            depth,
                            cam,
                            q,
                            0.3,
                            age,
                            0.35,
                            10,
                            2.8,
                            seed + (tp * 100.0) as u64,
                            edge,
                            0.8,
                        );
                    }
                }
            }
            for &(tb, q) in &sat.burns {
                let age = t - tb;
                if (0.0..0.25).contains(&age) {
                    sparks(
                        arr,
                        depth,
                        cam,
                        q,
                        0.4,
                        age,
                        0.25,
                        3,
                        1.8,
                        seed + (tb * 300.0) as u64,
                        edge,
                        1.0,
                    );
                }
            }
            // ---- the satellite itself, round its ball
            if up > 0.05 {
                let k = ss(0.05, 0.4, up);
                match th {
                    // panels of light either side along its path, a blinking beacon on top
                    0 => {
                        let a = dmath::atan2(p[1], p[0]);
                        let tang = dirw(a + PI / 2.0);
                        for sgn in [-1.0, 1.0] {
                            let c0 = add(p, tang, sgn * 1.35);
                            let n = dirw(a);
                            let corners = [
                                (add(add(c0, tang, -0.55), n, -0.3), yc),
                                (add(add(c0, tang, 0.55), n, -0.3), yc),
                                (add(add(c0, tang, 0.55), n, 0.3), yc),
                                (add(add(c0, tang, -0.55), n, 0.3), yc),
                                (add(add(c0, tang, -0.55), n, -0.3), yc),
                            ];
                            path_light(arr, depth, cam, &corners, 4.0, edge, 0.5 * k);
                            path_light(arr, depth, cam, &corners, 1.3, own, 0.9 * k);
                            for m in 1..5 {
                                let s = m as f64 / 5.0 * 1.1 - 0.55;
                                wline(
                                    arr,
                                    depth,
                                    cam,
                                    add(add(c0, tang, s), n, -0.3),
                                    add(add(c0, tang, s), n, 0.3),
                                    yc,
                                    1.0,
                                    own,
                                    0.6 * k,
                                );
                            }
                            wline(
                                arr,
                                depth,
                                cam,
                                add(p, tang, sgn * 0.5),
                                add(p, tang, sgn * 0.8),
                                yc,
                                2.0,
                                own,
                                0.9 * k,
                            );
                        }
                        let blink = if (t * 2.5).fract() < 0.18 { 1.0 } else { 0.25 };
                        wglow(arr, depth, cam, p, yc + 0.95, 0.35, own, blink * k);
                        star(arr, depth, cam, p, yc + 0.95, 0.4 * blink, 0.0, WHITE, blink * k);
                    }
                    // a pale moon's halo
                    1 => {
                        wglow(arr, depth, cam, p, yc, 2.0, edge, 0.9 * k);
                        wring(arr, depth, cam, p, yc, 0.85, 3.0, core, 0.5 * k);
                        wring(arr, depth, cam, p, yc, 1.25, 1.4, edge, 0.3 * k);
                    }
                    // four rotor rings that spin, red and green running lights
                    2 => {
                        for m in 0..4 {
                            let a = PI / 4.0 + m as f64 * PI / 2.0;
                            let q = add(p, dirw(a), 1.05);
                            wline(arr, depth, cam, add(p, dirw(a), 0.5), q, yc + 0.1, 2.4, own, 0.8 * k);
                            wglow(arr, depth, cam, q, yc + 0.15, 0.5, own, 0.35 * k);
                            wring(arr, depth, cam, q, yc + 0.15, 0.42, 2.0, core, 0.75 * k);
                            let sp = t * 40.0 + m as f64;
                            wline(
                                arr,
                                depth,
                                cam,
                                add(q, dirw(sp), -0.4),
                                add(q, dirw(sp), 0.4),
                                yc + 0.15,
                                1.6,
                                WHITE,
                                0.7 * k,
                            );
                        }
                        let blink = if (t * 3.0).fract() < 0.5 { 1.0 } else { 0.3 };
                        wglow(
                            arr,
                            depth,
                            cam,
                            add(p, dirw(PI * 0.75), 1.05),
                            yc + 0.2,
                            0.38,
                            [255.0, 60.0, 60.0],
                            1.3 * blink * k,
                        );
                        wglow(
                            arr,
                            depth,
                            cam,
                            add(p, dirw(-PI * 0.25), 1.05),
                            yc + 0.2,
                            0.38,
                            [60.0, 255.0, 120.0],
                            1.3 * (1.3 - blink) * k,
                        );
                    }
                    // a pale gold star round it, its points turning
                    _ => {
                        star(arr, depth, cam, p, yc, 1.1, t * 1.5, core, 0.8 * k);
                        wglow(arr, depth, cam, p, yc, 1.1, edge, 0.45 * k);
                        for m in 0..6_u64 {
                            let a = t * 0.8 + m as f64 * TAU / 6.0;
                            let q = add(p, dirw(a), 0.95);
                            let tw = 0.5 + 0.5 * dmath::sin(t * 6.0 + m as f64);
                            star(
                                arr,
                                depth,
                                cam,
                                q,
                                yc + 0.1 * dmath::sin(a * 2.0),
                                0.16,
                                0.3,
                                core,
                                tw * k,
                            );
                        }
                    }
                }
                // the rise and the fall: a streak of light under it
                if t < sat.t_rise + 0.1 || t > sat.t_down0 {
                    let pts: Vec<(W2, f64)> = (0..=8).map(|i| (p, yc * i as f64 / 8.0)).collect();
                    path_light(arr, depth, cam, &pts, 6.0, edge, 0.35 * k);
                }
            }
            // ---- the landing: a ring of force, a burst, sparks
            if let Some((tl, q, hit)) = sat.land {
                let age = t - tl;
                if (0.0..0.7).contains(&age) {
                    let k = 1.0 - age / 0.7;
                    wring(arr, depth, cam, q, 0.06, 0.4 + 3.4 * age, 4.0, edge, k);
                    wring(arr, depth, cam, q, 0.06, 0.25 + 2.2 * age, 1.8, core, k);
                    star(arr, depth, cam, q, 0.5, 1.2 * k + 0.2, 0.2, core, k * 1.2);
                    sparks(
                        arr,
                        depth,
                        cam,
                        q,
                        0.3,
                        age,
                        0.7,
                        if hit { 26 } else { 14 },
                        3.6,
                        seed + 991,
                        edge,
                        1.0,
                    );
                }
            }
        }
    }

    /// Which way round it flies: from the track, +1 counter-clockwise.
    fn sat_turn(&self, sat: &Sat, t: f64) -> f64 {
        let a = sat.at(t - 0.1).map(|v| v.0);
        let b = sat.at(t).map(|v| v.0);
        match (a, b) {
            (Some(a), Some(b)) => {
                let cr = a[0] * b[1] - a[1] * b[0];
                if cr >= 0.0 { 1.0 } else { -1.0 }
            }
            _ => 1.0,
        }
    }

    // ------------------------------------------------------------ lights and bloom

    pub(super) fn sat_light(&self, l: &mut Lights, t: f64) {
        for sat in self.sats_live(t) {
            let (_, edge, _) = pal(sat.theme, self.lab.col);
            let c = edge.map(|v| v / 255.0);
            let Some((p, foot)) = sat.at(t) else { continue };
            let ck = sat.col_k(t) * sat.amp(t);
            if ck > 0.0 {
                l.point(scene::to_world(foot[0], foot[1], 0.8), c.map(|v| v * 0.9 * ck), 2.4);
            }
            l.point(
                scene::to_world(p[0], p[1], RB + sat.h(t)),
                c.map(|v| v * 0.6 * sat.amp(t)),
                2.0,
            );
            if let Some((tl, q, _)) = sat.land {
                let age = t - tl;
                if (0.0..0.6).contains(&age) {
                    l.point(
                        scene::to_world(q[0], q[1], 1.0),
                        c.map(|v| v * 1.4 * (1.0 - age / 0.6)),
                        3.0,
                    );
                }
            }
        }
    }

    pub(super) fn sat_glows(&self, f: &FrameCtx<'_>, fr: &mut Frame, t: f64) {
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for sat in self.sats_live(t) {
            let (core, edge, _) = pal(sat.theme, self.lab.col);
            let Some((p, foot)) = sat.at(t) else { continue };
            let amp = sat.amp(t);
            let s = scr(p, RB + sat.h(t));
            fr.glow(s.0, s.1, 40.0, edge, 0.35 * amp);
            if sat.theme == 1 {
                fr.glow(s.0, s.1, 70.0, core, 0.35 * amp);
            }
            let ck = sat.col_k(t) * amp;
            if ck > 0.0 {
                let g = scr(foot, 0.1);
                fr.glow(g.0, g.1, 34.0, mix(edge, core, 0.4), 0.45 * ck);
            }
            if let Some((tl, q, _)) = sat.land {
                let age = t - tl;
                if (0.0..0.5).contains(&age) {
                    let g = scr(q, 0.3);
                    fr.glow(g.0, g.1, 80.0, edge, 0.55 * (1.0 - age / 0.5));
                }
            }
        }
    }

    /// Whether it is up (its bell glows).
    pub(super) fn sat_running(&self, t: f64) -> bool {
        self.lab.sats.iter().any(|s| s.t0 <= t && t < s.t_land)
    }
}

/// The picture's shake for the satellite's events.
pub(super) fn shake(e: &Event) -> Option<f64> {
    if e.kind == "au_land" {
        return Some(if e.i(5) == 1 { 1.5 } else { 0.5 });
    }
    if e.kind == "au_pulse" && e.i(5) == 1 {
        return Some(0.45);
    }
    if is_hit(e, "column") {
        return Some(0.08);
    }
    None
}
