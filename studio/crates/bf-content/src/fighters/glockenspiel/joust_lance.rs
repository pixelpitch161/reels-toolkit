//! The two lances of the JOUST: the fighter's own, which is its stick, and the enemy's. Where they are held at each beat, how
//! its own bends over everything and what is left of it: a stub in the hand, seven splinters and the brass tip.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::scene::R_BALL as R;

use super::joust::{AGAIN, BEND, CROSS, LANE, READY, RIM, Riders, SHATTER, Tilt, UP};
use super::joust_fx::Stage;
use super::steel::{
    BRASS, BRASS_DARK, BRASS_LIGHT, INK, P2, Pen, STRIPE_BLUE, STRIPE_WHITE, WHITE, cast, mix, on_screen, ramp, rnd,
    spring, ss, sub, times, to_ud, ud, unit, world,
};

// ------------------------------------------------------------------ numbers

/// The stick is drawn as the lance from this beat on; until then it points straight back, its end this high.
pub(super) const DRAWN: f64 = 0.95;
pub(super) const DRAWN_HIGH: f64 = 0.42;
/// How far the stick reaches from the ball's middle, the lance, and the enemy's lance, in pixels.
const STICK: f64 = 61.0;
const LANCE: f64 = 100.0;
const FOE_LANCE: f64 = 90.0;
/// A lance's width.
const WIDE: f64 = 7.0;
/// The enemy's lance: red and cream.
const RED: V3 = [206.0, 30.0, 44.0];
const PALE: V3 = [250.0, 242.0, 226.0];
/// The wood of a broken end, the light in a bent lance.
const WOOD: V3 = [236.0, 200.0, 140.0];
const WOOD_DARK: V3 = [176.0, 128.0, 76.0];
const HOT: V3 = [255.0, 226.0, 120.0];
/// The splinters' lengths in pixels; the brass tip comes after them.
const SPLINTERS: [f64; 7] = [22.0, 16.0, 24.0, 14.0, 20.0, 17.0, 15.0];
/// Ring units a second a second; pixels a ring unit, across and up.
const GRAVITY: f64 = 33.0;
const ACROSS: f64 = 35.4;
const HIGH: f64 = 19.0;
/// Beats the splinters lie before they go.
const LIE: f64 = 4.4;
/// Beats after the enemy let go of its lance: it is gone.
const LANCE_GONE: f64 = 2.7;

// ------------------------------------------------------------------ how a lance is drawn

fn along(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

pub(super) fn gap(a: P2, b: P2) -> f64 {
    dmath::hypot(b.0 - a.0, b.1 - a.1)
}

/// The point `r` pixels from `c` at `deg` degrees over the level, to the side `face`.
fn off(c: P2, face: f64, deg: f64, r: f64) -> P2 {
    let a = deg * PI / 180.0;
    (c.0 + face * r * dmath::cos(a), c.1 - r * dmath::sin(a))
}

/// A curve from `a` to `b` that is `len` pixels long: it arches up, highest a little before its end.
fn arch(a: P2, b: P2, len: f64, face: f64) -> Vec<P2> {
    let curve = |h: f64| -> Vec<P2> {
        let (c1, c2) = (along(a, b, 0.12), along(a, b, 0.8));
        let (c1, c2) = (
            (c1.0 + 0.1 * face * h, c1.1 - h),
            (c2.0 + 0.32 * face * h, c2.1 - 1.12 * h),
        );
        (0..=22)
            .map(|i| {
                let t = f64::from(i) / 22.0;
                let s = 1.0 - t;
                let (w0, w1, w2, w3) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
                (
                    w0 * a.0 + w1 * c1.0 + w2 * c2.0 + w3 * b.0,
                    w0 * a.1 + w1 * c1.1 + w2 * c2.1 + w3 * b.1,
                )
            })
            .collect()
    };
    let long = |q: &[P2]| q.windows(2).map(|w| gap(w[0], w[1])).sum::<f64>();
    let (mut lo, mut hi) = (0.0, 90.0);
    for _ in 0..18 {
        let mid = (lo + hi) / 2.0;
        if long(&curve(mid)) < len { lo = mid } else { hi = mid }
    }
    curve(lo)
}

/// The colours of a lance's stripes.
pub(super) fn stripes(blue: bool) -> [V3; 2] {
    if blue { [STRIPE_BLUE, STRIPE_WHITE] } else { [RED, PALE] }
}

/// How a lance is drawn.
struct Look {
    blue: bool,
    /// How far its stripes have wound, and how long one is.
    wound: f64,
    band: f64,
    /// How strained its middle is (it glows), and whether it is cracking.
    hot: f64,
    cracks: bool,
}

impl Look {
    /// A short piece of its own lance, or the stick.
    fn piece(wound: f64) -> Look {
        Look {
            blue: true,
            wound,
            band: 5.5,
            hot: 0.0,
            cracks: false,
        }
    }
}

fn draw_lance(pen: &mut Pen<'_>, pts: &[P2], l: &Look, light: V3) {
    let c = stripes(l.blue);
    // which side of it is its upper one
    let over = if pts[pts.len() - 1].0 >= pts[0].0 { -1.0 } else { 1.0 };
    pen.pole_by(pts, WIDE + 1.0, WIDE - 1.0, true, |s, n, of| {
        let u = s / of.max(1.0);
        // where it is bent most, in its middle, its stripes are stretched to twice their length and more
        let pull = l.hot * 0.58 * dmath::sin(TAU * u) / TAU;
        let v = ((s + pull * of) / (2.0 * l.band) + 0.24 * n - l.wound).rem_euclid(1.0);
        let col = c[usize::from(v >= 0.5)];
        let mid = 1.0 - ((u - 0.55) / 0.42) * ((u - 0.55) / 0.42);
        // the strained middle shines along its outer side; the stripes show on beside it
        let k = l.hot * mid.max(0.0);
        let lit = n * over - 1.2 + 0.95 * k;
        if lit > 0.3 {
            HOT
        } else if lit > 0.0 {
            mix(col, HOT, 0.6)
        } else {
            times(col, light)
        }
    });
    if l.cracks {
        let n = pts.len();
        for (i, at) in [0.38, 0.52, 0.66, 0.8].iter().enumerate() {
            let q = pts[((n - 1) as f64 * at) as usize];
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            pen.line((q.0 - 2.0 * s, q.1 - 4.0), (q.0 + 0.5 * s, q.1), 1.2, INK, 1.0);
            pen.line((q.0 + 0.5 * s, q.1), (q.0 - 0.5 * s, q.1 + 3.5), 1.2, INK, 1.0);
        }
    }
}

/// The brass ball on a lance's end.
pub(super) fn draw_tip(pen: &mut Pen<'_>, q: P2, light: V3) {
    pen.oval(q, 6.0, 6.0, INK, 1.0);
    pen.oval(q, 5.0, 5.0, times(BRASS, light), 1.0);
    pen.oval((q.0 + 0.6, q.1 + 2.4), 3.6, 2.0, times(BRASS_DARK, light), 1.0);
    pen.oval((q.0 - 1.4, q.1 - 1.8), 2.0, 1.7, BRASS_LIGHT, 1.0);
}

/// The brass guard before the hand, square to the lance's way.
fn draw_guard(pen: &mut Pen<'_>, q: P2, way: P2, light: V3) {
    let n = dmath::hypot(way.0, way.1).max(1e-6);
    let (x, y) = (way.0 / n, way.1 / n);
    let at = |a: f64, s: f64| (q.0 + x * a - y * s, q.1 + y * a + x * s);
    let cone = [
        at(-3.0, -9.0),
        at(0.0, -9.5),
        at(5.5, -3.6),
        at(5.5, 3.6),
        at(0.0, 9.5),
        at(-3.0, 9.0),
    ];
    pen.inked(&cone, times(BRASS, light));
    // the upper half in the light
    let s = if x >= 0.0 { -1.0 } else { 1.0 };
    pen.poly(
        &[
            at(-1.0, 7.5 * s),
            at(0.6, 7.8 * s),
            at(4.4, 3.0 * s),
            at(4.4, 1.0 * s),
            at(-1.0, 3.5 * s),
        ],
        BRASS_LIGHT,
        1.0,
    );
    pen.poly(
        &[
            at(-3.0, -9.0 * s),
            at(0.0, -9.5 * s),
            at(3.0, -6.0 * s),
            at(-3.0, -5.5 * s),
        ],
        times(BRASS_DARK, light),
        1.0,
    );
}

/// The dark end grain of a broken lance, splintered.
fn jag(pen: &mut Pen<'_>, q: P2, way: P2, light: V3) {
    let n = dmath::hypot(way.0, way.1).max(1e-6);
    let (x, y) = (way.0 / n, way.1 / n);
    let at = |a: f64, s: f64| (q.0 + x * a - y * s, q.1 + y * a + x * s);
    // one long spike and a short one, and no dark line where the paint ends
    let teeth = |a: f64, w: f64| {
        [
            at(a, -w),
            at(8.0, -w + 0.6),
            at(3.0, -0.4),
            at(4.6, 1.0),
            at(1.0, w),
            at(a, w),
        ]
    };
    pen.inked(&teeth(0.5, 3.0), times(WOOD, light));
    pen.poly(&teeth(-1.8, 2.8), times(WOOD, light), 1.0);
    pen.line(at(-1.0, 1.4), at(2.0, 0.8), 1.0, times(WOOD_DARK, light), 1.0);
}

// ------------------------------------------------------------------ where the lances are

/// Degrees over the level of a lance held up, and lowered for the first pass (its own a little down, the enemy's a little up).
const HELD: f64 = 88.0;
const AIM: f64 = -7.0;
const FOE_AIM: f64 = 9.0;

impl Tilt {
    /// The facing of rider `mine` at beat `b`, before and after the turn.
    pub fn facing(&self, mine: bool, b: f64) -> f64 {
        if b < 4.42 { self.side(mine) } else { -self.side(mine) }
    }
}

/// The spot on the enemy's rim where the lance stands, with the enemy's middle at `foe`, met by a rider that faces `face`.
fn target(foe: P2, face: f64) -> P2 {
    let n = dmath::hypot(0.86, 0.5);
    (foe.0 - face * RIM * 0.86 / n, foe.1 - RIM * 0.5 / n)
}

/// How a lance swings down: from held up to `to`, a little past it and back.
fn lower(from: f64, to: f64, u: f64) -> f64 {
    from + (to - from) * spring(u, 0.12)
}

/// Its own lance's angle over the level (degrees; 180 straight back) and its length from the ball's middle.
fn my_hold(b: f64, aim: f64) -> (f64, f64) {
    if b < READY + 0.2 {
        let up = 180.0 + (HELD - 180.0) * spring(ramp(DRAWN, 1.4, b), 0.06);
        let grown = STICK + (LANCE - STICK) * ss(1.0, 1.4, b);
        return (lower(up, AIM, ramp(1.55, 2.0, b)), grown);
    }
    if b < AGAIN {
        let kick = 34.0 * ss(CROSS, CROSS + 0.1, b);
        let low = AIM + kick;
        return (low + (HELD - low) * ss(3.15, 3.85, b), LANCE);
    }
    (lower(HELD, aim, ramp(AGAIN, 5.45, b)), LANCE)
}

/// The enemy's lance's angle.
fn foe_hold(b: f64) -> f64 {
    if b < READY + 0.2 {
        return lower(HELD - 4.0 * ss(0.0, 0.6, b) + 4.0, FOE_AIM, ramp(1.55, 2.0, b));
    }
    if b < AGAIN {
        let low = FOE_AIM + 24.0 * ss(CROSS, CROSS + 0.1, b);
        return low + (HELD - low) * ss(3.2, 3.9, b);
    }
    // it cannot hold it up: it sags to the rail
    let sag = ss(5.8, 6.45, b);
    lower(HELD, 3.0, ramp(AGAIN, 5.45, b)) - 27.0 * sag + 2.0 * (1.0 - sag) * dmath::sin(19.0 * b)
}

impl Stage<'_> {
    /// Its own lance, behind its ball: held up, lowered, broken to a stub; drawn in at the end, and the stick again.
    pub fn my_lance(&self, fr: &mut Frame) {
        let (b, c) = (self.b, self.riders.me);
        let q = to_ud(self.f.fs[self.k].p);
        let mut pen = self.pen(fr, q[0], q[1]);
        pen.z += 0.03;
        let light = self.lit(q[0], q[1]);
        let ([in0, in1], [out0, out1]) = self.j.put_away();
        let left = 1.0 - ramp(in0, in1, b);
        if left <= 0.0 {
            return self.stick_out(&mut pen, ss(out0, out1, b), light);
        }
        // broken off, it is drawn in as it was held
        let b = b.min(self.j.stopped().unwrap_or(b));
        let face = self.j.facing(true, b);
        if b >= SHATTER {
            return self.stub(&mut pen, face, left, light);
        }
        let look = Look {
            blue: true,
            wound: 0.35 * b,
            band: 5.5 + 2.5 * ss(1.0, 1.4, b),
            hot: 0.0,
            cracks: false,
        };
        let t = target(self.riders.foe, face);
        let aim = dmath::atan2(c.1 - t.1, face * (t.0 - c.0)) * 180.0 / PI;
        let (deg, long) = my_hold(b, aim);
        let long = 20.0 + (long - 20.0) * left;
        let (butt, tip) = (
            off(c, face, deg + 180.0, 38.0 * ss(1.0, 1.4, b) * left),
            off(c, face, deg, long),
        );
        draw_lance(&mut pen, &[butt, tip], &look, light);
        let grown = ss(1.05, 1.35, b);
        if grown > 0.3 {
            draw_tip(&mut pen, tip, light);
            let way = (tip.0 - c.0, tip.1 - c.1);
            draw_guard(&mut pen, off(c, face, deg, 25.0 + 11.0 * grown * left), way, light);
        }
        self.glint(&mut pen, tip);
    }

    /// The hush before the second pass: a light on its lance's tip.
    fn glint(&self, pen: &mut Pen<'_>, tip: P2) {
        let g = (self.b - 4.76) / 0.26;
        if !(0.0..1.0).contains(&g) {
            return;
        }
        let r = 13.0 * dmath::sin(PI * g);
        for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
            pen.line(
                (tip.0 - r * dx, tip.1 - r * dy),
                (tip.0 + r * dx, tip.1 + r * dy),
                1.6,
                WHITE,
                1.0,
            );
        }
        pen.oval(tip, 0.28 * r, 0.28 * r, WHITE, 1.0);
    }

    /// What is left of it in the hand, `left` of that still out.
    fn stub(&self, pen: &mut Pen<'_>, face: f64, left: f64, light: V3) {
        let c = self.riders.me;
        let deg = -10.0 + 34.0 * ss(SHATTER, SHATTER + 0.35, self.b);
        let end = off(c, face, deg, RIM + 21.0 * left);
        let way = (end.0 - c.0, end.1 - c.1);
        draw_lance(pen, &[c, end], &Look::piece(0.0), light);
        jag(pen, end, way, light);
        draw_guard(pen, off(c, face, deg, 24.0 + 12.0 * left), way, light);
    }

    /// The stick comes out behind the ball again, `out` of it.
    fn stick_out(&self, pen: &mut Pen<'_>, out: f64, light: V3) {
        if out < 0.02 {
            return;
        }
        let st = &self.f.fs[self.k];
        let way = unit(sub(st.p, self.f.fs[1 - self.k].p));
        let at = |r: f64, y: f64| on_screen(self.f.cam, [st.p[0] + way[0] * r, st.p[1] + way[1] * r], y);
        let y = 0.92 * R + st.lift;
        let (from, to) = (at(0.52, y), at(1.72, y - 0.3));
        draw_lance(pen, &[from, along(from, to, out)], &Look::piece(0.0), light);
    }

    /// The bend: from its guard in a high arch to the spot on the enemy, over everything else.
    pub fn bent_lance(&self, fr: &mut Frame) {
        let b = self.b;
        let q = to_ud(self.f.fs[1 - self.k].p);
        let mut pen = self.pen(fr, q[0], q[1]);
        pen.z -= 0.6;
        let light = self.lit(q[0], q[1]).map(|v| v.max(0.9));
        let face = self.j.facing(true, b);
        let pts = self.bow(b);
        let tip = pts[pts.len() - 1];
        let hot = ss(BEND, BEND + 0.2, b);
        let look = Look {
            blue: true,
            wound: 0.35 * BEND,
            band: 8.0,
            hot,
            cracks: b > SHATTER - 0.17,
        };
        // the butt behind the hand
        let back = pts[1];
        let way = (back.0 - pts[0].0, back.1 - pts[0].1);
        draw_lance(&mut pen, &pts, &look, light);
        draw_guard(&mut pen, pts[0], way, light);
        draw_tip(&mut pen, tip, light);
        // the strain: small ticks fly off its outer side
        for i in 0..5_u64 {
            let at = 0.3 + 0.12 * i as f64;
            let u = ((b - BEND) * 5.0 + rnd(5, i)).rem_euclid(1.0);
            let q = pts[((pts.len() - 1) as f64 * at) as usize];
            let r0 = 7.0 + 7.0 * u;
            let a = (0.35 * face * (at - 0.5) * 6.0, -1.0);
            let n = dmath::hypot(a.0, a.1);
            let (x, y) = (a.0 / n, a.1 / n);
            let l = 5.0 * hot * (1.0 - u);
            if l > 1.0 {
                let (p0, p1) = ((q.0 + x * r0, q.1 + y * r0), (q.0 + x * (r0 + l), q.1 + y * (r0 + l)));
                pen.line(p0, p1, 3.0, INK, 1.0);
                pen.line(p0, p1, 1.3, HOT, 1.0);
            }
        }
    }

    /// The lance's line while it is bent, from the guard to its tip on the enemy.
    pub fn bow(&self, b: f64) -> Vec<P2> {
        let face = self.j.facing(true, b);
        let hand = |b: f64| {
            let (c, foe) = (self.ball(true, b), self.ball(false, b));
            let t = target(foe, face);
            let n = gap(c, t).max(1e-6);
            // the hand gives a little and turns up as the lance bows
            let give = ss(BEND, SHATTER, b);
            let q = (c.0 + (t.0 - c.0) / n * 36.0, c.1 + (t.1 - c.1) / n * 36.0);
            ((q.0 - 3.0 * face * give, q.1 - 15.0 * give), t)
        };
        let (a0, t0) = hand(BEND);
        let (a, t) = hand(b);
        let e = 1.0 - dmath::pow(1.0 - ramp(BEND, SHATTER - 0.06, b), 1.8);
        arch(a, t, gap(a0, t0) * (1.0 + 0.2 * e), face)
    }

    /// The enemy's lance: it comes with the horse, sags in the second pass, and falls when its rider flies.
    pub fn foe_lance(&self, fr: &mut Frame) {
        let look = Look {
            blue: false,
            wound: 0.2,
            band: 7.0,
            hot: 0.0,
            cracks: false,
        };
        let go = self.j.lets_go();
        if self.b >= go && go >= UP {
            return self.foe_drops(fr, &look, go);
        }
        // nobody has taken it yet: it stands in the saddle and goes where the horse goes
        let (c, deg) = if self.b < UP || go < UP {
            (self.holster(self.b), HELD)
        } else {
            (Some(self.riders.foe), foe_hold(self.b))
        };
        let Some(c) = c else {
            return;
        };
        let face = self.j.facing(false, self.b);
        let q = to_ud(self.f.fs[1 - self.k].p);
        let mut pen = self.pen(fr, q[0], q[1]);
        pen.z += 0.03;
        let light = self.lit(q[0], q[1]);
        let (butt, tip) = (off(c, face, deg + 180.0, 36.0), off(c, face, deg, FOE_LANCE));
        draw_lance(&mut pen, &[butt, tip], &look, light);
        draw_tip(&mut pen, tip, light);
        draw_guard(&mut pen, off(c, face, deg, 36.0), (tip.0 - c.0, tip.1 - c.1), light);
    }

    /// Let go at beat `go`: it drops, claps down on the floor and lies there, then sinks.
    fn foe_drops(&self, fr: &mut Frame, look: &Look, go: f64) {
        /// Pixels a second a second; beats it lies.
        const PULL: f64 = 920.0;
        const LIES: f64 = 2.2;
        let face = self.j.facing(false, go);
        let q = self.j.ball(false, go);
        let d = q[1] - 0.08;
        let deg0 = foe_hold(go - 1e-6);
        let mid0 = off(self.ball(false, go), face, deg0, 27.0);
        let floor = on_screen(self.f.cam, ud(0.0, d), 0.0).1;
        let high = (floor - mid0.1).max(1.0);
        let u = (self.b - go) * self.j.beat / (2.0 * high / PULL).sqrt();
        let (y, turn) = if u < 1.0 {
            (high * (1.0 - u * u), u)
        } else {
            let v = ((u - 1.0) / 0.55).min(1.0);
            (9.0 * 4.0 * v * (1.0 - v), 1.0 + 0.12 * dmath::sin(PI * v))
        };
        let deg = deg0 * (1.0 - turn);
        let mid = (mid0.0 + face * 16.0 * u.min(1.6), floor - y - 2.0);
        let sink = ramp(go + LIES, go + LANCE_GONE, self.b);
        let half = 63.0 * (1.0 - sink);
        if half < 4.0 {
            return;
        }
        let mut pen = self.pen(fr, q[0], d);
        let light = self.lit(q[0], d);
        let (butt, tip) = (off(mid, face, deg + 180.0, half), off(mid, face, deg, half));
        draw_lance(&mut pen, &[butt, tip], look, light);
        draw_tip(&mut pen, tip, light);
        if sink < 0.3 {
            draw_guard(
                &mut pen,
                off(mid, face, deg, 9.0),
                (tip.0 - mid.0, tip.1 - mid.1),
                light,
            );
        }
    }

    /// Where the enemy's lance stands on its horse until a rider takes it.
    fn holster(&self, b: f64) -> Option<P2> {
        let s = self.j.steed(false, b)?;
        let foot = on_screen(self.f.cam, ud(s.u, s.d), 0.0);
        Some((foot.0, foot.1 - s.y - s.horse.seat() - RIM))
    }
}

/// Whether the enemy's lance shows.
pub(super) fn foe_lance_shown(j: &Tilt, b: f64) -> bool {
    b < j.lets_go() + LANCE_GONE && (b < SHATTER || j.lets_go() < SHATTER || j.burst.is_some())
}

/// The shadows of the two lances: they are the warning.
pub(super) fn lance_shadows(
    j: &Tilt,
    r: &Riders,
    f: &FrameCtx<'_>,
    k: usize,
    b: f64,
    spot: V3,
) -> Vec<Vec<(f64, f64)>> {
    let mut out = Vec::new();
    if !(UP..SHATTER).contains(&b) || j.stopped().is_some_and(|c| b > c) {
        return out;
    }
    for mine in [true, false] {
        let face = j.facing(mine, b);
        let (c, foe) = if mine { (r.me, r.foe) } else { (r.foe, r.me) };
        let (deg, long) = if mine {
            let t = target(foe, face);
            my_hold(b, dmath::atan2(c.1 - t.1, face * (t.0 - c.0)) * 180.0 / PI)
        } else {
            (foe_hold(b), FOE_LANCE)
        };
        let st = &f.fs[if mine { k } else { 1 - k }];
        let q = to_ud(st.p);
        let a = deg * PI / 180.0;
        let (du, dy) = (face * long / ACROSS * dmath::cos(a), long / HIGH * dmath::sin(a) * 0.6);
        let y = R + st.lift;
        let p = |s: f64, d: f64| world(ud(q[0] + du * s, q[1] + d), y + dy * s);
        out.push(cast(&[p(0.2, -0.07), p(1.0, -0.07), p(1.0, 0.07), p(0.2, 0.07)], spot));
    }
    out
}

// ------------------------------------------------------------------ the pieces

/// A piece of the broken lance: across, toward the camera, up (ring units); how it is turned; whether it lies.
pub(super) struct Piece {
    pub at: [f64; 3],
    turn: f64,
    pub lies: bool,
    /// How much of it still shows, as it goes.
    left: f64,
}

/// A thrown thing after `t` seconds: how far it has gone (seconds of flight, the slides counted less) and how high it is,
/// thrown up from `y` with `v`, bouncing with `keep` of its speed.
fn thrown(y: f64, v: f64, keep: f64, bounces: usize, t: f64) -> (f64, f64, bool) {
    let mut left = t;
    let mut gone = 0.0;
    let mut slow = 1.0;
    let (mut y, mut v) = (y.max(0.0), v);
    for _ in 0..=bounces {
        let down = (v + (v * v + 2.0 * GRAVITY * y).sqrt()) / GRAVITY;
        if left < down {
            return (gone + slow * left, y + v * left - GRAVITY * left * left / 2.0, false);
        }
        left -= down;
        gone += slow * down;
        v = keep * (GRAVITY * down - v);
        y = 0.0;
        slow *= 0.5;
    }
    // it slides out
    (gone + slow * 0.16 * (1.0 - dmath::exp(-left / 0.16)), 0.0, true)
}

impl Stage<'_> {
    /// The splinters and the tip.
    pub fn pieces(&self) -> Vec<Piece> {
        /// For a moment they hang where the lance was (seconds).
        const HANG: f64 = 0.1;
        let (j, b, cam) = (self.j, self.b, self.f.cam);
        let age = (b - SHATTER) * j.beat;
        let mut out = Vec::new();
        if j.burst.is_none() || !(0.0..(LIE + 2.0) * j.beat).contains(&age) {
            return out;
        }
        let t = if age < HANG { 0.22 * age } else { age - 0.78 * HANG };
        let pts = self.bow(SHATTER - 1e-6);
        let face = -j.way;
        for n in 0..=SPLINTERS.len() {
            let seed = 700 + n as u64;
            let tip = n == SPLINTERS.len();
            let s = if tip {
                1.0
            } else {
                (n as f64 + 0.5) / SPLINTERS.len() as f64
            };
            let i = ((pts.len() - 1) as f64 * s) as usize;
            let q = pts[i];
            let (a, c) = (pts[i.saturating_sub(1)], pts[(i + 1).min(pts.len() - 1)]);
            let d0 = LANE * (2.0 * s - 1.0);
            let base = on_screen(cam, ud(0.0, d0), 0.0);
            let (u0, y0) = ((q.0 - base.0) / ACROSS, (base.1 - q.1) / HIGH);
            // most fly on the way the lance went, some back; each goes up first
            let r = |i: u64| rnd(seed, i);
            let (vu, vd, vy) = if tip {
                (-face * 1.1, 0.9, 13.0)
            } else {
                (
                    face * (-3.4 + 1.05 * n as f64 + 1.2 * r(1)),
                    3.6 * (((n * 3) % 7) as f64 / 6.0 - 0.3),
                    5.0 + 6.0 * r(3),
                )
            };
            let (keep, bounces) = if tip { (0.55, 3) } else { (0.38, 2) };
            let (gone, y, lies) = thrown(y0, vy, keep, bounces, t);
            let d = d0 + vd * gone;
            // thrown back by the ropes
            let room = 3.6 - d.abs();
            let u = u0 + vu * gone;
            let u = if u.abs() > room {
                u.signum() * (1.4 * room - 0.4 * u.abs())
            } else {
                u
            };
            let spin = (if n % 2 == 0 { 1.0 } else { -1.0 }) * (13.0 + 12.0 * r(4));
            let away = LIE + 0.16 * n as f64;
            out.push(Piece {
                at: [u, d, y],
                turn: dmath::atan2(c.1 - a.1, c.0 - a.0) + spin * gone,
                lies,
                left: 1.0 - ramp(away, away + 0.3, b - SHATTER),
            });
        }
        out
    }

    /// One of the splinters, or the brass tip.
    pub fn piece(&self, fr: &mut Frame, n: usize) {
        let all = self.pieces();
        let Some(q) = all.get(n).filter(|q| q.left > 0.05) else {
            return;
        };
        let mut pen = self.pen(fr, q.at[0], q.at[1]);
        if q.lies {
            pen.z += 2.2;
        }
        let light = self.lit(q.at[0], q.at[1]);
        let c = on_screen(self.f.cam, ud(q.at[0], q.at[1]), q.at[2]);
        if n >= SPLINTERS.len() {
            return draw_tip(&mut pen, (c.0, c.1 - 4.0), light);
        }
        let half = SPLINTERS[n] / 2.0 * q.left;
        let (x, y) = (dmath::cos(q.turn), dmath::sin(q.turn));
        // lying, it is seen from above at a slant
        let y = if q.lies { 0.7 * y } else { y };
        let (a, b) = (
            (c.0 - half * x, c.1 - 3.0 - half * y),
            (c.0 + half * x, c.1 - 3.0 + half * y),
        );
        draw_lance(&mut pen, &[a, b], &Look::piece(0.17 * n as f64), light);
        if q.left > 0.9 {
            jag(&mut pen, a, (-x, -y), light);
            jag(&mut pen, b, (x, y), light);
        }
    }
}
