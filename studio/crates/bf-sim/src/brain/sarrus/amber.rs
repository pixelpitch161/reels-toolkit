//! SARRUSOPHONE's level 3 special, **STUCK IN AMBER**: the T. rex, its mouth full of old tree resin, slings a drop of
//! it at where the enemy is heading. SPLAT: it sets round the enemy, hard. The T. rex walks up, pushes the block with
//! its tiny arms (nothing), pats it (nothing), thinks, turns its back, looks over its shoulder and winds up its tail.
//! WHACK: the block slides to the ropes, cracks, and comes straight back. With [`ENOUGH`] tail bones a second WHACK
//! bursts it; with fewer the tail misses, and the block scoops the T. rex up and carries it to the far rope, where it
//! bursts all the same. A drop that misses sets into an empty lump, which gets the same WHACK and hurts half as much if
//! it finds the enemy on its way.
//!
//! It takes the parent's whole body from the first beat to the last. The enemy in the amber is held (`Ball::held`: the
//! fight does not move it) and starts nothing of its own. Anything that takes hold of the T. rex breaks it off.
//!
//! Events: `sx_drool` (when it slings), `sx_sling` (to x, y, when it lands), `sx_amber` (x, y, 1 if it caught the
//! enemy), `sx_push` (0 the push, 1 and 2 the pats), `sx_turn` (its back is turned; when it whacks; which way round),
//! `sx_whack` (from x, y, to x, y, when it is there, tail bones; 1 the second), `sx_rebound` (the rope: x, y, back to x,
//! y, when), `sx_scoop` (from x, y, to x, y, when), `sx_burst` (x, y, 1 with the enemy in it), `sx_unstuck` (broken off).
//! Hits: `amber`, `whack`, `crack`, `burst`, `lump`.

use super::{ROOT, TUNE, U, ang, between, face, fling, free, fv, guess, inside, iv, pluck, tells, unit};
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};

/// Beats from the start: when it locks where it slings, when the drop lands, its strides' landings, the push and the
/// pats, when it turns its back, when the tail lands; then a beat to the rope, a beat back, a beat to the far rope.
const AIM: f64 = 1.3;
const LAND: f64 = 2.0;
const WALK: [f64; 2] = [2.5, 3.0];
const PUSH: [f64; 3] = [3.5, 4.0, 4.5];
const TURN: f64 = 5.0;
const WHACK: f64 = 6.0;
const SLIDE: f64 = 1.0;
/// How near the drop must land to stick.
const CATCH: f64 = 0.95;
/// Where it stands to push: from the block's middle.
const REACH: f64 = 1.55;
/// Half the block, for the ropes.
const BLOCK: f64 = 0.85;
/// The tail bones that make a second WHACK.
pub const ENOUGH: usize = 4;
const DMG_AMBER: f64 = 3.0 * TUNE;
const DMG_WHACK: f64 = 6.0 * TUNE;
const DMG_WHACK_BONE: f64 = 1.0 * TUNE;
const DMG_CRACK: f64 = 4.0 * TUNE;
const DMG_BURST: f64 = 10.0 * TUNE;
const KNOCK_BURST: f64 = 1.3;
const DAZE: f64 = 0.05;

/// Where the block is on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Nothing slung yet; the drop in the air; set.
    Sling,
    Air {
        t1: f64,
    },
    Set,
    /// Sliding: the way out, back, or with the T. rex on it.
    Out {
        t0: f64,
        t1: f64,
    },
    Back {
        t0: f64,
        t1: f64,
    },
    Ride {
        t0: f64,
        t1: f64,
    },
}

/// The amber.
#[derive(Clone, Debug)]
pub struct Amber {
    t0: f64,
    stage: Stage,
    /// The block, where it slides from and to, and the way it is whacked.
    at: V2,
    from: V2,
    to: V2,
    way: V2,
    /// The enemy is in it.
    caught: bool,
    /// How much of its show is done: strides, pushes, the turn.
    walked: usize,
    pushed: usize,
    turned: Option<f64>,
    /// A lump has hurt someone.
    hurt: bool,
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    super::stop(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    f.brain.sarrus[k].drooled = true;
    f.brain.sarrus[k].amber = Some(Amber {
        t0: t,
        stage: Stage::Sling,
        at: me,
        from: me,
        to: me,
        way: U,
        caught: false,
        walked: 0,
        pushed: 0,
        turned: None,
        hurt: false,
    });
    f.ev("sx_drool", k as i64, vec![fv(t + AIM * beat)]);
}

/// The enemy in the block goes where the block goes.
fn hold(f: &mut Fight, o: usize, at: V2) {
    pluck(f, o);
    quiet(f, o);
    let b = &mut f.balls[o];
    b.held = true;
    b.p = at;
    b.boost = 0.0;
    b.stun = b.stun.max(DAZE);
}

/// Stuck in the block, a TUBA swallows nobody and a CELLO takes nobody in its arms.
fn quiet(f: &mut Fight, o: usize) {
    if f.swallow.sw[o].as_ref().is_some_and(|s| !s.caught) {
        f.swallow.sw[o] = None;
    }
    if !f.balls[o].grabbed {
        f.grapple.gr[o] = None;
    }
}

fn let_go(f: &mut Fight, o: usize, way: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    b.stun = 0.0;
    b.v = geom::scale(unit(way), v);
}

/// It is over; `s` is not put back.
fn done(f: &mut Fight, k: usize) {
    let t = f.t;
    let s = &mut f.brain.sarrus[k];
    s.t_done = t;
    s.stride = None;
}

/// The block bursts at `s.at`.
fn burst(f: &mut Fight, k: usize, s: &Amber, way: V2) {
    let o = 1 - k;
    f.ev(
        "sx_burst",
        k as i64,
        vec![fv(s.at[0]), fv(s.at[1]), iv(i64::from(s.caught))],
    );
    if s.caught {
        let_go(f, o, way);
        if f.damage(k, o, DMG_BURST, "burst", s.at, 0) {
            fling(f, o, way, KNOCK_BURST);
        }
    }
}

/// How far the block can slide from `at` along `w`.
fn run(f: &Fight, at: V2, w: V2) -> f64 {
    let lim = f.rules.a - BLOCK;
    let mut far = f64::MAX;
    for ax in 0..2 {
        if w[ax].abs() > 1e-6 {
            far = far.min((lim.copysign(w[ax]) - at[ax]) / w[ax]);
        }
    }
    far.max(0.0)
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut s) = f.brain.sarrus[k].amber.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let x = (t - s.t0) / beat + 1e-9;
    // something took hold of the T. rex, or the enemy went out of the block some other way
    let gone = s.caught && (f.balls[o].grabbed || f.balls[o].pinned || f.balls[o].smashed > 0.0);
    if s.caught {
        // whoever sits in the block cannot daze it by bumping into it
        f.balls[k].stun = 0.0;
        quiet(f, o);
    }
    if super::stopped(f, k) || stunned(f, k) || gone {
        if s.caught {
            let_go(f, o, s.way);
        }
        f.ev("sx_unstuck", k as i64, vec![fv(s.at[0]), fv(s.at[1])]);
        done(f, k);
        return;
    }
    // its feet are planted: a light knock does not move it
    f.balls[k].boost = 0.0;
    super::tread(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    match s.stage {
        Stage::Sling => {
            face(f, k, ang(geom::sub(guess(f, o, 0.3), me)), 8.0, dt);
            if x >= AIM {
                let t1 = s.t0 + LAND * beat;
                s.at = inside(f, guess(f, o, t1 - t), BLOCK);
                s.stage = Stage::Air { t1 };
                f.ev("sx_sling", k as i64, vec![fv(s.at[0]), fv(s.at[1]), fv(t1)]);
                tells::publish(f, k, tells::Shape::Circle { c: s.at, r: 1.0 }, t1);
            }
        }
        Stage::Air { t1 } => {
            if t + 1e-9 >= t1 {
                s.caught = geom::norm(geom::sub(foe, s.at)) < CATCH + 0.25 * radius(f, o) && free(f, o);
                f.ev(
                    "sx_amber",
                    k as i64,
                    vec![fv(s.at[0]), fv(s.at[1]), iv(i64::from(s.caught))],
                );
                if s.caught {
                    let to = s.at;
                    hold(f, o, to);
                    f.damage(k, o, DMG_AMBER, "amber", to, 0);
                }
                s.stage = Stage::Set;
                // it whacks it across the screen, the longer way, or the way it stands to it already
                let score = |w: V2| run(f, s.at, w).min(4.0) + 0.7 * geom::dot(w, unit(geom::sub(s.at, me)));
                let left = geom::scale(U, -1.0);
                s.way = if score(U) >= score(left) { U } else { left };
            }
        }
        Stage::Set => {
            // up to it, round it if it must
            if s.walked < 2 && x >= LAND + 0.5 * s.walked as f64 {
                let spot = inside(f, geom::sub(s.at, geom::scale(s.way, REACH)), 0.62);
                let to = if s.walked == 0 {
                    let mid = between(me, spot, 0.55);
                    let gap = geom::sub(mid, s.at);
                    if geom::norm(gap) < 1.35 {
                        geom::add(s.at, geom::scale(unit(gap), 1.35))
                    } else {
                        mid
                    }
                } else {
                    spot
                };
                let to = inside(f, to, 0.62);
                super::set_out(f, k, to, s.t0 + WALK[s.walked] * beat, false);
                s.walked += 1;
            }
            let turned = s.turned.is_some();
            if !turned {
                face(f, k, ang(geom::sub(s.at, me)), 9.0, dt);
            }
            while s.pushed < 3 && x >= PUSH[s.pushed] {
                f.ev("sx_push", k as i64, vec![iv(s.pushed as i64)]);
                s.pushed += 1;
            }
            if !turned && x >= TURN {
                let th = f.balls[k].th;
                s.turned = Some(th);
                f.ev("sx_turn", k as i64, vec![fv(s.t0 + WHACK * beat), iv(1)]);
            }
            if let Some(th) = s.turned {
                // round it goes: its back to the block, then the tail comes
                let u = ((x - TURN) / (WHACK - TURN)).min(1.0);
                f.balls[k].th = geom::wrap(th + super::smooth((u / 0.45).min(1.0)) * std::f64::consts::PI);
            }
            if x >= WHACK {
                whack(f, k, &mut s, false);
            }
        }
        Stage::Out { t0, t1 } => {
            slide(f, k, &mut s, t0, t1);
            if t + 1e-9 >= t1 {
                if !s.caught {
                    burst(f, k, &s, s.way);
                    done(f, k);
                    return;
                }
                f.damage(k, o, DMG_CRACK, "crack", s.at, 0);
                // back it comes, straight at the T. rex
                let tail = geom::add(f.balls[k].p, geom::scale(s.way, ROOT + 0.9));
                let to = inside(f, tail, BLOCK);
                s.from = s.at;
                s.to = to;
                let t2 = t1 + SLIDE * beat;
                s.stage = Stage::Back { t0: t1, t1: t2 };
                f.ev(
                    "sx_rebound",
                    k as i64,
                    vec![fv(s.from[0]), fv(s.from[1]), fv(to[0]), fv(to[1]), fv(t2)],
                );
            }
        }
        Stage::Back { t0, t1 } => {
            slide(f, k, &mut s, t0, t1);
            if t + 1e-9 >= t1 {
                if f.brain.sarrus[k].bones >= ENOUGH || f.brain.sarrus[k].alive {
                    whack(f, k, &mut s, true);
                    let w = s.way;
                    burst(f, k, &s, w);
                    done(f, k);
                    return;
                }
                // the tail is too short: it is scooped up and carried off
                let back = geom::scale(s.way, -1.0);
                let far = run(f, s.at, back);
                s.from = s.at;
                s.to = geom::add(s.at, geom::scale(back, far));
                let t2 = t1 + SLIDE * beat;
                s.stage = Stage::Ride { t0: t1, t1: t2 };
                f.ev(
                    "sx_scoop",
                    k as i64,
                    vec![fv(s.from[0]), fv(s.from[1]), fv(s.to[0]), fv(s.to[1]), fv(t2)],
                );
            }
        }
        Stage::Ride { t0, t1 } => {
            slide(f, k, &mut s, t0, t1);
            // it lies across the front of the block
            let p = inside(f, geom::sub(s.at, geom::scale(s.way, 0.55)), 0.62);
            f.balls[k].p = p;
            if t + 1e-9 >= t1 {
                let w = s.way;
                burst(f, k, &s, w);
                done(f, k);
                f.brain.sarrus[k].act = super::Act::Down { t1: t + beat };
                return;
            }
        }
    }
    f.brain.sarrus[k].amber = Some(s);
}

/// The tail lands on the block: off it goes to the rope.
fn whack(f: &mut Fight, k: usize, s: &mut Amber, second: bool) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let n = f.brain.sarrus[k].bones;
    let far = run(f, s.at, s.way);
    s.from = s.at;
    s.to = geom::add(s.at, geom::scale(s.way, far));
    let t1 = t + SLIDE * beat;
    f.ev(
        "sx_whack",
        k as i64,
        vec![
            fv(s.from[0]),
            fv(s.from[1]),
            fv(s.to[0]),
            fv(s.to[1]),
            fv(t1),
            iv(n as i64),
            iv(i64::from(second)),
        ],
    );
    if !second {
        if s.caught {
            f.damage(k, o, DMG_WHACK + DMG_WHACK_BONE * n as f64, "whack", s.at, 0);
        }
        s.stage = Stage::Out { t0: t, t1 };
    }
}

/// The block on its way, with whatever is in it; an empty one hurts who it meets.
fn slide(f: &mut Fight, k: usize, s: &mut Amber, t0: f64, t1: f64) {
    let o = 1 - k;
    let u = ((f.t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
    // fast off the tail, slower to the rope
    let e = 1.0 - (1.0 - u) * (1.0 - 0.6 * u);
    s.at = between(s.from, s.to, e);
    if s.caught {
        let at = s.at;
        hold(f, o, at);
        return;
    }
    let q = geom::sub(f.balls[o].p, s.at);
    if !s.hurt && geom::norm(q) < 0.65 + radius(f, o) && !f.balls[o].held {
        s.hurt = true;
        let n = f.brain.sarrus[k].bones as f64;
        let at = geom::add(s.at, geom::scale(unit(q), 0.6));
        if f.damage(k, o, 0.5 * (DMG_WHACK + DMG_WHACK_BONE * n), "lump", at, 0) {
            let w = geom::add(unit(q), geom::scale(s.way, 0.8));
            fling(f, o, w, 1.0);
        }
    }
}
