//! SOPRILLO SAX's 33 CENTIMETRES as drawn (QT8 + QT20): a canary long exposure of every line the speck flies,
//! the old lines thinning to dotted ones, and a cut across the enemy for every pass, which all open at once at the
//! end. YOUR OWN SIZE is the live-wire lasso in `wire.rs`, SMALL WORLD the live-wire ropes in `world.rs`. See
//! `attacks.rs` for the kit.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::A;

use super::attacks::{Cx, INK, P2, WHITE, glow, recent, sdir, seed_of, walk};
use super::look::CANARY;
use super::wire::{bits, rx, star};

/// A picture with holes: nothing is drawn inside the discs, so what is drawn through it sits behind the balls.
pub(super) struct Masked<'a> {
    pub img: &'a mut Pic,
    pub holes: Vec<(P2, f64)>,
}

impl Masked<'_> {
    fn open(&self, x: i32, y: i32) -> bool {
        let (cx, cy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        self.holes
            .iter()
            .all(|(c, r)| (cx - c.0) * (cx - c.0) + (cy - c.1) * (cy - c.1) > r * r)
    }
}

impl Surface for Masked<'_> {
    fn size(&self) -> (usize, usize) {
        self.img.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.open(x, y) {
            self.img.mix(x, y, col, a);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.open(x, y) {
            self.img.add(x, y, col, a);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if self.open(x, y) {
            self.img.dim(x, y, k);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if self.open(x, y) {
            self.img.grey(x, y, k);
        }
    }
}

pub(super) fn holes(c: &Cx) -> Vec<(P2, f64)> {
    c.me.iter().chain(c.foe.iter()).map(|b| (b.0, b.1)).collect()
}

/// The rows of the picture the ring takes up (the bars and banners above and below stay as they are).
pub(super) fn ring_rows(c: &Cx, img: &Pic) -> (i32, i32) {
    let top = bold::at(c.cam, -A, -A, 0.0)
        .1
        .min(bold::at(c.cam, A, A, 0.0).1)
        .min(bold::at(c.cam, A, -A, 0.0).1)
        .min(bold::at(c.cam, -A, A, 0.0).1);
    let bot = bold::at(c.cam, -A, -A, 0.0)
        .1
        .max(bold::at(c.cam, A, A, 0.0).1)
        .max(bold::at(c.cam, A, -A, 0.0).1)
        .max(bold::at(c.cam, -A, A, 0.0).1);
    let h = img.size().1 as f64;
    (((top - 150.0).max(0.0)) as i32, ((bot + 36.0).min(h - 1.0)) as i32)
}

// ---------------------------------------------------------------------------------------- the hooks

/// The lines it flies (`after_grade`).
pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx, f: &FrameCtx<'_>) {
    let foe_r = rx(k, c, f).foe_r;
    if let Some(s) = speck(p, k, c.t, foe_r) {
        lines(&s, img, c);
    }
}

/// The cuts and the stars, over the hit flash, the HP ring and the numbers (`after_post`): the flash of every
/// pass would white them out.
pub(super) fn post(k: usize, p: &PictureCtx, img: &mut Img<u8>, c: &Cx, f: &FrameCtx<'_>) {
    let foe_r = rx(k, c, f).foe_r;
    if let Some(s) = speck(p, k, c.t, foe_r) {
        cuts(&s, img, c);
    }
}

// ---------------------------------------------------------------------------------------- 33 CENTIMETRES

/// How long a line stays bright after the speck has flown it, and when it has thinned to dots.
const HOT: f64 = 0.15;
const THIN: f64 = 0.6;
/// The pop: the lines pull into the enemy, the cuts open and snap shut, a star.
const PULL: f64 = 0.14;
const OPEN: f64 = 0.3;
const HEAL: f64 = 0.55;

/// One pass through the enemy: when, its way through on the floor and how far off the enemy's middle it went (a
/// share of the enemy's radius, signed).
struct Pass {
    t: f64,
    d: [f64; 2],
    at: [f64; 2],
    off: f64,
}

/// One use, read from the events up to now.
struct Speck<'e> {
    ev: &'e Event,
    /// Where it started and every rope it turned on, with when.
    pts: Vec<([f64; 2], f64)>,
    passes: Vec<Pass>,
    ended: Option<f64>,
    pop: Option<&'e Event>,
}

impl Speck<'_> {
    fn live(&self, t: f64) -> bool {
        self.ended.is_none() && t - self.ev.t < self.ev.f(3) + 0.1
    }
    fn pop_age(&self, t: f64) -> Option<f64> {
        self.pop.map(|e| t - e.t)
    }
}

fn speck(p: &PictureCtx, k: usize, t: f64, foe_r: f64) -> Option<Speck<'_>> {
    let mut s: Option<Speck> = None;
    let fps = p.rec_fps();
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "tiny" => {
                s = Some(Speck {
                    ev: e,
                    pts: vec![([e.f(5), e.f(6)], e.t)],
                    passes: Vec::new(),
                    ended: None,
                    pop: None,
                });
            }
            "fx_zip" => {
                if let Some(s) = s.as_mut().filter(|s| s.ended.is_none()) {
                    s.pts.push(([e.f(3), e.f(4)], e.t));
                }
            }
            "hit" if bold::how(e) == "zip" => {
                if let Some(s) = s.as_mut().filter(|s| s.ended.is_none()) {
                    // its way through, from the recording either side of the hit (or the leg it was on, if it
                    // turned on a rope in between)
                    let at = [e.f(5), e.f(6)];
                    let i0 = p.sim_i(e.t - 0.5 / fps);
                    let (t0, t1) = (e.t - 1.0 / fps, e.t + 1.0 / fps);
                    let turned = s.pts.iter().skip(1).any(|(_, tz)| *tz > t0 && *tz <= t1);
                    let (m, d) = if turned {
                        let (q, _) = *s.pts.last().unwrap_or(&(at, e.t));
                        (q, [at[0] - q[0], at[1] - q[1]])
                    } else {
                        let (a, b) = (p.run.p(i0, k), p.run.p(i0 + 1, k));
                        (a, [b[0] - a[0], b[1] - a[1]])
                    };
                    let l = dmath::hypot(d[0], d[1]);
                    if l > 1e-6 {
                        let d = [d[0] / l, d[1] / l];
                        let off = (d[0] * (at[1] - m[1]) - d[1] * (at[0] - m[0])) / foe_r.max(1e-6);
                        s.passes.push(Pass {
                            t: e.t,
                            d,
                            at,
                            off: off.clamp(-0.8, 0.8),
                        });
                    }
                }
            }
            "tiny_end" => {
                if let Some(s) = s.as_mut() {
                    s.ended = Some(e.t);
                }
            }
            "marks_pop" => {
                if let Some(s) = s.as_mut() {
                    s.pop = Some(e);
                }
            }
            _ => {}
        }
    }
    s.filter(|s| s.live(t) || s.pop_age(t).is_some_and(|a| a < HEAL + 0.1))
}

/// A picture with the enemy cut out of it: the lines it has flown go behind the enemy, so all that is on the enemy
/// is its cuts.
fn behind_foe<'a>(img: &'a mut Pic, c: &Cx) -> Masked<'a> {
    Masked {
        img,
        holes: c.foe.iter().map(|(o, r)| (*o, r + 1.5)).collect(),
    }
}

/// The long exposure: every line it has flown, in canary with the dark edge. The one it is on is a white-hot
/// slash; a line it left a moment ago stays solid, and older ones thin to dotted lines. At the pop they all pull
/// into the enemy.
fn lines(s: &Speck, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let live = s.live(t);
    let pull = s.pop_age(t).map(|a| bold::ease_in((a / PULL).min(1.0)));
    if !live && pull.is_none_or(|u| u >= 1.0) {
        return;
    }
    let scr = |q: [f64; 2]| bold::at(cam, q[0], q[1], 0.45);
    // the legs it has flown: from, to, when it got to the end
    let mut legs: Vec<(P2, P2, f64)> = s.pts.windows(2).map(|w| (scr(w[0].0), scr(w[1].0), w[1].1)).collect();
    let head = c.me.map_or(scr(c.pos), |m| m.0);
    if live && let Some(last) = s.pts.last() {
        legs.push((scr(last.0), head, t));
    }
    if let (Some(u), Some(e)) = (pull, s.pop) {
        let to = bold::at(cam, e.f(3), e.f(4), 0.5);
        let mut m = behind_foe(img, c);
        for (a, b, _) in &legs {
            let a = (a.0 + (to.0 - a.0) * u, a.1 + (to.1 - a.1) * u);
            let b = (b.0 + (to.0 - b.0) * u, b.1 + (to.1 - b.1) * u);
            px::ink_line(&mut m, a, b, 1.5, CANARY, 1.0);
        }
        return;
    }
    {
        let mut m = behind_foe(img, c);
        for (a, b, tb) in &legs {
            let age = t - tb;
            if age >= THIN {
                for (q, _) in walk(&[*a, *b], 9.0) {
                    px::disc(&mut m, q, 1.7, INK, 1.0);
                    px::disc(&mut m, q, 1.0, CANARY, 1.0);
                }
            } else if age >= HOT {
                px::ink_line(&mut m, *a, *b, 1.2, CANARY, 1.0);
            }
        }
    }
    // the hot ones go over the enemy too: the slash that makes a cut
    for (i, (a, b, tb)) in legs.iter().enumerate() {
        let age = t - tb;
        if age < HOT {
            let fresh = 1.0 - age / HOT;
            glow(img, *a, *b, 5.0, CANARY, 0.45 * fresh);
            px::ink_line(img, *a, *b, 2.2, CANARY, 1.0);
            px::line(img, *a, *b, 1.0, WHITE, 1.0);
            // the rope it turned on
            if i + 1 < legs.len() || !live {
                glint(img, *b, 3.0 + 5.0 * fresh);
            }
        }
    }
    // the speck: a blade catching the light
    glint(img, head, if c.fr % 4 < 2 { 8.0 } else { 6.0 });
}

/// A white four-point glint with the dark edge.
fn glint<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64) {
    px::star(s, c, r + 1.5, (r + 1.5) * 0.35, 4, 0.0, INK, 1.0);
    px::glint(s, c, r, WHITE, 1.0);
}

/// Every pass's cut across the enemy, where it went through, riding with them. A new cut flashes canary with a
/// small star where the speck came out. At the pop the cuts flash and open, as if the slices slid apart, snap shut
/// under a white star, and heal.
fn cuts(s: &Speck, img: &mut Img<u8>, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let Some((o, rp)) = c.foe else {
        return;
    };
    let pop = s.pop_age(t);
    if pop.is_some_and(|a| a >= HEAL) {
        return;
    }
    let r = rp * 0.88;
    for (i, ps) in s.passes.iter().enumerate() {
        if ps.t > t {
            continue;
        }
        let u = sdir(cam, ps.at, ps.d, 0.5);
        let n = sdir(cam, ps.at, [-ps.d[1], ps.d[0]], 0.5);
        // homing aims every pass near the middle, so the cuts are spread out from where it really went, or they
        // would all cross in one point
        let off = (ps.off + (px::rnd(seed_of(s.ev), i as u64) - 0.5) * 1.2).clamp(-0.78, 0.78);
        let mid = (o.0 + n.0 * off * rp, o.1 + n.1 * off * rp);
        // where the line through `mid` along `u` meets the circle
        let (wx, wy) = (mid.0 - o.0, mid.1 - o.1);
        let b = wx * u.0 + wy * u.1;
        let disc = b * b - (wx * wx + wy * wy - r * r);
        if disc <= 0.0 {
            continue;
        }
        let (s0, s1) = (-b - disc.sqrt(), -b + disc.sqrt());
        let mut h = (s1 - s0) / 2.0;
        let cmid = (mid.0 + u.0 * (s0 + s1) / 2.0, mid.1 + u.1 * (s0 + s1) / 2.0);
        let age = t - ps.t;
        let (mut w, mut col) = (1.0, WHITE);
        if let Some(a) = pop {
            // open and snap shut, then heal from the ends in
            let open = if a < OPEN { dmath::sin(PI * a / OPEN) } else { 0.0 };
            w = 1.0 + 1.2 * open;
            col = if a < OPEN { CANARY } else { WHITE };
            if a > OPEN + 0.1 {
                h *= 1.0 - ((a - OPEN - 0.1) / (HEAL - OPEN - 0.1)).min(1.0);
            }
        } else if age < 0.07 {
            (w, col) = (1.5, CANARY);
        }
        if h < 1.0 {
            continue;
        }
        let (a, b) = (
            (cmid.0 - u.0 * h, cmid.1 - u.1 * h),
            (cmid.0 + u.0 * h, cmid.1 + u.1 * h),
        );
        px::line(img, a, b, w + 2.0, INK, 1.0);
        px::line(img, a, b, w, col, 1.0);
        if pop.is_none() && age < 0.1 {
            // where it came out
            let q = (cmid.0 + u.0 * (h + 2.0), cmid.1 + u.1 * (h + 2.0));
            let rr = 5.0 * (0.8 + 0.4 * age / 0.1);
            star(img, q, rr, rr * 0.42, 6, i as f64 * 0.9, WHITE, 1.0, 1.0);
        }
    }
    if let (Some(a), Some(e)) = (pop, s.pop) {
        let seed = seed_of(e);
        let snap = a - OPEN;
        if (0.0..0.18).contains(&snap) {
            let v = snap / 0.18;
            let ro = rp * (0.7 + 0.6 * bold::ease_out(v));
            star(img, o, ro, ro * 0.45, 12, seed as f64 * 0.7, WHITE, 1.0, 1.5);
        }
        bits(
            img,
            o,
            snap,
            0.4,
            14,
            150.0,
            seed,
            &[CANARY, WHITE],
            INK,
            0.9,
            300.0,
            0.0,
            TAU,
        );
    }
}
