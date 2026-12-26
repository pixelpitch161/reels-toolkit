//! Its level 2 special, FACEPALM (8 beats and a late coconut): a palm tree shoots up beside the enemy. The Ukulele, its leash
//! round the crown, surfs away from it and bends it down in four notches; the shadow of the crown, a hand, follows the enemy
//! and locks with the last. It lets go: SMACK. The tree springs up, a coconut falls on the enemy. And on the next bar's first
//! beat the other one falls on the Ukulele.
//!
//! Events: `ukp_start` (when, the root x, y, the beat); `ukp_notch` (which, the Ukulele's x, y); `ukp_lock` (x, y, when it
//! smacks, 1 if the leash slipped); `ukp_smack` (x, y, 1 if it hit); `ukp_nut` (x, y, when, whom); `ukp_tok` (x, y, whom, 1 if
//! it hit); `ukp_end`. Its shadow is `uk_pose`'s spot. Hits: `palm`, `coconut`.

use bf_core::dmath;
use bf_core::event::Value;

use super::{
    BACK, Clock, D2, Does, FLOAT, HEAVY, clamp, force, free, from_screen, fv, geom, hands_off, inside, iv, lost, nudge,
    on_beat, on_screen, release, seat, side_of, sway, take_whole, unit,
};
use crate::fight::{Fight, radius};
use crate::geom::V2;

/// Beats from its start: the four notches, the smack, the enemy is up again, coconut one, coconut two, the end of the move.
pub const NOTCHES: [f64; 4] = [1.0, 2.0, 3.0, 3.5];
pub const SMACK: f64 = 4.0;
pub const UP: f64 = 5.5;
pub const NUT: f64 = 6.0;
pub const NUT2: f64 = 8.0;
const OVER: f64 = 7.4;
/// How far beside the enemy the tree stands (ring units), and how near a rope it may.
const BESIDE: f64 = 2.44;
const EDGE: f64 = 0.35;
/// How fast the shadow follows: out and in (ring units a second), and round the tree (radians a second); how near and how far
/// from the root it can be; how near the trunk nobody gets.
const CHASE: f64 = 3.2;
const ROUND: f64 = 3.8;
const REACH: (f64, f64) = (1.15, 3.6);
const TRUNK: f64 = 0.7;
/// How far ahead of the enemy it aims in the end, in beats of its way.
const LEAD: f64 = 0.4;
/// How near the shadow's middle the enemy is hit, and by a coconut.
const HAND: f64 = 1.1;
const TOK: f64 = 0.65;
/// How far from the root the Ukulele is after each notch.
const PULL: [f64; 5] = [0.7, 1.15, 1.6, 2.0, 2.3];
const DMG_PALM: f64 = 11.0;
const DMG_NUT: f64 = 2.0;

/// A FACEPALM under way.
#[derive(Clone, Copy, Debug)]
pub struct Palm {
    c: Clock,
    root: V2,
    /// Where the shadow is.
    aim: V2,
    done: usize,
    /// When it smacks (beats), and whether the leash slipped.
    smack: f64,
    slipped: bool,
    nut: Option<V2>,
}

/// Where the tree can stand: beside the enemy, toward the ring's middle; swung toward mid-height off the ropes.
fn root_for(f: &Fight, foe: V2) -> V2 {
    let (x, y) = on_screen(foe);
    let lim = f.rules.a - EDGE;
    let side = if x > 0.0 { -1.0 } else { 1.0 };
    for n in 0..=6 {
        let a = f64::from(n) * 15.0f64.to_radians();
        let down = if y > 0.0 { -1.0 } else { 1.0 };
        let p = from_screen(x + side * BESIDE * dmath::cos(a), y + down * BESIDE * dmath::sin(a));
        if p[0].abs() <= lim && p[1].abs() <= lim {
            return p;
        }
    }
    inside(from_screen(x + side * BESIDE, y), lim)
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let foe = f.balls[1 - k].p;
    let root = root_for(f, foe);
    f.brain.ukulele[k].spot = foe;
    f.brain.ukulele[k].palm = Some(Palm {
        c: Clock::new(t0),
        root,
        aim: foe,
        done: 0,
        smack: SMACK,
        slipped: false,
        nut: None,
    });
    let beat = f.rules.beat;
    f.ev("ukp_start", k as i64, vec![fv(t0), fv(root[0]), fv(root[1]), fv(beat)]);
}

/// Where the shadow is a moment later: it goes round the tree after the enemy, so that the tree is always between it and the
/// Ukulele, which holds the other end.
fn follow(d: &Palm, foe: V2, dt: f64) -> V2 {
    let polar = |p: V2| {
        let r = geom::sub(p, d.root);
        (geom::norm(r), dmath::atan2(r[1], r[0]))
    };
    let ((r, a), (r1, a1)) = (polar(d.aim), polar(foe));
    let mut turn = (a1 - a).rem_euclid(dmath::TAU);
    if turn > dmath::PI {
        turn -= dmath::TAU;
    }
    let a = a + clamp(turn, -ROUND * dt, ROUND * dt);
    let to = clamp(r1, REACH.0, REACH.1);
    let r = r + clamp(to - r, -CHASE * dt, CHASE * dt);
    geom::add(d.root, [r * dmath::cos(a), r * dmath::sin(a)])
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, hurt: f64) {
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let Some(mut d) = f.brain.ukulele[k].palm else {
        return;
    };
    if lost(f, k) {
        end(f, k);
        return;
    }
    let since = d.c.since(t, beat);
    let due = |b: f64| since + 1e-9 >= b;
    let foe = f.balls[o].p;
    // the Ukulele: away from the shadow, a notch a beat
    let n = NOTCHES.iter().filter(|b| since >= **b - 0.25).count();
    let u = NOTCHES
        .get(n.wrapping_sub(1))
        .map_or(1.0, |b| clamp((since - b + 0.25) / 0.25, 0.0, 1.0));
    let was = PULL[n.saturating_sub(1)];
    let far = was + (PULL[n] - was) * u;
    let lim = f.rules.a - radius(f, k);
    let at = inside(geom::sub(d.root, geom::scale(unit(geom::sub(d.aim, d.root)), far)), lim);
    seat(f, k, 30_000, at, FLOAT, 0.7, true);
    if since < d.smack - 0.5 {
        // the shadow goes after it; toward the end to where it will be when the hand comes down
        let ahead = LEAD * beat * clamp(since - d.smack + 1.5, 0.0, 1.0);
        let b = &f.balls[o];
        let v = if b.carried || b.held { [0.0; 2] } else { b.v };
        let to = inside(geom::add(foe, geom::scale(v, ahead)), f.rules.a - radius(f, o));
        d.aim = follow(&d, to, dt);
        f.brain.ukulele[k].spot = d.aim;
        if hurt >= HEAVY && since > 0.9 && !d.slipped && since < 2.9 {
            // the leash slips: it smacks a beat later, half as hard
            d.slipped = true;
            d.smack = since.floor() + 1.0;
            if d.smack - since < 0.5 {
                d.smack += 1.0;
            }
        }
    }
    // (nobody walks through a tree)
    let out = geom::sub(foe, d.root);
    let near = geom::norm(out);
    if near < TRUNK && since > 0.3 {
        nudge(f, k, geom::scale(unit(out), (TRUNK - near).min(6.0 * dt)));
    }
    let p = f.balls[k].p;
    match d.done {
        i @ 0..=3 if due(NOTCHES[i]) && !d.slipped => {
            f.ev("ukp_notch", k as i64, vec![iv(i as i64), fv(p[0]), fv(p[1])]);
            d.done += 1;
            if d.done == 4 {
                lock(f, k, &d);
            }
        }
        0..=3 if d.slipped && due(d.smack - 0.5) => {
            d.done = 4;
            lock(f, k, &d);
        }
        4 if due(d.smack) => {
            let hit = geom::norm(geom::sub(foe, d.aim)) < HAND + (radius(f, o) - f.rules.r).max(0.0) && free(f, k);
            f.ev(
                "ukp_smack",
                k as i64,
                vec![fv(d.aim[0]), fv(d.aim[1]), iv(i64::from(hit))],
            );
            if hit {
                let dmg = DMG_PALM * if d.slipped { 0.5 } else { 1.0 } * sway(f) * force(f, k);
                f.damage(k, o, dmg, "palm", foe, 0);
                hands_off(f, o);
                f.balls[o].boost = 0.0;
                f.balls[o].slow = 0.0;
                f.brain.ukulele[k].does = Does::Flat;
                take_whole(f, k, foe);
            }
            d.done = 5;
        }
        5 => {
            if f.brain.ukulele[k].foe.is_some() {
                take_whole(f, k, foe);
                if due(UP) || super::gripped(f, o) {
                    release(f, k, geom::sub(foe, d.root), 0.0);
                }
            }
            if d.nut.is_none() && due(NUT - 0.5) {
                nut(f, k, &mut d, foe, NUT, o);
            }
            if due(NUT) {
                tok(f, k, &d, o);
                d.nut = None;
                d.done = 6;
            }
        }
        6 if due(OVER) => {
            let at = f.balls[k].p;
            // (the second one is the picture's: it falls on the Ukulele on the next bar's first beat)
            nut(f, k, &mut d, at, NUT2, k);
            end(f, k);
            return;
        }
        _ => {}
    }
    if due(UP) && on_screen(foe).1 > -0.7 {
        nudge(f, k, geom::scale(D2, -BACK * dt / beat));
    }
    f.brain.ukulele[k].palm = Some(d);
}

fn lock(f: &mut Fight, k: usize, d: &Palm) {
    let at = d.c.t0 + d.smack * f.rules.beat;
    f.ev(
        "ukp_lock",
        k as i64,
        vec![fv(d.aim[0]), fv(d.aim[1]), fv(at), iv(i64::from(d.slipped))],
    );
    super::tells::publish(
        f,
        k,
        super::Shape::Circle {
            c: d.aim,
            r: HAND - 0.2,
        },
        at,
    );
}

/// A coconut has been let go: on whom, and when it is there.
fn nut(f: &mut Fight, k: usize, d: &mut Palm, at: V2, b: f64, who: usize) {
    d.nut = Some(at);
    let when = d.c.t0 + b * f.rules.beat;
    f.ev(
        "ukp_nut",
        k as i64,
        vec![fv(at[0]), fv(at[1]), fv(when), iv(who as i64)],
    );
}

fn tok(f: &mut Fight, k: usize, d: &Palm, who: usize) {
    let Some(at) = d.nut else { return };
    let p = f.balls[who].p;
    let hit = geom::norm(geom::sub(p, at)) < TOK + (radius(f, who) - f.rules.r).max(0.0) && !super::gripped(f, who);
    f.ev(
        "ukp_tok",
        k as i64,
        vec![fv(at[0]), fv(at[1]), iv(who as i64), iv(i64::from(hit))],
    );
    if hit {
        f.damage(k, who, DMG_NUT * force(f, k), "coconut", at, 0);
    }
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    if f.brain.ukulele[k].foe.is_some() {
        release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p), 0.0);
    }
    let next = f.brain.ukulele[k].waves.rem_euclid(3);
    let side = side_of(f, k, next);
    let s = &mut f.brain.ukulele[k];
    s.palm = None;
    s.side = side;
    f.ev("ukp_end", k as i64, Vec::<Value>::new());
}
