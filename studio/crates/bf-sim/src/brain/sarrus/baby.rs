//! SARRUSOPHONE's level 2 special, **BABY TEETH**: the T. rex squats and lays an egg; it rocks, cracks, and out comes a
//! T. rex of a hand's height with half the shell for a hat, which sprints at the enemy on the sixteenths, falls over
//! its own feet once, jumps, and hangs from the enemy's ball by its teeth, nipping it on every beat. The parent goes on
//! with STOMP STOMP CHOMP. If its bite lands while the baby hangs there it is a TUG OF WAR: left, right, and the enemy
//! POPs out between them into the ropes. If its bite misses, or the baby has hung there for [`HANG`] beats, the baby
//! lets go and trots home with a bone for its parent's tail. An enemy thrown into the ropes shakes it off. Every baby
//! of a fight is bigger than the last ([`State::hatched`](super::State)).
//!
//! It never takes the parent's body but for the squat, so the standard attack goes on around it.
//!
//! Events: `sx_egg` (x, y, when it cracks, how many hatched before it), `sx_crack` (x, y), `sx_pat` (from x, y, to x,
//! y, when it is there: one sixteenth's run), `sx_trip` (x, y, until when), `sx_leap` (from x, y, when it lands),
//! `sx_hang` (where on the enemy's ball: x, y from its middle), `sx_nip` (x, y), `sx_tug` (the way from the parent to
//! the enemy x, y, when it pops), `sx_pop` (where the enemy was x, y, its way x, y), `sx_shaken` (from x, y, to x, y,
//! until when), `sx_home` (1 with a bone), `sx_in` (1 with a bone). Hits: `nip`, `pop`.

use bf_core::dmath;

use super::{Act, BITE, TUNE, clamp, fling, free, fv, inside, iv, keep, smooth, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats the parent squats, and from the start to the crack.
const SQUAT: f64 = 1.4;
const CRACK: f64 = 3.0;
/// The baby's run: units a second, and beats a step of its takes.
const RUN: f64 = 5.2;
const PAT: f64 = 0.25;
/// How long it lies when it falls over (beats), and after how many steps it does.
const TRIP: f64 = 0.75;
const TRIP_AT: usize = 3;
/// How near it must be to jump (to the enemy's rim), and the beats the jump takes.
const LEAP: f64 = 1.1;
const LEAP_BEATS: f64 = 0.5;
/// The most beats it chases, and hangs on.
const CHASE: f64 = 7.0;
const HANG: f64 = 6.0;
/// The tug of war's beats, and how far it pulls the enemy each way.
const TUG: f64 = 1.5;
const SWAY: f64 = 0.34;
const DMG_NIP: f64 = 1.5 * TUNE;
const DMG_POP: f64 = 8.0 * TUNE;
const KNOCK_POP: f64 = 1.3;

/// What the baby is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// In its egg until then.
    Egg {
        t1: f64,
    },
    /// Running a step from `from` to `to`.
    Run {
        from: V2,
        to: V2,
        t0: f64,
        t1: f64,
    },
    Tripped {
        t1: f64,
    },
    Leap {
        t1: f64,
    },
    /// Hanging from the enemy's ball at `at` from its middle, since `t0`; when it nips next.
    Hang {
        at: V2,
        t0: f64,
        t_nip: f64,
    },
    /// Holding its end of the tug of war.
    Tug,
    /// Shaken off, in the air or sitting there.
    Off {
        t1: f64,
    },
}

/// The baby.
#[derive(Clone, Debug)]
pub struct Baby {
    at: V2,
    doing: Doing,
    /// When it cracked its shell, the steps it has run, whether it has fallen over.
    born: f64,
    steps: usize,
    tripped: bool,
    /// On its way home, and with a bone.
    home: Option<bool>,
}

/// Starts it: the parent squats and there is an egg.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    super::stop(f, k);
    let me = f.balls[k].p;
    let away = unit(geom::sub(me, f.balls[1 - k].p));
    // behind it, or beside it if a rope is there
    let mut at = me;
    let mut best = f64::MIN;
    for i in 0..8 {
        let a = f64::from(i) * dmath::PI / 4.0;
        let w = [
            away[0] * dmath::cos(a) - away[1] * dmath::sin(a),
            away[0] * dmath::sin(a) + away[1] * dmath::cos(a),
        ];
        let q = geom::add(me, geom::scale(w, 1.0));
        let score = super::room(f, q).min(0.7) + 0.35 * dmath::cos(a);
        if score > best {
            best = score;
            at = q;
        }
    }
    let at = inside(f, at, 0.4);
    let s = &mut f.brain.sarrus[k];
    let n = s.hatched;
    s.hatched += 1;
    s.act = Act::Down { t1: t + SQUAT * beat };
    let t1 = t + CRACK * beat;
    s.baby = Some(Baby {
        at,
        doing: Doing::Egg { t1 },
        born: t1,
        steps: 0,
        tripped: false,
        home: None,
    });
    f.ev("sx_egg", k as i64, vec![fv(at[0]), fv(at[1]), fv(t1), iv(n as i64)]);
}

/// Whether the baby hangs on the enemy.
pub fn hangs(f: &Fight, k: usize) -> bool {
    f.brain.sarrus[k]
        .baby
        .as_ref()
        .is_some_and(|b| matches!(b.doing, Doing::Hang { .. }))
}

/// The parent's teeth have the enemy too: the tug of war starts.
pub(super) fn tug(f: &mut Fight, k: usize, foe: V2, t0: f64, side: f64) {
    let t1 = t0 + TUG * f.rules.beat;
    let u = unit(geom::sub(foe, f.balls[k].p));
    f.brain.sarrus[k].act = Act::Tug {
        from: foe,
        t0,
        t1,
        side,
    };
    if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
        b.doing = Doing::Tug;
    }
    f.ev("sx_tug", k as i64, vec![fv(u[0]), fv(u[1]), fv(t1)]);
}

/// The tug of war: left, right, and POP.
pub(super) fn pull(f: &mut Fight, k: usize, from: V2, t0: f64, t1: f64, side: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let th = f.balls[k].th;
    let u = [dmath::cos(th), dmath::sin(th)];
    let with = f.brain.sarrus[k].baby.is_some();
    if !with || !free(f, o) {
        f.brain.sarrus[k].act = Act::None;
        if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
            b.doing = Doing::Off { t1: t };
        }
        return;
    }
    // to the parent, to the baby, to the parent...
    let x = (t - t0) / beat;
    let pull = -SWAY * dmath::sin(x * dmath::TAU) * smooth(x / 0.15);
    let at = geom::add(me, geom::scale(u, BITE + pull));
    let p = geom::add(from, geom::scale(geom::sub(at, from), smooth(x / 0.12)));
    keep(f, o, p);
    let foe = f.balls[o].p;
    let r = radius(f, o);
    if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
        b.at = geom::add(foe, geom::scale(u, r));
    }
    if t + 1e-9 < t1 {
        return;
    }
    // out between them it shoots
    let w = [-u[1] * side, u[0] * side];
    let way = unit(geom::add(w, geom::scale(u, 0.12)));
    let v = f.rules.v;
    f.balls[o].v = geom::scale(way, v);
    if f.damage(k, o, DMG_POP, "pop", foe, 0) {
        fling(f, o, way, KNOCK_POP);
    }
    f.ev("sx_pop", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1])]);
    let s = &mut f.brain.sarrus[k];
    s.act = Act::Down { t1: t + 0.9 * beat };
    let sits = t + 1.0 * beat;
    let to = inside(f, geom::add(foe, geom::scale(u, r + 0.45)), 0.35);
    off(f, k, to, sits, Some(true));
}

/// The baby is thrown to `to`, sits there until `t1`, and then goes home (`home`: with a bone or not).
fn off(f: &mut Fight, k: usize, to: V2, t1: f64, home: Option<bool>) {
    let Some(b) = f.brain.sarrus[k].baby.as_mut() else {
        return;
    };
    let from = b.at;
    b.at = to;
    b.doing = Doing::Off { t1 };
    b.home = home;
    f.ev(
        "sx_shaken",
        k as i64,
        vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(t1)],
    );
}

/// The parent's bite missed: a baby that hangs there lets go and brings a bone home.
pub(super) fn missed(f: &mut Fight, k: usize) {
    if hangs(f, k) {
        let t1 = f.t + 0.5 * f.rules.beat;
        drop_off(f, k, t1, true);
    }
}

/// It lets go of the enemy and lands beside it.
fn drop_off(f: &mut Fight, k: usize, t1: f64, bone: bool) {
    let foe = f.balls[1 - k].p;
    let Some(b) = f.brain.sarrus[k].baby.as_ref() else {
        return;
    };
    let w = unit(geom::sub(b.at, foe));
    let to = inside(f, geom::add(foe, geom::scale(w, 1.15)), 0.35);
    off(f, k, to, t1, Some(bone));
}

/// Its next step of the run, or the jump, from where it is.
fn go(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let r = radius(f, o);
    let Some(b) = f.brain.sarrus[k].baby.clone() else {
        return;
    };
    let home = b.home.is_some();
    let goal = if home { me } else { foe };
    let q = geom::sub(goal, b.at);
    let d = geom::norm(q);
    let long = RUN * PAT * beat * if home { 0.75 } else { 1.0 };
    if home && d < 0.75 {
        // home: it climbs back in among the ribs
        let bone = b.home == Some(true);
        f.ev("sx_in", k as i64, vec![iv(i64::from(bone))]);
        let s = &mut f.brain.sarrus[k];
        s.baby = None;
        s.t_done = t;
        if bone && !s.alive {
            let n = s.bones + 1;
            super::bones(f, k, n);
        }
        return;
    }
    let lost = f.balls[o].held || f.balls[o].shadow > 0.0 || f.balls[o].smashed > 0.0;
    if !home && d < LEAP + r && !lost {
        let t1 = t + LEAP_BEATS * beat;
        f.ev("sx_leap", k as i64, vec![fv(b.at[0]), fv(b.at[1]), fv(t1)]);
        if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
            b.doing = Doing::Leap { t1 };
        }
        return;
    }
    if !home && b.steps == TRIP_AT && !b.tripped {
        let t1 = t + TRIP * beat;
        f.ev("sx_trip", k as i64, vec![fv(b.at[0]), fv(b.at[1]), fv(t1)]);
        if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
            b.tripped = true;
            b.doing = Doing::Tripped { t1 };
        }
        return;
    }
    if !home && t > b.born + CHASE * beat {
        // too fast for its little legs
        f.ev("sx_home", k as i64, vec![iv(0)]);
        if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
            b.home = Some(false);
        }
    }
    let to = inside(f, geom::add(b.at, geom::scale(unit(q), long.min(d))), 0.3);
    let t1 = t + PAT * beat;
    f.ev(
        "sx_pat",
        k as i64,
        vec![fv(b.at[0]), fv(b.at[1]), fv(to[0]), fv(to[1]), fv(t1)],
    );
    if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
        b.steps += 1;
        b.doing = Doing::Run {
            from: b.at,
            to,
            t0: t,
            t1,
        };
    }
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(b) = f.brain.sarrus[k].baby.clone() else {
        return;
    };
    if f.winner.is_some() {
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let r = radius(f, o);
    match b.doing {
        Doing::Egg { t1 } => {
            if t + 1e-9 >= t1 {
                f.ev("sx_crack", k as i64, vec![fv(b.at[0]), fv(b.at[1])]);
                go(f, k);
            }
        }
        Doing::Run { from, to, t0, t1 } => {
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            let at = geom::add(from, geom::scale(geom::sub(to, from), u));
            if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
                b.at = at;
            }
            if t + 1e-9 >= t1 {
                go(f, k);
            }
        }
        Doing::Tripped { t1 } | Doing::Off { t1 } => {
            if t + 1e-9 >= t1 {
                if matches!(b.doing, Doing::Off { .. })
                    && let Some(bone) = b.home
                {
                    f.ev("sx_home", k as i64, vec![iv(i64::from(bone))]);
                }
                go(f, k);
            }
        }
        Doing::Leap { t1 } => {
            // it follows the enemy through the air and lands on the side away from its parent
            let w = unit(geom::sub(foe, me));
            let q = geom::sub(b.at, foe);
            let side = unit(geom::add(unit(q), geom::scale(w, 0.9)));
            let to = geom::add(foe, geom::scale(side, r));
            let left = (t1 - t).max(1e-3);
            let at = geom::add(b.at, geom::scale(geom::sub(to, b.at), (f.rules.dt / left).min(1.0)));
            let lost = f.balls[o].held || f.balls[o].shadow > 0.0 || f.balls[o].smashed > 0.0;
            if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
                b.at = at;
            }
            if t + 1e-9 < t1 {
                return;
            }
            if lost {
                let to = inside(f, b.at, 0.35);
                off(f, k, to, t + 0.5 * beat, Some(false));
                return;
            }
            let at = geom::scale(side, r);
            let next = t + beat;
            if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
                b.doing = Doing::Hang { at, t0: t, t_nip: next };
            }
            f.ev("sx_hang", k as i64, vec![fv(at[0]), fv(at[1])]);
            nip(f, k);
        }
        Doing::Hang { at, t0, t_nip } => {
            let on = geom::add(foe, at);
            if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
                b.at = on;
            }
            // thrown into a rope: it cannot hold on
            let slammed = f.brain.pacing.t_slam[o] + 1e-9 >= t0 && f.brain.pacing.t_slam[o] >= t - 0.02;
            if slammed {
                let mid = unit(geom::scale(foe, -1.0));
                let to = inside(f, geom::add(foe, geom::scale(mid, 1.4)), 0.35);
                off(f, k, to, t + 1.25 * beat, Some(false));
                return;
            }
            if t > t0 + HANG * beat || f.balls[o].held || f.balls[o].shadow > 0.0 || f.balls[o].smashed > 0.0 {
                drop_off(f, k, t + 0.4 * beat, t > t0 + HANG * beat);
                return;
            }
            if t + 1e-9 >= t_nip {
                nip(f, k);
                if let Some(b) = f.brain.sarrus[k].baby.as_mut() {
                    b.doing = Doing::Hang {
                        at,
                        t0,
                        t_nip: t_nip + beat,
                    };
                }
            }
        }
        Doing::Tug => {
            // its parent was knocked off its end
            if !matches!(f.brain.sarrus[k].act, Act::Tug { .. }) {
                drop_off(f, k, t + 0.6 * beat, false);
            }
        }
    }
}

/// A nip of its little teeth.
fn nip(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(b) = f.brain.sarrus[k].baby.as_ref() else {
        return;
    };
    let at = b.at;
    if f.damage(k, o, DMG_NIP, "nip", at, 0) {
        f.ev("sx_nip", k as i64, vec![fv(at[0]), fv(at[1])]);
    }
}
