//! WORLD RECORD in the picture (Aedan's pick ZW16, Dec 13, 2026): he wears the record. A red RECORD sash runs
//! across the grown ball with the gold 1 rosette pinned at its end, so nothing floats beside him where the hit numbers
//! pop. Its stomps are tried three ways for the round 2 page (`BF_SUBSAX_REC`): A a plain ring out to the stomp's
//! reach (the sketch), B a lacquer shock ring, a black wall with a white crest out to the reach (ZW3), C dents in
//! the arena's own floor (ZW7). Unset is A.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{CANVAS, R_BALL as R};

use super::attacks::{arc_pts, inside, runs};
use super::look::{BIG_STEP, LACQUER, SubContrabassSaxLook};
use super::shared::{BACK, recent};

/// The sash's red, and its lit top edge.
const RIBBON: V3 = [214.0, 44.0, 52.0];
const RIBBON_LIT: V3 = [255.0, 118.0, 124.0];
/// The lacquer's pale sheen, and the brighter one for dark floors.
const SHEEN: V3 = [200.0, 192.0, 230.0];
const BRIGHT: V3 = [226.0, 220.0, 248.0];
/// The lit face of a lacquer wall.
const FACE: V3 = [58.0, 53.0, 68.0];

/// How the record breaker's stomps are drawn (the round 2 try-outs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stomp {
    /// A: a plain ring out to the reach.
    Ring,
    /// B: a lacquer wall out to the reach.
    Wall,
    /// C: dents in the floor.
    Crater,
}

/// The stomp style picked by `BF_SUBSAX_REC` (`A`, `B` or `C`; anything else is `A`).
pub(super) fn stomp_style() -> Stomp {
    static S: OnceLock<Stomp> = OnceLock::new();
    *S.get_or_init(|| match std::env::var("BF_SUBSAX_REC").as_deref() {
        Ok("B") => Stomp::Wall,
        Ok("C") => Stomp::Crater,
        _ => Stomp::Ring,
    })
}

/// Whether the floor at `q` is too dark for a darkening to show.
fn dark_floor(p: &PictureCtx, q: [f64; 2], t: f64) -> bool {
    p.venue_floor(q[0], q[1], 0.6, t)
        .is_some_and(|c| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] < 70.0)
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The part of the polygon `pts` where `f` is at least 0 (`f` linear, so the cut is a straight line).
fn keep(pts: &[(f64, f64)], f: impl Fn((f64, f64)) -> f64) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(pts.len() + 2);
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        let (fp, fq) = (f(p), f(q));
        if fp >= 0.0 {
            out.push(p);
        }
        if (fp >= 0.0) != (fq >= 0.0) {
            let s = fp / (fp - fq);
            out.push((p.0 + (q.0 - p.0) * s, p.1 + (q.1 - p.1) * s));
        }
    }
    out
}

/// A word in the 5 x 7 pixel font, centred on `c`, running along `u` (its rows a quarter turn on), each font pixel a
/// square `cell` across.
fn word(img: &mut Pic, c: (f64, f64), u: (f64, f64), s: &str, cell: f64, col: V3, a: f64) {
    let n = (-u.1, u.0);
    let chars: Vec<char> = s.chars().collect();
    let wide = (chars.len() * 6).saturating_sub(1) as f64;
    let h = cell * 0.62;
    for (i, ch) in chars.iter().enumerate() {
        let Some(gl) = font::glyph(*ch) else {
            continue;
        };
        for (y, row) in gl.iter().enumerate() {
            for (x, on) in row.iter().enumerate() {
                if !on {
                    continue;
                }
                let lu = ((i * 6 + x) as f64 + 0.5 - wide / 2.0) * cell;
                let lv = (y as f64 + 0.5 - 3.5) * cell;
                let p = (c.0 + u.0 * lu + n.0 * lv, c.1 + u.1 * lu + n.1 * lv);
                px::poly(
                    img,
                    &[
                        (p.0 - h, p.1 - h),
                        (p.0 + h, p.1 - h),
                        (p.0 + h, p.1 + h),
                        (p.0 - h, p.1 + h),
                    ],
                    col,
                    a,
                );
            }
        }
    }
}

impl SubContrabassSaxLook {
    /// The record under way at `t` (or shrinking back): its event.
    fn record_at<'a>(&self, p: &'a PictureCtx, t: f64) -> Option<&'a Event> {
        recent(p, self.k, t, BACK)
            .filter(|e| e.kind == "record")
            .last()
            .filter(|e| t - e.t < e.f(3) + 0.6)
    }

    /// The sash and the rosette on the grown ball `d`: they come with the growing and go with the shrinking.
    pub(super) fn sash_ink(&self, p: &PictureCtx, img: &mut Pic, t: f64, d: &DrawnBall) {
        let Some(e) = self.record_at(p, t) else {
            return;
        };
        let top = e.f(4);
        let grown = ((self.scale_at(p, t) - 1.0) / (top - 1.0).max(1e-6)).clamp(0.0, 1.0);
        let a = smooth(0.15, 0.7, grown);
        if a <= 0.0 {
            return;
        }
        let (c, r) = (d.s, d.rp);
        // over the left shoulder and down to the right, a little above the middle
        let th: f64 = 0.62;
        let u = (dmath::cos(th), dmath::sin(th));
        let n = (-u.1, u.0);
        let (off, w) = (-0.06 * r, 0.44 * r);
        let disc: Vec<(f64, f64)> = (0..64)
            .map(|i| {
                let an = TAU * i as f64 / 64.0;
                (c.0 + r * 0.985 * dmath::cos(an), c.1 + r * 0.985 * dmath::sin(an))
            })
            .collect();
        let across = |q: (f64, f64)| (q.0 - c.0) * n.0 + (q.1 - c.1) * n.1;
        let band = keep(&keep(&disc, |q| across(q) - (off - w / 2.0)), |q| {
            off + w / 2.0 - across(q)
        });
        px::poly(img, &band, RIBBON, a);
        let lit = keep(&band, |q| off - w / 2.0 + w * 0.2 - across(q));
        px::poly(img, &lit, RIBBON_LIT, a);
        // gold edges, each a chord of the ball
        for o in [off - w / 2.0, off + w / 2.0] {
            let half = (r * r * 0.97 - o * o).max(0.0).sqrt();
            let m = (c.0 + n.0 * o, c.1 + n.1 * o);
            px::ink_line(
                img,
                (m.0 - u.0 * half, m.1 - u.1 * half),
                (m.0 + u.0 * half, m.1 + u.1 * half),
                1.4,
                bold::GOLD,
                a,
            );
        }
        let mid = (c.0 + n.0 * off - u.0 * r * 0.2, c.1 + n.1 * off - u.1 * r * 0.2);
        word(img, mid, u, "RECORD", (r * 0.038).max(1.3), bold::WHITE, a);
        // the gold 1, pinned where the sash meets his hip (inside his edge, where his HP ring goes), its ribbons hanging below
        let pop = bold::ease_out(smooth(0.5, 1.0, grown));
        let rr = r * 0.21 * pop;
        if rr > 1.0 {
            let rc = (c.0 + n.0 * off + u.0 * r * 0.72, c.1 + n.1 * off + u.1 * r * 0.72);
            for sx in [-1.0, 1.0] {
                let tail = [
                    (rc.0 + sx * rr * 0.15, rc.1),
                    (rc.0 + sx * rr * 0.95, rc.1 + rr * 2.2),
                    (rc.0 + sx * rr * 0.5, rc.1 + rr * 1.85),
                    (rc.0 + sx * rr * 0.2, rc.1 + rr * 2.3),
                ];
                px::ink_poly(img, &tail, RIBBON, a);
            }
            px::ink_star(img, rc, rr * 1.08, rr * 0.8, 14, t * 0.6, bold::GOLD, a);
            px::disc(img, rc, rr * 0.7, RIBBON, a);
            if rr > 4.0 {
                word(img, rc, (1.0, 0.0), "1", rr * 0.16, bold::WHITE, a);
            }
        }
    }

    /// The record breaker's stomps on the floor, under the balls: the back of a lacquer wall (B) or the dents (C).
    pub(super) fn stomp_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<f32>) {
        let style = stomp_style();
        if style == Stomp::Ring {
            return;
        }
        let t = f.t.min(p.t_ko);
        let rec = self.record_at(p, t);
        let fade = rec.map_or(0.0, |e| 1.0 - smooth(e.t + e.f(3) + 0.2, e.t + e.f(3) + 1.2, t));
        let mut prev: Option<[f64; 2]> = None;
        for e in recent(p, self.k, t, BACK) {
            if e.kind != "fx_step" || e.f(6) <= BIG_STEP {
                continue;
            }
            let (age, q) = (t - e.t, [e.f(3), e.f(4)]);
            match style {
                Stomp::Wall => shock_wall(img, f.cam, e, age, false, dark_floor(p, q, t)),
                Stomp::Crater => {
                    if rec.is_some_and(|r| e.t >= r.t - 0.05) {
                        // the left and right foot either side of the path
                        let side = prev.map_or([0.0, 0.0], |pq| {
                            let (dx, dz) = (q[0] - pq[0], q[1] - pq[1]);
                            let l = dmath::hypot(dx, dz).max(1e-6);
                            let s = if e.i(5) & 1 == 1 { 1.0 } else { -1.0 };
                            [-dz / l * s, dx / l * s]
                        });
                        let rb = e.f(6) - 0.6;
                        let at = [q[0] + side[0] * 0.3 * rb, q[1] + side[1] * 0.3 * rb];
                        let r = 0.9 * rb * bold::ease_out((age / 0.08).min(1.0));
                        let seed = (e.t * 977.0) as u64;
                        dent(img, f.cam, at, r, seed, fade, floor_at(p, at, t), dark_floor(p, at, t));
                    }
                    prev = Some(q);
                }
                Stomp::Ring => {}
            }
        }
    }

    /// The record breaker's stomps over the picture: the ring (A), the front of the lacquer wall and the drops on a
    /// hit enemy (B), or the chips thrown up (C).
    pub(super) fn stomp_air(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64, drawn: &[DrawnBall]) {
        let style = stomp_style();
        let on = self.record_at(p, t).is_some();
        for e in recent(p, self.k, t, BACK) {
            let age = t - e.t;
            if on && e.kind == "hit" && bold::how(e) == "stomp" && style == Stomp::Wall && age < 0.5 {
                lacquer_drops(img, cam, [e.f(5), e.f(6)], age / 0.5, (e.t * 1000.0) as u64);
            }
            if e.kind != "fx_step" || e.f(6) <= BIG_STEP {
                continue;
            }
            let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
            let seed = (e.t * 1000.0) as u64;
            match style {
                Stomp::Ring => {
                    if age < 0.4 {
                        let w = age / 0.4;
                        let rr = reach * (0.35 + 0.65 * bold::ease_out(w));
                        for run in runs(cam, &arc_pts(x, z, rr, 0.0, TAU, 56), 0.03, drawn) {
                            px::ink_polyline(img, &run, 3.0 * (1.0 - w) + 0.8, bold::WHITE, 1.0 - w);
                        }
                        px::chips(img, bold::at(cam, x, z, 0.05), age, 0.35, 10, 60.0, seed, LACQUER);
                    }
                }
                Stomp::Wall => shock_wall(img, cam, e, age, true, dark_floor(p, [x, z], t)),
                Stomp::Crater => {
                    let col = shade(
                        floor_at(p, [x, z], t),
                        if dark_floor(p, [x, z], t) { 0.4 } else { -0.45 },
                    );
                    px::chips(img, bold::at(cam, x, z, 0.05), age, 0.45, 14, 80.0, seed, col);
                }
            }
        }
    }
}

/// B: a ring-shaped wall of lacquer thrown out from a stomp to its reach, with a white crest; the half behind the
/// stomp (`front` false, under the balls) or the half in front of it.
fn shock_wall<S: Surface + ?Sized>(img: &mut S, cam: &Cam, e: &Event, age: f64, front: bool, dark: bool) {
    const DUR: f64 = 0.42;
    if !(0.0..DUR).contains(&age) {
        return;
    }
    let v = age / DUR;
    let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
    let rb = (reach - 0.6).max(R);
    let r0 = rb * 0.8;
    let r = r0 + (reach + 0.25 - r0) * bold::ease_out((v * 1.4).min(1.0));
    let h = 0.7 * rb * dmath::sin(PI * (v * 1.1).min(1.0)) + 0.02;
    let w = 0.28;
    let al = 1.0 - smooth(0.65, 1.0, v);
    let cy = bold::at(cam, x, z, 0.0).1;
    let n = 64;
    let mut seg: Vec<(f64, f64, f64)> = Vec::new();
    let flush = |seg: &mut Vec<(f64, f64, f64)>, img: &mut S| {
        if seg.len() > 1 {
            let pt = |rr: f64, an: f64, y: f64| bold::at(cam, x + rr * dmath::cos(an), z + rr * dmath::sin(an), y);
            let inner: Vec<_> = seg.iter().map(|s| pt(r - w, s.0, 0.01)).collect();
            let crest: Vec<_> = seg.iter().map(|s| pt(r, s.0, h)).collect();
            let outer: Vec<_> = seg.iter().map(|s| pt(r + w * 0.6, s.0, 0.01)).collect();
            let strip = |a: &[(f64, f64)], b: &[(f64, f64)]| {
                a.iter().copied().chain(b.iter().rev().copied()).collect::<Vec<_>>()
            };
            if front {
                px::poly(img, &strip(&crest, &outer), LACQUER, 0.97 * al);
                px::poly(img, &strip(&inner, &crest), FACE, 0.92 * al);
            } else {
                px::poly(img, &strip(&inner, &crest), FACE, 0.92 * al);
                px::poly(img, &strip(&crest, &outer), LACQUER, 0.97 * al);
            }
            if dark {
                px::polyline(img, &outer, 1.2, SHEEN, 0.8 * al);
            }
            px::polyline(img, &crest, 3.2, if dark { BRIGHT } else { SHEEN }, 0.45 * al);
            px::polyline(img, &crest, 1.4, bold::WHITE, al);
        }
        seg.clear();
    };
    for i in 0..=n {
        let an = TAU * i as f64 / n as f64;
        let q = [x + r * dmath::cos(an), z + r * dmath::sin(an)];
        let near = bold::at(cam, q[0], q[1], 0.0).1 > cy;
        if inside(q[0], q[1]) && near == front {
            seg.push((an, 0.0, 0.0));
        } else {
            flush(&mut seg, img);
        }
    }
    flush(&mut seg, img);
}

/// B: black drops of lacquer thrown off an enemy a stomp has hit; `v` 0..1 through the throw.
fn lacquer_drops(img: &mut Pic, cam: &Cam, at: [f64; 2], v: f64, seed: u64) {
    for j in 0..9u64 {
        let a = TAU * px::rnd(seed, j);
        let sp = 0.35 + 0.5 * px::rnd(seed, j + 20);
        let up = 0.6 + 0.7 * px::rnd(seed, j + 40);
        let q = [at[0] + sp * v * dmath::cos(a), at[1] + sp * v * dmath::sin(a)];
        if !inside(q[0], q[1]) {
            continue;
        }
        let hh = (up * v * 2.2 - 2.6 * v * v).max(0.0) + 0.3;
        let s = bold::at(cam, q[0], q[1], hh);
        let rr = 2.2 * (1.0 - 0.4 * v);
        px::ink_disc(img, s, rr, LACQUER, 1.0 - v * v);
        px::disc(
            img,
            (s.0 - rr * 0.35, s.1 - rr * 0.35),
            rr * 0.4,
            bold::WHITE,
            0.9 * (1.0 - v * v),
        );
    }
}

/// The floor's colour at `q` (the old canvas outside a venue).
fn floor_at(p: &PictureCtx, q: [f64; 2], t: f64) -> V3 {
    p.venue_floor(q[0], q[1], 0.6, t).unwrap_or(CANVAS)
}

/// `c` taken toward white (`k` > 0) or black (`k` < 0).
fn shade(c: V3, k: f64) -> V3 {
    c.map(|v| if k >= 0.0 { v + (255.0 - v) * k } else { v * (1.0 + k) })
}

/// C: a dent in the arena's own floor (`floor` its colour) at `q`, `r` across: a pale lip, the pit, its far wall
/// in deeper shadow, the near wall catching the light and cracks round it.
#[allow(clippy::too_many_arguments)]
fn dent(img: &mut Img<f32>, cam: &Cam, q: [f64; 2], r: f64, seed: u64, a: f64, floor: V3, dark: bool) {
    if a <= 0.0 || r <= 0.02 {
        return;
    }
    let lip_col = shade(floor, if dark { 0.45 } else { 0.35 });
    let pit_col = shade(floor, if dark { -0.55 } else { -0.42 });
    let deep = shade(floor, if dark { -0.8 } else { -0.62 });
    let wob = |an: f64| {
        1.0 + 0.12 * dmath::sin(an * 3.0 + px::rnd(seed, 1) * 6.0)
            + 0.07 * dmath::sin(an * 5.0 + px::rnd(seed, 2) * 6.0)
    };
    let ring = |rr: f64, a0: f64, a1: f64, m: usize| -> Vec<(f64, f64)> {
        (0..=m)
            .map(|i| {
                let an = a0 + (a1 - a0) * i as f64 / m as f64;
                let k = rr * wob(an);
                bold::at(cam, q[0] + k * dmath::cos(an), q[1] + k * dmath::sin(an), 0.01)
            })
            .collect()
    };
    // the side of the dent farthest up the screen
    let far_an = (0..16)
        .map(|i| TAU * i as f64 / 16.0)
        .min_by(|a, b| {
            let ya = bold::at(cam, q[0] + dmath::cos(*a), q[1] + dmath::sin(*a), 0.0).1;
            let yb = bold::at(cam, q[0] + dmath::cos(*b), q[1] + dmath::sin(*b), 0.0).1;
            ya.total_cmp(&yb)
        })
        .unwrap_or(0.0);
    px::poly(img, &ring(r * 1.12, 0.0, TAU, 28), lip_col, 0.8 * a);
    px::poly(img, &ring(r, 0.0, TAU, 28), pit_col, 0.95 * a);
    let mut shadow = ring(r * 0.92, far_an - 1.6, far_an + 1.6, 14);
    shadow.extend(ring(r * 0.45, far_an + 1.6, far_an - 1.6, 10));
    px::poly(img, &shadow, deep, 0.8 * a);
    let near = ring(r * 0.86, far_an + PI - 0.9, far_an + PI + 0.9, 12);
    px::polyline(img, &near, 2.2, lip_col, 0.9 * a);
    for j in 0..6u64 {
        let an = TAU * j as f64 / 6.0 + px::rnd(seed, j + 50) * 0.6;
        let len = r * (0.5 + 0.6 * px::rnd(seed, j + 60)) * 1.4;
        let mut pts = Vec::new();
        for i in 0..=4u64 {
            let s = r * 1.05 + len * i as f64 / 4.0;
            let jit = if i == 0 {
                0.0
            } else {
                (px::rnd(seed, j * 7 + i + 80) - 0.5) * 0.25
            };
            let aa = an + jit;
            let pq = [q[0] + s * dmath::cos(aa), q[1] + s * dmath::sin(aa)];
            if !inside(pq[0], pq[1]) {
                break;
            }
            pts.push(bold::at(cam, pq[0], pq[1], 0.01));
        }
        px::polyline(img, &pts, 1.8, deep, 0.85 * a);
    }
}
