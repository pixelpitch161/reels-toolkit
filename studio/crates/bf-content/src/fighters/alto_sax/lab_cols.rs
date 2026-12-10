//! ALTO SAX's low special try-out AF19, Light columns (`bf_sim::brain::alto::cols`), in the picture. The ring's
//! floor becomes a dance floor of 6 by 6 tiles that wakes in a wave from one corner; on each beat a new pattern
//! lights and every lit tile shoots a column of light straight up, fast, that fades through the beat; the Alto hops
//! from dark tile to dark tile with a streak of its own light behind it. Four themes, from `af_floor`:
//!
//! - 0 light columns: white-hot columns with an orchid edge and a hotter core, pale tiles with orchid rims.
//! - 1 rainbow: a disco floor, every tile its own colour (the colours roll each beat), columns in the tile's colour.
//! - 2 orchid neon: dark tiles outlined in the Alto's neon; the columns are hollow neon boxes with rings of light
//!   climbing them.
//! - 3 cathedral: stained-glass tiles in jewel colours with dark lead between them; the columns are shafts of gold
//!   light with dust rising in them.

use super::*;

/// The engine's column height, in units, and how fast it rises (a part of a beat).
const COL_H: f64 = 2.6;
const COL_UP: f64 = 0.15;
/// How high a hop goes.
const HOP_H: f64 = 0.9;
/// The ball's centre height (the engine's ball radius).
const RB: f64 = 0.6;

/// One dance floor, from its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Floor {
    t0: f64,
    theme: i64,
    t_on: f64,
    t_last: f64,
    t_end: f64,
    n: i64,
    a: f64,
    /// Each beat's lit tiles (bit `j * n + i`) and when it lands.
    beats: Vec<(u64, f64)>,
    rises: Vec<(f64, bool, W2)>,
    burns: Vec<(f64, W2)>,
    hops: Vec<(W2, W2, f64, f64)>,
}

/// Fighter `k`'s dance floors.
pub(super) fn parse(ev: &[Event], k: usize) -> Vec<Floor> {
    let mut out: Vec<Floor> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "af_floor" => out.push(Floor {
                t0: e.f(4),
                theme: e.i(3),
                t_on: e.f(5),
                t_last: e.f(6),
                t_end: e.f(7),
                n: e.i(8).max(1),
                a: e.f(9),
                ..Floor::default()
            }),
            "af_beat" => {
                if let Some(s) = out.last_mut() {
                    s.beats.push((e.i(5) as u64, e.f(6)));
                }
            }
            "af_rise" => {
                if let Some(s) = out.last_mut() {
                    s.rises.push((e.t, e.i(4) == 1, [e.f(5), e.f(6)]));
                }
            }
            "af_burn" => {
                if let Some(s) = out.last_mut() {
                    s.burns.push((e.t, [e.f(3), e.f(4)]));
                }
            }
            "af_hop" => {
                if let Some(s) = out.last_mut() {
                    s.hops.push(([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), e.f(8)));
                }
            }
            _ => {}
        }
    }
    out
}

/// The rainbow's colours, round the wheel.
const HUES: [V3; 6] = [
    [255.0, 54.0, 84.0],
    [255.0, 148.0, 36.0],
    [255.0, 228.0, 60.0],
    [64.0, 232.0, 120.0],
    [40.0, 196.0, 255.0],
    [176.0, 92.0, 255.0],
];
/// The cathedral's glass: ruby, sapphire, emerald, amber.
const GLASS: [V3; 4] = [
    [214.0, 34.0, 58.0],
    [44.0, 80.0, 226.0],
    [30.0, 172.0, 90.0],
    [240.0, 168.0, 40.0],
];
const GOLD: V3 = [255.0, 196.0, 96.0];
const GOLD_CORE: V3 = [255.0, 242.0, 210.0];

impl Floor {
    fn live(&self, t: f64) -> bool {
        self.t0 <= t && t < self.t_end + 0.1
    }

    fn beat(&self) -> f64 {
        ((self.t_last - self.t_on) / 8.0).max(0.05)
    }

    fn side(&self) -> f64 {
        2.0 * self.a / self.n as f64
    }

    fn centre(&self, i: i64, j: i64) -> W2 {
        let s = self.side();
        [-self.a + (i as f64 + 0.5) * s, -self.a + (j as f64 + 0.5) * s]
    }

    /// The whole floor's strength: in as it wakes, out after the last beat.
    fn amp(&self, t: f64) -> f64 {
        ss(self.t0, self.t_on, t) * (1.0 - ss(self.t_last, self.t_end, t))
    }

    /// The beat that is lit at `t`: its mask and how far into it (in beats).
    fn now(&self, t: f64) -> Option<(u64, f64)> {
        let beat = self.beat();
        let &(m, tb) = self.beats.iter().rev().find(|b| b.1 <= t)?;
        let ub = (t - tb) / beat;
        (ub < 1.0).then_some((m, ub))
    }

    fn lit(&self, m: u64, i: i64, j: i64) -> bool {
        (m >> (j * self.n + i)) & 1 == 1
    }

    /// A tile's colours (core, edge) in this theme, on beat number `b`.
    fn tile_col(&self, own: V3, i: i64, j: i64, b: usize) -> (V3, V3) {
        match self.theme {
            1 => {
                let h = HUES[((i + j) as usize + b) % HUES.len()];
                (mix(h, WHITE, 0.55), h)
            }
            2 => (mix(own, WHITE, 0.5), own),
            3 => (GOLD_CORE, GOLD),
            _ => (WHITE, mix(own, WHITE, 0.3)),
        }
    }

    /// The floor's own tint for a tile (the cathedral's glass, the disco's colour).
    fn floor_col(&self, own: V3, i: i64, j: i64, b: usize) -> V3 {
        match self.theme {
            1 => HUES[((i + j) as usize + b) % HUES.len()],
            2 => own,
            3 => GLASS[((i * 7 + j * 3 + i * j) as usize) % GLASS.len()],
            _ => mix(own, WHITE, 0.45),
        }
    }

    fn beat_no(&self, t: f64) -> usize {
        self.beats.iter().filter(|b| b.1 <= t).count().saturating_sub(1)
    }

    /// Where the ball is lifted while it hops.
    fn hop_h(&self, t: f64) -> f64 {
        self.hops.iter().find(|h| h.2 <= t && t < h.3).map_or(0.0, |h| {
            let s = ((t - h.2) / (h.3 - h.2).max(1e-6)).clamp(0.0, 1.0);
            HOP_H * 4.0 * s * (1.0 - s)
        })
    }
}

/// Canvas light: the tint as floor light, with the blue taken out of warm colours (on the violet floor a warm
/// colour with blue in it reads pink or cream).
fn fl(c: V3, s: f64) -> V3 {
    let mut v = c.map(|x| x / 255.0 * s);
    if c[0] > 200.0 && c[2] < 120.0 {
        v[2] = 0.0;
    }
    v
}

fn add_to(light: &mut V3, c: V3, k: f64) {
    for ch in 0..3 {
        light[ch] += c[ch] * k;
    }
}

/// Fills a convex screen polygon with light that runs from `k_bot` at `y_bot` to `k_top` at `y_top`, in four
/// dithered steps.
fn fill_grad(arr: &mut Img<f32>, poly: &[(f64, f64)], (y_top, y_bot): (f64, f64), col: V3, (k_top, k_bot): (f64, f64)) {
    if poly.len() < 3 {
        return;
    }
    let bayer = config::bayer_full();
    let y0 = poly.iter().map(|p| p.1).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize;
    let y1 = (poly.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max).ceil() as i64).min(H as i64 - 1);
    if y1 < 0 {
        return;
    }
    for yy in y0..=y1 as usize {
        let yc = yy as f64 + 0.5;
        let (mut xl, mut xr) = (f64::INFINITY, f64::NEG_INFINITY);
        for e in 0..poly.len() {
            let (p, q) = (poly[e], poly[(e + 1) % poly.len()]);
            if (p.1 <= yc && yc < q.1) || (q.1 <= yc && yc < p.1) {
                let x = p.0 + (yc - p.1) / (q.1 - p.1) * (q.0 - p.0);
                xl = xl.min(x);
                xr = xr.max(x);
            }
        }
        if xl > xr {
            continue;
        }
        let s = ((yc - y_top) / (y_bot - y_top).max(1.0)).clamp(0.0, 1.0);
        let k = k_top + (k_bot - k_top) * s;
        let xa = xl.round().max(0.0) as usize;
        let xb = (xr.round() as i64).min(W as i64 - 1);
        if xb < xa as i64 {
            continue;
        }
        for x in xa..=xb as usize {
            let v = ((k * 4.0 + bayer.px(x, yy)[0] * 0.9).floor() / 4.0) as f32;
            if v > 0.0 {
                let px = arr.px_mut(x, yy);
                for ch in 0..3 {
                    px[ch] += v * col[ch] as f32;
                }
            }
        }
    }
}

impl AltoSaxLook {
    fn floors_live(&self, t: f64) -> impl Iterator<Item = &Floor> {
        self.lab.floors.iter().filter(move |s| s.live(t))
    }

    /// How high its own ball is lifted at `t` (a hop).
    pub(crate) fn cols_lift(&self, t: f64) -> f64 {
        self.floors_live(t).map(|s| s.hop_h(t)).fold(0.0, f64::max)
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn cols_canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        let own = self.lab.col;
        for fl_ in self.floors_live(t) {
            let th = fl_.theme;
            let amp = fl_.amp(t);
            if amp <= 0.0 {
                continue;
            }
            let (a, s, n) = (fl_.a, fl_.side(), fl_.n);
            let now = fl_.now(t);
            let b = fl_.beat_no(t);
            let dim = match th {
                1 => 0.62,
                2 => 0.66,
                3 => 0.72,
                _ => 0.5,
            } * amp;
            // the wake: a wave of light runs across the tiles from the far corner as the floor comes on
            let wake = (t - fl_.t0) / (fl_.t_on - fl_.t0).max(0.05);
            let lead = match th {
                3 => 0.07,
                2 => 0.05,
                _ => 0.04,
            };
            for (j, light) in ic.iter_mut().enumerate() {
                let q = [c.sxp[j], c.szp[j]];
                if q[0].abs() > a || q[1].abs() > a {
                    continue;
                }
                let ti = (((q[0] + a) / s).floor() as i64).clamp(0, n - 1);
                let tj = (((q[1] + a) / s).floor() as i64).clamp(0, n - 1);
                let cc = fl_.centre(ti, tj);
                let e = s / 2.0 - (q[0] - cc[0]).abs().max((q[1] - cc[1]).abs());
                let lit = now.is_some_and(|(m, _)| fl_.lit(m, ti, tj));
                let lk = now.map_or(0.0, |(_, ub)| {
                    if lit {
                        amp * (0.55 + 0.75 * (1.0 - ss(0.0, 0.6, ub))) * (1.0 - 0.35 * ss(0.6, 1.0, ub))
                    } else {
                        0.0
                    }
                });
                // the floor darkens, more under a lit tile so its colour reads true
                for v in light.iter_mut() {
                    *v *= 1.0 - dim - 0.25 * lk;
                }
                // the grout (the cathedral's lead is thicker)
                if e < lead {
                    for v in light.iter_mut() {
                        *v *= 1.0 - 0.7 * amp;
                    }
                    continue;
                }
                let tint = fl_.floor_col(own, ti, tj, b);
                let (core, edge) = fl_.tile_col(own, ti, tj, b);
                // the wake's wave
                let wv = (ti + tj) as f64 / (2 * n - 2).max(1) as f64;
                let wk = (1.0 - ((wake * 1.25 - 0.1) - wv).abs() / 0.18).max(0.0) * (1.0 - ss(0.9, 1.0, wake));
                if wk > 0.0 {
                    add_to(light, fl(mix(tint, WHITE, 0.3), 1.0), 0.7 * wk);
                }
                // every tile: its own faint colour and a rim
                let base = match th {
                    1 => 0.16,
                    3 => 0.4,
                    2 => 0.04,
                    _ => 0.06,
                };
                add_to(light, fl(tint, 1.0), base * amp);
                if e < lead + 0.06 {
                    let rim = match th {
                        2 => 0.42,
                        3 => 0.12,
                        _ => 0.16,
                    };
                    add_to(light, fl(edge, 1.0), rim * amp);
                }
                if lk > 0.0 {
                    // a lit tile: filled with its light, a hot rim and a hotter middle
                    add_to(light, fl(if th == 3 { tint } else { edge }, 1.0), 0.5 * lk);
                    if e < lead + 0.07 {
                        add_to(light, fl(edge, 1.0), 0.55 * lk);
                    }
                    if e > s * 0.3 {
                        add_to(light, fl(core, 1.0), 0.32 * lk);
                    }
                }
            }
            // where the burn caught them: a scorch that fades
            for &(tb, q) in &fl_.burns {
                let age = t - tb;
                if (0.0..0.4).contains(&age) {
                    floor::disc(ic, c, q[0], q[1], 0.45, fl(GOLD_CORE, 1.0), 0.35 * (1.0 - age / 0.4));
                }
            }
            // a hop lands: a small ring of its own light
            for h in &fl_.hops {
                let age = t - h.3;
                if (0.0..0.35).contains(&age) {
                    let k = 1.0 - age / 0.35;
                    floor::ring(
                        ic,
                        c,
                        h.1[0],
                        h.1[1],
                        0.3 + 1.2 * age / 0.35,
                        0.08,
                        fl(own, 1.2),
                        0.8 * k,
                    );
                }
            }
        }
    }

    // ------------------------------------------------------------ above the floor

    /// One column of light on tile centre `q`, `h` high, `hs` its half side.
    #[allow(clippy::too_many_arguments)]
    fn cols_column(
        &self,
        f: &FrameCtx<'_>,
        fr: &mut Frame,
        arr: &mut Img<f32>,
        fl_: &Floor,
        q: W2,
        (h, hs): (f64, f64),
        (core, edge): (V3, V3),
        k: f64,
        (ub, crowd): (f64, f64),
        seed: u64,
    ) {
        let cam = f.cam;
        let box_pts = |hs: f64, y0: f64, y1: f64| {
            let mut w: Vec<V3> = Vec::with_capacity(8);
            for y in [y0, y1] {
                for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    w.push(scene::to_world(q[0] + dx * hs, q[1] + dz * hs, y));
                }
            }
            cam.wp(&w)
        };
        let pts = box_pts(hs, 0.02, h);
        let Some(outline) = hull_of(&pts) else { return };
        let y_top = pts[4..].iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let y_bot = pts[..4].iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        let th = fl_.theme;
        // the body: bright at the foot, fading up (the neon's is faint: it is a hollow box)
        let body = if th == 2 { 0.22 } else { 0.42 } * crowd;
        fill_grad(arr, &outline, (y_top, y_bot), edge, (0.18 * k * body, k * body));
        // the hot core: a thinner box inside
        if th != 2 {
            let inner = box_pts(hs * 0.45, 0.02, h * 0.96);
            if let Some(o2) = hull_of(&inner) {
                let yt = inner[4..].iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
                let yb = inner[..4].iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
                fill_grad(arr, &o2, (yt, yb), core, (0.15 * k * crowd, 0.7 * k * crowd));
            }
        }
        // its edges: the four uprights, the foot and the top
        let ew = if th == 2 { 1.6 } else { 1.0 };
        let ek = if th == 2 { 0.95 } else { 0.5 };
        let ec = if th == 2 {
            mix(edge, WHITE, 0.25)
        } else {
            mix(edge, WHITE, 0.4)
        };
        for c in 0..4 {
            px::line(arr, pts[c], pts[c + 4], ew, ec, ek * k);
        }
        let mut foot: Vec<(f64, f64)> = pts[..4].to_vec();
        foot.push(pts[0]);
        px::polyline(arr, &foot, ew + 0.4, mix(edge, WHITE, 0.5), (ek + 0.3).min(1.0) * k);
        let mut top: Vec<(f64, f64)> = pts[4..].to_vec();
        top.push(pts[4]);
        px::polyline(arr, &top, ew, ec, ek * 0.8 * k);
        match th {
            // neon: rings of light climb the box
            2 => {
                for r in 0..2 {
                    let y = ((ub * 1.6 + r as f64 * 0.5).fract()) * h;
                    let ring = box_pts(hs, y, y);
                    let mut rl: Vec<(f64, f64)> = ring[..4].to_vec();
                    rl.push(ring[0]);
                    px::polyline(arr, &rl, 1.2, mix(edge, WHITE, 0.45), 0.8 * k);
                }
            }
            // cathedral: dust rising in the shaft
            3 => {
                for d in 0..5 {
                    let r1 = rnd(seed, d * 3);
                    let r2 = rnd(seed, d * 3 + 1);
                    let y = ((ub * 0.5 + rnd(seed, d * 3 + 2)).fract()) * h;
                    let p = cam.wp(&[scene::to_world(
                        q[0] + (r1 - 0.5) * 1.6 * hs,
                        q[1] + (r2 - 0.5) * 1.6 * hs,
                        y,
                    )])[0];
                    px::disc(arr, p, 0.8, GOLD_CORE, 0.8 * k);
                }
            }
            _ => {}
        }
        // the head flares as it shoots up
        let flare = 1.0 - ss(COL_UP, COL_UP + 0.25, ub);
        if flare > 0.0 {
            let c = pts[4..]
                .iter()
                .fold((0.0, 0.0), |s, p| (s.0 + p.0 / 4.0, s.1 + p.1 / 4.0));
            fr.glow(c.0, c.1, 12.0, mix(core, WHITE, 0.3), 0.3 * flare * k * crowd);
        }
    }

    pub(super) fn cols_over(&self, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &Img<f32>, t: f64) {
        let own = self.lab.col;
        for (si, fl_) in self.floors_live(t).enumerate() {
            let amp = fl_.amp(t);
            // ---- the hops: a streak of its own light along the arc
            for h in &fl_.hops {
                if !(h.2 <= t && t < h.3 + 0.12) {
                    continue;
                }
                let s_now = ((t - h.2) / (h.3 - h.2).max(1e-6)).clamp(0.0, 1.0);
                let s_from = (s_now - 0.45).max(0.0);
                let pts: Vec<(W2, f64)> = (0..=10)
                    .map(|i| {
                        let s = s_from + (s_now - s_from) * i as f64 / 10.0;
                        let e = s * s * (3.0 - 2.0 * s);
                        (lerp(h.0, h.1, e), RB + HOP_H * 4.0 * s * (1.0 - s))
                    })
                    .collect();
                let fade = 1.0 - ss(h.3, h.3 + 0.12, t);
                path_light(arr, depth, f.cam, &pts, 2.0, mix(own, WHITE, 0.35), 0.6 * fade);
            }
            // ---- the columns
            let Some((m, ub)) = fl_.now(t) else { continue };
            let b = fl_.beat_no(t);
            let rise = ss(0.0, COL_UP, ub);
            let h = COL_H * rise;
            if h < 0.05 {
                continue;
            }
            let k = amp * (1.0 - ss(0.3, 0.97, ub));
            if k <= 0.0 {
                continue;
            }
            let hs = fl_.side() / 2.0 * (0.86 - 0.22 * ss(0.2, 1.0, ub));
            // back to front, so the nearer edges sit on top
            let mut tiles: Vec<(i64, i64)> = (0..fl_.n)
                .flat_map(|j| (0..fl_.n).map(move |i| (i, j)))
                .filter(|&(i, j)| fl_.lit(m, i, j))
                .collect();
            tiles.sort_by_key(|p| p.0 + p.1);
            // many columns side by side would add up to a white haze: each is fainter when there are many
            let crowd = (9.0 / tiles.len().max(1) as f64).min(1.0).sqrt();
            for (i, j) in tiles {
                let q = fl_.centre(i, j);
                let cols = fl_.tile_col(own, i, j, b);
                let seed = (fl_.t0 * 1000.0) as u64 + si as u64 * 977 + (j * fl_.n + i) as u64 * 31 + b as u64;
                self.cols_column(f, fr, arr, fl_, q, (h, hs), cols, k, (ub, crowd), seed);
            }
        }
    }

    // ------------------------------------------------------------ lights and bloom

    pub(super) fn cols_light(&self, l: &mut Lights, t: f64) {
        let own = self.lab.col;
        for fl_ in self.floors_live(t) {
            let Some((m, ub)) = fl_.now(t) else { continue };
            let b = fl_.beat_no(t);
            let k = fl_.amp(t) * (1.0 - ss(0.3, 0.97, ub)) * ss(0.0, COL_UP, ub);
            if k <= 0.0 {
                continue;
            }
            // a few lights from the columns: every other lit tile, so the balls between them are lit
            let tiles = (0..fl_.n).flat_map(|j| (0..fl_.n).map(move |i| (i, j)));
            for (i, j) in tiles.filter(|&(i, j)| fl_.lit(m, i, j)).step_by(2).take(9) {
                let q = fl_.centre(i, j);
                let (_, edge) = fl_.tile_col(own, i, j, b);
                l.point(
                    scene::to_world(q[0], q[1], 1.0),
                    edge.map(|v| v / 255.0 * 0.55 * k),
                    1.6,
                );
            }
        }
    }

    pub(super) fn cols_glows(&self, f: &FrameCtx<'_>, fr: &mut Frame, t: f64) {
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        let own = self.lab.col;
        for fl_ in self.floors_live(t) {
            // the rise catches them: a burst where they stand
            for &(tr, hit, q) in &fl_.rises {
                let age = t - tr;
                if hit && (0.0..0.35).contains(&age) {
                    let g = scr(q, 0.6);
                    let b = fl_.beat_no(tr);
                    let (core, edge) = fl_.tile_col(own, 0, 0, b);
                    fr.glow(g.0, g.1, 46.0, edge, 0.55 * (1.0 - age / 0.35));
                    fr.glow(g.0, g.1, 18.0, core, 0.5 * (1.0 - age / 0.35));
                }
            }
        }
    }

    /// Whether the floor is on (its bell glows).
    pub(super) fn cols_running(&self, t: f64) -> bool {
        self.lab.floors.iter().any(|s| s.t0 <= t && t < s.t_last)
    }
}

/// The picture's shake for the light columns' events.
pub(super) fn shake(e: &Event) -> Option<f64> {
    if e.kind == "af_rise" {
        return Some(if e.i(4) == 1 { 0.7 } else { 0.18 });
    }
    if is_hit(e, "light column") {
        return Some(0.06);
    }
    None
}
