//! ALTO CLARINET's level 3 special, CHAIR REACTION: nine folded chairs clack open one after another in a row round the
//! ring, each bigger than the last, from one a ball could carry to one taller than two balls. The clarinet sits down on
//! the smallest. It tips. They topple like dominoes, each knocking over the next, faster and faster round the ring,
//! swatting whoever is in the way; the last and biggest teeters, turns to the enemy, and falls on it.
//!
//! The row is laid out once, at the start ([`layout`]): one open loop, every chair and its fall inside the ropes, with
//! the biggest where it can reach the enemy and no chair opening on top of anybody. Standing chairs are solid: they
//! push a ball that comes too near back toward the middle, which stays open. Nothing holds the enemy: it can get out
//! of the way of all of it.
//!
//! Events: `ac_row` (when, the beat, then for each chair its x, y, the way it faces and falls x, y, and its scale);
//! `ac_tip` (which: it starts to fall); `ac_clip` (which, x, y); `ac_lean` (the biggest: where its feet
//! are now x, y, the way it will fall x, y); `ac_crash` (x, y of the middle of where it falls, 1 if it hit, 2 if it hit
//! square); `ac_rend` (1 if it was broken off). Hits: `clip`, `crash`.

use bf_core::dmath;

use super::{D, driven, free, fv, grab, iv, let_go, lim_of, send};
use crate::brain::{clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 2.
pub const NAME: &str = "CHAIR REACTION";
/// How many chairs, and how big each is (1 is the folding chair it fights with).
pub const N: usize = 9;
pub const SCALE: [f64; N] = [0.5, 0.58, 0.67, 0.77, 0.88, 1.0, 1.14, 1.32, 1.6];
/// A chair of scale 1: how tall it stands and how wide it is.
pub const TALL: f64 = 2.0;
pub const WIDE: f64 = 1.0;
/// Beats from the start: when each chair opens, when the clarinet sits down, when each chair starts to fall (one, one,
/// two and four a beat, then the biggest), when the biggest picks its way, when it lands, the end.
pub const OPEN: [f64; N] = [0.0, 0.17, 0.33, 0.5, 0.67, 0.83, 1.0, 1.17, 1.33];
pub const SIT: f64 = 1.5;
pub const TIP: [f64; N] = [2.0, 3.0, 4.0, 4.5, 5.0, 5.25, 5.5, 5.75, 6.0];
pub const LOCK: f64 = 6.5;
pub const CRASH: f64 = 7.0;
pub const END: f64 = 8.0;
/// Beats a chair takes from starting to fall to lying on the floor.
pub const FALL: f64 = 0.5;
/// How far from the middle a chair stands: this less half its width.
const LOOP_R: f64 = 2.5;
/// From one chair to the next, as a share of the first one's height.
const STEP: f64 = 0.55;
/// How near a ball's centre a chair may stand when it opens.
const CLEAR: f64 = 0.95;
/// How far from the enemy the biggest would like to stand, and the furthest it can reach.
const REACH: f64 = 1.9;
const FAR: f64 = 3.0;
/// Damage: a chair that falls on them, the biggest square on them and with its edge; the speed boosts; the most chairs
/// that count.
const DMG_CLIP: f64 = 1.8;
const DMG_CRASH: f64 = 18.0;
const DMG_EDGE: f64 = 9.0;
const KNOCK_CLIP: f64 = 0.4;
const KNOCK_CRASH: f64 = 2.0;
const CLIPS: usize = 4;

/// The row of chairs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// Where each stands, and the way it faces and falls.
    pub at: [V2; N],
    pub way: [V2; N],
}

/// A CHAIR REACTION under way.
#[derive(Clone, Debug)]
pub struct Reaction {
    t0: f64,
    row: Row,
    /// Where the clarinet hopped from.
    from: V2,
    pub(super) sits: bool,
    sat: bool,
    tipped: usize,
    clipped: [bool; N],
    clips: usize,
    leaned: bool,
    crashed: bool,
}

/// The row for an enemy at `foe` and the clarinet at `me`: the loop of [`rolled`] that suits them best, of 24 turns
/// both ways round.
pub fn layout(foe: V2, me: V2, a: f64) -> Row {
    let mut best: Option<(f64, Row)> = None;
    for i in 0..48 {
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let row = rolled(dmath::TAU * f64::from(i / 2) / 24.0, dir);
        let big = row.at[N - 1];
        let gap = geom::sub(foe, big);
        let mut cost = (geom::norm(gap) - REACH).abs();
        // it falls toward the camera rather than away from it, so it shows its whole height
        cost -= 0.5 * geom::dot(unit(gap), D);
        for (n, q) in row.at.iter().enumerate() {
            if geom::norm(geom::sub(*q, foe)) < CLEAR + 0.3 * SCALE[n] {
                cost += 3.0;
            }
            if n > 0 && geom::norm(geom::sub(*q, me)) < CLEAR {
                cost += 0.6;
            }
        }
        // the clarinet's hop to the smallest
        cost += 0.12 * geom::norm(geom::sub(row.at[0], me));
        // the biggest one's fall stays inside the ropes
        let tip = geom::add(big, geom::scale(unit(gap), TALL * SCALE[N - 1]));
        cost += 0.8 * (tip[0].abs().max(tip[1].abs()) - a - 0.2).max(0.0);
        if best.as_ref().is_none_or(|b| cost < b.0 - 1e-12) {
            best = Some((cost, row));
        }
    }
    best.map_or_else(|| rolled(0.0, 1.0), |(_, r)| r)
}

/// The loop that starts at angle `a0` and goes round the way `dir`: each chair [`STEP`] of its height from the next,
/// winding inward as they grow, each facing the next but one.
fn rolled(a0: f64, dir: f64) -> Row {
    let r = |i: usize| LOOP_R - 0.5 * WIDE * SCALE[i];
    let mut at = [[0.0; 2]; N];
    let mut a = a0;
    for i in 0..N {
        at[i] = [r(i) * dmath::cos(a), r(i) * dmath::sin(a)];
        a += dir * STEP * TALL * SCALE[i] / r(i);
    }
    let mut way = [[0.0; 2]; N];
    for (i, w) in way.iter_mut().enumerate() {
        *w = if i + 2 < N {
            unit(geom::sub(at[i + 2], at[i]))
        } else if i + 1 < N {
            unit(geom::sub(at[i + 1], at[i]))
        } else {
            unit(geom::sub(at[i], at[i - 1]))
        };
    }
    Row { at, way }
}

/// Starts it: the row is laid and the first chair clacks open.
pub fn start(f: &mut Fight, k: usize) {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let row = layout(foe, me, f.rules.a);
    let t0 = f.t;
    f.brain.altcl[k].reaction = Some(Reaction {
        t0,
        row,
        from: me,
        sits: false,
        sat: false,
        tipped: 0,
        clipped: [false; N],
        clips: 0,
        leaned: false,
        crashed: false,
    });
    let mut data = vec![fv(t0), fv(f.rules.beat)];
    for ((at, way), scale) in row.at.iter().zip(&row.way).zip(&SCALE) {
        data.extend([at[0], at[1], way[0], way[1], *scale].map(fv));
    }
    f.ev("ac_row", k as i64, data);
}

fn end(f: &mut Fight, k: usize, r: &Reaction, broken: bool) {
    if r.sits && f.balls[k].held {
        let_go(f, k, geom::scale(r.row.way[0], -1.0), 0.0);
    }
    f.ev("ac_rend", k as i64, vec![iv(i64::from(broken))]);
}

/// How near `p` is to the segment from `a` along `way` for `len`, and how far along it.
fn beside(p: V2, a: V2, way: V2, len: f64) -> (f64, f64) {
    let q = geom::sub(p, a);
    let s = clamp(geom::dot(q, way), 0.0, len);
    (geom::norm(geom::sub(q, geom::scale(way, s))), geom::dot(q, way))
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut r) = f.brain.altcl[k].reaction.take() else {
        return;
    };
    let o = 1 - k;
    let beat = f.rules.beat;
    let b = (f.t - r.t0) / beat + 1e-9;
    let mine_gone = r.sits && (driven(f, k) || !f.balls[k].held);
    if f.winner.is_some() || mine_gone {
        r.sits = r.sits && f.balls[k].held;
        end(f, k, &r, true);
        return;
    }
    // the clarinet hops over to the smallest, sits down on it, and goes over with it
    if (0.5..TIP[0]).contains(&b) && !r.sits && !r.sat && free(f, k) {
        grab(f, k);
        r.sits = true;
        r.from = f.balls[k].p;
        r.sat = true;
    }
    if r.sits {
        let u = clamp((b - 0.5) / (SIT - 0.5), 0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        f.balls[k].p = geom::add(r.from, geom::scale(geom::sub(r.row.at[0], r.from), e));
        if b >= TIP[0] {
            r.sits = false;
            let mid = geom::scale(r.row.at[0], -1.0);
            let_go(f, k, geom::sub(unit(mid), geom::scale(r.row.way[0], 1.2)), 0.8);
        }
    }
    // standing chairs are solid
    for j in 0..2 {
        if f.balls[j].held || driven(f, j) {
            continue;
        }
        for i in 0..N {
            if b < OPEN[i] || b >= TIP[i] || (j == k && i == 0) {
                continue;
            }
            let q = geom::sub(f.balls[j].p, r.row.at[i]);
            let d = geom::norm(q);
            let least = 0.4 * WIDE * SCALE[i] + 0.9 * radius(f, j);
            if d < least {
                let inward = unit(geom::scale(r.row.at[i], -1.0));
                let out = if d > 1e-6 { unit(q) } else { inward };
                let way = unit(geom::add(out, inward));
                let push = (least - d) * clamp(9.0 * dt, 0.0, 1.0);
                let lim = lim_of(f, j);
                let p = geom::add(f.balls[j].p, geom::scale(way, push));
                f.balls[j].p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
            }
        }
    }
    while r.tipped < N && b >= TIP[r.tipped] {
        let i = r.tipped;
        r.tipped += 1;
        f.ev("ac_tip", k as i64, vec![iv(i as i64)]);
    }
    // a chair coming down on them
    for i in 0..N - 1 {
        let on = b >= TIP[i] + 0.35 * FALL && b < TIP[i] + FALL;
        if !on || r.clipped[i] || r.clips >= CLIPS || f.balls[o].held {
            continue;
        }
        let p = f.balls[o].p;
        let (off, _) = beside(p, r.row.at[i], r.row.way[i], TALL * SCALE[i]);
        if off < 0.35 * WIDE * SCALE[i] + radius(f, o) - 0.1 {
            r.clipped[i] = true;
            if f.damage(k, o, DMG_CLIP, "clip", p, 0) {
                r.clips += 1;
                // out of the row, along with the wave
                let in_ = unit(geom::scale(p, -1.0));
                f.knock(o, geom::add(in_, geom::scale(r.row.way[i], 0.6)), KNOCK_CLIP);
                f.ev("ac_clip", k as i64, vec![iv(i as i64), fv(p[0]), fv(p[1])]);
            }
            if f.winner.is_some() {
                end(f, k, &r, true);
                return;
            }
        }
    }
    let big = N - 1;
    if !r.leaned && b >= LOCK {
        // it turns to where they are going, and shuffles up if they are out of its reach
        r.leaned = true;
        let foe = f.balls[o].p;
        let aim = geom::add(foe, crate::brain::lead(f, r.row.at[big], o, (CRASH - LOCK) * beat));
        let lim = f.rules.a - 0.5;
        let gap = geom::sub(aim, r.row.at[big]);
        let d = geom::norm(gap);
        let way = if d > 1e-6 { unit(gap) } else { D };
        if d > FAR {
            let q = geom::add(r.row.at[big], geom::scale(way, (d - 0.8 * FAR).min(1.6)));
            r.row.at[big] = [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)];
        } else if d < 0.9 {
            // they are at its feet: it backs up to fall on them
            let q = geom::sub(r.row.at[big], geom::scale(way, 0.9 - d));
            r.row.at[big] = [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)];
        }
        r.row.way[big] = way;
        let q = r.row.at[big];
        f.ev("ac_lean", k as i64, [q[0], q[1], way[0], way[1]].map(fv).to_vec());
    }
    if !r.crashed && b >= CRASH {
        r.crashed = true;
        let (q, way) = (r.row.at[big], r.row.way[big]);
        let len = TALL * SCALE[big];
        let p = f.balls[o].p;
        let (off, along) = beside(p, q, way, len);
        let half = 0.5 * WIDE * SCALE[big];
        let r_o = radius(f, o);
        let square = off < half && along > 0.2;
        let edge = off < half + r_o;
        let mut hit = 0;
        if edge && !f.balls[o].held {
            let dmg = if square { DMG_CRASH } else { DMG_EDGE };
            if f.damage(k, o, dmg, "crash", p, 0) {
                hit = if square { 2 } else { 1 };
                // squirted out from under it, on past the end
                send(f, o, way, KNOCK_CRASH);
            }
        }
        let mid = geom::add(q, geom::scale(way, 0.5 * len));
        f.ev("ac_crash", k as i64, vec![fv(mid[0]), fv(mid[1]), iv(hit)]);
    }
    if b >= END || f.winner.is_some() {
        end(f, k, &r, false);
        return;
    }
    f.brain.altcl[k].reaction = Some(r);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever the enemy and the clarinet stand, every chair stands inside the ropes, no two at one spot, none on top
    /// of the enemy, and the biggest can reach it.
    #[test]
    fn the_row_fits_wherever_they_stand() {
        let lim = 2.35;
        let mut near = 0;
        for i in 0..=12 {
            for j in 0..=12 {
                let foe = [
                    -lim + 2.0 * lim * f64::from(i) / 12.0,
                    -lim + 2.0 * lim * f64::from(j) / 12.0,
                ];
                for me in [[0.0, 0.0], [-1.5, 1.0], [2.0, -2.0]] {
                    let row = layout(foe, me, 3.0);
                    for (n, scale) in SCALE.iter().enumerate() {
                        let half = 0.5 * WIDE * scale;
                        assert!(row.at[n].iter().all(|x| x.abs() + 0.7 * half <= 3.0), "{foe:?} {n}");
                        assert!((geom::norm(row.way[n]) - 1.0).abs() < 1e-9);
                        if geom::norm(geom::sub(row.at[n], foe)) < 0.85 {
                            near += 1;
                        }
                    }
                    for n in 1..N {
                        let gap = geom::norm(geom::sub(row.at[n], row.at[n - 1]));
                        assert!(gap > 0.45 * TALL * SCALE[n - 1], "{foe:?}: chairs {n} apart {gap}");
                        // near enough to be knocked over by the one before it
                        assert!(gap < 0.75 * TALL * SCALE[n - 1], "{foe:?}: chairs {n} apart {gap}");
                    }
                    let big = geom::norm(geom::sub(row.at[N - 1], foe));
                    assert!((0.9..3.6).contains(&big), "{foe:?}: the biggest is {big} away");
                }
            }
        }
        assert!(near < 20, "{near} chairs open on top of the enemy");
    }

    /// The chairs fall in order, each before the next, and the wave only ever gets faster until the biggest.
    #[test]
    fn the_wave_gets_faster() {
        for i in 1..N {
            assert!(TIP[i] > TIP[i - 1] && SCALE[i] > SCALE[i - 1] && OPEN[i] > OPEN[i - 1]);
        }
        for i in 2..N - 1 {
            assert!(TIP[i] - TIP[i - 1] <= TIP[i - 1] - TIP[i - 2] + 1e-9);
        }
        const { assert!(OPEN[N - 1] < SIT && SIT < TIP[0] && LOCK > TIP[N - 1] && CRASH > LOCK) };
    }
}
