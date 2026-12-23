//! Its low special, HANG TEN, once (20 beats and one): all the water runs out of the ring. A ripple comes back and touches the
//! enemy: one point. Then the stands on the left get up, and up: a wall of water, and it takes the ring, which is a surfboard.
//! The drop, a turn at the bottom, the barrel with ten toes over the nose; the nose dips, and the enemy slides the whole ring
//! and out over the front, and is under it: three bonks. The tube shuts on it. The arena is back, the ring is empty; and on
//! the next bar's first beat the enemy falls out of the sky.
//!
//! It never knocks out by itself: what would, leaves the enemy one point ([`soak`]), and then the ripple comes back.
//!
//! Events: `ukt_start` (when, the beat); `ukt_ripple` (x, y, 1 the second one: when it was let go, and when it is there);
//! `ukt_hit` (which: 0 the bottom, 1 the ropes, 2 to 4 the bonks, 5 the tube shuts, 6 out of the sky; x, y); `ukt_slide` (what:
//! 0 into the ropes, 1 over the front; from x, y, to x, y, when); `ukt_end`. Hits: `ripple`, `deck`, `bonk`, `tube`, `sky`.

use bf_core::dmath;
use bf_core::event::Value;

use super::{
    Clock, Does, FLOAT, TUNE, clamp, free, from_screen, fv, geom, gripped, hands_off, inside, iv, lerp, on_beat,
    on_screen, release, seat, side_of, smooth, take, take_whole,
};
use crate::fight::{Fight, radius};
use crate::geom::V2;

/// Beats from its start: the ripple; the tune; the top of the rise; the bottom; the ropes; the barrel; the nose dips; the
/// three bonks; the tube shuts; the arena is back; out of the sky.
pub const RIPPLE: f64 = 3.0;
pub const TUNE_AT: f64 = 4.0;
pub const TOP: f64 = 7.0;
pub const BOTTOM: f64 = 9.0;
pub const ROPES: f64 = 10.5;
pub const BARREL: f64 = 12.0;
pub const DIP: f64 = 14.0;
pub const BONKS: [f64; 3] = [15.0, 16.0, 17.0];
pub const SHUTS: f64 = 18.0;
pub const BACK: f64 = 19.0;
pub const SKY: f64 = 20.0;
/// Its end; and, with an enemy that has one point left, the ripple that is let go and gets there.
pub const OVER: f64 = 21.4;
pub const AGAIN: f64 = 22.0;
pub const TOUCH: f64 = 25.0;
/// Where the nose of the board is: the top post.
const NOSE: f64 = -2.55;
const DMG_BOTTOM: f64 = 3.5;
const DMG_ROPES: f64 = 3.5;
const DMG_BONK: f64 = 2.0;
const DMG_TUBE: f64 = 7.0;
const DMG_SKY: f64 = 2.0;
/// The Ukulele takes half while it plays, and nothing any more when it has this little left (points of 100).
const HALF: f64 = 0.5;
const LEAST: f64 = 2.5;
/// The point an enemy keeps.
const POINT: f64 = 0.1;

/// A HANG TEN under way.
#[derive(Clone, Copy, Debug)]
pub struct Tube {
    c: Clock,
    done: usize,
    /// Where the enemy was when something took it.
    from: V2,
    to: V2,
    sky: V2,
    /// Whether the enemy would be out.
    soaked: bool,
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let foe = f.balls[1 - k].p;
    f.brain.ukulele[k].tube = Some(Tube {
        c: Clock::new(t0),
        done: 0,
        from: foe,
        to: foe,
        sky: from_screen(0.0, 0.7),
        soaked: false,
    });
    let beat = f.rules.beat;
    f.ev("ukt_start", k as i64, vec![fv(t0), fv(beat)]);
}

/// How much of a hit on the Ukulele counts while it plays.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    match &f.brain.ukulele[k].tube {
        Some(d) if d.done < 12 => {
            if f.balls[k].hp < LEAST {
                0.0
            } else {
                HALF
            }
        }
        _ => 1.0,
    }
}

/// What the fight makes of a damage number of the Ukulele's.
fn scale(f: &Fight, k: usize) -> f64 {
    let b = &f.balls[1 - k];
    f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 }
}

/// A blow that leaves the enemy its last point.
fn soak(f: &mut Fight, k: usize, d: &mut Tube, dmg: f64, how: &str, at: V2, sub: i64) {
    let o = 1 - k;
    let by = scale(f, k).max(1e-6);
    let most = (f.balls[o].hp - POINT) / by;
    let dmg = dmg * TUNE;
    if dmg >= most {
        d.soaked = true;
    }
    let dmg = dmg.min(most.max(0.0));
    if dmg > 0.0 {
        f.damage(k, o, dmg, how, at, sub);
    }
}

fn hit(f: &mut Fight, k: usize, which: i64, at: V2) {
    f.ev("ukt_hit", k as i64, vec![iv(which), fv(at[0]), fv(at[1])]);
}

fn slide(f: &mut Fight, k: usize, what: i64, from: V2, to: V2, t1: f64) {
    f.ev(
        "ukt_slide",
        k as i64,
        vec![iv(what), fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(t1)],
    );
}

/// Where the Ukulele stands on it: in the middle while the water leaves, back for the drop, forward to the nose.
fn stand(since: f64) -> V2 {
    let y = if since < TOP {
        -0.9 - 0.5 * smooth(since / 3.0)
    } else if since < BOTTOM + 0.5 {
        -1.4 + 0.9 * smooth((since - TOP) / 1.5)
    } else {
        -0.5 + (NOSE + 0.5) * smooth((since - BOTTOM - 0.5) / (BARREL + 0.8 - BOTTOM - 0.5))
    };
    from_screen(0.0, y)
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut d) = f.brain.ukulele[k].tube else {
        return;
    };
    if super::lost(f, k) || (d.done > 2 && d.done < 11 && gripped(f, o)) {
        end(f, k);
        return;
    }
    let since = d.c.since(t, beat);
    let due = |b: f64| since + 1e-9 >= b;
    let foe = f.balls[o].p;
    let when = |b: f64| d.c.t0 + b * beat;
    let lim = f.rules.a - radius(f, o);
    // (over the front goes everybody: the Ukulele hops, and lands on its nose again)
    let hop = clamp((since - DIP - 0.35) / 0.6, 0.0, 1.0);
    let z = FLOAT + 1.7 * 4.0 * hop * (1.0 - hop);
    seat(f, k, 50_000, stand(since), z, 1.5, true);
    match d.done {
        0 if due(1.6) => {
            // the ripple is on its way, to wherever the enemy is
            f.ev(
                "ukt_ripple",
                k as i64,
                vec![fv(foe[0]), fv(foe[1]), iv(0), fv(t), fv(when(RIPPLE))],
            );
            d.done = 1;
        }
        1 if due(RIPPLE) => {
            let by = scale(f, k).max(1e-6);
            f.damage(k, o, POINT.min(f.balls[o].hp) / by, "ripple", foe, 0);
            d.done = 2;
        }
        2 if due(TOP + 0.5) => {
            if !free(f, k) {
                if !d.c.wait(f, k, 2) {
                    end(f, k);
                    return;
                }
            } else {
                hands_off(f, o);
                f.balls[o].slow = 0.0;
                f.balls[o].boost = 0.0;
                f.brain.ukulele[k].does = Does::Deck;
                d.from = foe;
                take(f, k, foe);
                d.done = 3;
            }
        }
        3 => {
            // weightless, then down hard
            let u = clamp((since - TOP - 0.5) / (BOTTOM - TOP - 0.5), 0.0, 1.0);
            f.brain.ukulele[k].foe_z = 1.3 * dmath::sin(dmath::PI * u.powi(2));
            take(f, k, d.from);
            if due(BOTTOM) {
                f.brain.ukulele[k].foe_z = 0.0;
                hit(f, k, 0, foe);
                soak(f, k, &mut d, DMG_BOTTOM, "deck", foe, 0);
                d.done = 4;
            }
        }
        4 if due(ROPES - 1.0) => {
            // it banks: into the ropes on the left
            let (x, y) = on_screen(foe);
            let far = from_screen(x - 6.0, y + 0.4);
            let u = super::unit(geom::sub(far, foe));
            d.from = foe;
            d.to = inside(geom::add(foe, geom::scale(u, super::to_rope(foe, u, lim))), lim);
            slide(f, k, 0, d.from, d.to, when(ROPES));
            d.done = 5;
        }
        5 => {
            let u = clamp((since - ROPES + 1.0) / 1.0, 0.0, 1.0);
            take(f, k, lerp(d.from, d.to, u * u));
            if due(ROPES) {
                let at = d.to;
                hit(f, k, 1, at);
                soak(f, k, &mut d, DMG_ROPES, "deck", at, 1);
                d.done = 6;
            }
        }
        6 => {
            // it hangs in the ropes, and lets go of them again
            let u = smooth((since - ROPES - 0.6) / 1.8);
            let p = lerp(d.to, from_screen(-0.5, 1.7), u);
            take(f, k, p);
            if due(DIP) {
                d.from = p;
                d.to = from_screen(0.0, NOSE + 0.15);
                slide(f, k, 1, d.from, d.to, when(DIP + 0.75));
                d.done = 7;
            }
        }
        7..=9 => {
            let u = clamp((since - DIP) / 0.75, 0.0, 1.0);
            if u < 1.0 {
                take_whole(f, k, lerp(d.from, d.to, u * u));
            } else {
                // under the ring, from the nose to the tail
                f.brain.ukulele[k].does = Does::Under;
                let v = clamp((since - DIP - 0.75) / (BONKS[2] + 0.4 - DIP - 0.75), 0.0, 1.0);
                let p = inside(from_screen(0.0, NOSE + 0.3 + 4.7 * v), lim);
                take_whole(f, k, p);
                let i = d.done - 7;
                if due(BONKS[i]) {
                    hit(f, k, 2 + i as i64, p);
                    soak(f, k, &mut d, DMG_BONK, "bonk", p, i as i64);
                    d.done += 1;
                }
            }
        }
        10 => {
            take_whole(f, k, foe);
            if due(SHUTS) {
                f.brain.ukulele[k].does = Does::Gone;
                hit(f, k, 5, foe);
                soak(f, k, &mut d, DMG_TUBE, "tube", foe, 0);
                d.done = 11;
            }
        }
        11 => {
            take_whole(f, k, d.sky);
            let u = clamp((since - SKY + 0.55) / 0.55, 0.0, 1.0);
            f.brain.ukulele[k].foe_z = 17.0 * (1.0 - u * u);
            if due(SKY - 0.55) {
                f.brain.ukulele[k].does = Does::Drops;
            }
            if due(SKY) {
                f.brain.ukulele[k].foe_z = 0.0;
                f.brain.ukulele[k].does = Does::Soaked;
                let at = d.sky;
                hit(f, k, 6, at);
                soak(f, k, &mut d, DMG_SKY, "sky", at, 0);
                d.done = 12;
            }
        }
        12 => {
            take_whole(f, k, d.sky);
            if !d.soaked && due(OVER) {
                end(f, k);
                return;
            }
            if d.soaked && due(AGAIN) {
                f.ev(
                    "ukt_ripple",
                    k as i64,
                    vec![fv(d.sky[0]), fv(d.sky[1]), iv(1), fv(t), fv(when(TOUCH))],
                );
                d.done = 13;
            }
        }
        13 => {
            take_whole(f, k, d.sky);
            if due(TOUCH) {
                let by = scale(f, k).max(1e-6);
                f.damage(k, o, (f.balls[o].hp + 0.01).max(POINT) / by, "ripple", foe, 1);
                end(f, k);
                return;
            }
        }
        _ => {}
    }
    f.brain.ukulele[k].tube = Some(d);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    if f.brain.ukulele[k].foe.is_some() {
        release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p), 0.0);
    }
    f.brain.ukulele[k].waves = 0;
    let side = side_of(f, k, 0);
    let s = &mut f.brain.ukulele[k];
    s.tube = None;
    s.side = side;
    f.ev("ukt_end", k as i64, Vec::<Value>::new());
}
