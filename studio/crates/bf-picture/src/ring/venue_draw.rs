//! How an arena ([`super::venue`]) draws: its lights, the stands and the crowd, the barrier, the ropes, the glows
//! and the air over the picture.
#![allow(clippy::needless_range_loop)]

use bf_core::dmath;
use bf_core::py::{self, py_max};

use super::PictureCtx;
use super::state::BallState;
use super::venue::{Kind, Venue, add, fbm, h2, mix, sc, smooth, vnoise};
use crate::bold::opening::{OpeningFx, SignDeco, SignLook};
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::img::Img;
use crate::lighting::{Lights, shade};
use crate::np;
use crate::pil;
use crate::raster::Frame;
use crate::scene::{self, FLOOR_Y, ROPE_Y, to_world};
use crate::v3;

fn ink(col: V3) -> [u8; 3] {
    [
        np::clip(col[0], 0.0, 255.0) as u8,
        np::clip(col[1], 0.0, 255.0) as u8,
        np::clip(col[2], 0.0, 255.0) as u8,
    ]
}

/// Adds a soft round light to a picture.
pub fn add_soft(img: &mut Img<f64>, x: f64, y: f64, r: f64, col: V3, k: f64) {
    if r <= 0.0 || k <= 0.0 {
        return;
    }
    let (x0, x1) = (
        (x - r).floor().max(0.0) as i64,
        (x + r).ceil().min(W as f64 - 1.0) as i64,
    );
    let (y0, y1) = (
        (y - r).floor().max(0.0) as i64,
        (y + r).ceil().min(H as f64 - 1.0) as i64,
    );
    for py_ in y0..=y1 {
        for px in x0..=x1 {
            let d = (dmath::pow(px as f64 - x, 2.0) + dmath::pow(py_ as f64 - y, 2.0)).sqrt() / r;
            if d >= 1.0 {
                continue;
            }
            let w = (1.0 - d) * (1.0 - d) * k;
            let p = img.px_mut(px as usize, py_ as usize);
            for c in 0..3 {
                p[c] += col[c] * w;
            }
        }
    }
}

/// Mixes a hard disc into a picture.
pub fn put_disc(img: &mut Img<f64>, x: f64, y: f64, r: f64, col: V3, a: f64) {
    let (x0, x1) = (
        (x - r).floor().max(0.0) as i64,
        (x + r).ceil().min(W as f64 - 1.0) as i64,
    );
    let (y0, y1) = (
        (y - r).floor().max(0.0) as i64,
        (y + r).ceil().min(H as f64 - 1.0) as i64,
    );
    for py_ in y0..=y1 {
        for px in x0..=x1 {
            let d = (dmath::pow(px as f64 + 0.5 - x, 2.0) + dmath::pow(py_ as f64 + 0.5 - y, 2.0)).sqrt();
            if d > r {
                continue;
            }
            let p = img.px_mut(px as usize, py_ as usize);
            for c in 0..3 {
                p[c] += (col[c] - p[c]) * a;
            }
        }
    }
}

fn mask_of(polys: &[Vec<(f64, f64)>], lines: &[(Vec<(f64, f64)>, u32)]) -> Img<u8> {
    let mut m: Img<u8> = Img::new(W, H, 1);
    for p in polys {
        if p.len() >= 3 {
            pil::polygon(&mut m, p, &[255]);
        }
    }
    for (p, w) in lines {
        if p.len() >= 2 {
            pil::line(&mut m, p, &[255], *w);
        }
    }
    m
}

/// Adds light inside polygons, falling off along the polygon with `fall(x, y)`.
pub fn add_poly(img: &mut Img<f64>, pts: &[(f64, f64)], col: V3, k: f64, fall: &dyn Fn(f64, f64) -> f64) {
    let m = mask_of(&[pts.to_vec()], &[]);
    for (i, &b) in m.data.iter().enumerate() {
        if b == 0 {
            continue;
        }
        let (x, y) = ((i % W) as f64, (i / W) as f64);
        let w = k * fall(x, y);
        for c in 0..3 {
            img.data[i * 3 + c] += col[c] * w;
        }
    }
}

/// Mixes a colour into a picture inside polygons and lines.
pub fn blend(img: &mut Img<f64>, polys: &[Vec<(f64, f64)>], lines: &[(Vec<(f64, f64)>, u32)], col: V3, a: f64) {
    let m = mask_of(polys, lines);
    for (i, &b) in m.data.iter().enumerate() {
        if b == 0 {
            continue;
        }
        for c in 0..3 {
            let v = &mut img.data[i * 3 + c];
            *v += (col[c] - *v) * a;
        }
    }
}

/// Adds light along lines.
pub fn add_lines(img: &mut Img<f64>, lines: &[(Vec<(f64, f64)>, u32)], col: V3, k: f64) {
    let m = mask_of(&[], lines);
    for (i, &b) in m.data.iter().enumerate() {
        if b != 0 {
            for c in 0..3 {
                img.data[i * 3 + c] += col[c] * k;
            }
        }
    }
}

/// Flame colour along a flame, 0 at the root (white-hot) to 1 at the tip (deep red).
fn flame_col(u: f64) -> V3 {
    let stops = [
        [255.0, 250.0, 220.0],
        [255.0, 210.0, 90.0],
        [250.0, 130.0, 30.0],
        [190.0, 40.0, 20.0],
    ];
    let s = (u.clamp(0.0, 0.999)) * 3.0;
    let i = s.floor() as usize;
    mix(stops[i], stops[i + 1], s - i as f64)
}

enum Item {
    Stand(usize, V3),
    Person(usize),
    Board(usize),
    Table(usize),
}

/// A requester's sign as the crowd pass meets its holder: the name, the head on the picture, its radius, the
/// holder's colour, the crowd's light on them and the board's look.
type HeldSign<'a> = (&'a str, (f64, f64), f64, V3, V3, SignLook);

impl PictureCtx {
    fn ven(&self) -> &Venue {
        self.venue.as_ref().expect("an arena")
    }

    /// Times of the moments the arena reacts to: abilities (and whose), heavy hits, the K.O.
    pub(super) fn venue_moments(&self, t: f64, window: f64) -> Vec<(f64, usize, f64)> {
        let mut out = Vec::new();
        for e in &self.rec.events {
            if e.kind == "ability" && e.t <= t && e.t > t - window {
                out.push((e.t, super::owner(e).unwrap_or(0), 1.0));
            }
        }
        for p in &self.bold_fx.pops {
            if p.size == crate::bold::HitSize::Heavy && p.t <= t && p.t > t - window {
                out.push((p.t, p.att, 0.6));
            }
        }
        if self.t_ko <= t && self.t_ko > t - window * 1.6 {
            out.push((self.t_ko, self.win, 1.6));
        }
        out
    }

    /// The arena's lights.
    pub(super) fn venue_lights(&self, l: &mut Lights, t: f64) {
        let v = self.ven();
        l.amb = v.pal.amb;
        l.sky = v.pal.sky;
        if let Some(k) = l.keys.iter_mut().find(|k| k.0 == "spot") {
            k.2 = v.pal.spot;
        }
        for p in l.points.iter_mut().take(2) {
            p.1 = sc(p.1, v.pal.lights_k);
        }
        let flick = |ph: f64| 0.85 + 0.15 * vnoise(t * 9.0 + ph * 17.0, ph * 3.0);
        match v.kind {
            Kind::Jazz | Kind::Barn => {
                for c in 0..4 {
                    let top = v.post_top(c);
                    l.point(top, sc([1.0, 0.72, 0.4], 0.55 * flick(c as f64)), 2.2);
                }
            }
            Kind::Colosseum => {
                for c in 0..4 {
                    let top = v.post_top(c);
                    l.point(top, sc([1.0, 0.6, 0.25], 0.5 * flick(c as f64)), 2.4);
                }
                l.key("sun", [-0.7, 0.55, -0.45], [0.62, 0.48, 0.30]);
            }
            Kind::Cathedral => {
                for c in 0..4 {
                    let top = v.post_top(c);
                    l.point(top, sc([1.0, 0.8, 0.5], 0.4 * flick(c as f64)), 2.0);
                }
            }
            Kind::Cage => {
                for (j, b) in self.cage_bulbs(t).iter().enumerate() {
                    let fl = self.cage_flicker(t, j);
                    l.point(*b, sc([1.0, 0.86, 0.6], 0.75 * fl), 2.8);
                }
            }
            Kind::Rock => {
                for c in [0usize, 1] {
                    let top = v.post_top(c);
                    let pulse = 1.0 + 0.4 * self.show.grid.beat_pulse(t, 0.15, 0.1);
                    l.point(top, sc(self.light_rgb[c], 0.5 * pulse), 2.6);
                }
            }
            _ => {}
        }
    }

    /// What the canvas gives off by itself (on top of the light it reflects).
    pub(super) fn venue_canvas_add(&self, sx: f64, sz: f64, t: f64, alb: V3, fs: &[BallState; 2]) -> V3 {
        let v = self.ven();
        let g = &self.show.grid;
        match v.kind {
            Kind::Neon => {
                let m = sx.abs().max(sz.abs());
                if m > scene::A {
                    let k = if m > scene::AP - 0.08 { 0.9 } else { 0.0 };
                    return sc([255.0, 80.0, 220.0], k);
                }
                let ts = 0.75;
                let (u, w) = ((sx + scene::A) / ts, (sz + scene::A) / ts);
                let (iu, iw) = (u.floor(), w.floor());
                let (fu, fw) = (u - iu, w - iw);
                let line = fu < 0.05 || fw < 0.05;
                let beat = (t / g.beat).floor() as i64;
                let pulse = dmath::exp(-(py::fmod_py(t, g.beat)) / 0.25);
                let mut out = [0.0; 3];
                // random tiles on the beat
                if h2(iu as i64 * 31 + iw as i64, beat) > 0.86 && !line {
                    let c = if h2(iu as i64, iw as i64 + beat) > 0.5 {
                        [255.0, 60.0, 200.0]
                    } else {
                        [60.0, 220.0, 255.0]
                    };
                    out = add(out, sc(c, 0.30 * pulse));
                }
                // the tiles under the balls light in their colour
                for (k, st) in fs.iter().enumerate() {
                    if !st.vis {
                        continue;
                    }
                    let (bu, bw) = (((st.p[0] + scene::A) / ts).floor(), ((st.p[1] + scene::A) / ts).floor());
                    let d = ((bu - iu).abs()).max((bw - iw).abs());
                    if d <= 1.0 && !line {
                        let kk = if d == 0.0 { 0.55 } else { 0.16 };
                        out = add(out, sc(self.col[k], kk));
                    }
                }
                if line {
                    let wave = 0.5 + 0.5 * dmath::sin((sx - sz) * 1.2 - t * 3.0);
                    out = add(
                        out,
                        sc(
                            mix([60.0, 220.0, 255.0], [255.0, 60.0, 200.0], wave),
                            0.28 + 0.25 * pulse,
                        ),
                    );
                }
                out
            }
            Kind::Cathedral => {
                // the rose window's light drifts over the stones
                let (x, z) = super::venue::wxz(sx, sz);
                let (cx, cz) = (
                    x + 1.2 + 0.4 * dmath::sin(t * 0.13),
                    z - 0.6 + 0.3 * dmath::cos(t * 0.11),
                );
                let r = (cx * cx + cz * cz).sqrt();
                if r > 2.4 {
                    return [0.0; 3];
                }
                let ang = dmath::atan2(cz, cx);
                let seg = ((ang + dmath::PI) / (2.0 * dmath::PI) * 12.0).floor() as usize;
                let lead = ((ang + dmath::PI) / (2.0 * dmath::PI) * 12.0).rem_euclid(1.0) < 0.08
                    || (r - 1.2).abs() < 0.06
                    || (r - 0.5).abs() < 0.05;
                if lead {
                    return [0.0; 3];
                }
                let glass = [
                    [200.0, 40.0, 50.0],
                    [40.0, 70.0, 200.0],
                    [230.0, 180.0, 50.0],
                    [40.0, 150.0, 90.0],
                    [150.0, 60.0, 170.0],
                ];
                let gc = if r < 0.5 {
                    [240.0, 200.0, 80.0]
                } else {
                    glass[(seg + (r > 1.2) as usize * 2) % 5]
                };
                let k = 0.75 * (1.0 - smooth(1.8, 2.4, r));
                std::array::from_fn(|c| alb[c] / 255.0 * gc[c] * k)
            }
            Kind::Rink => {
                // frost glints
                let (u, w) = ((sx * 9.0).floor() as i64, (sz * 9.0).floor() as i64);
                let tw = h2(u, w);
                if tw > 0.985 {
                    let s = dmath::pow(dmath::sin(t * 3.0 + tw * 100.0) * 0.5 + 0.5, 6.0);
                    return sc([255.0, 255.0, 255.0], 0.5 * s);
                }
                [0.0; 3]
            }
            Kind::Lights => {
                // the stadium lights' second spot: an even white wash
                sc(alb, 0.12)
            }
            _ => [0.0; 3],
        }
    }

    /// The cage's bare bulbs, swinging after heavy blows.
    fn cage_bulbs(&self, t: f64) -> Vec<V3> {
        let mut swing = 0.0;
        for p in &self.bold_fx.pops {
            if p.t <= t && t - p.t < 4.0 {
                let dt = t - p.t;
                let k = if p.size == crate::bold::HitSize::Heavy {
                    0.5
                } else {
                    0.12
                };
                swing += k * dmath::exp(-dt / 1.3) * dmath::sin(2.0 * dmath::PI * 0.9 * dt);
            }
        }
        let swing = swing.clamp(-0.7, 0.7);
        [(-2.4, -2.8), (2.4, -2.8), (0.0, -4.2)]
            .iter()
            .enumerate()
            .map(|(j, &(x, z))| [x + swing * (1.0 - 0.3 * j as f64), 2.2, z + 0.2 * swing])
            .collect()
    }

    fn cage_flicker(&self, t: f64, j: usize) -> f64 {
        let mut k = 1.0;
        for p in &self.bold_fx.pops {
            if p.size == crate::bold::HitSize::Heavy && p.t <= t && t - p.t < 0.35 {
                let f = ((t - p.t) * 30.0) as i64 + j as i64;
                if f % 3 == 0 {
                    k = 0.25;
                }
            }
        }
        k * (0.94 + 0.06 * vnoise(t * 20.0, j as f64 * 5.0))
    }

    /// The ropes of side `s` in a trial arena. `true` when drawn.
    pub(super) fn venue_rope_side(&self, fr: &mut Frame, cam: &Cam, l: &Lights, t: f64, s: usize) -> bool {
        let v = self.ven();
        if v.kind == Kind::Cage {
            self.cage_fence(fr, cam, l, t, s);
            return true;
        }
        let up = [0.0, 1.0, 0.3];
        let nrm = v3::div(up, v3::norm(up));
        for (j, &y) in ROPE_Y.iter().enumerate() {
            let pts = self.rope_points(s, y, t, 15);
            let side = self.col[if s == 0 || s == 3 { 0 } else { 1 }];
            // MR1: the Main Event's ropes in each fighter's colour on their half, the middle one lighter
            let base = if v.main() {
                if j == 1 {
                    mix(side, [255.0; 3], 0.3)
                } else {
                    side.map(|c| c * 0.92)
                }
            } else if j == 1 && v.pal.rope_mid_fighter {
                side.map(|c| c * 0.92)
            } else {
                v.pal.rope[j]
            };
            let c = if v.pal.rope_emit {
                mix(base, [255.0, 255.0, 255.0], 0.25)
            } else {
                shade(l, &[nrm], &[v3::mean(&pts)], &[base], None, 0.5, 0.0, 5.0)[0]
            };
            let w = match v.kind {
                Kind::Hall | Kind::Jazz | Kind::Cathedral if j != 1 => 2,
                Kind::Barn => 3,
                Kind::Rock if j != 1 => 2,
                _ => v.pal.rope_w,
            };
            fr.line(cam, &pts, c, w);
            if v.kind == Kind::Barn {
                // twisted fibres
                let dark = sc(c, 0.7);
                let sp = cam.wp(&pts);
                for k in 0..sp.len() - 1 {
                    let (a, b) = (sp[k], sp[k + 1]);
                    for q in 0..3 {
                        let u = (q as f64 + 0.5) / 3.0;
                        let p = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                        pil::point(&mut fr.pil, &[p], &ink(dark));
                    }
                }
            }
        }
        true
    }

    /// The cage: chain-link fence panels with a padded top rail in the side's colour.
    fn cage_fence(&self, fr: &mut Frame, cam: &Cam, l: &Lights, t: f64, s: usize) {
        let hs = [0.05, 0.4, 0.8, 1.2, 1.6];
        let rows: Vec<Vec<V3>> = hs.iter().map(|&y| self.rope_points(s, y, t, 15)).collect();
        let at = |u: f64, h: f64| -> V3 {
            let fu = u.clamp(0.0, 1.0) * 14.0;
            let i = (fu.floor() as usize).min(13);
            let a = fu - i as f64;
            let fh = (h / 1.6).clamp(0.0, 1.0) * 4.0;
            let j = (fh.floor() as usize).min(3);
            let b = fh - j as f64;
            let p = |r: usize| v3::add(v3::scale(rows[r][i], 1.0 - a), v3::scale(rows[r][i + 1], a));
            v3::add(v3::scale(p(j), 1.0 - b), v3::scale(p(j + 1), b))
        };
        let nrm = v3::div([0.0, 1.0, 0.3], v3::norm([0.0, 1.0, 0.3]));
        let mesh = shade(
            l,
            &[nrm],
            &[at(0.5, 0.8)],
            &[[150.0, 154.0, 160.0]],
            None,
            0.5,
            0.0,
            5.0,
        )[0];
        let mesh = sc(mesh, 0.85);
        let len = 2.0 * scene::POST;
        let step = 0.32;
        let n = (len / step).ceil() as i64;
        for k in -6..n + 6 {
            for dir in [1.0, -1.0] {
                let u0 = k as f64 * step / len;
                let pts: Vec<V3> = (0..=8)
                    .map(|q| {
                        let h = 1.6 * q as f64 / 8.0;
                        (u0 + dir * h / len, h)
                    })
                    .filter(|&(u, _)| (0.0..=1.0).contains(&u))
                    .map(|(u, h)| at(u, h))
                    .collect();
                if pts.len() >= 2 {
                    fr.line(cam, &pts, mesh, 1);
                }
            }
        }
        let side = self.col[if s == 0 || s == 3 { 0 } else { 1 }];
        let rail = shade(l, &[nrm], &[at(0.5, 1.6)], &[side], None, 0.5, 0.0, 5.0)[0];
        let top: Vec<V3> = (0..=14).map(|q| at(q as f64 / 14.0, 1.6)).collect();
        fr.line(cam, &top, rail, 3);
        let bot: Vec<V3> = (0..=14).map(|q| at(q as f64 / 14.0, 0.05)).collect();
        fr.line(cam, &bot, [90.0, 92.0, 98.0], 2);
    }

    /// The glows of a trial arena's lamps, candles and flames.
    pub(super) fn venue_glows(&self, fr: &mut Frame, cam: &Cam, t: f64) {
        let v = self.ven();
        let flick = |ph: f64| 0.8 + 0.2 * vnoise(t * 11.0 + ph * 13.0, ph * 7.0);
        match v.kind {
            Kind::Jazz => {
                for c in 0..4 {
                    let s = cam.wp(&[v.post_top(c)])[0];
                    fr.glow(s.0, s.1, 22.0, [255.0, 200.0, 130.0], 0.55);
                    fr.glow(s.0, s.1, 6.0, [255.0, 250.0, 230.0], 0.9);
                }
                for (j, p) in v.props.iter().enumerate() {
                    let s = cam.wp(&[[p.p[0], p.p[1] + 0.2, p.p[2]]])[0];
                    fr.glow(s.0, s.1, 9.0, [255.0, 170.0, 90.0], 0.45 * flick(j as f64));
                }
            }
            Kind::Barn => {
                for c in 0..4 {
                    let s = cam.wp(&[v.post_top(c)])[0];
                    fr.glow(s.0, s.1, 26.0, [255.0, 180.0, 90.0], 0.5 * flick(c as f64));
                    fr.glow(s.0, s.1, 5.0, [255.0, 240.0, 200.0], 0.9);
                }
            }
            Kind::Colosseum | Kind::Cathedral => {
                for c in 0..4 {
                    let s = cam.wp(&[v.post_top(c)])[0];
                    let (r, k) = if v.kind == Kind::Colosseum {
                        (26.0, 0.55)
                    } else {
                        (16.0, 0.4)
                    };
                    fr.glow(s.0, s.1 - 4.0, r, [255.0, 170.0, 80.0], k * flick(c as f64));
                }
            }
            Kind::Rock => {
                for c in 0..4 {
                    let s = cam.wp(&[v.post_top(c)])[0];
                    let col = if c < 2 { self.col[c] } else { [255.0, 240.0, 220.0] };
                    let pulse = 0.5 + 0.5 * self.show.grid.beat_pulse(t, 0.15, 0.1);
                    fr.glow(s.0, s.1, 14.0, mix(col, [255.0; 3], 0.3), 0.6 * pulse);
                }
            }
            Kind::Neon => {
                for c in 0..4 {
                    let s = cam.wp(&[v.post_top(c)])[0];
                    let col = if c < 2 { self.col[c] } else { [255.0, 120.0, 230.0] };
                    fr.glow(s.0, s.1, 14.0, mix(col, [255.0; 3], 0.3), 0.7);
                }
            }
            Kind::Cage => {
                for (j, b) in self.cage_bulbs(t).iter().enumerate() {
                    let s = cam.wp(&[*b])[0];
                    let k = self.cage_flicker(t, j);
                    fr.glow(s.0, s.1, 30.0, [255.0, 210.0, 140.0], 0.6 * k);
                    fr.glow(s.0, s.1, 6.0, [255.0, 250.0, 230.0], 1.0 * k);
                }
            }
            _ => {}
        }
    }

    /// The arena pass of a trial arena: stands, barrier, props and the crowd, far to near.
    pub(super) fn venue_arena(&self, fr: &mut Frame, cam: &Cam, l: &Lights, t: f64, fs: &[BallState; 2]) {
        let v = self.ven();
        let g = &self.show.grid;
        let dl = &self.lists;
        let wk = self.win_k(t);
        let afx = &self.arena_fx;
        let fin = afx.fin(t);
        let balls: [Option<[f64; 2]>; 2] = std::array::from_fn(|k| (afx.on && fs[k].vis).then_some(fs[k].p));
        // (opt-in crowd_laugh, as the original arena) the largest of the looks' laughs: VIOLA JOKE
        let lk = self
            .looks
            .iter()
            .enumerate()
            .filter(|(k, _)| !self.fx_muted[*k])
            .filter_map(|(_, look)| look.crowd_laugh(self, t))
            .fold(0.0, py_max);
        let bow = self.crowd_bow(t);
        // the crowd's flashbulbs (as the original arena): on the hits the looks list, every ability and the K.O.
        let recent: Vec<f64> = self
            .flash_t
            .iter()
            .copied()
            .filter(|&ft| ft <= t && ft > t - 0.1)
            .collect();
        let nflash = recent.len() as i64;
        let mut items: Vec<(f64, Item)> = Vec::new();
        let facing = |n: &[V3], c: &[V3]| -> Vec<usize> {
            (0..n.len())
                .filter(|&j| v3::dot(n[j], v3::sub(cam.pos, c[j])) > 0.0)
                .collect()
        };
        let idx = facing(&dl.stand_n, &dl.stand_c);
        let nrm: Vec<V3> = idx.iter().map(|&j| dl.stand_n[j]).collect();
        let ctr: Vec<V3> = idx.iter().map(|&j| dl.stand_c[j]).collect();
        let alb: Vec<V3> = idx.iter().map(|&j| self.scene.stands[j].col).collect();
        let cols = shade(l, &nrm, &ctr, &alb, None, 0.2, 0.0, 5.0);
        let dim = match v.kind {
            Kind::Colosseum => 0.95,
            Kind::Lights => 0.8,
            Kind::Fiesta | Kind::Barn => 0.7,
            _ => 0.6,
        };
        for ((&j, c), d) in idx.iter().zip(&cols).zip(cam.depth(&ctr)) {
            items.push((d, Item::Stand(j, c.map(|x| x * dim))));
        }
        let bidx = facing(&dl.bar_n, &dl.bar_c);
        let bctr: Vec<V3> = bidx.iter().map(|&j| dl.bar_c[j]).collect();
        for (&j, d) in bidx.iter().zip(cam.depth(&bctr)) {
            items.push((d, Item::Board(j)));
        }
        let tctr: Vec<V3> = v.props.iter().map(|p| p.p).collect();
        for (j, d) in cam.depth(&tctr).into_iter().enumerate() {
            items.push((d - 0.05, Item::Table(j)));
        }
        let crowd = &self.scene.crowd;
        let heads: Vec<V3> = crowd.iter().map(|q| [q.p[0], q.p[1] + 0.55 * q.ht, q.p[2]]).collect();
        let tint = self.fx.fl.tint(&heads, self.fx_clock(t), 1.0);
        let dh = cam.depth(&heads);
        let sp = cam.wp(&heads);
        for (j, &d) in dh.iter().enumerate() {
            items.push((d - 0.3, Item::Person(j)));
        }
        items.sort_by(|a, b| (-a.0 + 0.0).total_cmp(&(-b.0 + 0.0)));
        let beat = np::f64_to_i64(t / g.beat);
        let ph_b = py::fmod_py(t, g.beat);
        let on_b = ph_b < 0.12 || ph_b > g.beat - 0.04;
        let beat_j = beat + i64::from(ph_b > g.beat - 0.04);
        let spill = v.pal.spill + 0.28 * py_max(wk, 0.6 * fin);
        let moments = self.venue_moments(t, 1.2);
        let hype = moments
            .iter()
            .map(|m| m.2 * (1.0 - (t - m.0) / 1.2))
            .fold(0.0, f64::max);
        let in_show = g.t_fight - 2.0 <= t;
        // the board's scrolling text (AR1)
        let led_text = self.main_led_text(t);
        let scroll = (t * 9.0).floor() as i64;
        let mut flashes: Vec<(f64, f64)> = Vec::new();
        // (the opening's hooks) the requesters' signs, drawn once the whole crowd is down
        let mut signs: Vec<HeldSign<'_>> = Vec::new();
        let sign_on = self.sign_from() <= t && t < g.t_glide;
        for (_, item) in &items {
            match *item {
                Item::Stand(j, c) => {
                    fr.poly(cam, &self.scene.stands[j].q, c, true);
                }
                Item::Table(j) => {
                    let p = v.props[j];
                    let ring: Vec<V3> = (0..10)
                        .map(|k| {
                            let a = 2.0 * dmath::PI * k as f64 / 10.0;
                            [
                                p.p[0] + p.r * dmath::cos(a),
                                p.p[1] + 0.32,
                                p.p[2] + p.r * dmath::sin(a),
                            ]
                        })
                        .collect();
                    let lit = 0.75 + 0.25 * vnoise(t * 8.0, p.ph * 30.0);
                    fr.poly(cam, &ring, sc([214.0, 204.0, 190.0], 0.7 * lit), true);
                    let s = cam.wp(&[[p.p[0], p.p[1] + 0.34, p.p[2]]])[0];
                    pil::rectangle(
                        &mut fr.pil,
                        (s.0 - 0.5, s.1 - 2.0, s.0 + 0.5, s.1),
                        Some(&[240, 230, 210]),
                        None,
                    );
                    pil::point(&mut fr.pil, &[(s.0, s.1 - 3.0)], &[255, 220, 140]);
                }
                Item::Board(j) => self.venue_board(fr, cam, j, t, &led_text, scroll),
                Item::Person(j) => {
                    let q = &crowd[j];
                    let (x, mut y) = sp[j];
                    let rh = 0.15 * cam.f / dh[j];
                    if !(-6.0 < x && x < W as f64 + 6.0 && -6.0 < y && y < H as f64 + 10.0) || rh < 0.0 {
                        continue;
                    }
                    let even = py::imod_py(beat_j + q.ci as i64, 2) == 0;
                    let duck = if afx.on { afx.duck(q.row, q.p, &balls, t) } else { 0.0 };
                    // a requester's sign: its holder stands, both arms on the board
                    let sign = if sign_on && duck <= 0.3 {
                        self.signs.iter().find(|(seat, _)| *seat == j).map(|(_, n)| n.as_str())
                    } else {
                        None
                    };
                    let seated = sign.is_none() && v.kind == Kind::Jazz
                        || v.kind == Kind::Cathedral
                        || (v.kind == Kind::Hall && hype < 0.3 && wk < 0.3);
                    let hop = !seated && ((even && on_b) || (wk > 0.3 && q.ph < wk && on_b) || (fin > 0.5 && on_b));
                    if seated {
                        y += 0.7 * rh;
                    }
                    if bow > 0.0 {
                        // (opt-in crowd_bow) everybody bows, and stays down
                        y += (super::arena::BOW * rh * bow).round();
                    } else if duck > 0.3 {
                        y += (1.6 * rh * duck).round().max(1.0);
                    } else if hop {
                        y -= if fin > 0.5 && rh >= 1.4 { 2.0 } else { 1.0 };
                    }
                    // (opt-in crowd_wave) the stadium wave: up, and lit, seated or not
                    let (up, lamp) = self.crowd_wave(t, sp[j]);
                    y -= up;
                    // (opt-in crowd_laugh) heads bob "ha-ha-ha", bodies rock, each at its own phase, seated or not
                    let mut sway = 0.0;
                    if lk > 0.0 {
                        let ph = q.ph * 2.0 * dmath::PI;
                        y -=
                            lk * (1.2 + 1.2 * dmath::sin(2.0 * dmath::PI * 5.2 * t + ph).abs()) * py_max(1.0, rh * 0.8);
                        sway = lk * 1.3 * dmath::sin(2.0 * dmath::PI * 1.7 * t + ph) * py_max(1.0, rh * 0.6);
                    }
                    let side_k = if q.p[0] < 0.0 { 0 } else { 1 };
                    let tone = if q.p[0] < -1.5 {
                        self.crowd_tint[0]
                    } else if q.p[0] > 1.5 {
                        self.crowd_tint[1]
                    } else {
                        [1.0, 0.92, 1.0]
                    };
                    let shirt = match v.kind {
                        Kind::Lights => {
                            // home and away: each side wears its fighter's colour
                            let fc = self.col[side_k];
                            match q.ci % 4 {
                                0 | 1 => fc,
                                2 => mix(fc, [255.0; 3], 0.5),
                                _ => [230.0, 230.0, 234.0],
                            }
                        }
                        // MK1: each side of the Main Event's stands in its fighter's colour, the middle mixed
                        Kind::Main if q.p[0].abs() > 1.0 => {
                            let fc = self.col[side_k];
                            match q.ci % 4 {
                                0 | 1 => sc(fc, 0.9),
                                2 => mix(fc, [255.0; 3], 0.3),
                                _ => v.pal.crowd[q.ci],
                            }
                        }
                        _ => v.pal.crowd[q.ci],
                    };
                    let body: V3 = std::array::from_fn(|c| {
                        // (a crowd that bows is lit: else nobody sees it in the dark)
                        let lit = 1.0 + 0.9 * tint[j][c] + 0.9 * bow + lamp;
                        let tn = if v.kind == Kind::Lights { 1.0 } else { tone[c] };
                        np::clip(shirt[c] * tn * spill * lit * (1.0 + 0.25 * lk), 0.0, 255.0)
                    });
                    if v.main() {
                        // MK2: a storm of camera flashes on the big moments
                        for (mi, m) in moments.iter().enumerate() {
                            let dt = t - m.0;
                            if dt < 0.3 && h2(j as i64, (m.0 * 97.0) as i64 + mi as i64) < 0.3 * m.2 {
                                let st = h2(j as i64, 5) * 0.12;
                                if dt >= st && dt < st + 0.1 {
                                    flashes.push((x, y - 1.6 * rh));
                                }
                            }
                        }
                    }
                    let pic = &mut fr.pil;
                    pil::ellipse(
                        pic,
                        (x - 1.9 * rh, y + 0.6 * rh, x + 1.9 * rh, y + 3.4 * rh),
                        Some(&ink(sc(body, 0.8))),
                        None,
                        1,
                    );
                    let skin_mix = match v.kind {
                        Kind::Neon => 0.0,
                        _ => 0.35,
                    };
                    let skin = [
                        [230.0, 190.0, 160.0],
                        [190.0, 140.0, 100.0],
                        [120.0, 84.0, 60.0],
                        [90.0, 60.0, 44.0],
                    ][(q.ph * 97.0) as usize % 4];
                    let head = mix(sc(body, 0.62), sc(skin, spill * 1.1), skin_mix);
                    pil::ellipse(
                        pic,
                        (x - rh + sway, y - rh, x + rh + sway, y + rh),
                        Some(&ink(head)),
                        None,
                        1,
                    );
                    if rh >= 1.5 && v.kind != Kind::Colosseum {
                        let rim = body.map(|c| np::clip(c * 1.5 + 30.0, 0.0, 255.0));
                        pil::line(
                            pic,
                            &[(x - rh * 0.6, y - rh * 0.8), (x + rh * 0.6, y - rh * 0.8)],
                            &ink(rim),
                            1,
                        );
                    }
                    // arms: per arena
                    let arms_up = match v.kind {
                        Kind::Rock => q.ph < 0.55 && in_show,
                        Kind::Hall => hype > 0.5 || wk > 0.3,
                        Kind::Cage | Kind::Fiesta | Kind::Lights | Kind::Colosseum => hype > 0.3 && q.ph < 0.6,
                        Kind::Jazz | Kind::Cathedral => false,
                        _ => false,
                    } || (fin > 0.3 && j % 3 == 0);
                    if let Some(name) = sign {
                        let light: V3 = std::array::from_fn(|c| spill * (1.0 + 0.9 * tint[j][c]));
                        signs.push((name, (x, y), rh, body, light, self.sign_look(side_k)));
                        continue;
                    }
                    // (opt-in crowd_laugh) arms thrown up, every third person
                    if bow > 0.0 {
                        // (nobody waves who bows)
                    } else if lk > 0.3 && duck <= 0.3 && rh >= 1.2 && j % 3 == 0 {
                        let ya = y + 0.9 * rh;
                        let arm = ink(sc(body, 0.8));
                        let up = ya - 1.6 * rh * lk;
                        pil::line(pic, &[(x - 1.6 * rh, ya), (x - 2.1 * rh + sway, up)], &arm, 1);
                        pil::line(pic, &[(x + 1.6 * rh, ya), (x + 2.1 * rh + sway, up)], &arm, 1);
                    } else if arms_up && duck <= 0.3 && rh >= 1.0 && j % 2 == 0 {
                        let ya = y + 0.9 * rh;
                        let pump = if v.kind == Kind::Rock && !on_b { 0.6 } else { 1.0 };
                        let up = ya - 1.7 * rh * pump;
                        let arm = ink(sc(body, 0.8));
                        pil::line(pic, &[(x - 1.6 * rh, ya), (x - 2.1 * rh, up)], &arm, 1);
                        pil::line(pic, &[(x + 1.6 * rh, ya), (x + 2.1 * rh, up)], &arm, 1);
                        if v.kind == Kind::Rock && q.ph < 0.16 {
                            // a lighter
                            let fl = 0.7 + 0.3 * vnoise(t * 14.0, q.ph * 50.0);
                            let fx = x + 2.1 * rh;
                            pil::ellipse(
                                pic,
                                (fx - 0.8, up - 2.6 * fl, fx + 0.8, up),
                                Some(&ink(sc([255.0, 190.0, 80.0], fl))),
                                None,
                                1,
                            );
                        }
                    }
                    let ph = q.ph;
                    // a flashbulb (no cameras in the Colosseum)
                    if v.kind != Kind::Colosseum
                        && let Some(&last) = recent.last()
                    {
                        let roll = np::f64_to_i64(ph * 997.0) + np::f64_to_i64(last * 100.0);
                        if py::imod_py(roll, 47) < 1 + nflash {
                            pil::ellipse(
                                pic,
                                (x - 1.6, y - 2.6 * rh - 1.6, x + 1.6, y - 2.6 * rh + 1.6),
                                Some(&[255, 255, 255]),
                                None,
                                1,
                            );
                        }
                    }
                    match v.kind {
                        Kind::Neon if ph < 0.22 && duck <= 0.3 => {
                            // a glowstick, waving on the beat
                            let gcs = [
                                [80.0, 255.0, 120.0],
                                [60.0, 220.0, 255.0],
                                [255.0, 70.0, 210.0],
                                [255.0, 230.0, 60.0],
                            ];
                            let gc = gcs[(ph * 40.0) as usize % 4];
                            let a = 0.6 * dmath::sin(2.0 * dmath::PI * (t / g.beat) * 0.5 + ph * 20.0);
                            let hx = x + 1.6 * rh;
                            let hy = y + 0.2 * rh;
                            let len = py_max(3.0, 2.6 * rh);
                            let tip = (hx + len * dmath::sin(a), hy - len * dmath::cos(a));
                            pil::line(pic, &[(hx, hy), tip], &ink(gc), py_max(1.0, (rh * 0.4).round()) as u32);
                            pil::point(pic, &[tip], &[255, 255, 255]);
                        }
                        Kind::Barn if ph < 0.35 => {
                            // a hat
                            let hc = ink(sc([90.0, 62.0, 38.0], spill * 1.3));
                            pil::ellipse(
                                pic,
                                (x - 1.8 * rh, y - 1.0 * rh, x + 1.8 * rh, y - 0.3 * rh),
                                Some(&hc),
                                None,
                                1,
                            );
                            pil::rectangle(
                                pic,
                                (x - 0.8 * rh, y - 1.8 * rh, x + 0.8 * rh, y - 0.6 * rh),
                                Some(&hc),
                                None,
                            );
                        }
                        Kind::Lights if ph < 0.22 && duck <= 0.3 => {
                            // a pom-pom shaken on the beat
                            let pc = mix(self.col[side_k], [255.0; 3], 0.25);
                            let shake = if on_b { -1.0 } else { 0.0 };
                            let px_ = x + 2.0 * rh;
                            let py2 = y - 1.2 * rh + shake;
                            pil::ellipse(
                                pic,
                                (px_ - 1.3 * rh, py2 - 1.1 * rh, px_ + 1.3 * rh, py2 + 1.1 * rh),
                                Some(&ink(sc(pc, 0.95))),
                                None,
                                1,
                            );
                        }
                        Kind::Rink if ph < 0.1 && duck <= 0.3 => {
                            // a scarf held up
                            let sc_ = self.col[side_k];
                            let ys = y - 1.9 * rh + if on_b && hype > 0.2 { -1.0 } else { 0.0 };
                            pil::rectangle(
                                pic,
                                (x - 2.4 * rh, ys - 0.45 * rh, x + 2.4 * rh, ys + 0.45 * rh),
                                Some(&ink(sc(sc_, 0.9))),
                                None,
                            );
                        }
                        Kind::Cathedral if ph < 0.12 => {
                            let s = (x + 1.2 * rh, y + 0.4 * rh);
                            pil::rectangle(
                                pic,
                                (s.0 - 0.5, s.1 - 2.0, s.0 + 0.5, s.1),
                                Some(&[230, 220, 200]),
                                None,
                            );
                            pil::point(pic, &[(s.0, s.1 - 3.0)], &[255, 210, 130]);
                        }
                        Kind::Main | Kind::Fiesta | Kind::Colosseum | Kind::Cage
                            if duck <= 0.3
                                && ph
                                    < 0.07
                                        + 0.45 * py_max(wk, 0.5 * fin)
                                        + if v.kind == Kind::Main { 0.08 } else { 0.0 } =>
                        {
                            if v.kind == Kind::Colosseum {
                                continue;
                            }
                            let tw = 0.65 + 0.35 * dmath::sin(2.0 * dmath::PI * (t / (61.0 / 137.0) + ph * 11.0));
                            let pc = if v.main() && q.p[0].abs() > 1.0 {
                                mix(self.col[side_k], [255.0; 3], 0.45)
                            } else {
                                [255.0, 248.0, 226.0]
                            };
                            let c2 = ink(sc(pc, tw));
                            let py_ = y - 2.2 * rh;
                            pil::rectangle(
                                pic,
                                (
                                    x + rh * 0.3,
                                    py_ - py_max(1.0, rh * 0.7),
                                    x + rh * 0.3 + py_max(1.0, rh * 0.5),
                                    py_,
                                ),
                                Some(&c2),
                                None,
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
        for (x, y) in flashes {
            fr.glow(x, y, 14.0, [255.0, 255.0, 255.0], 1.7);
            pil::point(&mut fr.pil, &[(x, y)], &[255, 255, 255]);
        }
        // far to near, as the crowd was drawn
        for (name, at, rh, body, light, look) in signs {
            if look.glows
                && let SignDeco::Tubes(c) = look.deco
            {
                // the neon sign lights the people around it
                fr.glow(at.0, at.1 - rh - 2.0 - 5.5, 10.0 + 2.0 * name.len() as f64, c, 0.9);
            }
            OpeningFx::held_sign_as(&mut fr.pil, name, at, rh, body, light, &look);
        }
    }

    /// The sign a requester's holder raises in this arena, in the arena's own material; `side`: the fighter whose
    /// half of the stands the holder is in.
    fn sign_look(&self, side: usize) -> SignLook {
        let v = self.ven();
        let fc = self.col[side];
        // dark lettering on a light fighter colour, white on a dark one
        let on_fc = if 0.299 * fc[0] + 0.587 * fc[1] + 0.114 * fc[2] > 150.0 {
            ([16.0, 10.0, 26.0], 1.0)
        } else {
            ([255.0, 250.0, 240.0], 2.2)
        };
        let k = |c: [f64; 3], k: f64| (c, k);
        match v.kind {
            Kind::Main => SignLook::CARD,
            // a concert programme placard: cream card, gold rule, black type
            Kind::Hall => SignLook {
                paper: k([246.0, 238.0, 220.0], 2.0),
                lip: k([226.0, 214.0, 190.0], 1.7),
                ink: k([20.0, 14.0, 10.0], 1.0),
                edge: Some(k([70.0, 46.0, 24.0], 1.0)),
                deco: SignDeco::Trim(k([214.0, 168.0, 72.0], 2.0)),
                glows: false,
            },
            // black poster board, yellow paint marker
            Kind::Rock => SignLook {
                paper: k([34.0, 32.0, 36.0], 1.6),
                lip: k([22.0, 22.0, 24.0], 1.4),
                ink: k([255.0, 222.0, 60.0], 2.6),
                edge: Some(k([200.0, 200.0, 200.0], 0.9)),
                deco: SignDeco::Plain,
                glows: false,
            },
            // a little LED sign: magenta tube frame, cyan letters, its own light
            Kind::Neon => SignLook {
                paper: k([16.0, 10.0, 34.0], 1.0),
                lip: k([16.0, 10.0, 34.0], 1.0),
                ink: k([120.0, 255.0, 236.0], 1.0),
                edge: Some(k([6.0, 4.0, 12.0], 1.0)),
                deco: SignDeco::Tubes([255.0, 80.0, 214.0]),
                glows: true,
            },
            // a chalkboard in a wooden frame
            Kind::Jazz => SignLook {
                paper: k([40.0, 50.0, 44.0], 1.6),
                lip: k([32.0, 40.0, 36.0], 1.6),
                ink: k([240.0, 236.0, 222.0], 2.2),
                edge: Some(k([120.0, 76.0, 40.0], 1.6)),
                deco: SignDeco::Trim(k([140.0, 92.0, 50.0], 1.8)),
                glows: false,
            },
            // a hot pink painted banner with papel picado teeth
            Kind::Fiesta => SignLook {
                paper: k([236.0, 62.0, 142.0], 1.7),
                lip: k([196.0, 40.0, 110.0], 1.7),
                ink: k([255.0, 252.0, 236.0], 3.2),
                edge: None,
                deco: SignDeco::Zigzag(k([255.0, 206.0, 40.0], 2.2)),
                glows: false,
            },
            // a painted plank sign
            Kind::Barn => SignLook {
                paper: k([156.0, 108.0, 64.0], 1.9),
                lip: k([124.0, 84.0, 48.0], 1.9),
                ink: k([252.0, 240.0, 212.0], 3.0),
                edge: Some(k([66.0, 42.0, 24.0], 1.6)),
                deco: SignDeco::Planks(k([88.0, 58.0, 32.0], 1.9)),
                glows: false,
            },
            // poster board in the home side's colour
            Kind::Lights => SignLook {
                paper: k(fc, 1.9),
                lip: k(sc(fc, 0.8), 1.9),
                ink: on_fc,
                edge: None,
                deco: SignDeco::Trim(k([250.0, 250.0, 250.0], 2.0)),
                glows: false,
            },
            // a parchment scroll
            Kind::Colosseum => SignLook {
                paper: k([238.0, 216.0, 168.0], 1.5),
                lip: k([214.0, 188.0, 140.0], 1.5),
                ink: k([96.0, 40.0, 20.0], 1.0),
                edge: Some(k([130.0, 96.0, 52.0], 1.3)),
                deco: SignDeco::Scroll(k([200.0, 164.0, 112.0], 1.4)),
                glows: false,
            },
            // torn cardboard, red spray paint
            Kind::Cage => SignLook {
                paper: k([188.0, 148.0, 100.0], 1.9),
                lip: k([150.0, 116.0, 76.0], 1.9),
                ink: k([214.0, 32.0, 30.0], 2.0),
                edge: Some(k([92.0, 70.0, 46.0], 1.6)),
                deco: SignDeco::Plain,
                glows: false,
            },
            // a dark oak hymn board with gold lettering
            Kind::Cathedral => SignLook {
                paper: k([74.0, 46.0, 30.0], 1.8),
                lip: k([56.0, 36.0, 22.0], 1.8),
                ink: k([250.0, 220.0, 150.0], 2.3),
                edge: Some(k([30.0, 20.0, 12.0], 1.0)),
                deco: SignDeco::Trim(k([206.0, 164.0, 72.0], 2.0)),
                glows: false,
            },
            // white foam board, trimmed in the side's colour like the scarves
            Kind::Rink => SignLook {
                paper: k([242.0, 248.0, 255.0], 2.0),
                lip: k([212.0, 226.0, 240.0], 1.9),
                ink: k([20.0, 40.0, 92.0], 1.0),
                edge: None,
                deco: SignDeco::Trim(k(fc, 1.9)),
                glows: false,
            },
        }
    }

    /// One face of the barrier in a trial arena.
    fn venue_board(&self, fr: &mut Frame, cam: &Cam, j: usize, t: f64, led: &[char], scroll: i64) {
        let v = self.ven();
        let b = &self.scene.barrier[j];
        let k = (b.am / (2.0 * dmath::PI) * 64.0).floor() as i64;
        let g = &self.show.grid;
        match v.kind {
            Kind::Main => {
                // an LED board: dark face, the fighters' names scrolling round in lit cells
                // MB1: the boards flash the hitter's colour, and turn the winner's at the K.O.
                let flash = self.main_flash(t);
                let mut face = v.rc([14.0, 10.0, 24.0]);
                if let Some((who, f)) = flash {
                    face = mix(face, sc(self.col[who], 0.7), 0.75 * f);
                }
                fr.poly(cam, &b.q, face, true);
                let sp = cam.wp(&b.q);
                // the two low corners and the two high ones, each pair left to right on screen
                let mut lo: Vec<usize> = (0..4).filter(|&i| b.q[i][1] < FLOOR_Y + 0.1).collect();
                let mut hi: Vec<usize> = (0..4).filter(|&i| b.q[i][1] >= FLOOR_Y + 0.1).collect();
                lo.sort_by(|&a, &c| sp[a].0.total_cmp(&sp[c].0));
                hi.sort_by(|&a, &c| sp[a].0.total_cmp(&sp[c].0));
                let (bl, br, tr, tl) = (sp[lo[0]], sp[lo[1]], sp[hi[1]], sp[hi[0]]);
                let far = dmath::cos(b.am) > 0.0;
                let idx = if far { k } else { -k };
                let ch = led[(idx + scroll).rem_euclid(led.len() as i64) as usize];
                let gl = crate::font::glyph(ch.to_ascii_uppercase());
                let at = |u: f64, w: f64| {
                    let bx = bl.0 + (br.0 - bl.0) * u;
                    let by = bl.1 + (br.1 - bl.1) * u;
                    let tx = tl.0 + (tr.0 - tl.0) * u;
                    let ty = tl.1 + (tr.1 - tl.1) * u;
                    (bx + (tx - bx) * w, by + (ty - by) * w)
                };
                let side = if dmath::sin(b.am) < 0.0 {
                    self.col[0]
                } else {
                    self.col[1]
                };
                let mut lit = mix(side, [255.0; 3], 0.35);
                let mut side = side;
                if let Some((_, f)) = flash {
                    lit = mix(lit, [255.0; 3], f);
                    side = mix(side, [255.0; 3], 0.4 * f);
                }
                if t >= self.t_ko {
                    side = self.col[self.win];
                    lit = mix(side, [255.0; 3], 0.35);
                }
                let pulse = 0.8 + 0.2 * g.beat_pulse(t, 0.18, 0.12);
                for cx in 0..6 {
                    for cy in 0..7 {
                        let on = gl.is_some_and(|gg| cx < 5 && gg[cy][cx]);
                        let (u0, u1) = (cx as f64 / 6.0, (cx as f64 + 0.8) / 6.0);
                        let (w0, w1) = (
                            0.12 + 0.76 * (6 - cy) as f64 / 7.0,
                            0.12 + 0.76 * (6.8 - cy as f64) / 7.0,
                        );
                        let q = [at(u0, w0), at(u1, w0), at(u1, w1), at(u0, w1)];
                        let c = if on { sc(lit, pulse) } else { sc(side, 0.12) };
                        pil::polygon(&mut fr.pil, &q, &ink(c));
                    }
                }
                let top = cam.wp(&b.q[2..4]);
                pil::line(&mut fr.pil, &[top[0], top[1]], &ink(sc(side, 0.7)), 1);
            }
            Kind::Hall => {
                let wood = sc([70.0, 40.0, 26.0], 0.9 + 0.2 * h2(k, 1));
                fr.poly(cam, &b.q, wood, true);
                let top = cam.wp(&b.q[2..4]);
                pil::line(&mut fr.pil, &[top[0], top[1]], &[226, 184, 96], 1);
            }
            Kind::Rock => {
                fr.poly(cam, &b.q, [70.0, 72.0, 78.0], true);
                let sp = cam.wp(&b.q);
                for q in 1..4 {
                    let u = q as f64 / 4.0;
                    let a = (sp[0].0 + (sp[1].0 - sp[0].0) * u, sp[0].1 + (sp[1].1 - sp[0].1) * u);
                    let c = (sp[3].0 + (sp[2].0 - sp[3].0) * u, sp[3].1 + (sp[2].1 - sp[3].1) * u);
                    pil::line(&mut fr.pil, &[a, c], &[40, 42, 46], 1);
                }
                pil::line(&mut fr.pil, &[sp[2], sp[3]], &[160, 164, 172], 1);
            }
            Kind::Neon => {
                fr.poly(cam, &b.q, [10.0, 8.0, 20.0], true);
                // equaliser bars on the beat
                let sp = cam.wp(&b.q);
                let lvl = 0.25 + 0.75 * (0.5 * g.beat_pulse(t, 0.25, 0.1) + 0.5 * vnoise(k as f64 * 0.7, t * 5.0));
                let side = if dmath::sin(b.am) < 0.0 {
                    self.col[0]
                } else {
                    self.col[1]
                };
                let at = |u: f64, w: f64| {
                    let bx = sp[0].0 + (sp[1].0 - sp[0].0) * u;
                    let by = sp[0].1 + (sp[1].1 - sp[0].1) * u;
                    let tx = sp[3].0 + (sp[2].0 - sp[3].0) * u;
                    let ty = sp[3].1 + (sp[2].1 - sp[3].1) * u;
                    (bx + (tx - bx) * w, by + (ty - by) * w)
                };
                for q in 0..2 {
                    let (u0, u1) = (0.1 + 0.45 * q as f64, 0.45 + 0.45 * q as f64);
                    let l2 = (lvl * (0.8 + 0.4 * h2(k, q))).min(0.95);
                    let poly = [at(u0, 0.08), at(u1, 0.08), at(u1, l2), at(u0, l2)];
                    pil::polygon(&mut fr.pil, &poly, &ink(mix(side, [255.0; 3], 0.2)));
                }
                pil::line(&mut fr.pil, &[sp[2], sp[3]], &[255, 120, 230], 1);
            }
            Kind::Jazz => {
                fr.poly(cam, &b.q, [26.0, 20.0, 22.0], true);
                let top = cam.wp(&b.q[2..4]);
                pil::line(&mut fr.pil, &[top[0], top[1]], &[220, 176, 90], 1);
            }
            Kind::Fiesta => {
                fr.poly(cam, &b.q, sc([206.0, 136.0, 96.0], 0.9 + 0.15 * h2(k, 2)), true);
                let sp = cam.wp(&b.q);
                let a = (sp[0].0 + (sp[3].0 - sp[0].0) * 0.7, sp[0].1 + (sp[3].1 - sp[0].1) * 0.7);
                let c = (sp[1].0 + (sp[2].0 - sp[1].0) * 0.7, sp[1].1 + (sp[2].1 - sp[1].1) * 0.7);
                let stripe =
                    [[236.0, 76.0, 140.0], [50.0, 90.0, 190.0], [250.0, 200.0, 60.0]][(k.rem_euclid(3)) as usize];
                pil::line(&mut fr.pil, &[a, c], &ink(stripe), 2);
            }
            Kind::Barn => {
                // hay bales: the face, a top, twine
                let n = [dmath::sin(b.am), 0.0, -dmath::cos(b.am)];
                let out = v3::dot(b.n, n) > 0.0;
                let straw = sc([206.0, 172.0, 96.0], 0.82 + 0.2 * h2(k, 5));
                let face = if out { sc(straw, 0.7) } else { sc(straw, 0.6) };
                fr.poly(cam, &b.q, face, true);
                let (t0, t1) = (b.q[2], b.q[3]);
                let grow = |p: V3, d: f64| [p[0] * d, p[1], p[2] * d];
                let dir = if out { 0.93 } else { 1.07 };
                let topq = [t0, t1, grow(t1, dir), grow(t0, dir)];
                fr.poly(cam, &topq, sc(straw, 1.0), true);
                let sp = cam.wp(&b.q);
                for u in [0.3, 0.7] {
                    let a = (sp[0].0 + (sp[1].0 - sp[0].0) * u, sp[0].1 + (sp[1].1 - sp[0].1) * u);
                    let c = (sp[3].0 + (sp[2].0 - sp[3].0) * u, sp[3].1 + (sp[2].1 - sp[3].1) * u);
                    pil::line(&mut fr.pil, &[a, c], &[120, 90, 50], 1);
                }
                if k % 2 == 0 {
                    pil::line(&mut fr.pil, &[sp[0], sp[3]], &ink(sc(straw, 0.45)), 1);
                }
            }
            Kind::Lights => {
                let side = if dmath::sin(b.am) < 0.0 {
                    self.col[0]
                } else {
                    self.col[1]
                };
                let c = if k % 4 == 0 {
                    [236.0, 236.0, 240.0]
                } else {
                    sc(side, 0.8)
                };
                fr.poly(cam, &b.q, c, true);
                let top = cam.wp(&b.q[2..4]);
                pil::line(&mut fr.pil, &[top[0], top[1]], &[250, 250, 250], 1);
            }
            Kind::Colosseum => {
                let stone = sc([190.0, 168.0, 130.0], 0.9 + 0.12 * h2(k, 3));
                fr.poly(cam, &b.q, stone, true);
                if k % 4 == 0 {
                    // a hanging banner
                    let sp = cam.wp(&b.q);
                    let at = |u: f64, w: f64| {
                        let bx = sp[0].0 + (sp[1].0 - sp[0].0) * u;
                        let by = sp[0].1 + (sp[1].1 - sp[0].1) * u;
                        let tx = sp[3].0 + (sp[2].0 - sp[3].0) * u;
                        let ty = sp[3].1 + (sp[2].1 - sp[3].1) * u;
                        (bx + (tx - bx) * w, by + (ty - by) * w)
                    };
                    let banner = [
                        at(0.15, 0.95),
                        at(0.85, 0.95),
                        at(0.85, 0.15),
                        at(0.5, 0.0),
                        at(0.15, 0.15),
                    ];
                    let bc = if dmath::sin(b.am) < 0.0 {
                        self.col[0]
                    } else {
                        self.col[1]
                    };
                    pil::polygon(&mut fr.pil, &banner, &ink(mix(bc, [150.0, 30.0, 30.0], 0.35)));
                    pil::line(&mut fr.pil, &[at(0.15, 0.95), at(0.85, 0.95)], &[230, 190, 90], 1);
                }
                let top = cam.wp(&b.q[2..4]);
                pil::line(&mut fr.pil, &[top[0], top[1]], &[226, 210, 176], 1);
            }
            Kind::Cage => {
                let pal = [
                    [120.0, 56.0, 40.0],
                    [40.0, 70.0, 110.0],
                    [90.0, 92.0, 96.0],
                    [130.0, 100.0, 40.0],
                ];
                let c = pal[(k / 3).rem_euclid(4) as usize];
                fr.poly(cam, &b.q, sc(c, 0.75), true);
                let sp = cam.wp(&b.q);
                for q in 1..5 {
                    let u = q as f64 / 5.0;
                    let a = (sp[0].0 + (sp[1].0 - sp[0].0) * u, sp[0].1 + (sp[1].1 - sp[0].1) * u);
                    let cc = (sp[3].0 + (sp[2].0 - sp[3].0) * u, sp[3].1 + (sp[2].1 - sp[3].1) * u);
                    pil::line(&mut fr.pil, &[a, cc], &ink(sc(c, 0.5)), 1);
                }
            }
            Kind::Cathedral => {
                fr.poly(cam, &b.q, [64.0, 40.0, 28.0], true);
                let top = cam.wp(&b.q[2..4]);
                pil::line(&mut fr.pil, &[top[0], top[1]], &[120, 84, 56], 1);
            }
            Kind::Rink => {
                // dasher boards with glass above: the boards white, the glass only an edge
                let mut q = b.q;
                let h = q[0][1] + 0.45;
                q[2][1] = h;
                q[3][1] = h;
                fr.poly(cam, &q, [222.0, 226.0, 232.0], true);
                let kick = [
                    b.q[0],
                    b.q[1],
                    [b.q[1][0], b.q[0][1] + 0.08, b.q[1][2]],
                    [b.q[0][0], b.q[0][1] + 0.08, b.q[0][2]],
                ];
                fr.poly(cam, &kick, [236.0, 200.0, 40.0], true);
                let gl = cam.wp(&[
                    [b.q[2][0], b.q[2][1] + 0.5, b.q[2][2]],
                    [b.q[3][0], b.q[3][1] + 0.5, b.q[3][2]],
                ]);
                pil::line(&mut fr.pil, &[gl[0], gl[1]], &[190, 214, 236], 1);
                if k % 3 == 0 {
                    let bot = cam.wp(&[[b.q[2][0], h, b.q[2][2]]]);
                    pil::line(&mut fr.pil, &[bot[0], gl[0]], &[150, 180, 210], 1);
                }
            }
        }
        // ring reacts (F25): on a shock the barrier darkens and its top edge bends in, lit in the hitter's colour,
        // in every arena as on today's boards
        if let Some((dk, att)) = if self.arena_fx.on {
            self.arena_fx.dent(b.am, t)
        } else {
            None
        } {
            if dk > 0.35 {
                fr.poly(cam, &b.q, [10.0, 8.0, 18.0], true);
            }
            let top = cam.wp(&b.q[2..4]);
            let sag = 1.0 + 2.0 * dk;
            let mid = ((top[0].0 + top[1].0) / 2.0, (top[0].1 + top[1].1) / 2.0 + sag);
            let edge = self.col[att].map(|c| np::clip(c * 0.6 + 110.0, 0.0, 255.0));
            pil::line(&mut fr.pil, &[top[0], mid, top[1]], &ink(edge), 1);
        }
    }

    /// The air of a trial arena, added before the bloom (beams, haze, flames, lights).
    pub(super) fn venue_air(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.ven();
        let g = &self.show.grid;
        let bar = g.bar;
        match v.kind {
            Kind::Main => {
                // two follow spots sweeping the stands, and a little haze
                for (k, (y0, amp, sp, ph)) in [(70.0, 140.0, 0.17, 0.0), (585.0, 150.0, 0.13, 2.0)].iter().enumerate() {
                    let cx = 180.0 + amp * dmath::sin(2.0 * dmath::PI * sp * t + ph);
                    let cy = *y0 + 18.0 * dmath::sin(2.0 * dmath::PI * sp * 1.7 * t + ph);
                    let col = if k == 0 { self.col[0] } else { self.col[1] };
                    let lc = mix(col, [255.0, 250.0, 240.0], 0.55);
                    for py_ in (cy - 46.0).max(0.0) as usize..((cy + 46.0).min(H as f64 - 1.0)) as usize {
                        for px in (cx - 70.0).max(0.0) as usize..((cx + 70.0).min(W as f64 - 1.0)) as usize {
                            let d =
                                dmath::pow((px as f64 - cx) / 64.0, 2.0) + dmath::pow((py_ as f64 - cy) / 40.0, 2.0);
                            if d < 1.0 {
                                let w = 0.30 * smooth(1.0, 0.6, d);
                                let p = img.px_mut(px, py_);
                                for c in 0..3 {
                                    p[c] += p[c] * w * lc[c] / 255.0 * 2.2 + lc[c] * w * 0.08;
                                }
                            }
                        }
                    }
                    // its beam from above the frame
                    let src = (
                        180.0 - amp * 0.4 * dmath::sin(2.0 * dmath::PI * sp * t + ph),
                        if k == 0 { -40.0 } else { 700.0 },
                    );
                    let beam = [src, (cx - 55.0, cy), (cx + 55.0, cy)];
                    add_poly(img, &beam, lc, 0.035, &|_, _| 1.0);
                }
                // MM1: cold sparks from the four posts
                self.cold_sparks(img, cam, t);
            }
            Kind::Hall => {
                self.motes(img, cam, t, [255.0, 230.0, 190.0], 50);
            }
            Kind::Rock => {
                // beams from the trusses, fanning over the crowd in the fighters' colours
                let swing = dmath::sin(2.0 * dmath::PI * t / (2.0 * bar));
                for c in 0..4 {
                    let s = cam.wp(&[v.post_top(c)])[0];
                    let col = if c == 0 || c == 3 { self.col[0] } else { self.col[1] };
                    let lc = mix(col, [255.0; 3], 0.4);
                    for b in 0..3 {
                        let base = match c {
                            0 => dmath::PI * 1.0,
                            1 => 0.0,
                            2 => dmath::PI * 0.5,
                            _ => -dmath::PI * 0.5,
                        };
                        let a = base + (b as f64 - 1.0) * 0.45 + 0.35 * swing * if c % 2 == 0 { 1.0 } else { -1.0 };
                        let len = 420.0;
                        let wdt = 0.07;
                        let p1 = (s.0 + len * dmath::cos(a - wdt), s.1 + len * dmath::sin(a - wdt));
                        let p2 = (s.0 + len * dmath::cos(a + wdt), s.1 + len * dmath::sin(a + wdt));
                        let src = s;
                        add_poly(img, &[src, p1, p2], lc, 0.2, &|x, y| {
                            let d = (dmath::pow(x - src.0, 2.0) + dmath::pow(y - src.1, 2.0)).sqrt();
                            (1.0 - d / 420.0).max(0.0)
                        });
                    }
                }
                // haze near the floor
                self.haze(img, t, [120.0, 110.0, 140.0], 0.16, 0.05);
                self.pyro(img, cam, t);
            }
            Kind::Neon => {
                // lasers fanning over the crowd from the back
                for (k, sx) in [60.0, 300.0].iter().enumerate() {
                    let src = (*sx, -10.0);
                    for b in 0..6 {
                        let sweep = dmath::sin(2.0 * dmath::PI * t / bar + k as f64 * 1.3 + b as f64 * 0.4);
                        let ex = 180.0 + 230.0 * sweep * if k == 0 { 1.0 } else { -1.0 } + (b as f64 - 2.5) * 26.0;
                        let ey = 640.0;
                        let col = [[80.0, 255.0, 120.0], [60.0, 220.0, 255.0], [255.0, 70.0, 210.0]][(b + k) % 3];
                        // only over the crowd: stop at the barrier band on the far side and restart past the ring
                        let line = vec![src, (src.0 + (ex - src.0) * 0.16, src.1 + (ey - src.1) * 0.16)];
                        add_lines(img, &[(line.clone(), 1)], col, 0.7);
                        add_lines(img, &[(line, 3)], col, 0.12);
                        let l2 = vec![(src.0 + (ex - src.0) * 0.84, src.1 + (ey - src.1) * 0.84), (ex, ey)];
                        add_lines(img, &[(l2.clone(), 1)], col, 0.7);
                        add_lines(img, &[(l2, 3)], col, 0.12);
                    }
                }
                self.haze(img, t, [120.0, 60.0, 160.0], 0.07, 0.02);
            }
            Kind::Jazz => {
                // drifting blue smoke
                for y in 0..H {
                    for x in 0..W {
                        let (fx, fy) = (x as f64 / 70.0 + t * 0.05, y as f64 / 55.0 - t * 0.03);
                        let n = fbm(fx, fy);
                        let w = smooth(0.45, 0.85, n) * 0.16;
                        if w > 0.0 {
                            let p = img.px_mut(x, y);
                            for c in 0..3 {
                                p[c] += ([110.0, 130.0, 170.0][c] - p[c] * 0.3) * w;
                            }
                        }
                    }
                }
            }
            Kind::Fiesta => {
                self.string_lights(
                    img,
                    t,
                    &[
                        (-10.0, 120.0, 370.0, 40.0, 30.0),
                        (-10.0, 40.0, 370.0, 150.0, 20.0),
                        (-10.0, 560.0, 370.0, 610.0, 26.0),
                    ],
                    &[
                        [255.0, 200.0, 120.0],
                        [255.0, 120.0, 160.0],
                        [140.0, 230.0, 255.0],
                        [255.0, 230.0, 120.0],
                    ],
                );
            }
            Kind::Barn => {
                self.string_lights(
                    img,
                    t,
                    &[
                        (-10.0, 30.0, 370.0, 100.0, 34.0),
                        (-10.0, 110.0, 370.0, 20.0, 28.0),
                        (-10.0, 600.0, 370.0, 560.0, 26.0),
                    ],
                    &[[255.0, 200.0, 120.0]],
                );
                self.motes(img, cam, t, [255.0, 220.0, 160.0], 60);
            }
            Kind::Colosseum => {
                // warm sun from the top left, shade to the right
                for y in 0..H {
                    for x in 0..W {
                        let d = (x as f64 / W as f64) * 0.6 + (y as f64 / H as f64) * 0.4;
                        let k = 0.10 * (1.0 - d) - 0.06 * smooth(0.6, 1.0, d);
                        let p = img.px_mut(x, y);
                        for c in 0..3 {
                            p[c] += p[c] * k * [1.0, 0.9, 0.7][c];
                        }
                    }
                }
                self.haze(img, t, [230.0, 200.0, 150.0], 0.06, 0.01);
                self.braziers(img, cam, t);
            }
            Kind::Cage => {
                // cords to the bulbs, and their cones
                for (j, b) in self.cage_bulbs(t).iter().enumerate() {
                    let s = cam.wp(&[*b])[0];
                    let top = cam.wp(&[[b[0] * 0.6, 7.0, b[2] - 1.0]])[0];
                    blend(img, &[], &[(vec![top, s], 1)], [20.0, 20.0, 20.0], 1.0);
                    let k = self.cage_flicker(t, j);
                    add_poly(
                        img,
                        &[s, (s.0 - 70.0, s.1 + 260.0), (s.0 + 70.0, s.1 + 260.0)],
                        [255.0, 220.0, 160.0],
                        0.05 * k,
                        &|_, y| (1.0 - (y - s.1) / 260.0).max(0.0),
                    );
                }
                self.haze(img, t, [110.0, 130.0, 120.0], 0.05, 0.02);
            }
            Kind::Cathedral => {
                // light shafts from high windows
                for (k, x0) in [(0, -60.0), (1, 40.0), (2, 140.0)] {
                    let drift = 6.0 * dmath::sin(t * 0.2 + k as f64);
                    let w = 34.0;
                    let a = (x0 + drift, -10.0);
                    let b = (x0 + drift + w, -10.0);
                    let c = (x0 + drift + w + 330.0, 650.0);
                    let d = (x0 + drift + 330.0 - 10.0, 650.0);
                    let col = [[255.0, 230.0, 190.0], [200.0, 210.0, 255.0], [255.0, 200.0, 220.0]][k];
                    add_poly(img, &[a, b, c, d], col, 0.05, &|_, y| 1.0 - 0.6 * y / 640.0);
                }
                self.motes(img, cam, t, [255.0, 240.0, 210.0], 70);
            }
            Kind::Rink => {
                self.haze(img, t, [200.0, 220.0, 255.0], 0.07, 0.015);
            }
            Kind::Lights => {
                self.haze(img, t, [200.0, 210.0, 240.0], 0.05, 0.01);
            }
        }
    }

    /// The front layer of a trial arena, after the grade (bunting, confetti, petals, ice spray).
    pub(super) fn venue_front(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.ven();
        match v.kind {
            Kind::Fiesta => {
                self.papel_picado(img, t);
                self.confetti(
                    img,
                    t,
                    &[
                        [236.0, 76.0, 140.0],
                        [250.0, 200.0, 60.0],
                        [60.0, 180.0, 150.0],
                        [60.0, 120.0, 220.0],
                        [240.0, 120.0, 40.0],
                    ],
                    true,
                );
            }
            Kind::Main => self.main_front(img, t),
            Kind::Hall => {
                self.confetti(
                    img,
                    t,
                    &[[200.0, 30.0, 50.0], [230.0, 60.0, 80.0], [160.0, 20.0, 40.0]],
                    false,
                );
                // two chandeliers glinting at the top corners
                for (k, x) in [(0, 40.0), (1, 320.0)] {
                    let y = 26.0;
                    add_soft(img, x, y, 48.0, [255.0, 210.0, 150.0], 0.35);
                    add_soft(img, x, y, 14.0, [255.0, 240.0, 210.0], 0.9);
                    for s in 0..9 {
                        let a = 2.0 * dmath::PI * s as f64 / 9.0 + k as f64;
                        let (sx, sy) = (x + 18.0 * dmath::cos(a), y + 9.0 * dmath::sin(a) + 6.0);
                        let tw = dmath::pow(dmath::sin(t * 4.0 + s as f64 * 1.7) * 0.5 + 0.5, 4.0);
                        add_soft(img, sx, sy, 3.0, [255.0, 255.0, 255.0], 0.6 + 1.2 * tw);
                    }
                }
            }
            Kind::Lights => {
                self.confetti(img, t, &[self.col[0], self.col[1], [240.0, 240.0, 240.0]], false);
                // floodlight towers at the top corners
                for x in [26.0, 334.0] {
                    let y = 30.0;
                    add_soft(img, x, y, 90.0, [220.0, 230.0, 255.0], 0.30);
                    for r in 0..3 {
                        for c in 0..4 {
                            let (lx, ly) = (x - 15.0 + c as f64 * 10.0, y - 10.0 + r as f64 * 9.0);
                            put_disc(img, lx, ly, 3.6, [255.0, 255.0, 250.0], 1.0);
                            add_soft(img, lx, ly, 9.0, [230.0, 240.0, 255.0], 0.5);
                        }
                    }
                    // the beams down to the field
                    let tip = (180.0, 520.0);
                    add_poly(
                        img,
                        &[
                            (x - 20.0, y),
                            (x + 20.0, y),
                            (tip.0 + 120.0 * if x < 180.0 { -0.2 } else { 0.2 }, tip.1),
                        ],
                        [220.0, 230.0, 255.0],
                        0.035,
                        &|_, yy| 1.0 - yy / 640.0,
                    );
                }
            }
            Kind::Colosseum => {
                self.confetti(
                    img,
                    t,
                    &[[200.0, 30.0, 50.0], [230.0, 60.0, 80.0], [160.0, 20.0, 40.0]],
                    false,
                );
            }
            Kind::Rink => {
                // ice spray where a ball hits the boards
                for r in &self.rope_ev {
                    let dt = t - r.t;
                    if !(0.0..0.6).contains(&dt) || r.spd < 1.5 {
                        continue;
                    }
                    for q in 0..18 {
                        let a = 2.0 * dmath::PI * h2(q, (r.t * 100.0) as i64);
                        let sp = 1.0 + 1.6 * h2(q, 7);
                        let d = sp * dt * (1.0 - dt);
                        let p = to_world(
                            r.x + d * dmath::cos(a),
                            r.z + d * dmath::sin(a),
                            0.2 + 2.0 * dt * (0.6 - dt),
                        );
                        let s = cam.wp(&[p])[0];
                        put_disc(img, s.0, s.1, 1.2, [240.0, 248.0, 255.0], 0.9 * (1.0 - dt / 0.6));
                    }
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ shared pieces
    fn haze(&self, img: &mut Img<f64>, t: f64, col: V3, top: f64, mid: f64) {
        for y in 0..H {
            let yy = y as f64 / H as f64;
            let band = top * (smooth(0.35, 0.0, yy) + smooth(0.72, 1.0, yy)) + mid;
            for x in 0..W {
                let n = vnoise(x as f64 / 60.0 + t * 0.07, y as f64 / 40.0);
                let w = band * (0.5 + 0.8 * n);
                let p = img.px_mut(x, y);
                for c in 0..3 {
                    p[c] += (col[c] - p[c]) * w * 0.5;
                }
            }
        }
    }

    /// Dust motes drifting in the spot's light.
    fn motes(&self, img: &mut Img<f64>, cam: &Cam, t: f64, col: V3, n: usize) {
        for j in 0..n {
            let (a, b, c) = (h2(j as i64, 1), h2(j as i64, 2), h2(j as i64, 3));
            let x = (a - 0.5) * 7.0 + 0.3 * dmath::sin(t * 0.3 + c * 9.0);
            let z = (b - 0.5) * 7.0 + 0.3 * dmath::cos(t * 0.27 + a * 9.0);
            let y = (c * 5.0 + t * 0.12).rem_euclid(5.0);
            let s = cam.wp(&[[x, y, z]])[0];
            let tw = dmath::pow(dmath::sin(t * 2.0 + j as f64) * 0.5 + 0.5, 2.0);
            add_soft(img, s.0, s.1, 1.8, col, 0.25 + 0.5 * tw);
        }
    }

    /// Strings of bulbs hung across the frame: `(x0, y0, x1, y1, sag)` in screen pixels.
    fn string_lights(&self, img: &mut Img<f64>, t: f64, strings: &[(f64, f64, f64, f64, f64)], cols: &[V3]) {
        for (si, &(x0, y0, x1, y1, sag)) in strings.iter().enumerate() {
            let (y0, y1, sag) = self.over_signs(y0, y1, sag);
            let pts: Vec<(f64, f64)> = (0..=40)
                .map(|q| {
                    let u = q as f64 / 40.0;
                    (x0 + (x1 - x0) * u, y0 + (y1 - y0) * u + sag * 4.0 * u * (1.0 - u))
                })
                .collect();
            blend(img, &[], &[(pts.clone(), 1)], [24.0, 20.0, 18.0], 1.0);
            for q in 0..14 {
                let u = (q as f64 + 0.5) / 14.0;
                let (x, y) = (x0 + (x1 - x0) * u, y0 + (y1 - y0) * u + sag * 4.0 * u * (1.0 - u) + 3.0);
                let col = cols[(q + si) % cols.len()];
                let tw = 0.8 + 0.2 * vnoise(t * 3.0 + q as f64, si as f64);
                add_soft(img, x, y, 12.0, col, 0.35 * tw);
                put_disc(img, x, y, 2.2, mix(col, [255.0; 3], 0.6), 1.0);
            }
        }
    }

    /// A string hung across the top of the picture, `(y0, y1, sag)`, lifted toward the top when the fight has
    /// requesters' signs, so it hangs over the signs and not in front of them. The strings across the bottom stay.
    fn over_signs(&self, y0: f64, y1: f64, sag: f64) -> (f64, f64, f64) {
        if self.signs.is_empty() || y0.min(y1) > H as f64 / 2.0 {
            (y0, y1, sag)
        } else {
            (0.72 * y0, 0.72 * y1, 0.72 * sag)
        }
    }

    /// Papel picado: cut-paper flags strung across the top and bottom, fluttering.
    fn papel_picado(&self, img: &mut Img<f64>, t: f64) {
        let cols = [
            [236.0, 76.0, 140.0],
            [250.0, 200.0, 60.0],
            [60.0, 180.0, 150.0],
            [60.0, 120.0, 220.0],
            [240.0, 120.0, 40.0],
            [180.0, 70.0, 200.0],
        ];
        for (si, &(x0, y0, x1, y1, sag)) in [
            (-10.0, 4.0, 370.0, 60.0, 40.0),
            (-10.0, 96.0, 370.0, 10.0, 34.0),
            (-10.0, 612.0, 370.0, 590.0, 30.0),
        ]
        .iter()
        .enumerate()
        {
            let (y0, y1, sag) = self.over_signs(y0, y1, sag);
            let pts: Vec<(f64, f64)> = (0..=40)
                .map(|q| {
                    let u = q as f64 / 40.0;
                    (x0 + (x1 - x0) * u, y0 + (y1 - y0) * u + sag * 4.0 * u * (1.0 - u))
                })
                .collect();
            blend(img, &[], &[(pts, 1)], [230.0, 230.0, 230.0], 0.8);
            let n = 13;
            for q in 0..n {
                let u = (q as f64 + 0.5) / n as f64;
                let (x, y) = (x0 + (x1 - x0) * u, y0 + (y1 - y0) * u + sag * 4.0 * u * (1.0 - u));
                let fl = dmath::sin(t * 3.1 + q as f64 * 0.9 + si as f64) * 2.5;
                let (w, h) = (16.0, 20.0);
                let col = cols[(q + si * 2) % cols.len()];
                let poly = vec![
                    (x - w / 2.0, y),
                    (x + w / 2.0, y),
                    (x + w / 2.0 + fl, y + h),
                    (x + 4.0 + fl, y + h - 3.0),
                    (x + fl, y + h),
                    (x - 4.0 + fl, y + h - 3.0),
                    (x - w / 2.0 + fl, y + h),
                ];
                blend(img, &[poly], &[], col, 0.92);
                // the cut-outs
                for (cx, cy) in [(-3.5, 6.0), (3.5, 6.0), (0.0, 11.0), (-3.5, 15.0), (3.5, 15.0)] {
                    let (hx, hy) = (x + cx + fl * cy / h, y + cy);
                    let p = img.px_mut(
                        hx.clamp(0.0, W as f64 - 1.0) as usize,
                        hy.clamp(0.0, H as f64 - 1.0) as usize,
                    );
                    for c in 0..3 {
                        p[c] *= 0.45;
                    }
                }
            }
        }
    }

    /// Confetti (or petals) raining after the K.O. and, with `abilities`, after every ability.
    fn confetti(&self, img: &mut Img<f64>, t: f64, cols: &[V3], abilities: bool) {
        // (a winner with its own confetti) no K.O. burst of the arena's paper
        let own = self.looks.get(self.win).is_some_and(|l| l.own_confetti());
        let mut bursts: Vec<(f64, f64)> = vec![(self.t_ko, if own { 0.0 } else { 1.0 })];
        if abilities {
            for e in &self.rec.events {
                if e.kind == "ability" {
                    bursts.push((e.t, 0.35));
                }
            }
        }
        for (bi, &(t0, k)) in bursts.iter().enumerate() {
            let dt = t - t0;
            if !(0.0..5.0).contains(&dt) {
                continue;
            }
            let n = (220.0 * k) as i64;
            for q in 0..n {
                let (a, b, c) = (h2(q, bi as i64 * 3 + 1), h2(q, bi as i64 * 3 + 2), h2(q, 9));
                let x = a * 380.0 - 10.0 + 14.0 * dmath::sin(dt * 2.0 + c * 20.0);
                let y = -20.0 - b * 260.0 + dt * (90.0 + 60.0 * c);
                if !(0.0..H as f64).contains(&y) {
                    continue;
                }
                let col = cols[(q as usize) % cols.len()];
                let spin = dmath::sin(dt * 8.0 + c * 30.0);
                let shade = 0.6 + 0.4 * spin.abs();
                let w = 1.0 + 1.2 * spin.abs();
                put_disc(img, x, y, w, sc(col, shade), 0.95);
            }
        }
    }

    /// Flame columns at the ring's sides on every ability and the K.O. (AR3).
    fn pyro(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let spots = [(-5.0, 0.6), (5.0, 0.6), (-3.6, -3.8), (3.6, -3.8)];
        for (tm, who, k) in self.venue_moments(t, 1.1) {
            if k < 0.9 {
                continue;
            }
            let dt = t - tm;
            let life = 1.0 - dt / 1.1;
            let pick: Vec<usize> = if k > 1.2 {
                vec![0, 1, 2, 3]
            } else if who == 0 {
                vec![0, 2]
            } else {
                vec![1, 3]
            };
            for si in pick {
                let (x, z) = spots[si];
                let hgt = 4.2 * smooth(0.0, 0.18, dt) * (0.6 + 0.4 * life);
                for q in 0..16 {
                    let u = q as f64 / 15.0;
                    let wob = 0.12 * dmath::sin(t * 23.0 + q as f64 * 1.3 + si as f64);
                    let p = [x + wob, FLOOR_Y + 0.2 + hgt * u, z];
                    let s = cam.wp(&[p])[0];
                    let r = (10.0 + 14.0 * (1.0 - u) * life) * (0.8 + 0.4 * vnoise(t * 12.0 + q as f64, si as f64));
                    add_soft(img, s.0, s.1, r, flame_col(u * 0.9 + (1.0 - life) * 0.3), 0.55 * life);
                }
                // sparks
                for q in 0..14 {
                    let a = h2(q, si as i64 + (tm * 10.0) as i64);
                    let b = h2(q, 77);
                    let p = [
                        x + (a - 0.5) * 2.0 * dt,
                        FLOOR_Y + 1.0 + hgt * 0.8 + 2.0 * b * dt - 3.0 * dt * dt,
                        z + (b - 0.5) * 1.5 * dt,
                    ];
                    let s = cam.wp(&[p])[0];
                    put_disc(img, s.0, s.1, 1.0, [255.0, 230.0, 150.0], 0.9 * life);
                }
            }
        }
    }

    /// The braziers' flames on the posts (AR9).
    fn braziers(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.ven();
        for c in 0..4 {
            let top = v.post_top(c);
            for q in 0..8 {
                let u = q as f64 / 7.0;
                let wob = 0.05 * dmath::sin(t * 19.0 + q as f64 + c as f64 * 2.0);
                let p = [top[0] + wob, top[1] - 0.1 + 0.5 * u, top[2]];
                let s = cam.wp(&[p])[0];
                let r = (5.0 * (1.0 - u) + 1.5) * (0.8 + 0.4 * vnoise(t * 10.0 + q as f64, c as f64));
                add_soft(img, s.0, s.1, r, flame_col(u), 0.75);
            }
        }
    }
}
