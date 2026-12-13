//! SOPRILLO SAX's 33 CENTIMETRES as drawn: a long exposure of every line it flew (YOUR OWN SIZE is the live-wire
//! lasso in `wire.rs`, SMALL WORLD the live-wire ropes in `world.rs`). See `attacks.rs` for the kit.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self};
use bf_picture::camera::V3;
use bf_picture::look::Pic;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::A;

use super::attacks::{Cx, ELEC, FIRE_MID, P2, PINK, WHITE, glow, glow_dot, recent, seed_of};
use super::look::CANARY;

const VIOLET: V3 = [190.0, 120.0, 255.0];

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

// ---------------------------------------------------------------------------------------- JL

pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    speck(k, p, img, c);
}

// ---- JL: 33 CENTIMETRES

fn speck(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let mut tiny: Option<&Event> = None;
    let mut pts: Vec<([f64; 2], f64)> = Vec::new();
    let mut hits: Vec<(&Event, [f64; 2])> = Vec::new();
    let mut ended: Option<f64> = None;
    let mut pop: Option<&Event> = None;
    let mut dir: Option<[f64; 2]> = None;
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "tiny" => {
                tiny = Some(e);
                pts = vec![([e.f(5), e.f(6)], e.t)];
                hits.clear();
                ended = None;
                pop = None;
                dir = None;
            }
            "fx_zip" if tiny.is_some() && ended.is_none() => {
                pts.push(([e.f(3), e.f(4)], e.t));
                dir = Some([e.f(5), e.f(6)]);
            }
            "hit" if bold::how(e) == "zip" && tiny.is_some() && ended.is_none() => {
                let at = [e.f(5), e.f(6)];
                let d = dir.unwrap_or([at[0] - pts[0].0[0], at[1] - pts[0].0[1]]);
                hits.push((e, d));
            }
            "tiny_end" => ended = Some(e.t),
            "marks_pop" => pop = Some(e),
            _ => {}
        }
    }
    let Some(ev) = tiny else {
        return;
    };
    let seed = seed_of(ev);
    let live = ended.is_none() && t - ev.t < ev.f(3) + 0.1;
    let pop_age = pop.map(|e| t - e.t);
    let palette = [CANARY, PINK, ELEC, WHITE, FIRE_MID, VIOLET];
    // the legs it has flown, on the screen: from, to, when it got there
    let mut legs: Vec<(P2, P2, f64)> = pts
        .windows(2)
        .map(|w| {
            (
                bold::at(cam, w[0].0[0], w[0].0[1], 0.45),
                bold::at(cam, w[1].0[0], w[1].0[1], 0.45),
                w[1].1,
            )
        })
        .collect();
    let head = c.me.map_or(bold::at(cam, c.pos[0], c.pos[1], 0.45), |m| m.0);
    if live && let Some(last) = pts.last() {
        legs.push((bold::at(cam, last.0[0], last.0[1], 0.45), head, t));
    }
    let (y0, y1) = ring_rows(c, img);
    let w_px = img.size().0 as i32;
    // how much of the move's own light is on: in over a moment, out after the end
    let mood = if live {
        ((t - ev.t) / 0.15).min(1.0)
    } else {
        let since = t - ended.unwrap_or(ev.t + ev.f(3));
        (1.0 - since / 0.35).clamp(0.0, 1.0)
    };

    // ---- LONG EXPOSURE: the lights go down and every line it has flown stays lit
    let collapse = pop_age.map(|a| bold::ease_in((a / 0.16).min(1.0)));
    let after = pop_age.unwrap_or(0.0);
    let dark = if pop.is_some() {
        (1.0 - after / 0.5).max(0.0)
    } else {
        mood
    };
    if dark > 0.0 {
        let kdim = 1.0 - 0.5 * dark;
        for y in y0..=y1 {
            for x in 0..w_px {
                img.dim(x, y, kdim);
            }
        }
    }
    let target = pop.map(|e| bold::at(cam, e.f(3), e.f(4), 0.5));
    if pop_age.is_none_or(|a| a < 0.2) && (live || pop.is_some()) {
        let n = legs.len();
        for (i, (a, b, _)) in legs.iter().enumerate() {
            let col = palette[i % palette.len()];
            let old = (n - 1 - i) as f64;
            let mut alpha = (1.0 - old * 0.045).max(0.5);
            let (mut a, mut b) = (*a, *b);
            if let (Some(s), Some(to)) = (collapse, target) {
                // every line is pulled into the enemy at once
                a = (a.0 + (to.0 - a.0) * s, a.1 + (to.1 - a.1) * s);
                b = (b.0 + (to.0 - b.0) * s, b.1 + (to.1 - b.1) * s);
                alpha = 1.0;
            }
            let lit = if collapse.is_some() { WHITE } else { col };
            // dozens of lines: only the newest glow, so the web keeps its colours
            // instead of piling up to white
            let (fresh, core) = if collapse.is_some() {
                (if n > 12 { 12.0 / n as f64 } else { 1.0 }, 1.0)
            } else {
                ((1.0 - old / 7.0).max(0.0), (1.0 - old / 10.0).max(0.0))
            };
            glow(img, a, b, 15.0, col, (0.07 + 0.68 * fresh) * alpha);
            px::line(img, a, b, 2.4 + 1.6 * fresh.max(core), lit, alpha);
            if core > 0.0 {
                px::line(img, a, b, 1.6, WHITE, alpha * core);
            }
        }
        if collapse.is_none() {
            // the ropes it turned on
            for (i, (_, b, tb)) in legs.iter().enumerate() {
                if i + 1 < n || !live {
                    let fresh = (1.0 - (t - tb) / 0.25).max(0.0);
                    px::glint(img, *b, 6.0 + 12.0 * fresh, WHITE, 0.6 + 0.4 * fresh);
                }
            }
            px::glint(img, head, 17.0, WHITE, 1.0);
        }
    }
    // a point of light where each pass went through
    if live && let Some((o, rp)) = c.foe {
        for (i, (h, _)) in hits.iter().enumerate().take(24) {
            let ang = -PI / 2.0 + TAU * i as f64 / 16.0;
            let far = rp + 12.0 + if i >= 16 { 11.0 } else { 0.0 };
            let q = (o.0 + far * dmath::cos(ang), o.1 + far * dmath::sin(ang));
            glow_dot(img, q, 16.0, palette[i % palette.len()], 0.9);
            px::disc(img, q, 3.6, WHITE, 1.0);
            let age = t - h.t;
            if age < 0.2 {
                let at = bold::at(cam, h.f(5), h.f(6), 0.5);
                px::ink_ring(
                    img,
                    at,
                    8.0 + 50.0 * bold::ease_out(age / 0.2),
                    3.0 * (1.0 - age / 0.2),
                    WHITE,
                    1.0 - age / 0.2,
                );
            }
        }
    }
    if let (Some(e), Some(age), Some(at)) = (pop, pop_age, target)
        && age > 0.14
        && age < 0.75
    {
        let u = (age - 0.14) / 0.61;
        let e1 = bold::ease_out(u);
        let n = e.i(5).clamp(4, 16) as usize;
        glow_dot(img, at, 190.0, WHITE, 0.85 * (1.0 - u) * (1.0 - u));
        for j in 0..n {
            let ang = TAU * j as f64 / n as f64 + seed as f64;
            let (cs, sn) = (dmath::cos(ang), dmath::sin(ang));
            let (r0, r1) = (30.0 + 240.0 * e1, 90.0 + 420.0 * e1);
            let col = palette[j % palette.len()];
            let (p0, p1) = (
                (at.0 + cs * r0, at.1 + sn * r0 * 0.8),
                (at.0 + cs * r1, at.1 + sn * r1 * 0.8),
            );
            glow(img, p0, p1, 14.0, col, 0.8 * (1.0 - u));
            px::line(img, p0, p1, 4.5 * (1.0 - u) + 1.0, col, 1.0 - u);
            px::line(img, p0, p1, 1.6, WHITE, 1.0 - u);
        }
        px::ink_ring(img, at, 30.0 + 220.0 * e1, 7.0 * (1.0 - u), WHITE, 1.0 - u);
    }
}
