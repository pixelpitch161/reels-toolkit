//! The wolf: how it hangs in its fleece over its own shadow, how the coat comes off, the snap, the shakes, the fetch, the
//! pat, and the way home.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::scene::{R_BALL as R, canvas_albedo};

use super::super::act::Scene;
use super::super::draw::{
    BLUSH, CREAM, INK, P2, Put, RING, W2, arc, deep, dust_ring, fill, lerp, lerp_p, line, mix, oval, pop, put, px,
    shadow, spring, sprite, ss, star, tufts, word,
};
use super::flock::{behind, on_rope, wool};
use super::run::{DOWN, Hang, OVER, RIGHT, Run, add};

/// The lamp's patch on the floor under it, half its width and half its depth (ring units: 108 by 56 pixels).
const LAMP: P2 = (1.36, 0.9);
/// What the lamp makes of a floor: a light tone of its own colour.
fn lamplit(floor: V3) -> V3 {
    let top = floor.iter().fold(12.0f64, |a, &b| a.max(b));
    mix(floor.map(|v| v * 240.0 / top), [255.0, 252.0, 244.0], 0.5)
}

/// The snap's red, light and dark.
const RED: [V3; 2] = [[255.0, 96.0, 104.0], [214.0, 44.0, 60.0]];
/// From the middle of the running wolf to the middle of its mouth.
const MOUTH: f64 = 14.0;

/// What the wolf looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Guise {
    /// A fat sheep.
    Sheep,
    /// A wolf with its jaws open; whatever is between its teeth shows if it has the ball there.
    Wolf {
        ball: bool,
        stride: bool,
    },
    /// The same one, pleased: a good dog.
    Dog {
        stride: bool,
    },
    /// Looking at you.
    Stare,
    Sit {
        wag: bool,
    },
}

/// The wolf at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beast {
    c: P2,
    k: P2,
    th: f64,
    left: bool,
    guise: Guise,
    /// Its shadow's middle on the floor, and how wide.
    floor: Option<(P2, f64)>,
    /// On its way down behind the ring.
    under: bool,
    pub(super) depth: f64,
    /// It is drawn over the enemy's health ring: it has the ball in its teeth, or sits by it.
    pub(super) top: bool,
}

impl Beast {
    fn new(c: P2, face: f64, guise: Guise, depth: f64) -> Beast {
        Beast {
            c,
            k: (1.0, 1.0),
            th: 0.0,
            left: face < 0.0,
            guise,
            floor: None,
            under: false,
            depth,
            top: false,
        }
    }
}

/// Which stride a run is in.
fn stride(t: f64) -> bool {
    (t / 0.09).floor().rem_euclid(2.0) > 0.5
}

/// How a run bounces, in pixels.
fn bounce(t: f64) -> f64 {
    4.0 * dmath::sin(PI * t / 0.09).abs()
}

/// Where the fat sheep hangs over the floor at `h.at`: its feet 50 pixels over it.
pub(super) fn hang_px(cam: &Cam, h: &Hang) -> P2 {
    let f = px(cam, h.at, 0.0);
    (f.0, f.1 - 79.0)
}

impl Run {
    /// Where the wolf sits, on the picture.
    fn sit_px(&self, cam: &Cam) -> Option<P2> {
        self.seat.map(|q| {
            let f = px(cam, q, 0.0);
            (f.0, f.1 - 22.0)
        })
    }

    /// The top of its head when it sits, and which way it looks.
    pub(super) fn head_px(&self, s: &Scene<'_>) -> Option<(P2, f64)> {
        let c = self.sit_px(s.cam())?;
        let face = if s.me_px().0 >= c.0 { 1.0 } else { -1.0 };
        Some(((c.0 + 4.0 * face, c.1 - 14.0), face))
    }

    /// Which way it carries the enemy: towards the Vibraphone.
    fn home(&self, s: &Scene<'_>, h: &Hang) -> f64 {
        let Some((a, _, t0, _)) = self.fetch else {
            return h.face;
        };
        let me = s.was(self.k, t0);
        let d = add(me, a, -1.0);
        let across = d[0] * RIGHT[0] + d[1] * RIGHT[1];
        if across.abs() < 0.25 { h.face } else { across.signum() }
    }

    /// The wolf with the enemy in its jaws at `s.t`.
    fn holding(&self, s: &Scene<'_>, h: &Hang, foe_depth: f64) -> Beast {
        let (t, b) = (s.t, self.beat);
        let since = (t - h.bite) / b;
        let e = s.foe_px();
        let rim = s.ball_r(s.foe) + RING - 7.0;
        let home = self.home(s, h);
        // after the second shake it swings round, if home is the other way
        let turn = if home == h.face { 0.0 } else { ss(1.05, 1.45, since) };
        let c = dmath::cos(PI * turn);
        let face = h.face * if c < 0.0 { -1.0 } else { 1.0 };
        let wide = c.abs().max(0.2);
        let big = self.fetch.is_none() && self.drop.is_some();
        let trot = self.fetch.is_some_and(|f| t >= f.2);
        let th = if big {
            // all four feet in the air
            face * (0.5 + 0.22 * dmath::sin(TAU * since * 2.0)) * ss(0.0, 0.3, since)
        } else if trot {
            0.0
        } else {
            face * 0.34 * dmath::sin(TAU * since) * ss(0.0, 0.3, since) * ss(1.5, 1.2, since)
        };
        let jaw = (e.0 - h.face * c * rim, e.1 + 1.0);
        // it turns about its jaws
        let (co, si) = (dmath::cos(th), dmath::sin(th));
        let m = face * wide * MOUTH;
        let mut at = (jaw.0 - m * co, jaw.1 - m * si);
        if trot {
            at.1 -= bounce(t);
        }
        let floor = px(s.cam(), s.foe, 0.0);
        Beast {
            k: (wide, 1.0),
            th,
            top: true,
            floor: Some(((at.0, floor.1), 24.0)),
            ..Beast::new(
                at,
                face,
                Guise::Wolf {
                    ball: true,
                    stride: trot && stride(t),
                },
                foe_depth - 0.035,
            )
        }
    }

    /// Down on the canvas after a miss: its middle on the picture, and the canvas under its teeth.
    fn missed(&self, cam: &Cam, h: &Hang) -> Option<(P2, P2)> {
        let (_, at, _) = self.bite.filter(|v| !v.2)?;
        let f = px(cam, at, 0.0);
        Some(((f.0 - 19.0 * h.face, f.1 - 22.0), f))
    }

    /// The wolf, from the moment it leaves the rope to the moment it is behind it again.
    pub(super) fn beast(&self, s: &Scene<'_>, foe_depth: f64) -> Option<Beast> {
        let h = self.hang.as_ref()?;
        let j = self.jumps.iter().find(|j| j.wolf)?;
        let (t, b, cam) = (s.t, self.beat, s.cam());
        if t < j.t0 {
            return None;
        }
        let top = f64::MIN;
        // home over the rope
        if let Some(l) = self.leave.filter(|l| t >= l.t) {
            return self.leaving(s, h, l.t);
        }
        if let Some(cut) = h.cut.filter(|&c| t >= c) {
            // it was over before it bit: it drops out of the air, and goes as what it still is
            let age = t - cut;
            let from = self.before(s, h, j.t0, cut);
            let f = px(cam, h.at, 0.0);
            if cut > h.coat {
                let u = (age / 0.22).min(1.0);
                let foot = (from.c.0, f.1 - 21.0);
                let mut w = Beast::new(lerp_p(from.c, foot, u * u), h.face, from.guise, top);
                w.floor = Some(((foot.0, f.1), 24.0));
                return Some(w);
            }
            let u = age / (1.1 * b).max(0.4);
            if u >= 1.0 {
                return None;
            }
            let out = if h.face > 0.0 { 408.0 } else { -48.0 };
            let mut w = Beast::new(arc(from.c, (out, from.c.1 + 10.0), 24.0, u), h.face, Guise::Sheep, top);
            w.k = from.k;
            return Some(w);
        }
        if t < h.bite {
            return Some(self.before(s, h, j.t0, t));
        }
        if let Some((c, f)) = self.missed(cam, h) {
            let age = (t - h.bite) / b;
            let loose = 0.5;
            if age < loose {
                // its teeth are in the canvas: it pulls
                let sq = spring(t - h.bite, 5.0, 9.0);
                let pull = 0.09 * dmath::sin(TAU * age / 0.16) * ss(0.1, 0.25, age);
                let mut w = Beast::new(
                    (c.0 - 3.0 * h.face * ss(0.1, 0.5, age), c.1 + 3.0 * sq),
                    h.face,
                    Guise::Wolf {
                        ball: false,
                        stride: false,
                    },
                    deep(cam, self.bite?.1, 0.3),
                );
                w.th = h.face * (0.5 + pull);
                w.k = (1.0, 1.0 - 0.14 * sq);
                w.floor = Some(((c.0, f.1), 25.0));
                return Some(w);
            }
            // a mouthful of canvas. It looks at you
            let up = spring((age - loose) * b, 4.0, 11.0);
            let mut w = Beast::new(
                (c.0 - 7.0 * h.face, f.1 - 23.0 - 5.0 * up),
                h.face,
                Guise::Stare,
                deep(cam, self.bite?.1, 0.3),
            );
            w.k = (1.0 - 0.1 * up, 1.0 + 0.14 * up);
            w.floor = Some(((c.0 - 7.0 * h.face, f.1), 25.0));
            return Some(w);
        }
        let Some((td, _)) = self.drop.filter(|d| t >= d.0) else {
            return Some(self.holding(s, h, foe_depth));
        };
        // over to its place, and down on its tail
        let sit = self.sit_px(cam)?;
        let (_, face) = self.head_px(s)?;
        let depth = deep(cam, self.seat?, 0.3);
        let floor = Some(((sit.0, sit.1 + 22.0), 23.0));
        let u = (t - td) / (0.55 * b);
        if u < 1.0 {
            let from = self.dropped_px(s, h);
            let way = if sit.0 >= from.0 { 1.0 } else { -1.0 };
            let e = ss(0.0, 1.0, u);
            let c = arc(from, sit, 8.0, e);
            let mut w = Beast::new(
                (c.0, c.1 - bounce(t)),
                if u > 0.86 { face } else { way },
                Guise::Dog { stride: stride(t) },
                lerp(foe_depth - 0.035, depth, u),
            );
            w.floor = Some(((c.0, c.1 + 22.0), 23.0));
            return Some(w);
        }
        let down = spring(t - td - 0.55 * b, 4.0, 10.0);
        let pat = |at: f64| {
            let a = t - at;
            if (0.0..0.2).contains(&a) {
                dmath::sin(PI * a / 0.2)
            } else {
                0.0
            }
        };
        let pats = self.pat.map_or(0.0, |p| pat(p.0) + pat(p.0 + 0.3 * b));
        let ky = 1.0 - 0.16 * pats - 0.18 * down;
        let mut w = Beast::new(
            (sit.0, sit.1 + 23.0 * (1.0 - ky)),
            face,
            Guise::Sit {
                wag: ((t - td) / 0.11).floor().rem_euclid(2.0) > 0.5,
            },
            depth,
        );
        w.k = (1.0 + 0.08 * pats + 0.1 * down, ky);
        w.floor = floor;
        w.top = true;
        Some(w)
    }

    /// Where it stands as it opens its jaws over the enemy at the Vibraphone's feet.
    fn dropped_px(&self, s: &Scene<'_>, h: &Hang) -> P2 {
        let at = self.drop.map_or(h.at, |d| d.1);
        let e = px(s.cam(), at, 0.0);
        let home = self.home(s, h);
        (e.0 - home * (s.ball_r(at) + RING - 7.0 + MOUTH), e.1 - 21.0)
    }

    /// The wolf at `t` before its bite: up from the rope, still, out of its coat, at the enemy.
    fn before(&self, s: &Scene<'_>, h: &Hang, t0: f64, t: f64) -> Beast {
        let cam = s.cam();
        let hang = hang_px(cam, h);
        let top = f64::MIN;
        let foot = px(cam, h.at, 0.0);
        if t < h.coat {
            let v = ((t - t0) / (h.still - t0).max(1e-3)).clamp(0.0, 1.0);
            let u = {
                let w = 1.0 - dmath::pow(v, 1.4);
                1.0 - w * w
            };
            let from = on_rope(cam, h.c);
            let c = arc((from.0, from.1 - 10.0), hang, 30.0, u);
            let k = lerp(0.36, 1.0, pop(v / 0.6));
            // it comes from one side and looks at the enemy: it may have to turn round
            let way = Self::way(h.c);
            let c2 = if way == h.face {
                1.0
            } else {
                dmath::cos(PI * ss(0.72, 1.0, v))
            };
            let mut w = Beast::new(c, way * if c2 < 0.0 { -1.0 } else { 1.0 }, Guise::Sheep, top);
            w.k = (k * c2.abs().max(0.35), k);
            w.th = way * 0.14 * (v - 0.6).min(0.0);
            return w;
        }
        let wolf = Guise::Wolf {
            ball: false,
            stride: true,
        };
        let c0 = (hang.0, hang.1 + 6.0);
        if t < h.leap {
            let mut w = Beast::new(c0, h.face, wolf, top);
            // it draws itself together
            let u = ss(h.leap - 0.12 * self.beat, h.leap, t);
            w.c.0 -= 5.0 * h.face * u;
            w.k = (1.0 - 0.12 * u, 1.0 + 0.05 * u);
            w.th = -0.1 * h.face * u;
            w.floor = Some((foot, 26.0));
            return w;
        }
        // the enemy as it stands when the teeth shut; or the canvas
        let to = if let Some((c, _)) = self.missed(cam, h) {
            c
        } else {
            let q = s.was(1 - self.k, h.bite);
            let e = px(cam, q, R);
            (e.0 - h.face * (s.ball_r(q) + RING - 7.0 + MOUTH), e.1)
        };
        let u = ((t - h.leap) / (h.bite - h.leap).max(1e-3)).clamp(0.0, 1.0);
        let mut w = Beast::new(lerp_p(c0, to, u * u), h.face, wolf, top);
        w.th = h.face * 0.3 * dmath::sin(PI * u);
        w.k = (1.0 + 0.16 * dmath::sin(PI * u), 1.0 - 0.1 * dmath::sin(PI * u));
        w
    }

    /// The way home: across the floor to the foot of the rope, up, into its coat, and down behind the ring.
    fn leaving(&self, s: &Scene<'_>, h: &Hang, t0: f64) -> Option<Beast> {
        let l = self.leave?;
        let cam = s.cam();
        let miss = self.bite.is_some_and(|v| !v.2);
        let guise = |on: bool| {
            if miss {
                Guise::Wolf {
                    ball: false,
                    stride: on,
                }
            } else {
                Guise::Dog { stride: on }
            }
        };
        let up = |q: W2| {
            let f = px(cam, q, 0.0);
            (f.0, f.1 - 21.0)
        };
        let (a, z) = (up(l.from), up(l.to));
        let a = if miss {
            self.missed(cam, h).map_or(a, |(c, f)| (c.0 - 7.0 * h.face, f.1 - 21.0))
        } else {
            a
        };
        let t = s.t - t0;
        let way = -Self::way(h.c);
        if t < l.run {
            let u = t / l.run;
            let c = lerp_p(a, z, u);
            let mut w = Beast::new(
                (c.0, c.1 - bounce(s.t)),
                if z.0 >= a.0 { 1.0 } else { -1.0 },
                guise(stride(s.t)),
                lerp(deep(cam, l.from, 0.3), deep(cam, l.to, 0.3), u),
            );
            w.floor = Some(((c.0, c.1 + 21.0), 24.0));
            if miss {
                // (low, its tail down)
                w.k = (1.04, 0.84);
                w.c.1 += 3.0;
            }
            return Some(w);
        }
        let v = (t - l.run) / OVER;
        if v >= 1.0 {
            return None;
        }
        let rope = on_rope(cam, h.c);
        let peak = (rope.0, rope.1 - 20.0);
        let c = if v < 0.5 {
            let u = v / 0.5;
            (lerp(z.0, peak.0, u), lerp(z.1, peak.1, 1.0 - (1.0 - u) * (1.0 - u)))
        } else {
            let u = (v - 0.5) / 0.5;
            (peak.0 + 20.0 * way * u, peak.1 + 92.0 * u * u)
        };
        let mut w = Beast::new(c, way, guise(true), deep(cam, l.to, 0.6));
        w.under = v > 0.5;
        w.th = way * 0.5 * (v - 0.4);
        Some(w)
    }

    /// Draws the wolf.
    pub(super) fn draw_beast(&self, s: &Scene<'_>, arr: &mut Img<f32>, w: &Beast) {
        if let Some(h) = self.hang.filter(|h| s.t >= h.coat && h.cut.is_none_or(|c| c > h.coat)) {
            // (the wool that flies as the coat comes off: behind it)
            let c = hang_px(s.cam(), &h);
            tufts(arr, (c.0, c.1 - 16.0), s.t - h.coat, 9, 23);
        }
        if let Some(h) = self.hang.filter(|h| h.cut.is_none() && (h.leap..h.bite).contains(&s.t)) {
            // the leap, faster than one can look
            let c0 = hang_px(s.cam(), &h);
            for (i, d) in [-13.0, -2.0, 10.0].into_iter().enumerate() {
                let (p, q) = ((c0.0, c0.1 + d + 6.0), (w.c.0 - 24.0 * h.face, w.c.1 + d));
                line(arr, lerp_p(p, q, 0.25 + 0.1 * i as f64), q, 2.0, CREAM, 0.8);
            }
        }
        let canvas = {
            let q = self.bite.map_or([0.0, 0.0], |v| v.1);
            let c =
                s.p.venue_floor(q[0], q[1], 0.12, s.t)
                    .unwrap_or_else(|| canvas_albedo(q[0], q[1]));
            mix(c.map(|v| (1.25 * v).min(255.0)), [200.0, 190.0, 214.0], 0.18)
        };
        let teeth = |l: u8, c: V3| match (l, w.guise) {
            // (what it has between its teeth shows)
            (b'R', Guise::Wolf { ball: true, .. }) => None,
            (b'X', _) => Some(canvas),
            (b'x', _) => Some(mix(canvas, [255.0, 255.0, 255.0], 0.4)),
            _ => Some(c),
        };
        let name = match w.guise {
            Guise::Sheep => "SHEEP_72",
            Guise::Wolf { stride: true, .. } => "WOLF_60B",
            Guise::Wolf { .. } => "WOLF_60",
            Guise::Dog { stride: true } => "WOLF_TROT_60B",
            Guise::Dog { .. } => "WOLF_TROT_60",
            Guise::Stare => "WOLF_LOOK_60",
            Guise::Sit { wag: true } => "WOLF_SIT_48B",
            Guise::Sit { wag: false } => "WOLF_SIT_48",
        };
        let how = Put {
            k: w.k,
            left: w.left,
            th: w.th,
            pale: true,
            tone: Some(&teeth),
            ..Put::default()
        };
        let f = |arr: &mut Img<f32>| sprite(name).draw(arr, w.c, &how);
        if w.under {
            behind(s.cam(), arr, w.c, (44.0, 40.0), f);
        } else {
            f(arr);
        }
    }

    /// The coat: thrown off, over to the rope, there it hangs; on the way out its owner takes it along. Its middle, its
    /// size, its turn, and whether it is on its way down behind the ring.
    fn coat(&self, s: &Scene<'_>) -> Option<(P2, f64, f64, bool)> {
        let h = self.hang.as_ref()?;
        let (t, b, cam) = (s.t, self.beat, s.cam());
        if t < h.coat || h.cut.is_some_and(|c| c <= h.coat) {
            return None;
        }
        let rope = on_rope(cam, h.c);
        let hung = (rope.0, rope.1 + 13.0);
        let fly = 0.8 * b;
        let u = (t - h.coat) / fly;
        if u < 1.0 {
            // first straight up and off, then over
            let from = hang_px(cam, h);
            let up = ss(0.0, 0.34, u);
            let over = ss(0.22, 1.0, u);
            let c = lerp_p((from.0 - 6.0 * h.face * up, from.1 - 34.0 * up), hung, over);
            let c = (c.0, c.1 - 26.0 * dmath::sin(PI * over));
            return Some((
                c,
                lerp(1.5, 1.0, ss(0.1, 0.8, u)),
                -h.face * 0.55 * dmath::sin(PI * ss(0.0, 1.0, u)),
                false,
            ));
        }
        let sway = 0.22 * spring((u - 1.0) * fly, 1.6, 2.6) + 0.03 * dmath::sin(PI * t / b);
        let Some(l) = self.leave else {
            return Some((hung, 1.0, sway, false));
        };
        let v = (t - l.t - l.run) / OVER;
        if v < 0.46 {
            return Some((hung, 1.0, sway, false));
        }
        if v >= 1.0 {
            return None;
        }
        // on its owner's back
        let own = self.leaving(s, h, l.t)?;
        let u = ss(0.46, 0.62, v);
        Some((lerp_p(hung, (own.c.0, own.c.1 - 3.0), u), 1.0, own.th * u, v > 0.52))
    }

    /// Whether the coat flies (over everything) or hangs (at the rope).
    pub(super) fn coat_flies(&self, t: f64) -> Option<bool> {
        let h = self.hang.as_ref()?;
        (t >= h.coat && !h.cut.is_some_and(|c| c <= h.coat)).then_some(t < h.coat + 0.8 * self.beat)
    }

    pub(super) fn draw_coat(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some((c, k, th, under)) = self.coat(s) else {
            return;
        };
        // (its face hangs at the side the wolf looked to)
        let left = self.hang.is_some_and(|h| h.face < 0.0);
        let how = Put {
            k: (k, k),
            left,
            th,
            pale: true,
            ..Put::default()
        };
        let f = |arr: &mut Img<f32>| sprite("FLEECE_48").draw(arr, c, &how);
        if under {
            behind(s.cam(), arr, c, (32.0, 28.0), f);
        } else {
            f(arr);
        }
    }

    /// How far the lamp's patch is open at `t`.
    fn lamp(&self, t: f64) -> f64 {
        let Some(h) = &self.hang else {
            return 0.0;
        };
        let off = h.cut.unwrap_or(h.bite);
        let b = self.beat;
        pop(((t - h.still + 0.3 * b) / (0.28 * b)).clamp(0.0, 1.0)) * (1.0 - ss(off, off + 0.4 * b, t))
    }

    /// The lamp on the floor: two hard steps lighter than it is.
    pub(super) fn paint_lamp(&self, col: &mut [V3], c: &CanvasCtx<'_>) {
        let Some(h) = &self.hang else {
            return;
        };
        let open = self.lamp(c.t);
        if open <= 0.03 {
            return;
        }
        let (rx, ry) = (LAMP.0 * open, LAMP.1 * open);
        for ((out, &x), &z) in col.iter_mut().zip(c.sxp).zip(c.szp) {
            let d = [x - h.at[0], z - h.at[1]];
            let (u, v) = (
                (d[0] * RIGHT[0] + d[1] * RIGHT[1]) / rx,
                (d[0] * DOWN[0] + d[1] * DOWN[1]) / ry,
            );
            let r = u * u + v * v;
            if r < 1.0 {
                *out = mix(*out, lamplit(*out), 0.6);
            } else if r < 1.34 {
                *out = mix(*out, lamplit(*out), 0.3);
            } else if r < 1.44 {
                *out = out.map(|v| 0.8 * v);
            }
        }
    }

    /// Everything of the wolf that lies on the floor: its shadow, first any sheep's, then its own; the marks of its teeth.
    pub(super) fn draw_wolf_below(&self, s: &Scene<'_>, arr: &mut Img<f32>, w: Option<&Beast>) {
        let Some(h) = &self.hang else {
            return;
        };
        let (t, b, cam) = (s.t, self.beat, s.cam());
        self.draw_marks(s, arr, h);
        if let Some(((c, r), _)) = w.and_then(|w| w.floor.map(|f| (f, w))) {
            shadow(arr, c, r, 0.34 * r, 0.42);
        }
        let Some(j) = self.jumps.iter().find(|j| j.wolf).filter(|j| t >= j.t0) else {
            return;
        };
        let off = h.cut.unwrap_or(h.bite);
        let c = px(cam, h.at, 0.0);
        if t < h.still {
            let v = ((t - j.t0) / (h.still - j.t0).max(1e-3)).clamp(0.0, 1.0);
            let from = px(cam, super::run::rope_at(h.c), 0.0);
            shadow(
                arr,
                lerp_p(from, c, 1.0 - (1.0 - v) * (1.0 - v)),
                28.0 * v.max(0.4),
                10.0 * v.max(0.4),
                0.5,
            );
            return;
        }
        // it has ears. It has teeth
        let grow = ss(h.still, h.still + 0.26 * b, t);
        let go = ss(off - 0.06 * b, off + 0.08 * b, t);
        if grow < 0.4 {
            shadow(arr, c, 28.0, 10.0, 0.6);
        }
        if go < 1.0 {
            sprite("WOLF_SHADOW_64").draw(
                arr,
                (c.0, c.1 + 14.0 - 14.0 * grow),
                &Put {
                    k: (lerp(0.75, 1.0, grow), lerp(0.25, 1.0, grow)),
                    left: h.face < 0.0,
                    a: 0.8 * ss(0.0, 0.25, grow) * (1.0 - go),
                    ..Put::default()
                },
            );
        }
        // the wool of its coat
        wool(arr, cam, h.at, t - h.coat, 4.4 * b, 3, 17);
    }

    /// Two rows of tooth marks in the canvas, for a bar; where it bit nothing, a hole.
    fn draw_marks(&self, s: &Scene<'_>, arr: &mut Img<f32>, h: &Hang) {
        let Some((tb, at, bit)) = self.bite.filter(|v| s.t >= v.0) else {
            return;
        };
        let k = ss(0.0, 0.08, s.t - tb) * (1.0 - ss(4.0 * self.beat, 4.5 * self.beat, s.t - tb));
        if k <= 0.02 {
            return;
        }
        let at = if bit { s.was(1 - self.k, tb) } else { at };
        let c = px(s.cam(), at, 0.0);
        if !bit {
            // the bite it took out of the floor
            let c = (c.0 + 3.0 * h.face, c.1 + 2.0);
            oval(arr, c, 23.0 * k, 11.0 * k, INK, 0.35);
            oval(arr, c, 21.0 * k, 9.5 * k, [36.0, 28.0, 44.0], 1.0);
            oval(arr, (c.0, c.1 + 2.0), 18.0 * k, 6.5 * k, [16.0, 12.0, 22.0], 1.0);
        }
        for up in [-1.0, 1.0] {
            for i in 0..7 {
                let a = PI * (0.12 + 0.76 * f64::from(i) / 6.0);
                let r = if bit { (31.0, 15.0) } else { (24.0, 11.0) };
                let p = (c.0 + r.0 * dmath::cos(a), c.1 + 2.0 + up * r.1 * dmath::sin(a));
                let (w, l) = (2.6 * k, 6.0 * k);
                let tooth = [(p.0 - w, p.1), (p.0 + w, p.1), (p.0, p.1 - up * l)];
                fill(arr, &tooth.map(|q| (q.0 + 1.0, q.1 + 1.0)), CREAM, 0.55);
                fill(arr, &tooth, INK, 0.9);
            }
        }
    }

    /// Dents in the enemy's ball where the teeth were, for the rest of the bar.
    pub(super) fn draw_dents(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (Some(h), Some((tb, _, true)), Some((td, _))) = (&self.hang, self.bite, self.drop) else {
            return;
        };
        let k = 1.0 - ss(5.2 * self.beat, 5.6 * self.beat, s.t - tb);
        if s.t < td || k <= 0.02 {
            return;
        }
        let e = s.foe_px();
        let r = s.ball_r(s.foe);
        let f = self.home(s, h);
        for up in [-1.0, 1.0] {
            for i in 0..4 {
                let x = e.0 - f * r * (0.34 + 0.17 * f64::from(i));
                let y = e.1 + up * (4.0 + 1.2 * f64::from(i)) - 3.0;
                let tooth = [(x - 2.2, y), (x + 2.2, y), (x, y + up * 6.0 * k)];
                fill(arr, &tooth.map(|q| (q.0 + 1.0, q.1 + 1.0)), CREAM, 0.7);
                fill(arr, &tooth, INK, 0.95);
            }
        }
    }

    /// The number over the hanging sheep, which has a doubt.
    pub(super) fn draw_doubt(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(h) = &self.hang else {
            return;
        };
        let (t, cam) = (s.t, s.cam());
        let c = hang_px(cam, h);
        let off = h.cut.unwrap_or(h.bite);
        if t >= h.still - 0.04 && t < off + 0.13 {
            let out = ss(off - 0.05, off + 0.13, t);
            // over it; or, if the picture's words are there, behind it
            let high = c.1 - 30.0 - 25.0;
            let c = if high < 148.0 {
                (c.0 - 68.0 * h.face, high.max(c.1 - 22.0))
            } else {
                (c.0, high)
            };
            let y = c.1 - 40.0 * out;
            let n = h.count.min(9).to_string();
            let asked = ss(h.asked, h.asked + 0.07, t);
            let k = pop((t - h.still + 0.04) / 0.13) * (1.0 - 0.6 * out);
            word(
                arr,
                &n,
                (c.0 - 15.0 * asked * (1.0 - 0.6 * out), y),
                5,
                k,
                [CREAM, BLUSH],
                1.0,
            );
            if t >= h.asked {
                let k = pop((t - h.asked + 0.03) / 0.13) * (1.0 - 0.6 * out);
                word(arr, "?", (c.0 + 15.0 * (1.0 - 0.6 * out), y), 5, k, [CREAM, BLUSH], 1.0);
            }
        }
    }

    /// The snap: its star, its dust, its word.
    pub(super) fn draw_snap(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (Some(h), Some((tb, at, bit))) = (&self.hang, self.bite.filter(|v| s.t >= v.0)) else {
            return;
        };
        let (t, b, cam) = (s.t, self.beat, s.cam());
        let age = t - tb;
        let f = px(
            cam,
            if bit { s.was(1 - self.k, tb) } else { at },
            if bit { R } else { 0.1 },
        );
        if age < 0.2 {
            star(arr, f, 20.0, 54.0, 9, age / 0.2, 5, CREAM);
        }
        dust_ring(
            arr,
            cam,
            if bit { s.was(1 - self.k, tb) } else { at },
            age,
            0.5,
            9,
            1.1,
            31,
        );
        let life = 1.15 * b;
        if age < life {
            let k = pop((age + 0.04) / 0.1) * (1.0 - 0.6 * ss(life - 0.1, life, age));
            // over the wolf, not over the enemy's own number
            let up = (f.1 - if bit { 92.0 } else { 62.0 }).max(146.0);
            word(
                arr,
                "SNAP!",
                (f.0 - 14.0 * h.face, up - 6.0 * ss(0.0, 0.5, age)),
                4,
                k,
                RED,
                1.0,
            );
        }
    }

    /// The heart that comes of a pat.
    pub(super) fn draw_heart(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (Some((tp, _)), Some((top, face))) = (self.pat, self.head_px(s)) else {
            return;
        };
        let age = s.t - tp - 0.06;
        let life = 0.85 * self.beat;
        if !(0.0..life).contains(&age) {
            return;
        }
        let u = age / life;
        let k = pop(age / 0.12) * (1.0 - ss(0.82, 1.0, u));
        let c = (
            top.0 - 24.0 * face,
            top.1 - 2.0 - 20.0 * u + 1.5 * dmath::sin(9.0 * age),
        );
        heart(arr, c, k);
    }
}

/// A heart, 13 pixels wide.
fn heart(arr: &mut Img<f32>, c: P2, k: f64) {
    const ROWS: [&[u8]; 11] = [
        b"..OOO...OOO..",
        b".OrrRO.ORRRO.",
        b"OrTTRRORRRRRO",
        b"ORTRRRRRRRRRO",
        b"ORRRRRRRRRRRO",
        b"ORRRRRRRRRRRO",
        b".ORRRRRRRRRO.",
        b"..ORRRRRRRO..",
        b"...ORRRRRO...",
        b"....ORRRO....",
        b".....OOO.....",
    ];
    if k < 0.15 {
        return;
    }
    let (w, h) = (13.0 * k, 11.0 * k);
    let (x0, y0) = ((c.0 - w / 2.0).round(), (c.1 - h / 2.0).round());
    for y in 0..h.round() as i64 {
        for x in 0..w.round() as i64 {
            let (u, v) = ((x as f64 + 0.5) / k, (y as f64 + 0.5) / k);
            let Some(&l) = ROWS.get(v as usize).and_then(|r| r.get(u as usize)) else {
                continue;
            };
            let col = match l {
                b'O' => INK,
                b'R' => [240.0, 76.0, 100.0],
                b'r' | b'T' => [255.0, 190.0, 200.0],
                _ => continue,
            };
            put(arr, x0 as i64 + x, y0 as i64 + y, col, 1.0);
        }
    }
}
