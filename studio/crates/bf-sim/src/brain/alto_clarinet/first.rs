//! ALTO CLARINET's low special, FIRST CHAIR: the best chair in the band, a folding chair as big as the ring. Its shadow
//! falls over the enemy, it lands under it leg by leg and scoops it up, and SNAP, it folds up on it. ALTO!: with the
//! SNAP the whole band stops, and in the silence the little clarinet sits down on top and plays its solo, five notes all
//! alone, while the enemy, bulging out of both sides, kicks dents into the steel. On the last one the chair springs open
//! (BOIOING), the band is back, and the enemy hits the glass of the phone, slides down it, and drops.
//!
//! It waits up to [`super::DUE`] beats for the enemy to be on its feet. If nothing can take hold of it even then, the
//! chair comes down where it is and that is all (one hit). While it runs the enemy is held and dazed, and the clarinet
//! sits on the chair (held too); if a move of the enemy's own takes it away, the chair shuts on nothing.
//!
//! Events: `ac_giant` (when, the beat, where the chair lands x, y, the enemy x, y, the clarinet x, y, 1 if it has the
//! enemy); `ac_leg` (which, 1 if it hurt); `ac_snap` (1 if it hurt); `ac_spring`; `ac_splat`; `ac_thud` (x, y, 1 if it
//! hurt); `ac_gend` (1 if it was broken off). Hits: `leg`, `fold`, `glass`, `thud`, and `giant` when it only comes down.

use bf_core::event::Value;

use super::{D, carry, driven, free, fv, grab, iv, let_go, lost, send};
use crate::brain::clamp;
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "FIRST CHAIR";
/// Beats from the start: its four legs land (the first scoops the enemy up), the clarinet hops on, it folds shut, it
/// springs open, the enemy hits the glass, starts to slide, drops on the floor, the end.
pub const LEGS: [f64; 4] = [1.0, 1.5, 2.0, 2.5];
pub const HOP: f64 = 3.0;
pub const SNAP: f64 = 4.0;
pub const SPRING: f64 = 7.0;
pub const GLASS: f64 = 7.5;
pub const THUD: f64 = 10.0;
pub const END: f64 = 11.0;
/// How big the chair is (1 is the folding chair it fights with).
pub const SCALE: f64 = 2.25;
/// Where it lands: the middle of the ring; where the enemy drops off the glass; where the clarinet sits.
const AT: V2 = [0.0, 0.0];
const DROP: V2 = [D[0] * 1.1, D[1] * 1.1];
const TOP: V2 = [-D[0] * 0.5, -D[1] * 0.5];
/// Damage: a leg landing, the chair folding shut, the glass, the floor; the chair alone; and the last knock.
const DMG_LEG: f64 = 2.0;
const DMG_FOLD: f64 = 14.0;
const DMG_GLASS: f64 = 4.0;
const DMG_THUD: f64 = 8.0;
const DMG_GIANT: f64 = 18.0;
const KNOCK_THUD: f64 = 1.0;

/// A FIRST CHAIR under way.
#[derive(Clone, Debug)]
pub struct First {
    t0: f64,
    /// Where the enemy and the clarinet stood.
    from: [V2; 2],
    /// Whether it has the enemy, and whether the clarinet sits on top.
    holds: bool,
    pub(super) sits: bool,
    legs: usize,
    snapped: bool,
    sprung: bool,
    splat: bool,
    thud: bool,
}

impl First {
    /// Whether it holds the enemy.
    #[cfg(test)]
    pub(super) fn has(&self) -> bool {
        self.holds
    }
}

/// Starts it: the shadow falls and the enemy is taken hold of.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let holds = free(f, o);
    let (foe, me) = (f.balls[o].p, f.balls[k].p);
    if holds {
        grab(f, o);
    }
    let at = if holds { AT } else { foe };
    f.brain.altcl[k].first = Some(First {
        t0: f.t,
        from: [foe, me],
        holds,
        sits: false,
        legs: 0,
        snapped: false,
        sprung: false,
        splat: false,
        thud: false,
    });
    let data = vec![
        fv(f.t),
        fv(f.rules.beat),
        fv(at[0]),
        fv(at[1]),
        fv(foe[0]),
        fv(foe[1]),
        fv(me[0]),
        fv(me[1]),
        iv(i64::from(holds)),
    ];
    f.ev("ac_giant", k as i64, data);
}

fn end(f: &mut Fight, k: usize, x: &First, broken: bool) {
    let o = 1 - k;
    if x.holds && f.balls[o].held {
        let_go(f, o, D, 0.0);
    }
    if x.sits && f.balls[k].held {
        let_go(f, k, geom::scale(D, -1.0), 0.0);
    }
    f.ev("ac_gend", k as i64, vec![iv(i64::from(broken))]);
}

/// A hit on the held enemy where it is.
fn hurt(f: &mut Fight, k: usize, dmg: f64, kind: &str) -> Value {
    let o = 1 - k;
    let p = f.balls[o].p;
    iv(i64::from(f.damage(k, o, dmg, kind, p, 0)))
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut x) = f.brain.altcl[k].first.take() else {
        return;
    };
    let o = 1 - k;
    let beat = f.rules.beat;
    let b = (f.t - x.t0) / beat + 1e-9;
    let foe_gone = x.holds && lost(f, k);
    let me_gone = x.sits && (driven(f, k) || !f.balls[k].held);
    if f.winner.is_some() || foe_gone || me_gone {
        if foe_gone {
            f.balls[o].held = false;
            x.holds = false;
        }
        x.sits = x.sits && f.balls[k].held;
        end(f, k, &x, true);
        return;
    }
    if !x.holds {
        // it only comes down on them
        if b >= LEGS[0] {
            let (foe, me) = (f.balls[o].p, f.balls[k].p);
            let at = x.from[0];
            let near = geom::norm(geom::sub(foe, at)) < 1.8;
            if near && f.damage(k, o, DMG_GIANT, "giant", foe, 0) {
                send(f, o, geom::sub(foe, me), 1.4);
            }
            end(f, k, &x, false);
            return;
        }
        f.brain.altcl[k].first = Some(x);
        return;
    }
    let ease = |u: f64| {
        let u = clamp(u, 0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let mix = |a: V2, z: V2, u: f64| geom::add(a, geom::scale(geom::sub(z, a), ease(u)));
    // the enemy: into the seat, thrown at the glass, down it, onto the floor
    let p = if b < SPRING {
        mix(x.from[0], AT, b / LEGS[0])
    } else {
        mix(AT, DROP, (b - SPRING) / (THUD - SPRING))
    };
    carry(f, o, p);
    // the clarinet: up onto the chair when all its legs stand, and off it when it springs
    if !x.sits && (LEGS[3]..SPRING).contains(&b) && free(f, k) {
        grab(f, k);
        x.sits = true;
        x.from[1] = f.balls[k].p;
    }
    if x.sits {
        f.balls[k].p = mix(x.from[1], TOP, (b - LEGS[3]) / (HOP - LEGS[3]));
    }
    while x.legs < 4 && b >= LEGS[x.legs] {
        let i = x.legs;
        x.legs += 1;
        let h = hurt(f, k, DMG_LEG, "leg");
        f.ev("ac_leg", k as i64, vec![iv(i as i64), h]);
    }
    if !x.snapped && b >= SNAP {
        x.snapped = true;
        let h = hurt(f, k, DMG_FOLD, "fold");
        f.ev("ac_snap", k as i64, vec![h]);
    }
    if !x.sprung && b >= SPRING {
        x.sprung = true;
        if x.sits {
            x.sits = false;
            let_go(f, k, geom::scale(D, -1.0), 1.0);
        }
        f.ev("ac_spring", k as i64, Vec::<Value>::new());
    }
    if !x.splat && b >= GLASS {
        x.splat = true;
        let h = hurt(f, k, DMG_GLASS, "glass");
        f.ev("ac_splat", k as i64, vec![h]);
    }
    if !x.thud && b >= THUD {
        x.thud = true;
        x.holds = false;
        let_go(f, o, D, 0.0);
        let h = hurt(f, k, DMG_THUD, "thud");
        let me = f.balls[k].p;
        let away = geom::sub(DROP, me);
        send(f, o, if geom::norm(away) > 0.1 { away } else { D }, KNOCK_THUD);
        f.ev("ac_thud", k as i64, vec![fv(DROP[0]), fv(DROP[1]), h]);
    }
    if b >= END || f.winner.is_some() {
        end(f, k, &x, f.winner.is_some());
        return;
    }
    f.brain.altcl[k].first = Some(x);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The beats come in order, and the silence is short enough for the sound checks (1.35 s) at 140 a minute.
    #[test]
    fn the_beats_are_in_order() {
        const { assert!(LEGS[3] < HOP && HOP < SNAP && SNAP < SPRING && SPRING < GLASS && GLASS < THUD) };
        const { assert!(THUD < END) };
        const { assert!((SPRING - SNAP) * 60.0 / 140.0 < 1.35) }
    }
}
