//! What a show draws with ([`Fx`]): a verb for each thing that can be seen of a strike. The module's own page
//! ([`super`]) says how a show is written; the guide with a picture of every verb is
//! `docs/studio/bar-fight/shows.md`.

use std::sync::Arc;

use bf_core::dmath;

use super::air::{self, Air, Band, Eye, HIGH, INK, MID, P3, Shade, WHITE, What, grow, heats, hex, mix, straight};
use super::burst::{self, Star};
use super::geom::{P, TAU, along, angle, bump, cos, dist, ei, eio, eo, lerp, off, polar, rnd, seg, sin, smooth};
use super::pen::{Layer, Pen};
use super::struck::Lamp;
use super::tool::{Place, Tool};
use crate::camera::V3;
use crate::config::{H, W, ss};
use crate::page::glass::NOMINAL;

/// How long an impact star lives, seconds.
pub const STAR_S: f64 = burst::DRAWN[2];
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

/// Light lying on the paper as a stain does, taking the other colours away: on a page this bright light can only colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tint {
    pub(crate) at: P,
    /// All of it as far out as `r.0`, none from `r.1` on.
    pub(crate) r: (f64, f64),
    pub(crate) col: V3,
    pub(crate) k: f64,
}

/// The paper itself bent or moved.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Warp {
    /// Rings running out.
    Rings(Ripple),
    /// A fold along a line, so wide to each side and so high.
    Fold(Vec<P>, f64, f64),
    /// The piece inside a line, turned by an angle about its middle and moved.
    Piece(Vec<P>, f64, P),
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
    /// The balls whose dome, ice or charge a show draws, or whose HP coming back (the ball, and when it was given it).
    pub(crate) worn: Vec<(usize, f64)>,
    /// The turns whose target ring a show does without, those whose shooter's launch it does without, and those whose bites
    /// burn nothing.
    pub(crate) unringed: Vec<usize>,
    pub(crate) unlaunched: Vec<usize>,
    /// The balls whose mat a show has taken away for this frame.
    pub(crate) unmatted: Vec<usize>,
    pub(crate) cold: Vec<usize>,
    /// What the paper is soaked in, the paint on it, both under the light; and light painted on the page.
    pub(crate) stain: Option<Layer>,
    pub(crate) paper: Option<Layer>,
    pub(crate) light: Option<Layer>,
    /// What stands on the paper behind the notes and the mats: the frame of ink of a special, the star of a shot that a
    /// note takes.
    pub(crate) behind: Option<Layer>,
    pub(crate) tints: Vec<Tint>,
    /// The colour a shooter lays round it as it aims ([`super::signs`]): the page's own, no show's.
    pub(crate) aims: Vec<Tint>,
    pub(crate) air: Vec<Air>,
    pub(crate) shade: Option<Shade>,
    pub(crate) lights: Vec<Light>,
    /// The strongest of them, in page units.
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) shines: Vec<Shine>,
    pub(crate) warps: Vec<Warp>,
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
        // (a number that is none would spoil the picture far round it)
        self.out.poses.retain(|(_, p)| {
            [
                p.off.0, p.off.1, p.lift, p.size, p.squash, p.way, p.roll, p.white, p.glow,
            ]
            .iter()
            .all(|v| v.is_finite())
        });
        self.out.lights.retain(|l| {
            [l.at.0, l.at.1, l.at.2, l.col[0], l.col[1], l.col[2], l.k, l.r]
                .iter()
                .all(|v| v.is_finite())
        });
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

    /// A pen that soaks the paper: what is printed on it shows through, as it does under water, soda, grease or thin ink.
    /// A colour here is what white paper turns.
    pub fn stain(&mut self) -> Pen<'_> {
        Pen {
            on: self.out.stain.get_or_insert_with(|| Layer::new(W, H)),
            eye: self.eye,
        }
    }

    /// A puddle (soda, water, ink) that soaks into the paper round `at`, `r` out and `a` strong, what is printed showing
    /// through it: a dark tide line round it, paler toward its middle. Let `r` grow as it runs out and `a` sink as it
    /// dries.
    pub fn soak(&mut self, at: P, r: f64, col: V3, a: f64, seed: u64) {
        if r <= 0.0 || a <= 0.0 || !self.seen(at, 1.2 * r) {
            return;
        }
        self.stain()
            .poly(&blob(at, r, 1.0, seed), mix(col, INK, 0.28), a)
            .poly(&blob(at, 0.95 * r, 1.0, seed), col, a)
            .poly(&blob(at, 0.6 * r, 1.0, seed), mix(col, WHITE, 0.45), 0.9 * a);
    }

    /// A shape pressed into the paper (a footprint, a seal, a coin's edge): dark along the edge that keeps the lamp off,
    /// lit along the one that faces it, `k` deep (0 to 1).
    pub fn press(&mut self, pts: &[P], k: f64) {
        let Some(mid) = middle(pts).filter(|_| k > 0.0) else {
            return;
        };
        let to_lamp = angle(mid, self.lamp);
        self.stain().poly(pts, hex(0xc9b496), 0.7 * k);
        let mut pen = self.paper();
        for (p, q) in pts.iter().zip(pts.iter().cycle().skip(1)) {
            // which way its edge looks, out of the shape
            let edge = angle(*p, *q) - TAU / 4.0;
            let out = if inside(polar(along(*p, *q, 0.5), edge, 0.01), pts) {
                edge + TAU / 2.0
            } else {
                edge
            };
            let faces = cos(out - to_lamp);
            let (col, a) = if faces > 0.0 {
                (hex(0x3a2418), 0.8)
            } else {
                (WHITE, 0.75)
            };
            pen.line(*p, *q, 0.09, col, a * k * faces.abs().sqrt());
        }
    }

    /// A hole torn through the paper inside `pts`: the dark desk shows, its torn edge stands up pale round it.
    pub fn hole(&mut self, pts: &[P], seed: u64) {
        let Some(mid) = middle(pts) else { return };
        let lamp = self.lamp;
        let grown = |k: f64, wild: f64, by: P| -> Vec<P> {
            (pts.iter().enumerate())
                .map(|(i, p)| {
                    let l = dist(mid, *p).max(1e-6);
                    let s = (l + k + wild * (rnd(seed, i as u64) - 0.3)) / l;
                    (mid.0 + (p.0 - mid.0) * s + by.0, mid.1 + (p.1 - mid.1) * s + by.1)
                })
                .collect()
        };
        let away = polar((0.0, 0.0), angle(lamp, mid), 0.12);
        let mut pen = self.paper();
        pen.poly(&grown(0.2, 0.16, (0.0, 0.0)), hex(0x6b4a34), 0.55)
            .poly(&grown(0.13, 0.12, (0.0, 0.0)), hex(0xfff8e6), 1.0)
            .poly(pts, hex(0x120a0c), 1.0)
            .poly(&grown(-0.16, 0.0, away), hex(0x3d261c), 1.0);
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

    /// A shock running out over the page round `at` to the radius `r` as `u` goes from 0 to 1: a hard ring, white
    /// outside and its colour's deep heat inside, inked on both sides; in its last half it thins out.
    pub fn shock(&mut self, at: P, r: f64, u: f64, col: V3) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let w = (0.12 + 0.04 * r) * (1.0 - 0.72 * u) + 0.03;
        self.wave(
            at,
            r * (0.3 + 0.7 * eo(u)),
            w,
            &heats(col),
            1.0 - 0.9 * ss(0.55, 1.0, u),
        );
    }

    /// One moment of a shock ([`Fx::shock`]): the ring `r` out and `w` wide in the heats `heat`, `keep` of it there.
    pub(super) fn wave(&mut self, at: P, r: f64, w: f64, heat: &[V3; 3], keep: f64) {
        if !self.seen(at, r + w + 0.2) {
            return;
        }
        let (c, rp) = (self.eye.at(at), self.eye.rp);
        let ink = 1.2 * (rp / NOMINAL).max(0.8);
        burst::wave(self.light().on, c, r * rp, (w * rp).max(1.4), ink, heat, keep);
    }

    /// The blow's colour lying on the paper round `at`: all of it `r.0` out, none from `r.1` on, `k` strong (0 to 1).
    pub(super) fn tint(&mut self, at: P, r: (f64, f64), col: V3, k: f64) {
        if k > 0.02 && self.seen(at, r.1) {
            self.out.tints.push(Tint { at, r, col, k });
        }
    }

    /// The frame of ink a special's star stands in, `px` pixels of the screen out round `at`, its `n` rays from `from`
    /// out.
    pub(super) fn night(&mut self, at: P, (px, n): (f64, u32), from: f64, heat: &[V3; 3], seed: u64) {
        let (c, rp) = (self.eye.at(at), self.eye.rp);
        burst::night(self.behind(), c, px, from * rp, n, heat, seed);
    }

    /// The impact star `star` on the paper, behind the note that takes the blow.
    pub(super) fn burst_behind(&mut self, star: Star) {
        let (c, rp) = (self.eye.at(star.at), self.eye.rp);
        if (0.0..STAR_S).contains(&star.t) && self.seen(star.at, 2.6 * star.r) {
            star.draw(self.behind(), c, star.r * rp);
        }
    }

    /// The sheet behind the notes and the mats.
    fn behind(&mut self) -> &mut Layer {
        self.out.behind.get_or_insert_with(|| Layer::new(W, H))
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
            self.out.warps.push(Warp::Rings(Ripple {
                at,
                front,
                wave,
                n,
                amp,
            }));
        }
    }

    /// The paper folds up into a ridge along the line `pts`, `w` to each side of it and `amp` high (0.5 a crease, 2 a
    /// hill), lit on the side that faces the lamp. Move it and a wave runs under the page, the staves and the notes over
    /// it ([`Strike::front`](super::Strike::front) is where a wave's front is).
    pub fn ridge(&mut self, pts: &[P], w: f64, amp: f64) {
        let long: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum();
        if amp.abs() > 1e-3 && w > 0.0 && long > 1e-6 {
            self.out.warps.push(Warp::Fold(pts.to_vec(), w, amp));
        }
    }

    /// The piece of the page inside `pts`, with all that is printed on it, turned by `turn` about its middle and moved by
    /// `by`; where it lay the dark desk shows through. At no turn and no way it lies in its place.
    pub fn slide(&mut self, pts: &[P], turn: f64, by: P) {
        if pts.len() >= 3 {
            self.out.warps.push(Warp::Piece(pts.to_vec(), turn, by));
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

    /// An impact star at `at`, `r` out to its spikes: it opens white hot in two steps and breaks up into flying slivers,
    /// all in a fifth of a second. Its `age` runs on while the picture stands still on the hit ([`Blow::now`],
    /// [`Strike::now`]): that is when it is seen. Under the balls ([`LOW`](super::LOW)) it hides nobody.
    ///
    /// [`Blow::now`]: super::Blow::now
    /// [`Strike::now`]: super::Strike::now
    pub fn star(&mut self, at: P3, r: f64, col: V3, age: f64, seed: u64) {
        let spikes = match r {
            _ if r < 1.05 => 7,
            _ if r < 1.6 => 9,
            _ => 11,
        };
        self.burst(
            at.2,
            Star {
                at: (at.0, at.1),
                r,
                heat: heats(col),
                spikes,
                way: rnd(seed, 1) * TAU,
                t: age,
                round: false,
                cut: None,
                seed,
            },
        );
    }

    /// The impact star `star` at the height `h`.
    pub(super) fn burst(&mut self, h: f64, star: Star) {
        if (0.0..STAR_S).contains(&star.t) && star.r > 0.0 && self.seen(star.at, 2.6 * star.r) {
            self.put(h, false, What::Star(star));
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
    #[allow(clippy::too_many_arguments)] // a throw's own numbers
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

    /// `n` drops (ink, water, soda) thrown up from `at` `age` seconds ago; each is gone where it lands.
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

    /// Liquid struck hard, seen from above: it bursts out flat round `at` as far as `r`, in uneven fingers, loose drops
    /// flying on before them, as `u` goes from 0 to 1; toward the end it runs thin and only the drops are left.
    pub fn crown(&mut self, at: P3, r: f64, u: f64, col: V3, seed: u64) {
        if !(0.0..1.0).contains(&u) || r <= 0.0 || !self.seen((at.0, at.1), 1.6 * r) {
            return;
        }
        const N: u64 = 13;
        let out = r * (0.46 + 0.54 * eo(u / 0.35));
        let left = 1.0 - ei(seg(u, 0.3, 0.88));
        // each finger: its angle, how long it is, how fat its end
        let fingers: Vec<(f64, f64, f64)> = (0..N)
            .map(|i| {
                let long = [0.98, 0.76, 0.88, 0.7][(i % 4) as usize] + 0.1 * (rnd(seed, 20 + i) - 0.5);
                (
                    (i as f64 + 0.55 * (rnd(seed, i) - 0.5)) * TAU / N as f64,
                    out * long,
                    r * (0.05 + 0.04 * rnd(seed, 40 + i)),
                )
            })
            .collect();
        // its outline, `k` of its width and `by` shifted
        let shape = |k: f64, by: f64| -> Vec<P> {
            let mut pts = Vec::new();
            for (i, &(an, long, fat)) in fingers.iter().enumerate() {
                // (narrowed, it is drawn in all round, its fingers' ends too)
                let long = long - 0.09 * r * (1.0 - k);
                let (fat, neck, root) = (fat * k, 0.62 * fat * k * left, 0.12 * r * k * left);
                for (on, side) in [
                    (0.6 * out, -root),
                    (0.5 * (0.6 * out + long), -neck),
                    (long - 0.9 * fat, -0.85 * fat),
                    (long, -fat),
                    (long + 0.95 * fat, 0.0),
                    (long, fat),
                    (long - 0.9 * fat, 0.85 * fat),
                    (0.5 * (0.6 * out + long), neck),
                    (0.6 * out, root),
                ] {
                    pts.push(off((-by, by), an, on, side));
                }
                // (down into the web between it and the next one)
                let next = fingers[(i + 1) % fingers.len()].0 + if i + 1 == fingers.len() { TAU } else { 0.0 };
                pts.push(polar(
                    (-by, by),
                    0.5 * (an + next),
                    (0.55 * out - 0.09 * r * (1.0 - k)) * left.sqrt(),
                ));
            }
            pts.push(pts[0]);
            smooth(&pts, 2)
        };
        let mut t = Tool::new(Place::facing(at, 0.0));
        let whole = left > 0.22;
        if whole {
            // (flat and glossy: a dark rim on the side away from the light, a bright pool in the middle)
            let rim = 0.02 * r;
            t.slab(&shape(1.0, 0.0), mix(col, INK, 0.15));
            t.slab(&shape(0.8, rim), col).flat();
            t.slab(&shape(0.3, rim), mix(col, WHITE, 0.22)).flat();
        }
        let gone = seg(u, 0.8, 1.0);
        for (i, &(an, long, fat)) in fingers.iter().enumerate() {
            let (n, small) = (i as u64, fat * (1.0 - 0.6 * gone));
            let mut drop = |on: f64, side: f64, size: f64| {
                let c = off((0.0, 0.0), an, on, side);
                t.dot(c, size, col);
                t.dot((c.0 - 0.3 * size, c.1 + 0.32 * size), 0.34 * size, WHITE).flat();
            };
            if !whole {
                drop(long + 0.2 * out * gone, 0.0, small);
            } else if i % 3 == 1 {
                let c = off((-0.3 * fat, 0.3 * fat), an, long, 0.0);
                t.dot(c, 0.34 * fat, WHITE).flat();
                continue;
            }
            // one that has torn off, ahead of it
            let far = r * (0.1 + (0.2 + 0.25 * rnd(seed, 60 + n)) * eo(u / 0.6));
            drop(
                long + fat + far,
                0.12 * r * (rnd(seed, 80 + n) - 0.5),
                (0.5 + 0.4 * rnd(seed, 70 + n)) * small,
            );
        }
        self.tool(t);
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

    /// A solid tube along `pts`, each with its radius there: a cable, a rope, a snake, a trunk. `shine` is how much of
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

    /// Side `side`'s instrument out of its glass, a solid thing with its line of ink and its own shadow, as big as it is in a
    /// ball `r` in radius, round `at` and turned by `turn` (radians).
    pub fn instrument(&mut self, side: usize, at: P3, r: f64, turn: f64) {
        if r > 0.0 && self.solid > 0.0 {
            let r = r * self.solid * grow(at.2);
            self.put(at.2, false, What::Bare(side, (at.0, at.1), r, turn));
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
        let [deep, ..] = heats(col);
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

    /// The lamp goes down by `k`, so what glows stands out: for a special, slowly, never as a flicker. 0.5 is plenty;
    /// 1, where of the page only a quarter of its light is left, is for LIGHTS OUT alone.
    pub fn dim(&mut self, k: f64) {
        self.out.dim = self.out.dim.max(k.clamp(0.0, 1.0));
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

    /// The mat of the ball `ball` is not there in this frame, nor its gauge: the show has taken it and draws it itself, or
    /// something lies where it was.
    pub fn no_mat(&mut self, ball: usize) {
        self.out.unmatted.push(ball);
    }

    /// The star and the two puffs at the shooter's rim as its shot leaves are not drawn: nothing leaves it there (it has
    /// gone itself, or what strikes comes from elsewhere). Call it in every frame of the turn.
    pub fn no_launch(&mut self) {
        self.out.unlaunched.push(self.turn);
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

/// The middle of the points `pts`, if there are enough of them to be a shape.
fn middle(pts: &[P]) -> Option<P> {
    let n = pts.len() as f64;
    let sum = pts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    (pts.len() >= 3).then(|| (sum.0 / n, sum.1 / n))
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

/// A soft uneven edge round `c`, about `r` out, `wild` its lobes (1 a puddle's): the outline of what ran out.
pub fn blob(c: P, r: f64, wild: f64, seed: u64) -> Vec<P> {
    const LOBES: u64 = 8;
    let lobe = |k: u64| 0.12 - 0.36 * rnd(seed, k % LOBES);
    (0..40u64)
        .map(|i| {
            let (k, u) = (i * LOBES / 40, (i * LOBES % 40) as f64 / 40.0);
            let long = 1.0 + wild * lerp(lobe(k), lobe(k + 1), eio(u));
            polar(c, i as f64 * TAU / 40.0, r * long)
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
