//! The water: a wave's cross-section ([`bf_core::surfing`]) swept along its crest, in solid colours with hard edges, the dark
//! eye of its barrel, and its foam, which is lumps with an outline and never a white slab.
//!
//! A wave is drawn as one thing: first on a sheet of its own, with its own depths, then its outline, then on the picture.

use bf_core::dmath;
use bf_core::surfing::{self, A, Cut, N, UP, Wave};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};

use super::ink::{INK, Mask, P2, Pen, W2, WHITE, px, rnd, ss};

/// From the darkest to the palest: under it, deep, its body, lit, thin with the light in it, a glint.
pub(super) const DEEP: V3 = [12.0, 62.0, 112.0];
pub(super) const BODY: V3 = [18.0, 112.0, 156.0];
pub(super) const MID: V3 = [34.0, 164.0, 184.0];
pub(super) const THIN: V3 = [120.0, 230.0, 200.0];
pub(super) const GLINT: V3 = [214.0, 252.0, 236.0];
pub(super) const FOAM: V3 = WHITE;
pub(super) const FOAM_D: V3 = [172.0, 212.0, 228.0];
/// How deep into its hollow the eye goes, and the least height a wave needs to have one (pixels).
const EYE: f64 = 34.0;
/// Ring units between two of its columns, and two streaks on its face.
const STEP: f64 = 0.075;
const STREAK: f64 = 0.27;

/// A picture of its own: colours and how near each is (0 is nothing there).
pub(super) struct Sheet {
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    col: Vec<V3>,
    near: Vec<f32>,
}

/// A corner of a facet: where on the picture, how near, and what it is a corner of.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dot {
    pub(super) s: P2,
    pub(super) near: f64,
    pub(super) u: f64,
    pub(super) v: f64,
}

impl Sheet {
    pub(super) fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Sheet {
        let ax = (x0.floor() as i64 - 3).clamp(-4, W as i64 + 4);
        let ay = (y0.floor() as i64 - 3).clamp(-4, H as i64 + 4);
        let bx = (x1.ceil() as i64 + 3).clamp(ax, W as i64 + 4);
        let by = (y1.ceil() as i64 + 3).clamp(ay, H as i64 + 4);
        let n = ((bx - ax) * (by - ay)) as usize;
        Sheet {
            x0: ax,
            y0: ay,
            w: bx - ax,
            h: by - ay,
            col: vec![[0.0; 3]; n],
            near: vec![0.0; n],
        }
    }

    fn at(&self, x: i64, y: i64) -> Option<usize> {
        let (u, v) = (x - self.x0, y - self.y0);
        (u >= 0 && v >= 0 && u < self.w && v < self.h).then(|| (v * self.w + u) as usize)
    }

    /// A triangle; `ink` says the colour at `(u, v)` and may leave a hole.
    pub(super) fn facet(&mut self, t: [Dot; 3], ink: &impl Fn(f64, f64, i64, i64) -> Option<V3>) {
        let [a, b, c] = t;
        let area = (b.s.0 - a.s.0) * (c.s.1 - a.s.1) - (b.s.1 - a.s.1) * (c.s.0 - a.s.0);
        if area.abs() < 1e-6 {
            return;
        }
        let lo = |f: fn(&Dot) -> f64| f(&a).min(f(&b)).min(f(&c));
        let hi = |f: fn(&Dot) -> f64| f(&a).max(f(&b)).max(f(&c));
        let (x0, x1) = (lo(|d| d.s.0), hi(|d| d.s.0));
        let (y0, y1) = (lo(|d| d.s.1), hi(|d| d.s.1));
        if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
            return;
        }
        let x_from = ((x0 - 0.5).floor() as i64).max(self.x0);
        let x_to = ((x1 + 0.5).ceil() as i64).min(self.x0 + self.w - 1);
        let y_from = ((y0 - 0.5).floor() as i64).max(self.y0);
        let y_to = ((y1 + 0.5).ceil() as i64).min(self.y0 + self.h - 1);
        for y in y_from..=y_to {
            for x in x_from..=x_to {
                let p = (x as f64 + 0.5, y as f64 + 0.5);
                let wb = ((p.0 - a.s.0) * (c.s.1 - a.s.1) - (p.1 - a.s.1) * (c.s.0 - a.s.0)) / area;
                let wc = ((b.s.0 - a.s.0) * (p.1 - a.s.1) - (b.s.1 - a.s.1) * (p.0 - a.s.0)) / area;
                let wa = 1.0 - wb - wc;
                // (a hair over its edge, so that no seam shows between two)
                if wa < -0.02 || wb < -0.02 || wc < -0.02 {
                    continue;
                }
                let near = (wa * a.near + wb * b.near + wc * c.near) as f32;
                let Some(i) = self.at(x, y) else { continue };
                if near <= self.near[i] {
                    continue;
                }
                let mixed = |f: fn(&Dot) -> f64| wa * f(&a) + wb * f(&b) + wc * f(&c);
                if let Some(col) = ink(mixed(|d| d.u), mixed(|d| d.v), x, y) {
                    self.near[i] = near;
                    self.col[i] = col;
                }
            }
        }
    }

    /// A dark line round everything on it, `n` pixels, and where something near stands before something at least `gap` further.
    pub(super) fn outline(&mut self, col: V3, n: usize, gap: f32) {
        for _ in 0..n {
            let was = self.near.clone();
            let w = self.w as usize;
            for y in 0..self.h as usize {
                for x in 0..w {
                    let i = y * w + x;
                    let mut top = 0.0f32;
                    for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                        let (u, v) = (x as i64 + dx, y as i64 + dy);
                        if u >= 0 && v >= 0 && u < self.w && v < self.h {
                            top = top.max(was[v as usize * w + u as usize]);
                        }
                    }
                    if top > 0.0 && (was[i] <= 0.0 || top - was[i] > gap) {
                        self.col[i] = col;
                        self.near[i] = top - 1e-4;
                    }
                }
            }
        }
    }

    pub(super) fn draw(&self, pen: &mut Pen<'_>, a: f64) {
        for v in 0..self.h {
            for u in 0..self.w {
                let i = (v * self.w + u) as usize;
                if self.near[i] > 0.0 {
                    pen.dot(self.x0 + u, self.y0 + v, self.col[i], a);
                }
            }
        }
    }
}

/// How near a point is, as a [`Sheet`] sorts: larger is nearer, never 0.
pub(super) fn near(cam: &Cam, q: W2, h: f64) -> f64 {
    200.0 - super::ink::deep(cam, q, h)
}

/// A column of a wave: where along the crest, its cross-section there, how far ahead of the curl.
struct Column {
    v: f64,
    cut: Cut,
    x: f64,
    dots: [[Dot; N]; 4],
}

/// The wave at `t`, as it is drawn: `calm` leaves out its lumps.
pub(super) fn wave(pen: &mut Pen<'_>, cam: &Cam, w: &Wave, t: f64, frame: i64) {
    if t < w.from() || t > w.until() || w.tall(t) < 2.0 {
        return;
    }
    let crest = w.crest(t);
    if crest < -A - 0.9 {
        return;
    }
    let (way, curl) = (w.way(), w.curl(t));
    let edge = A - 0.06;
    let n = (2.0 * edge / STEP).round() as usize;
    let columns: Vec<Column> = (0..=n)
        .map(|i| {
            let v = -edge + 2.0 * edge * i as f64 / n as f64;
            let cut = w.cut(t, v);
            let sec = surfing::section(cut.stage);
            let wide = surfing::width(cut.h);
            // (the crest is no ruler's edge)
            let sway = 0.06 * dmath::sin(2.1 * v + 0.7 * w.ta + 2.0 * t);
            let dots = std::array::from_fn(|p| {
                std::array::from_fn(|j| {
                    let (f, h) = sec[p][j];
                    let q = w.at((crest + sway + f * wide).clamp(-edge, edge), v);
                    let up = (h * cut.h).max(0.0) / UP;
                    Dot {
                        s: px(cam, q, up),
                        near: near(cam, q, up),
                        u: j as f64 / (N - 1) as f64,
                        v,
                    }
                })
            });
            Column {
                v,
                cut,
                x: (v - curl) * way,
                dots,
            }
        })
        .collect();
    let all = columns.iter().flat_map(|c| c.dots.iter().flatten());
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for d in all {
        (x0, y0) = (x0.min(d.s.0), y0.min(d.s.1));
        (x1, y1) = (x1.max(d.s.0), y1.max(d.s.1));
    }
    let mut sheet = Sheet::new(x0, y0, x1, y1);
    let tall = w.tall(t);
    for ab in columns.windows(2) {
        let (a, b) = (&ab[0], &ab[1]);
        if a.cut.h < 1.5 && b.cut.h < 1.5 {
            continue;
        }
        let (stage, x) = (0.5 * (a.cut.stage + b.cut.stage), 0.5 * (a.x + b.x));
        for part in 0..4 {
            let ink = |u: f64, v: f64, _: i64, _: i64| Some(shade(part, u, v, stage, x, tall, frame));
            for j in 0..N - 1 {
                let q = [
                    a.dots[part][j],
                    b.dots[part][j],
                    b.dots[part][j + 1],
                    a.dots[part][j + 1],
                ];
                sheet.facet([q[0], q[1], q[2]], &ink);
                sheet.facet([q[0], q[2], q[3]], &ink);
            }
        }
    }
    for c in [&columns[0], &columns[n]] {
        end(&mut sheet, c);
    }
    sheet.outline(INK, 1, 0.55);
    drawn(&mut sheet, cam, w, &columns, crest, frame);
    sheet.draw(pen, 1.0);
    let eye = columns
        .iter()
        .min_by(|a, b| a.x.abs().total_cmp(&b.x.abs()))
        .filter(|c| c.cut.h >= EYE && c.cut.stage > 1.6 && c.cut.stage < 2.4 && c.v.abs() < edge - 0.15);
    if let Some(c) = eye {
        barrel(pen, c);
    }
    let r = lumps(cam, w, t, crest, curl, frame);
    pile(pen, &r);
}

/// A wave's end at the ropes, cut through: what it is made of.
fn end(sheet: &mut Sheet, c: &Column) {
    if c.cut.h < 3.0 {
        return;
    }
    let foot = c.dots[3][N - 1];
    let heel = c.dots[0][0];
    let mid = Dot {
        s: (0.5 * (foot.s.0 + heel.s.0), 0.5 * (foot.s.1 + heel.s.1)),
        near: 0.5 * (foot.near + heel.near),
        u: 0.0,
        v: c.v,
    };
    let ink = |u: f64, _: f64, _: i64, _: i64| {
        Some(match u {
            u if u < 0.55 => DEEP,
            u if u < 0.9 => BODY,
            _ => THIN,
        })
    };
    let rim = c.dots[0]
        .iter()
        .chain(if c.cut.stage > 1.3 { &c.dots[3] } else { &c.dots[1] });
    let rim: Vec<Dot> = rim.chain(&c.dots[3]).map(|d| Dot { u: 1.0, ..*d }).collect();
    for ab in rim.windows(2) {
        sheet.facet([mid, ab[0], ab[1]], &ink);
    }
}

/// The water before its foot, drawn up into it in streaks.
fn drawn(sheet: &mut Sheet, cam: &Cam, w: &Wave, columns: &[Column], crest: f64, frame: i64) {
    let edge = A - 0.06;
    let strip = |c: &Column| {
        let k = ((c.cut.h - 8.0) / 24.0).clamp(0.0, 1.0) * (1.0 - ((c.cut.stage - 2.2) / 0.4).clamp(0.0, 1.0));
        let foot = crest + surfing::section(c.cut.stage)[3][N - 1].0 * surfing::width(c.cut.h);
        [-0.05, 0.42 * k].map(|f| {
            let q = w.at((foot + f).clamp(-edge, edge), c.v);
            Dot {
                s: px(cam, q, 0.0),
                near: near(cam, q, 0.0) - 0.05,
                u: f64::from(f > 0.0),
                v: c.v,
            }
        })
    };
    let ink = |u: f64, v: f64, _: i64, _: i64| {
        let n = (v / 0.11).floor();
        let long = 0.35 + 0.65 * rnd((n + 200.0) as u64, frame.div_euclid(5) as u64 % 7);
        (u < long).then_some(if n.rem_euclid(2.0) < 1.0 { FOAM } else { FOAM_D })
    };
    for ab in columns.windows(2) {
        let (a, b) = (strip(&ab[0]), strip(&ab[1]));
        sheet.facet([a[0], b[0], b[1]], &ink);
        sheet.facet([a[0], b[1], a[1]], &ink);
    }
}

/// The colour of a wave at one place: `part` of its cross-section, `u` along that part.
fn shade(part: usize, u: f64, v: f64, stage: f64, x: f64, tall: f64, frame: i64) -> V3 {
    // the streaks: water that is drawn up the face
    let line = (v / STREAK).rem_euclid(1.0) < 0.17;
    let climbs = |u: f64, by: f64| {
        let n = (v / STREAK).floor();
        let along = u * tall / 26.0 + by * frame as f64 / 26.0 + 0.37 * n;
        line && along.rem_euclid(1.0) < 0.72
    };
    match part {
        0 => match u {
            u if u < 0.08 => FOAM_D,
            u if u < 0.4 => DEEP,
            u if u < 0.8 => BODY,
            _ => MID,
        },
        1 if stage > 2.55 => {
            if u < 0.45 {
                MID
            } else {
                BODY
            }
        }
        1 if stage > 1.3 => {
            // the thrown lip: thin, with the light in it, white where it was torn off and where it comes down
            let ragged = 0.05 * dmath::sin(9.0 * v) + 0.04 * dmath::sin(23.0 * v + 0.6 * frame as f64);
            if u < 0.1 || u > 0.86 + ragged {
                FOAM
            } else if climbs(u, -1.0) {
                GLINT
            } else if u < 0.55 {
                THIN
            } else {
                MID
            }
        }
        1 | 2 if stage < 0.6 => THIN,
        1 => FOAM,
        2 if stage < 1.7 => DEEP,
        2 => INK,
        _ => {
            // the face, from its top to its foot
            let h = 1.0 - u;
            let band = match h {
                h if h < 0.1 => 0,
                h if h < 0.34 => 1,
                h if h < 0.6 => 2,
                h if h < 0.84 => 3,
                _ => 4,
            };
            let band = band + usize::from(band > 0 && climbs(h, -1.0));
            // in the hollow, where the lip takes the light
            let dark = usize::from(stage > 1.5 && x < 0.15) * 2;
            [INK, DEEP, BODY, MID, THIN, GLINT][band.saturating_sub(dark).min(5)]
        }
    }
}

/// The barrel, seen into: its hollow, black with a last light on the wall, and the edge of the lip round it.
fn barrel(pen: &mut Pen<'_>, c: &Column) {
    let hollow: Vec<P2> = c.dots[2].iter().chain(&c.dots[3]).map(|d| d.s).collect();
    pen.put(&Mask::poly(&hollow), INK);
    let wall: Vec<P2> = c.dots[3].iter().filter(|d| d.u < 0.8).map(|d| d.s).collect();
    pen.put(&Mask::line(&wall, 2.0), BODY);
    let lip: Vec<P2> = c.dots[1].iter().map(|d| d.s).collect();
    pen.put(&Mask::line(&lip, 7.0), INK);
    pen.put(&Mask::line(&lip, 5.0), FOAM);
}

/// A lump of foam: where on the picture, how big, how near.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lump {
    pub(super) c: P2,
    pub(super) r: f64,
}

/// The lumps of its broken water, row behind row.
fn lumps(cam: &Cam, w: &Wave, t: f64, crest: f64, curl: f64, frame: i64) -> Vec<Lump> {
    let way = w.way();
    let mut out = Vec::new();
    let edge = A - 0.12;
    let hop = frame.div_euclid(6);
    let n = (2.0 * edge / 0.24).floor() as i64;
    for i in 0..=n {
        let v = -edge + 0.24 * i as f64;
        let c = w.cut(t, v);
        let foam = ((c.stage - 2.3) / 0.5).clamp(0.0, 1.0);
        if foam <= 0.0 || c.h < 4.0 {
            continue;
        }
        let x = (v - curl) * way;
        let wide = surfing::width(c.h).max(0.62);
        // (it runs out from its far end)
        let old = (1.0 + (x + 1.7) * 0.05).clamp(0.55, 1.0);
        let rows = ((1.6 * wide + 0.6 * c.h / UP) / 0.2).ceil() as i64;
        for j in 0..=rows {
            let u = j as f64 / rows as f64;
            let seed = (i + 97 * j) as u64;
            let q = w.at(
                (crest + wide * (-0.5 + 1.6 * u) + 0.08 * (2.0 * rnd(seed, 3) - 1.0)).clamp(-edge, edge),
                (v + 0.07 * (2.0 * rnd(seed, 1) - 1.0)).clamp(-edge, edge),
            );
            let (rise, big) = (
                0.5 - 1.5 * (u - 0.36) * (u - 0.36) - 0.3 * u * u,
                7.4 - 5.0 * (u - 0.4) * (u - 0.4) - 1.6 * u,
            );
            let r = big * (0.74 + 0.3 * rnd(seed, 2)) * old * foam * (c.h / 14.0).clamp(0.5, 1.0);
            let jump = if (i + j + hop).rem_euclid(2) == 0 { 2.0 } else { 0.0 };
            let s = px(cam, q, rise.max(0.03) * c.h / UP);
            if r > 1.6 {
                out.push(Lump {
                    c: (s.0, s.1 - jump),
                    r,
                });
            }
        }
    }
    out
}

/// Lumps of foam, the furthest first: each row its outline, its shade, its light.
pub(super) fn pile(pen: &mut Pen<'_>, all: &[Lump]) {
    let mut all = all.to_vec();
    all.sort_by(|a, b| a.c.1.total_cmp(&b.c.1));
    // (rows of the picture, eight pixels each: what is lower lies in front)
    let mut at = 0;
    while at < all.len() {
        let until = all[at].c.1 + 7.0;
        let end = all.partition_point(|l| l.c.1 < until).max(at + 1);
        for l in &all[at..end] {
            pen.put(&Mask::ell(l.c, l.r + 1.0, 0.86 * l.r + 1.0, 0.0), INK);
        }
        for l in &all[at..end] {
            pen.put(&Mask::ell(l.c, l.r, 0.86 * l.r, 0.0), FOAM_D);
        }
        for l in &all[at..end] {
            let r = l.r - 1.4;
            pen.put(&Mask::ell((l.c.0 - 0.7, l.c.1 - 1.3), r, 0.86 * r, 0.0), FOAM);
        }
        at = end;
    }
}

// ------------------------------------------------------------------ splashes, wet floor

/// A crown of water thrown up at `c`, `age` seconds ago: `k` times as large as the smallest; the half of it before what it is
/// thrown up round (`front`), low, or the tall one behind.
pub(super) fn crown(pen: &mut Pen<'_>, c: P2, age: f64, k: f64, seed: u64, front: bool) {
    let life = 0.36 + 0.1 * k;
    if !(0.0..life).contains(&age) {
        return;
    }
    let u = age / life;
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    let (rx, ry) = (k * (17.0 + 21.0 * out), k * (7.0 + 9.0 * out));
    let rise = 4.0 * (0.14 + 0.86 * u) * (1.0 - u);
    let high = k * rise * if front { 13.0 } else { 30.0 };
    let (a0, a1) = if front {
        (0.0, dmath::PI)
    } else {
        (dmath::PI, dmath::TAU)
    };
    // round fingers, each with a bead that leaves it
    const FINGERS: i32 = 7;
    let finger = |i: i32| 0.6 + 0.6 * rnd(seed + i as u64, 3 + u64::from(front));
    let at = |g: f64, h: f64| {
        (
            c.0 + rx * (1.0 + 0.007 * h) * dmath::cos(g),
            c.1 + ry * dmath::sin(g) - h,
        )
    };
    let n = 8 * FINGERS;
    let mut pts: Vec<P2> = (0..=n)
        .map(|i| {
            let x = f64::from(i) / 8.0;
            let j = (x.floor() as i32).min(FINGERS - 1);
            let bump = dmath::sin(dmath::PI * (x - f64::from(j)));
            let h = high * (0.34 + 0.66 * finger(j) * bump * bump);
            at(a0 + (a1 - a0) * x / f64::from(FINGERS), h)
        })
        .collect();
    pts.extend((0..=n).rev().map(|i| {
        let q = at(a0 + (a1 - a0) * f64::from(i) / f64::from(n), 0.0);
        (c.0 + 0.9 * (q.0 - c.0), c.1 + 0.9 * (q.1 - c.1))
    }));
    let m = Mask::poly(&pts);
    if front {
        pen.obj(&m, FOAM, Some(FOAM_D), (0, -3), 1);
    } else {
        pen.obj(&m, THIN, Some(MID), (0, -5), 1);
        pen.put(&m.rim(0, 3), FOAM);
    }
    for j in 0..FINGERS {
        let g = a0 + (a1 - a0) * (f64::from(j) + 0.5) / f64::from(FINGERS);
        let off = high * (0.34 + 0.66 * finger(j)) + k * 17.0 * ss(0.15, 0.9, u);
        let r = k.sqrt() * (3.1 - 1.7 * u) * (0.7 + 0.5 * rnd(seed + j as u64, 9));
        let q = at(g, off);
        pen.obj(&Mask::ell(q, r, r, 0.0), FOAM, None, (0, 0), 1);
    }
    if !front {
        return;
    }
    // drops that fly wide
    for i in 0..(8.0 * k) as u64 {
        let s = seed + 31 * i;
        let g = rnd(s, 1) * dmath::TAU;
        let v = 40.0 + 40.0 * rnd(s, 2);
        let q = (
            c.0 + dmath::cos(g) * k * v * u * 1.25,
            c.1 + dmath::sin(g) * k * v * 0.5 * u - k * (58.0 + 50.0 * rnd(s, 4)) * u + k * 110.0 * u * u,
        );
        let r = (1.5 + 1.7 * rnd(s, 5)) * (1.0 - 0.5 * u) * k.sqrt();
        pen.obj(
            &Mask::ell(q, r, r, 0.0),
            if i % 3 == 0 { THIN } else { FOAM },
            None,
            (0, 0),
            1,
        );
    }
}

/// A collar of foam round something that floats, `r` pixels: the half before it (`front`) or behind.
pub(super) fn collar(pen: &mut Pen<'_>, c: P2, r: f64, front: bool, t: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    let all: Vec<Lump> = (0..7)
        .map(|i| {
            let g = dmath::PI * (f64::from(i) + 0.5) / 7.0 + if front { 0.0 } else { dmath::PI };
            let hop = 1.6 * dmath::sin(11.0 * t + 2.1 * f64::from(i));
            Lump {
                c: (c.0 + r * dmath::cos(g), c.1 + 0.42 * r * dmath::sin(g) - hop),
                r: (4.0 + 2.2 * rnd(i as u64 + 40, 2)) * k,
            }
        })
        .collect();
    pile(pen, &all);
}

/// The wet floor a wave leaves behind: a thin sheet that runs back to the rope it came from, with a line of foam before it.
pub(super) fn sheet(pen: &mut Pen<'_>, cam: &Cam, w: &Wave, t: f64) {
    let b = w.b(t);
    let last = w.kind.blow();
    let gone = ((b - last - 0.9) / 2.0).clamp(0.0, 1.0);
    if b < -0.4 || gone >= 1.0 {
        return;
    }
    let edge = A - 0.08;
    let crest = w.crest(t).clamp(-edge, edge);
    // (its lower end follows the wave, then runs back up)
    let low = if gone > 0.0 {
        edge + (-edge - edge) * gone * gone
    } else {
        crest - 0.2
    };
    let high = -edge;
    if low <= high + 0.05 {
        return;
    }
    let wavy = |v: f64| 0.13 * dmath::sin(3.1 * v + 5.0 * t) + 0.07 * dmath::sin(7.7 * v - 3.0 * t);
    let n = 24;
    let vs = (0..=n).map(|i| -edge + 2.0 * edge * f64::from(i) / f64::from(n));
    let front: Vec<P2> = vs
        .clone()
        .map(|v| px(cam, w.at((low + wavy(v)).clamp(-edge, edge), v), 0.0))
        .collect();
    let mut all = front.clone();
    all.push(px(cam, w.at(high, edge), 0.0));
    all.push(px(cam, w.at(high, -edge), 0.0));
    let a = 1.0 - 0.6 * gone;
    pen.glaze(&Mask::poly(&all), BODY, 0.42 * a);
    if gone > 0.0 {
        pen.put(&Mask::line(&front, 3.4), FOAM_D);
        pen.put(&Mask::line(&front, 2.0), FOAM);
    }
    // glints that slide with it
    for i in 0..7u64 {
        let v = -edge + 2.0 * edge * rnd(i, 71 + w.ta.to_bits() % 97);
        let at = (rnd(i, 5) + 0.6 * (t * 0.7)).rem_euclid(1.0);
        let q = low + (high - low) * at;
        let c = px(cam, w.at(q, v), 0.0);
        pen.glaze(&Mask::ell(c, 9.0, 1.5, 0.0), GLINT, 0.6 * a);
    }
}
