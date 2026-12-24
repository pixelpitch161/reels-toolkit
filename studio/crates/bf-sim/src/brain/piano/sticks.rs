//! CHOPSTICKS (level 2, form 1's SUSTAIN): it jumps up, a white and a black key fly out of its other row and grow under its
//! feet, and it comes down on two giant chopsticks. On those it walks the ring after the enemy, like on stilts, to the waltz
//! everybody can play with two fingers, two taps to a beat; and the gap between its feet is the gap between its two notes:
//!
//! - F+G, six taps: right beside each other, they grip. Up with the enemy between them, and dunked twice;
//! - E+G, six: a little wider, and it slips through;
//! - D+B, six: wide, they peck left and right of it;
//! - C+C, four: a full split; and on the last beat they clap, and one of them kicks the enemy into the ropes. It hops off.
//!
//! Events: `pnc_start` (the row the keys come from); `pnc_at` 30 a second (where the sticks' tips are: their middle x, y, how
//! far apart, how high); `pnc_tap` (which, the lower and the upper note in A minor's white keys (MIDI)); `pnc_grip` (x, y);
//! `pnc_dunk` (x, y, which); `pnc_slip` (x, y); `pnc_clap` (x, y, 1 when somebody is between them); `pnc_flick` (x, y, the
//! way x, y); `pnc_off` (x, y, where it comes down x, y, when): it lets go of them; `pnc_end` (1 when they ever got hold of
//! somebody). Hits: `dunk`, `slip`, `peck`, `clap`.

use super::{
    Does, End, Is, Leg, TUNE, X, Z, between, clamp, dist, done, free, fv, give_back, go, guess, iv, land_light, now,
    over, release, roll, smooth, spares, take, to_ropes, unfold, when,
};
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats it takes, and beats the enemy is in its hands.
pub(super) const LONG: i64 = 16;
pub(super) const HELD: f64 = 5.0;

/// The top of its jump, the first tap, the end of the taps (the clap), the flick, and how long it takes to hop off.
const TOP: f64 = 0.95;
const TAPS: f64 = 2.0;
const CLAP: f64 = 13.0;
const FLICK: f64 = 14.0;
const OFF: f64 = 1.3;
/// How high it stands on them, how much higher it jumps to get there, and how far behind the tips it is (they lean).
const TALL: f64 = 3.2;
const JUMP: f64 = 0.9;
const LEAN: f64 = 0.9;
/// The two notes of the four parts.
const NOTES: [(i64, i64); 4] = [(65, 67), (64, 67), (62, 71), (60, 72)];
/// How far apart the tips are in each part, and open, and shut on somebody (units).
const GAPS: [f64; 4] = [1.45, 1.9, 2.6, 3.3];
const OPEN: f64 = 2.5;
/// How near the middle of the tips somebody must be to be gripped.
const NEAR: f64 = 1.0;
/// How high the enemy is lifted between them.
const HIGH: f64 = 1.7;
/// The tips' pace after the enemy: before the grip, while they peck.
const HUNT: f64 = 6.0;
const FOLLOW: f64 = 3.4;

const DMG_DUNK: f64 = 1.5 * TUNE;
const DMG_SLIP: f64 = 1.2 * TUNE;
const DMG_PECK: f64 = 0.35 * TUNE;
const DMG_CLAP: f64 = 2.5 * TUNE;
const DMG_FLICK: f64 = 2.0 * TUNE;

/// CHOPSTICKS under way.
#[derive(Clone, Debug)]
pub struct Sticks {
    x0: f64,
    /// The middle of the tips, how far apart they are, how high; and how high the enemy is between them.
    mid: V2,
    gap: f64,
    up: f64,
    lift: f64,
    taps: usize,
    /// The beat (from its start) of the grip, the dunks so far, whether it has slipped.
    grip: Option<f64>,
    dunks: usize,
    slipped: bool,
    ever: bool,
    clapped: bool,
    pinched: bool,
    flicked: bool,
    /// Since which beat it hops off them, from where, to where, and from how high.
    off: Option<(f64, V2, V2, f64)>,
    dice: f64,
    t_at: f64,
}

pub(super) fn start(f: &mut Fight, k: usize) {
    let x0 = now(f, k).round();
    let foe = f.balls[1 - k].p;
    let row = f.brain.piano[k].row;
    unfold(f, k, row);
    unfold(f, k, 1 - row);
    let dice = roll(f);
    let s = &mut f.brain.piano[k];
    s.times[0] += 1;
    s.sticks = Some(Sticks {
        x0,
        mid: between(foe, [0.0; 2], 0.3),
        gap: OPEN,
        up: JUMP,
        lift: 0.0,
        taps: 0,
        grip: None,
        dunks: 0,
        slipped: false,
        ever: false,
        clapped: false,
        pinched: false,
        flicked: false,
        off: None,
        dice,
        t_at: 0.0,
    });
    f.ev("pnc_start", k as i64, vec![iv(1 - row as i64)]);
}

/// Moves `x` toward `to` by at most `by`.
fn ease(x: f64, to: f64, by: f64) -> f64 {
    x + clamp(to - x, -by, by)
}

fn end(f: &mut Fight, k: usize, s: &Sticks, x: f64) {
    if f.brain.piano[k].foe_is == Is::Pinched {
        release(f, k, X, 0.0);
    }
    f.brain.piano[k].sticks = None;
    f.ev("pnc_end", k as i64, vec![iv(i64::from(s.ever))]);
    done(f, k, x);
    if !s.ever {
        give_back(f, k, 0);
    }
}

pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut s) = f.brain.piano[k].sticks.take() else {
        return;
    };
    let x = now(f, k) - s.x0;
    let o = 1 - k;
    if super::snatched(f, k) {
        // something has it: the sticks fall
        let to = s.x0 + x;
        end(f, k, &s, to + 1.0);
        return;
    }
    if f.brain.piano[k].foe_is != Is::Pinched && s.grip.is_some() && !s.slipped {
        // something else has taken them out of the sticks
        s.slipped = true;
    }
    // it is on its sticks: nothing on the floor is in its way
    f.brain.piano[k].does = Does::Sticks;
    f.balls[k].carried = true;
    f.balls[k].boost = 0.0;
    if s.off.is_none() && (over(f) || x >= LONG as f64 - OFF) {
        hop_off(f, k, &mut s, x);
    }
    if let Some((from, a, b, high)) = s.off {
        let u = clamp((x - from) / (OFF - 0.05), 0.0, 1.0);
        go(f, k, between(a, b, smooth(u)), 26.0, dt);
        f.brain.piano[k].up = high * (1.0 - u) + 1.1 * 4.0 * u * (1.0 - u);
        if x + 1e-6 >= from + OFF {
            let to = s.x0 + LONG as f64;
            end(f, k, &s, to);
            return;
        }
        f.brain.piano[k].sticks = Some(s);
        return;
    }
    while s.taps < 22 && x + 1e-6 >= TAPS + s.taps as f64 * 0.5 {
        tap(f, k, &mut s);
    }
    let foe = f.balls[o].p;
    if x < TAPS {
        // up it jumps, and comes down on them over the enemy
        let to = guess(f, o, 0.15);
        let d = dist(s.mid, to);
        if x < TAPS - 0.2 && d > 1e-6 {
            s.mid = between(s.mid, to, (HUNT * dt / d).min(1.0));
        }
        let u = clamp((x - TOP) / (TAPS - TOP), 0.0, 1.0);
        s.up = JUMP * (1.0 - u * u);
        s.gap = OPEN;
    } else if let Some(g) = s.grip.filter(|_| !s.slipped) {
        carry(f, k, &mut s, x, g);
    } else if x < CLAP {
        let part = ((x - TAPS) / 3.0).floor().clamp(0.0, 3.0) as usize;
        let to = guess(f, o, 0.1);
        let d = dist(s.mid, to);
        if x < CLAP - 0.3 && d > 1e-6 {
            // (until it has gripped them it is as fast as it can)
            let pace = if part == 0 { HUNT } else { FOLLOW };
            s.mid = between(s.mid, to, (pace * dt / d).min(1.0));
        }
        s.gap = ease(s.gap, GAPS[part].max(1.7), 9.0 * dt);
        // it hops from tap to tap, and the last time as high as it can
        let tap = (x * 2.0).rem_euclid(1.0);
        let last = clamp((x - (CLAP - 1.0)) / 1.0, 0.0, 1.0);
        s.up = if x > CLAP - 1.0 {
            0.8 * 4.0 * last * (1.0 - last)
        } else {
            0.16 * 4.0 * tap * (1.0 - tap)
        };
    } else if !s.clapped {
        clap(f, k, &mut s, foe);
    } else if s.pinched && !s.flicked {
        s.gap = GAPS[0];
        // it winds up
        s.lift = 0.7 * smooth((x - CLAP) / (FLICK - CLAP));
        hang(f, k, s.mid, s.lift);
        if x + 1e-6 >= FLICK {
            flick(f, k, &mut s);
        }
    } else {
        s.up = 0.0;
        s.gap = ease(s.gap, GAPS[1], 6.0 * dt);
    }
    // its body: over the tips, a little behind them
    let to = geom::sub(s.mid, geom::scale(Z, LEAN));
    if x < TAPS {
        go(f, k, to, HUNT + 4.0, dt);
        let u = clamp((x - 0.12) / (TOP - 0.12), 0.0, 1.0);
        let up = tall(s.mid) + s.up;
        f.brain.piano[k].up = if x < TOP { up * u * (2.0 - u) } else { up };
    } else {
        go(f, k, to, HUNT + 2.0, dt);
        f.brain.piano[k].up = tall(s.mid) + s.up;
    }
    if f.t >= s.t_at {
        s.t_at = f.t + 1.0 / 30.0 - 1e-9;
        f.ev(
            "pnc_at",
            k as i64,
            vec![fv(s.mid[0]), fv(s.mid[1]), fv(s.gap), fv(s.up)],
        );
    }
    f.brain.piano[k].sticks = Some(s);
}

/// How high it stands with the tips round `p` (less near the top corner, or its head would be out of the picture).
fn tall(p: V2) -> f64 {
    TALL - 0.42 * clamp(-geom::dot(p, Z) - 0.3, 0.0, 3.0)
}

/// It lets go of the sticks and comes down beside them, away from the enemy.
fn hop_off(f: &mut Fight, k: usize, s: &mut Sticks, x: f64) {
    if f.brain.piano[k].foe_is == Is::Pinched {
        release(f, k, X, 0.0);
    }
    let lim = f.rules.a - radius(f, k);
    let (me, foe) = (f.balls[k].p, guess(f, 1 - k, 0.4));
    let mut to = me;
    for i in 0..8 {
        let u = std::f64::consts::FRAC_PI_4 * f64::from(i);
        let p = geom::add(me, [1.6 * bf_core::dmath::cos(u), 1.6 * bf_core::dmath::sin(u)]);
        let p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
        if dist(p, foe) > dist(to, foe) + 0.05 {
            to = p;
        }
    }
    s.off = Some((x, me, to, f.brain.piano[k].up));
    let t1 = f.t + OFF * f.rules.beat;
    f.ev(
        "pnc_off",
        k as i64,
        vec![fv(s.mid[0]), fv(s.mid[1]), fv(to[0]), fv(to[1]), fv(t1)],
    );
}

/// One tap of its feet, and what the sticks do on it.
fn tap(f: &mut Fight, k: usize, s: &mut Sticks) {
    let i = s.taps;
    s.taps += 1;
    if over(f) {
        return;
    }
    let part = (i / 6).min(3);
    let (lo, hi) = NOTES[part];
    f.ev("pnc_tap", k as i64, vec![iv(i as i64), iv(lo), iv(hi)]);
    let o = 1 - k;
    let foe = f.balls[o].p;
    let near = dist(s.mid, foe) <= NEAR;
    if part == 0 && s.grip.is_none() && i.is_multiple_of(2) {
        if near && free(f, o) && f.brain.piano[k].foe.is_none() {
            s.grip = Some(TAPS + i as f64 * 0.5);
            s.ever = true;
            let leg = Leg {
                a: foe,
                b: s.mid,
                t0: f.t,
                t1: f.t + 0.2 * f.rules.beat,
                z0: 0.0,
                z1: 0.0,
                h: 0.0,
            };
            take(f, k, leg, true, Is::Pinched, End::Stay);
            f.ev("pnc_grip", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
        return;
    }
    let pecks = (part == 2 || part == 1 && i.is_multiple_of(2)) && (s.slipped || s.grip.is_none());
    if pecks && f.brain.piano[k].foe.is_none() && dist(s.mid, foe) <= 0.5 * GAPS[part] + 0.6 {
        // (nobody goes down in the middle of the waltz: that is for the clap)
        let dmg = (DMG_PECK * s.dice).min(spares(f, k));
        if dmg > 0.0 {
            f.damage(k, o, dmg, "peck", foe, i as i64);
        }
    }
}

/// They hold the enemy: up, two dunks, and it slips through.
fn carry(f: &mut Fight, k: usize, s: &mut Sticks, x: f64, g: f64) {
    // (it squeezes, and out they pop at the top) the beats of the dunks; gripped late, there is only one
    let late = g > TAPS + 0.5;
    let dunks: &[f64] = if late { &[TAPS + 2.5] } else { &[TAPS + 1.5, TAPS + 2.5] };
    let slip = TAPS + 3.75;
    let p = s.mid;
    s.up = 0.0;
    s.gap = ease(s.gap, if x < TAPS + 3.0 { GAPS[0] } else { GAPS[1] }, 9.0 * f.rules.dt);
    // up and down again: each beat before a dunk a lift, and fast down
    let from = if s.dunks == 0 { g } else { dunks[s.dunks - 1] };
    if let Some(&at) = dunks.get(s.dunks) {
        let u = clamp((x - from) / (at - from).max(1e-6), 0.0, 1.0);
        let high = if s.dunks == 0 { HIGH } else { 0.75 * HIGH };
        s.lift = if u < 0.72 {
            high * smooth(u / 0.62)
        } else {
            high * (1.0 - ((u - 0.72) / 0.28) * ((u - 0.72) / 0.28))
        };
        hang(f, k, p, s.lift);
        if x + 1e-6 >= at {
            s.dunks += 1;
            s.lift = 0.0;
            f.ev("pnc_dunk", k as i64, vec![fv(p[0]), fv(p[1]), iv(s.dunks as i64)]);
            land_light(f, k, DMG_DUNK * s.dice, "dunk", p, s.dunks as i64);
        }
        return;
    }
    // up once more, and out it slips
    let u = clamp((x - from) / (slip - from).max(1e-6), 0.0, 1.0);
    s.lift = HIGH * smooth(u);
    hang(f, k, p, s.lift);
    if x + 1e-6 >= slip {
        s.slipped = true;
        f.ev("pnc_slip", k as i64, vec![fv(p[0]), fv(p[1])]);
        land_light(f, k, DMG_SLIP * s.dice, "slip", p, 0);
        let leg = Leg {
            a: p,
            b: p,
            t0: f.t,
            t1: f.t + 0.5 * f.rules.beat,
            z0: s.lift,
            z1: 0.0,
            h: 0.0,
        };
        take(f, k, leg, false, Is::Flies, End::Off);
    }
}

/// The enemy hangs at `p`, `up` high, for this step.
fn hang(f: &mut Fight, k: usize, p: V2, up: f64) {
    let t = f.t;
    if let Some(pin) = &mut f.brain.piano[k].foe {
        let a = if pin.leg.t1 > t { pin.leg.at(t) } else { p };
        if pin.leg.t1 <= t {
            pin.leg = Leg {
                a,
                b: p,
                t0: t,
                t1: t,
                z0: up,
                z1: up,
                h: 0.0,
            };
        } else {
            pin.leg.z0 = up;
            pin.leg.z1 = up;
        }
    }
}

/// The last beat: they clap together where the enemy stood.
fn clap(f: &mut Fight, k: usize, s: &mut Sticks, foe: V2) {
    let o = 1 - k;
    s.clapped = true;
    s.gap = GAPS[0];
    s.up = 0.0;
    let near = f.brain.piano[k].foe.is_none() && dist(s.mid, foe) <= 1.35 && !over(f);
    f.ev(
        "pnc_clap",
        k as i64,
        vec![fv(s.mid[0]), fv(s.mid[1]), iv(i64::from(near))],
    );
    if !near {
        return;
    }
    let able = free(f, o);
    let dmg = DMG_CLAP * s.dice;
    let hit = if able {
        land_light(f, k, dmg, "clap", foe, 0)
    } else {
        f.damage(k, o, dmg, "clap", foe, 0)
    };
    if !able || !hit {
        return;
    }
    s.pinched = true;
    s.ever = true;
    let leg = Leg {
        a: foe,
        b: s.mid,
        t0: f.t,
        t1: f.t + 0.15 * f.rules.beat,
        z0: 0.0,
        z1: 0.0,
        h: 0.0,
    };
    take(f, k, leg, true, Is::Pinched, End::Stay);
    // (they see it coming)
    let t1 = when(f, k, s.x0 + FLICK);
    tells::publish(f, k, Shape::Circle { c: s.mid, r: 0.5 }, t1);
}

/// And off into the ropes, the longer way.
fn flick(f: &mut Fight, k: usize, s: &mut Sticks) {
    let o = 1 - k;
    s.flicked = true;
    if f.brain.piano[k].foe_is != Is::Pinched {
        return;
    }
    let p = f.balls[o].p;
    // to the one side or the other, a little up or down: wherever it is the farthest
    let mut best = (X, p, -1.0);
    for (side, z) in [
        (1.0, 0.35),
        (-1.0, 0.35),
        (1.0, -0.35),
        (-1.0, -0.35),
        (1.0, -0.8),
        (-1.0, -0.8),
    ] {
        let u = super::unit(geom::add(geom::scale(X, side), geom::scale(Z, z)));
        let (b, far) = to_ropes(f, o, p, u);
        if far > best.2 + 0.05 {
            best = (u, b, far);
        }
    }
    let (u, b, far) = best;
    f.ev("pnc_flick", k as i64, vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1])]);
    let z0 = s.lift;
    let leg = Leg {
        a: p,
        b,
        t0: f.t,
        t1: f.t + clamp(far / 7.5, 0.3, 0.6),
        z0,
        z1: 0.0,
        h: 1.0,
    };
    take(f, k, leg, false, Is::Flies, End::Ropes(DMG_FLICK * s.dice));
}
