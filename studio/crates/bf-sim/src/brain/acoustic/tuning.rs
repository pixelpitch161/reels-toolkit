//! JUST TUNING, the ACOUSTIC's level 2 special from its second form on (form 1's CAPO): he winds the enemy up.
//!
//! Beats: 0 he leaps to the enemy's side, 1 THOCK, a tuning peg in it, 2 SHARP (a needle), 3 FLAT (a pancake), 4 `OK`: he nods
//! and walks away, and the enemy tiptoes off behind his back; 5.5 he stops: one more; 6.5 he leaps back to the peg, 7 he
//! cranks, 8 PLING: it snaps, 9 the ropes. (Sharp first, then flat, then up to pitch: that is how a string is tuned.)
//!
//! Events: `agt_go` (from x, y, the spot x, y, when, which try), `agt_peg` (the enemy's x, y, his side of it on the picture, +1
//! the right, his x, y, 1 if it is in), `agt_crank` (0 SHARP, 1 FLAT, 2 OK, 3 the last one), `agt_more`, `agt_back` (from x, y, his side), `agt_pling` (from x, y, the way x, y, to
//! x, y, when it is there), `agt_end` (1 if it went all the way). Hits: `peg`, `sharp`, `flat`, `pling`.

use bf_core::dmath::{self, PI};

use super::super::Want;
use super::super::blocks::View;
use super::super::tells::{self, Shape};
use super::{
    U2, ang, bv, carry_me, daze, dirv, foe_lost, free, fv, go, gripped, inside, iv, lerp, lim_of, over, release,
    seized, set_down, slam, smooth, strike, sway, take, to_rope,
};
use crate::fight::Fight;
use crate::geom::{self, V2};

pub const THOCK: f64 = 1.0;
pub const SHARP: f64 = 2.0;
pub const FLAT: f64 = 3.0;
pub const OK: f64 = 4.0;
pub const WALK: f64 = 4.5;
pub const MORE: f64 = 5.5;
pub const BACK: f64 = 6.5;
pub const CRANK: f64 = 7.0;
pub const PLING: f64 = 8.0;
pub const ROPES: f64 = 9.0;

/// From the enemy's middle to his, along the peg.
pub const PEG: f64 = 2.15;
/// How near its middle must be to where he strikes, and how near it must be for him to start.
const REACH: f64 = 1.05;
const NEAR: f64 = 3.6;
/// The spot follows the enemy as far as this.
const LEASH: f64 = 0.7;

const DMG_PEG: f64 = 0.5;
const DMG_CRANK: f64 = 2.0;
const DMG_PLING: f64 = 7.0;

/// One tuning.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    t0: f64,
    from: V2,
    said: V2,
    spot: V2,
    tries: i64,
    /// On which side of it he comes down: said when he leaps, or he would jump across it in the air.
    side: f64,
    /// The peg is in: where the enemy is, and on which side of it he stands (+1: the right of the picture).
    peg: Option<(V2, f64)>,
    done: usize,
    back: Option<V2>,
    /// It flies: from, to, along.
    fly: Option<(V2, V2, V2)>,
}

/// On which beats it may start: the snap is on the bar's first or third.
pub(super) fn starts(kb: i64) -> bool {
    kb.rem_euclid(2) == 0
}

pub(super) fn fits(f: &Fight, k: usize) -> bool {
    geom::norm(geom::sub(f.balls[1 - k].p, f.balls[k].p)) < NEAR
}

pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = f.t;
    leap(f, k, t0, 0);
}

fn leap(f: &mut Fight, k: usize, t0: f64, tries: i64) {
    let from = f.balls[k].p;
    let o = 1 - k;
    let secs = THOCK * f.rules.beat;
    let spot = inside(
        geom::add(f.balls[o].p, super::super::lead(f, from, o, secs)),
        lim_of(f, o),
    );
    tells::publish(f, k, Shape::Circle { c: spot, r: 0.9 }, t0 + secs);
    f.ev(
        "agt_go",
        k as i64,
        vec![
            fv(from[0]),
            fv(from[1]),
            fv(spot[0]),
            fv(spot[1]),
            fv(t0 + secs),
            iv(tries),
        ],
    );
    f.brain.acoustic[k].tuning = Some(Tuning {
        t0,
        from,
        said: spot,
        spot,
        tries,
        side: places(spot, from, lim_of(f, o), lim_of(f, k)).1,
        peg: None,
        done: 0,
        back: None,
        fly: None,
    });
}

/// Where the two of them have room side by side with him on that side: the enemy as near to `p` as may be.
fn place(p: V2, side: f64, lim: f64, lim_me: f64) -> V2 {
    // (a pancake is wide: not over the ropes)
    let mut q = inside(p, (lim - 0.45).max(0.0));
    for _ in 0..2 {
        let him = geom::add(q, geom::scale(U2, side * PEG));
        q = geom::sub(q, geom::sub(him, inside(him, lim_me)));
        q = inside(q, (lim - 0.45).max(0.0));
    }
    q
}

/// The better of the two sides: the enemy as near to `p` as may be, and his side of it.
fn places(p: V2, me: V2, lim: f64, lim_me: f64) -> (V2, f64) {
    let mut best: Option<(f64, V2, f64)> = None;
    for side in [1.0, -1.0] {
        let q = place(p, side, lim, lim_me);
        let him = geom::add(q, geom::scale(U2, side * PEG));
        let cost = geom::norm(geom::sub(q, p)) + 0.25 * geom::norm(geom::sub(him, me));
        if best.is_none_or(|b| cost < b.0) {
            best = Some((cost, q, side));
        }
    }
    best.map_or((p, 1.0), |b| (b.1, b.2))
}

fn off(f: &mut Fight, k: usize, whole: bool) {
    let p = f.balls[1 - k].p;
    let way = geom::sub(p, f.balls[k].p);
    release(f, k, way, 0.0);
    set_down(f, k);
    f.brain.acoustic[k].tuning = None;
    f.ev("agt_end", k as i64, vec![bv(whole)]);
    over(f, k);
}

pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.acoustic[k].tuning else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat;
    if seized(f, k)
        || foe_lost(f, k)
        || (s.peg.is_some() && (gripped(f, o) || (f.balls[o].carried && f.brain.acoustic[k].foe.is_none())))
    {
        off(f, k, false);
        return;
    }
    let Some((p, side)) = s.peg else {
        // in the air, towards the enemy's side
        if b < 0.75 {
            let want = geom::sub(f.balls[o].p, s.said);
            let d = geom::norm(want);
            let want = geom::add(s.said, if d > LEASH { geom::scale(want, LEASH / d) } else { want });
            let to = geom::sub(want, s.spot);
            let (d, most) = (geom::norm(to), 5.0 * f.rules.dt);
            s.spot = if d > most {
                geom::add(s.spot, geom::scale(to, most / d))
            } else {
                want
            };
        }
        let side = s.side;
        let q = place(s.spot, side, lim_of(f, o), lim_of(f, k));
        let to = geom::add(q, geom::scale(U2, side * PEG));
        let u = (b / THOCK).clamp(0.0, 1.0);
        carry_me(f, k, lerp(s.from, to, smooth(u)), 0.9 * dmath::sin(PI * u));
        f.brain.acoustic[k].tuning = Some(s);
        if b + 1e-9 < THOCK {
            return;
        }
        let foe = f.balls[o].p;
        let hit = geom::norm(geom::sub(foe, s.spot)) < REACH && free(f, o) && strike(f, k, DMG_PEG, "peg", foe, 0);
        let me = f.balls[k].p;
        f.ev(
            "agt_peg",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(side), fv(me[0]), fv(me[1]), bv(hit)],
        );
        if hit {
            s.peg = Some((q, side));
            s.from = foe;
            take(f, k, foe, 0.0);
            f.brain.acoustic[k].tuning = Some(s);
        } else if s.tries == 0 && !f.balls[o].carried {
            let t0 = s.t0 + THOCK * beat;
            leap(f, k, t0, 1);
        } else {
            f.brain.acoustic[k].next[0] = t + 8.0 * beat;
            off(f, k, false);
        }
        return;
    };
    let cranks = [SHARP, FLAT, OK, CRANK];
    if let Some(&at) = cranks.get(s.done)
        && b + 1e-9 >= at
    {
        f.ev("agt_crank", k as i64, vec![iv(s.done as i64)]);
        let foe = f.balls[o].p;
        match s.done {
            0 | 1 => {
                let much = sway(f);
                strike(f, k, DMG_CRANK * much, ["sharp", "flat"][s.done], foe, 0);
            }
            2 => {
                // in tune: off it goes on its toes, and he turns his back
                release(f, k, geom::scale(U2, -side), 0.0);
                set_down(f, k);
            }
            _ => daze(f, k, 0.5),
        }
        s.done += 1;
    }
    if b < OK {
        // (it is up to `REACH` away from where he came down: he stands, and the peg pulls it to him)
        let u = smooth((b - THOCK) / 0.3);
        take(f, k, lerp(s.from, p, u), 0.0);
        carry_me(f, k, geom::add(p, geom::scale(U2, side * PEG)), 0.0);
    } else if b + 1e-9 >= MORE && b < BACK && s.back.is_none() && s.done == 3 {
        s.back = Some(f.balls[k].p);
        f.ev("agt_more", k as i64, Vec::<bf_core::event::Value>::new());
    } else if (BACK..CRANK).contains(&b) {
        // back to the peg, wherever it has got to
        if f.brain.acoustic[k].foe.is_none() {
            let me = f.balls[k].p;
            let foe = f.balls[o].p;
            let (q, side) = places(foe, me, lim_of(f, o), lim_of(f, k));
            s.back = Some(me);
            s.from = foe;
            s.peg = Some((q, side));
            take(f, k, foe, 0.0);
            f.ev("agt_back", k as i64, vec![fv(me[0]), fv(me[1]), fv(side)]);
        }
        let (q, side) = s.peg.unwrap_or((p, side));
        let u = (b - BACK) / (CRANK - BACK);
        take(f, k, lerp(s.from, q, smooth(u)), 0.0);
        let to = geom::add(q, geom::scale(U2, side * PEG));
        let from = s.back.unwrap_or(to);
        carry_me(f, k, lerp(from, to, smooth(u)), 0.5 * dmath::sin(PI * u));
    } else if b >= CRANK && s.fly.is_none() {
        take(f, k, p, 0.0);
        carry_me(f, k, geom::add(p, geom::scale(U2, side * PEG)), 0.0);
        if b + 1e-9 >= PLING {
            // away from him, where there is a way to fly
            let lim = lim_of(f, o);
            let a0 = ang(geom::scale(U2, -side));
            let mut best = (f64::NEG_INFINITY, [0.0, 0.0]);
            for i in -3..=3 {
                let u = dirv(a0 + 0.22 * f64::from(i));
                let score = to_rope(p, u, lim).min(2.6) + f.rng.uniform(0.0, 0.6);
                if score > best.0 {
                    best = (score, u);
                }
            }
            let u = best.1;
            let to = geom::add(p, geom::scale(u, to_rope(p, u, lim)));
            let much = sway(f);
            strike(f, k, DMG_PLING * much, "pling", p, 0);
            f.ev(
                "agt_pling",
                k as i64,
                vec![
                    fv(p[0]),
                    fv(p[1]),
                    fv(u[0]),
                    fv(u[1]),
                    fv(to[0]),
                    fv(to[1]),
                    fv(s.t0 + ROPES * beat),
                ],
            );
            s.fly = Some((p, inside(to, lim), u));
        }
    }
    if let Some((from, to, u)) = s.fly {
        let q = ((b - PLING) / (ROPES - PLING)).clamp(0.0, 1.0);
        let at = lerp(from, to, q * (1.3 - 0.3 * q));
        take(f, k, at, 0.8 * dmath::sin(PI * q));
        let me = geom::add(from, geom::scale(U2, side * PEG));
        carry_me(f, k, inside(me, lim_of(f, k)), 0.0);
        if b + 1e-9 >= ROPES {
            slam(f, k, to, u, 1.0);
            f.brain.acoustic[k].tuning = Some(s);
            off(f, k, true);
            return;
        }
    }
    f.brain.acoustic[k].tuning = Some(s);
}

/// He walks away, his back to it.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let s = f.brain.acoustic[k].tuning?;
    let b = (f.t - s.t0) / f.rules.beat;
    let (_, side) = s.peg?;
    let to = geom::add(v.me, geom::scale(U2, side));
    let mut w = go(v, to, 0.5);
    if !(WALK..MORE).contains(&b) {
        w.pace = 0.0;
    }
    Some(w)
}

/// What an enemy with a peg in its side wants while he looks the other way: to get out of here, on tiptoe.
pub(super) fn sneak(f: &Fight, k: usize, v: &View) -> Option<Want> {
    let s = f.brain.acoustic[k].tuning?;
    s.peg?;
    let b = (f.t - s.t0) / f.rules.beat;
    if !(OK..BACK).contains(&b) {
        return None;
    }
    let away = super::unit(geom::sub(v.me, v.foe));
    let mut w = go(v, geom::add(v.me, geom::scale(away, 2.0)), 0.42);
    // (it freezes when he stops)
    if b >= MORE {
        w.pace = 0.0;
        w.accel = 60.0;
    }
    Some(w)
}
