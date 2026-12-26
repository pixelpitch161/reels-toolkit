//! TENOR SAX, second form, its low special: **MINE NOW**. It turns its back on the enemy, runs to the front rope, reaches over
//! it and down to the score board, and takes the enemy's HEALTH BAR: a screw, another screw, SPROING. The thing is too
//! long for the ropes (bonk, bonk; it turns its head sideways). Then it hits them with it, twice, and each time a lit piece
//! flies off, which is what it cost. Then the enemy gets hold of the other end; it looks at YOU; and for the first time in
//! its life it lets go. SNAP. The outer half flies home and hangs there crooked on one screw to the end of the fight; the
//! inner half it keeps, and hits with that from now on ([`State::half`]).
//!
//! From the turn to the ropes until the bar is through them a hit counts [`BUSY`] of what it would, and nothing moves it.
//!
//! Events: `tn_mine`, `tn_grab`, `tn_screw`, `tn_rip`, `tn_bonk`, `tn_name`, `tn_wind` and `tn_whack` (kind 3), `tn_piece`,
//! `tn_grip`, `tn_look`, `tn_letgo`, `tn_half`. Hits: `bar`, `snap`.

use bf_core::event::Value;

use super::{
    REACH_BAR, State, TUNE, View, Want, ang, fling, free, fv, go, halt, inside, iv, keep, moved, next, now, stopped,
    stow, strip, unit, when,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Where it stands to reach the enemy's bar when the enemy is on the right (on the left it is the other way round).
const SPOT: V2 = [2.28, 1.72];
/// Beats: the least from the start to the beak on the bar, then to the screws, the rip, the two bonks, and the turn.
const RUN: f64 = 1.6;
const SCREWS: [f64; 2] = [1.0, 1.5];
const RIP: f64 = 2.0;
const BONKS: [f64; 2] = [2.5, 3.0];
const TURNED: f64 = 3.4;
/// Beats it takes to shake itself when something has held it, before it sets out again.
const SHAKE: f64 = 0.4;
/// How fast it runs there (units a second, at most).
const FAST: f64 = 6.5;
/// The blows with the whole bar, how long it waits for each at most (beats), and how long one is wound up.
const BLOWS: usize = 2;
const WAIT: f64 = 5.0;
const WIND: f64 = 0.6;
/// The pull: beats, from which one it looks at YOU, and how far apart they stand.
const PULL: f64 = 2.0;
const LOOK: f64 = 0.75;
const LENGTH: f64 = 2.7;
/// Beats they take to step apart.
const STEP: f64 = 0.4;
/// How much of a hit counts until the bar is through the ropes, and while they pull.
const BUSY: f64 = 0.35;
const DMG_BAR: f64 = 11.0 * TUNE;
const DMG_SNAP: f64 = 20.0 * TUNE;
const KNOCK_BAR: f64 = 0.85;
const KNOCK_SNAP: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// To the ropes.
    Run { from: V2, t0: f64, grab: f64 },
    /// At the bar since `grab`; how many of the steps (grab, screws, rip, bonks) are done.
    At { grab: f64, done: usize },
    /// After them with it since beat `n0`; `wind`: the blow lands then, from that side.
    Swing {
        n0: f64,
        blow: usize,
        wind: Option<(f64, f64)>,
    },
    /// Both have an end.
    Grip {
        t0: f64,
        t1: f64,
        looked: bool,
        from: [V2; 2],
        to: [V2; 2],
    },
}

/// The bar.
#[derive(Clone, Debug)]
pub struct Mine {
    stage: Stage,
    spot: V2,
}

/// How much of a hit counts just now.
pub(super) fn guard(s: &State) -> f64 {
    match &s.mine {
        Some(Mine {
            stage: Stage::Swing { .. },
            ..
        })
        | None => 1.0,
        Some(_) => BUSY,
    }
}

/// Whether the enemy has the other end of the bar, or it has its back to the ring: their specials wait.
pub(super) fn grips(s: &State) -> bool {
    s.mine.as_ref().is_some_and(|m| !matches!(m.stage, Stage::Swing { .. }))
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    if f.brain.tenor[k].mine.is_some() || f.brain.tenor[k].half {
        return;
    }
    halt(f, k);
    stow(f, k);
    let spot = if k == 0 { SPOT } else { [SPOT[1], SPOT[0]] };
    let stage = set_out(f, k, spot);
    f.brain.tenor[k].mine = Some(Mine { stage, spot });
}

/// It turns its back and runs.
fn set_out(f: &mut Fight, k: usize, spot: V2) -> Stage {
    let from = f.balls[k].p;
    let run = geom::norm(geom::sub(spot, from)) / FAST / f.rules.beat + 0.35;
    let grab = when(f, next(f, run.max(RUN)) as f64);
    f.ev("tn_mine", k as i64, vec![fv(spot[0]), fv(spot[1]), fv(grab)]);
    Stage::Run { from, t0: f.t, grab }
}

/// Nothing moves the goose from `p`, and whoever stands there is shouldered aside.
fn plant(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let b = &mut f.balls[k];
    b.p = p;
    b.boost = 0.0;
    b.stun = 0.0;
    moved(f, k, true);
    let r = radius(f, k) + radius(f, o);
    let q = geom::sub(f.balls[o].p, p);
    if geom::norm(q) < r && free(f, o) {
        let to = geom::add(p, geom::scale(unit(q), r));
        f.balls[o].p = inside(f, to, radius(f, o));
    }
}

pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.tenor[k].mine.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let due = |t1: f64| t + 1e-9 >= t1;
    if stopped(f, k) {
        // held by something: once it is free it starts for the ropes again, if it was not through them
        moved(f, k, false);
        if let Stage::Run { .. } | Stage::At { done: 0..=3, .. } = s.stage {
            s.stage = Stage::Run {
                from: f.balls[k].p,
                t0: t + SHAKE * beat,
                grab: f64::NEG_INFINITY,
            };
        }
        f.brain.tenor[k].mine = Some(s);
        return;
    }
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    match s.stage {
        Stage::Run { from, t0, grab } => {
            if grab < t0 {
                // (some holds let go and take hold again: only when it is really free)
                if due(t0) {
                    s.stage = set_out(f, k, s.spot);
                }
            } else {
                // there a moment before the beat
                let u = ((t - t0) / (grab - 0.3 * beat - t0).max(1e-6)).clamp(0.0, 1.0);
                plant(f, k, super::between(from, s.spot, super::smooth(u)));
                if u < 1.0 {
                    f.balls[k].th = ang(geom::sub(s.spot, me));
                }
                if due(grab) {
                    s.stage = Stage::At { grab, done: 0 };
                }
            }
        }
        Stage::At { grab, mut done } => {
            plant(f, k, s.spot);
            f.balls[k].th = ang([1.0, 1.0]);
            let steps = [0.0, SCREWS[0], SCREWS[1], RIP, BONKS[0], BONKS[1], TURNED];
            while done < steps.len() && due(grab + steps[done] * beat) {
                match done {
                    0 => f.ev("tn_grab", k as i64, Vec::<Value>::new()),
                    1 | 2 => f.ev("tn_screw", k as i64, vec![iv(done as i64)]),
                    3 => {
                        f.ev("tn_rip", k as i64, Vec::<Value>::new());
                        strip(f, k);
                    }
                    4 | 5 => f.ev("tn_bonk", k as i64, vec![iv(done as i64 - 3)]),
                    _ => {}
                }
                done += 1;
            }
            s.stage = if done == steps.len() {
                moved(f, k, false);
                Stage::Swing {
                    n0: now(f),
                    blow: 0,
                    wind: None,
                }
            } else {
                Stage::At { grab, done }
            };
        }
        Stage::Swing { n0, blow, wind } => {
            s.stage = swing(f, k, n0, blow, wind);
            if matches!(s.stage, Stage::Swing { blow, .. } if blow > BLOWS) {
                // they were nowhere to be found: it breaks over its own back
                half(f, k, me);
                return;
            }
        }
        Stage::Grip {
            t0,
            t1,
            looked,
            from,
            to,
        } => {
            // both lean back, further and further
            let w = unit(geom::sub(to[1], to[0]));
            let back = geom::scale(w, 0.2 * (t - t0) / (t1 - t0));
            let u = super::smooth((t - t0) / (STEP * beat));
            let [mine, theirs] = [0, 1].map(|i| super::between(from[i], to[i], u));
            let mine = inside(f, geom::sub(mine, back), radius(f, k));
            let b = &mut f.balls[k];
            b.p = mine;
            b.boost = 0.0;
            b.stun = 0.0;
            b.th = ang(w);
            moved(f, k, true);
            keep(f, o, geom::add(theirs, back));
            let look = !looked && t >= t0 + LOOK * beat;
            if look {
                f.ev("tn_look", k as i64, vec![fv(t1)]);
            }
            s.stage = Stage::Grip {
                t0,
                t1,
                looked: looked || look,
                from,
                to,
            };
            if !free(f, o) {
                half(f, k, me);
                return;
            }
            if due(t1) {
                f.ev("tn_letgo", k as i64, Vec::<Value>::new());
                let w = unit(geom::sub(foe, me));
                let at = geom::sub(foe, geom::scale(w, radius(f, o)));
                let dmg = super::dice(f, DMG_SNAP);
                if f.damage(k, o, dmg, "snap", at, 0) {
                    fling(f, o, w, KNOCK_SNAP);
                }
                half(f, k, at);
                return;
            }
        }
    }
    f.brain.tenor[k].mine = Some(s);
}

/// After them with the whole bar.
fn swing(f: &mut Fight, k: usize, n0: f64, blow: usize, wind: Option<(f64, f64)>) -> Stage {
    let o = 1 - k;
    let (t, beat, x) = (f.t, f.rules.beat, now(f));
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let q = geom::sub(foe, me);
    let (d, u) = (geom::norm(q), unit(q));
    f.balls[k].th = ang(q);
    let late = x > n0 + WAIT;
    if let Some((t1, side)) = wind {
        if t + 1e-9 < t1 {
            return Stage::Swing { n0, blow, wind };
        }
        let on = d <= REACH_BAR + 0.1 && !super::gone_from(f, o);
        let at = if on {
            geom::sub(foe, geom::scale(u, radius(f, o)))
        } else {
            inside(f, geom::add(me, geom::scale(u, REACH_BAR.min(d))), 0.2)
        };
        let was = f.balls[o].hp;
        let dmg = super::dice(f, DMG_BAR);
        let hurt = on && f.damage(k, o, dmg, "bar", at, 0);
        let hit = if !on {
            0
        } else if hurt {
            1
        } else {
            2
        };
        f.ev(
            "tn_whack",
            k as i64,
            vec![iv(3), iv(hit), fv(at[0]), fv(at[1]), iv(2), iv(0), fv(side)],
        );
        if hurt {
            let now = f.balls[o].hp.max(0.0);
            let full = 100.0;
            f.ev(
                "tn_piece",
                k as i64,
                vec![fv(was / full), fv(now / full), fv(at[0]), fv(at[1])],
            );
            let w = geom::scale(super::perp(u), side);
            // sideways, and not so far that it has to run after them for long
            fling(f, o, unit(geom::add(w, geom::scale(u, 0.35))), KNOCK_BAR);
        }
        // a miss counts too once it has waited long enough
        let blow = if hurt || late { blow + 1 } else { blow };
        let n0 = if hurt || late { x } else { n0 };
        return Stage::Swing { n0, blow, wind: None };
    }
    if blow < BLOWS {
        let n = (x + WIND).floor();
        let left = n - x;
        if n >= n0 + 0.8 && left > 0.4 && (d < REACH_BAR + 0.5 || late) && !super::gone_from(f, o) {
            let t1 = when(f, n);
            let side = if blow == 0 { 1.0 } else { -1.0 };
            f.ev(
                "tn_wind",
                k as i64,
                vec![iv(3), fv(t1), fv(side), fv(foe[0]), fv(foe[1])],
            );
            return Stage::Swing {
                n0,
                blow,
                wind: Some((t1, side)),
            };
        }
        return Stage::Swing { n0, blow, wind: None };
    }
    // the enemy gets hold of the other end, on a beat
    if super::on_beat(f) && x > n0 + 0.6 && d < REACH_BAR + 0.5 && free(f, o) {
        let t1 = t + PULL * beat;
        f.ev("tn_grip", k as i64, vec![fv(t1)]);
        // they step as far apart as the bar is long
        let lim = f.rules.a - 0.8;
        let half = geom::scale(u, LENGTH / 2.0);
        let mid = geom::scale(geom::add(me, foe), 0.5);
        let mid = [0, 1].map(|ax| super::clamp(mid[ax], half[ax].abs() - lim, lim - half[ax].abs()));
        return Stage::Grip {
            t0: t,
            t1,
            looked: false,
            from: [me, foe],
            to: [geom::sub(mid, half), geom::add(mid, half)],
        };
    }
    if x > n0 + 2.0 * WAIT {
        return Stage::Swing {
            n0,
            blow: BLOWS + 1,
            wind: None,
        };
    }
    Stage::Swing { n0, blow, wind: None }
}

/// The bar breaks: from now on it has half of it.
fn half(f: &mut Fight, k: usize, at: V2) {
    let (t, beat) = (f.t, f.rules.beat);
    moved(f, k, false);
    strip(f, k);
    f.ev("tn_half", k as i64, vec![fv(at[0]), fv(at[1])]);
    let n = now(f).round() as i64;
    let old: Vec<i64> = f.brain.tenor[k].lying.iter().map(|l| l.id).collect();
    for id in old {
        super::gone(f, k, id);
    }
    let s = &mut f.brain.tenor[k];
    s.mine = None;
    s.half = true;
    s.loot = Some(super::Loot::Half);
    s.gulped = false;
    s.n_blow = n + 1;
    s.t_done = t;
    s.act = super::Act::After { t1: t + beat };
}

/// After them, when it is not at the ropes.
pub(super) fn want(s: &State, v: &View) -> Option<Want> {
    let m = s.mine.as_ref()?;
    Some(match m.stage {
        Stage::Swing { .. } => {
            let to = geom::sub(geom::add(v.foe, geom::scale(v.foe_v, 0.2)), geom::scale(v.u, 2.3));
            if v.dist < 2.3 {
                go(v, geom::sub(v.me, geom::scale(v.u, 0.4)), 1.2)
            } else {
                go(v, to, super::RUN)
            }
        }
        _ => go(v, v.me, 0.0),
    })
}
