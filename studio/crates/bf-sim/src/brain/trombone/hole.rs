//! Its level 3 special, LOOK DOWN: it paints a hole in the floor (0), and the brush drags it across the ring like a rug,
//! under the enemy (from 1 on). The enemy does not notice: it fights on, over nothing, and the hole goes wherever it goes
//! ([`HANG`] beats). Then it looks down. A beat of that, and it falls ([`FALL`]), very small in the end. The artist takes
//! its time and drags the hole aside ([`ASIDE`]); then the enemy comes down again from the top of the picture ([`DOWN`]):
//! THUD, right beside it. From the second time on it falls through twice before that ([`DROP`] in between).
//!
//! If the hole does not get under it in time, the artist steps back to look at it, into it, and comes down from the top
//! itself.
//!
//! Events: `tbb_start` (when, x, y, how wide, which way round it is painted); `tbb_at` (x, y; 30 a second while it moves); `tbb_under` (x, y, when it will
//! look down); `tbb_oh` (x, y, 1 if it is the artist); `tbb_fall` (when, until when, x, y, which fall, 1 if it is the
//! artist); `tbb_pull` (when, until when, from x, y, to x, y: the hole goes aside); `tbb_drop` (when, until when, x, y, 1 if
//! the hole is no longer there, 1 if it is the artist); `tbb_thud` (x, y, 1 if it is the artist); `tbb_end`. Hits: `fall`, `thud`.

use super::{
    Mode, State, V2, Want, bv, carry_me, clamp, dirv, free, fv, gripped, inside, iv, lerp, on_beat, reach_for, release,
    set_down, smooth, soft_blow, sway, take, unit,
};
use crate::brain::blocks::{self, View};
use crate::fight::{Fight, radius};
use crate::geom;
use bf_core::dmath::TAU;

/// How wide the hole is, from its middle to its rim.
pub const WIDE: f64 = 1.42;
/// Beats it takes to paint; how fast it is dragged (ring units a second); when at the latest it must be under the enemy.
const PAINTED: f64 = 1.0;
const DRAG: f64 = 4.8;
const LATEST: f64 = 4.6;
/// Beats the enemy fights on over nothing, at least; how long it looks down.
const HANG: f64 = 1.75;
const LOOKS: f64 = 1.0;
/// Beats a fall takes, and the way down from the top of the picture into the hole again.
pub const FALL: f64 = 1.5;
pub const DROP: f64 = 0.5;
/// Beats it takes to drag the hole aside, and the last way down, beside it.
pub const ASIDE: f64 = 1.0;
pub const DOWN: f64 = 1.0;
/// How far aside the hole goes.
const AWAY: f64 = 2.15;
/// How far the slide goes.
const FAR: f64 = 3.6;

const DMG_FALL: f64 = 3.0;
const DMG_THUD: f64 = 13.0;

/// How far the hole has got.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// It is painted, and dragged.
    Drag,
    /// It is under the enemy, which will look down then.
    Under {
        t1: f64,
    },
    /// Whoever is over it looks down until then.
    Oh {
        t1: f64,
    },
    /// Falls until then, comes from the top until then; how many falls are left after this one.
    Fall {
        t1: f64,
        left: i64,
    },
    Drop {
        t1: f64,
        left: i64,
    },
    /// The hole is dragged aside, from where, to where, from when to when.
    Aside {
        from: V2,
        to: V2,
        t0: f64,
        t1: f64,
    },
    /// The artist steps back towards it, from where, from when to when.
    Back {
        from: V2,
        t0: f64,
        t1: f64,
    },
}

/// A LOOK DOWN under way.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    t0: f64,
    c: V2,
    /// Where whoever is over it falls, and lands.
    land: V2,
    way: Way,
    /// Whether it is the artist that falls.
    own: bool,
    /// Which way round it is painted.
    round: f64,
    t_at: f64,
    /// How often the enemy falls.
    falls: i64,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t = on_beat(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let u = unit(geom::sub(foe, me));
    let c = inside(geom::add(me, geom::scale(u, 2.0)), f.rules.a - 1.0);
    let round = if f.rng.random() < 0.5 { -1.0 } else { 1.0 };
    let s = &mut f.brain.trombone[k];
    s.holes += 1;
    s.dip = Some(4);
    let falls = s.holes.min(2);
    s.hole = Some(Hole {
        t0: t,
        c,
        land: c,
        way: Way::Drag,
        own: false,
        round,
        t_at: 0.0,
        falls,
    });
    f.ev(
        "tbb_start",
        k as i64,
        vec![fv(t), fv(c[0]), fv(c[1]), fv(WIDE), fv(round)],
    );
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    if f.brain.trombone[k].foe.is_some() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    set_down(f, k);
    let t = f.t;
    let beat = f.rules.beat;
    let s: &mut State = &mut f.brain.trombone[k];
    s.hole = None;
    s.does = 0;
    s.dip = None;
    s.mode = Mode::Pose { t1: t + beat };
    s.t_free = t + 1.5 * beat;
    f.ev("tbb_end", k as i64, vec![]);
}

/// The first beat of the fight's grid that is not before `t`.
fn next_beat(f: &Fight, k: usize, t: f64) -> f64 {
    let beat = f.rules.beat;
    let zero = f.brain.trombone[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat - 1e-6).ceil() * beat
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let Some(mut h) = f.brain.trombone[k].hole else {
        return;
    };
    let b = (t - h.t0) / beat;
    let held = f.brain.trombone[k].foe.is_some();
    if held && gripped(f, o) || super::lost(f, k) && !super::hugged(f, k) {
        end(f, k);
        return;
    }
    let foe = f.balls[o].p;
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, o);
    match h.way {
        Way::Drag => {
            if b < PAINTED {
                // once round its rim
                let a = h.round * TAU * smooth(b / PAINTED);
                let at = geom::add(h.c, geom::scale(dirv(a), 0.85 * WIDE));
                reach_for(f, k, at, FAR);
            } else {
                let gap = geom::sub(foe, h.c);
                let d = geom::norm(gap);
                let go = DRAG * dt * clamp((b - PAINTED) / 0.3, 0.2, 1.0);
                h.c = if d <= go {
                    foe
                } else {
                    geom::add(h.c, geom::scale(gap, go / d))
                };
                rim(f, k, h.c, me);
                if d < 0.3 && b > PAINTED + 0.5 {
                    let t1 = next_beat(f, k, t + HANG * beat);
                    h.way = Way::Under { t1 };
                    f.ev("tbb_under", k as i64, vec![fv(h.c[0]), fv(h.c[1]), fv(t1)]);
                } else if b > LATEST {
                    h = miss(f, k, h);
                }
            }
        }
        Way::Under { t1 } => {
            // it goes wherever the enemy goes, which has not looked down yet
            let gap = geom::sub(foe, h.c);
            let d = geom::norm(gap);
            let go = 2.5 * DRAG * dt;
            h.c = if d <= go {
                foe
            } else {
                geom::add(h.c, geom::scale(gap, go / d))
            };
            rim(f, k, h.c, me);
            f.brain.trombone[k].does = 4;
            if t + 1e-9 >= t1 {
                f.brain.trombone[k].does = 0;
                super::unhug(f, k);
                if free(f, o) && d < 0.6 {
                    h.c = inside(foe, lim);
                    h.land = h.c;
                    take(f, k, h.c);
                    f.brain.trombone[k].does = 4;
                    h.way = Way::Oh { t1: t1 + LOOKS * beat };
                    f.ev("tbb_oh", k as i64, vec![fv(h.c[0]), fv(h.c[1]), iv(0)]);
                } else {
                    h = miss(f, k, h);
                }
            }
        }
        Way::Back { from, t0, t1 } => {
            let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
            carry_me(f, k, lerp(from, h.c, smooth(u)));
            if t + 1e-9 >= t1 {
                h.way = Way::Oh { t1: t1 + 0.5 * beat };
                f.ev("tbb_oh", k as i64, vec![fv(h.c[0]), fv(h.c[1]), iv(1)]);
            }
        }
        Way::Oh { t1 } => {
            keep(f, k, &mut h);
            if !h.own {
                rim(f, k, h.c, me);
            }
            if t + 1e-9 >= t1 {
                let left = if h.own { 0 } else { h.falls - 1 };
                h = fall(f, k, h, t1, left);
            }
        }
        Way::Fall { t1, left } => {
            keep(f, k, &mut h);
            f.brain.trombone[k].does = if h.own { 0 } else { 5 };
            if t + 1e-9 >= t1 {
                if !h.own {
                    f.brain.trombone[k].does = 6;
                }
                if left > 0 {
                    h = drop(f, k, h, t1, DROP, left);
                } else {
                    let to = aside(f, k, h.c);
                    let t2 = t1 + ASIDE * beat;
                    let c = h.c;
                    f.ev(
                        "tbb_pull",
                        k as i64,
                        vec![fv(t1), fv(t2), fv(c[0]), fv(c[1]), fv(to[0]), fv(to[1])],
                    );
                    h.way = Way::Aside {
                        from: c,
                        to,
                        t0: t1,
                        t1: t2,
                    };
                }
            }
        }
        Way::Aside { from, to, t0, t1 } => {
            // all the time in the world
            keep(f, k, &mut h);
            let u = clamp((t - t0) / (t1 - t0) / 0.85, 0.0, 1.0);
            h.c = lerp(from, to, smooth(u));
            if !h.own {
                rim(f, k, h.c, me);
            }
            if t + 1e-9 >= t1 {
                h = drop(f, k, h, t1, DOWN, 0);
            }
        }
        Way::Drop { t1, left } => {
            keep(f, k, &mut h);
            if t + 1e-9 >= t1 {
                if left > 0 {
                    // and through again
                    let dmg = DMG_FALL * sway(f, k);
                    soft_blow(f, k, h.c, dmg, "fall");
                    h = fall(f, k, h, t1, left - 1);
                } else {
                    let c = h.land;
                    f.ev("tbb_thud", k as i64, vec![fv(c[0]), fv(c[1]), bv(h.own)]);
                    if !h.own {
                        let dmg = DMG_THUD * sway(f, k) * super::TUNE;
                        release(f, k, geom::sub(c, me), 0.0);
                        f.damage(k, o, dmg, "thud", c, 0);
                        let b = &mut f.balls[o];
                        b.boost = b.boost.min(0.3);
                        b.slow = b.slow.max(1.2 * beat);
                        b.slow_mult = 0.35;
                    }
                    end(f, k);
                    return;
                }
            }
        }
    }
    if t >= h.t_at && matches!(h.way, Way::Drag | Way::Under { .. } | Way::Aside { .. }) {
        h.t_at = t + 1.0 / 30.0 - 1e-9;
        f.ev("tbb_at", k as i64, vec![fv(h.c[0]), fv(h.c[1])]);
    }
    f.brain.trombone[k].hole = Some(h);
}

/// Whoever falls stays over the hole, as far as the ring is concerned.
fn keep(f: &mut Fight, k: usize, h: &mut Hole) {
    // (the ring can get smaller meanwhile)
    h.land = inside(h.land, f.rules.a - radius(f, if h.own { k } else { 1 - k }));
    if h.own {
        carry_me(f, k, h.land);
    } else {
        take(f, k, h.land);
    }
}

/// The bristles are on the hole's near rim.
fn rim(f: &mut Fight, k: usize, c: V2, me: V2) {
    let to = geom::sub(me, c);
    let d = geom::norm(to);
    // (when it stands on the hole itself, on the far one)
    let at = if d > WIDE + 0.5 {
        geom::add(c, geom::scale(to, 0.9 * WIDE / d))
    } else {
        geom::sub(c, geom::scale(unit(to), (0.9 * WIDE).min(2.2 - d.min(1.0))))
    };
    reach_for(f, k, at, FAR);
}

/// The fall begins.
fn fall(f: &mut Fight, k: usize, mut h: Hole, t0: f64, left: i64) -> Hole {
    let beat = f.rules.beat;
    let t1 = t0 + FALL * beat;
    h.way = Way::Fall { t1, left };
    f.ev(
        "tbb_fall",
        k as i64,
        vec![fv(t0), fv(t1), fv(h.c[0]), fv(h.c[1]), iv(h.falls - left), bv(h.own)],
    );
    h
}

/// It comes down from the top of the picture, `beats` long, from `t0` on.
fn drop(f: &mut Fight, k: usize, mut h: Hole, t0: f64, beats: f64, left: i64) -> Hole {
    let t1 = t0 + beats * f.rules.beat;
    if !h.own {
        f.brain.trombone[k].does = 6;
    }
    h.way = Way::Drop { t1, left };
    f.ev(
        "tbb_drop",
        k as i64,
        vec![fv(t0), fv(t1), fv(h.land[0]), fv(h.land[1]), bv(left == 0), bv(h.own)],
    );
    h
}

/// Where the hole at `c` goes when it is dragged aside: beside whoever comes down there, inside the ropes, not under the
/// artist, and rather towards it.
fn aside(f: &Fight, k: usize, c: V2) -> V2 {
    let me = f.balls[k].p;
    let lim = f.rules.a - 1.2;
    let mut best = (f64::MIN, c);
    for i in 0..16 {
        let to = geom::add(c, geom::scale(dirv(TAU * (f64::from(i) + 0.5) / 16.0), AWAY));
        let out = (to[0].abs() - lim).max(0.0) + (to[1].abs() - lim).max(0.0);
        let d = geom::norm(geom::sub(to, me));
        let good = -3.0 * out - 2.0 * (WIDE + 0.7 - d).max(0.0) - 0.4 * d;
        if good > best.0 {
            best = (good, to);
        }
    }
    best.1
}

/// It did not get there: the artist steps back to look at its hole.
fn miss(f: &mut Fight, k: usize, mut h: Hole) -> Hole {
    let (t, beat) = (f.t, f.rules.beat);
    h.own = true;
    let from = f.balls[k].p;
    // (not under the enemy: it would have to share)
    let lim = f.rules.a - 1.0;
    let foe = f.balls[1 - k].p;
    let gap = geom::sub(h.c, foe);
    if geom::norm(gap) < 1.6 {
        let out = if geom::norm(gap) > 0.1 {
            unit(gap)
        } else {
            unit(geom::sub(from, foe))
        };
        h.c = geom::add(foe, geom::scale(out, 1.6));
    }
    h.c = inside(h.c, lim);
    h.land = h.c;
    let c = h.c;
    f.ev("tbb_at", k as i64, vec![fv(c[0]), fv(c[1])]);
    h.way = Way::Back {
        from,
        t0: t,
        t1: super::hole::next_beat(f, k, t + 0.8 * beat),
    };
    h
}

/// How it walks while it drags the hole.
pub(super) fn want(f: &Fight, k: usize, v: &View) -> Option<Want> {
    let h = f.brain.trombone[k].hole?;
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    Some(match h.way {
        Way::Drag if (f.t - h.t0) / v.beat < PAINTED => still,
        Way::Drag | Way::Under { .. } => {
            let w = blocks::keep(v, 2.6, 0.7);
            Want {
                pace: w.pace.min(1.1),
                ..w
            }
        }
        _ => still,
    })
}
