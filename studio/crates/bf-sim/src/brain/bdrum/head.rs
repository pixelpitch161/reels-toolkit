//! DRUM HEAD, the BASS DRUM's level 3 special: it chips the enemy straight up out of the top of the picture. Then it waits. A shadow
//! appears on the floor and grows; it strolls over and stands beside it, taps its boot, tok, tok. One step to the side, it
//! looks up: BOOM, with its drum head, so hard that the enemy does not fly anywhere in the ring at all but at the one who is
//! watching: SPLAT, flat on the inside of the screen. It sticks there for a beat, slides down, and drops back into the ring.
//!
//! Events: `bdh_start` (its place x, z; the enemy's x, z; when it chips); `bdh_chip` (x, z; where they will come down x, z; when);
//! `bdh_tok` (which); `bdh_boom` (x, z; when they are on the glass; when they begin to slide; when they drop; where they land x, z; when); `bdh_splat`;
//! `bdh_land` (x, z); `bdh_end`. Hits: `chip`, `header`, `splat`, `drop`.

use super::{BASE_Z, Do, How, Leg, act, done, fv, go, inside, iv, land, land_light, on_beat, release, take, ud};
use crate::brain::unit;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// How near the enemy must be for it to begin.
const NEAR: f64 = 3.6;
/// Beats: the chip; it is under way to the shadow; there; its two toks; under them; BOOM; SPLAT; they slide; drop; land; over.
pub const CHIP: f64 = 1.0;
pub const STROLL: f64 = 1.5;
pub const THERE: f64 = 3.0;
pub const TOK: [f64; 2] = [3.0, 3.5];
pub const UNDER: f64 = 4.25;
pub const BOOM: f64 = 5.0;
pub const SPLAT: f64 = 5.75;
pub const SLIDE: f64 = 6.75;
pub const DROP: f64 = 7.5;
pub const LAND: f64 = 8.0;
pub const END: f64 = 8.5;
/// How high they are out of the picture, and from the shadow to where it waits.
pub const HIGH: f64 = 22.0;
const WAITS_AT: f64 = 1.35;
/// Damage.
const DMG_CHIP: f64 = 2.5 * super::TUNE;
const DMG_BOOM: f64 = 8.0 * super::TUNE;
const DMG_SPLAT: f64 = 5.0 * super::TUNE;
const DMG_DROP: f64 = 3.0 * super::TUNE;

/// One under way.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    t0: f64,
    /// Where they come down, and where they land in the end.
    under: V2,
    lands: V2,
    /// How many of its parts have begun ([`PARTS`]).
    done: usize,
}

/// When its parts begin, in beats.
const PARTS: [f64; 10] = [
    CHIP, STROLL, TOK[0], TOK[1], UNDER, BOOM, SPLAT, DROP, LAND, END,
];

/// Whether the enemy is near enough for it to begin.
pub fn near(f: &Fight, k: usize) -> bool {
    geom::norm(geom::sub(f.balls[1 - k].p, f.balls[k].p)) <= NEAR
}

/// It begins: it steps up to them.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat, o) = (on_beat(f, k), f.rules.beat, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, k);
    // beside them on the screen, on the side it is on
    let hand = if geom::dot(geom::sub(me, foe), super::U2) >= 0.0 { 1.0 } else { -1.0 };
    let place = [hand, -hand]
        .map(|h| inside(geom::add(foe, ud(1.55 * h, 0.25)), lim))
        .into_iter()
        .find(|p| geom::norm(geom::sub(*p, foe)) > 1.3)
        .unwrap_or(me);
    // they come down in the middle of the ring, clear of the goal and of where it stands now
    let under = [ud(-0.9, 0.35), ud(0.9, 0.35), ud(0.0, 0.7)]
        .into_iter()
        .max_by(|a, b| {
            let far = |q: &V2| {
                let d = geom::norm(geom::sub(*q, place));
                -(d - 2.4).abs()
            };
            far(a).total_cmp(&far(b))
        })
        .unwrap_or([0.0, 0.0]);
    let lands = ud(-0.8 * geom::dot(under, super::U2).signum(), 1.3);
    f.brain.bdrum[k].head = Some(Head {
        t0: t,
        under,
        lands,
        done: 0,
    });
    take(f, k, Leg::still(foe, t), true);
    go(f, k, Leg::floor(me, place, t, t + 0.8 * beat, How::Ease));
    act(f, k, Do::Trap, t, t + CHIP * beat, unit(geom::sub(foe, place)));
    f.ev(
        "bdh_start",
        k as i64,
        vec![
            fv(place[0]),
            fv(place[1]),
            fv(foe[0]),
            fv(foe[1]),
            fv(t + CHIP * beat),
        ],
    );
}

/// Its step: each part begins on its beat.
pub fn step(f: &mut Fight, k: usize) {
    let Some(s) = f.brain.bdrum[k].head else {
        return;
    };
    let beat = f.rules.beat;
    let at = |b: f64| s.t0 + b * beat;
    if s.done >= PARTS.len() || f.t + 1e-9 < at(PARTS[s.done]) {
        return;
    }
    if let Some(q) = f.brain.bdrum[k].head.as_mut() {
        q.done += 1;
    }
    let (t, o) = (f.t, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, k);
    match s.done {
        0 => {
            // straight up and out
            act(f, k, Do::Kick, t, at(STROLL), unit(geom::sub(foe, me)));
            let mut leg = Leg::floor(foe, s.under, t, t + 1.4 * beat, How::Even);
            leg.z1 = HIGH;
            take(f, k, leg, true);
            f.ev(
                "bdh_chip",
                k as i64,
                vec![
                    fv(foe[0]),
                    fv(foe[1]),
                    fv(s.under[0]),
                    fv(s.under[1]),
                    fv(at(BOOM)),
                ],
            );
            land_light(f, k, DMG_CHIP, "chip", foe);
        }
        1 => {
            // to beside the shadow, on the side it comes from, in no hurry
            let side = if geom::dot(geom::sub(me, s.under), super::U2) >= 0.0 { 1.0 } else { -1.0 };
            let to = inside(geom::add(s.under, ud(WAITS_AT * side, 0.1)), lim);
            act(f, k, Do::Stroll, t, at(THERE), unit(geom::sub(to, me)));
            go(f, k, Leg::floor(me, to, t, at(THERE), How::Even));
        }
        i @ (2 | 3) => {
            if i == 2 {
                act(f, k, Do::Tap, t, at(UNDER), unit(geom::sub(s.under, me)));
                // they come down again
                let mut leg = Leg::floor(s.under, s.under, at(UNDER), at(BOOM), How::Even);
                (leg.z0, leg.z1) = (HIGH, BASE_Z);
                take(f, k, leg, true);
            }
            f.ev("bdh_tok", k as i64, vec![iv(i as i64 - 2)]);
        }
        4 => {
            act(f, k, Do::Header, t, at(SPLAT), super::D2);
            go(f, k, Leg::floor(me, s.under, t, t + 0.35 * beat, How::Ease));
        }
        5 => {
            f.ev(
                "bdh_boom",
                k as i64,
                vec![
                    fv(s.under[0]),
                    fv(s.under[1]),
                    fv(at(SPLAT)),
                    fv(at(SLIDE)),
                    fv(at(DROP)),
                    fv(s.lands[0]),
                    fv(s.lands[1]),
                    fv(at(LAND)),
                ],
            );
            // (the picture draws them on their way to the glass, on it and off it; for the fight they are above where they land)
            let mut leg = Leg::floor(s.under, s.lands, t, at(SPLAT), How::Even);
            (leg.z0, leg.z1) = (BASE_Z, HIGH);
            take(f, k, leg, true);
            land_light(f, k, DMG_BOOM, "header", s.under);
        }
        6 => {
            f.ev("bdh_splat", k as i64, Vec::new());
            // nobody has seen anything
            act(f, k, Do::Stroll, t, at(END), super::D2);
            land_light(f, k, DMG_SPLAT, "splat", s.lands);
        }
        7 => {
            // down off the glass
            let mut leg = Leg::floor(s.lands, s.lands, t, at(LAND), How::Even);
            leg.z0 = 3.2;
            take(f, k, leg, true);
        }
        8 => {
            f.ev("bdh_land", k as i64, vec![fv(s.lands[0]), fv(s.lands[1])]);
            take(f, k, Leg::still(s.lands, t), true);
            land(f, k, DMG_DROP, "drop", s.lands);
        }
        _ => {
            f.brain.bdrum[k].head = None;
            f.ev("bdh_end", k as i64, Vec::new());
            release(f, k, ud(0.0, -1.0), 0.0);
            done(f, k);
        }
    }
}
