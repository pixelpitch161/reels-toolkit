//! CIMBASSO's low-HP special, FULL HOUSE: a whole theatre goes up behind the far ropes, storey by storey, as wide as
//! the ring. Its shadow covers the ring, all but one lit square, and the cimbasso plants itself in it. The enemy sees it
//! too and runs at the square, twice, and is shoved out, twice. It blows. The theatre comes down over the whole ring, rope
//! to rope, and round the one ball standing in the one open window; the enemy is flat under it, a lump that runs about
//! under the velvet until it bursts out into the ropes. Then the boards drop away, and one late flower pot lands.
//!
//! The front stands on the far left or the far right rope ([`House::w`]: it falls straight across the ring from there).
//! Its window lands round the point [`SPOT`]. The cimbasso is on a move of its own from [`PLANT`] (nothing knocks it out of the
//! square), the enemy is carried by the engine (`Ball::held`) from its first shove to the burst.
//!
//! Events: `ch_start` (the way it falls x, y, the window's middle x, y); `ch_storey` (which, 0 to 3); `ch_plant` (x, y);
//! `ch_shove` (which, x, y); `ch_blow`; `ch_slam` (the enemy's x, y, 1 if it hurt); `ch_burst` (x, y, the way out x, y, where
//! it went under x, y); `ch_drop`; `ch_tink`; `ch_break`; `ch_end`. Hits: `shove`, `theatre`, `burst`.

use super::{across, carry, dash, driven, ease, fv, iv, land, mix, release, take, taken_hold, ud};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "FULL HOUSE";
/// Beats: the storeys; the cimbasso is in the square; the two shoves; the blow; the slam; the burst; the boards drop; the
/// flower pot; the end.
pub const STOREYS: [f64; 4] = [0.0, 1.0, 2.0, 3.0];
pub const PLANT: f64 = 3.5;
pub const SHOVES: [f64; 2] = [4.5, 5.5];
pub const BLOW: f64 = 6.0;
pub const SLAM: f64 = 8.0;
pub const BURST: f64 = 9.5;
pub const DROP: f64 = 9.75;
pub const TINK: f64 = 11.5;
pub const END: f64 = 12.0;
/// Where the window lands: along the way it falls and across it, from the ring's middle.
pub const SPOT: V2 = [0.5, 0.0];
/// How far from the cimbasso's centre a shoved enemy's is.
const PUSH: f64 = 1.25;
/// Damage: a shove, the theatre, the burst into the ropes; its knock.
const DMG_SHOVE: f64 = 3.5;
const DMG_HOUSE: f64 = 26.0;
const DMG_BURST: f64 = 7.0;
const KNOCK_BURST: f64 = 1.2;

/// A FULL HOUSE under way.
#[derive(Clone, Debug)]
pub struct House {
    t0: f64,
    /// The way it falls and across it, and where its window lands.
    w: V2,
    s: V2,
    spot: V2,
    at: usize,
    /// Where the cimbasso's and the enemy's moves left from, and where the lump goes.
    me: V2,
    foe: V2,
    out: V2,
    /// Whether the enemy is in hand.
    has: bool,
    storeys: usize,
}

/// Starts it, on the far rope that leaves the cimbasso the shorter way to the square.
pub fn start(f: &mut Fight, k: usize) {
    super::fold(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let w = if ud(me)[0] > 0.0 { [1.0, 0.0] } else { [0.0, 1.0] };
    let s = across(w);
    let spot = geom::add(geom::scale(w, SPOT[0]), geom::scale(s, SPOT[1]));
    f.brain.cimbasso[k].house = Some(House {
        t0: f.t,
        w,
        s,
        spot,
        at: 0,
        me,
        foe,
        out: spot,
        has: false,
        storeys: 0,
    });
    f.ev("ch_start", k as i64, vec![fv(w[0]), fv(w[1]), fv(spot[0]), fv(spot[1])]);
}

/// Where the cimbasso wants to stand: in the square.
pub fn stand(f: &Fight, k: usize) -> Option<V2> {
    f.brain.cimbasso[k].house.as_ref().map(|h| h.spot)
}

/// Lets go of whatever it holds and stops.
fn stop(f: &mut Fight, k: usize, h: &House, what: &str) {
    if h.has {
        release(f, 1 - k, geom::scale(h.w, 1.0));
    }
    if h.at >= 1 && h.at < 9 {
        land(f, k, h.w);
    }
    f.ev(what, k as i64, vec![]);
}

/// The special's step.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut h) = f.brain.cimbasso[k].house.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - h.t0) / beat + 1e-9;
    if f.winner.is_some() || taken_hold(f, k) || (h.has && driven(f, o)) {
        stop(f, k, &h, "ch_break");
        return;
    }
    while h.storeys < STOREYS.len() && b >= STOREYS[h.storeys] {
        f.ev("ch_storey", k as i64, vec![iv(h.storeys as i64)]);
        h.storeys += 1;
    }
    if h.at == 0 && b >= PLANT - 0.5 {
        h.at = 1;
        h.me = f.balls[k].p;
    }
    if (1..9).contains(&h.at) {
        // it goes the last of the way and stays; nothing moves it
        dash(f, k, mix(h.me, h.spot, ease((b - PLANT + 0.5) / 0.5)));
    }
    if h.at == 1 && b >= PLANT {
        h.at = 2;
        f.ev("ch_plant", k as i64, vec![fv(h.spot[0]), fv(h.spot[1])]);
    }
    let lim = f.rules.a - radius(f, o);
    // the enemy wants the square too
    if !h.has && h.at == 2 && (PLANT..BLOW).contains(&b) && super::free(f, o) {
        h.has = true;
        h.foe = f.balls[o].p;
        h.me = h.spot;
        take(f, o);
    }
    let from = |foe: V2, spot: V2, s: V2| {
        let d = geom::sub(foe, spot);
        if geom::norm(d) > 0.2 { super::unit(d) } else { s }
    };
    if h.has && b < SLAM {
        let u = from(h.foe, h.spot, h.s);
        let near = geom::add(h.spot, geom::scale(u, PUSH));
        let back = |r: f64| super::hold(geom::add(h.spot, geom::scale(u, r)), lim);
        // in, out, in again, further out, and there it stops and looks up
        let p = if b < SHOVES[0] {
            mix(h.foe, near, ease((b - PLANT) / (SHOVES[0] - PLANT)))
        } else if b < SHOVES[0] + 0.45 {
            mix(near, back(2.1), ease((b - SHOVES[0]) / 0.45))
        } else if b < SHOVES[1] {
            mix(
                back(2.1),
                near,
                ease((b - SHOVES[0] - 0.45) / (SHOVES[1] - SHOVES[0] - 0.45)),
            )
        } else {
            mix(near, back(2.3), ease((b - SHOVES[1]) / 0.6))
        };
        carry(f, o, p);
    }
    for (i, &when) in SHOVES.iter().enumerate() {
        if h.at == 2 + i && b >= when {
            h.at += 1;
            if h.has {
                let p = f.balls[o].p;
                f.damage(k, o, DMG_SHOVE, "shove", p, 0);
                f.ev("ch_shove", k as i64, vec![iv(i as i64), fv(p[0]), fv(p[1])]);
            }
        }
    }
    if h.at == 4 && b >= BLOW {
        h.at = 5;
        f.ev("ch_blow", k as i64, vec![]);
    }
    if h.at == 5 && b >= SLAM {
        h.at = 6;
        if !h.has && super::free(f, o) {
            h.has = true;
            take(f, o);
        }
        let p = f.balls[o].p;
        let hurt = h.has && f.damage(k, o, DMG_HOUSE, "theatre", p, 0);
        f.ev("ch_slam", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hurt))]);
        h.foe = p;
        // under the velvet it runs for the nearest ropes that are not where the front stands
        let mut best = (f64::INFINITY, p);
        for d in [h.w, h.s, geom::scale(h.s, -1.0)] {
            let gap = lim - geom::dot(p, d);
            if gap < best.0 {
                best = (gap, d);
            }
        }
        h.out = best.1;
    }
    if h.has && (SLAM..BURST).contains(&b) {
        carry(f, o, lump(h.foe, h.spot, h.out, lim, (b - SLAM) / (BURST - SLAM)));
    }
    if h.at == 6 && b >= BURST {
        h.at = 7;
        if h.has {
            let p = lump(h.foe, h.spot, h.out, lim, 1.0);
            f.balls[o].p = p;
            h.has = false;
            release(f, o, h.out);
            let hurt = f.damage(k, o, DMG_BURST, "burst", p, 0);
            if hurt {
                f.brain.pacing.t_flown[o] = f64::NEG_INFINITY;
                f.knock(o, h.out, KNOCK_BURST);
            }
            let data = vec![
                fv(p[0]),
                fv(p[1]),
                fv(h.out[0]),
                fv(h.out[1]),
                fv(h.foe[0]),
                fv(h.foe[1]),
            ];
            f.ev("ch_burst", k as i64, data);
        }
    }
    if h.at == 7 && b >= DROP {
        h.at = 9;
        land(f, k, h.w);
        f.ev("ch_drop", k as i64, vec![]);
    }
    if h.at == 9 && b >= TINK {
        h.at = 10;
        f.ev("ch_tink", k as i64, vec![]);
    }
    if b >= END {
        f.ev("ch_end", k as i64, vec![]);
        return;
    }
    f.brain.cimbasso[k].house = Some(h);
}

/// Where the lump under the velvet is, `x` of the way from where the enemy went under at `foe` to where it bursts out
/// by the ropes along `out`: once round the window first.
pub fn lump(foe: V2, spot: V2, out: V2, lim: f64, x: f64) -> V2 {
    use bf_core::dmath;
    let rel = geom::sub(foe, spot);
    let r = geom::norm(rel).max(1.6);
    let a0 = dmath::atan2(rel[1], rel[0]);
    let a1 = dmath::atan2(out[1], out[0]);
    let turn = geom::wrap(a1 - a0);
    let turn = if turn >= 0.0 {
        turn + dmath::TAU * 0.5
    } else {
        turn - dmath::TAU * 0.5
    };
    let end = {
        let along = geom::scale(out, lim - geom::dot(foe, out));
        super::hold(geom::add(foe, along), lim)
    };
    if x < 0.7 {
        let a = a0 + turn * ease(x / 0.7) * 0.8;
        super::hold(geom::add(spot, [r * dmath::cos(a), r * dmath::sin(a)]), lim)
    } else {
        let a = a0 + turn * 0.8;
        let p = super::hold(geom::add(spot, [r * dmath::cos(a), r * dmath::sin(a)]), lim);
        mix(p, end, ease((x - 0.7) / 0.3))
    }
}
