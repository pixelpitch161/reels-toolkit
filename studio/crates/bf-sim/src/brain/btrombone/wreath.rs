//! BASS TROMBONE's level 2 special, CONDOLENCES.: a stone funeral wreath thrown over the enemy like a quoit. A ring of
//! shadow slides after the enemy ([`CHASE_V`] a second) and locks on beat [`LOCK`]; on beat [`LAND`] the wreath comes
//! down round the enemy (or on it, if only the rim meets it). Round the enemy it wobbles like a coin on a table, faster
//! and lower, and bumps it six times, stops dead, and claps flat on beat [`CLAP`]. The enemy drags it about for a while,
//! slowed, until it bursts. The second time it is over sooner; from the third on another wreath comes down on top of the
//! first ([`PLANS`]). Locked near a corner post, it lands round the post instead and hangs there.
//!
//! The enemy inside is dazed (it starts nothing) and kept near the wreath's middle until the clap, unless something else
//! holds or drives it; then the bumps miss it.
//!
//! Events: `gs_wreath` (which telling, when it locks, lands, claps and bursts, where the shadow starts x, y); `gs_ring`
//! (it locks: x, y, 1 if on a post); `gs_clonk` (it lands: x, y, 0 missed 1 round the enemy 2 its rim 3 a post);
//! `gs_bump` (which, x, y); `gs_second` (another one lands on top: x, y); `gs_clap` (x, y, 1 if it hurt); `gs_wdone`. Hits: `wreath`, `wobble`, `clap`.

use bf_core::event::Value;

use super::{TUNE, fv, held, iv, reachable, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 1.
pub const NAME: &str = "CONDOLENCES.";
/// Beats from the start to the lock, the landing, the clap and the burst.
pub const LOCK: f64 = 1.5;
pub const LAND: f64 = 2.0;
pub const CLAP: f64 = 5.0;
pub const END: f64 = 7.5;
/// The wreath: its middle ring's radius and how far the leaves reach to either side of it.
pub const RING: f64 = 1.22;
pub const LEAF: f64 = 0.38;
/// How a telling of it goes: the beats after the landing of its bumps (closer and closer), when a second wreath comes
/// down on top of the first, the beat of the clap and of the burst, and what the clap does.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub bumps: &'static [f64],
    pub second: Option<f64>,
    pub clap: f64,
    pub end: f64,
    dmg: f64,
}

/// The first telling, the second (over sooner), and every later one (two wreaths).
pub const PLANS: [Plan; 3] = [
    Plan {
        bumps: &[0.5, 1.0, 1.4, 1.75, 2.05, 2.3],
        second: None,
        clap: CLAP,
        end: END,
        dmg: 10.0,
    },
    Plan {
        bumps: &[0.5, 0.9, 1.2, 1.45],
        second: None,
        clap: CLAP - 1.0,
        end: END - 1.0,
        dmg: 12.2,
    },
    Plan {
        bumps: &[0.5, 0.9, 1.75, 2.05, 2.3],
        second: Some(1.5),
        clap: CLAP,
        end: END,
        dmg: 10.0,
    },
];
/// How fast its shadow follows.
const CHASE_V: f64 = 4.0;
/// How near a corner post the lock must be for the wreath to land round the post.
const POST_NEAR: f64 = 1.75;
/// Damage: the landing (the second one's too), a bump; the knock of the rim and of the clap.
const DMG_LAND: f64 = 3.3;
const DMG_BUMP: f64 = 1.1;
const KNOCK_RIM: f64 = 0.7;
/// How slow the enemy goes while it drags the wreath, and its daze each step inside.
const DRAG: f64 = 0.6;
const DAZE: f64 = 0.05;

/// How the wreath came down.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lie {
    /// Still in the air.
    Air,
    /// Round the enemy.
    Round,
    /// On the floor, round nothing (a miss, or its rim hit the enemy).
    Floor,
    /// Round a corner post.
    Post,
}

/// A CONDOLENCES. under way.
#[derive(Clone, Debug)]
pub struct Wreath {
    t0: f64,
    beat: f64,
    at: V2,
    locked: bool,
    post: bool,
    lie: Lie,
    bumped: usize,
    second: bool,
    clapped: bool,
    plan: Plan,
}

impl Wreath {
    /// Whether the thrower still stands by: until it has landed, and round the enemy until it has clapped. (On the very
    /// beat it lands it is still in the air here: no grave sets out then, whatever it lands on.)
    pub(super) fn flying(&self, t: f64) -> bool {
        match self.lie {
            Lie::Air => true,
            Lie::Round => t + 1e-6 < self.t0 + self.plan.clap * self.beat,
            Lie::Floor | Lie::Post => false,
        }
    }

    /// Whether it has not clapped yet (no other special starts before), or, for the monument, not burst: the enemy must
    /// not be put on it with a wreath round its neck.
    pub(super) fn closing(&self, t: f64, whole: bool) -> bool {
        let to = if whole { self.plan.end } else { self.plan.clap + 1.0 };
        t < self.t0 + to * self.beat && self.lie != Lie::Floor
    }
}

/// Starts one.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let s = &mut f.brain.btrombone[k];
    let telling = s.told[0];
    s.told[0] += 1;
    let plan = PLANS[telling.min(PLANS.len() - 1)];
    s.wreath = Some(Wreath {
        t0: t,
        beat,
        at: me,
        locked: false,
        post: false,
        lie: Lie::Air,
        bumped: 0,
        second: false,
        clapped: false,
        plan,
    });
    f.ev(
        "gs_wreath",
        k as i64,
        vec![
            iv(telling as i64),
            fv(t + LOCK * beat),
            fv(t + LAND * beat),
            fv(t + plan.clap * beat),
            fv(t + plan.end * beat),
            fv(me[0]),
            fv(me[1]),
        ],
    );
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut w) = f.brain.btrombone[k].wreath.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, w.beat);
    if f.winner.is_some() {
        return;
    }
    let foe = f.balls[o].p;
    let since = t + 1e-9 - w.t0;
    if !w.locked {
        let q = geom::sub(foe, w.at);
        let d = geom::norm(q);
        if d > 1e-9 {
            w.at = geom::add(w.at, geom::scale(q, (CHASE_V * dt / d).min(1.0)));
        }
        if since >= LOCK * beat {
            w.locked = true;
            // a corner post near enough: the wreath catches on it
            let post = f.rules.a + 0.24;
            let c = [post.copysign(w.at[0]), post.copysign(w.at[1])];
            if geom::norm(geom::sub(c, w.at)) < POST_NEAR {
                w.post = true;
                w.at = c;
            }
            f.ev(
                "gs_ring",
                k as i64,
                vec![fv(w.at[0]), fv(w.at[1]), iv(i64::from(w.post))],
            );
        }
    }
    if w.lie == Lie::Air && since >= LAND * beat {
        land(f, k, &mut w);
        if f.winner.is_some() {
            return;
        }
    }
    if w.lie == Lie::Round {
        inside(f, k, &mut w, since);
        if f.winner.is_some() {
            return;
        }
    }
    let end = match w.lie {
        Lie::Floor => LAND + 3.0,
        _ => w.plan.end,
    };
    if since >= end * beat {
        f.ev("gs_wdone", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.btrombone[k].wreath = Some(w);
}

/// It comes down: round the enemy, on it, round a post, or on the floor.
fn land(f: &mut Fight, k: usize, w: &mut Wreath) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let q = geom::sub(foe, w.at);
    let d = geom::norm(q);
    let r = radius(f, o);
    let ok = reachable(f, o);
    let how = if w.post {
        w.lie = Lie::Post;
        3
    } else if ok && d < RING - LEAF + 0.35 * r {
        w.lie = Lie::Round;
        1
    } else {
        w.lie = Lie::Floor;
        i64::from(ok && d < RING + LEAF + 0.6 * r) * 2
    };
    f.ev("gs_clonk", k as i64, vec![fv(w.at[0]), fv(w.at[1]), iv(how)]);
    if how == 1 || how == 2 {
        let hurt = f.damage(k, o, DMG_LAND * TUNE, "wreath", foe, 0);
        if hurt && how == 2 {
            f.knock(o, unit(q), KNOCK_RIM);
        }
    }
}

/// The enemy is inside: the bumps, the clap, the dragging.
fn inside(f: &mut Fight, k: usize, w: &mut Wreath, since: f64) {
    let o = 1 - k;
    let beat = w.beat;
    let ok = reachable(f, o);
    let caught = ok && !f.balls[o].air && !held(f, o) && !f.balls[o].walking;
    if since < w.plan.clap * beat {
        if caught {
            // it cannot get out: its middle stays inside the leaves
            let room = (RING - LEAF - 0.7 * radius(f, o)).max(0.12);
            let q = geom::sub(f.balls[o].p, w.at);
            let d = geom::norm(q);
            if d > room {
                f.balls[o].p = geom::add(w.at, geom::scale(q, room / d));
            }
            let b = &mut f.balls[o];
            b.stun = b.stun.max(DAZE);
            b.boost = b.boost.min(0.3);
        }
        if !w.second && w.plan.second.is_some_and(|b| since >= (LAND + b) * beat) {
            w.second = true;
            f.ev("gs_second", k as i64, vec![fv(w.at[0]), fv(w.at[1])]);
            if ok {
                let at = f.balls[o].p;
                f.damage(k, o, DMG_LAND * TUNE, "wreath", at, 1);
                if f.winner.is_some() {
                    return;
                }
            }
        }
        while w.bumped < w.plan.bumps.len() && since >= (LAND + w.plan.bumps[w.bumped]) * beat {
            let i = w.bumped;
            w.bumped += 1;
            f.ev("gs_bump", k as i64, vec![iv(i as i64), fv(w.at[0]), fv(w.at[1])]);
            if ok {
                let at = f.balls[o].p;
                f.damage(k, o, DMG_BUMP * TUNE, "wobble", at, i as i64);
                if f.winner.is_some() {
                    return;
                }
            }
        }
        return;
    }
    if !w.clapped {
        w.clapped = true;
        let at = f.balls[o].p;
        let hurt = ok && f.damage(k, o, w.plan.dmg * TUNE, "clap", at, 0);
        f.ev("gs_clap", k as i64, vec![fv(w.at[0]), fv(w.at[1]), iv(i64::from(hurt))]);
    }
    if ok {
        // it drags the wreath along
        w.at = f.balls[o].p;
        let b = &mut f.balls[o];
        if b.slow <= 0.05 {
            b.slow = 0.05;
            b.slow_mult = DRAG;
        }
    }
}
