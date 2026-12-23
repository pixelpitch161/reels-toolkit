//! The second form's level 3 special, **CROP CIRCLE** (CROSS-STICKING's place, shown by this name): wheat shoots up over
//! the whole ring. The saucer goes and hangs high above the middle like the point of a compass, and its light drags the
//! enemy round through the wheat: the enemy is the pen. Then both mallets come down.
//!
//! The dice choose which of two pictures it is, and the next time it is the other:
//!
//! - Their heads stamp two eyes, the enemy is dragged through a grin and flung off its end into the ropes: a **smiley**.
//! - The sticks come down flat, two bars, the enemy is dragged across between them, and it is a landing place: an H in
//!   its circle, and the saucer sits down on it, on the enemy.
//!
//! The ticks of the lap do not knock out; the last blow does. The picture stays in the wheat for a while.
//!
//! Events: `tkc_start` (0 a smiley, 1 an H, the beat, the enemy's x, y); `tkc_pen` (x, y, 0 up, 1 the lap, 2 the grin or
//! the bar: where the pen is, 30 times a second); `tkc_stamp` (0 eyes, 1 bars); `tkc_fling` (x, y, to x, y, seconds);
//! `tkc_slam` (x, y); `tkc_park` (x, y); `tkc_lift`; `tkc_end`. Hits: `reap`, `crop`, `park`.

use bf_core::dmath;

use super::{
    D, DAZE, Fight, HOVER, SLUNG, at, carry, clamp, driven, ease, ease_out, finished, flung, fv, iv, lerp, lim, mix,
    nudge, place, release, strike,
};
use crate::fight::rewinding;
use crate::geom::{self, V2};

/// Beats from its start: the pen is down, the lap is round, the mallets, the pen is down again, up, the last blow, and it
/// is over.
pub const PEN: f64 = 1.0;
pub const ROUND: f64 = 4.0;
pub const STAMP: f64 = 4.0;
pub const AGAIN: f64 = 4.5;
pub const DONE: f64 = 5.5;
pub const BLOW: f64 = 6.0;
pub const OFF: f64 = 7.2;
pub const END: f64 = 7.9;
/// The circle: its radius, and where the pen starts on it (an angle, across the screen and down it).
pub const R: f64 = 2.15;
pub const START: f64 = 2.35;
/// The grin: its radius, and its two ends.
pub const GRIN_R: f64 = 1.3;
pub const GRIN: (f64, f64) = (2.85, 0.29);
/// The H: half as wide as this, half as high.
pub const BAR: (f64, f64) = (1.0, 1.32);
/// Where the saucer hangs, and how high.
const HEAD: f64 = -1.65;
const HIGH: f64 = 6.4;
/// Damage: a beat of the lap, the grin's end in the ropes, the saucer on top.
const DMG_REAP: f64 = 0.7 * super::TUNE;
const DMG_CROP: f64 = 5.0 * super::TUNE;
const DMG_PARK: f64 = 5.4 * super::TUNE;

/// One under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Crop {
    t0: f64,
    /// Whether it draws an H.
    pub park: bool,
    foe: V2,
    foe_h: f64,
    me: V2,
    me_h: f64,
    /// Where the grin ends in the ropes.
    rope: V2,
    done: usize,
    t_pen: f64,
}

/// Its marks, in order.
const MARKS: [(f64, &str); 9] = [
    (PEN, "pen"),
    (2.0, "reap"),
    (3.0, "reap"),
    (ROUND - 0.02, "reap"),
    (STAMP, "stamp"),
    (DONE, "fling"),
    (BLOW, "blow"),
    (OFF, "off"),
    (END, "end"),
];

/// A place on the circle or the grin: angle `a` across the screen and down it.
fn arc(a: f64, r: f64) -> V2 {
    at(r * dmath::cos(a), r * dmath::sin(a))
}

/// How far from `p` along `u` the ropes are.
fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut s = f64::INFINITY;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            s = s.min((lim.copysign(u[ax]) - p[ax]) / u[ax]);
        }
    }
    s.max(0.0)
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    carry(f, k, foe);
    super::light(f, k, true);
    super::cow::let_go(f, k);
    let mask: Vec<bool> = f.keys.iter().map(|key| key.own == o).collect();
    f.kill_keys(&mask, "cleared", k as i64);
    let (beat, t) = (f.rules.beat, f.t);
    let me = f.balls[k].p;
    // (a fight seldom has two: the dice choose which picture comes first)
    if f.brain.timpani[k].crops == 0 && f.rng.random() < 0.5 {
        f.brain.timpani[k].crops = 1;
    }
    let s = &mut f.brain.timpani[k];
    let park = s.crops % 2 == 1;
    s.crops += 1;
    let end = arc(GRIN.1, GRIN_R);
    let way = super::unit(at(1.0, -0.28));
    let (foe_h, me_h) = (s.foe_h, s.h);
    s.crop = Some(Crop {
        t0: t,
        park,
        foe,
        foe_h,
        me,
        me_h,
        rope: way,
        done: 0,
        t_pen: f64::NEG_INFINITY,
    });
    let l = lim(f, o);
    if let Some(c) = f.brain.timpani[k].crop.as_mut() {
        c.rope = geom::add(end, geom::scale(way, to_rope(end, way, l)));
    }
    f.ev(
        "tkc_start",
        k as i64,
        vec![iv(i64::from(park)), fv(beat), fv(foe[0]), fv(foe[1])],
    );
}

/// Where the pen is, how high, and whether it draws (1 the circle, 2 the rest).
fn pen(s: &Crop, into: f64) -> (V2, f64, i64) {
    let u = |a: f64, b: f64| clamp((into - a) / (b - a), 0.0, 1.0);
    let first = arc(START, R);
    let next = if s.park { at(-BAR.0, 0.0) } else { arc(GRIN.0, GRIN_R) };
    if into < PEN {
        let v = u(0.0, PEN);
        let up = 0.9 * dmath::sin(dmath::PI * v);
        return (mix(s.foe, first, ease(v)), s.foe_h * (1.0 - v) + up, 0);
    }
    if into < ROUND {
        // off gently, and round
        let v = u(PEN, ROUND);
        let v = v * (0.8 + 0.2 * v);
        return (arc(START + dmath::TAU * v, R), 0.0, 1);
    }
    if into < AGAIN {
        let v = u(ROUND, AGAIN);
        return (mix(first, next, ease(v)), 0.8 * dmath::sin(dmath::PI * v), 0);
    }
    if into < DONE {
        let v = u(AGAIN, DONE);
        if s.park {
            return (mix(next, [0.0, 0.0], ease(v)), 0.0, 2);
        }
        return (arc(lerp(GRIN.0, GRIN.1, v * (0.7 + 0.3 * v)), GRIN_R), 0.0, 2);
    }
    if s.park {
        return ([0.0, 0.0], 0.0, 0);
    }
    let v = u(DONE, BLOW);
    (mix(arc(GRIN.1, GRIN_R), s.rope, v), 0.7 * v, 0)
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut s) = f.brain.timpani[k].crop.take() else {
        return;
    };
    let beat = f.rules.beat;
    let into = (f.t - s.t0) / beat + 1e-6;
    let has = into < if s.park { OFF } else { BLOW };
    if super::lost(f, k) || has && (driven(f, o) || rewinding(f, o)) {
        f.brain.timpani[k].crop = Some(s);
        super::broken(f, k);
        return;
    }
    let u = |a: f64, b: f64| clamp((into - a) / (b - a), 0.0, 1.0);
    let head = geom::scale(D, HEAD);
    // the saucer: up over the middle like the point of a compass
    let (me, h) = if !s.park || into < DONE - 0.1 {
        let e = ease_out(u(0.0, 0.9));
        let down = ease(u(OFF - 0.2, END));
        (mix(s.me, head, e), lerp(lerp(s.me_h, HIGH, e), HOVER + 1.5, down))
    } else if into < BLOW {
        let v = u(DONE - 0.1, BLOW);
        (mix(head, geom::scale(D, -0.35), ease(v)), lerp(HIGH, 0.95, v * v))
    } else if into < OFF {
        (geom::scale(D, -0.35), 0.95)
    } else {
        let v = ease_out(u(OFF, END));
        (geom::scale(D, -0.35 - 0.9 * v), lerp(0.95, 2.4, v))
    };
    place(f, k, me, h);
    if has {
        let (p, foe_h, draws) = pen(&s, into);
        carry(f, k, p);
        let b = &mut f.balls[o];
        b.stun = b.stun.max(DAZE);
        f.brain.timpani[k].foe_h = foe_h;
        if into < DONE + 0.1 && f.t + 1e-9 >= s.t_pen + super::POSE {
            s.t_pen = f.t;
            f.ev("tkc_pen", k as i64, vec![fv(p[0]), fv(p[1]), iv(draws)]);
        }
    }
    while s.done < MARKS.len() && into >= MARKS[s.done].0 {
        let what = MARKS[s.done].1;
        s.done += 1;
        let p = f.balls[o].p;
        match what {
            "pen" => {}
            "reap" => {
                nudge(f, k, DMG_REAP, "reap", p);
            }
            "stamp" => f.ev("tkc_stamp", k as i64, vec![iv(i64::from(s.park))]),
            "fling" => {
                super::light(f, k, false);
                if !s.park {
                    let r = s.rope;
                    f.ev(
                        "tkc_fling",
                        k as i64,
                        vec![fv(p[0]), fv(p[1]), fv(r[0]), fv(r[1]), fv((BLOW - DONE) * beat)],
                    );
                }
            }
            "blow" if s.park => {
                f.ev("tkc_park", k as i64, vec![fv(p[0]), fv(p[1])]);
                strike(f, k, DMG_PARK, "park", p);
            }
            "blow" => {
                f.ev("tkc_slam", k as i64, vec![fv(p[0]), fv(p[1])]);
                strike(f, k, DMG_CROP, "crop", p);
                release(f, k, geom::scale(p, -1.0), SLUNG);
                flung(f, k);
                let t = f.t;
                let s = &mut f.brain.timpani[k];
                s.fall = Some((t, s.foe_h, 0.4 * beat));
            }
            "off" => {
                if s.park {
                    f.ev("tkc_lift", k as i64, Vec::new());
                    let way = at(if f.rng.random() < 0.5 { -1.0 } else { 1.0 }, 0.7);
                    release(f, k, way, 0.4);
                }
            }
            _ => {
                f.ev("tkc_end", k as i64, Vec::new());
                finished(f, k);
                return;
            }
        }
        if f.winner.is_some() {
            break;
        }
    }
    if !s.park && into >= BLOW {
        // (the enemy is its own again, and falls off the ropes)
        let t = f.t;
        let g = &mut f.brain.timpani[k];
        g.foe_h = match g.fall {
            Some((t0, h, secs)) if t < t0 + secs => h * (1.0 - ((t - t0) / secs) * ((t - t0) / secs)),
            _ => 0.0,
        };
    }
    f.brain.timpani[k].crop = Some(s);
}
