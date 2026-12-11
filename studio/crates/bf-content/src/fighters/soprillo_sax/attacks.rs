//! SOPRILLO SAX's attacks as drawn: the shared kit (glows, bolts, sparks, flames), RUN RINGS as a live wire, the
//! teleport with its row of afterimages, and COMES RIGHT BACK as a comet off the rope. `specials.rs` holds YOUR OWN
//! SIZE, SMALL WORLD and 33 CENTIMETRES. Everything is drawn from the fight's events (`bf_sim::brain::soprillo`
//! lists them): the picture never changes the fight or its sound.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{self, floor};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::look::CANARY;

// ---------------------------------------------------------------------------------------------- the kit

pub(super) const WHITE: V3 = bold::WHITE;
pub(super) const INK: V3 = bold::INK;
pub(super) const ELEC: V3 = [90.0, 215.0, 255.0];
pub(super) const FIRE_OUT: V3 = [255.0, 84.0, 28.0];
pub(super) const FIRE_MID: V3 = [255.0, 168.0, 36.0];
pub(super) const FIRE_IN: V3 = [255.0, 244.0, 170.0];
pub(super) const PINK: V3 = [255.0, 96.0, 190.0];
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
        let sway = ww * 0.5 * dmath::sin(ph + lean);
        let y = base.1 + (1.0 - k) * 1.5;
        // a teardrop: narrow at the foot, a belly a third of the way up, a point that leans
        let n = 8;
        let side = |i: usize, sg: f64| {
            let v = i as f64 / n as f64;
            let hw = ww * 0.5 * (1.0 - v).sqrt() * (0.5 + 0.5 * dmath::sin(PI * (v * 1.7).min(1.0)));
            (base.0 + sway * v * v + sg * hw, y - hh * v)
        };
        (0..=n)
            .map(|i| side(i, -1.0))
            .chain((0..n).rev().map(|i| side(i, 1.0)))
            .collect()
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
        let q = (
            c.0 + dmath::cos(ang) * far,
            c.1 + dmath::sin(ang) * far * 0.45 - 46.0 * u,
        );
        let r = 5.0 + 11.0 * u + 4.0 * px::rnd(seed, i + 90);
        px::disc(s, q, r + 1.5, INK, 0.3 * (1.0 - u));
        px::disc(s, q, r, SMOKE, 0.5 * (1.0 - u));
    }
}

/// Rays that shoot out of `c`: thin wedges from `r0` to `r1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn rays<S: Surface + ?Sized>(
    s: &mut S,
    c: P2,
    r0: f64,
    r1: f64,
    n: usize,
    rot: f64,
    w: f64,
    col: V3,
    a: f64,
) {
    for i in 0..n {
        let ang = rot + TAU * i as f64 / n as f64;
        let (cs, sn) = (dmath::cos(ang), dmath::sin(ang));
        let (p0, p1) = ((c.0 + cs * r0, c.1 + sn * r0), (c.0 + cs * r1, c.1 + sn * r1));
        let w = w.max(3.5);
        let wedge = [(p0.0 - sn * w, p0.1 + cs * w), p1, (p0.0 + sn * w, p0.1 - cs * w)];
        px::polyline(s, &[wedge[0], wedge[1], wedge[2], wedge[0]], 2.5, INK, 0.8 * a);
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
    }
}

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

// ---------------------------------------------------------------------------------------- the floor

/// The attacks' marks on the floor.
pub(super) fn canvas(k: usize, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
    let t = c.t.min(p.t_ko);
    let look = super::run_looks::run_look(p);
    for e in recent(p, k, t, 9.0) {
        let age = t - e.t;
        match e.kind.as_str() {
            "ring_snap" if look.is_none() && e.i(6) == 1 && age < 1.4 => {
                // the burn it leaves
                let (x, z) = (e.f(3), e.f(4));
                if age < 0.35 {
                    floor::disc(ic, c, x, z, 1.5, [0.5, 1.1, 1.5], 1.2 * (1.0 - age / 0.35));
                }
                floor::ring(ic, c, x, z, 0.66, 0.16, [-0.6, -0.6, -0.5], 0.9 * (1.0 - age / 1.4));
            }
            _ => {}
        }
    }
    if let Some(lk) = look {
        super::run_looks::canvas(lk, k, p, ic, c, t);
    }
    super::specials::canvas(k, p, ic, c, t);
}

// ---------------------------------------------------------------------------------------- the marks

/// Everything its moves draw over the picture.
pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    let c = cx(k, p, f, drawn);
    // SMALL WORLD goes first: it changes the light the others are drawn in
    super::specials::world(k, p, img, &c);
    super::specials::orbit(k, p, img, &c);
    match super::run_looks::run_look(p) {
        Some(lk) => super::run_looks::ink(lk, k, p, img, &c, f),
        None => rings(k, p, img, &c),
    }
    bounce(k, p, img, &c);
    blink(k, p, img, &c);
    super::specials::ink(k, p, img, &c);
}

/// What its moves draw on the finished frame, over the hit flash and the numbers: only RUN RINGS' try-out looks.
pub(super) fn post(k: usize, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    if let Some(lk) = super::run_looks::run_look(p) {
        let c = cx(k, p, f, drawn);
        super::run_looks::post(lk, k, p, img, &c, f);
    }
}

// ---- JA: RUN RINGS

/// The line it has drawn, in the look's style.
fn ring_line<S: Surface + ?Sized>(img: &mut S, c: &Cx, line: &[P2], hot: f64, seed: u64) {
    if line.len() < 2 {
        return;
    }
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
    for (j, spot) in spots.iter().enumerate().take(40) {
        if px::rnd(seed + c.fr * 13, j as u64 + 500) < 0.13 {
            let q = spot.0;
            px::glint(img, (q.0, q.1 - 3.0), 7.0 + 5.0 * px::rnd(c.fr, j as u64), WHITE, 1.0);
        }
    }
}

fn rings(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    #[allow(clippy::type_complexity)]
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
    let col = ELEC;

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
            let s = 1.0 + (tight - 1.0) * u;
            let line: Vec<P2> = pts
                .iter()
                .chain(pts.first())
                .map(|q| bold::at(cam, x + (q[0] - x) * s, z + (q[1] - z) * s, 0.06))
                .collect();
            let gone_at = if hit { 0.5 } else { 0.3 };
            if age < gone_at {
                let hot = dmath::sin(PI * (age / 0.36).min(1.0));
                ring_line(
                    &mut super::specials::Masked {
                        img: &mut *img,
                        holes: c.me.iter().map(|b| (b.0, b.1 * 1.04)).collect(),
                    },
                    c,
                    &line,
                    hot,
                    seed,
                );
            } else if !hit {
                smoke(img, floor_at, age - 0.3, 0.3, 5, 30.0, seed);
            }
        }
        if hit {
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
                px::ink_ring(
                    img,
                    at,
                    20.0 + 150.0 * bold::ease_out(((age - 0.08) / 0.3).min(1.0)),
                    5.0 * (1.0 - (age - 0.08) / 0.3).max(0.0),
                    ELEC,
                    (1.0 - (age - 0.08) / 0.3).max(0.0),
                );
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
                    zap(
                        img,
                        from,
                        to,
                        seed + c.fr * 29 + j,
                        9.0,
                        2.0,
                        ELEC,
                        1.0 - (age - 0.2) / 0.55,
                    );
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
            ring_line(
                &mut super::specials::Masked {
                    img: &mut *img,
                    holes: c.me.iter().map(|b| (b.0, b.1 * 1.04)).collect(),
                },
                c,
                &line,
                0.0,
                seed,
            );
            let (q0, head) = (line[0], line[line.len() - 1]);
            let pulse = 0.5 + 0.5 * dmath::sin(t * 14.0);
            px::ink_disc(img, q0, 6.0, WHITE, 1.0);
            px::ring(img, q0, 11.0 + 4.0 * pulse, 2.5, ELEC, 1.0);
            for j in 0..3u64 {
                let a = px::rnd(c.fr, j + 70) * TAU;
                let far = (head.0 + 30.0 * dmath::cos(a), head.1 + 18.0 * dmath::sin(a));
                zap(img, head, far, c.fr * 3 + j, 7.0, 1.8, ELEC, 0.9);
            }
            px::glint(img, head, 13.0, WHITE, 1.0);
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
        }
    }
}

// ---- the blink (Afterimages): it is gone from one place and stands in another, and the copies of itself it left
// on the way fade one after the other

fn blink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    const LAST: f64 = 0.62;
    let (cam, t) = (c.cam, c.t);
    for e in recent(p, k, t, LAST + 0.1) {
        let age = t - e.t;
        if e.kind != "fx_blink" || age >= LAST {
            continue;
        }
        let (w0, w1, wf) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], [e.f(7), e.f(8)]);
        let cut = e.f(9) > 0.5;
        let from = bold::at(cam, w0[0], w0[1], 0.5);
        let to = bold::at(cam, w1[0], w1[1], 0.5);
        let rp = c.me.map_or(40.0, |b| b.1);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let len = dmath::hypot(dx, dy).max(1.0);
        let d = (dx / len, dy / len);
        let (nx, ny) = (-d.1, d.0);
        let seed = seed_of(e);
        // over the enemy it went through, behind itself
        let mut m = super::specials::Masked {
            img: &mut *img,
            holes: c.me.iter().map(|b| (b.0, b.1)).collect(),
        };
        // the line it went down
        if age < 0.2 {
            let a = 1.0 - age / 0.2;
            glow(&mut m, from, to, rp * 1.5, CANARY, 0.55 * a);
            let wd = rp * 0.5 * a;
            let streak = [
                (from.0, from.1),
                (from.0 + dx * 0.25 + nx * wd, from.1 + dy * 0.25 + ny * wd),
                to,
                (from.0 + dx * 0.25 - nx * wd, from.1 + dy * 0.25 - ny * wd),
            ];
            px::poly(&mut m, &streak, WHITE, 0.55 * a);
        }
        // the copies, each a little later and a little fainter than the one after it
        let n = (len / (rp * 1.45)).round().clamp(3.0, 6.0) as i32;
        for j in 0..n {
            let u = f64::from(j) / f64::from(n);
            let born = 0.36 * u;
            let a = (1.0 - (age - born).max(0.0) / 0.24).clamp(0.0, 1.0) * (0.62 + 0.38 * u);
            if a <= 0.0 {
                continue;
            }
            let q = (from.0 + dx * u, from.1 + dy * u);
            let r = rp * (0.82 + 0.16 * u);
            px::disc(&mut m, q, r, CANARY, 0.55 * a);
            px::disc(&mut m, (q.0 - r * 0.28, q.1 - r * 0.3), r * 0.3, WHITE, 0.5 * a);
            px::ring(&mut m, q, r, 4.0, WHITE, a);
            px::ring(&mut m, q, r + 3.5, 2.2, INK, 0.85 * a);
        }
        // where it was: the place folds shut
        if age < 0.22 {
            let w = age / 0.22;
            let e1 = bold::ease_out(w);
            let h = rp * (1.3 + 0.9 * e1);
            let wd = rp * 0.9 * (1.0 - e1);
            let fold = [
                (from.0, from.1 - h),
                (from.0 + wd, from.1),
                (from.0, from.1 + h),
                (from.0 - wd, from.1),
            ];
            px::ink_poly(img, &fold, WHITE, 1.0 - w);
            sparks(img, from, age, 0.22, 6, 260.0, seed ^ 5, CANARY, 0.0, PI, 140.0);
        }
        // where it is now: it pops into place
        if age < 0.26 {
            let w = age / 0.26;
            let e1 = bold::ease_out(w);
            let at = c.me.map_or(to, |b| b.0);
            px::ink_ring(img, at, rp * (1.0 + 1.1 * e1), 6.0 * (1.0 - w) + 1.0, WHITE, 1.0 - w);
            px::ring(img, at, rp * (1.0 + 0.6 * e1), 3.0 * (1.0 - w), CANARY, 1.0 - w);
            for j in 0..4 {
                let a = TAU * f64::from(j) / 4.0 + 0.6;
                let r = rp * (1.25 + 0.8 * e1);
                px::glint(
                    img,
                    (at.0 + r * dmath::cos(a), at.1 + r * dmath::sin(a)),
                    9.0 * (1.0 - w) + 2.0,
                    WHITE,
                    1.0 - w,
                );
            }
        }
        // the cut it made on the way through
        if cut && age < 0.3 {
            let w = age / 0.3;
            let e1 = bold::ease_out(w);
            let o = if age < 0.08 { c.foe.map(|b| b.0) } else { None }.unwrap_or(bold::at(cam, wf[0], wf[1], 0.5));
            let fr = c.foe.map_or(60.0, |b| b.1);
            let reach = fr * (1.25 + 0.9 * e1);
            let wd = 11.0 * (1.0 - w) + 1.5;
            let (p0, p1) = (
                (o.0 - d.0 * reach, o.1 - d.1 * reach),
                (o.0 + d.0 * reach, o.1 + d.1 * reach),
            );
            let slash = [p0, (o.0 + nx * wd, o.1 + ny * wd), p1, (o.0 - nx * wd, o.1 - ny * wd)];
            px::polyline(
                img,
                &[slash[0], slash[1], slash[2], slash[3], slash[0]],
                3.5,
                INK,
                0.85 * (1.0 - w),
            );
            px::poly(img, &slash, WHITE, 1.0 - w);
            px::ink_star(img, o, 16.0 + 44.0 * e1, 7.0, 6, seed as f64, CANARY, 1.0 - w);
            sparks(
                img,
                p1,
                age,
                0.3,
                9,
                440.0,
                seed,
                CANARY,
                dmath::atan2(d.1, d.0),
                0.9,
                300.0,
            );
        }
    }
}

// ---- JB: COMES RIGHT BACK

fn bounce(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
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
        let hit_at = c.me.map_or(bold::at(cam, x, z, 0.6), |b| b.0);
        let hit_at = if age < 0.16 { hit_at } else { bold::at(cam, x, z, 0.6) };
        let launch = match (c.me, c.foe) {
            (Some(m), Some(fo)) if age < 0.16 => {
                let l = dmath::hypot(fo.0.0 - m.0.0, fo.0.1 - m.0.1).max(1e-6);
                ((fo.0.0 - m.0.0) / l, (fo.0.1 - m.0.1) / l)
            }
            _ => sdir(cam, [x, z], [dx, dz], 0.5),
        };
        if age < 0.28 {
            // it lights on the rope
            let u = age / 0.28;
            glow_dot(img, hit_at, 120.0, FIRE_MID, 0.9 * (1.0 - u));
            px::ink_star(
                img,
                hit_at,
                22.0 + 70.0 * bold::ease_out(u),
                9.0,
                8,
                seed as f64,
                FIRE_IN,
                1.0 - u,
            );
            sparks(
                img,
                hit_at,
                age,
                0.28,
                12,
                420.0,
                seed,
                FIRE_MID,
                dmath::atan2(launch.1, launch.0),
                2.2,
                500.0,
            );
        }
    }

    // ---- on its way back, and the line it leaves across the ring for a moment after
    let path = match (flying, landed, last) {
        (Some(e), _, _) => c.me.map(|(me, rp)| (e, me, rp, 1.0, true)),
        (None, Some(l), Some(e)) if t - l.t < 0.45 => Some((
            e,
            bold::at(cam, l.f(3), l.f(4), 0.6),
            c.me.map_or(60.0, |b| b.1),
            1.0 - (t - l.t) / 0.45,
            false,
        )),
        _ => None,
    };
    if let Some((e, me, rp, fade, live)) = path {
        let from = bold::at(cam, e.f(3), e.f(4), 0.6);
        let (vx, vy) = (me.0 - from.0, me.1 - from.1);
        let gone = dmath::hypot(vx, vy);
        if gone > 4.0 && t - e.t > 0.16 {
            let d = (vx / gone, vy / gone);
            let (nx, ny) = (-d.1, d.0);
            let ang = dmath::atan2(d.1, d.0);
            let seed = seed_of(e);
            let fr = c.fr;
            // behind the balls: it is the thing in front
            let mut m = super::specials::Masked {
                img: &mut *img,
                holes: super::specials::holes(c),
            };
            // a comet: the tail burns behind it, and the line it flew stays alight
            glow(&mut m, from, me, rp * 1.6, FIRE_MID, 0.6 * fade);
            let n = (gone / 20.0) as usize;
            for j in 0..=n {
                let u = j as f64 * 20.0 / gone;
                let q = (
                    from.0 + d.0 * j as f64 * 20.0,
                    from.1 + d.1 * j as f64 * 20.0 + rp * 0.5,
                );
                let h = rp * (0.5 + 0.9 * u) * (0.6 + 0.4 * px::rnd(seed, j as u64)) * fade;
                flame(&mut m, q, h, h * 0.42, t * 21.0 + j as f64 * 1.7, fade.min(1.0));
            }
            if live {
                for (kw, kl, col) in [(1.0, 1.0, FIRE_OUT), (0.72, 0.82, FIRE_MID), (0.42, 0.6, FIRE_IN)] {
                    let w = rp * 1.32 * kw;
                    let len = gone.max(rp * 2.8);
                    let from = (me.0 - d.0 * len, me.1 - d.1 * len);
                    let tip = (me.0 + (from.0 - me.0) * kl, me.1 + (from.1 - me.1) * kl);
                    let wob = 6.0 * dmath::sin(t * 30.0 + kw * 4.0);
                    let mid = ((me.0 + tip.0) * 0.5 + nx * wob, (me.1 + tip.1) * 0.5 + ny * wob);
                    let shape = [
                        (me.0 + nx * w, me.1 + ny * w),
                        (mid.0 + nx * w * 0.55, mid.1 + ny * w * 0.55),
                        tip,
                        (mid.0 - nx * w * 0.55, mid.1 - ny * w * 0.55),
                        (me.0 - nx * w, me.1 - ny * w),
                    ];
                    if kw == 1.0 {
                        let mut edge = shape.to_vec();
                        edge.push(shape[0]);
                        px::polyline(&mut m, &edge, 3.5, INK, 0.9);
                    }
                    px::poly(&mut m, &shape, col, 0.95);
                }
                // the air piles up in front of it
                px::ink_arc(&mut m, me, rp * 1.38, 4.0, ang - 1.0, ang + 1.0, WHITE, 1.0);
                px::arc(&mut m, me, rp * 1.75, 2.5, ang - 0.7, ang + 0.7, FIRE_IN, 0.8);
            }
            for j in 0..10u64 {
                let back = px::rnd(fr / 2 + seed, j) * gone;
                let side = (px::rnd(fr + 11, j) - 0.5) * rp * 2.2;
                let q = (
                    me.0 - d.0 * back + nx * side,
                    me.1 - d.1 * back + ny * side - 14.0 * (1.0 - fade),
                );
                px::glint(&mut m, q, (4.0 + 6.0 * px::rnd(fr, j + 30)) * fade, FIRE_IN, fade);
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
            glow_dot(img, at, 150.0, FIRE_MID, 0.9 * (1.0 - u));
            rays(
                img,
                at,
                18.0 + 40.0 * e1,
                50.0 + 130.0 * e1,
                11,
                seed as f64,
                6.0 * (1.0 - u),
                FIRE_MID,
                1.0 - u,
            );
            rays(
                img,
                at,
                10.0 + 20.0 * e1,
                30.0 + 80.0 * e1,
                11,
                seed as f64 + 0.28,
                4.0 * (1.0 - u),
                FIRE_IN,
                1.0 - u,
            );
            px::ink_ring(img, at, 16.0 + 100.0 * e1, 5.0 * (1.0 - u), FIRE_IN, 1.0 - u);
            sparks(img, at, age, 0.4, 14, 480.0, seed, FIRE_MID, 0.0, TAU, 700.0);
        }
    }
}
