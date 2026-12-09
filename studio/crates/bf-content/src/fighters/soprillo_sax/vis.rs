//! SOPRILLO SAX's looks (page 2 of its brainstorm): a few treatments for each picked attack, switched by a lab code
//! `J` + the attack's letter + a digit in the fight's pair rule `lab` (`JA2`: RUN RINGS, look 2). A look only
//! changes the picture: the fight, its events and its sound are the same. With a look on, the plain drawing of
//! that attack in `lab.rs` stands back ([`takes`]).
//!
//! This file holds the shared kit (glows, bolts, sparks, flames) and RUN RINGS (`JA`), the jab (`JS`) and COMES
//! RIGHT BACK (`JB`); `vis2.rs` holds YOUR OWN SIZE (`JU`), SMALL WORLD (`JV`) and 33 CENTIMETRES (`JL`).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self, floor};
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::A;

use super::look::CANARY;

/// Which look each attack wears (0: the plain one).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Looks {
    pub a: u8,
    pub s: u8,
    pub b: u8,
    pub u: u8,
    pub v: u8,
    pub l: u8,
}

/// The looks this fight asks for.
pub(super) fn looks(p: &PictureCtx) -> Looks {
    let mut lk = Looks::default();
    if let Some(Value::List(codes)) = p.rec.rules.get("lab") {
        for c in codes {
            let Value::Str(s) = c else { continue };
            let b = s.as_bytes();
            if b.len() == 3 && b[0] == b'J' && b[2].is_ascii_digit() {
                let n = b[2] - b'0';
                match b[1] {
                    b'A' => lk.a = n,
                    b'S' => lk.s = n,
                    b'B' => lk.b = n,
                    b'U' => lk.u = n,
                    b'V' => lk.v = n,
                    b'L' => lk.l = n,
                    _ => {}
                }
            }
        }
    }
    lk
}

/// Whether a look draws this event's attack, so the plain drawing leaves it alone.
pub(super) fn takes(lk: Looks, kind: &str) -> bool {
    match kind {
        "fx_lap" | "fx_lap_pt" | "ring_snap" | "ring_break" => lk.a > 0,
        "fx_dart" => lk.s > 0,
        "spring" | "spring_end" => lk.b > 0,
        "fx_shrink" | "shrink" | "shrink_end" => lk.u > 0,
        "world" | "world_end" | "world_squeeze" | "world_zap" => lk.v > 0,
        "tiny" | "fx_zip" | "tiny_end" | "mark" | "marks_pop" | "wire" | "wire_hit" => lk.l > 0,
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------- the kit

pub(super) const WHITE: V3 = bold::WHITE;
pub(super) const INK: V3 = bold::INK;
pub(super) const ELEC: V3 = [90.0, 215.0, 255.0];
pub(super) const FIRE_OUT: V3 = [255.0, 84.0, 28.0];
pub(super) const FIRE_MID: V3 = [255.0, 168.0, 36.0];
pub(super) const FIRE_IN: V3 = [255.0, 244.0, 170.0];
pub(super) const RED: V3 = [255.0, 60.0, 56.0];
pub(super) const PINK: V3 = [255.0, 96.0, 190.0];
const TAN: V3 = [222.0, 176.0, 98.0];
const TAN_DARK: V3 = [118.0, 78.0, 38.0];
const TAN_LIGHT: V3 = [255.0, 232.0, 176.0];
const SMOKE: V3 = [72.0, 62.0, 84.0];

pub(super) type P2 = (f64, f64);

/// What every look's drawing needs to know about the frame.
pub(super) struct Cx<'a> {
    pub cam: &'a Cam,
    pub t: f64,
    /// The frame's number, for flicker.
    pub fr: u64,
    pub beat: f64,
    /// The fighters on the screen: centre and radius in pixels (the Soprillo, the enemy).
    pub me: Option<(P2, f64)>,
    pub foe: Option<(P2, f64)>,
    /// And in the ring.
    pub pos: [f64; 2],
    pub fpos: [f64; 2],
    /// Pixels to a ring unit, where the Soprillo stands.
    pub ppu: f64,
}

pub(super) fn seed_of(e: &Event) -> u64 {
    (e.t * 1000.0) as u64
}

/// A soft line of added light from `p` to `q`, `w` pixels to its edge.
pub(super) fn glow<S: Surface + ?Sized>(s: &mut S, p: P2, q: P2, w: f64, col: V3, a: f64) {
    if !(w > 0.0 && a > 0.0 && p.0.is_finite() && p.1.is_finite() && q.0.is_finite() && q.1.is_finite()) {
        return;
    }
    let (sw, sh) = s.size();
    let x0 = (p.0.min(q.0) - w).floor().max(0.0) as i32;
    let y0 = (p.1.min(q.1) - w).floor().max(0.0) as i32;
    let x1 = (p.0.max(q.0) + w).ceil().min(sw as f64 - 1.0) as i32;
    let y1 = (p.1.max(q.1) + w).ceil().min(sh as f64 - 1.0) as i32;
    let (vx, vy) = (q.0 - p.0, q.1 - p.1);
    let l2 = (vx * vx + vy * vy).max(1e-9);
    for y in y0..=y1 {
        let cy = f64::from(y) + 0.5;
        for x in x0..=x1 {
            let cx = f64::from(x) + 0.5;
            let u = (((cx - p.0) * vx + (cy - p.1) * vy) / l2).clamp(0.0, 1.0);
            let d = dmath::hypot(cx - p.0 - u * vx, cy - p.1 - u * vy);
            if d < w {
                let v = 1.0 - d / w;
                s.add(x, y, col, a * v * v);
            }
        }
    }
}

pub(super) fn glow_pts<S: Surface + ?Sized>(s: &mut S, pts: &[P2], w: f64, col: V3, a: f64) {
    for pair in pts.windows(2) {
        glow(s, pair[0], pair[1], w, col, a);
    }
}

pub(super) fn glow_dot<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, col: V3, a: f64) {
    glow(s, c, c, r, col, a);
}

/// A tube of light: a halo, the colour, and a white core.
pub(super) fn neon<S: Surface + ?Sized>(s: &mut S, pts: &[P2], w: f64, col: V3, a: f64) {
    glow_pts(s, pts, w * 3.2, col, 0.45 * a);
    px::polyline(s, pts, w + 2.0, INK, 0.55 * a);
    px::polyline(s, pts, w, col, a);
    px::polyline(s, pts, (w * 0.4).max(1.2), WHITE, a);
}

/// A jagged bolt from `p` to `q`: `n` pieces thrown up to `amp` pixels off the line, pinned at both ends.
pub(super) fn bolt(p: P2, q: P2, seed: u64, amp: f64, n: usize) -> Vec<P2> {
    let (vx, vy) = (q.0 - p.0, q.1 - p.1);
    let l = dmath::hypot(vx, vy).max(1e-6);
    let (nx, ny) = (-vy / l, vx / l);
    (0..=n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let off = (px::rnd(seed, i as u64) - 0.5) * 2.0 * amp * dmath::sin(PI * u);
            (p.0 + vx * u + nx * off, p.1 + vy * u + ny * off)
        })
        .collect()
}

/// A bolt of electricity, drawn.
#[allow(clippy::too_many_arguments)]
pub(super) fn zap<S: Surface + ?Sized>(s: &mut S, p: P2, q: P2, seed: u64, amp: f64, w: f64, col: V3, a: f64) {
    let n = ((dmath::hypot(q.0 - p.0, q.1 - p.1) / 16.0) as usize).clamp(3, 14);
    let pts = bolt(p, q, seed, amp, n);
    glow_pts(s, &pts, w * 3.5, col, 0.5 * a);
    px::polyline(s, &pts, w + 2.0, INK, 0.6 * a);
    px::polyline(s, &pts, w, col, a);
    px::polyline(s, &pts, (w * 0.45).max(1.0), WHITE, a);
}

/// `n` sparks thrown from `c` `age` seconds ago: bright streaks that fly out round the direction `a0` (within
/// `spread` radians), slow, and fall with `grav` (pixels a second squared; negative rises).
#[allow(clippy::too_many_arguments)]
pub(super) fn sparks<S: Surface + ?Sized>(
    s: &mut S,
    c: P2,
    age: f64,
    life: f64,
    n: u64,
    speed: f64,
    seed: u64,
    col: V3,
    a0: f64,
    spread: f64,
    grav: f64,
) {
    if age < 0.0 || age >= life {
        return;
    }
    let at = |i: u64, tt: f64| {
        let ang = a0 + (px::rnd(seed, i * 3) - 0.5) * spread;
        let v = speed * (0.35 + 0.65 * px::rnd(seed, i * 3 + 1));
        // drag: it covers most of its way early
        let d = v * life * (1.0 - (1.0 - tt / life) * (1.0 - tt / life)) * 0.5;
        (
            c.0 + dmath::cos(ang) * d,
            c.1 + dmath::sin(ang) * d * 0.8 + 0.5 * grav * tt * tt,
        )
    };
    let fade = 1.0 - age / life;
    for i in 0..n {
        let own = 0.6 + 0.4 * px::rnd(seed, i * 3 + 2);
        if age > life * own {
            continue;
        }
        let (p1, p0) = (at(i, age), at(i, (age - 0.04).max(0.0)));
        px::line(s, p0, p1, 3.0, INK, 0.5 * fade);
        px::line(s, p0, p1, 2.0, col, fade);
        px::disc(s, p1, 1.5, WHITE, fade);
    }
}

/// A flame standing on `base`: `h` pixels tall, `w` wide, licking with `ph`.
pub(super) fn flame<S: Surface + ?Sized>(s: &mut S, base: P2, h: f64, w: f64, ph: f64, a: f64) {
    if !(h > 1.0 && w > 1.0) {
        return;
    }
    let tongue = |k: f64, lean: f64| -> Vec<P2> {
        let (hh, ww) = (h * k, w * k);
        let sway = ww * 0.45 * dmath::sin(ph + lean);
        let y = base.1 + (1.0 - k) * 1.5;
        vec![
            (base.0 - ww * 0.5, y),
            (base.0 - ww * 0.56 + sway * 0.2, y - hh * 0.3),
            (base.0 - ww * 0.2 + sway * 0.6, y - hh * 0.72),
            (base.0 + sway, y - hh),
            (base.0 + ww * 0.24 + sway * 0.5, y - hh * 0.62),
            (base.0 + ww * 0.56 + sway * 0.2, y - hh * 0.28),
            (base.0 + ww * 0.5, y),
        ]
    };
    let outer = tongue(1.0, 0.0);
    let mut edge = outer.clone();
    edge.push(outer[0]);
    px::polyline(s, &edge, 3.0, INK, 0.8 * a);
    px::poly(s, &outer, FIRE_OUT, a);
    px::poly(s, &tongue(0.68, 0.9), FIRE_MID, a);
    px::poly(s, &tongue(0.36, 1.7), FIRE_IN, a);
}

/// Puffs of smoke that rise from round `c` and thin out.
pub(super) fn smoke<S: Surface + ?Sized>(s: &mut S, c: P2, age: f64, life: f64, n: u64, reach: f64, seed: u64) {
    if age < 0.0 || age >= life {
        return;
    }
    let u = age / life;
    for i in 0..n {
        let ang = px::rnd(seed, i * 2 + 40) * TAU;
        let far = reach * (0.3 + 0.7 * px::rnd(seed, i * 2 + 41)) * bold::ease_out(u);
        let q = (c.0 + dmath::cos(ang) * far, c.1 + dmath::sin(ang) * far * 0.45 - 46.0 * u);
        let r = 5.0 + 11.0 * u + 4.0 * px::rnd(seed, i + 90);
        px::disc(s, q, r + 1.5, INK, 0.3 * (1.0 - u));
        px::disc(s, q, r, SMOKE, 0.5 * (1.0 - u));
    }
}

/// Rays that shoot out of `c`: thin wedges from `r0` to `r1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn rays<S: Surface + ?Sized>(s: &mut S, c: P2, r0: f64, r1: f64, n: usize, rot: f64, w: f64, col: V3, a: f64) {
    for i in 0..n {
        let ang = rot + TAU * i as f64 / n as f64;
        let (cs, sn) = (dmath::cos(ang), dmath::sin(ang));
        let (p0, p1) = ((c.0 + cs * r0, c.1 + sn * r0), (c.0 + cs * r1, c.1 + sn * r1));
        let wedge = [(p0.0 - sn * w, p0.1 + cs * w), p1, (p0.0 + sn * w, p0.1 - cs * w)];
        px::line(s, p0, p1, 3.0, INK, 0.6 * a);
        px::poly(s, &wedge, col, a);
    }
}

/// Points every `step` pixels along a line, each with the line's direction there.
pub(super) fn walk(pts: &[P2], step: f64) -> Vec<(P2, P2)> {
    let mut out = Vec::new();
    let mut need = 0.0;
    for pair in pts.windows(2) {
        let (vx, vy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        let l = dmath::hypot(vx, vy);
        if l < 1e-6 {
            continue;
        }
        let d = (vx / l, vy / l);
        while need <= l {
            out.push(((pair[0].0 + d.0 * need, pair[0].1 + d.1 * need), d));
            need += step;
        }
        need -= l;
    }
    out
}

/// The screen direction of the ring direction `d` at the ring point `p`.
pub(super) fn sdir(cam: &Cam, p: [f64; 2], d: [f64; 2], y: f64) -> P2 {
    let a = bold::at(cam, p[0], p[1], y);
    let b = bold::at(cam, p[0] + d[0] * 0.3, p[1] + d[1] * 0.3, y);
    let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-6);
    ((b.0 - a.0) / l, (b.1 - a.1) / l)
}

fn ball(d: Option<&DrawnBall>) -> Option<(P2, f64)> {
    d.map(|d| (d.s, d.rp))
}

pub(super) fn cx<'a>(k: usize, p: &PictureCtx, f: &FrameCtx<'a>, drawn: &[DrawnBall]) -> Cx<'a> {
    let pos = f.fs[k].p;
    Cx {
        cam: f.cam,
        t: f.t.min(p.t_ko),
        fr: f.f as u64,
        beat: p.show.grid.beat,
        me: ball(drawn.iter().find(|d| d.k == k)),
        foe: ball(drawn.iter().find(|d| d.k == 1 - k)),
        pos,
        fpos: f.fs[1 - k].p,
        ppu: bold::px_per_unit(f.cam, pos[0], pos[1], 0.0),
    }
}

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

// ---------------------------------------------------------------------------------------- the floor

/// The looks' marks on the floor.
pub(super) fn canvas(lk: Looks, k: usize, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
    let t = c.t.min(p.t_ko);
    for e in recent(p, k, t, 9.0) {
        let age = t - e.t;
        match e.kind.as_str() {
            "ring_snap" if lk.a >= 2 && e.i(6) == 1 && age < 1.4 => {
                // the burn it leaves
                let (x, z) = (e.f(3), e.f(4));
                if age < 0.35 {
                    let tint = if lk.a == 2 { [0.5, 1.1, 1.5] } else { [1.5, 0.9, 0.2] };
                    floor::disc(ic, c, x, z, 1.5, tint, 1.2 * (1.0 - age / 0.35));
                }
                floor::ring(ic, c, x, z, 0.66, 0.16, [-0.6, -0.6, -0.5], 0.9 * (1.0 - age / 1.4));
            }
            _ => {}
        }
    }
    super::vis2::canvas(lk, k, p, ic, c, t);
}

// ---------------------------------------------------------------------------------------- the marks

/// Everything the looks draw over the picture.
pub(super) fn ink(lk: Looks, k: usize, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    if lk == Looks::default() {
        return;
    }
    let c = cx(k, p, f, drawn);
    // SMALL WORLD goes first: it changes the light the others are drawn in
    super::vis2::world(lk, k, p, img, &c);
    if lk.a > 0 {
        rings(lk.a, k, p, img, &c);
    }
    if lk.b > 0 {
        bounce(lk.b, k, p, img, &c);
    }
    if lk.s > 0 {
        jab(lk.s, k, p, img, &c);
    }
    super::vis2::ink(lk, k, p, img, &c);
}

// ---- JA: RUN RINGS

/// The line it has drawn, in the look's style.
fn ring_line(look: u8, img: &mut Pic, c: &Cx, line: &[P2], hot: f64, seed: u64) {
    if line.len() < 2 {
        return;
    }
    match look {
        1 => {
            // a rope: braided, with a hard light on it
            px::polyline(img, line, 10.0, INK, 1.0);
            px::polyline(img, line, 7.0, TAN, 1.0);
            for (i, (q, d)) in walk(line, 9.0).iter().enumerate() {
                let (nx, ny) = (-d.1, d.0);
                let a = (q.0 + nx * 3.2 - d.0 * 2.6, q.1 + ny * 3.2 - d.1 * 2.6);
                let b = (q.0 - nx * 3.2 + d.0 * 2.6, q.1 - ny * 3.2 + d.1 * 2.6);
                px::line(img, a, b, 2.0, TAN_DARK, 0.9);
                if i % 2 == 0 {
                    px::disc(img, (q.0 + nx * 1.4, q.1 + ny * 1.4 - 1.0), 1.3, TAN_LIGHT, 0.9);
                }
            }
            if hot > 0.0 {
                px::polyline(img, line, 3.0, WHITE, hot);
            }
        }
        2 => {
            // a live wire: the arc never sits still
            px::polyline(img, line, 6.0, INK, 0.85);
            for strand in 0..2u64 {
                let amp = if strand == 0 { 5.5 } else { 9.0 } * (1.0 + hot);
                let pts: Vec<P2> = walk(line, 13.0)
                    .iter()
                    .enumerate()
                    .map(|(i, (q, d))| {
                        let off = (px::rnd(seed + c.fr * 7 + strand * 131, i as u64) - 0.5) * 2.0 * amp;
                        (q.0 - d.1 * off, q.1 + d.0 * off)
                    })
                    .collect();
                if strand == 0 {
                    glow_pts(img, &pts, 13.0, ELEC, 0.5);
                    px::polyline(img, &pts, 4.5, ELEC, 1.0);
                    px::polyline(img, &pts, 2.0, WHITE, 1.0);
                } else {
                    px::polyline(img, &pts, 1.5, WHITE, 0.75);
                }
            }
            // sparks jump off it
            let spots = walk(line, 31.0);
            for j in 0..spots.len().min(40) {
                if px::rnd(seed + c.fr * 13, j as u64 + 500) < 0.13 {
                    let q = spots[j].0;
                    px::glint(img, (q.0, q.1 - 3.0), 7.0 + 5.0 * px::rnd(c.fr, j as u64), WHITE, 1.0);
                }
            }
        }
        _ => {
            // a line of fire: the floor burns where it ran
            px::polyline(img, line, 9.0, [58.0, 22.0, 22.0], 0.9);
            px::polyline(img, line, 4.0, FIRE_MID, 1.0);
            px::polyline(img, line, 1.6, FIRE_IN, 1.0);
            let spots = walk(line, 15.0);
            let n = spots.len();
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&i, &j| spots[i].0.1.total_cmp(&spots[j].0.1));
            for i in order {
                // the newest stretch is only catching
                let from_head = (n - 1 - i) as f64 * 15.0;
                let grown = (0.25 + 0.75 * (from_head / 110.0).min(1.0)) * (1.0 + 2.4 * hot);
                let flick = 0.7 + 0.6 * px::rnd(seed + c.fr / 2, i as u64);
                let q = spots[i].0;
                flame(img, q, 26.0 * grown * flick, 13.0, c.t * 13.0 + i as f64 * 1.7, 1.0);
            }
        }
    }
}

fn rings(look: u8, k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let mut lap: Option<(f64, Vec<[f64; 2]>, [f64; 2], f64)> = None;
    let mut gone: Option<(f64, Vec<[f64; 2]>)> = None;
    let mut snap: Option<(&Event, Vec<[f64; 2]>)> = None;
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "fx_lap" => {
                lap = Some((e.t, Vec::new(), [e.f(6), e.f(7)], e.f(4)));
                gone = None;
            }
            "fx_lap_pt" => {
                if let Some(l) = &mut lap {
                    l.1.push([e.f(3), e.f(4)]);
                }
            }
            "ring_snap" => snap = Some((e, lap.take().map(|l| l.1).unwrap_or_default())),
            "ring_break" => {
                if let Some(l) = lap.take() {
                    gone = Some((e.t, l.1));
                }
            }
            _ => {}
        }
    }
    let col = match look {
        1 => TAN,
        2 => ELEC,
        _ => FIRE_MID,
    };

    // ---- the ring going shut
    if let Some((e, pts)) = &snap {
        let age = t - e.t;
        let (x, z, r, hit) = (e.f(3), e.f(4), e.f(5), e.i(6) == 1);
        let seed = seed_of(e);
        let at = bold::at(cam, x, z, 0.5);
        let floor_at = bold::at(cam, x, z, 0.05);
        if age < 0.6 && pts.len() > 2 {
            let u = bold::ease_out((age / 0.14).min(1.0));
            let tight = if hit { 0.64 / r.max(0.3) } else { 0.12 };
            // the rope overshoots and settles; the others just close
            let wob = if look == 1 { 0.08 * dmath::sin(age * 46.0) * (1.0 - (age / 0.6)) } else { 0.0 };
            let s = 1.0 + (tight - 1.0) * u + wob * u;
            let line: Vec<P2> = pts
                .iter()
                .chain(pts.first())
                .map(|q| bold::at(cam, x + (q[0] - x) * s, z + (q[1] - z) * s, 0.06))
                .collect();
            let gone_at = if hit { 0.5 } else { 0.3 };
            if age < gone_at {
                let hot = if look == 1 {
                    (1.0 - age / 0.2).max(0.0)
                } else {
                    dmath::sin(PI * (age / 0.36).min(1.0))
                };
                ring_line(look, img, c, &line, hot, seed);
            } else if !hit {
                smoke(img, floor_at, age - 0.3, 0.3, 5, 30.0, seed);
            }
        }
        if hit {
            match look {
                1 => {
                    // the crack of the rope, and dust off the floor
                    if age > 0.1 && age < 0.45 {
                        let w = (age - 0.1) / 0.35;
                        px::ink_ring(img, at, 26.0 + 110.0 * bold::ease_out(w), 6.0 * (1.0 - w), WHITE, 1.0 - w);
                        rays(img, at, 30.0 + 60.0 * w, 60.0 + 130.0 * bold::ease_out(w), 10, seed as f64, 5.0 * (1.0 - w), WHITE, 1.0 - w);
                        px::chips(img, at, age - 0.1, 0.35, 14, 110.0, seed, TAN);
                    }
                    if age > 0.1 {
                        smoke(img, floor_at, age - 0.1, 0.7, 9, 120.0, seed);
                    }
                }
                2 => {
                    // the whole ring earths through what is inside it
                    if age > 0.05 && age < 0.34 && pts.len() > 2 {
                        let fade = 1.0 - (age - 0.05) / 0.29;
                        for j in 0..7usize {
                            let q = pts[j * pts.len() / 7];
                            let from = bold::at(cam, x + (q[0] - x) * 0.8, z + (q[1] - z) * 0.8, 0.06);
                            zap(img, from, at, seed + c.fr * 17 + j as u64, 16.0, 3.5, ELEC, fade);
                        }
                    }
                    if age < 0.14 {
                        let w = age / 0.14;
                        glow_dot(img, at, 210.0, WHITE, 1.1 * (1.0 - w));
                        px::ink_star(img, at, 40.0 + 110.0 * w, 16.0, 9, seed as f64, WHITE, 1.0 - w);
                    }
                    if age > 0.08 {
                        sparks(img, at, age - 0.08, 0.55, 22, 520.0, seed, ELEC, 0.0, TAU, 900.0);
                        px::ink_ring(img, at, 20.0 + 150.0 * bold::ease_out(((age - 0.08) / 0.3).min(1.0)), 5.0 * (1.0 - (age - 0.08) / 0.3).max(0.0), ELEC, (1.0 - (age - 0.08) / 0.3).max(0.0));
                    }
                    // and it keeps crawling over the enemy for a moment
                    if age > 0.2
                        && age < 0.75
                        && let Some((o, rp)) = c.foe
                    {
                        for j in 0..3u64 {
                            let a0 = px::rnd(seed + c.fr * 3, j) * TAU;
                            let a1 = a0 + 1.2 + px::rnd(seed + c.fr * 5, j);
                            let from = (o.0 + rp * dmath::cos(a0), o.1 + rp * dmath::sin(a0));
                            let to = (o.0 + rp * dmath::cos(a1), o.1 + rp * dmath::sin(a1));
                            zap(img, from, to, seed + c.fr * 29 + j, 9.0, 2.0, ELEC, 1.0 - (age - 0.2) / 0.55);
                        }
                    }
                }
                _ => {
                    // it goes up
                    if age > 0.08 && age < 0.62 {
                        let w = (age - 0.08) / 0.54;
                        let env = dmath::sin(PI * w.sqrt());
                        let lick = c.t * 15.0;
                        for (dx, k2, ph) in [(-34.0, 0.62, 1.3), (34.0, 0.7, 2.9), (0.0, 1.0, 0.0)] {
                            flame(img, (floor_at.0 + dx, floor_at.1 + 6.0), 230.0 * env * k2, 78.0 * k2 * (0.6 + 0.4 * env), lick + ph, 1.0);
                        }
                        glow_dot(img, at, 170.0, FIRE_MID, 0.8 * env);
                        px::ink_ring(img, floor_at, 30.0 + 170.0 * bold::ease_out(w), 6.0 * (1.0 - w), FIRE_MID, 1.0 - w);
                    }
                    if age > 0.1 {
                        sparks(img, (at.0, at.1 - 30.0), age - 0.1, 0.9, 20, 300.0, seed, FIRE_MID, -PI / 2.0, 1.9, -520.0);
                        smoke(img, (at.0, at.1 - 40.0), age - 0.4, 0.8, 8, 70.0, seed);
                    }
                }
            }
        }
    }

    // ---- the line it is drawing
    if let Some((t0, pts, centre, r)) = &lap {
        // where the ring will close
        for j in 0..18 {
            let a = f64::from(j) * TAU / 18.0 + t * 0.9;
            let q = bold::at(cam, centre[0] + r * dmath::cos(a), centre[1] + r * dmath::sin(a), 0.04);
            px::disc(img, q, 3.2, INK, 0.5);
            px::disc(img, q, 2.0, col, 0.9);
        }
        if !pts.is_empty() {
            let mut line: Vec<P2> = pts.iter().map(|q| bold::at(cam, q[0], q[1], 0.05)).collect();
            line.push(bold::at(cam, c.pos[0], c.pos[1], 0.05));
            let seed = (*t0 * 1000.0) as u64;
            ring_line(look, img, c, &line, 0.0, seed);
            let (q0, head) = (line[0], line[line.len() - 1]);
            let pulse = 0.5 + 0.5 * dmath::sin(t * 14.0);
            match look {
                1 => {
                    // the knot it has to get back to
                    px::ink_ring(img, q0, 9.0 + 2.0 * pulse, 4.0, TAN, 1.0);
                    px::disc(img, q0, 3.0, TAN_LIGHT, 1.0);
                }
                2 => {
                    px::ink_disc(img, q0, 6.0, WHITE, 1.0);
                    px::ring(img, q0, 11.0 + 4.0 * pulse, 2.5, ELEC, 1.0);
                    for j in 0..3u64 {
                        let a = px::rnd(c.fr, j + 70) * TAU;
                        let far = (head.0 + 30.0 * dmath::cos(a), head.1 + 18.0 * dmath::sin(a));
                        zap(img, head, far, c.fr * 3 + j, 7.0, 1.8, ELEC, 0.9);
                    }
                    px::glint(img, head, 13.0, WHITE, 1.0);
                }
                _ => {
                    px::ink_disc(img, q0, 6.0 + 2.0 * pulse, FIRE_MID, 1.0);
                    px::disc(img, q0, 2.5, FIRE_IN, 1.0);
                    // the head of the fire spits
                    let back = if line.len() > 1 {
                        let b = line[line.len() - 2];
                        dmath::atan2(b.1 - head.1, b.0 - head.0)
                    } else {
                        0.0
                    };
                    sparks(img, head, 0.03 + 0.05 * (c.fr % 3) as f64, 0.22, 7, 260.0, c.fr / 3 + seed, FIRE_IN, back, 1.6, 300.0);
                    px::glint(img, head, 12.0, FIRE_IN, 1.0);
                }
            }
        }
    }
    if let Some((t0, pts)) = &gone {
        // knocked out of it: the line dies
        let age = t - t0;
        if age < 0.4 && pts.len() > 1 {
            let line: Vec<P2> = pts.iter().map(|q| bold::at(cam, q[0], q[1], 0.05)).collect();
            let a = 1.0 - age / 0.4;
            px::polyline(img, &line, 4.0, INK, 0.5 * a);
            px::polyline(img, &line, 2.0, col, a);
            if look == 3 {
                smoke(img, line[line.len() / 2], age, 0.4, 6, 60.0, (*t0 * 1000.0) as u64);
            }
        }
    }
}

// ---- JS: the jab

fn jab(look: u8, k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let mut last_dart: Option<&Event> = None;
    for e in recent(p, k, t, 0.9) {
        let age = t - e.t;
        match e.kind.as_str() {
            "fx_dart" => {
                last_dart = Some(e);
                let (q0, q1) = (bold::at(cam, e.f(3), e.f(4), 0.45), bold::at(cam, e.f(5), e.f(6), 0.45));
                let rp = c.me.map_or(0.6 * c.ppu, |m| m.1);
                match look {
                    1 if age < 0.3 => {
                        // it leaves itself behind
                        for (j, s) in [0.1, 0.36, 0.6, 0.82].iter().enumerate() {
                            let born = 0.02 * j as f64;
                            if age < born {
                                continue;
                            }
                            let a = (1.0 - (age - born) / 0.26).max(0.0) * (0.3 + 0.55 * s);
                            let q = (q0.0 + (q1.0 - q0.0) * s, q0.1 + (q1.1 - q0.1) * s);
                            px::disc(img, q, rp * (0.84 + 0.14 * s), CANARY, 0.6 * a);
                            px::ring(img, q, rp * (0.84 + 0.14 * s), 2.5, WHITE, a);
                        }
                    }
                    2 if age < 0.16 => {
                        let a = 1.0 - age / 0.16;
                        px::line(img, q0, q1, 4.0, CANARY, 0.8 * a);
                        px::line(img, q0, q1, 1.5, WHITE, a);
                    }
                    3 if age < 0.26 => {
                        // five lines, like a stave
                        let a = 1.0 - age / 0.26;
                        let l = dmath::hypot(q1.0 - q0.0, q1.1 - q0.1).max(1e-6);
                        let (nx, ny) = (-(q1.1 - q0.1) / l, (q1.0 - q0.0) / l);
                        for j in -2..=2 {
                            let off = f64::from(j) * 5.0;
                            let (a0, a1) = ((q0.0 + nx * off, q0.1 + ny * off), (q1.0 + nx * off, q1.1 + ny * off));
                            px::line(img, a0, a1, 1.6, INK, 0.8 * a);
                        }
                    }
                    _ => {}
                }
            }
            "hit" if bold::how(e) == "jab" && age < 0.34 => {
                let at = bold::at(cam, e.f(5), e.f(6), 0.5);
                let seed = seed_of(e);
                // the way the jab went
                let d = match last_dart {
                    Some(dart) if e.t - dart.t < 0.6 => sdir(cam, [dart.f(3), dart.f(4)], [dart.f(5) - dart.f(3), dart.f(6) - dart.f(4)], 0.45),
                    _ => sdir(cam, c.pos, [c.fpos[0] - c.pos[0], c.fpos[1] - c.pos[1]], 0.45),
                };
                let ang = dmath::atan2(d.1, d.0);
                let rp = c.foe.map_or(0.6 * c.ppu, |o| o.1);
                match look {
                    1 if age < 0.24 => {
                        let u = age / 0.24;
                        px::ink_ring(img, at, 8.0 + 46.0 * bold::ease_out(u), 5.0 * (1.0 - u), WHITE, 1.0 - u);
                        px::ink_ring(img, at, 4.0 + 26.0 * bold::ease_out(u), 3.0 * (1.0 - u), CANARY, 1.0 - u);
                        // the force goes through and out the far side
                        for j in -1..=1 {
                            let a = ang + f64::from(j) * 0.3;
                            let (cs, sn) = (dmath::cos(a), dmath::sin(a));
                            let r0 = rp * 1.15 + 30.0 * u;
                            let r1 = r0 + 26.0 + 30.0 * (1.0 - u);
                            px::ink_line(img, (at.0 + cs * r0, at.1 + sn * r0), (at.0 + cs * r1, at.1 + sn * r1), 3.0, WHITE, 1.0 - u);
                        }
                    }
                    2 if age < 0.22 => {
                        // a sting, clean through
                        let u = age / 0.22;
                        let out = bold::ease_out((age / 0.05).min(1.0));
                        let from = (at.0 - d.0 * rp * 1.5, at.1 - d.1 * rp * 1.5);
                        let tip = (at.0 + d.0 * rp * (0.2 + 1.9 * out), at.1 + d.1 * rp * (0.2 + 1.9 * out));
                        let (nx, ny) = (-d.1, d.0);
                        let w = 6.0 * (1.0 - u);
                        let lance = [(from.0 + nx * w, from.1 + ny * w), tip, (from.0 - nx * w, from.1 - ny * w)];
                        let mut edge = lance.to_vec();
                        edge.push(lance[0]);
                        px::polyline(img, &edge, 3.0, INK, 1.0 - u);
                        px::poly(img, &lance, CANARY, 1.0 - u);
                        px::line(img, from, tip, 2.0, WHITE, 1.0 - u);
                        px::ink_ring(img, (at.0 - d.0 * rp * 0.9, at.1 - d.1 * rp * 0.9), 6.0 + 12.0 * u, 3.0 * (1.0 - u), WHITE, 1.0 - u);
                        let far = (at.0 + d.0 * rp * 1.05, at.1 + d.1 * rp * 1.05);
                        sparks(img, far, age, 0.22, 8, 420.0, seed, CANARY, ang, 0.9, 500.0);
                    }
                    3 if age < 0.34 => {
                        // a staccato note: short, sharp, on the dot
                        let u = age / 0.34;
                        let up = 34.0 * bold::ease_out(u);
                        let a = 1.0 - u * u;
                        let h = (at.0 + 16.0, at.1 - rp * 0.9 - up);
                        rays(img, at, 14.0 + 20.0 * u, 34.0 + 46.0 * bold::ease_out(u), 6, ang, 4.0 * (1.0 - u), CANARY, 1.0 - u);
                        // the head, the stem, the flag
                        px::ink_disc(img, h, 9.0, INK, a);
                        px::disc(img, (h.0 - 2.0, h.1 - 2.0), 3.0, WHITE, 0.8 * a);
                        px::line(img, (h.0 + 8.0, h.1), (h.0 + 8.0, h.1 - 32.0), 3.0, INK, a);
                        px::polyline(img, &[(h.0 + 8.0, h.1 - 32.0), (h.0 + 20.0, h.1 - 24.0), (h.0 + 18.0, h.1 - 12.0)], 3.0, INK, a);
                        // the dot under it and the accent over it
                        px::ink_disc(img, (h.0, h.1 + 18.0), 3.5, CANARY, a);
                        px::ink_polyline(img, &[(h.0 - 12.0, h.1 - 50.0), (h.0 + 12.0, h.1 - 44.0), (h.0 - 12.0, h.1 - 38.0)], 3.0, CANARY, a);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

// ---- JB: COMES RIGHT BACK

fn bounce(look: u8, k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let mut flying: Option<&Event> = None;
    let mut last: Option<&Event> = None;
    let mut landed: Option<&Event> = None;
    for e in recent(p, k, t, 2.0) {
        match e.kind.as_str() {
            "spring" => {
                flying = Some(e);
                last = Some(e);
                landed = None;
            }
            "spring_end" => {
                flying = None;
                landed = Some(e);
            }
            _ => {}
        }
    }

    // ---- at the rope
    if let Some(e) = last {
        let age = t - e.t;
        let (x, z, dx, dz) = (e.f(3), e.f(4), e.f(5), e.f(6));
        let seed = seed_of(e);
        // the rope it hit: the nearer one, a ball's radius further out
        let on_x = x.abs() / A > z.abs() / A;
        let out = if on_x { [x.signum(), 0.0] } else { [0.0, z.signum()] };
        let rope = if on_x { x.abs() + 0.6 } else { z.abs() + 0.6 };
        let along = if on_x { z } else { x };
        let at_rope = |s: f64, push: f64, y: f64| {
            let far = rope + push;
            if on_x {
                bold::at(cam, out[0] * far, s, y)
            } else {
                bold::at(cam, s, out[1] * far, y)
            }
        };
        let hit_at = at_rope(along, 0.0, 0.5);
        let launch = sdir(cam, [x, z], [dx, dz], 0.5);
        match look {
            1 if age < 0.6 => {
                // the rope gives, throws, and rings like a string
                let amp = if age < 0.05 {
                    0.42 * (age / 0.05)
                } else {
                    0.42 * dmath::cos((age - 0.05) * 40.0) * dmath::exp(-(age - 0.05) * 7.0)
                };
                for (y, w) in [(0.22, 3.0), (0.5, 4.5)] {
                    let pts: Vec<P2> = (-8..=8)
                        .map(|i| {
                            let s = f64::from(i) / 8.0;
                            // a plucked string: sharp at the middle
                            at_rope(along + s * 1.35, amp * (1.0 - s.abs()) * (1.0 - s.abs()).sqrt(), y)
                        })
                        .collect();
                    px::polyline(img, &pts, w + 3.0, INK, 1.0);
                    px::polyline(img, &pts, w, CANARY, 1.0);
                    px::polyline(img, &pts, 1.5, WHITE, 1.0);
                }
                if age < 0.3 {
                    let u = age / 0.3;
                    let ang = dmath::atan2(launch.1, launch.0);
                    for j in -2..=2 {
                        let a = ang + f64::from(j) * 0.2;
                        let (cs, sn) = (dmath::cos(a), dmath::sin(a));
                        let r0 = 26.0 + 120.0 * bold::ease_out(u);
                        let r1 = r0 + (70.0 - 12.0 * f64::from(j).abs()) * (1.0 - u);
                        px::ink_line(img, (hit_at.0 + cs * r0, hit_at.1 + sn * r0), (hit_at.0 + cs * r1, hit_at.1 + sn * r1), 3.5 * (1.0 - u), WHITE, 1.0 - u);
                    }
                    // the twang, drawn
                    for j in 0..3 {
                        let rr = 16.0 + 12.0 * f64::from(j) + 30.0 * u;
                        let back = dmath::atan2(-launch.1, -launch.0);
                        px::ink_arc(img, hit_at, rr, 2.5, back - 0.5, back + 0.5, CANARY, (1.0 - u) * (1.0 - f64::from(j) * 0.25));
                    }
                }
            }
            2 if age < 0.6 => {
                // a pinball bumper: it flashes, and the rope's lights chase away from it
                for i in -5..=5i32 {
                    let q = at_rope(along + f64::from(i) * 0.42, 0.0, 0.52);
                    let wave = age / 0.045;
                    let on = (f64::from(i.abs()) - wave).abs() < 1.2 || (age > 0.3 && (c.fr + i.unsigned_abs() as u64).is_multiple_of(2));
                    if on {
                        glow_dot(img, q, 22.0, CANARY, 0.8);
                        px::ink_disc(img, q, 6.0, if i.abs() % 2 == 0 { CANARY } else { PINK }, 1.0);
                        px::disc(img, (q.0 - 1.5, q.1 - 1.5), 2.0, WHITE, 1.0);
                    } else {
                        px::ink_disc(img, q, 3.5, [120.0, 96.0, 140.0], (1.0 - age / 0.6).min(0.9));
                    }
                }
                if age < 0.34 {
                    let u = age / 0.34;
                    let e1 = bold::ease_out(u);
                    px::ink_ring(img, hit_at, 16.0 + 64.0 * e1, 9.0 * (1.0 - u), RED, 1.0 - u);
                    px::ink_ring(img, hit_at, 10.0 + 44.0 * e1, 7.0 * (1.0 - u), WHITE, 1.0 - u);
                    px::ink_ring(img, hit_at, 5.0 + 26.0 * e1, 5.0 * (1.0 - u), CANARY, 1.0 - u);
                    rays(img, hit_at, 20.0 + 50.0 * e1, 50.0 + 110.0 * e1, 8, seed as f64, 6.0 * (1.0 - u), CANARY, 1.0 - u);
                }
            }
            3 if age < 0.28 => {
                // it lights on the rope
                let u = age / 0.28;
                glow_dot(img, hit_at, 120.0, FIRE_MID, 0.9 * (1.0 - u));
                px::ink_star(img, hit_at, 22.0 + 70.0 * bold::ease_out(u), 9.0, 8, seed as f64, FIRE_IN, 1.0 - u);
                sparks(img, hit_at, age, 0.28, 12, 420.0, seed, FIRE_MID, dmath::atan2(launch.1, launch.0), 2.2, 500.0);
            }
            _ => {}
        }
    }

    // ---- on its way back
    if let (Some(e), Some((me, rp))) = (flying, c.me) {
        let from = bold::at(cam, e.f(3), e.f(4), 0.45);
        let (vx, vy) = (me.0 - from.0, me.1 - from.1);
        let gone = dmath::hypot(vx, vy);
        if gone > 4.0 {
            let d = (vx / gone, vy / gone);
            let (nx, ny) = (-d.1, d.0);
            let ang = dmath::atan2(d.1, d.0);
            match look {
                1 => {
                    px::speed_lines(img, me, rp, d, 70.0_f64.min(gone), 9, WHITE, 0.95);
                    let tail = (me.0 - d.0 * gone.min(150.0), me.1 - d.1 * gone.min(150.0));
                    px::line(img, tail, (me.0 - d.0 * rp, me.1 - d.1 * rp), 5.0, CANARY, 0.55);
                    px::line(img, tail, (me.0 - d.0 * rp, me.1 - d.1 * rp), 1.8, WHITE, 0.9);
                }
                2 => {
                    // the ball's lights: a dotted trail
                    let n = ((gone / 20.0) as usize).min(11);
                    for j in 1..=n {
                        let back = j as f64 * 20.0;
                        let q = (me.0 - d.0 * (rp * 0.4 + back), me.1 - d.1 * (rp * 0.4 + back));
                        let a = 1.0 - j as f64 / 12.0;
                        let r = (rp * 0.55 * a).max(2.0);
                        px::ink_disc(img, q, r, if j % 2 == 0 { PINK } else { CANARY }, a);
                        px::disc(img, (q.0 - r * 0.3, q.1 - r * 0.3), r * 0.3, WHITE, a);
                    }
                }
                _ => {
                    // a comet: the tail burns behind it
                    let len = gone.min(1.9 * c.ppu);
                    let end = (me.0 - d.0 * len, me.1 - d.1 * len);
                    for (kw, kl, col) in [(1.0, 1.0, FIRE_OUT), (0.72, 0.82, FIRE_MID), (0.42, 0.6, FIRE_IN)] {
                        let w = rp * 0.95 * kw;
                        let tip = (me.0 + (end.0 - me.0) * kl, me.1 + (end.1 - me.1) * kl);
                        // it flutters down its length
                        let mid = (
                            (me.0 + tip.0) * 0.5 + nx * 5.0 * dmath::sin(t * 30.0 + kw * 4.0),
                            (me.1 + tip.1) * 0.5 + ny * 5.0 * dmath::sin(t * 30.0 + kw * 4.0),
                        );
                        let shape = [
                            (me.0 + nx * w, me.1 + ny * w),
                            (mid.0 + nx * w * 0.5, mid.1 + ny * w * 0.5),
                            tip,
                            (mid.0 - nx * w * 0.5, mid.1 - ny * w * 0.5),
                            (me.0 - nx * w, me.1 - ny * w),
                        ];
                        if kw == 1.0 {
                            let mut edge = shape.to_vec();
                            edge.push(shape[0]);
                            px::polyline(img, &edge, 3.0, INK, 0.8);
                            glow(img, me, end, rp * 2.2, FIRE_MID, 0.5);
                        }
                        px::poly(img, &shape, col, 0.95);
                    }
                    for j in 0..9u64 {
                        let back = px::rnd(c.fr / 2 + seed_of(e), j) * len;
                        let side = (px::rnd(c.fr + 11, j) - 0.5) * rp * 2.0;
                        let q = (me.0 - d.0 * back + nx * side, me.1 - d.1 * back + ny * side);
                        px::glint(img, q, 4.0 + 5.0 * px::rnd(c.fr, j + 30), FIRE_IN, 1.0);
                    }
                    // the air piles up in front of it
                    px::ink_arc(img, me, rp * 1.38, 3.5, ang - 1.0, ang + 1.0, WHITE, 1.0);
                    px::arc(img, me, rp * 1.7, 2.0, ang - 0.7, ang + 0.7, WHITE, 0.7);
                }
            }
        }
    }

    // ---- and where it lands
    if let Some(e) = landed {
        let age = t - e.t;
        if age < 0.4 {
            let at = bold::at(cam, e.f(3), e.f(4), 0.5);
            let seed = seed_of(e);
            let u = age / 0.4;
            let e1 = bold::ease_out(u);
            match look {
                1 => {
                    px::ink_ring(img, at, 14.0 + 80.0 * e1, 5.0 * (1.0 - u), WHITE, 1.0 - u);
                    px::chips(img, at, age, 0.3, 8, 70.0, seed, CANARY);
                }
                2 => {
                    px::ink_star(img, at, 28.0 + 86.0 * e1, 14.0 + 20.0 * e1, 8, seed as f64, RED, 1.0 - u);
                    px::ink_star(img, at, 16.0 + 54.0 * e1, 8.0 + 12.0 * e1, 8, seed as f64 + 0.39, CANARY, 1.0 - u);
                    px::ink_ring(img, at, 20.0 + 110.0 * e1, 4.0 * (1.0 - u), WHITE, 1.0 - u);
                    for j in 0..6u64 {
                        let a = TAU * j as f64 / 6.0 + seed as f64;
                        let q = (at.0 + (50.0 + 90.0 * e1) * dmath::cos(a), at.1 + (50.0 + 90.0 * e1) * dmath::sin(a) * 0.7);
                        px::glint(img, q, 10.0 * (1.0 - u), WHITE, 1.0 - u);
                    }
                }
                _ => {
                    glow_dot(img, at, 150.0, FIRE_MID, 0.9 * (1.0 - u));
                    rays(img, at, 18.0 + 40.0 * e1, 50.0 + 130.0 * e1, 11, seed as f64, 6.0 * (1.0 - u), FIRE_MID, 1.0 - u);
                    rays(img, at, 10.0 + 20.0 * e1, 30.0 + 80.0 * e1, 11, seed as f64 + 0.28, 4.0 * (1.0 - u), FIRE_IN, 1.0 - u);
                    px::ink_ring(img, at, 16.0 + 100.0 * e1, 5.0 * (1.0 - u), FIRE_IN, 1.0 - u);
                    sparks(img, at, age, 0.4, 14, 480.0, seed, FIRE_MID, 0.0, TAU, 700.0);
                }
            }
        }
    }
}
