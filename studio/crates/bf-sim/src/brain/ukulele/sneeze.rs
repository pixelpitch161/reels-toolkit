//! Its low special, BLESS YOU: behind the ring's top corner a giant dog has been asleep since the fight began. The flea leaps
//! out of the ring into the dark; the dog's head comes over the ropes, its chin on the canvas; the flea lands on its nose. AH:
//! the enemy slides towards it. AAH: faster. Then nothing: the dog has forgotten. The enemy, which cannot stand a tune without
//! its last note, plays it. CHOO: the enemy flies the length of the ring into the bottom ropes. In a side corner it is out of
//! the worst of it ([`WEDGE`]).
//!
//! The enemy keeps its feet and its weapon until the sneeze; what draws it to the nose only pulls ([`PULL`]).
//!
//! Events: `ukb_start` (when, the nose x, y, the beat); `ukb_tick`; `ukb_rise` (when the chin is down); `ukb_nose` (x, y);
//! `ukb_ah` (1, 2; the enemy's x, y); `ukb_lull` (x, y); `ukb_toot` (x, y); `ukb_choo` (from x, y, to x, y, when it lands, 1 in
//! the wedge); `ukb_land` (x, y); `ukb_bless`; `ukb_leave` (when it is back in the ring, x, y); `ukb_end`. Hits: `sneeze`,
//! `rope_slam`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    D2, DMG_SLAM, Does, RIDING, State, TUNE, U2, carry_me, clamp, free, from_screen, fv, inside, iv, lerp, on_beat,
    on_screen, release, set_down, slam_with, sway, take_whole, to_rope, unit,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from the start: a tick in the dark, the head comes over the ropes, the chin is down, the flea is on the nose, AH,
/// AAH, nothing, the enemy's own note, CHOO, the ropes, the crowd's answer, the flea leaves, it is over.
pub const TICK: f64 = 1.0;
pub const RISE: f64 = 2.0;
pub const CHIN: f64 = 3.0;
pub const NOSE: f64 = 4.0;
pub const AH: f64 = 6.0;
pub const AAH: f64 = 8.0;
pub const LULL: f64 = 10.0;
pub const TOOT: f64 = 11.5;
pub const CHOO: f64 = 12.0;
pub const LAND: f64 = 13.0;
pub const BLESS: f64 = 14.0;
pub const LEAVE: f64 = 14.9;
pub const END: f64 = 16.0;
/// Where the nose is: this far up the ring from its middle.
pub const NOSE_AT: f64 = -2.05;
/// Outside the ropes, where the dark is.
const OUT: f64 = -5.2;
/// How far from the nose the enemy is drawn, and how fast (ring units a second), AH and AAH.
const BEFORE: f64 = 2.1;
const PULL: [f64; 2] = [2.0, 4.0];
/// How near the head an enemy may stand while it comes down: it is pushed out of the way, this fast.
const CLEAR: f64 = 1.5;
const SHOVE: f64 = 4.5;
/// The sneeze's wedge: so far to a side for every unit down the ring.
pub const WEDGE: f64 = 1.0;
const DMG_AH: f64 = 1.5;
const DMG_CHOO: f64 = 17.0;
const DMG_SIDE: f64 = 7.0;
/// What is left of a hit on the flea while it is out in the dark.
const AWAY: f64 = 0.1;
/// The health that is left before the sneeze, whatever AH and AAH would take.
const LEFT: f64 = 0.4;

/// A BLESS YOU under way.
#[derive(Clone, Debug)]
pub struct Sneeze {
    t0: f64,
    from: V2,
    done: usize,
    /// The enemy flies: from where to where, and whether it was in the wedge.
    fly: Option<(V2, V2, bool)>,
    back: V2,
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let from = f.balls[k].p;
    f.brain.ukulele[k].sneeze = Some(Sneeze {
        t0,
        from,
        done: 0,
        fly: None,
        back: [0.0, 0.0],
    });
    let n = nose();
    let beat = f.rules.beat;
    f.ev("ukb_start", k as i64, vec![fv(t0), fv(n[0]), fv(n[1]), fv(beat)]);
}

/// Where the nose is.
fn nose() -> V2 {
    geom::scale(D2, NOSE_AT)
}

/// What a hit on it counts for in it.
pub(super) fn guard(s: &State) -> Option<f64> {
    s.sneeze.as_ref().map(|d| if d.done >= 4 { RIDING } else { AWAY })
}

/// A blow that leaves the enemy alive.
fn tug(f: &mut Fight, k: usize, at: V2) {
    let o = 1 - k;
    let b = &f.balls[o];
    let scale =
        f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
    let dmg = (DMG_AH * TUNE).min((b.hp - LEFT) / scale.max(1e-6));
    if dmg > 0.0 {
        f.damage(k, o, dmg, "sneeze", at, 0);
    }
}

/// Moves the enemy by `by` without taking its own feet from it.
pub(super) fn nudge(f: &mut Fight, k: usize, by: V2) {
    let o = 1 - k;
    if !free(f, k) || f.brain.ukulele[k].foe.is_some() {
        return;
    }
    let lim = f.rules.a - radius(f, o);
    f.balls[o].p = inside(geom::add(f.balls[o].p, by), lim);
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut d) = f.brain.ukulele[k].sneeze.clone() else {
        return;
    };
    let since = (t - d.t0) / beat;
    let due = |b: f64| since + 1e-9 >= b;
    let n = nose();
    let out = geom::scale(D2, OUT);
    // the flea: out into the dark, on to the nose, off it again
    let (p, z) = if since < TICK {
        let u = clamp(since / TICK, 0.0, 1.0);
        (lerp(d.from, out, u), 5.0 * dmath::sin(PI * u))
    } else if since < NOSE - 0.6 {
        (out, 0.0)
    } else if since < NOSE {
        let u = clamp((since - NOSE + 0.6) / 0.6, 0.0, 1.0);
        (lerp(out, n, u), super::TOP * u + 3.0 * 4.0 * u * (1.0 - u))
    } else if since < LEAVE {
        (n, super::TOP)
    } else {
        let u = clamp((since - LEAVE) / (END - LEAVE), 0.0, 1.0);
        (lerp(n, d.back, u), super::TOP * (1.0 - u) + 3.0 * 4.0 * u * (1.0 - u))
    };
    if super::gripped(f, k) {
        // (only what was under way before it left can still have it)
        end(f, k);
        return;
    }
    carry_me(f, k, p, z);
    let foe = f.balls[o].p;
    let (x, y) = on_screen(foe);
    // the head comes down: whoever stands there is pushed out from under it
    if since > RISE && since < AH {
        let gap = NOSE_AT + CLEAR - y;
        if gap > 0.0 && x.abs() < 2.4 {
            nudge(f, k, geom::scale(D2, (SHOVE * dt).min(gap)));
        }
    }
    if since > AH && since < LULL {
        // towards the nose, and into the middle of the draught
        let to = from_screen(0.0, NOSE_AT + BEFORE);
        let gap = geom::sub(to, foe);
        let far = geom::norm(gap);
        let v = PULL[usize::from(since > AAH)];
        if far > 0.05 {
            nudge(f, k, geom::scale(unit(gap), (v * dt).min(far)));
        }
        if free(f, k) {
            f.brain.ukulele[k].does = Does::Drawn;
        }
    }
    if since > LULL && d.done < 9 {
        f.brain.ukulele[k].does = Does::Own;
    }
    let at = |f: &mut Fight, what: &str| {
        let p = f.balls[o].p;
        f.ev(what, k as i64, vec![fv(p[0]), fv(p[1])]);
    };
    match d.done {
        0 if due(TICK) => {
            f.ev("ukb_tick", k as i64, Vec::<Value>::new());
            d.done = 1;
        }
        1 if due(RISE) => {
            let t1 = d.t0 + CHIN * beat;
            f.ev("ukb_rise", k as i64, vec![fv(t1)]);
            d.done = 3;
        }
        3 if due(NOSE) => {
            f.ev("ukb_nose", k as i64, vec![fv(n[0]), fv(n[1])]);
            d.done = 4;
        }
        4 if due(AH) => {
            f.ev("ukb_ah", k as i64, vec![iv(1), fv(foe[0]), fv(foe[1])]);
            tug(f, k, foe);
            d.done = 5;
        }
        5 if due(AAH) => {
            f.ev("ukb_ah", k as i64, vec![iv(2), fv(foe[0]), fv(foe[1])]);
            tug(f, k, foe);
            d.done = 6;
        }
        6 if due(LULL) => {
            at(f, "ukb_lull");
            d.done = 7;
        }
        7 if due(TOOT) => {
            at(f, "ukb_toot");
            d.done = 8;
        }
        8 if due(CHOO) => {
            let down = (y - NOSE_AT).max(0.0);
            let hit = x.abs() <= WEDGE * down;
            let lim = f.rules.a - radius(f, o);
            // down the ring and a little out to its own side
            let u = unit(geom::add(
                D2,
                geom::scale(U2, clamp(0.35 * x / (down + 0.6), -0.4, 0.4)),
            ));
            let far = to_rope(foe, u, lim) * if hit { 1.0 } else { 0.5 };
            let to = geom::add(foe, geom::scale(u, far));
            let t1 = d.t0 + LAND * beat;
            f.ev(
                "ukb_choo",
                k as i64,
                vec![fv(foe[0]), fv(foe[1]), fv(to[0]), fv(to[1]), fv(t1), iv(i64::from(hit))],
            );
            let dmg = if hit { DMG_CHOO } else { DMG_SIDE } * sway(f) * TUNE;
            f.damage(k, o, dmg, "sneeze", foe, 1);
            if free(f, k) {
                super::hands_off(f, o);
                f.balls[o].slow = 0.0;
                f.brain.ukulele[k].does = Does::Blown;
                take_whole(f, k, foe);
                d.fly = Some((foe, to, hit));
            }
            d.done = 9;
        }
        9 => {
            if let Some((from, to, hit)) = d.fly {
                let u = clamp((since - CHOO) / (LAND - CHOO), 0.0, 1.0);
                f.brain.ukulele[k].foe_z = 1.1 * dmath::sin(PI * u);
                take_whole(f, k, lerp(from, to, u * (1.4 - 0.4 * u)));
                if due(LAND) {
                    f.ev("ukb_land", k as i64, vec![fv(to[0]), fv(to[1])]);
                    let way = geom::sub(to, from);
                    if hit {
                        slam_with(f, k, to, unit(way), DMG_SLAM);
                    } else {
                        release(f, k, way, 0.2);
                    }
                    d.fly = None;
                    d.done = 10;
                }
            } else {
                d.done = 10;
            }
        }
        10 if due(BLESS) => {
            f.ev("ukb_bless", k as i64, Vec::<Value>::new());
            d.done = 11;
        }
        11 if due(LEAVE) => {
            // to the side the enemy is not on
            let side = if x > 0.0 { -1.0 } else { 1.0 };
            d.back = from_screen(1.7 * side, 0.2);
            let t1 = d.t0 + END * beat;
            f.ev("ukb_leave", k as i64, vec![fv(t1), fv(d.back[0]), fv(d.back[1])]);
            d.done = 12;
        }
        12 if due(END - 0.02) => {
            end(f, k);
            return;
        }
        _ => {}
    }
    f.brain.ukulele[k].sneeze = Some(d);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    release(f, k, D2, 0.0);
    // (wherever that was, it is inside the ropes again)
    let lim = f.rules.a - radius(f, k);
    let p = inside(f.balls[k].p, lim);
    set_down(f, k);
    f.balls[k].p = p;
    f.brain.ukulele[k].sneeze = None;
    f.ev("ukb_end", k as i64, Vec::<Value>::new());
}
