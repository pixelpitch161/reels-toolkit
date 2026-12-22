//! STUCK ON REPEAT, the BASS RECORDER's level 2 special: the ring becomes the tape deck. Two big reels rise out of the
//! floor to the left and right, a loop of tape snaps taut round them, and the enemy is put on its front run. Its double
//! rams it: a hit. The belt jerks back and exactly the same hit happens again, and again, [`TIMES`] times, one a beat, the tune
//! stuck with it. Then the belt snaps: every knock it stored goes off at once and the enemy flies into the ropes.
//!
//! The deck always stands in the middle of the ring, where it fits. The recorder sits on the back run, as the playhead.
//!
//! Events: `bl_start` (when, a beat, the enemy's x and y, the recorder's x and y), `bl_belt` (the loop is taut),
//! `bl_hit` (which time, from 0; x, y), `bl_snap` (x, y, the way it flies x, y, 1 when it hurt), `bl_break` (something took one
//! of them away), `bl_end`.

use bf_core::event::Value;

use super::{D, U, clamp, driven, fv, geom, held, iv, release, strike, unit};
use crate::fight::Fight;
use crate::geom::V2;

/// The reels' centres, across the screen from the middle, and their radius.
pub const REEL_U: f64 = 2.3;
pub const REEL_R: f64 = 1.08;
/// The front and back runs of the belt, toward the camera from the middle.
pub const RUN_D: f64 = 0.72;
/// Where the enemy stands on the front run, how far a hit throws it along, and where the double starts and meets it.
pub const FOE_U: f64 = 0.35;
pub const THROWN: f64 = 0.62;
pub const FROM_U: f64 = -1.75;
/// Where the recorder sits.
pub const SIT_D: f64 = -2.1;
/// Beats from the start: the belt taut, the first hit, then one a beat; the belt snaps a beat after the last; the end.
pub const TAUT: f64 = 1.0;
pub const FIRST: f64 = 2.0;
pub const TIMES: usize = 4;
pub const SNAP: f64 = FIRST + TIMES as f64;
pub const END: f64 = SNAP + 1.0;
/// Of each beat of the loop: from the hit, how long it is thrown, when the belt has jerked it back, and when the double runs in.
pub const BACK: f64 = 0.42;
pub const HOME: f64 = 0.62;

/// Damage: each time round, and all the stored knocks at once.
const DMG: f64 = 3.0;
const DMG_SNAP: f64 = 14.0;
const KNOCK: f64 = 1.7;
/// How long it is dazed each step (it starts no attack on the belt).
const DAZE: f64 = 0.05;

/// One under way.
#[derive(Clone, Debug)]
pub struct Stuck {
    t0: f64,
    foe: V2,
    me: V2,
    taut: bool,
    done: usize,
}

fn at(u: f64, d: f64) -> V2 {
    geom::add(geom::scale(U, u), geom::scale(D, d))
}

fn ease(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where on the front run the enemy is, `b` beats after the start.
pub fn foe_u(b: f64) -> f64 {
    if b < FIRST || b >= SNAP {
        return FOE_U;
    }
    let u = b - b.floor();
    if u < BACK {
        // thrown along, quickly at first
        let e = 1.0 - (1.0 - u / BACK) * (1.0 - u / BACK);
        FOE_U + THROWN * e
    } else {
        FOE_U + THROWN * (1.0 - ease((u - BACK) / (HOME - BACK)))
    }
}

/// Where the recorder wants to stand: nowhere of its own, it is put on the belt.
pub fn stand(_s: &super::State) -> Option<V2> {
    None
}

/// The roster fires it (`super::taken` has seen to it that it can start).
pub fn fire(f: &mut Fight, k: usize) {
    if f.winner.is_some() || super::busy(f, k) || !super::free(f, 1 - k) || held(f, k) {
        return;
    }
    super::ready(f, k);
    super::unlay(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    f.balls[1 - k].held = true;
    f.balls[1 - k].boost = 0.0;
    f.balls[1 - k].v = geom::scale(U, 1e-3);
    f.balls[k].air = true;
    f.balls[k].boost = 0.0;
    f.brain.recorder[k].stuck = Some(Stuck {
        t0: t,
        foe,
        me,
        taut: false,
        done: 0,
    });
    f.ev(
        "bl_start",
        k as i64,
        vec![fv(t), fv(beat), fv(foe[0]), fv(foe[1]), fv(me[0]), fv(me[1])],
    );
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.recorder[k].stuck.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat + 1e-9;
    let snapped = b >= SNAP;
    let gone = !snapped && driven(f, o);
    let caught = {
        let q = &f.balls[k];
        q.held || q.grabbed || q.pinned || q.smashed > 0.0
    };
    if f.winner.is_some() || gone || caught {
        if !gone {
            release(f, o, U);
        }
        f.balls[k].air = false;
        f.ev("bl_break", k as i64, Vec::<Value>::new());
        super::again(f, k);
        return;
    }
    // the recorder hops onto the back run and sits there
    f.balls[k].p = {
        let u = ease(b / 0.9);
        geom::add(s.me, geom::scale(geom::sub(at(0.0, SIT_D), s.me), u))
    };
    f.balls[k].v = geom::scale(D, 1e-3);
    // the enemy is put on the front run, and goes back and forth on it
    let spot = at(foe_u(b), RUN_D);
    let p = if b < TAUT {
        geom::add(s.foe, geom::scale(geom::sub(spot, s.foe), ease(b / TAUT)))
    } else {
        spot
    };
    let ball = &mut f.balls[o];
    ball.p = p;
    ball.stun = ball.stun.max(DAZE);
    if !s.taut && b >= TAUT {
        s.taut = true;
        f.ev("bl_belt", k as i64, Vec::<Value>::new());
    }
    if s.done < TIMES && b >= FIRST + s.done as f64 {
        let i = s.done;
        s.done += 1;
        let hit = geom::sub(p, geom::scale(U, f.rules.r));
        strike(f, k, DMG, "stuck", hit, U, false);
        f.ev("bl_hit", k as i64, vec![iv(i as i64), fv(hit[0]), fv(hit[1])]);
    }
    if snapped {
        // toward the ropes on the right, a little toward the camera
        let way = unit(geom::add(U, geom::scale(D, 0.18)));
        let hit = geom::sub(p, geom::scale(U, f.rules.r));
        release(f, o, way);
        let hurt = strike(f, k, DMG_SNAP, "stored", hit, way, true);
        if hurt {
            f.knock(o, way, KNOCK);
        }
        f.ev(
            "bl_snap",
            k as i64,
            vec![fv(p[0]), fv(p[1]), fv(way[0]), fv(way[1]), iv(i64::from(hurt))],
        );
        f.balls[k].air = false;
        f.balls[k].v = geom::scale(U, -f.rules.v);
        f.ev("bl_end", k as i64, Vec::<Value>::new());
        super::again(f, k);
        return;
    }
    f.brain.recorder[k].stuck = Some(s);
}
