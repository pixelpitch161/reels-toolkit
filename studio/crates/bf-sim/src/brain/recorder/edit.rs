//! BAD EDIT, the BASS RECORDER's level 3 special: giant scissors open over the enemy and SNIP, the floor, the ropes and the
//! enemy itself are cut in two. The halves are alive: they hop about out of step, reach for each other and bump the wrong way
//! round, until splicing tape slaps them back together, crooked. For a bar afterwards the enemy skips like a bad edit.
//!
//! Events: `be_start` (when, a beat, where the cut will be x, y, the recorder's x and y), `be_snip` (x, y), `be_bonk` (which,
//! x, y), `be_tape` (x, y, the way it is thrown x, y, 1 when it hurt), `be_skip` (from x, y, to x, y), `be_break`, `be_end`.

use bf_core::event::Value;

use super::{D, U, clamp, driven, fv, geom, iv, release, strike, unit};
use crate::brain::blocks::View;
use crate::fight::{Fight, radius};
use crate::geom::V2;

/// Beats from the start: the cut, the halves' two bumps, the splicing tape.
pub const SNIP: f64 = 2.0;
pub const BONKS: [f64; 2] = [3.0, 4.5];
pub const TAPE: f64 = 6.0;
/// Beats after the tape at which the enemy skips back.
pub const SKIPS: [f64; 3] = [1.0, 2.0, 3.0];
/// How far a skip throws it back along the way it has come.
const SKIP_BY: f64 = 0.42;
/// How near the ropes the cut may be.
const EDGE: f64 = 1.15;

const DMG_SNIP: f64 = 6.5;
const DMG_BONK: f64 = 2.4;
const DMG_TAPE: f64 = 12.0;
const KNOCK: f64 = 1.1;
const DAZE: f64 = 0.05;
/// How far off the recorder stands while it cuts, across the screen.
const STAND: f64 = 2.5;

/// One under way.
#[derive(Clone, Debug)]
pub struct Edit {
    t0: f64,
    from: V2,
    at: V2,
    cut: bool,
    bonked: usize,
}

/// The enemy skipping afterwards.
#[derive(Clone, Copy, Debug)]
pub struct Skip {
    t0: f64,
    done: usize,
}

/// Where the recorder stands meanwhile: to the enemy's side across the screen, whichever has room.
pub fn stand(s: &super::State, v: &View) -> Option<V2> {
    let e = s.edit.as_ref()?;
    let side = if geom::dot(geom::sub(v.me, e.at), U) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let spot = |x: f64| geom::add(e.at, geom::scale(U, x * STAND));
    let fits = |p: V2| p[0].abs() <= v.lim && p[1].abs() <= v.lim;
    Some(if fits(spot(side)) || !fits(spot(-side)) {
        let p = spot(side);
        [clamp(p[0], -v.lim, v.lim), clamp(p[1], -v.lim, v.lim)]
    } else {
        spot(-side)
    })
}

/// The roster fires it (`super::taken` has seen to it that it can start).
pub fn fire(f: &mut Fight, k: usize) {
    if f.winner.is_some() || super::busy(f, k) || !super::free(f, 1 - k) || super::held(f, k) {
        return;
    }
    super::ready(f, k);
    super::unlay(f, k);
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let o = 1 - k;
    let from = f.balls[o].p;
    let lim = a - EDGE;
    let at = [clamp(from[0], -lim, lim), clamp(from[1], -lim, lim)];
    let ball = &mut f.balls[o];
    ball.held = true;
    ball.boost = 0.0;
    ball.v = geom::scale(U, 1e-3);
    f.brain.recorder[k].edit = Some(Edit {
        t0: t,
        from,
        at,
        cut: false,
        bonked: 0,
    });
    let me = f.balls[k].p;
    f.ev(
        "be_start",
        k as i64,
        vec![fv(t), fv(beat), fv(at[0]), fv(at[1]), fv(me[0]), fv(me[1])],
    );
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    skip(f, k);
    let Some(mut s) = f.brain.recorder[k].edit.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat + 1e-9;
    let gone = driven(f, o);
    if f.winner.is_some() || gone || super::held(f, k) {
        if !gone {
            release(f, o, U);
        }
        f.ev("be_break", k as i64, Vec::<Value>::new());
        super::again(f, k);
        return;
    }
    let u = clamp(b / 0.8, 0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    let ball = &mut f.balls[o];
    ball.p = geom::add(s.from, geom::scale(geom::sub(s.at, s.from), e));
    ball.stun = ball.stun.max(DAZE);
    if !s.cut && b >= SNIP {
        s.cut = true;
        strike(f, k, DMG_SNIP, "snip", s.at, D, true);
        f.ev("be_snip", k as i64, vec![fv(s.at[0]), fv(s.at[1])]);
    }
    if s.bonked < BONKS.len() && b >= BONKS[s.bonked] {
        let i = s.bonked;
        s.bonked += 1;
        strike(f, k, DMG_BONK, "bonk", s.at, D, false);
        f.ev("be_bonk", k as i64, vec![iv(i as i64), fv(s.at[0]), fv(s.at[1])]);
    }
    if b >= TAPE {
        let gap = geom::sub(s.at, f.balls[k].p);
        let way = if geom::norm(gap) > 1e-6 { unit(gap) } else { U };
        release(f, o, way);
        let hurt = strike(f, k, DMG_TAPE, "splice", s.at, way, true);
        if hurt {
            f.knock(o, way, KNOCK);
        }
        f.ev(
            "be_tape",
            k as i64,
            vec![fv(s.at[0]), fv(s.at[1]), fv(way[0]), fv(way[1]), iv(i64::from(hurt))],
        );
        f.ev("be_end", k as i64, Vec::<Value>::new());
        f.brain.recorder[k].skip = Some(Skip { t0: t, done: 0 });
        super::again(f, k);
        return;
    }
    f.brain.recorder[k].edit = Some(s);
}

/// The bad edit skips: on each of the next beats the enemy is a little further back than it was.
fn skip(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.recorder[k].skip.take() else {
        return;
    };
    let o = 1 - k;
    if f.winner.is_some() || s.done >= SKIPS.len() {
        return;
    }
    if f.t + 1e-9 >= s.t0 + SKIPS[s.done] * f.rules.beat {
        s.done += 1;
        if super::free(f, o) && geom::norm(f.balls[o].v) > 0.3 {
            let lim = f.rules.a - radius(f, o);
            let was = f.balls[o].p;
            let back = geom::sub(was, geom::scale(unit(f.balls[o].v), SKIP_BY));
            let to = [clamp(back[0], -lim, lim), clamp(back[1], -lim, lim)];
            f.balls[o].p = to;
            f.ev("be_skip", k as i64, vec![fv(was[0]), fv(was[1]), fv(to[0]), fv(to[1])]);
        }
    }
    f.brain.recorder[k].skip = Some(s);
}
