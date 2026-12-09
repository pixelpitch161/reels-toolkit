//! SOPRILLO SAX's specials as drawn: YOUR OWN SIZE under a glass jar, SMALL WORLD with the lights out and the
//! Soprillo circling inside the closed ropes, and 33 CENTIMETRES as a long exposure of every line it flew. See
//! `attacks.rs` for the kit.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self};
use bf_picture::camera::V3;
use bf_picture::look::{CanvasCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::A;

use super::attacks::{Cx, ELEC, FIRE_MID, INK, P2, PINK, WHITE, glow, glow_dot, recent, sdir, seed_of, smoke, sparks};
use super::look::{CANARY, GOLD};

const VIOLET: V3 = [190.0, 120.0, 255.0];
const GLASS: V3 = [226.0, 244.0, 255.0];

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
fn ring_rows(c: &Cx, img: &Pic) -> (i32, i32) {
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

fn in_quad(q: &[P2; 4], x: f64, y: f64) -> bool {
    let mut sign = 0.0;
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let cr = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        if cr != 0.0 {
            if sign != 0.0 && cr * sign < 0.0 {
                return false;
            }
            sign = cr;
        }
    }
    true
}

/// SMALL WORLD's half-size `age` seconds after its `world` event (closing, held, opening), if the ropes are in.
fn world_a(e: &Event, age: f64) -> Option<f64> {
    let (close, hold, open, small, full) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7));
    if age < 0.0 || age > close + hold + open {
        None
    } else if age < close {
        Some(full + (small - full) * age / close)
    } else if age < close + hold {
        Some(small)
    } else {
        Some(small + (full - small) * (age - close - hold) / open)
    }
}

/// SMALL WORLD as it stands: its event, the ropes' half-size now, how far in they are (0 to 1), and whether
/// they are still closing.
fn world_now(p: &PictureCtx, k: usize, t: f64) -> Option<(&Event, f64, f64, bool)> {
    let mut w = None;
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "world" => w = Some(e),
            "world_end" => w = None,
            _ => {}
        }
    }
    let e = w?;
    let a = world_a(e, t - e.t)?;
    let amt = ((e.f(7) - a) / (e.f(7) - e.f(6)).max(1e-6)).clamp(0.0, 1.0);
    (a < A - 1e-3).then_some((e, a, amt, t - e.t < e.f(3)))
}

/// A point on side `i` of the square of half-size `a` (0: x = a, 1: x = -a, 2: z = a, 3: z = -a), `s` from -1 to
/// 1 along it, pushed `out` further from the middle.
fn side(i: usize, a: f64, s: f64, out: f64) -> [f64; 2] {
    let sg = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    if i < 2 {
        [sg * (a + out), s * a]
    } else {
        [s * a, sg * (a + out)]
    }
}

// ---------------------------------------------------------------------------------------- the floor

pub(super) fn canvas(k: usize, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
    let Some((_, a, amt, _)) = world_now(p, k, t) else {
        return;
    };
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        let d = x.abs().max(z.abs()) - a;
        if d <= 0.0 {
            continue;
        }
        // the lights are out, out there
        let m = 1.0 - 0.9 * amt;
        for ch in light.iter_mut() {
            *ch *= m;
        }
    }
}

// ---------------------------------------------------------------------------------------- JV: SMALL WORLD

pub(super) fn world(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    // the hits on the ropes, whatever the ropes are doing now
    let hits: Vec<&Event> = recent(p, k, t, 0.6)
        .filter(|e| e.kind == "world_zap" || e.kind == "world_squeeze")
        .collect();
    let Some((_, a, amt, _)) = world_now(p, k, t) else {
        return;
    };
    let corners = [[a, a], [a, -a], [-a, -a], [-a, a]];
    let centre = bold::at(cam, 0.0, 0.0, 0.0);
    // the sides away from the camera are drawn behind the balls
    let far = |i: usize| bold::at(cam, side(i, a, 0.0, 0.0)[0], side(i, a, 0.0, 0.0)[1], 0.0).1 < centre.1;
    let hole = holes(c);
    let at = |q: [f64; 2], y: f64| bold::at(cam, q[0], q[1], y);

    // ---- LIGHTS OUT: one lamp, and the dark
    let quad = [
        at(corners[0], 0.0),
        at(corners[1], 0.0),
        at(corners[2], 0.0),
        at(corners[3], 0.0),
    ];
    let up = {
        let hi = bold::at(cam, 0.0, 0.0, 1.25);
        (hi.0 - centre.0, hi.1 - centre.1)
    };
    let (y0, y1) = ring_rows(c, img);
    let kdim = 1.0 - 0.66 * amt;
    let w = img.size().0 as i32;
    for y in y0..=y1 {
        let cy = f64::from(y) + 0.5;
        for x in 0..w {
            let cx = f64::from(x) + 0.5;
            let lit = in_quad(&quad, cx, cy)
                || in_quad(&quad, cx - up.0 * 0.5, cy - up.1 * 0.5)
                || in_quad(&quad, cx - up.0, cy - up.1);
            if !lit {
                img.dim(x, y, kdim);
            }
        }
    }
    // the lamp's beam, from above
    let lamp = (centre.0, f64::from(y0) + 10.0);
    let (l, r) = (at(corners[3], 0.0), at(corners[1], 0.0));
    let (l, r) = if l.0 < r.0 { (l, r) } else { (r, l) };
    let beam = [(lamp.0 - 26.0, lamp.1), (lamp.0 + 26.0, lamp.1), r, l];
    px::poly(img, &beam, [255.0, 246.0, 200.0], 0.1 * amt);
    px::line(img, beam[0], beam[3], 2.0, [255.0, 246.0, 200.0], 0.22 * amt);
    px::line(img, beam[1], beam[2], 2.0, [255.0, 246.0, 200.0], 0.22 * amt);
    glow_dot(img, lamp, 90.0, [255.0, 246.0, 200.0], 0.9 * amt);
    px::ink_disc(img, lamp, 9.0, WHITE, amt);
    // gold ropes on gold posts
    for i in 0..4 {
        for (y, w) in [(0.24, 3.5), (0.52, 4.5)] {
            let line = [at(side(i, a, -1.0, 0.0), y), at(side(i, a, 1.0, 0.0), y)];
            if far(i) {
                let mut m = Masked {
                    img: &mut *img,
                    holes: hole.clone(),
                };
                px::ink_polyline(&mut m, &line, w, GOLD, 1.0);
                px::line(
                    &mut m,
                    (line[0].0, line[0].1 - 1.0),
                    (line[1].0, line[1].1 - 1.0),
                    1.2,
                    WHITE,
                    0.9,
                );
            } else {
                px::ink_polyline(img, &line, w, GOLD, 1.0);
                px::line(
                    img,
                    (line[0].0, line[0].1 - 1.0),
                    (line[1].0, line[1].1 - 1.0),
                    1.2,
                    WHITE,
                    0.9,
                );
            }
        }
    }
    for q in corners {
        let (lo, hi) = (at(q, 0.0), at(q, 0.68));
        px::ink_line(img, lo, hi, 6.0, GOLD, 1.0);
        px::line(img, (lo.0 - 1.5, lo.1), (hi.0 - 1.5, hi.1), 1.5, WHITE, 0.9);
        px::ink_disc(img, hi, 6.5, GOLD, 1.0);
        px::glint(
            img,
            (hi.0 - 2.0, hi.1 - 2.0),
            5.0 + 2.0 * dmath::sin(t * 6.0 + q[0]),
            WHITE,
            1.0,
        );
    }

    // ---- what the ropes do to the enemy
    for h in hits {
        let hage = t - h.t;
        let big = h.kind == "world_squeeze";
        // the rope is a ball's radius further out than the ball's middle
        let q = [h.f(3), h.f(4)];
        let out = if q[0].abs() > q[1].abs() {
            [q[0].signum(), 0.0]
        } else {
            [0.0, q[1].signum()]
        };
        let rope_at = bold::at(cam, q[0] + out[0] * 0.5, q[1] + out[1] * 0.5, 0.4);
        let hs = seed_of(h);
        let life = if big { 0.45 } else { 0.3 };
        if hage >= life {
            continue;
        }
        let u = hage / life;
        let e1 = bold::ease_out(u);
        // a flashbulb
        glow_dot(
            img,
            rope_at,
            if big { 260.0 } else { 170.0 },
            WHITE,
            1.2 * (1.0 - u) * (1.0 - u),
        );
        px::ink_star(
            img,
            rope_at,
            16.0 + (if big { 110.0 } else { 60.0 }) * e1,
            6.0,
            4,
            0.0,
            WHITE,
            1.0 - u,
        );
        px::ink_star(
            img,
            rope_at,
            10.0 + (if big { 70.0 } else { 40.0 }) * e1,
            4.0,
            4,
            PI / 4.0,
            GOLD,
            1.0 - u,
        );
        px::chips(img, rope_at, hage, life, if big { 12 } else { 6 }, 70.0, hs, GOLD);
    }
}

// ---------------------------------------------------------------------------------------- JU and JL

pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    shrink(k, p, img, c);
    speck(k, p, img, c);
}

/// YOUR OWN SIZE's glass jar round the screen point `o` (the shrunk ball, `rp` pixels), `drop` pixels above its
/// place.
fn jar(img: &mut Pic, o: P2, rp: f64, drop: f64, a: f64) {
    let w = rp * 1.62;
    let base = o.1 + rp * 1.02 - drop;
    let shoulder = o.1 - rp * 1.0 - drop;
    let squash = 0.32;
    let mut shape: Vec<P2> = Vec::new();
    // the bottom rim, front half
    for i in 0..=10 {
        let ang = PI - PI * f64::from(i) / 10.0;
        shape.push((o.0 + w * dmath::cos(ang), base + w * squash * dmath::sin(ang)));
    }
    // up the right side, over the dome, down the left
    for i in 0..=14 {
        let ang = PI * f64::from(i) / 14.0;
        shape.push((o.0 + w * dmath::cos(ang), shoulder - w * 0.92 * dmath::sin(ang)));
    }
    px::poly(img, &shape, GLASS, 0.16 * a);
    let mut edge = shape.clone();
    edge.push(shape[0]);
    px::polyline(img, &edge, 5.0, INK, 0.75 * a);
    px::polyline(img, &edge, 2.5, GLASS, a);
    // the back of the rim
    let back: Vec<P2> = (0..=10)
        .map(|i| {
            let ang = PI + PI * f64::from(i) / 10.0;
            (o.0 + w * dmath::cos(ang), base + w * squash * dmath::sin(ang))
        })
        .collect();
    px::polyline(img, &back, 1.5, GLASS, 0.6 * a);
    // the light on the glass
    let dome = (o.0, shoulder);
    px::arc(img, dome, w * 0.8, 4.0, PI * 1.12, PI * 1.36, WHITE, 0.95 * a);
    px::arc(img, dome, w * 0.8, 3.0, PI * 1.42, PI * 1.47, WHITE, 0.95 * a);
    px::line(
        img,
        (o.0 - w * 0.8, shoulder + 6.0),
        (o.0 - w * 0.8, base - 12.0),
        3.0,
        WHITE,
        0.7 * a,
    );
    px::line(
        img,
        (o.0 + w * 0.72, shoulder + 14.0),
        (o.0 + w * 0.72, base - 20.0),
        1.5,
        WHITE,
        0.45 * a,
    );
    // the knob
    let knob = (o.0, shoulder - w * 0.92 - 5.0);
    px::ink_disc(img, knob, 6.5, GLASS, a);
    px::disc(img, (knob.0 - 2.0, knob.1 - 2.0), 2.0, WHITE, a);
}

fn shrink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let mut wind: Option<&Event> = None;
    let mut fire: Option<&Event> = None;
    let mut shrunk: Option<&Event> = None;
    let mut end: Option<&Event> = None;
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "fx_shrink" => wind = Some(e),
            "shrink" => {
                fire = Some(e);
                wind = None;
                shrunk = (e.i(3) == 1).then_some(e);
            }
            "shrink_end" => {
                shrunk = None;
                end = Some(e);
            }
            _ => {}
        }
    }
    let col = GLASS;

    // ---- the wind-up: how far it reaches, and the breath it takes
    if let Some(e) = wind {
        let (age, secs, reach) = (t - e.t, e.f(3), e.f(4));
        if age < secs {
            let u = age / secs;
            for j in 0..36 {
                let ang = f64::from(j) * TAU / 36.0 + t * 0.7;
                let q = bold::at(
                    cam,
                    c.pos[0] + reach * dmath::cos(ang),
                    c.pos[1] + reach * dmath::sin(ang),
                    0.04,
                );
                px::disc(img, q, 3.4, INK, 0.6);
                px::disc(img, q, 2.2, col, 0.5 + 0.5 * u);
            }
            if let Some((me, rp)) = c.me {
                for j in 0..3 {
                    let w = (u * 2.0 + f64::from(j) / 3.0).rem_euclid(1.0);
                    px::ink_ring(img, me, rp * (2.7 - 1.6 * w), 2.0 + 2.0 * w, col, w);
                }
                px::glint(img, (me.0, me.1 - rp * 0.2), 6.0 + 14.0 * u, WHITE, 1.0);
            }
        }
    }

    // ---- the moment it goes off
    if let Some(e) = fire {
        let age = t - e.t;
        let hit = e.i(3) == 1;
        let seed = seed_of(e);
        if !hit && age < 0.3 {
            if let Some((me, rp)) = c.me {
                let u = age / 0.3;
                px::ink_ring(
                    img,
                    me,
                    rp * (1.0 + 5.0 * bold::ease_out(u)),
                    4.0 * (1.0 - u),
                    col,
                    1.0 - u,
                );
            }
        } else if hit && let Some((o, rp)) = c.foe {
            if age < 0.5 {
                // the jar comes down over it
                let fall = 1.0 - (age / 0.12).min(1.0);
                jar(img, o, rp, 260.0 * fall * fall, 1.0);
                if age > 0.12 {
                    let u = (age - 0.12) / 0.38;
                    let foot = (o.0, o.1 + rp * 1.02);
                    px::ink_ring(
                        img,
                        foot,
                        20.0 + 110.0 * bold::ease_out(u),
                        4.0 * (1.0 - u),
                        WHITE,
                        1.0 - u,
                    );
                    for j in 0..5u64 {
                        let ang = px::rnd(seed, j) * TAU;
                        px::glint(
                            img,
                            (o.0 + rp * 2.2 * dmath::cos(ang), o.1 - rp + rp * 1.6 * dmath::sin(ang)),
                            12.0 * (1.0 - u),
                            WHITE,
                            1.0 - u,
                        );
                    }
                    smoke(img, foot, age - 0.12, 0.38, 6, 90.0, seed);
                }
            }
        }
    }

    // ---- while it is small
    if let (Some(e), Some((o, rp))) = (shrunk, c.foe) {
        let (age, secs) = (t - e.t, e.f(4));
        if age < secs {
            let left = 1.0 - age / secs;
            let last = left * secs < c.beat;
            let blink = if last { 0.5 + 0.5 * dmath::sin(t * 26.0) } else { 1.0 };
            if age >= 0.5 {
                jar(img, o, rp, 0.0, blink.max(0.55));
            }
            let knob = (o.0, o.1 - rp * 1.0 - rp * 1.62 * 0.92 - 5.0);
            px::ink_arc(img, knob, 13.0, 3.5, -PI / 2.0, -PI / 2.0 + TAU * left, CANARY, 1.0);
        }
    }

    // ---- and when it wears off
    if let (Some(e), Some((o, rp))) = (end, c.foe) {
        let age = t - e.t;
        let seed = seed_of(e);
        if age < 0.45 {
            let u = age / 0.45;
            let e1 = bold::ease_out(u);
            // the glass goes
            px::chips(img, (o.0, o.1 - rp), age, 0.45, 18, 150.0, seed, GLASS);
            px::chips(img, (o.0, o.1 - rp), age, 0.45, 10, 90.0, seed + 5, WHITE);
            px::ink_star(
                img,
                (o.0, o.1 - rp * 0.6),
                20.0 + 100.0 * e1,
                8.0,
                9,
                seed as f64,
                WHITE,
                1.0 - u,
            );
            for j in 0..6u64 {
                let ang = px::rnd(seed, j + 20) * TAU;
                let far = rp * 2.6 * e1;
                px::glint(
                    img,
                    (o.0 + far * dmath::cos(ang), o.1 - rp * 0.6 + far * dmath::sin(ang)),
                    12.0 * (1.0 - u),
                    WHITE,
                    1.0 - u,
                );
            }
        }
    }
}

// ---- SMALL WORLD's laps (every look, and the plain one)

/// The Soprillo's laps of the small ring: the streak it drags round its circle, and its clip of the enemy on the
/// way past.
pub(super) fn orbit(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let Some((e, _, _, _)) = world_now(p, k, t) else {
        return;
    };
    let (close, hold, spin) = (e.f(3), e.f(4), e.f(8));
    let age = t - e.t;
    if spin != 0.0
        && age > 0.25 * close
        && age < close + hold
        && let Some((me, rp)) = c.me
    {
        let r = dmath::hypot(c.pos[0], c.pos[1]);
        let th = dmath::atan2(c.pos[1], c.pos[0]);
        // it comes up to speed as the ropes close, and the streak grows with it
        let up = ((age - 0.25 * close) / (0.75 * close)).clamp(0.0, 1.0);
        let out = ((close + hold - age) / 0.2).clamp(0.0, 1.0);
        let long = 4.2 * up * out;
        if r > 0.2 && long > 0.05 {
            let at = |ph: f64, side: f64| {
                let a = th - spin * ph;
                let rr = r + side;
                bold::at(cam, rr * dmath::cos(a), rr * dmath::sin(a), 0.5)
            };
            let half = |ph: f64| 0.42 * dmath::pow((1.0 - ph / long).max(0.0), 0.7);
            let n = 36;
            let ribbon = |k_w: f64| -> Vec<P2> {
                let mut pts: Vec<P2> = (0..=n)
                    .map(|i| f64::from(i) / f64::from(n) * long)
                    .map(|ph| at(ph, half(ph) * k_w))
                    .collect();
                pts.extend(
                    (0..=n)
                        .rev()
                        .map(|i| f64::from(i) / f64::from(n) * long)
                        .map(|ph| at(ph, -half(ph) * k_w)),
                );
                pts
            };
            let mut m = Masked {
                img: &mut *img,
                holes: holes(c),
            };
            let outer = ribbon(1.0);
            let mut edge = outer.clone();
            edge.push(outer[0]);
            let mid: Vec<P2> = (0..=n).map(|i| at(f64::from(i) / f64::from(n) * long, 0.0)).collect();
            super::attacks::glow_pts(&mut m, &mid, rp * 1.1, CANARY, 0.6);
            px::polyline(&mut m, &edge, 4.0, INK, 0.85);
            px::poly(&mut m, &outer, CANARY, 0.95);
            px::poly(&mut m, &ribbon(0.45), WHITE, 0.95);
            // the copies of itself it leaves behind
            for j in 1..=5 {
                let ph = long * f64::from(j) / 6.5;
                let q = at(ph, 0.0);
                let a = 0.8 - 0.13 * f64::from(j);
                px::ring(&mut m, q, rp * (1.0 - 0.09 * f64::from(j)), 3.0, WHITE, a);
                px::ring(&mut m, q, rp * (1.0 - 0.09 * f64::from(j)) + 2.5, 1.5, INK, 0.6 * a);
            }
            // the air in front of it
            let ahead = at(-0.3, 0.0);
            let (dx, dy) = (ahead.0 - me.0, ahead.1 - me.1);
            let ang = dmath::atan2(dy, dx);
            px::ink_arc(&mut m, me, rp * 1.3, 4.0, ang - 0.9, ang + 0.9, WHITE, up * out);
        }
    }
    // the clip on the way past
    for ev in recent(p, k, t, 0.3) {
        let a = t - ev.t;
        if ev.kind != "fx_orbit" || a >= 0.24 {
            continue;
        }
        let at = [ev.f(3), ev.f(4)];
        let d = sdir(cam, at, [ev.f(5), ev.f(6)], 0.5);
        let o = c.foe.map_or(bold::at(cam, at[0], at[1], 0.5), |b| b.0);
        let rp = c.foe.map_or(60.0, |b| b.1);
        let u = a / 0.24;
        let e1 = bold::ease_out(u);
        let reach = rp * (1.2 + 1.3 * e1);
        let (p0, p1) = (
            (o.0 - d.0 * reach, o.1 - d.1 * reach),
            (o.0 + d.0 * reach, o.1 + d.1 * reach),
        );
        let w = 9.0 * (1.0 - u) + 1.5;
        let (nx, ny) = (-d.1, d.0);
        let slash = [p0, (o.0 + nx * w, o.1 + ny * w), p1, (o.0 - nx * w, o.1 - ny * w)];
        px::polyline(
            img,
            &[slash[0], slash[1], slash[2], slash[3], slash[0]],
            3.0,
            INK,
            0.8 * (1.0 - u),
        );
        px::poly(img, &slash, WHITE, 1.0 - u);
        px::ink_star(img, o, 14.0 + 40.0 * e1, 6.0, 6, seed_of(ev) as f64, CANARY, 1.0 - u);
        sparks(
            img,
            p1,
            a,
            0.24,
            8,
            420.0,
            seed_of(ev),
            CANARY,
            dmath::atan2(d.1, d.0),
            0.9,
            300.0,
        );
    }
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
