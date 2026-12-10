//! ALTO SAX's first special try-out AN15, Constellation (`bf_sim::brain::alto::sp`), in the picture. Stars come
//! out one at a time round the outline of a giant saxophone, lines join them, and a shooting star leaves the bell
//! and lands on the enemy. Four themes, from `an_sky`:
//!
//! - 0 constellation: white stars with an orchid halo, joined by fine orchid lines, the night deepening round the
//!   figure; the shooting star white with an orchid tail.
//! - 1 planetarium: the canvas goes dark like a dome, with a faint field of stars and the dome's grid round the
//!   figure; the stars pale gold, the lines thin gold.
//! - 2 fireflies: each star is a firefly that drifts in and settles, blinking green-gold; the lines are trails of
//!   tiny lights; the shooting star a streaming swarm.
//! - 3 gold leaf: each star a five-pointed gold star laid in the floor, the lines broad gold leaf that glitters;
//!   the shooting star sheds gold flakes.

use super::*;

/// One constellation, from its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Sky {
    t0: f64,
    theme: i64,
    stars: Vec<W2>,
    t_star0: f64,
    gap: f64,
    t_l0: f64,
    lines: f64,
    t_end: f64,
    bell: W2,
    cen: W2,
    hits: Vec<bool>,
    draws: Vec<(f64, W2)>,
    fences: Vec<(f64, W2)>,
    shot: Option<(f64, W2, W2, W2, f64)>,
    land: Option<(f64, W2, bool)>,
}

/// Fighter `k`'s constellations.
pub(super) fn parse(ev: &[Event], k: usize) -> Vec<Sky> {
    let mut out: Vec<Sky> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "an_sky" => {
                let n = e.i(6).max(0) as usize;
                let stars: Vec<W2> = (0..n).map(|i| [e.f(18 + 2 * i), e.f(19 + 2 * i)]).collect();
                let cen = stars.iter().fold([0.0, 0.0], |s, p| {
                    [s[0] + p[0] / n.max(1) as f64, s[1] + p[1] / n.max(1) as f64]
                });
                out.push(Sky {
                    t0: e.t,
                    theme: e.i(3),
                    t_star0: e.f(7),
                    gap: e.f(8),
                    t_l0: e.f(9),
                    lines: e.f(10),
                    t_end: e.f(13),
                    bell: [e.f(14), e.f(15)],
                    cen,
                    hits: vec![false; n],
                    stars,
                    ..Sky::default()
                });
            }
            "an_star" => {
                if let Some(s) = out.last_mut() {
                    let i = e.i(3).max(0) as usize;
                    if i < s.hits.len() {
                        s.hits[i] = e.i(6) == 1;
                    }
                }
            }
            "an_draw" => {
                if let Some(s) = out.last_mut() {
                    s.draws.push((e.t, [e.f(3), e.f(4)]));
                }
            }
            "an_fence" => {
                if let Some(s) = out.last_mut() {
                    s.fences.push((e.t, [e.f(3), e.f(4)]));
                }
            }
            "an_shot" => {
                if let Some(s) = out.last_mut() {
                    s.shot = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)], [e.f(7), e.f(8)], e.f(9)));
                }
            }
            "an_land" => {
                if let Some(s) = out.last_mut() {
                    s.land = Some((e.t, [e.f(3), e.f(4)], e.i(5) == 1));
                }
            }
            _ => {}
        }
    }
    out
}

/// A theme's colours: the star's core, its halo, the lines, the shooting star's tail.
fn pal(theme: i64, own: V3) -> (V3, V3, V3, V3) {
    match theme {
        1 => (
            [255.0, 246.0, 220.0],
            [255.0, 206.0, 120.0],
            [255.0, 196.0, 104.0],
            [255.0, 226.0, 160.0],
        ),
        2 => (
            [240.0, 255.0, 160.0],
            [176.0, 255.0, 60.0],
            [150.0, 232.0, 56.0],
            [206.0, 255.0, 90.0],
        ),
        3 => (
            [255.0, 242.0, 186.0],
            [255.0, 170.0, 30.0],
            [255.0, 192.0, 58.0],
            [255.0, 214.0, 90.0],
        ),
        _ => (WHITE, mix(own, WHITE, 0.45), mix(own, WHITE, 0.3), own),
    }
}

/// Floor light: the constellation keeps the Alto's own colour; the warm themes carry no blue (it reads cream).
fn flo(theme: i64, c: V3, s: f64) -> V3 {
    let mut v = c.map(|x| x / 255.0 * s);
    if theme != 0 {
        v[2] = 0.0;
    }
    v
}

fn bez(a: W2, b: W2, c: W2, s: f64) -> W2 {
    lerp(lerp(a, b, s), lerp(b, c, s), s)
}

impl Sky {
    fn live(&self, t: f64) -> bool {
        self.t0 <= t && t < self.t_end + 0.2
    }

    /// The whole figure's strength: up over the first half beat, down over the last.
    fn amp(&self, t: f64) -> f64 {
        ss(self.t0, self.t0 + 0.4, t) * (1.0 - ss(self.t_end - 0.7, self.t_end, t))
    }

    fn star_t(&self, i: usize) -> f64 {
        self.t_star0 + i as f64 * self.gap
    }

    /// The lines' strength: on as they are drawn, gone soon after the shooting star lands.
    fn lines_k(&self, t: f64) -> f64 {
        let off = self.land.map_or(1.0, |(tl, _, _)| 1.0 - ss(tl + 0.1, tl + 0.7, t));
        self.amp(t) * off
    }

    /// The loop of lines and how much of it is drawn at `t`: the drawn points and the head.
    fn drawn(&self, t: f64) -> (Vec<W2>, Option<W2>) {
        if t < self.t_l0 || self.stars.is_empty() {
            return (Vec::new(), None);
        }
        let mut pts = self.stars.clone();
        pts.push(self.stars[0]);
        let s = ((t - self.t_l0) / self.lines.max(1e-6)).clamp(0.0, 1.0);
        let lens: Vec<f64> = pts.windows(2).map(|w| len(sub(w[1], w[0]))).collect();
        let mut want = lens.iter().sum::<f64>() * s;
        let mut out = vec![pts[0]];
        for (i, &l) in lens.iter().enumerate() {
            if want >= l {
                out.push(pts[i + 1]);
                want -= l;
            } else {
                let h = lerp(pts[i], pts[i + 1], if l > 1e-9 { want / l } else { 0.0 });
                out.push(h);
                return (out, Some(h));
            }
        }
        (out, None)
    }

    fn comet(&self, t: f64) -> Option<(W2, f64, f64)> {
        let (ts, a, b, c, fl) = self.shot?;
        let s = (t - ts) / fl.max(1e-6);
        (0.0..=1.0)
            .contains(&s)
            .then(|| (bez(a, b, c, s), 0.15 + 0.9 * dmath::sin(PI * s), s))
    }
}

impl AltoSaxLook {
    fn skies_live(&self, t: f64) -> impl Iterator<Item = &Sky> {
        self.lab.skies.iter().filter(move |s| s.live(t))
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn sky_canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for sky in self.skies_live(t) {
            let th = sky.theme;
            let amp = sky.amp(t);
            let (_, halo, _, tail) = pal(th, self.lab.col);
            // night falls on the figure (the planetarium darkens the whole canvas), with its own touches
            let dim = match th {
                0 => 0.42,
                1 => 0.72,
                2 => 0.36,
                _ => 0.22,
            } * amp;
            let tick = (t * 6.0).floor() as u64;
            for (j, light) in ic.iter_mut().enumerate() {
                let q = [c.sxp[j], c.szp[j]];
                let dc = len(sub(q, sky.cen));
                let reach = if th == 1 { 1.0 } else { 1.0 - ss(2.6, 3.8, dc) };
                let m = 1.0 - dim * reach;
                for v in light.iter_mut() {
                    *v *= m;
                }
                if th == 1 {
                    // a faint field of stars and the dome's grid: rings round the figure and spokes out of it
                    let cell = ((q[0] / 0.07).floor() as i64 * 7919 + (q[1] / 0.07).floor() as i64) as u64;
                    let g = rnd(cell, 3);
                    if g > 0.975 {
                        let tw = 0.6 + 0.4 * rnd(cell, tick);
                        let v = flo(1, [255.0, 240.0, 200.0], 0.9 * tw * amp);
                        for ch in 0..3 {
                            light[ch] += v[ch];
                        }
                    }
                    let rr = dc / 0.9;
                    let ring = (1.0 - (rr - rr.round()).abs() * 0.9 / 0.03).max(0.0);
                    let ang = dmath::atan2(q[1] - sky.cen[1], q[0] - sky.cen[0]) / (PI / 6.0);
                    let spoke = (1.0 - (ang - ang.round()).abs() * (PI / 6.0) * dc / 0.025).max(0.0) * ss(0.3, 0.6, dc);
                    let v = flo(1, [255.0, 196.0, 104.0], 0.16 * ring.max(spoke) * amp);
                    for ch in 0..3 {
                        light[ch] += v[ch];
                    }
                }
            }
            // gold leaf is laid into a scorched band, so it reads gold and not white on the pale floor
            if th == 3 {
                let lk = sky.lines_k(t);
                let (pts, _) = sky.drawn(t);
                let lit: Vec<W2> = sky
                    .stars
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| t >= sky.star_t(*i))
                    .map(|(_, q)| *q)
                    .collect();
                if !lit.is_empty() {
                    let gl = flo(3, [255.0, 150.0, 20.0], 1.0);
                    let hot = flo(3, [255.0, 220.0, 90.0], 1.4);
                    for (j, light) in ic.iter_mut().enumerate() {
                        let q = [c.sxp[j], c.szp[j]];
                        let mut d = f64::MAX;
                        if lk > 0.0 {
                            for w in pts.windows(2) {
                                d = d.min(to_seg(q, w[0], w[1]).0);
                            }
                        }
                        let ds = lit.iter().map(|p| len(sub(q, *p))).fold(f64::MAX, f64::min);
                        let band = (1.0 - d / 0.32).max(0.0) * lk;
                        let spot = (1.0 - ds / 0.42).max(0.0) * amp;
                        let dark = band.max(spot);
                        if dark <= 0.0 {
                            continue;
                        }
                        for v in light.iter_mut() {
                            *v *= 1.0 - 0.6 * dark;
                        }
                        let leaf = (1.0 - d / 0.1).max(0.0) * lk + (1.0 - ds / 0.2).max(0.0) * amp;
                        let cell = ((q[0] / 0.04).floor() as i64 * 7919 + (q[1] / 0.04).floor() as i64) as u64;
                        let g = rnd(cell, tick + 5);
                        for ch in 0..3 {
                            light[ch] += gl[ch] * leaf * 0.9 + if g > 0.9 { hot[ch] * leaf * 1.5 } else { 0.0 };
                        }
                    }
                }
            }
            // a little pool of light under every star that is out, a flash where one lands on them
            for (i, s) in sky.stars.iter().enumerate() {
                let ts = sky.star_t(i);
                if t < ts {
                    continue;
                }
                let age = t - ts;
                let pop = 1.0 - ss(0.0, 0.35, age);
                floor::disc(
                    ic,
                    c,
                    s[0],
                    s[1],
                    0.32 + 0.35 * pop,
                    flo(th, halo, 0.9),
                    (0.35 + 0.6 * pop) * amp,
                );
                if sky.hits[i] && age < 0.4 {
                    floor::disc(ic, c, s[0], s[1], 0.9, flo(th, halo, 1.2), 0.7 * (1.0 - age / 0.4));
                }
            }
            if let Some((tl, q, hit)) = sky.land {
                let age = t - tl;
                if (0.0..0.7).contains(&age) {
                    let k = 1.0 - age / 0.7;
                    floor::disc(
                        ic,
                        c,
                        q[0],
                        q[1],
                        0.6 + 2.0 * age,
                        flo(th, tail, 1.1),
                        (if hit { 0.9 } else { 0.5 }) * k,
                    );
                    floor::disc(ic, c, q[0], q[1], 0.4, flo(th, [255.0, 250.0, 236.0], 1.3), 0.8 * k);
                }
            }
            if let Some((q, _, _)) = sky.comet(t) {
                floor::disc(ic, c, q[0], q[1], 0.7, flo(th, tail, 0.9), 0.45 * amp);
            }
        }
    }

    // ------------------------------------------------------------ above the floor

    pub(super) fn sky_over(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>, t: f64) {
        let cam = f.cam;
        for (si, sky) in self.skies_live(t).enumerate() {
            let th = sky.theme;
            let amp = sky.amp(t);
            let (core, halo, line, tail) = pal(th, self.lab.col);
            let seed = (sky.t0 * 1000.0) as u64 + si as u64;
            // ---- the lines (drawn first, the stars on top)
            let lk = sky.lines_k(t);
            let (pts, head) = sky.drawn(t);
            if pts.len() > 1 && lk > 0.0 {
                let y = 0.05;
                match th {
                    // fireflies: a trail of tiny blinking lights
                    2 => {
                        for w in pts.windows(2) {
                            let l = len(sub(w[1], w[0]));
                            let n = (l / 0.16).ceil() as usize;
                            for m in 0..n {
                                let q = lerp(w[0], w[1], (m as f64 + 0.5) / n as f64);
                                let cell = ((q[0] * 31.0).floor() as i64 * 7919 + (q[1] * 31.0).floor() as i64) as u64;
                                let bl = 0.4
                                    + 0.6
                                        * (0.5 + 0.5 * dmath::sin(t * (5.0 + 4.0 * rnd(cell, 1)) + rnd(cell, 2) * TAU));
                                wglow(arr, depth, cam, q, y + 0.05, 0.07, line, 0.8 * bl * lk);
                            }
                        }
                    }
                    // gold leaf: a broad gold band, a bright edge down its middle, glitter
                    3 => {
                        let wl: Vec<(W2, f64)> = pts.iter().map(|q| (*q, y)).collect();
                        let ppu = vfx::at(cam, sky.cen[0], sky.cen[1], 0.0).ppu;
                        path_light(
                            arr,
                            depth,
                            cam,
                            &wl,
                            (0.12 * ppu).max(4.0),
                            [255.0, 140.0, 10.0],
                            0.45 * lk,
                        );
                        path_light(arr, depth, cam, &wl, 1.4, [255.0, 214.0, 110.0], 0.55 * lk);
                        let tick = (t * 14.0).floor() as u64;
                        for w in pts.windows(2) {
                            let l = len(sub(w[1], w[0]));
                            let n = (l / 0.12).ceil() as usize;
                            for m in 0..n {
                                let q = lerp(w[0], w[1], (m as f64 + rnd(seed + m as u64, tick)) / n as f64);
                                if rnd(seed + 7 * m as u64, tick) > 0.8 {
                                    star(arr, depth, cam, q, y + 0.02, 0.09, 0.3, core, 0.8 * lk);
                                }
                            }
                        }
                    }
                    // constellation and planetarium: fine lines of light
                    _ => {
                        let wl: Vec<(W2, f64)> = pts.iter().map(|q| (*q, y)).collect();
                        path_light(arr, depth, cam, &wl, if th == 1 { 4.0 } else { 6.0 }, line, 0.45 * lk);
                        path_light(arr, depth, cam, &wl, 1.4, mix(line, WHITE, 0.6), 0.85 * lk);
                    }
                }
                if let Some(h) = head {
                    wglow(arr, depth, cam, h, 0.1, 0.4, halo, 1.1 * lk);
                    star(arr, depth, cam, h, 0.12, 0.42, t * 9.0, core, lk);
                    sparks(
                        arr,
                        depth,
                        cam,
                        h,
                        0.08,
                        (t * 20.0).fract() / 20.0 + 0.05,
                        0.35,
                        3,
                        2.2,
                        seed + (t * 20.0) as u64,
                        halo,
                        0.8,
                    );
                }
            }
            // ---- the stars
            for (i, s) in sky.stars.iter().enumerate() {
                let ts = sky.star_t(i);
                let age = t - ts;
                let sd = seed * 31 + i as u64;
                if th == 2 {
                    // a firefly drifts in over the second before it lights, and blinks once it has settled
                    if age < -1.0 {
                        continue;
                    }
                    let from = add(*s, dirw(rnd(sd, 1) * TAU), 1.1 + 0.8 * rnd(sd, 2));
                    let u = ss(-1.0, 0.0, age.min(0.0));
                    let wob = [
                        0.12 * dmath::sin(t * 5.0 + i as f64),
                        0.12 * dmath::cos(t * 4.3 + i as f64),
                    ];
                    let q = add(lerp(from, *s, u), wob, 1.0 - u);
                    let y = 0.12 + 0.9 * (1.0 - u);
                    let bl = if age < 0.0 {
                        0.35 + 0.25 * (0.5 + 0.5 * dmath::sin(t * 11.0 + i as f64))
                    } else {
                        let ph = (t * (1.1 + 0.6 * rnd(sd, 3)) + rnd(sd, 4)).fract();
                        0.35 + 0.65 * (1.0 - ss(0.0, 0.45, ph)) + (1.0 - ss(0.0, 0.3, age))
                    };
                    wglow(arr, depth, cam, q, y, 0.3, halo, 0.9 * bl * amp);
                    wglow(arr, depth, cam, q, y, 0.09, core, 1.2 * bl * amp);
                } else {
                    if age < 0.0 {
                        continue;
                    }
                    let pop = 1.0 - ss(0.0, 0.3, age);
                    let tw = 0.8 + 0.2 * dmath::sin(t * 7.0 + i as f64 * 1.7);
                    let y = 0.1;
                    wglow(arr, depth, cam, *s, y, 0.26 + 0.3 * pop, halo, (0.7 + 0.6 * pop) * amp);
                    if th == 3 {
                        // a five-pointed gold star laid in the floor
                        let r = 0.22 + 0.12 * pop;
                        let rot = rnd(sd, 5) * 0.6;
                        let pts: Vec<(W2, f64)> = (0..=10)
                            .map(|m| {
                                let a = rot - PI / 2.0 + m as f64 * PI / 5.0;
                                (add(*s, dirw(a), if m % 2 == 0 { r } else { r * 0.42 }), 0.04)
                            })
                            .collect();
                        path_light(arr, depth, cam, &pts, 3.0, [255.0, 140.0, 10.0], 0.7 * amp);
                        path_light(arr, depth, cam, &pts, 1.2, [255.0, 214.0, 110.0], 0.7 * amp);
                        star(arr, depth, cam, *s, y, 0.18 * tw, 0.0, core, 0.7 * amp);
                    } else {
                        star(
                            arr,
                            depth,
                            cam,
                            *s,
                            y,
                            (0.22 + 0.4 * pop) * tw,
                            PI / 4.0 * (i % 2) as f64,
                            core,
                            (0.9 + 0.3 * pop) * amp,
                        );
                    }
                }
                if (0.0..0.5).contains(&age) {
                    let (n, sp) = if sky.hits[i] { (12, 3.2) } else { (4, 1.8) };
                    sparks(arr, depth, cam, *s, 0.12, age, 0.5, n, sp, sd + 77, halo, 0.9);
                }
            }
            // ---- the fence's bites
            for &(tf, q) in sky.fences.iter().chain(sky.draws.iter()) {
                let age = t - tf;
                if (0.0..0.35).contains(&age) {
                    sparks(
                        arr,
                        depth,
                        cam,
                        q,
                        0.15,
                        age,
                        0.35,
                        6,
                        2.4,
                        seed + (tf * 100.0) as u64,
                        halo,
                        0.9,
                    );
                    wglow(
                        arr,
                        depth,
                        cam,
                        q,
                        0.15,
                        0.4,
                        mix(halo, WHITE, 0.4),
                        0.9 * (1.0 - age / 0.35),
                    );
                }
            }
            // ---- the shooting star: a flash at the bell, the head, its tail (or a swarm, or flakes)
            if let Some((ts, _, _, _, fl)) = sky.shot {
                let age = t - ts;
                if (0.0..0.3).contains(&age) {
                    star(arr, depth, cam, sky.bell, 0.2, 0.7 * (1.0 - age / 0.3), 0.3, core, 1.0);
                    wglow(arr, depth, cam, sky.bell, 0.15, 0.6, halo, 1.0 - age / 0.3);
                }
                // dust left along the way
                let (_, a0, b0, c0, _) = sky.shot.unwrap_or_default();
                for m in 0..24_u64 {
                    let sm = (m as f64 + 0.5) / 24.0;
                    let tm = ts + sm * fl;
                    let ag = t - tm;
                    if !(0.0..0.9).contains(&ag) {
                        continue;
                    }
                    let qm = add(
                        bez(a0, b0, c0, sm),
                        [rnd(seed + m, 7) - 0.5, rnd(seed + m, 8) - 0.5],
                        0.35,
                    );
                    let ym = (0.15 + 0.9 * dmath::sin(PI * sm)) - 0.5 * ag;
                    let tw = 0.5 + 0.5 * dmath::sin(t * 20.0 + m as f64 * 1.3);
                    star(
                        arr,
                        depth,
                        cam,
                        qm,
                        ym.max(0.05),
                        0.12,
                        0.4,
                        core,
                        (1.0 - ag / 0.9) * tw,
                    );
                }
                if let Some((q, y, _)) = sky.comet(t) {
                    // the path it has flown, fading behind it, with dust that twinkles and settles
                    let n = 26;
                    let mut trail: Vec<(W2, f64)> = Vec::new();
                    for j in (0..=n).rev() {
                        let tj = t - j as f64 * fl * 0.025;
                        if let Some((qj, yj, _)) = sky.comet(tj) {
                            trail.push((qj, yj));
                            let kk = 1.0 - j as f64 / (n + 1) as f64;
                            if th == 2 {
                                for m in 0..2_u64 {
                                    let off = [
                                        0.3 * (rnd(seed + j as u64, m * 2 + 1) - 0.5),
                                        0.3 * (rnd(seed + j as u64, m * 2 + 2) - 0.5),
                                    ];
                                    let bl = 0.5 + 0.5 * dmath::sin(t * 12.0 + j as f64 + m as f64 * 2.0);
                                    wglow(
                                        arr,
                                        depth,
                                        cam,
                                        add(qj, off, 1.0 + 2.5 * (1.0 - kk)),
                                        yj + 0.1 * m as f64,
                                        0.13,
                                        halo,
                                        kk * bl * 1.2,
                                    );
                                    wglow(
                                        arr,
                                        depth,
                                        cam,
                                        add(qj, off, 1.0 + 2.5 * (1.0 - kk)),
                                        yj + 0.1 * m as f64,
                                        0.05,
                                        core,
                                        kk * bl,
                                    );
                                }
                            } else {
                                wglow(arr, depth, cam, qj, yj, 0.1 + 0.3 * kk, tail, 0.7 * kk);
                            }
                        }
                    }
                    if th != 2 && trail.len() > 1 {
                        path_light(arr, depth, cam, &trail, 7.0, tail, 0.55);
                        path_light(arr, depth, cam, &trail, 2.0, mix(tail, WHITE, 0.7), 0.8);
                    }
                    wglow(arr, depth, cam, q, y, 0.8, halo, 1.3);
                    wglow(arr, depth, cam, q, y, 0.25, core, 1.4);
                    star(arr, depth, cam, q, y, 0.75, t * 6.0, core, 1.3);
                    if th == 3 {
                        sparks(
                            arr,
                            depth,
                            cam,
                            q,
                            y,
                            (t * 24.0).fract() / 24.0 + 0.04,
                            0.5,
                            4,
                            1.6,
                            seed + (t * 24.0) as u64,
                            halo,
                            -0.4,
                        );
                    }
                }
            }
            // ---- the landing: a burst, a ring of light running out, sparks
            if let Some((tl, q, hit)) = sky.land {
                let age = t - tl;
                if (0.0..0.7).contains(&age) {
                    let k = 1.0 - age / 0.7;
                    wring(arr, depth, cam, q, 0.06, 0.3 + 3.2 * age, 3.0, halo, k);
                    wring(arr, depth, cam, q, 0.06, 0.15 + 2.0 * age, 1.6, core, k);
                    star(arr, depth, cam, q, 0.4, 1.1 * k + 0.2, 0.2, core, k * 1.3);
                    sparks(
                        arr,
                        depth,
                        cam,
                        q,
                        0.3,
                        age,
                        0.7,
                        if hit { 26 } else { 12 },
                        3.6,
                        seed + 991,
                        halo,
                        1.0,
                    );
                }
            }
        }
    }

    // ------------------------------------------------------------ lights and bloom

    pub(super) fn sky_light(&self, l: &mut Lights, t: f64) {
        for sky in self.skies_live(t) {
            let (_, halo, _, _) = pal(sky.theme, self.lab.col);
            let c = halo.map(|v| v / 255.0);
            if let Some((q, y, _)) = sky.comet(t) {
                l.point(scene::to_world(q[0], q[1], y + 0.6), c.map(|v| v * 1.1), 2.4);
            }
            if let Some((tl, q, _)) = sky.land {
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

    pub(super) fn sky_glows(&self, f: &FrameCtx<'_>, fr: &mut Frame, t: f64) {
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for sky in self.skies_live(t) {
            let (core, halo, _, _) = pal(sky.theme, self.lab.col);
            let amp = sky.amp(t);
            for (i, s) in sky.stars.iter().enumerate() {
                let age = t - sky.star_t(i);
                if age >= 0.0 {
                    let p = scr(*s, 0.1);
                    fr.glow(p.0, p.1, 12.0, halo, (0.16 + 0.5 * (1.0 - ss(0.0, 0.3, age))) * amp);
                }
            }
            if let Some((q, y, _)) = sky.comet(t) {
                let p = scr(q, y);
                fr.glow(p.0, p.1, 34.0, mix(halo, core, 0.4), 0.7);
            }
            if let Some((tl, q, _)) = sky.land {
                let age = t - tl;
                if (0.0..0.5).contains(&age) {
                    let p = scr(q, 0.3);
                    fr.glow(p.0, p.1, 70.0, halo, 0.55 * (1.0 - age / 0.5));
                }
            }
        }
    }

    /// Whether the shooting star is in the air (its bell glows).
    pub(super) fn sky_running(&self, t: f64) -> bool {
        self.lab
            .skies
            .iter()
            .any(|s| s.comet(t).is_some() || s.drawn(t).1.is_some())
    }
}

/// The picture's shake for the constellation's events.
pub(super) fn shake(e: &Event) -> Option<f64> {
    if e.kind == "an_land" {
        return Some(if e.i(5) == 1 { 1.6 } else { 0.5 });
    }
    if is_hit(e, "star") {
        return Some(0.25);
    }
    if is_hit(e, "draw") {
        return Some(0.6);
    }
    if is_hit(e, "fence") {
        return Some(0.12);
    }
    None
}
