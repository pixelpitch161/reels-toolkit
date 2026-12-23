//! How the toy stands at a moment: its waddle, its claps, what the key does to it. What a special or an ending makes of it is said there.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

use super::monkey::{Eyes, HAT_TOP, Hands, Mouth, Pose, RP, Tail};
use super::show::{Out, Show, W2, on_screen, ramp, ss};
use super::{applause, empty, ends, hat};
use crate::fighters::shared::lay::P2;

/// How big its cymbals are as they shut on somebody.
pub(super) const SLAMS: f64 = 29.0;
/// Seconds the cymbals stay shut at least, and take to come apart again.
const SHUT: f64 = 0.13;
const OPENS: f64 = 0.16;
/// Seconds they take to shut, at the end of a wind-up.
const WHIP: f64 = 0.075;
/// How far it is turned when it lies on its back.
const LIES: f64 = 106.0;
/// What a clap at nobody shuts on: so far ahead (`bf_sim::brain::drumkit::MEET`).
const MEET: f64 = 1.6;

/// The point of the screen over the ring's `q`, `h` high.
pub(super) fn screen(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

/// Pixels to a unit of [`super::monkey`]'s board at a ball.
pub(super) fn scale(cam: &Cam, st: &BallState) -> f64 {
    let w = to_world(st.p[0], st.p[1], R + st.lift);
    R * cam.f / cam.depth(&[w])[0] * st.scale / RP
}

pub(super) fn dir(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

/// Which way an angle of the ring points on the screen: across it, and toward us.
pub(super) fn way(a: f64) -> P2 {
    let q = on_screen(dir(a));
    (q[0], q[1])
}

pub(super) fn lerp(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// A point `p` turned back by `deg`: from the screen to the board of a figure that lies.
fn unturned(p: P2, deg: f64) -> P2 {
    let (c, s) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
    (p.0 * c + p.1 * s, p.1 * c - p.0 * s)
}

/// What time alone says of its ball: how high it is, how it is turned and squeezed.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    pub lift: f64,
    pub deg: f64,
    pub sx: f64,
    pub sy: f64,
}

/// Whether it takes a step at `t`: how much of one (0 to 1).
fn going(show: &Show, t: f64) -> f64 {
    ramp(0.03, 0.16, show.mile(show.k, t) - show.mile(show.k, t - 0.12))
}

pub(super) fn body(show: &Show, t: f64) -> Body {
    let mut b = Body {
        lift: 0.1,
        deg: 0.0,
        sx: 1.0,
        sy: 1.0,
    };
    if ends::body(show, t, &mut b) {
        return b;
    }
    let step = show.beats(t);
    let on = step.rem_euclid(1.0);
    b.lift += 0.16 * going(show, t) * dmath::sin(PI * on).abs();
    if let Some(z) = show.height(0, t) {
        b.lift += z;
    }
    if let Some(a) = show.arming(t) {
        let u = ramp(a.t, a.clap, t);
        b.lift += 0.32 * dmath::sin(PI * u.min(0.9));
        b.sy += 0.08 * dmath::sin(PI * u);
        b.sx -= 0.05 * dmath::sin(PI * u);
    }
    if let Some(c) = show.clap(t, 0.12) {
        // it comes down with the clap
        let k = dmath::exp(-(t - c.t) / 0.05);
        b.sy -= 0.14 * k;
        b.sx += 0.10 * k;
    }
    if let Some(q) = show.toppled(t) {
        let side = if on_screen(dir(q.angle))[0] < 0.0 { -1.0 } else { 1.0 };
        let (u, v) = (t - q.t, q.up - t);
        let fall = ramp(0.0, 0.3, u);
        // it goes over slowly, hits the floor, and rocks on its key
        let rock = if u > 0.3 {
            9.0 * dmath::exp(-(u - 0.3) / 0.35) * dmath::sin(13.0 * (u - 0.3))
        } else {
            0.0
        };
        let up = 1.0 - ss(0.0, 0.28, v);
        b.deg = side * (LIES * fall * fall - rock) * (1.0 - up);
        b.lift += 0.5 * dmath::sin(PI * ramp(0.0, 0.28, v)) * f64::from(u8::from(v < 0.28));
    }
    b
}

/// The toy on this frame: how it stands, where its ball's middle is, how big it is.
pub(super) struct Now {
    pub pose: Pose,
    pub c: P2,
    pub s: f64,
}

/// What the parts of a move are worked out from.
pub(super) struct Scene<'a> {
    pub show: &'a Show,
    pub cam: &'a Cam,
    pub me: &'a BallState,
    pub foe: &'a BallState,
    pub t: f64,
    /// The frame's number.
    pub f: usize,
    pub c: P2,
    pub s: f64,
}

impl Scene<'_> {
    /// A point of the screen on its board.
    pub fn board(&self, p: P2) -> P2 {
        ((p.0 - self.c.0) / self.s, (p.1 - self.c.1) / self.s)
    }

    /// The way to a point of the ring from it.
    pub fn toward(&self, q: W2) -> P2 {
        let w = on_screen([q[0] - self.me.p[0], q[1] - self.me.p[1]]);
        let n = dmath::hypot(w[0], w[1]).max(1e-6);
        (w[0] / n, w[1] / n)
    }
}

/// The tail on the hat, on every off-beat.
pub(super) fn taps(beats: f64) -> Tail {
    let u = (beats - 0.5).rem_euclid(1.0);
    Tail::Plays(if u < 0.15 {
        0.0
    } else {
        ss(0.15, 0.4, u) * (1.0 - ss(0.86, 1.0, u))
    })
}

/// Its key as it has turned by `t`.
pub(super) fn key(show: &Show, t: f64, pose: &mut Pose) {
    pose.key = dmath::cos(TAU * show.turned(t)).abs();
    pose.blur = show.gear(t) == 3;
}

pub(super) fn now(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64) -> Now {
    let (me, foe) = (&f.fs[show.k], &f.fs[1 - show.k]);
    let s = scale(f.cam, me);
    let mut q = Scene {
        show,
        cam: f.cam,
        me,
        foe,
        t,
        f: f.f,
        c: screen(f.cam, me.p, R + me.lift),
        s,
    };
    let b = body(show, t);
    let mut pose = Pose {
        way: way(show.facing(t)),
        deg: b.deg,
        ..Pose::default()
    };
    if ends::pose(p, &q, &mut pose) {
        return Now { pose, c: q.c, s };
    }
    let beats = show.beats(t);
    let step = going(show, t);
    let on = beats.rem_euclid(1.0);
    let left = beats.floor().rem_euclid(2.0) < 1.0;
    pose.feet[usize::from(left)] = 8.0 * step * dmath::sin(PI * on);
    pose.tilt = if left { 7.0 } else { -7.0 } * step * dmath::sin(PI * on);
    pose.tail = taps(beats);
    key(show, t, &mut pose);
    (pose.eyes, pose.mouth) = match show.gear(t) {
        0 => (Eyes::Half, Mouth::Flat),
        1 => (Eyes::Open, Mouth::Grin),
        2 => (Eyes::Big, Mouth::Grin),
        _ => (Eyes::Red, Mouth::Wide),
    };
    if show.gear(t) == 3 {
        // it shakes from top to toe
        q.c.0 += if f.f.is_multiple_of(2) { 1.0 } else { -1.0 };
    }
    if let Some(e) = show.empty_at(t) {
        empty::pose(&q, e, &mut pose);
    } else if let Some(e) = show.trick_at(t) {
        hat::pose(&q, e, &mut pose);
    } else if let Some(e) = show.round_at(t) {
        applause::pose(&q, e, &mut pose);
    } else {
        claps(&mut q, &mut pose);
        hat::after(show, t, &mut pose);
    }
    Now { pose, c: q.c, s }
}

/// What its hands do to the standard attack's beats.
fn claps(q: &mut Scene<'_>, pose: &mut Pose) {
    let (show, t) = (q.show, q.t);
    if let Some(top) = show.toppled(t) {
        lies(q, top.t, pose);
        return;
    }
    let slow = Show::last(&show.slows, t, |s| *s - show.beat).is_some_and(|s| t < s + 3.0 * show.beat);
    if slow {
        // deadpan, at the viewer
        (pose.eyes, pose.mouth) = (Eyes::Half, Mouth::Flat);
    }
    let apart = |spread: f64, reach: f64| Hands::Apart { spread, reach };
    if let Some(c) = show.clap(t, OPENS.max(SHUT)) {
        let shut = c.shut.max(SHUT);
        let held = matches!(c.out, Out::Coin | Out::Pancake);
        let at = if held {
            screen(q.cam, c.at, R + 0.1)
        } else {
            let d = dir(c.angle);
            screen(q.cam, [q.me.p[0] + MEET * d[0], q.me.p[1] + MEET * d[1]], R + 0.15)
        };
        let to = q.board(at);
        pose.way = way(c.angle);
        let gap = match c.out {
            Out::Coin | Out::Pancake => 9.5,
            Out::Clang => 24.0,
            _ => 5.0,
        };
        let u = ramp(c.t + shut, c.t + shut + OPENS, t);
        let kick = dmath::exp(-(t - c.t) / 0.04);
        pose.hands = if u > 0.0 {
            // apart again, in a wide swing
            Hands::At {
                to: lerp(to, (pose.way.0 * 4.0, -6.0 + 3.0 * pose.way.1), ss(0.0, 1.0, u)),
                gap: gap + (34.0 - gap) * ss(0.0, 0.7, u),
                r: SLAMS + (super::monkey::CYMBAL - SLAMS) * u,
            }
        } else {
            Hands::At {
                to,
                gap: gap + 3.0 * kick,
                r: SLAMS + 5.0 * kick,
            }
        };
        pose.tail = Tail::Folded;
        if c.out == Out::Miss && !slow {
            (pose.eyes, pose.mouth) = (Eyes::Out, Mouth::Flat);
        } else if !slow {
            pose.mouth = Mouth::Wide;
        }
    } else if let Some(a) = show.arming(t).filter(|a| !a.hoop) {
        let u = ramp(a.t, a.clap - WHIP, t);
        let (spread, reach) = (34.0 + 18.0 * ss(0.0, 0.8, u), 4.0 + 13.0 * u);
        if t < a.clap - WHIP {
            pose.hands = apart(spread, reach);
        } else {
            // they come together so fast that they leave a streak
            let v = ramp(a.clap - WHIP, a.clap, t);
            let d = pose.way;
            let to = (d.0 * MEET * 36.0 / q.s, d.1 * MEET * 31.0 / q.s);
            pose.hands = Hands::At {
                to: lerp((d.0 * reach, -6.0 + 0.8 * d.1 * reach), to, v),
                gap: spread + (9.0 - spread) * v * v,
                r: super::monkey::CYMBAL + (SLAMS - super::monkey::CYMBAL) * v,
            };
            pose.sweep = v;
        }
        pose.tail = Tail::Folded;
        if !slow {
            pose.mouth = Mouth::Oh;
        }
    } else {
        // they swing a little with every step
        let d = 3.0 * dmath::sin(PI * show.beats(t));
        pose.hands = apart(34.0, 4.0 + d);
    }
    if Show::last(&show.shivers, t, |s| s.0).is_some_and(|s| t < s.1) {
        q.c.0 += if q.f.is_multiple_of(2) { 2.0 } else { -2.0 };
        (pose.eyes, pose.mouth) = (Eyes::Out, Mouth::Flat);
        pose.tail = Tail::Folded;
    }
    if let Some(m) = Show::last(&show.toks, t, |m| m.t).filter(|m| t < m.t + 0.2) {
        // somebody is on its hat: it looks up
        (pose.eyes, pose.mouth) = (Eyes::Out, Mouth::Oh);
        pose.hat = Some(-3.0 * dmath::exp(-(t - m.t) / 0.06));
        pose.tail = Tail::Folded;
    }
    if let Some(m) = Show::last(&show.bats, t, |m| m.t - 0.12).filter(|m| t < m.t + 0.22) {
        // the tail swings, over its shoulder
        let w = way(m.n);
        let u = ramp(m.t - 0.12, m.t + 0.1, t);
        let side = if w.0 < 0.0 { -1.0 } else { 1.0 };
        let a = lerp((side * -30.0, -HAT_TOP - 14.0), (side * 46.0, -HAT_TOP + 6.0), u);
        pose.tail = Tail::Swings((a.0, a.1 - 16.0 * dmath::sin(PI * u)));
        pose.eyes = Eyes::Open;
    }
    if let Some(h) = Show::last(&show.hoops, t, |h| h.leaves).filter(|h| t < h.back) {
        pose.gone = 1.0;
        pose.eyes = Eyes::Open;
        // its empty hand is out for it as it comes back
        if t > h.there {
            pose.hands = apart(38.0, 12.0);
        }
    }
}

/// On its back: its feet kick, and it claps at the sky.
fn lies(q: &Scene<'_>, since: f64, pose: &mut Pose) {
    let (show, t) = (q.show, q.t);
    let up = unturned((0.0, -1.0), pose.deg);
    pose.way = up;
    pose.looks = Some((0.0, 1.0));
    pose.tail = Tail::Lies;
    pose.eyes = Eyes::Out;
    pose.mouth = Mouth::Oh;
    pose.blur = false;
    let kick = 7.0 * dmath::sin(TAU * 3.0 * (t - since));
    pose.feet = [6.0 + kick, 6.0 - kick];
    let b = (t - since) / show.beat;
    let near = super::super::sound::windup::SKY_CLAPS
        .iter()
        .map(|c| (b - c).abs() * show.beat)
        .fold(9.0, f64::min);
    let open = ramp(0.03, 0.13, near);
    pose.hands = Hands::At {
        to: (up.0 * 46.0, up.1 * 46.0),
        gap: 5.0 + 22.0 * open,
        r: 17.0,
    };
}
