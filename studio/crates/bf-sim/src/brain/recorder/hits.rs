//! GREATEST HITS, the BASS RECORDER's low special: the whole tune, once. Its reel jams with the squeak everybody remembers
//! and tape squirts out of all its finger holes, round the enemy and over the ropes; a giant pencil drops into the enemy as if
//! it were the hub of a cassette; it winds eight turns, an eighth each, and the enemy is a mummy; then the three biggest hits
//! the recorder has landed in this very fight land again, each with its own damage: number three, number two, number one, and
//! it is yanked out and spins into the ropes.
//!
//! Events: `bg_start` (when, a beat, where the enemy is x, y and is pulled to x, y), `bg_burst`, `bg_wrap` (x, y), `bg_pencil`
//! (x, y), `bg_turn` (which, 0 to 7), `bg_hit` (its number 3, 2 or 1, x, y, the way it went x, y, its damage), `bg_yank` (x, y, the
//! way x, y), `bg_break`, `bg_end`.

use bf_core::event::Value;

use super::{D, U, clamp, driven, fv, geom, iv, release, strike, unit};
use crate::brain::blocks::View;
use crate::fight::Fight;
use crate::geom::V2;

/// Beats from the start: the tape squirts out, it has the enemy, the pencil, the first of the eight turns, the hits, the end.
pub const BURST: f64 = 1.0;
pub const WRAP: f64 = 2.0;
pub const PENCIL: f64 = 3.0;
pub const TURNS: f64 = 4.0;
pub const AT: [f64; 3] = [8.0, 9.0, 10.0];
pub const END: f64 = 12.0;

const DMG_PENCIL: f64 = 5.0;
const DMG_TURN: f64 = 0.7;
const KNOCK: f64 = 1.9;
const DAZE: f64 = 0.05;
/// How far past the middle the enemy is pulled (away from the recorder), how far up or down the screen it may stay, and how far off the
/// recorder stands, across the screen.
const PAST: f64 = 0.45;
const NEAR: f64 = 0.9;
const STAND: f64 = 2.55;
/// The tape squirting out throws the recorder back: at most so far, within so many beats.
const RECOIL: f64 = 2.6;
const BACK: f64 = 0.8;
/// What stands in when the fight has had fewer than three hits worth playing.
const FILL: f64 = 5.0;

/// A hit it landed: the damage before the fight's scales, and the way it went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub dmg: f64,
    pub way: V2,
}

/// How much bigger one hit must be than another to stand above it in the chart (the same hit twice is one entry).
const APART: f64 = 0.4;

/// Keeps the three biggest, the biggest first, no two the same size.
pub fn remember(best: &mut Vec<Hit>, h: Hit) {
    if best.iter().any(|b| (b.dmg - h.dmg).abs() < APART) {
        return;
    }
    let i = best.iter().position(|b| h.dmg > b.dmg).unwrap_or(best.len());
    best.insert(i, h);
    best.truncate(3);
}

/// One under way.
#[derive(Clone, Debug)]
pub struct Hits {
    t0: f64,
    from: V2,
    at: V2,
    /// Where the recorder was when the tape burst out, and where that throws it.
    me: [V2; 2],
    /// The recorder's side of the enemy across the screen: 1 right, -1 left.
    side: f64,
    burst: bool,
    wrapped: bool,
    pencil: bool,
    turns: usize,
    played: usize,
    out: bool,
    /// The chart: the third, the second, the first.
    chart: [Hit; 3],
}

impl Hits {
    /// Whether the tape has the enemy.
    pub(super) fn has_it(&self) -> bool {
        self.burst && !self.out
    }
}

/// Where the recorder stands: to the enemy's side across the screen, hauling.
pub fn stand(s: &super::State, v: &View) -> Option<V2> {
    let e = s.hits.as_ref()?;
    if e.out {
        return None;
    }
    let p = geom::add(e.at, geom::scale(U, e.side * STAND));
    Some([clamp(p[0], -v.lim, v.lim), clamp(p[1], -v.lim, v.lim)])
}

/// Where the enemy at `from` is pulled to, so that the recorder at `me` has room to haul on its own side, and which side that is.
fn middle(me: V2, from: V2) -> (V2, f64) {
    let side = if geom::dot(geom::sub(me, from), U) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let down = clamp(geom::dot(from, D), -NEAR, NEAR);
    (geom::add(geom::scale(U, -side * PAST), geom::scale(D, down)), side)
}

/// The roster fires it, once, low on health.
pub fn fire(f: &mut Fight, k: usize) {
    if f.winner.is_some() || super::busy(f, k) {
        return;
    }
    super::ready(f, k);
    super::unlay(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let from = f.balls[1 - k].p;
    let (at, side) = middle(f.balls[k].p, from);
    let best = &f.brain.recorder[k].best;
    let nth = |i: usize| {
        best.get(i).copied().unwrap_or(Hit {
            dmg: FILL - i as f64,
            way: U,
        })
    };
    let chart = [nth(2), nth(1), nth(0)];
    f.brain.recorder[k].hits = Some(Hits {
        t0: t,
        from,
        at,
        me: [f.balls[k].p; 2],
        side,
        burst: false,
        wrapped: false,
        pencil: false,
        turns: 0,
        played: 0,
        out: false,
        chart,
    });
    f.ev(
        "bg_start",
        k as i64,
        vec![fv(t), fv(beat), fv(from[0]), fv(from[1]), fv(at[0]), fv(at[1])],
    );
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.recorder[k].hits.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat + 1e-9;
    if s.out {
        // the enemy is on its way to the ropes; the tune starts again on its bar line
        if f.winner.is_some() || b >= END {
            f.ev("bg_end", k as i64, Vec::<Value>::new());
            super::again(f, k);
            return;
        }
        f.brain.recorder[k].hits = Some(s);
        return;
    }
    if s.burst && (driven(f, o) || super::held(f, k)) || f.winner.is_some() {
        if s.burst && !driven(f, o) {
            release(f, o, U);
        }
        f.ev("bg_break", k as i64, Vec::<Value>::new());
        super::again(f, k);
        return;
    }
    if !s.burst && b >= BURST {
        if !super::free(f, o) {
            // out of reach for now: the tape comes a beat later (the whole special waits with it)
            s.t0 += beat;
            f.brain.recorder[k].hits = Some(s);
            return;
        }
        s.burst = true;
        s.from = f.balls[o].p;
        (s.at, s.side) = middle(f.balls[k].p, s.from);
        // thrown toward where it hauls from
        let me = f.balls[k].p;
        let lim = f.rules.a - f.rules.r;
        let to = geom::add(s.at, geom::scale(U, s.side * STAND));
        let to = [clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)];
        let way = geom::sub(to, me);
        let far = geom::norm(way);
        s.me = [me, geom::add(me, geom::scale(way, (RECOIL / far.max(1e-6)).min(1.0)))];
        let ball = &mut f.balls[o];
        ball.held = true;
        ball.boost = 0.0;
        ball.v = geom::scale(U, 1e-3);
        let d = vec![fv(s.from[0]), fv(s.from[1]), fv(s.at[0]), fv(s.at[1]), fv(s.t0)];
        f.ev("bg_burst", k as i64, d);
    }
    if s.burst {
        let u = clamp((b - BURST) / (WRAP + 1.0 - BURST), 0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        let ball = &mut f.balls[o];
        ball.p = geom::add(s.from, geom::scale(geom::sub(s.at, s.from), e));
        ball.stun = ball.stun.max(DAZE);
        let u = (b - BURST) / BACK;
        if u < 1.0 && !driven(f, k) {
            let e = 1.0 - (1.0 - u) * (1.0 - u);
            f.balls[k].p = geom::add(s.me[0], geom::scale(geom::sub(s.me[1], s.me[0]), e));
        }
    }
    let p = f.balls[o].p;
    if !s.wrapped && b >= WRAP {
        s.wrapped = true;
        f.ev("bg_wrap", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if !s.pencil && b >= PENCIL {
        s.pencil = true;
        strike(f, k, DMG_PENCIL, "pencil", p, D, false);
        f.ev("bg_pencil", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    while s.turns < 8 && b >= TURNS + 0.5 * s.turns as f64 {
        let i = s.turns;
        s.turns += 1;
        strike(f, k, DMG_TURN, "wind", p, D, false);
        f.ev("bg_turn", k as i64, vec![iv(i as i64)]);
    }
    if s.played < 3 && b >= AT[s.played] {
        let i = s.played;
        s.played += 1;
        let h = s.chart[i];
        let way = if geom::norm(h.way) > 1e-6 { unit(h.way) } else { U };
        let last = i == 2;
        if last {
            release(f, o, way);
        }
        let hurt = strike(
            f,
            k,
            h.dmg,
            "greatest",
            geom::sub(p, geom::scale(way, f.rules.r)),
            way,
            false,
        );
        f.ev(
            "bg_hit",
            k as i64,
            vec![
                iv(3 - i as i64),
                fv(p[0]),
                fv(p[1]),
                fv(way[0]),
                fv(way[1]),
                fv(h.dmg),
                iv(i64::from(hurt)),
            ],
        );
        if last {
            if hurt {
                f.knock(o, way, KNOCK);
            }
            f.ev("bg_yank", k as i64, vec![fv(p[0]), fv(p[1]), fv(way[0]), fv(way[1])]);
            s.out = true;
        }
    }
    f.brain.recorder[k].hits = Some(s);
}
