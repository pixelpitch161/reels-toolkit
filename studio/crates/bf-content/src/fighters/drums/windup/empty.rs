//! HEAD EMPTY: its hat lifts, and under it sits a tiny monkey. That runs over, jumps, and is in the enemy's glass, where the instrument was; the ball swells round
//! it, and a key sticks out on top. The enemy marches, stiff as a toy, straight into the big one's arms.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::{Scene, lerp, scale, screen, way};
use super::foe::shadow;
use super::monkey::{self, CYMBAL, Eyes, HAT_TOP, Hands, Mouth, Pose, RP, Tail};
use super::show::{Empty, LATER, Show, W2, ramp, ss};
use crate::fighters::shared::lay::{Lay, P2, Rgb, WHITE};

/// How much the enemy's ball swells round the tiny one, and how big that is in it.
const SWELLS: f64 = 1.5;
const INSIDE: f64 = 1.42;
/// How big it is as it runs, and under the hat.
const SMALL: f64 = 1.0;
pub(super) const UNDER: f64 = 0.78;
/// How far the hat is lifted for it.
const LIFTS: f64 = 21.0;
/// The glass of a head with nothing in it, light and shade.
const GLASS: [Rgb; 3] = [[246, 246, 252], [226, 226, 240], [204, 204, 224]];

/// Where the tiny one sits on its head, on its board.
pub(super) const SEAT: P2 = (0.0, -53.0);

/// When it is in the enemy's head, if it is: from when, until when.
fn inside(e: &Empty) -> Option<(f64, f64)> {
    let out = e.pop.map_or(e.end, |q| q.0);
    (e.snaps < LATER).then_some((e.inn, out))
}

pub(super) fn pose(q: &Scene<'_>, e: &Empty, pose: &mut Pose) {
    let (t, beat) = (q.t, q.show.beat);
    let foe = q.toward(q.foe.p);
    let home = e.snap.map_or(LATER, |s| s.4);
    pose.looks = Some(foe);
    // the hat: up for it to run, and up again as it comes home
    let up = |a: f64, b: f64| ss(a, a + 0.12, t) * (1.0 - ss(b, b + 0.1, t));
    let first = up(e.t + 0.15 * beat, e.runs + 0.3 * beat);
    let last = up(home - 0.6 * beat, home + 0.12);
    let k = first.max(last);
    pose.hat = Some(LIFTS * k - 3.0 * ramp(0.02, 0.06, t - home) * (1.0 - ramp(0.06, 0.2, t - home)));
    if k > 0.0 {
        // its tail lifts the hat, as it does everything with the stick
        let side = if pose.way.0 < -0.3 { 1.0 } else { -1.0 };
        pose.tail = Tail::Swings((side * 9.0, -HAT_TOP + 16.0 - LIFTS * k));
        pose.eyes = Eyes::Out;
        pose.looks = Some((0.0, 1.0));
    }
    if t < e.runs && k > 0.5 {
        pose.tiny = Some((SEAT, UNDER, (t - e.t) / beat % 0.5 > 0.2));
    }
    if let Some((at, _, ang, caught, _)) = e.snap.filter(|s| t >= s.0) {
        let u = t - at;
        let shut = if caught { 0.5 * beat } else { 0.3 * beat };
        if u < shut + 0.18 {
            pose.way = way(ang);
            pose.looks = None;
            let mid = if caught {
                q.foe.p
            } else {
                e.snap.map_or(q.foe.p, |s| s.1)
            };
            let to = q.board(screen(q.cam, mid, R + 0.1));
            let v = ramp(shut, shut + 0.18, u);
            let kick = dmath::exp(-u / 0.05);
            let gap = if caught { 9.5 } else { 5.0 };
            pose.hands = Hands::At {
                to: lerp(to, (pose.way.0 * 4.0, -6.0), v),
                gap: gap + 3.0 * kick + (34.0 - gap) * v,
                r: 31.0 + 6.0 * kick + (CYMBAL - 31.0) * v,
            };
            pose.tail = Tail::Folded;
            pose.mouth = Mouth::Wide;
            pose.eyes = if caught { Eyes::Big } else { Eyes::Out };
        } else if !caught {
            pose.eyes = Eyes::Half;
            pose.mouth = Mouth::Flat;
        }
        return;
    }
    if t >= e.inn {
        // it stands there with both arms wide open, and only its eyes follow them
        let soon = ramp(e.snaps - 0.08, e.snaps, t);
        pose.hands = Hands::Apart {
            spread: 50.0 - 30.0 * soon,
            reach: 15.0 + 20.0 * soon,
        };
        pose.tail = Tail::Folded;
        pose.feet = [0.0; 2];
        pose.tilt = 0.0;
        pose.eyes = Eyes::Big;
    }
}

/// The enemy's ball while the tiny one is in it.
pub(super) fn state(show: &Show, st: &mut BallState, t: f64) {
    let Some(e) = show.empty_at(t) else { return };
    let Some((from, to)) = inside(e) else { return };
    let shut = e.snap.is_some_and(|s| s.3 && t >= s.0);
    if t < from || t >= to + 0.2 || shut {
        return;
    }
    let u = t - from;
    let swell = 1.0 + 0.22 * dmath::exp(-u / 0.12) * dmath::cos(24.0 * u);
    let gone = ss(to, to + 0.12, t);
    st.scale = 1.0 + (SWELLS * ramp(0.0, 0.08, u) * swell + 1.0 - ramp(0.0, 0.08, u) - 1.0) * (1.0 - gone);
    st.lift += R * (st.scale - 1.0);
    // it bulges with every clap in it
    let near = e.claps.iter().rev().find(|&&c| c <= t).map_or(9.0, |c| t - c);
    let k = 0.13 * dmath::exp(-near / 0.07) * dmath::cos(28.0 * near);
    let bump = e.bump.map_or(0.0, |b| {
        if t >= b.0 {
            0.22 * dmath::exp(-(t - b.0) / 0.08)
        } else {
            0.0
        }
    });
    st.sx = Some(1.0 + k - bump);
    st.sy = Some(1.0 - 0.8 * k + 0.6 * bump);
}

/// Whether the enemy's number is out of the way at `t`.
pub(super) fn hides(show: &Show, t: f64) -> bool {
    show.empty_at(t).and_then(inside).is_some_and(|(a, b)| t >= a && t < b)
}

/// What is in the enemy's glass: over its instrument, an empty head with the tiny one in it.
pub(super) fn head(show: &Show, t: f64, arr: &mut Img<f32>, c: P2, rp: f64, sx: f64, sy: f64) {
    let Some(e) = show.empty_at(t) else { return };
    let Some((from, to)) = inside(e) else { return };
    if t < from || t >= to {
        return;
    }
    let (rx, ry) = (0.93 * rp * sx, 0.93 * rp * sy);
    let mut l = Lay::round(c, rp * 1.4, rp * 1.4);
    l.oval(c, rx, ry, 0.0, GLASS[2]);
    l.oval((c.0 - 0.04 * rx, c.1 - 0.05 * ry), 0.92 * rx, 0.92 * ry, 0.0, GLASS[1]);
    l.oval((c.0 - 0.12 * rx, c.1 - 0.14 * ry), 0.7 * rx, 0.68 * ry, 0.0, GLASS[0]);
    let s = INSIDE * rp / (RP * SWELLS);
    let near = e.claps.iter().map(|c| (t - c).abs()).fold(9.0, f64::min);
    let bumped = e.bump.is_some_and(|b| t >= b.0 && t < b.0 + 0.3);
    let shut = near < 0.06;
    let eyes = if bumped { Eyes::Shut } else { Eyes::Open };
    let hop = 2.5 * dmath::exp(-near / 0.08);
    monkey::tiny(&mut l, (c.0, c.1 + 3.0 - hop), s, !shut, eyes);
    l.on(arr, 1.0);
}

/// The key on the enemy's head: before its ball.
pub(super) fn crown(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let e = show.empty_at(t)?;
    let (from, to) = inside(e)?;
    if t < from || t >= to {
        return None;
    }
    let st = &f.fs[1 - show.k];
    let c = screen(f.cam, st.p, R + st.lift);
    let shut = e.snap.is_some_and(|s| s.3 && t >= s.0);
    let s = scale(f.cam, st) / if shut { 1.0 } else { st.scale };
    let r = RP * s * if shut { 1.0 } else { st.scale };
    let b = monkey::board(c, s, 0.0);
    let u = t - from;
    let grow = ramp(0.0, 0.1, u) * (1.0 + 0.3 * dmath::exp(-u / 0.12) * dmath::cos(22.0 * u));
    // it turns with every step it marches
    let steps = e.steps.iter().filter(|q| q.0 <= t).count() as f64;
    let turning = e
        .steps
        .iter()
        .rev()
        .find(|q| q.0 <= t)
        .map_or(1.0, |q| ramp(q.0, q.2, t));
    let open = dmath::cos(TAU * 0.5 * (steps - 1.0 + turning)).abs();
    let sway = 7.0 * dmath::sin(PI * (steps + turning));
    let mut l = Lay::round(c, 110.0, 110.0);
    let deg: f64 = -58.0 + sway;
    let a = deg.to_radians();
    let at = (0.86 * r / s * dmath::cos(a), 0.86 * r / s * dmath::sin(a) - 2.0);
    monkey::part(&mut l, b, s, |g| monkey::key(g, at, deg, open, false, 1.75 * grow));
    Some(l)
}

/// A step of its run, a jump or a flight home: where it is, how high, how big, whether its cymbals are open.
fn out(show: &Show, f: &FrameCtx<'_>, e: &Empty, t: f64) -> Option<(W2, f64, f64, bool)> {
    let (me, foe) = (&f.fs[show.k], &f.fs[1 - show.k]);
    let mix = |a: W2, b: W2, u: f64| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
    let far = dmath::hypot(foe.p[0] - me.p[0], foe.p[1] - me.p[1]).max(1e-6);
    // it leaps from a ball's width before them
    let leap = (1.0 - 1.35 / far).max(0.35);
    if t >= e.runs && t < e.leaps {
        let u = ramp(e.runs, e.leaps, t);
        let b = (t - e.t) / show.beat * 4.0;
        let hop = 0.3 * dmath::sin(PI * b).abs();
        // (down from the head first)
        let down = 2.6 * (1.0 - ss(0.0, 0.25, u));
        return Some((mix(me.p, foe.p, leap * u), hop + down, SMALL, b % 2.0 < 1.0));
    }
    if t >= e.leaps && t < e.inn {
        let u = ramp(e.leaps, e.inn, t);
        let h = 1.0 * u + 1.7 * dmath::sin(PI * u);
        return Some((
            mix(me.p, foe.p, leap + (1.0 - leap) * u),
            h,
            SMALL * (1.0 - 0.15 * u),
            true,
        ));
    }
    if let Some((at, from)) = e.pop {
        let home = e.snap.map_or(at + show.beat, |s| s.4);
        if t >= at && t < home {
            let u = ramp(at, home, t);
            let h = 0.8 + 2.6 * u + 3.4 * dmath::sin(PI * u);
            return Some((mix(from, me.p, u), h, SMALL, u > 0.8));
        }
    }
    None
}

/// The tiny one out in the ring, with its key when it shoots out like a cork.
pub(super) fn runs(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<(W2, Lay)> {
    let e = show.empty_at(t)?;
    let (q, h, big, open) = out(show, f, e, t)?;
    let s = scale(f.cam, &f.fs[show.k]) * big;
    let c = screen(f.cam, q, 0.32 + h);
    let mut l = Lay::round(c, 60.0, 60.0);
    if let Some((at, _)) = e.pop.filter(|p| t >= p.0) {
        let u = t - at;
        // over and over, the key after it
        let b = monkey::board(c, s, 0.0);
        let a = 700.0 * u;
        monkey::part(&mut l, b, s, |g| {
            monkey::key(g, (4.0, 2.0), a, dmath::cos(9.0 * u).abs(), false, 1.1);
        });
    }
    monkey::tiny(
        &mut l,
        c,
        s,
        open,
        if e.pop.is_some_and(|p| t >= p.0) {
            Eyes::Shut
        } else {
            Eyes::Open
        },
    );
    Some((q, l))
}

/// Its shadow, and the prints a marching toy leaves: a step a beat, left and right.
pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    let Some(e) = show.empty_at(t) else { return };
    if let Some((q, h, ..)) = out(show, f, e, t) {
        let k = 1.0 / (1.0 + 0.35 * h);
        shadow(arr, screen(f.cam, q, 0.0), 11.0 * k, 4.5 * k);
    }
}

/// The marks over everything: plop, a clap in the head, SNAP, the cork.
pub(super) fn over(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<Lay> {
    let mut out = Vec::new();
    let Some(e) = show.empty_at(t) else { return out };
    let foe = &f.fs[1 - show.k];
    let s = scale(f.cam, foe);
    let c = screen(f.cam, foe.p, R + foe.lift);
    let r = RP * s;
    let mut arcs = |u: f64, len: f64, n: i32| {
        // two or three arcs to either side: it rattles
        if !(0.0..len).contains(&u) {
            return;
        }
        let mut l = Lay::round(c, r + 40.0, r + 40.0);
        l.part(|l| {
            for i in 0..n {
                let q = r + 9.0 + 7.0 * f64::from(i) + 40.0 * u;
                let w = 0.34 - 0.05 * f64::from(i);
                for a in [0.0, PI] {
                    l.arc(c, q, q, a - w, a + w, 2.0, WHITE);
                }
            }
        });
        out.push(l);
    };
    if e.snap.is_none_or(|s| t < s.0) {
        arcs(t - e.inn, 0.2, 3);
        for &c in &e.claps {
            arcs(t - c, 0.13, 2);
        }
    }
    if let Some((b, a)) = e.bump.filter(|b| (0.0..0.35).contains(&(t - b.0))) {
        let w = way(a);
        let at = (c.0 + r * w.0, c.1 + r * w.1);
        let u = t - b;
        let mut l = Lay::round(at, 70.0, 70.0);
        monkey::rays(&mut l, at, 10.0 + 60.0 * u, 22.0 + 60.0 * u, 7, 0.4, 2.5, WHITE);
        out.push(l);
    }
    if let Some((p, q)) = e.pop.filter(|p| (0.0..0.22).contains(&(t - p.0))) {
        let at = screen(f.cam, q, R + 0.6);
        let u = t - p;
        let mut l = Lay::round(at, 80.0, 80.0);
        monkey::rays(&mut l, at, 16.0 + 120.0 * u, 34.0 + 120.0 * u, 10, 0.1, 3.0, WHITE);
        out.push(l);
    }
    out
}

/// The star behind the snap.
pub(super) fn bang(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let (at, q, a, caught, _) = show.empty_at(t)?.snap?;
    let u = t - at;
    if !(0.0..0.28).contains(&u) || !caught {
        return None;
    }
    let c = screen(f.cam, q, R + 0.1);
    let s = scale(f.cam, &f.fs[show.k]);
    let k = s * (0.8 + 0.2 * ramp(0.0, 0.05, u));
    let mut l = Lay::round(c, 130.0, 130.0);
    if u < 0.17 {
        let p = monkey::crash(c, 76.0 * k, 45.0 * k, 13, a);
        l.part(|l| l.poly(&p, [255, 250, 214]));
        let p = monkey::crash(c, 56.0 * k, 33.0 * k, 13, a + 0.12);
        l.poly(&p, [255, 214, 80]);
    }
    let r = 82.0 * k + 100.0 * u;
    monkey::rays(&mut l, c, r, r + 24.0 * (1.0 - u / 0.28), 16, a, 3.0, WHITE);
    Some(l)
}
