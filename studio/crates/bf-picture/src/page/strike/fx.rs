//! What a show draws with ([`Fx`]): a verb for each thing that can be seen of a strike. The module's own page
//! ([`super`]) says how a show is written; the guide with a picture of every verb is
//! `docs/studio/bar-fight/shows.md`.

use std::sync::Arc;

use bf_core::dmath;

use super::air::{self, Air, Band, Eye, HIGH, INK, MID, P3, Shade, WHITE, What, grow, hex, luma, mix, straight};
use super::geom::{P, TAU, along, angle, bump, cos, dist, ei, eo, lerp, off, polar, rnd, seg, sin};
use super::pen::{Layer, Pen};
use super::struck::Lamp;
use super::tool::{Place, Tool};
use crate::camera::V3;
use crate::config::{H, W};

/// How long an impact star lives, seconds.
pub const STAR_S: f64 = 0.1;
/// How long a strike's light takes to go, seconds.
pub const FLASH_S: f64 = 0.4;
/// Paper dust: the colour of what a blow throws up off the page.
pub const DUST: V3 = hex(0xe9dcc3);
/// Smoke.
pub const SMOKE: V3 = hex(0x9b8f94);
/// A scrap of paper.
pub const SCRAP: V3 = hex(0xfaf1da);
/// Polished brass: its colour, its bright side and its deep one.
pub const BRASS: V3 = hex(0xf0ac24);
pub const BRASS_HI: V3 = hex(0xffe08a);
pub const BRASS_LO: V3 = hex(0xa85f12);
/// Silver: its colour, its bright side and its deep one.
pub const SILVER: V3 = hex(0xd5dbe6);
pub const SILVER_HI: V3 = hex(0xffffff);
pub const SILVER_LO: V3 = hex(0x7d8799);
/// The red of friendly fire (design 6.4): nothing else a show draws may be mistaken for it on a ball's own side.
pub const FRIENDLY: V3 = hex(0xff3b3b);

/// The most lights a frame's shows throw on the page at once: the strongest are kept.
const MOST_LIGHTS: usize = 6;
/// How things thrown fall, balls a second a second.
const FALL: f64 = 21.0;

/// How a show moves and marks a ball for this frame; several on one ball add up. The ball's place in the game does not
/// change: it is back where it stood as soon as no show poses it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// How far it stands from its place, in balls.
    pub off: P,
    /// How far it is lifted off the page, in balls: it is drawn bigger and its shadow leaves it.
    pub lift: f64,
    /// Its size, a share of its own.
    pub size: f64,
    /// Squashed (below 0) or stretched (above 0) along the angle [`Pose::way`], as a share: -0.3 is a hard blow.
    pub squash: f64,
    /// The angle it is squashed along.
    pub way: f64,
    /// How far it is rolled, in degrees (its instrument with it).
    pub roll: f64,
    /// How white it is, 0 to 1: a blow's flash.
    pub white: f64,
    /// How much it glows in its own colour, 0 to 1.
    pub glow: f64,
}

impl Pose {
    /// As it stands.
    pub const REST: Pose = Pose {
        off: (0.0, 0.0),
        lift: 0.0,
        size: 1.0,
        squash: 0.0,
        way: 0.0,
        roll: 0.0,
        white: 0.0,
        glow: 0.0,
    };

    /// Both at once.
    pub(crate) fn and(self, o: Pose) -> Pose {
        let stronger = if o.squash.abs() > self.squash.abs() { o } else { self };
        Pose {
            off: (self.off.0 + o.off.0, self.off.1 + o.off.1),
            lift: self.lift + o.lift,
            size: self.size * o.size,
            squash: stronger.squash,
            way: stronger.way,
            roll: self.roll + o.roll,
            white: self.white.max(o.white),
            glow: self.glow.max(o.glow),
        }
    }
}

/// Light thrown on the paper, the notes and the balls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Light {
    pub(crate) at: P3,
    pub(crate) col: V3,
    pub(crate) k: f64,
    pub(crate) r: f64,
}

/// Light added to the picture for the bloom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shine {
    pub(crate) at: P,
    pub(crate) r: f64,
    pub(crate) col: V3,
    pub(crate) k: f64,
}

/// The paper swelling in rings round a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ripple {
    pub(crate) at: P,
    /// How far out its front is.
    pub(crate) front: f64,
    /// From one crest to the next.
    pub(crate) wave: f64,
    /// How many crests follow the front.
    pub(crate) n: f64,
    /// How high it stands: about 0.1 to 0.5.
    pub(crate) amp: f64,
}

/// Everything a frame's shows drew, for the frame's passes to take in.
#[derive(Default)]
pub(crate) struct Struck {
    /// How the frame lays the page on the screen, and how many page units a ball's radius is.
    pub(crate) eye: Eye,
    pub(crate) u: f64,
    /// The turns a show draws: today's drawing leaves them out.
    pub(crate) turns: Vec<usize>,
    /// The turns whose mark on the page a show draws.
    pub(crate) marks: Vec<usize>,
    /// The balls whose dome, ice or charge a show draws (the ball, and when it was given it).
    pub(crate) worn: Vec<(usize, f64)>,
    /// The turns whose target ring a show does without.
    pub(crate) unringed: Vec<usize>,
    /// Paint on the paper, under the light; and light painted on the page.
    pub(crate) paper: Option<Layer>,
    pub(crate) light: Option<Layer>,
    pub(crate) air: Vec<Air>,
    pub(crate) shade: Option<Shade>,
    pub(crate) lights: Vec<Light>,
    /// The strongest of them, in page units.
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) shines: Vec<Shine>,
    pub(crate) ripples: Vec<Ripple>,
    pub(crate) poses: Vec<(usize, Pose)>,
    /// How far the lamp is down, 0 to 1.
    pub(crate) dim: f64,
}

impl Struck {
    /// How the shows pose the ball `ball`, if they do.
    pub(crate) fn pose(&self, ball: usize) -> Option<Pose> {
        (self.poses.iter())
            .filter(|(b, _)| *b == ball)
            .map(|&(_, p)| p)
            .reduce(Pose::and)
    }
}

/// What a show draws with: see the module.
///
/// Lengths are in balls (1 is the radius the balls are drawn with), points are page points in balls, times are seconds.
/// Verbs take points in the air as [`up`]`(p, h)`, `h` balls over the page.
pub struct Fx {
    pub(super) eye: Eye,
    /// The page point under the lamp: shadows fall away from it.
    pub(super) lamp: P,
    pub(crate) out: Struck,
    /// How much of their size solid things have, 1 to 0 (a show's things shrink away as it leaves).
    pub solid: f64,
    /// The turn being drawn.
    pub(super) turn: usize,
}

/// The page point `p` at the height `h`.
pub fn up(p: P, h: f64) -> P3 {
    (p.0, p.1, h)
}

impl Fx {
    /// Nothing drawn yet, on the frame `eye` sees, the lamp over the page point `lamp`.
    pub(crate) fn new(eye: Eye, lamp: P) -> Fx {
        Fx {
            eye,
            lamp,
            out: Struck::default(),
            solid: 1.0,
            turn: 0,
        }
    }

    /// All is drawn: the solid things cast their shadows, the strongest lights are kept. `u` is how many page units a
    /// ball's radius is.
    pub(crate) fn done(mut self, u: f64) -> Struck {
        if self.out.air.iter().any(|a| a.casts) {
            let mut shade = Shade::new(W, H);
            for a in &self.out.air {
                air::cast(&mut shade, &self.eye, a, self.lamp);
            }
            self.out.shade = Some(shade);
        }
        self.out.lights.sort_by(|a, b| (b.k * b.r).total_cmp(&(a.k * a.r)));
        self.out.lights.truncate(MOST_LIGHTS);
        self.out.lamps = self.out.lights.iter().map(|l| Lamp::of(l, u)).collect();
        (self.out.eye, self.out.u) = (self.eye, u);
        self.out
    }

    /// Whether the round of radius `r` about `p` shows in the frame: what lies far off it need not be drawn.
    pub fn seen(&self, p: P, r: f64) -> bool {
        let (x, y) = self.eye.at(p);
        let r = r * self.eye.rp;
        x + r >= 0.0 && x - r <= W as f64 && y + r >= 0.0 && y - r <= H as f64
    }

    /// How many screen pixels a ball's radius is in this frame, for what must be a number of pixels.
    pub fn px(&self) -> f64 {
        self.eye.rp
    }

    // ---- on the paper

    /// A pen that paints on the paper: the lamp's light and the shadows fall on it, and the notes stand over it. Soot,
    /// paint, spilt ink, cracks, painted lines.
    pub fn paper(&mut self) -> Pen<'_> {
        Pen {
            on: self.out.paper.get_or_insert_with(|| Layer::new(W, H)),
            eye: self.eye,
        }
    }

    /// A pen that draws in light on the page: it shines by itself, whatever the lamp does.
    pub fn light(&mut self) -> Pen<'_> {
        Pen {
            on: self.out.light.get_or_insert_with(|| Layer::new(W, H)),
            eye: self.eye,
        }
    }

    /// A pool of coloured light lying on the page round `at`, `r` out, soft at its edge. It costs little: use it where
    /// [`Fx::lit`] would need more lights than a frame has.
    pub fn pool(&mut self, at: P, r: f64, col: V3, k: f64) {
        if k <= 0.0 || r <= 0.0 || !self.seen(at, r) {
            return;
        }
        const N: u32 = 12;
        let mut pen = self.light();
        for i in 0..N {
            pen.disc(at, r * (1.0 - f64::from(i) / f64::from(N)), col, (0.075 * k).min(0.5));
        }
    }

    /// A shock running out over the page round `at` to the radius `r` as `u` goes from 0 to 1: a hard bright ring with a
    /// white front, a wake of light in it and a dark line before it.
    pub fn shock(&mut self, at: P, r: f64, u: f64, col: V3) {
        if u <= 0.0 || u >= 1.0 || !self.seen(at, r + 1.0) {
            return;
        }
        let (now, left) = (r * eo(u), 1.0 - u);
        let w = 0.08 + 0.32 * left;
        let on = (left * 2.2).min(1.0);
        self.paper().ring(at, now + w / 2.0 + 0.06, 0.13, INK, 0.75 * on);
        let wake = (now * 0.45).min(1.5);
        let mut pen = self.light();
        for i in 0..3 {
            let q = (f64::from(i) + 0.5) / 3.0;
            let r = now - w / 2.0 - wake * q;
            if r > 0.0 {
                pen.ring(at, r, wake / 3.0, col, 0.26 * (1.0 - q) * on);
            }
        }
        pen.ring(at, now, w, col, 0.95 * on);
        pen.ring(at, now + w * 0.2, (w * 0.36).max(0.05), WHITE, 0.9 * on);
    }

    /// Soot blown out over the paper round `at`, `r` in radius, `a` dark (0 to 1): ragged, from `seed`.
    pub fn scorch(&mut self, at: P, r: f64, a: f64, seed: u64) {
        if a <= 0.0 || !self.seen(at, r) {
            return;
        }
        let ragged = |k: f64| -> Vec<P> {
            (0..30u64)
                .map(|i| {
                    let long = if i % 2 == 0 {
                        0.72 + 0.28 * rnd(seed, i)
                    } else {
                        0.42 + 0.2 * rnd(seed, i)
                    };
                    polar(at, i as f64 * TAU / 30.0, r * long * k)
                })
                .collect()
        };
        let mut pen = self.paper();
        for (k, w) in [(1.0, 0.30), (0.78, 0.34), (0.52, 0.38)] {
            pen.poly(&ragged(k), hex(0x2a1710), w * a);
        }
    }

    /// Cracks torn in the paper from `at`: `n` of them, `r` long, each forking, grown by `u` (0 to 1).
    pub fn cracks(&mut self, at: P, r: f64, n: u32, u: f64, a: f64, seed: u64) {
        if u <= 0.0 || a <= 0.0 || !self.seen(at, 1.3 * r) {
            return;
        }
        let mut lines: Vec<(Vec<P>, f64)> = Vec::new();
        for i in 0..u64::from(n) {
            let mut an = (i as f64 + 0.7 * rnd(seed, i)) * TAU / f64::from(n);
            let long = r * (0.6 + 0.4 * rnd(seed, 20 + i)) * u.min(1.0);
            let mut p = polar(at, an, 0.10 * r);
            let mut line = vec![p];
            for j in 0..5u64 {
                an += 0.9 * (rnd(seed + 7 * i, 40 + j) - 0.5);
                p = polar(p, an, long / 5.0);
                line.push(p);
                if j == 2 {
                    let fork = an + if rnd(seed + i, 60) > 0.5 { 0.8 } else { -0.8 };
                    lines.push((vec![p, polar(p, fork, 0.28 * long)], 0.07));
                }
            }
            lines.push((line, 0.13));
        }
        let mut pen = self.paper();
        // (the torn edge that faces the lamp is lit: a pale line along the dark one)
        for (line, w) in &lines {
            let lit: Vec<P> = line.iter().map(|p| (p.0 + 0.045, p.1 + 0.055)).collect();
            pen.stroke(&lit, *w, 0.03, WHITE, 0.75 * a);
        }
        for (line, w) in &lines {
            pen.stroke(line, *w, 0.02, hex(0x2a1a18), a);
        }
    }

    /// A jagged star of light thrown on the page round `at`, its longest spikes `r` out: what a hard blow lights for a
    /// moment. `a` its strength.
    pub fn splat(&mut self, at: P, r: f64, col: V3, a: f64, seed: u64) {
        if a <= 0.0 || r <= 0.0 || !self.seen(at, r) {
            return;
        }
        let spiky = |k: f64| -> Vec<P> {
            (0..26u64)
                .map(|i| {
                    let long = if i % 2 == 0 { 0.62 + 0.38 * rnd(seed, i) } else { 0.40 };
                    let an = (i as f64 + 0.4 * (rnd(seed, 50 + i) - 0.5)) * TAU / 26.0;
                    polar(at, an, r * long * k)
                })
                .collect()
        };
        let edge = 1.0 + 0.05 / r.max(0.2);
        self.paper().poly(&spiky(edge), INK, 0.5 * a);
        let mut pen = self.light();
        pen.poly(&spiky(1.0), col, 0.8 * a);
        pen.poly(&spiky(0.66), mix(col, WHITE, 0.55), 0.85 * a);
    }

    /// A skid of light on the page from `p` to `q`, `w` wide at `q` and running out toward `p`.
    pub fn lane(&mut self, p: P, q: P, w: f64, col: V3, k: f64) {
        let l = dist(p, q);
        if l < 0.02 || k <= 0.0 {
            return;
        }
        let ang = angle(p, q);
        let mut pen = self.light();
        for (s, a, from) in [(1.0, 0.24, 0.0), (0.62, 0.34, 0.12), (0.26, 0.6, 0.3)] {
            let (h, p) = (w * s / 2.0, along(p, q, from));
            pen.poly(
                &[
                    off(p, ang, 0.0, 0.25 * h),
                    off(q, ang, 0.0, h),
                    off(q, ang, 0.0, -h),
                    off(p, ang, 0.0, -0.25 * h),
                ],
                if s < 0.3 { mix(col, WHITE, 0.5) } else { col },
                (a * k).min(1.0),
            );
        }
    }

    /// The paper itself swells in rings round `at`, like water a stone fell in: its front `front` out, `n` crests behind
    /// it, `wave` from crest to crest, `amp` high (0.1 is a shiver, 0.5 a swell). The staves and the notes bend with it.
    pub fn ripple(&mut self, at: P, front: f64, wave: f64, n: f64, amp: f64) {
        if amp > 0.0 && front > 0.0 && wave > 0.0 && n > 0.0 && self.seen(at, front) {
            self.out.ripples.push(Ripple {
                at,
                front,
                wave,
                n,
                amp,
            });
        }
    }

    // ---- in the air

    /// Puts a thing in the air at the height `h`: in the order they come, under the balls below [`MID`] and over them
    /// from it up.
    fn put(&mut self, h: f64, casts: bool, what: What) {
        self.out.air.push(Air { h, casts, what });
    }

    /// A solid thing ([`Tool`]).
    pub fn tool(&mut self, mut tool: Tool) {
        if self.solid < 0.05 {
            return;
        }
        if self.solid < 1.0 {
            tool.shrink(self.solid);
        }
        self.loose(tool);
    }

    /// A solid thing already on its way: whole, whatever [`Fx::solid`] says.
    fn loose(&mut self, tool: Tool) {
        if !tool.parts.is_empty() {
            self.put(tool.place.at.2, true, What::Body(tool.parts));
        }
    }

    /// A band along `pts` (each with its half width) at the height `h`: `core` of its width white hot, with a dark
    /// outline (`ink`) or without, `a` strong.
    #[allow(clippy::too_many_arguments)] // a band's own numbers
    pub fn band(&mut self, h: f64, pts: impl Into<Arc<[(P, f64)]>>, col: V3, core: f64, ink: bool, a: f64) {
        let pts = pts.into();
        if a <= 0.0 || pts.len() < 2 {
            return;
        }
        let casts = ink && a >= 0.6;
        self.put(
            h,
            casts,
            What::Band(Band {
                pts,
                col,
                core,
                ink,
                a: a.min(1.0),
            }),
        );
    }

    /// A crescent swung round `c`: `r` out, from the angle `a0` to `a1`, `w` wide at its fullest near the end that leads
    /// (`a1`). Give it a growing `a1` to swing it: a slash.
    #[allow(clippy::too_many_arguments)] // a crescent's own numbers
    pub fn blade(&mut self, c: P3, r: f64, a0: f64, a1: f64, w: f64, col: V3, a: f64) {
        const N: u32 = 22;
        let pts: Vec<(P, f64)> = (0..=N)
            .map(|i| {
                let u = f64::from(i) / f64::from(N);
                let full = bump(dmath::pow(u, 1.7));
                (polar((c.0, c.1), lerp(a0, a1, u), r), w / 2.0 * full)
            })
            .collect();
        self.band(c.2, pts, col, 0.42, true, a);
    }

    /// A beam from `p` to `q`, `w` wide: its outline, its body and a white core, with light along it.
    pub fn beam(&mut self, p: P3, q: P3, w: f64, col: V3, a: f64) {
        let (from, to) = ((p.0, p.1), (q.0, q.1));
        self.band(
            p.2.max(q.2),
            straight(from, to, 1, w / 2.0, w / 2.0),
            col,
            0.45,
            true,
            a,
        );
        let n = (dist(from, to) / 1.6).ceil().clamp(1.0, 24.0) as u32;
        for i in 0..=n {
            self.glow(
                up(along(from, to, f64::from(i) / f64::from(n)), p.2),
                1.2 * w,
                col,
                0.22 * a,
            );
        }
    }

    /// Lightning along `pts`, `w` wide, jumping to a new way each time `flick` changes.
    pub fn bolt(&mut self, h: f64, pts: &[P], w: f64, col: V3, a: f64, flick: u64) {
        let mut line: Vec<(P, f64)> = Vec::new();
        for (i, q) in pts.windows(2).enumerate() {
            let n = (dist(q[0], q[1]) / 0.52).ceil().clamp(3.0, 18.0) as u64;
            let ang = angle(q[0], q[1]);
            for j in 0..n {
                let wild = if j == 0 { 0.0 } else { 0.62 };
                let side = wild * (rnd(flick * 131 + i as u64 * 17, j) - 0.5);
                let p = off(along(q[0], q[1], j as f64 / n as f64), ang, 0.0, side);
                line.push((p, w / 2.0 * (0.7 + 0.6 * rnd(flick + 5, j))));
            }
        }
        if let Some(&last) = pts.last() {
            line.push((last, w / 2.0));
        }
        for (p, _) in line.iter().step_by(3) {
            self.glow(up(*p, h), 4.0 * w, col, 0.4 * a);
        }
        self.band(h, line, col, 0.5, true, a);
    }

    /// A trail through `pts` (oldest first), `w` wide at the last and running out to the first: no outline, light over
    /// what it crosses.
    pub fn trail(&mut self, h: f64, pts: &[P], w: f64, col: V3, a: f64) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let pts: Vec<(P, f64)> = (pts.iter().enumerate())
            .map(|(i, &p)| (p, w / 2.0 * (0.12 + 0.88 * i as f64 / (n - 1) as f64)))
            .collect();
        self.band(h, pts, col, 0.35, false, a);
    }

    /// A ball of stuff flying: at the last of `path` (oldest first) with its trail behind it, `r` in radius.
    pub fn shot(&mut self, h: f64, path: &[P], r: f64, col: V3) {
        let Some(&at) = path.last() else { return };
        self.trail(h, path, 1.7 * r, col, 0.6);
        let mut ball = Tool::new(Place::facing(up(at, h), 0.0));
        ball.dot((0.0, 0.0), r, col)
            .dot((-0.28 * r, 0.30 * r), 0.34 * r, mix(col, WHITE, 0.85))
            .flat();
        self.tool(ball);
        self.glow(up(at, h), 3.0 * r, col, 0.4);
    }

    /// An impact star at `at`, `r` out to its spikes: big and white hot for two frames, broken open for one more, gone
    /// after a tenth of a second. The hit stop holds its first frame, so set it beside the ball it strikes, not on its
    /// middle.
    pub fn star(&mut self, at: P3, r: f64, col: V3, age: f64, seed: u64) {
        if (0.0..STAR_S).contains(&age) {
            // (a pale one is deepened, so its white middle still stands out)
            let col = mix(INK, col, (190.0 / luma(col).max(1.0)).min(1.0));
            self.put(at.2, false, What::Star((at.0, at.1), r, col, age / STAR_S, seed));
        }
    }

    /// A puff of dust or smoke, `r` in radius at its fullest, swelling and thinning as `u` goes from 0 to 1.
    pub fn puff(&mut self, at: P3, r: f64, col: V3, u: f64, seed: u64) {
        if (0.0..1.0).contains(&u) && self.seen((at.0, at.1), 2.0 * r) {
            self.put(at.2, false, What::Puff((at.0, at.1), r, col, u, seed));
        }
    }

    /// Dust thrown up in a ring round `at`: `r` out at the end, as `u` goes from 0 to 1.
    pub fn dust(&mut self, at: P, r: f64, u: f64, seed: u64) {
        if !(0.0..1.0).contains(&u) {
            return;
        }
        for i in 0..9u64 {
            let an = (i as f64 + 0.6 * rnd(seed, i)) * TAU / 9.0;
            let out = r * (0.55 + 0.45 * eo(u)) * (0.85 + 0.3 * rnd(seed, 30 + i));
            let size = r * (0.22 + 0.13 * rnd(seed, 50 + i));
            self.puff(up(polar(at, an, out), 0.15 + 0.25 * u), size, DUST, u, seed * 13 + i);
        }
    }

    /// A cartoon explosion `r` out round `at`, `age` seconds old: a billowing ball of layered fire with a white heart
    /// that breaks up into smoke, gone after 0.85 s. `cols`: its outer, middle and inner fire.
    pub fn boom(&mut self, at: P3, r: f64, age: f64, cols: [V3; 3], seed: u64) {
        if !(0.0..0.85).contains(&age) {
            return;
        }
        const BURNS: f64 = 0.38;
        let u = seg(age, 0.0, BURNS);
        if u < 1.0 {
            // it swells at once, then rolls, its fire cooling before the smoke closes over it
            let swell = 0.82 + 0.34 * eo(2.2 * u) + 0.08 * u;
            let mut ball = Tool::new(Place::facing(at, 0.9 * u + seed as f64));
            let dying = 1.0 - ei(seg(u, 0.55, 1.0));
            let ash = mix(cols[0], hex(0x68505c), u * u);
            ball.dot((0.0, 0.0), r * 0.74 * swell * dying, ash);
            let layers = [
                (8, 0.68, 0.40, ash, 1.0 - 0.45 * ei(seg(u, 0.6, 1.0))),
                (7, 0.52, 0.36, mix(cols[1], cols[0], u), 1.0 - seg(u, 0.4, 0.8)),
                (6, 0.30, 0.32, cols[2], 1.0 - seg(u, 0.25, 0.7)),
            ];
            for (n, out, size, col, left) in layers {
                for i in 0..n {
                    let an = (f64::from(i) + 0.3 * f64::from(n)) * TAU / f64::from(n);
                    // (each lobe boils in its own time)
                    let wild = 0.86 + 0.14 * f64::from((i * 5 + n) % 3) * (0.6 + 0.4 * cos(9.0 * u + f64::from(i * 2)));
                    if left > 0.3 {
                        let c = polar((0.0, 0.0), an, r * out * swell * wild * (0.35 + 0.65 * dying));
                        ball.dot(c, r * size * wild * left, col);
                    }
                }
            }
            if u < 0.4 {
                ball.dot((0.0, 0.0), r * 0.34 * (1.0 - 1.6 * u), WHITE).hot();
            }
            self.tool(ball);
            self.lit(at, cols[1], 1.6 * (1.0 - u), 2.4 * r);
        }
        for i in 0..9u64 {
            let an = (i as f64 + 0.3) * TAU / 9.0;
            let u = seg(age, 0.6 * BURNS + 0.02 * (i % 3) as f64, 0.85);
            if u > 0.0 {
                let p = polar((at.0, at.1), an, r * (0.55 + 0.5 * eo(u)));
                self.puff(up(p, at.2), 0.42 * r, mix(hex(0x785458), SMOKE, u), u, 120 + i + seed);
            }
        }
    }

    /// `n` splinters thrown from `at` `age` seconds ago, `speed` balls a second: they fly, fall, bounce once off the page
    /// and lie there, gone after `life`. `way` throws them mostly that way.
    #[allow(clippy::too_many_arguments)] // a throw's own numbers
    pub fn chips(&mut self, at: P3, way: Option<f64>, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        for i in 0..n {
            let ends = life * (0.65 + 0.35 * rnd(seed, 60 + i));
            if age >= ends {
                continue;
            }
            let (p, spin) = thrown(at, way, age, speed, seed.wrapping_mul(31) + i);
            let long = (0.13 + 0.17 * rnd(seed, 80 + i)) * (1.0 - 0.6 * seg(age, 0.7 * ends, ends));
            let wide = 0.055 + 0.05 * rnd(seed, 90 + i);
            let tone = [col, mix(col, WHITE, 0.35), mix(col, INK, 0.3)][(i % 3) as usize];
            let mut chip = Tool::new(Place::facing(p, spin));
            chip.slab(
                &[
                    (-long, -wide),
                    (long * 0.6, -1.4 * wide),
                    (long, 0.2 * wide),
                    (-long * 0.4, 1.4 * wide),
                ],
                tone,
            );
            self.loose(chip);
        }
    }

    /// `n` scraps of paper torn off the page at `at`: pale, bigger and slower than splinters, turning over as they fall.
    pub fn scraps(&mut self, at: P3, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        for i in 0..n {
            let ends = life * (0.6 + 0.4 * rnd(seed, 160 + i));
            if age >= ends {
                continue;
            }
            let (p, spin) = thrown(
                at,
                None,
                age,
                speed * (0.6 + 0.4 * rnd(seed, i)),
                seed.wrapping_mul(53) + i,
            );
            let r = (0.18 + 0.16 * rnd(seed, 180 + i)) * (1.0 - seg(age, 0.8 * ends, ends));
            let flip = if p.2 > 0.12 { cos(9.0 * age + i as f64) } else { 0.9 };
            let place = Place::facing(p, 0.4 * spin).scaled(1.0, flip.abs().max(0.25));
            self.loose(torn(place, r, col, seed + i));
        }
    }

    /// `n` drops (ink, water, beer) thrown up from `at` `age` seconds ago; each is gone where it lands.
    #[allow(clippy::too_many_arguments)] // a throw's own numbers
    pub fn splash(&mut self, at: P3, way: Option<f64>, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        for i in 0..n {
            let fly = |age: f64| thrown(at, way, age, speed, seed.wrapping_mul(43) + i).0;
            let (p, q) = (fly(age), fly((age - 0.03).max(0.0)));
            if p.2 <= 0.09 {
                continue;
            }
            let r = (0.08 + 0.09 * rnd(seed, 70 + i)) * (1.0 - 0.5 * seg(age, 0.6 * life, life));
            let mut drop = Tool::new(Place::along(p, angle((q.0, q.1), (p.0, p.1))));
            // a round drop with its tail behind it
            drop.taper(&[(-2.6 * r, 0.0), (0.0, 0.0)], 0.3 * r, r, col)
                .dot((0.0, 0.0), r, col)
                .dot((-0.1 * r, 0.3 * r), 0.36 * r, WHITE)
                .flat();
            self.loose(drop);
        }
    }

    /// A hoop round `at`, `r` in radius and `w` thick, `a` strong: a fat ring of force in the air.
    pub fn ring3(&mut self, at: P3, r: f64, w: f64, col: V3, a: f64) {
        if r <= 0.0 || a <= 0.0 || !self.seen((at.0, at.1), r + w) {
            return;
        }
        let n = (r * 14.0).clamp(24.0, 72.0) as u32;
        let pts: Vec<(P, f64)> = (0..=n)
            .map(|i| (polar((at.0, at.1), f64::from(i % n) * TAU / f64::from(n), r), w / 2.0))
            .collect();
        self.band(at.2, pts, col, 0.34, true, a);
    }

    /// A crescent of sound round `at`: an arc `r` out from the angle `a0` to `a1`, `w` thick in its middle, thinning to
    /// its ends.
    #[allow(clippy::too_many_arguments)] // an arc's own numbers
    pub fn arc3(&mut self, at: P3, r: f64, a0: f64, a1: f64, w: f64, col: V3, a: f64) {
        let n = ((a1 - a0).abs() * r / 0.38).ceil().clamp(8.0, 40.0) as u32;
        let pts: Vec<(P, f64)> = (0..=n)
            .map(|i| {
                let u = f64::from(i) / f64::from(n);
                let full = dmath::pow(bump(0.06 + 0.88 * u), 0.7);
                (polar((at.0, at.1), lerp(a0, a1, u), r), w / 2.0 * full)
            })
            .collect();
        self.band(at.2, pts, col, 0.36, true, a);
    }

    /// A blast of sound out of `at` toward `ang`: `n` crescents `spread` to each side, travelling `len` as `u` goes from 0
    /// to 1, with their light.
    #[allow(clippy::too_many_arguments)] // a blast's own numbers
    pub fn blast(&mut self, at: P3, ang: f64, len: f64, spread: f64, col: V3, u: f64, n: u32) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        for i in 0..n {
            let q = u * (1.0 + 0.17 * f64::from(n - 1)) - 0.17 * f64::from(i);
            if q <= 0.04 || q >= 1.0 {
                continue;
            }
            let w = 0.17 + 0.26 * (1.0 - q);
            let c = if i % 2 == 0 { col } else { mix(col, WHITE, 0.45) };
            self.arc3(
                at,
                len * q,
                ang - spread,
                ang + spread,
                w,
                c,
                ((1.0 - q) * 2.4).min(1.0),
            );
            self.glow(up(polar((at.0, at.1), ang, len * q), at.2), 0.8, col, 0.25 * (1.0 - q));
        }
    }

    /// A music note, `size` high, leaning by `tilt`.
    pub fn note(&mut self, at: P3, size: f64, col: V3, tilt: f64) {
        let s = size / 10.0;
        let mut n = Tool::new(Place::facing(at, tilt));
        n.rod((1.2 * s, -3.0 * s), (1.2 * s, 6.0 * s), 0.75 * s, col)
            .taper(
                &[(1.2 * s, 6.0 * s), (4.4 * s, 3.6 * s), (4.6 * s, 0.8 * s)],
                1.1 * s,
                0.6 * s,
                col,
            )
            .oval((-0.9 * s, -3.4 * s), 2.7 * s, 2.0 * s, col);
        self.tool(n);
    }

    /// Speed lines trailing a fast thing at `at` that moves toward `ang`: up to `len` long, over a width of `wide` to
    /// each side.
    pub fn streaks(&mut self, at: P3, ang: f64, len: f64, wide: f64, col: V3, a: f64) {
        if len < 0.1 || a <= 0.0 {
            return;
        }
        const N: u32 = 7;
        for i in 0..N {
            let v = f64::from(i) / f64::from(N - 1) * 2.0 - 1.0;
            let (h, long) = (v * wide, len * (0.55 + 0.45 * rnd(9, u64::from(i) + 3)));
            let start = -wide * 0.9 * (1.0 - v * v).max(0.0).sqrt() - 0.12 * f64::from(i % 3);
            let p = |on: f64| off((at.0, at.1), ang, on, h);
            let pts = vec![
                (p(start - long), 0.012),
                (p(start - long * 0.4), 0.05),
                (p(start), 0.03),
            ];
            let col = mix(col, WHITE, if i % 2 == 0 { 0.75 } else { 0.35 });
            self.band(
                at.2,
                pts,
                col,
                0.0,
                true,
                (a * (0.7 + 0.3 * rnd(4, u64::from(i)))).min(0.59),
            );
        }
    }

    /// A solid tube along `pts`, each with its radius there: a cable, a rope, a snake, a tongue. `shine` is how much of
    /// its width is a white streak, 0 for wood, rubber or flesh.
    pub fn pipe(&mut self, h: f64, pts: &[(P, f64)], col: V3, shine: f64) {
        if self.solid < 0.05 {
            return;
        }
        let pts: Vec<(P, f64)> = pts.iter().map(|&(p, r)| (p, r * self.solid)).collect();
        self.band(h, pts, col, shine, true, 1.0);
    }

    /// Side `side`'s own ball with its instrument, see-through, `r` in radius round `at`: an after-image, a double.
    pub fn ghost(&mut self, side: usize, at: P3, r: f64, a: f64) {
        if a > 0.0 && r > 0.0 {
            self.put(
                at.2,
                a > 0.6,
                What::Ghost(side, (at.0, at.1), r * grow(at.2), a.min(1.0)),
            );
        }
    }

    // ---- light

    /// Light added to the picture round `at`, `r` out, for the bloom; `k` about 0 to 1. A little goes far on a bright
    /// page: what is hot shows by its white core and its dark outline, not by a glow.
    pub fn glow(&mut self, at: P3, r: f64, col: V3, k: f64) {
        if k > 0.0 && self.seen((at.0, at.1), r) {
            self.out.shines.push(Shine {
                at: (at.0, at.1),
                r,
                col,
                k,
            });
        }
    }

    /// Light thrown from `at` on the paper, the notes and the balls round it, `k` strong (1 is a good lamp) and reaching
    /// about `r`. A frame keeps its six strongest.
    pub fn lit(&mut self, at: P3, col: V3, k: f64, r: f64) {
        if k > 0.0 && r > 0.0 && self.seen((at.0, at.1), 2.0 * r) {
            self.out.lights.push(Light { at, col, k, r });
        }
    }

    /// A blow's light: up at once as it lands, gone after [`FLASH_S`].
    pub fn flash(&mut self, at: P3, col: V3, k: f64, r: f64, age: f64) {
        if (0.0..FLASH_S).contains(&age) {
            let left = 1.0 - age / FLASH_S;
            self.lit((at.0, at.1, at.2.max(1.4)), col, k * left * left, r);
        }
    }

    /// Glowing sparks thrown from `at` mostly toward `way` (radians to each side: 0.75) `age` seconds ago: short streaks
    /// that fall and bounce once, white hot at first.
    #[allow(clippy::too_many_arguments)] // a throw's own numbers
    pub fn embers(&mut self, at: P3, way: Option<f64>, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        // (on a bright page a spark shows by its deep rim)
        let deep = mix(col, hex(0xb03008), 0.5);
        for i in 0..n {
            let ends = life * (0.5 + 0.5 * rnd(seed, 90 + i));
            if age >= ends {
                continue;
            }
            let one = seed.wrapping_mul(97) + i;
            let (p, _) = thrown(at, way, age, speed, one);
            let (q, _) = thrown(at, way, (age - 0.06).max(0.0), speed, one);
            let left = 1.0 - age / ends;
            let w = 0.045 + 0.05 * left;
            let pts = vec![((q.0, q.1), 0.02), ((p.0, p.1), w)];
            self.put(
                p.2.max(MID),
                false,
                What::Band(Band {
                    pts: pts.into(),
                    col: deep,
                    core: 0.55 * left,
                    ink: false,
                    a: 1.0,
                }),
            );
        }
    }

    /// The lamp goes down by `k` (0 to 0.7), so what glows stands out: for a special, slowly, never as a flicker.
    pub fn dim(&mut self, k: f64) {
        self.out.dim = self.out.dim.max(k.clamp(0.0, 0.7));
    }

    // ---- the balls

    /// Moves, squashes, lifts or whitens the ball `ball` for this frame ([`Pose`]).
    pub fn pose(&mut self, ball: usize, pose: Pose) {
        self.out.poses.push((ball, pose));
    }

    /// The turn's target ring is not drawn: the show marks its target itself.
    pub fn no_ring(&mut self) {
        self.out.unringed.push(self.turn);
    }
}

/// A torn scrap of the page at `place`, about `r` in radius: no two alike, some with a line of its staves on them.
pub(super) fn torn(place: Place, r: f64, col: V3, seed: u64) -> Tool {
    let mut t = Tool::new(place);
    let pts: Vec<P> = (0..5u64)
        .map(|i| {
            let an = (i as f64 + 0.75 * (rnd(seed, 210 + i) - 0.5)) * TAU / 5.0;
            polar((0.0, 0.0), an, r * (0.62 + 0.62 * rnd(seed, 220 + i)))
        })
        .collect();
    t.slab(&pts, col);
    if rnd(seed, 230) < 0.6 {
        let y = 0.3 * r * (rnd(seed, 231) - 0.5);
        t.rod((-0.5 * r, y), (0.5 * r, y), 0.02, mix(col, hex(0x57453a), 0.55))
            .flat();
    }
    t
}

/// Where thing `one` thrown from `at` is `age` seconds later and how far it has turned: out over the page (mostly toward
/// `way`), up, down, one bounce, and still.
fn thrown(at: P3, way: Option<f64>, age: f64, speed: f64, one: u64) -> (P3, f64) {
    /// The height it lies at.
    const LIES: f64 = 0.08;
    let r = |i: u64| rnd(one, i);
    let ang = match way {
        Some(w) => w + (r(1) - 0.5) * 1.5,
        None => r(1) * TAU,
    };
    let (vf, vh) = (speed * (0.35 + 0.65 * r(2)), speed * (0.35 + 0.75 * r(3)));
    // out over the page: fast at first, the air slowing it
    let gone = |t: f64| 2.0 * vf * (1.0 - dmath::exp(-4.5 * t)) / 4.5;
    let h0 = at.2.max(LIES);
    // when it first lands, and what is left of its way after the bounce
    let land = (vh + (vh * vh + 2.0 * FALL * (h0 - LIES)).sqrt()) / FALL;
    let vb = 0.35 * (FALL * land - vh);
    let again = 2.0 * vb / FALL;
    let (h, out) = if age < land {
        (h0 + vh * age - FALL * age * age / 2.0, gone(age))
    } else {
        let b = (age - land).min(again);
        (
            LIES + vb * b - FALL * b * b / 2.0,
            gone(land) + 0.4 * (gone(land + b) - gone(land)),
        )
    };
    let spin = r(4) * TAU + (r(5) - 0.5) * 40.0 * age.min(land + again);
    (up(polar((at.0, at.1), ang, out), h.clamp(LIES, HIGH)), spin)
}

/// Whether the page point `p` lies in the polygon `pts`.
pub fn inside(p: P, pts: &[P]) -> bool {
    let mut odd = false;
    for (a, b) in pts.iter().zip(pts.iter().cycle().skip(1)) {
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

/// A jagged edge round `c`: `n` spikes, their tips `r` out and their feet `inner` of that, uneven by `wild` (0 to 1): the
/// outline of a burst, a splash, a torn hole.
pub fn jagged(c: P, r: f64, n: u32, inner: f64, wild: f64, turn: f64, seed: u64) -> Vec<P> {
    (0..2 * u64::from(n))
        .map(|i| {
            let k = if i % 2 == 0 { 1.0 } else { inner };
            let long = k * (1.0 - wild * 0.45 * rnd(seed, i));
            let an = turn + (i as f64 + 0.4 * wild * (rnd(seed, 90 + i) - 0.5)) * TAU / f64::from(2 * n);
            (c.0 + cos(an) * r * long, c.1 + sin(an) * r * long)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eye() -> Eye {
        Eye {
            rp: 26.0,
            ox: 20.0,
            oy: 40.0,
        }
    }

    /// What is thrown falls, bounces and comes to rest on the page.
    #[test]
    fn what_is_thrown_comes_to_rest() {
        for one in 0..40 {
            let at = |age: f64| thrown((3.0, 3.0, MID), None, age, 8.0, one).0;
            assert!((0..200).all(|i| at(f64::from(i) * 0.02).2 >= 0.08 - 1e-9));
            assert_eq!(at(3.0), at(4.0));
        }
    }

    /// A blow's light is up as it lands and gone in 0.4 s; only the six strongest lights are kept.
    #[test]
    fn a_frame_keeps_its_strongest_lights() {
        let mut fx = Fx::new(eye(), (0.0, 0.0));
        for age in [-0.01, 0.0, 0.2, 0.4] {
            fx.flash(up((5.0, 5.0), MID), WHITE, 2.0, 2.0, age);
        }
        assert_eq!(fx.out.lights.iter().map(|l| l.k).collect::<Vec<_>>(), [2.0, 0.5]);
        for i in 0..9 {
            fx.lit(up((5.0, 5.0), 1.0), WHITE, 0.1 * f64::from(i), 1.0);
        }
        let out = fx.done(22.0);
        assert_eq!(out.lights.len(), 6);
        assert_eq!(out.lights[0].k, 2.0);
    }

    /// Two shows posing one ball add up.
    #[test]
    fn poses_add_up() {
        let mut fx = Fx::new(eye(), (0.0, 0.0));
        fx.pose(
            2,
            Pose {
                off: (0.5, 0.0),
                squash: -0.3,
                ..Pose::REST
            },
        );
        fx.pose(
            2,
            Pose {
                off: (0.0, 0.2),
                size: 0.5,
                white: 0.4,
                ..Pose::REST
            },
        );
        let p = fx.done(22.0).pose(2).expect("posed");
        assert_eq!((p.off, p.size, p.squash, p.white), ((0.5, 0.2), 0.5, -0.3, 0.4));
    }
}
