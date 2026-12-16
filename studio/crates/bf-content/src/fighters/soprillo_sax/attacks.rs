//! SOPRILLO SAX's attacks as drawn: the shared kit (glows, bolts, sparks), the blink as a short circuit (QC5) and
//! COMES RIGHT BACK as a slingshot off the rope (QC9). `wire.rs` holds RUN RINGS' live wire and YOUR OWN SIZE,
//! `world.rs` SMALL WORLD and `specials.rs` 33 CENTIMETRES. Everything is drawn from the fight's events
//! (`bf_sim::brain::soprillo` lists them): the picture never changes the fight or its sound.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;

use super::look::CANARY;

// ---------------------------------------------------------------------------------------------- the kit

pub(super) const WHITE: V3 = bold::WHITE;
pub(super) const INK: V3 = bold::INK;

pub(super) type P2 = (f64, f64);

/// What every look's drawing needs to know about the frame.
pub(super) struct Cx<'a> {
    pub cam: &'a Cam,
    pub t: f64,
    /// The frame's number, for flicker.
    pub fr: u64,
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
    super::wire::canvas(k, p, ic, c, t);
}

// ---------------------------------------------------------------------------------------- the marks

/// Everything its moves draw over the picture.
pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    let c = cx(k, p, f, drawn);
    // SMALL WORLD goes first: it changes the light the others are drawn in
    super::world::ink(k, p, img, &c, f);
    super::wire::ink(k, p, img, &c, f);
    toe_dust(k, p, img, &c);
    bounce(k, p, img, &c);
    blink(k, p, img, &c);
    super::specials::ink(k, p, img, &c, f);
}

/// What its moves draw on the finished frame, over the hit flash and the numbers: RUN RINGS' catch.
pub(super) fn post(k: usize, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    let c = cx(k, p, f, drawn);
    super::wire::post(k, p, img, &c, f);
    super::world::post(k, p, img, &c, f);
    super::specials::post(k, p, img, &c, f);
    blink_post(k, p, img, &c);
}

// ---- the blink (QC5 short circuit): it goes out in a spark, a live-wire bolt jumps from where it was to where it
// lands, straight through the enemy, and the enemy keeps a 33 CENTIMETRES cut that heals

/// How long the bolt's after-glow, the cut and its healing last.
const BOLT: f64 = 0.3;
const BOLT_HOT: f64 = 0.07;
const CUT_LIFE: f64 = 0.55;

/// One blink: where it went from and to on the screen, and where the enemy was.
struct Blink {
    age: f64,
    seed: u64,
    from: P2,
    to: P2,
    cut: bool,
}

fn blinks<'a>(p: &'a PictureCtx, k: usize, c: &'a Cx, life: f64) -> impl Iterator<Item = Blink> + 'a {
    recent(p, k, c.t, life + 0.05).filter_map(move |e| {
        let age = c.t - e.t;
        (e.kind == "fx_blink" && age < life).then(|| Blink {
            age,
            seed: seed_of(e),
            from: bold::at(c.cam, e.f(3), e.f(4), 0.5),
            to: bold::at(c.cam, e.f(5), e.f(6), 0.5),
            cut: e.f(9) > 0.5,
        })
    })
}

fn blink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let f15 = (c.t * 15.0) as u64;
    for b in blinks(p, k, c, BOLT) {
        let age = b.age;
        // the bolt, behind both balls: two frames white-hot, then a canary wire that thins away
        {
            let mut m = super::specials::Masked {
                img: &mut *img,
                holes: super::specials::holes(c),
            };
            let hot = age < BOLT_HOT;
            let k = if hot {
                1.0
            } else {
                1.0 - (age - BOLT_HOT) / (BOLT - BOLT_HOT)
            };
            // a cut goes through the enemy: the bolt jumps through it on the way, as if the enemy carried it
            let via: Vec<P2> = match (b.cut, c.foe) {
                (true, Some((o, _))) => vec![b.from, o, b.to],
                _ => vec![b.from, b.to],
            };
            let pts = super::wire::step_bolt(&via, if hot { 6.0 } else { 3.5 }, b.seed + f15 * 7, 6.0);
            let (wi, wc, col) = if hot {
                (8.0, 4.0, WHITE)
            } else {
                (3.0 + 4.0 * k, 1.2 + 2.8 * k, CANARY)
            };
            px::polyline(&mut m, &pts, wi, INK, 1.0);
            px::polyline(&mut m, &pts, wc, col, 1.0);
        }
        // it goes out in a spark
        if age < 0.25 {
            sparks(
                img,
                b.from,
                age,
                0.25,
                10,
                220.0,
                b.seed ^ 5,
                CANARY,
                -PI / 2.0,
                TAU,
                160.0,
            );
        }
        if age < 0.1 {
            let ro = 11.0 * (1.0 - age / 0.1) + 3.5;
            super::wire::star(img, b.from, ro, ro * 0.42, 8, b.seed as f64 * 0.7, CANARY, 1.0, 2.0);
        }
        // and pops in where it lands: a white ring that opens and thins
        if age < 0.2 {
            let u = age / 0.2;
            let (at, rp) = c.me.unwrap_or((b.to, 20.0));
            px::ink_ring(
                img,
                at,
                rp * (1.05 + 0.7 * bold::ease_out(u)),
                2.0 * (1.0 - u) + 0.6,
                WHITE,
                1.0,
            );
        }
    }
}

/// The cut the blink leaves on the enemy and the star where it came out, over the hit flash (`after_post`).
fn blink_post(k: usize, p: &PictureCtx, img: &mut Img<u8>, c: &Cx) {
    let Some((o, rp)) = c.foe else {
        return;
    };
    for b in blinks(p, k, c, CUT_LIFE).filter(|b| b.cut) {
        let age = b.age;
        let (dx, dy) = (b.to.0 - b.from.0, b.to.1 - b.from.1);
        let len = dmath::hypot(dx, dy);
        if len < 1.0 {
            continue;
        }
        let d = (dx / len, dy / len);
        // the bolt jumped through the enemy's middle; the cut goes across it the way the blink went, a little off
        // the middle so two in a row do not sit on one line
        let n = (-d.1, d.0);
        let r = rp * 0.88;
        let off = (px::rnd(b.seed, 3) - 0.5) * 0.7;
        let mid = (o.0 + n.0 * off * rp, o.1 + n.1 * off * rp);
        let heal = ((age - CUT_LIFE * 0.45) / (CUT_LIFE * 0.55)).clamp(0.0, 1.0);
        let half = (r * r - off * off * rp * rp).max(0.0).sqrt() * (1.0 - heal);
        if half >= 1.0 {
            let (a, e) = (
                (mid.0 - d.0 * half, mid.1 - d.1 * half),
                (mid.0 + d.0 * half, mid.1 + d.1 * half),
            );
            let w = if age < 0.08 {
                2.4
            } else {
                1.2 + dmath::sin(PI * (age / BOLT).min(1.0))
            };
            let col = if age < 0.06 { WHITE } else { CANARY };
            px::line(img, a, e, w + 2.0, INK, 1.0);
            px::line(img, a, e, w, col, 1.0);
        }
        if age < 0.12 {
            let full = (r * r - off * off * rp * rp).max(0.0).sqrt();
            let q = (mid.0 + d.0 * (full + 2.0), mid.1 + d.1 * (full + 2.0));
            let ro = 8.5 * (1.0 - age / 0.12) + 3.0;
            super::wire::star(img, q, ro, ro * 0.42, 6, b.seed as f64 * 0.3, WHITE, 1.0, 1.5);
        }
    }
}

// ---- QC9 the slingshot: COMES RIGHT BACK's rope is pulled back under it into a V while it is held, then snaps
// through and fires it back with speed lines (the fight itself is unchanged: the rope only looks stretched)

/// How long the rope holds it (bf-sim's `SPRING_STRETCH`), how far it is pulled back (ring units) and how long the
/// rope twangs after.
pub(super) const SLING_HOLD: f64 = 0.16;
const SLING_PULL: f64 = 0.7;
const SLING_LIFE: f64 = SLING_HOLD + 0.7;

/// One shot: when it met the rope, the rope's side, where along it (0..1), the side's outward direction, and the
/// rope's own give it replaces.
pub(super) struct Sling {
    pub t: f64,
    side: usize,
    uc: f64,
    /// The point it met on the straight rope.
    base: [f64; 2],
    pub outn: [f64; 2],
    rope: Option<RopeEv>,
}

/// Its shots of the last `SLING_LIFE` seconds: each `spring` and the rope it met.
pub(super) fn slings(p: &PictureCtx, k: usize, t: f64) -> Vec<Sling> {
    recent(p, k, t, SLING_LIFE)
        .filter(|e| e.kind == "spring")
        .filter_map(|e| {
            // 33 CENTIMETRES can go straight off the rope: then the speck is off before the rope can hold it
            let (i0, i1) = (
                p.ev_t.partition_point(|&te| te < e.t),
                p.ev_t.partition_point(|&te| te <= e.t + SLING_HOLD + 0.05),
            );
            if p.rec.events[i0..i1]
                .iter()
                .any(|o| o.kind == "tiny" && o.who() == Some(k))
            {
                return None;
            }
            let (x, z) = (e.f(3), e.f(4));
            let lo = p.rope_ev.partition_point(|r| r.t < e.t - 0.5);
            let hi = p.rope_ev.partition_point(|r| r.t <= e.t);
            let r = p.rope_ev[lo..hi].iter().rev().find(|r| r.x == x && r.z == z)?;
            let (a, b) = p.side_ends(r.side);
            let ab = [b[0] - a[0], b[1] - a[1]];
            let uc = (((x - a[0]) * ab[0] + (z - a[1]) * ab[1]) / (ab[0] * ab[0] + ab[1] * ab[1])).clamp(0.05, 0.95);
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let mn = dmath::hypot(mid[0], mid[1]).max(1e-9);
            Some(Sling {
                t: e.t,
                side: r.side,
                uc,
                base: [a[0] + ab[0] * uc, a[1] + ab[1] * uc],
                outn: [mid[0] / mn, mid[1] / mn],
                rope: Some(*r),
            })
        })
        .collect()
}

impl Sling {
    /// How far the rope is pulled back at its middle (out of the ring; negative when it snaps through), and how
    /// far its shape has gone from the V to a plain bow.
    fn pull(&self, t: f64) -> (f64, f64) {
        let dt = t - self.t;
        if dt < 0.0 || dt >= SLING_LIFE {
            (0.0, 0.0)
        } else if dt < SLING_HOLD {
            (SLING_PULL * bold::ease_out((dt / 0.12).min(1.0)), 0.0)
        } else {
            let g = dt - SLING_HOLD;
            (
                SLING_PULL * dmath::cos(39.0 * g) * dmath::exp(-6.0 * g),
                (g / 0.08).min(1.0),
            )
        }
    }

    /// Where on the rope it sits (ring units), with the pull.
    pub(super) fn at(&self, t: f64) -> [f64; 2] {
        let o = self.pull(t).0.max(0.0);
        [self.base[0] + self.outn[0] * o, self.base[1] + self.outn[1] * o]
    }

    /// How far its ball is pushed out with the rope, while it is held.
    pub(super) fn push(&self, t: f64) -> f64 {
        if t - self.t < SLING_HOLD {
            self.pull(t).0.max(0.0)
        } else {
            0.0
        }
    }
}

/// The rope under it: the V while it is held, then the snap through and the twang (`rope_give`). The rope's own
/// give where it met it is taken back out: the V stands in for it.
pub(super) fn sling_give(p: &PictureCtx, k: usize, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
    for sl in slings(p, k, t).iter().filter(|sl| sl.side == s) {
        if let Some(r) = &sl.rope {
            // ring/ropes.rs's give for this rope event, exactly, taken back out
            let dt = t - r.t;
            if dt < 0.9 {
                let (deep, ring_s) = if p.bold { (0.30, 0.3) } else { (0.16, 0.22) };
                let amp = deep * (r.spd / 2.6).min(1.6) * dmath::exp(-dt / ring_s) * dmath::cos(2.0 * PI * 5.0 * dt);
                let lift = 1.0 - (y - 0.4) * 0.5;
                for (dv, &uv) in disp.iter_mut().zip(u) {
                    let q = (uv - sl.uc) / 0.16;
                    *dv -= amp * dmath::exp(-(q * q)) * lift;
                }
            }
        }
        let (pull, bow) = sl.pull(t);
        if pull == 0.0 {
            continue;
        }
        for (dv, &uv) in disp.iter_mut().zip(u) {
            let v = if uv < sl.uc {
                uv / sl.uc
            } else {
                (1.0 - uv) / (1.0 - sl.uc)
            };
            *dv += pull * (v + (dmath::sin(PI * uv) - v) * bow);
        }
    }
}

// ---- COMES RIGHT BACK as drawn

/// The shot under way at the end of the fighter's own `events`: from the rope to where it lands, or to the special
/// that takes its whole body and cuts the shot short (the fight says no `spring_end` then).
fn shot<'a>(events: impl Iterator<Item = &'a Event>) -> Option<&'a Event> {
    let mut flying = None;
    for e in events {
        match e.kind.as_str() {
            "spring" => flying = Some(e),
            "spring_end" | "tiny" | "fx_shrink" | "world" => flying = None,
            _ => {}
        }
    }
    flying
}

fn bounce(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let (cam, t) = (c.cam, c.t);
    let flying = shot(recent(p, k, t, 2.0));
    for sl in slings(p, k, t) {
        let age = t - sl.t;
        let seed = (sl.t * 1000.0) as u64;
        let at = sl.at(t);
        let rope = bold::at(cam, at[0], at[1], 0.8);
        let inward = sdir(cam, at, [-sl.outn[0], -sl.outn[1]], 0.8);
        let ang = dmath::atan2(inward.1, inward.0);
        // it hits the rope: a small star where it bites
        if age < 0.12 {
            let ro = 9.0 * (1.0 - age / 0.12) + 3.0;
            super::wire::star(img, rope, ro, ro * 0.42, 8, seed as f64 * 0.7, WHITE, 1.0, 1.5);
        }
        // it lets go: two white twangs off the rope, and canary bits thrown the way it fires
        let g = age - SLING_HOLD;
        if (0.0..0.22).contains(&g) {
            let u = g / 0.22;
            for j in [1.0, 2.0] {
                let r = 8.0 * j + 14.0 * bold::ease_out(u);
                px::ink_arc(img, rope, r, 1.8 * (1.0 - u) + 0.5, ang - 0.9, ang + 0.9, WHITE, 1.0);
            }
            super::wire::bits(
                img,
                rope,
                g,
                0.3,
                8,
                170.0,
                seed,
                &[CANARY, WHITE],
                INK,
                0.9,
                220.0,
                ang,
                1.4,
            );
        }
    }
    // on its way back: three canary speed lines behind it, behind the balls
    if let (Some(e), Some((me, rp))) = (flying, c.me)
        && t - e.t > SLING_HOLD
    {
        let from = bold::at(cam, e.f(3), e.f(4), 0.6);
        let (vx, vy) = (me.0 - from.0, me.1 - from.1);
        let gone = dmath::hypot(vx, vy);
        if gone > rp * 1.4 {
            let d = (vx / gone, vy / gone);
            let n = (-d.1, d.0);
            let mut m = super::specials::Masked {
                img: &mut *img,
                holes: super::specials::holes(c),
            };
            for o in [-0.6, 0.0, 0.6] {
                let back = (if o == 0.0 { 3.4 } else { 2.6 } * rp).min(gone);
                if back < rp * 1.4 {
                    continue;
                }
                let side = (n.0 * o * rp, n.1 * o * rp);
                let p0 = (me.0 - d.0 * rp * 1.2 + side.0, me.1 - d.1 * rp * 1.2 + side.1);
                let p1 = (me.0 - d.0 * back + side.0, me.1 - d.1 * back + side.1);
                let w = if o == 0.0 { 3.0 } else { 2.0 };
                px::line(&mut m, p0, p1, w + 2.0, INK, 1.0);
                px::line(&mut m, p0, p1, w, CANARY, 1.0);
            }
        }
    }
}

// ---- QC4 on its toes: a little hop on every beat like a boxer, a squash where it lands and a puff of dust

/// How high it hops (ring units) and how hard it squashes as it lands.
const TOE_HOP: f64 = 0.32;
const TOE_LAND: f64 = 0.16;

/// Where it is in its hop (0 as it lands, the share of the beat since), and how much of the hop to show: none
/// while COMES RIGHT BACK has it ([`shot`]) or while it is the speck, easing back in after.
pub(super) fn toes(p: &PictureCtx, k: usize, t: f64) -> Option<(f64, f64)> {
    let mut free = f64::INFINITY;
    let (mut busy, mut speck) = (false, false);
    for e in recent(p, k, t, 6.0) {
        match e.kind.as_str() {
            "spring" => busy = true,
            "tiny" => (busy, speck) = (true, true),
            "spring_end" | "tiny_end" => {
                (busy, speck) = (false, false);
                free = t - e.t;
            }
            "fx_shrink" | "world" if busy && !speck => {
                busy = false;
                free = t - e.t;
            }
            _ => {}
        }
    }
    // a shot that never landed (it can run into the K.O.) lets go after two seconds
    if busy
        && let Some(s) = recent(p, k, t, 6.0).filter(|e| e.kind == "spring").last()
        && t - s.t > 2.0
    {
        busy = false;
        free = t - s.t - 2.0;
    }
    if busy {
        return None;
    }
    let beat = p.show.grid.beat;
    let f = (t / beat).rem_euclid(1.0);
    Some((f, (free / 0.2).min(1.0)))
}

/// The hop as the ball is drawn: its lift and its squash (wider and lower as it lands, a little taller as it
/// springs up).
pub(super) fn toe_hop(f: f64, k: f64) -> (f64, f64) {
    let lift = TOE_HOP * dmath::sin(PI * f) * k;
    let land = if f < 0.12 { (1.0 - f / 0.12) * TOE_LAND } else { 0.0 };
    let rise = if f > 0.12 && f < 0.4 {
        -0.08 * dmath::sin(PI * (f - 0.12) / 0.28)
    } else {
        0.0
    };
    (lift, (land + rise) * k)
}

/// The dust it kicks up as it lands: two short white strokes either side of its feet.
fn toe_dust(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx) {
    let Some((f, on)) = toes(p, k, c.t) else {
        return;
    };
    let beat = p.show.grid.beat;
    let age = f * beat;
    if on < 1.0 || age >= 0.12 {
        return;
    }
    let Some((_, rp)) = c.me else {
        return;
    };
    let u = age / 0.12;
    let foot = bold::at(c.cam, c.pos[0], c.pos[1], 0.0);
    for d in [-1.0, 1.0] {
        let p0 = (foot.0 + d * rp * (0.8 + 0.4 * u), foot.1 - 1.0);
        let p1 = (foot.0 + d * rp * (1.1 + 0.5 * u), foot.1 - 3.0 - 2.0 * u);
        px::line(img, p0, p1, 1.6 * (1.0 - u) + 0.4, WHITE, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;

    use super::*;

    #[test]
    fn the_shot_off_the_rope_is_over_when_it_lands_and_when_a_special_cuts_it_short() {
        let ev = |t: f64, kind: &str| Event {
            t,
            kind: kind.to_string(),
            fields: vec![Value::Int(0)],
        };
        let flying = |last: &str| shot([ev(1.0, "spring"), ev(1.2, last)].iter()).map(|e| e.t);
        assert_eq!(flying("fx_lap_pt"), Some(1.0), "still in the air");
        for last in ["spring_end", "tiny", "fx_shrink", "world"] {
            assert_eq!(flying(last), None, "{last}: its speed lines are still drawn");
        }
    }
}
