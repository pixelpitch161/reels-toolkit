//! What the clap makes of the enemy: flat as a coin, flat as a pancake, up on the hat; and the marks of it all round: the star of a crash, the cymbal
//! that rolls about like a hoop.

use std::sync::Arc;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::{scale, screen, way};
use super::monkey::{self, Pen, RP};
use super::show::{Flat, Out, Show, W2, ramp, ss};
use crate::fighters::shared::lay::{Lay, P2, Rgb, WHITE};

/// The glass of a ball that is pressed flat.
const GLASS: [Rgb; 2] = [[240, 240, 250], [212, 212, 232]];
/// How long and how thick it is on its edge, how long and how high on the floor, for a ball of [`RP`] pixels.
const COIN: P2 = (37.0, 9.0);
const PANCAKE: P2 = (37.0, 15.0);
/// Seconds it takes to be round again.
const POPS: f64 = 0.16;
const STAR: Rgb = [255, 250, 214];

/// The enemy's instrument as it is in its ball, for one of `rp` pixels.
pub(super) fn sprite(p: &PictureCtx, k: usize, st: &BallState, t: f64, rp: f64) -> Arc<Img<u8>> {
    let look = &p.looks[k];
    let (yaw, swing, roll) = p.view[k];
    let yaw = yaw + swing * dmath::sin(1.25 * st.p[0] + 0.45 * st.p[1]);
    look.ball_sprite(p, k, st, t, rp, yaw)
        .map_or_else(|| p.sprite(k, rp * look.sprite_k(), yaw, roll), |o| o.sprite)
}

/// A ball as a disc: an oval `rx` by `ry` turned by `deg`, its rim in `col`, its instrument in it, turned by `spin` degrees on the disc.
#[allow(clippy::too_many_arguments)]
pub(super) fn disc(l: &mut Lay, c: P2, rx: f64, ry: f64, deg: f64, col: Rgb, spr: &Img<u8>, spin: f64) {
    let (cs, sn) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
    let (cw, sw) = (dmath::cos(spin.to_radians()), dmath::sin(spin.to_radians()));
    let far = rx.max(ry) + 1.0;
    let edge = |r: f64| (r - 3.5).max(0.45 * r);
    let (ix, iy) = (edge(rx), edge(ry));
    let half = 0.5 * spr.w as f64;
    l.part(|l| {
        for y in (c.1 - far) as i32..=(c.1 + far) as i32 {
            for x in (c.0 - far) as i32..=(c.0 + far) as i32 {
                let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                let (u, v) = (dx * cs + dy * sn, dy * cs - dx * sn);
                if (u / rx) * (u / rx) + (v / ry) * (v / ry) > 1.0 {
                    continue;
                }
                let (iu, iv) = (u / ix, v / iy);
                let q = if iu * iu + iv * iv > 1.0 {
                    col
                } else {
                    // (on the disc's own face: as if it were round)
                    let (a, b) = (iu * cw + iv * sw, iv * cw - iu * sw);
                    let at = |w: f64| (half + 0.92 * w * half).floor();
                    let (sx, sy) = (at(a), at(b));
                    let px = (sx >= 0.0 && sy >= 0.0 && sx < spr.w as f64 && sy < spr.h as f64)
                        .then(|| spr.px(sx as usize, sy as usize))
                        .filter(|q| q[3] > 0);
                    match px {
                        Some(q) => std::array::from_fn(|i| (f64::from(q[i]) * 1.06).min(255.0) as u8),
                        None if iu + iv < 0.2 => GLASS[0],
                        None => GLASS[1],
                    }
                };
                l.put(x, y, q);
            }
        }
    });
}

/// The enemy's colour.
pub(super) fn colour(p: &PictureCtx, k: usize) -> Rgb {
    p.col[k].map(|v| v.clamp(0.0, 255.0) as u8)
}

/// The enemy is flat at `t`: since when, and how.
pub(super) fn flat(show: &Show, t: f64) -> Option<Flat> {
    let q = *Show::last(&show.flats, t, |q| q.t)?;
    // (clapped round again before its time)
    let round = show
        .claps
        .iter()
        .find(|c| c.out == Out::Round && c.t > q.t + 1e-6)
        .map_or(q.until, |c| c.t);
    let until = q.until.min(round);
    (t < until).then_some(Flat { until, ..q })
}

/// The cymbals are still shut on it at `t`: a clap, or the snap of HEAD EMPTY.
pub(super) fn held(show: &Show, t: f64) -> bool {
    let snap = show
        .empty_at(t)
        .and_then(|e| e.snap)
        .is_some_and(|s| s.3 && t >= s.0 && t < s.0 + 0.5 * show.beat);
    snap || show
        .clap(t, 0.0)
        .is_some_and(|c| matches!(c.out, Out::Coin | Out::Pancake))
}

/// What the claps do to the enemy's ball.
pub(super) fn state(show: &Show, st: &mut BallState, t: f64) {
    if flat(show, t).is_some() {
        st.vis = false;
        return;
    }
    // round again: it wobbles
    let since = show
        .flats
        .iter()
        .rev()
        .find(|q| q.t <= t)
        .map(|q| flat(show, q.t + 1e-6).map_or(q.until, |f| f.until))
        .filter(|&u| t >= u)
        .map(|u| t - u);
    if let Some(u) = since.filter(|&u| u < 0.4) {
        let k = 0.3 * dmath::exp(-u / 0.1) * dmath::cos(30.0 * u);
        st.sx = Some(st.sx.unwrap_or(1.0) * (1.0 + k));
        st.sy = Some(st.sy.unwrap_or(1.0) * (1.0 - 0.8 * k));
    }
    let clap = Show::last(&show.claps, t, |c| c.t).filter(|c| t < c.t + 0.3);
    if let Some(c) = clap {
        let u = t - c.t;
        match c.out {
            Out::Soap => {
                // a wet piece of soap: long, the way it goes
                let w = way(c.angle);
                let k = 0.34 * dmath::exp(-u / 0.09);
                let (a, b) = (w.0 * w.0, w.1 * w.1);
                st.sx = Some(1.0 + k * (a - 0.7 * b));
                st.sy = Some(1.0 + k * (b - 0.7 * a));
            }
            Out::Hat => {
                let k = 0.3 * dmath::exp(-u / 0.08);
                st.sx = Some(1.0 - k);
                st.sy = Some(1.0 + k);
            }
            _ => {}
        }
    }
    if let Some(m) = Show::last(&show.toks, t, |m| m.t).filter(|m| t < m.t + 0.3) {
        let k = 0.34 * dmath::exp(-(t - m.t) / 0.07) * dmath::cos(26.0 * (t - m.t));
        st.sx = Some(1.0 + k);
        st.sy = Some(1.0 - k);
    }
}

/// Where the flat enemy is on the screen, and its shape: `(middle, half its length, half its thickness, how it is turned, how its picture is turned)`.
fn shape(show: &Show, f: &FrameCtx<'_>, q: Flat, t: f64) -> (P2, f64, f64, f64, f64) {
    let st = &f.fs[1 - show.k];
    let s = scale(f.cam, st);
    let shut = held(show, t);
    // it is round again at the end
    let u = ramp(q.until - POPS, q.until, t);
    let round = |v: f64| v + (RP + 1.0 - v) * u * u;
    if q.floor && !shut {
        let c = screen(f.cam, st.p, 0.12 + st.lift.max(0.0) + (R - 0.12) * u * u);
        // it spins as it slides off, like a puck
        let spin = 300.0 * (show.mile(1 - show.k, t) - show.mile(1 - show.k, q.t));
        let stamped = show
            .stamps
            .iter()
            .filter(|m| m.t <= t && t < m.t + 0.2)
            .map(|m| dmath::exp(-(t - m.t) / 0.05))
            .fold(0.0, f64::max);
        return (
            c,
            round(PANCAKE.0) * s * (1.0 + 0.14 * stamped),
            round(PANCAKE.1) * s * (1.0 - 0.3 * stamped),
            0.0,
            spin,
        );
    }
    // on its edge: its thin side is the clap's line
    let w = way(q.angle);
    let p = (-w.1, w.0);
    let deg = dmath::atan2(p.1, p.0).to_degrees() + 90.0;
    let thin = COIN.1 + 3.0 * p.1.abs();
    let c = screen(f.cam, st.p, R + 0.1 + st.lift);
    // it rolls; before it lies down it wobbles like a coin
    let roll = 57.3 * (show.mile(1 - show.k, t) - show.mile(1 - show.k, q.t)) / (R * 1.6);
    let left = q.until - t;
    let wobble = if !shut {
        14.0 * ss(0.7, 0.2, left) * dmath::sin(TAU * 3.4 * t)
    } else {
        0.0
    };
    let long = if shut {
        COIN.0 + 4.0 * dmath::exp(-(t - q.t) / 0.05)
    } else {
        COIN.0
    };
    (c, round(long) * s, round(thin) * s, deg + wobble, roll)
}

/// The enemy, flat.
pub(super) fn draw(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let q = flat(show, t)?;
    let foe = 1 - show.k;
    let (c, long, thin, deg, spin) = shape(show, f, q, t);
    let spr = sprite(p, foe, &f.fs[foe], t, RP);
    let mut l = Lay::round(c, long + 4.0, long + 4.0);
    disc(&mut l, c, long, thin, deg, colour(p, foe), &spr, spin);
    Some(l)
}

/// Its shadow on the canvas.
pub(super) fn shadow(l: &mut Img<f32>, c: P2, rx: f64, ry: f64) {
    for y in (c.1 - ry).max(0.0) as usize..=((c.1 + ry).max(0.0) as usize).min(l.h - 1) {
        for x in (c.0 - rx).max(0.0) as usize..=((c.0 + rx).max(0.0) as usize).min(l.w - 1) {
            let (u, v) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            if u * u + v * v <= 1.0 {
                for (v, d) in l.px_mut(x, y).iter_mut().zip([26.0f32, 12.0, 58.0]) {
                    *v = *v * 0.62 + d * 0.38;
                }
            }
        }
    }
}

pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    let st = &f.fs[1 - show.k];
    if flat(show, t).is_some() {
        let s = scale(f.cam, st);
        let c = screen(f.cam, st.p, 0.0);
        shadow(arr, (c.0, c.1 + 2.0), 27.0 * s, 9.0 * s);
    }
    if let Some((q, _)) = hoop_at(show, t) {
        let c = screen(f.cam, q, 0.0);
        shadow(arr, c, 15.0, 5.0);
    }
}

/// The star of a crash, behind whoever is in it: a clap that has just shut on somebody.
pub(super) fn bang(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let c = Show::last(&show.claps, t, |c| c.t).filter(|c| t < c.t + 0.2 && c.out != Out::Miss)?;
    let u = t - c.t;
    let s = scale(f.cam, &f.fs[show.k]);
    let at = screen(f.cam, c.at, R + 0.1);
    let flat = matches!(c.out, Out::Coin | Out::Pancake);
    let big = if flat { 1.0 } else { 0.72 };
    let grow = 0.72 + 0.28 * ramp(0.0, 0.05, u);
    let mut l = Lay::round(at, 92.0 * s, 92.0 * s);
    let k = big * s;
    if u < 0.115 {
        let p = monkey::crash(at, 56.0 * k * grow, 34.0 * k * grow, 11, c.angle);
        l.part(|l| l.poly(&p, STAR));
    }
    let r = 62.0 * k * grow + 90.0 * k * u;
    monkey::rays(
        &mut l,
        at,
        r,
        r + 20.0 * k * (1.0 - u / 0.2),
        14,
        0.22 + c.angle,
        3.0,
        STAR,
    );
    Some(l)
}

/// The cymbal that rolls about: where it is, and how far it has rolled.
fn hoop_at(show: &Show, t: f64) -> Option<(W2, f64)> {
    let h = Show::last(&show.hoops, t, |h| h.leaves).filter(|h| t < h.back)?;
    let far = dmath::hypot(h.to[0] - h.from[0], h.to[1] - h.from[1]);
    let u = if t < h.there {
        ramp(h.leaves, h.there, t)
    } else {
        1.0 - ss(0.0, 1.0, ramp(h.there, h.back, t))
    };
    let at = [
        h.from[0] + (h.to[0] - h.from[0]) * u,
        h.from[1] + (h.to[1] - h.from[1]) * u,
    ];
    Some((at, far * u))
}

/// The hoop on this frame, and its place in the ring.
pub(super) fn hoop(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<(W2, Lay)> {
    let (q, rolled) = hoop_at(show, t)?;
    let h = Show::last(&show.hoops, t, |h| h.leaves)?;
    let w = way(dmath::atan2(h.to[1] - h.from[1], h.to[0] - h.from[0]));
    // it stands on its edge along its way
    let p = (-w.1, w.0);
    let deg = dmath::atan2(p.1, p.0).to_degrees();
    let s = scale(f.cam, &f.fs[show.k]);
    let r = 20.0;
    let ground = screen(f.cam, q, 0.0);
    let c = (ground.0, ground.1 - r * s * 0.86);
    let mut l = Lay::round(c, 46.0 * s, 46.0 * s);
    let b = monkey::board(c, s, 0.0);
    // what it leaves behind: two streaks
    let back = if t < h.there { -1.0 } else { 1.0 };
    monkey::part(&mut l, b, s, |g| {
        for (o, n) in [(-9.0, 34.0), (2.0, 40.0), (11.0, 30.0)] {
            let a = (
                w.0 * back * 14.0 + p.0 * o * 0.4,
                w.1 * back * 14.0 + p.1 * o * 0.4 + o * 0.6,
            );
            g.line(
                &[a, (a.0 + w.0 * back * (n - 14.0), a.1 + w.1 * back * (n - 14.0))],
                1.5,
                STAR,
            );
        }
    });
    let turn = rolled / R * 57.3 * w.0.signum();
    monkey::part(&mut l, b, s, |g: &mut Pen<'_>| {
        monkey::brass(g, (0.0, 0.0), 7.0 + 4.0 * p.1.abs(), r, deg);
        // a dark spot on its rim, so that it is seen to roll
        let a = turn.to_radians();
        let (e, i) = ((7.0 + 4.0 * p.1.abs()) * 0.72 * dmath::cos(a), r * 0.72 * dmath::sin(a));
        let (c, s) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
        g.oval(e * c - i * s, e * s + i * c, 2.4, 2.4, 0.0, monkey::BRASS[1]);
    });
    Some((q, l))
}

/// The marks in front of everything: a tok, a bat, a stamp, a slow clap's little puff.
pub(super) fn over(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<Lay> {
    let mut out = Vec::new();
    let me = &f.fs[show.k];
    let s = scale(f.cam, me);
    let c = screen(f.cam, me.p, R + me.lift);
    let mut burst = |at: P2, u: f64, len: f64, r: f64, n: usize| {
        let mut l = Lay::round(at, r + 30.0, r + 30.0);
        let k = 1.0 - u / len;
        monkey::rays(&mut l, at, r, r + 13.0 * k, n, 0.3, 2.5, WHITE);
        out.push(l);
    };
    for m in show.toks.iter().filter(|m| (0.0..0.16).contains(&(t - m.t))) {
        let u = t - m.t;
        burst((c.0, c.1 - monkey::HAT_TOP * s), u, 0.16, 26.0 + 90.0 * u, 8);
    }
    for m in show.bats.iter().filter(|m| (0.0..0.16).contains(&(t - m.t))) {
        let u = t - m.t;
        let w = way(m.n);
        burst(
            (c.0 + 34.0 * w.0 * s, c.1 - (monkey::HAT_TOP - 8.0) * s + 10.0 * w.1),
            u,
            0.16,
            14.0 + 120.0 * u,
            9,
        );
    }
    for m in show.stamps.iter().filter(|m| (0.0..0.2).contains(&(t - m.t))) {
        let u = t - m.t;
        let at = screen(f.cam, m.at, 0.0);
        let mut l = Lay::round(at, 80.0, 60.0);
        l.part(|l| {
            for i in 0..8 {
                let a = PI * (0.08 + 0.12 * f64::from(i));
                let r = 34.0 + 110.0 * u;
                let (x, y) = (at.0 + r * dmath::cos(a) * s, at.1 + 0.42 * r * dmath::sin(a) * s);
                l.disc((x, y), (5.0 - 20.0 * u).max(1.0) * s, WHITE);
            }
        });
        out.push(l);
    }
    out
}
