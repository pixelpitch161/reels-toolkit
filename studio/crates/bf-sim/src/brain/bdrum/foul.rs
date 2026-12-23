//! FOUL PLAY, the BASS DRUM's level 2 special: something touches it, ever so lightly, or nothing does. For half a beat
//! nothing happens. OW! It goes down, clutches its shin and rolls away across the ring, howling, all by itself. It lies
//! still, opens one eye: has anybody whistled? Somebody has: the referee, a mole with thick glasses, comes up out of the canvas beside
//! the ENEMY, holds up a card bigger than itself for a whole beat, and lets it topple: SLAP. The drum hops up, perfectly
//! fine. The first card is yellow, the second red and twice the size, and so on in turn.
//!
//! Only the card hurts. While it rolls the enemy is free and may well hit it, but half of what does is only acted.
//!
//! Events: `bdf_start` (x, z; 1 if something touched it; when it howls; when it lies still; the card: 0 yellow, 1 red); `bdf_whistle` (the mole's x, z; the
//! enemy's x, z; when the card goes up; when it slaps; the card); `bdf_slap` (x, z; the card; 1 if it hit); `bdf_end`. Hit: `card`.

use super::{Do, How, Leg, U2, act, done, free, fv, go, inside, iv, land, on_beat, take, ud};
use crate::brain::unit;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What a hit on it is worth while it acts (instead of [`super::FRAIL`]).
pub const GUARD: f64 = 0.65;
/// Beats from the touch: it howls; it lies still; the whistle; the card goes up; SLAP; it is up again; over.
pub const OW: f64 = 0.5;
pub const LIES: f64 = 3.75;
pub const WHISTLE: f64 = 4.0;
pub const UP: f64 = 4.75;
pub const SLAP: f64 = 6.0;
pub const FINE: f64 = 6.75;
pub const END: f64 = 7.5;
/// The most beats the referee waits for an enemy that nobody can take hold of.
const WAITS: f64 = 3.0;
/// The most beats that something may have hold of it before the whistle.
const KEPT: f64 = 9.0;
/// From the enemy to the mole.
pub const BESIDE: f64 = 1.55;
/// Damage: the yellow card, the red.
const DMG: [f64; 2] = [9.0 * super::TUNE, 15.0 * super::TUNE];

/// One under way.
#[derive(Clone, Copy, Debug)]
pub struct Foul {
    /// When it began (put off when the referee has to wait), and the card.
    t0: f64,
    red: bool,
    rolling: bool,
    lying: bool,
    /// The whistle has gone; the enemy is in hand.
    called: bool,
    waited: f64,
    /// Something has hold of it (nothing keeps it from howling, but it cannot roll), and for how long that has kept it so far.
    held: bool,
    kept: f64,
    slapped: bool,
    fine: bool,
}

/// It begins.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let me = f.balls[k].p;
    let touched = geom::norm(geom::sub(f.balls[1 - k].p, me)) < 1.7;
    let s = &mut f.brain.bdrum[k];
    let red = s.cards % 2 == 1;
    s.cards += 1;
    s.foul = Some(Foul {
        t0: t,
        red,
        rolling: false,
        lying: false,
        called: false,
        waited: 0.0,
        held: false,
        kept: 0.0,
        slapped: false,
        fine: false,
    });
    go(f, k, Leg::still(me, t));
    act(f, k, Do::Tap, t, t + OW * beat, U2);
    f.ev(
        "bdf_start",
        k as i64,
        vec![
            fv(me[0]),
            fv(me[1]),
            iv(i64::from(touched)),
            fv(t + OW * beat),
            fv(t + LIES * beat),
            iv(i64::from(red)),
        ],
    );
}

/// The way it rolls: away from the enemy, as far as the ring lets it, in two legs.
fn way(f: &Fight, k: usize) -> (V2, V2) {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let lim = f.rules.a - radius(f, k) - 0.05;
    let mut best = (f64::INFINITY, me, me);
    let spots: Vec<V2> = (0..25)
        .map(|i| {
            let (a, b) = (f64::from(i % 5) - 2.0, f64::from(i / 5) - 2.0);
            [a * 0.5 * lim, b * 0.5 * lim]
        })
        .collect();
    for &mid in &spots {
        for &end in &spots {
            let (l0, l1) = (geom::norm(geom::sub(mid, me)), geom::norm(geom::sub(end, mid)));
            if !(1.2..=3.2).contains(&l0) || !(1.2..=3.2).contains(&l1) {
                continue;
            }
            // clear of the enemy, far from it at the end, a wide bend, and not at the goal
            let near = |p: V2| (2.2 - geom::norm(geom::sub(p, foe))).max(0.0);
            let bend = geom::dot(unit(geom::sub(mid, me)), unit(geom::sub(end, mid)));
            let cost = 2.0 * near(mid)
                + 3.0 * near(end)
                + near(geom::scale(geom::add(me, mid), 0.5))
                + 0.35 * (5.0 - l0 - l1).abs()
                + 0.4 * (bend + 0.2).max(0.0)
                + 0.5 * (-end[0].min(end[1]) - 1.4).max(0.0)
                - 0.12 * geom::norm(geom::sub(end, foe));
            if cost < best.0 {
                best = (cost, mid, end);
            }
        }
    }
    (best.1, best.2)
}

/// Something has hold of it. Before the whistle it goes on howling there, and the rest waits; after it the card falls all the
/// same. Whether it goes on.
pub fn waits(f: &mut Fight, k: usize) -> bool {
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    let Some(s) = f.brain.bdrum[k].foul.as_mut() else {
        return false;
    };
    if s.called {
        if f.brain.bdrum[k].me.take().is_some() {
            f.balls[k].carried = false;
            f.ev("bd_off", k as i64, vec![iv(0)]);
        }
        step(f, k);
        return true;
    }
    if s.kept > KEPT * beat {
        return false;
    }
    s.t0 += dt;
    s.kept += dt;
    if !std::mem::replace(&mut s.held, true) {
        f.brain.bdrum[k].me = None;
        f.balls[k].carried = false;
        f.ev("bd_off", k as i64, vec![iv(0)]);
        let t = f.t;
        act(f, k, Do::Hurt, t, t + KEPT * beat, U2);
    }
    true
}

/// It is let go again: it rolls on from there.
fn goes_on(f: &mut Fight, k: usize, s: &Foul) {
    let (t, beat, me) = (f.t, f.rules.beat, f.balls[k].p);
    let lies = s.t0 + LIES * beat;
    if s.rolling && !s.lying {
        let (mid, _) = way(f, k);
        let half = s.t0 + 0.5 * (OW + LIES) * beat;
        let (to, t1) = if t < half { (mid, half) } else { (mid, lies) };
        go(f, k, Leg::floor(me, to, t, t1.max(t + 0.5 * beat), How::Even));
        act(f, k, Do::Hurt, t, lies, unit(geom::sub(to, me)));
    } else {
        go(f, k, Leg::still(me, t));
        let what = if s.lying { Do::Peek } else { Do::Tap };
        act(f, k, what, t, s.t0 + (FINE + WAITS) * beat, U2);
    }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut s) = f.brain.bdrum[k].foul else {
        return;
    };
    if std::mem::replace(&mut s.held, false) {
        goes_on(f, k, &s);
    }
    let (t, beat) = (f.t, f.rules.beat);
    let at = |b: f64| s.t0 + b * beat;
    let past = |b: f64| t + 1e-9 >= at(b);
    let me = f.balls[k].p;
    if !s.rolling && past(OW) {
        s.rolling = true;
        let (mid, _) = way(f, k);
        let half = 0.5 * (OW + LIES);
        let mut leg = Leg::floor(me, mid, at(OW), at(half), How::Even);
        leg.h = 0.5;
        go(f, k, leg);
        act(f, k, Do::Hurt, at(OW), at(LIES), unit(geom::sub(mid, me)));
    }
    if s.rolling && !s.lying && past(0.5 * (OW + LIES)) {
        let from = f.brain.bdrum[k].me.map_or(me, |p| p.leg.b);
        if f.brain.bdrum[k].me.is_some_and(|p| p.leg.t1 < at(LIES) - 1e-6) {
            let (_, end) = way(f, k);
            go(f, k, Leg::floor(from, end, t, at(LIES), How::Out));
        }
        if past(LIES) {
            s.lying = true;
            act(f, k, Do::Peek, t, at(FINE + WAITS), U2);
        }
    }
    if !s.called && past(WHISTLE) {
        if free(f, o) {
            s.called = true;
            // the enemy hops to where there is room for the referee beside it, on the side away from the drum
            let lim = f.rules.a - radius(f, o);
            let foe = f.balls[o].p;
            let hand = if geom::dot(geom::sub(foe, me), U2) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            let side = |hand: f64| {
                let spot = inside(foe, lim);
                let mole = geom::add(spot, ud(BESIDE * hand, 0.12));
                let over = (mole[0].abs().max(mole[1].abs()) - (f.rules.a - 0.45)).max(0.0);
                (over, hand)
            };
            let (over, hand) = {
                let (a, b) = (side(hand), side(-hand));
                if a.0 <= b.0 + 0.3 { a } else { b }
            };
            let spot = inside(geom::add(foe, ud(-1.5 * over * hand, 0.0)), lim);
            let mole = inside(geom::add(spot, ud(BESIDE * hand, 0.12)), f.rules.a - 0.4);
            let mut leg = Leg::floor(foe, spot, t, t + 0.4 * beat, How::Out);
            leg.h = 0.35;
            take(f, k, leg, true);
            f.ev(
                "bdf_whistle",
                k as i64,
                vec![
                    fv(mole[0]),
                    fv(mole[1]),
                    fv(spot[0]),
                    fv(spot[1]),
                    fv(at(UP)),
                    fv(at(SLAP)),
                    iv(i64::from(s.red)),
                ],
            );
        } else if s.waited < WAITS * beat {
            // nobody can be booked while something else has hold of them
            s.waited += f.rules.dt;
            s.t0 += f.rules.dt;
            f.brain.bdrum[k].foul = Some(s);
            return;
        } else {
            f.brain.bdrum[k].foul = None;
            f.brain.bdrum[k].cards -= 1;
            f.ev("bdf_end", k as i64, Vec::new());
            done(f, k);
            return;
        }
    }
    if s.called && !s.slapped && past(SLAP) {
        s.slapped = true;
        let foe = f.balls[o].p;
        f.brain.bdrum[k].foul = Some(s);
        let hit = land(f, k, DMG[usize::from(s.red)], "card", foe);
        f.ev(
            "bdf_slap",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), iv(i64::from(s.red)), iv(i64::from(hit))],
        );
    }
    if s.slapped && !s.fine && past(FINE) {
        s.fine = true;
        act(f, k, Do::Fine, t, at(END), U2);
    }
    if past(END) && s.slapped {
        f.brain.bdrum[k].foul = None;
        f.ev("bdf_end", k as i64, Vec::new());
        done(f, k);
        return;
    }
    f.brain.bdrum[k].foul = Some(s);
}
