//! CATCH ME, the Bass Clarinet's level 2 special, in two versions that take turns. First it leaps, sure of being caught: the
//! enemy catches it over its head, sinks step by step while a scale comes down, pushes its knees straight again, proud, and
//! goes flat. The next time the roles are swapped: it lifts the enemy, a bouquet flies in from the crowd, and it drops the
//! enemy to catch the flowers.
//!
//! An enemy that cannot be held does not catch it (it skids on along the floor), or is not there to be lifted (it lifts
//! nothing at all, very proudly).
//!
//! Events: `bcc_start` (when, the version: 0 it leaps, 1 it lifts, itself x, y, the enemy x, y); `bcc_catch` (1 if it worked, x,
//! y); `bcc_sink` (which: 0 to 2 down, 3 the knees go straight, x, y); `bcc_splat` (x, y); `bcc_go` (x, y, where the enemy will
//! land x, y); `bcc_bonk` (x, y); `bcc_skid` (from x, y, to x, y, when it is there, 1 if it hit the enemy); `bcc_end`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{Foe, U2, bv, carry_me, dist, ease_out, fv, inside, iv, lerp, over, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of the bar the two versions start on: their big blows then fall on a first or a third beat.
pub const LEAPS: [i64; 2] = [0, 2];
pub const LIFTS: [i64; 2] = [1, 3];
/// The leap, in beats from the start: it runs, it takes off, it is caught, the steps down, the knees go straight, SPLAT, it
/// steps off, it is over.
const RUNS: f64 = 1.75;
const OFF: f64 = 3.0;
pub const CAUGHT: f64 = 4.0;
const SINKS: [f64; 4] = [5.0, 5.5, 6.0, 6.5];
pub const SPLAT: f64 = 8.0;
const STEPS: f64 = 8.5;
const LEFT: f64 = 9.5;
/// The skid of a leap nobody caught.
const SKIDS: f64 = 1.5;
const MISSED: f64 = 6.5;
/// The lift: it has the enemy, the bouquet is there, it lets go, BONK, it is over.
pub const LIFTED: f64 = 2.0;
const FLOWERS: f64 = 4.0;
pub const GO: f64 = 6.0;
pub const BONK: f64 = 7.0;
const SMELLS: f64 = 8.25;
const NOTHING: f64 = 5.0;
/// How long its run-up is, and how far an enemy runs to be under it.
const RUN_UP: f64 = 3.1;
const RUN_TO: f64 = 1.2;

const DMG_SINK: f64 = 0.5;
const DMG_SPLAT: f64 = 10.0;
const DMG_SKID: f64 = 2.5;
const DMG_LIFT: f64 = 1.0;
const DMG_BONK: f64 = 11.0;

/// One under way.
#[derive(Clone, Debug)]
pub struct Catch {
    t0: f64,
    lifts: bool,
    worked: Option<bool>,
    /// Where it stood, where its run-up begins, where it is caught or lifts; where the enemy was then.
    me: V2,
    back: V2,
    at: V2,
    foe: V2,
    /// Where it goes at the end, or skids to.
    to: V2,
    done: usize,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = super::on_beat(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let lim = f.rules.a - radius(f, k);
    let s = &mut f.brain.bclar[k];
    let lifts = s.catches % 2 == 1;
    s.catches += 1;
    s.out = 0.0;
    s.catch = Some(Catch {
        t0,
        lifts,
        worked: None,
        me,
        back: run_up(me, foe, lim),
        at: foe,
        foe,
        to: me,
        done: 0,
    });
    super::super::accordion::unfold(f, 1 - k);
    f.ev(
        "bcc_start",
        k as i64,
        vec![
            fv(t0),
            iv(i64::from(lifts)),
            fv(me[0]),
            fv(me[1]),
            fv(foe[0]),
            fv(foe[1]),
        ],
    );
}

/// Where its run-up begins: far enough from the enemy, across the picture rather than into it, and not far to go.
fn run_up(me: V2, foe: V2, lim: f64) -> V2 {
    let mut best: Option<(f64, V2)> = None;
    for i in 0..24 {
        let u = super::dirv(f64::from(i) * PI / 12.0);
        let p = inside(geom::add(foe, geom::scale(u, RUN_UP)), lim - 0.2);
        let cost = 1.5 * (RUN_UP - dist(p, foe)).max(0.0) + 0.25 * dist(p, me) + 0.6 * super::blind(u);
        if best.is_none_or(|(b, _)| cost < b - 1e-12) {
            best = Some((cost, p));
        }
    }
    best.map_or(me, |(_, p)| p)
}

fn end(f: &mut Fight, k: usize, way: V2, boost: f64) {
    release(f, k, way, boost);
    set_down(f, k);
    f.brain.bclar[k].catch = None;
    over(f, k, 0.5);
    f.ev("bcc_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut c) = f.brain.bclar[k].catch.clone() else {
        return;
    };
    let o = 1 - k;
    let s = (f.t - c.t0) / f.rules.beat;
    if super::lost(f, k) || (c.worked == Some(true) && super::gripped(f, o)) {
        let way = geom::sub(f.balls[o].p, f.balls[k].p);
        end(f, k, way, 0.0);
        return;
    }
    if c.lifts {
        lifts(f, k, &mut c, s);
    } else {
        leaps(f, k, &mut c, s);
    }
    if f.brain.bclar[k].catch.is_some() {
        f.brain.bclar[k].catch = Some(c);
    }
}

/// Whether the enemy can be taken hold of now.
fn willing(f: &Fight, k: usize) -> bool {
    super::free(f, k) && f.balls[1 - k].shield <= 0.0 && !super::heavy_feet(f, 1 - k)
}

/// The one that leaps.
fn leaps(f: &mut Fight, k: usize, c: &mut Catch, s: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let foe_lim = f.rules.a - radius(f, o);
    if s < OFF {
        if s < RUNS {
            carry_me(f, k, lerp(c.me, c.back, smooth(s / (RUNS - 0.15))));
        } else {
            c.foe = f.balls[o].p;
            // it takes off halfway through its run
            let off = lerp(c.back, c.foe, 0.42);
            let u = (s - RUNS) / (OFF - RUNS);
            carry_me(f, k, lerp(c.back, off, u * u * (1.6 - 0.6 * u)));
        }
        if s > 1.25 && willing(f, k) {
            f.brain.bclar[k].foe_does = Foe::Ready;
        } else {
            f.brain.bclar[k].foe_does = Foe::Own;
        }
        return;
    }
    if c.worked.is_none() {
        // it is in the air: does anybody run to catch it?
        let foe = f.balls[o].p;
        let yes = willing(f, k) && dist(foe, f.balls[k].p) < 5.5;
        c.worked = Some(yes);
        c.foe = foe;
        c.back = f.balls[k].p;
        let gap = geom::sub(foe, c.back);
        let d = geom::norm(gap);
        let nearer = geom::scale(gap, -((d - 1.9).clamp(0.0, RUN_TO)) / d.max(1e-6));
        c.at = inside(geom::add(foe, geom::scale(nearer, 0.7)), foe_lim - 0.15);
        if yes {
            super::hands_off(f, o);
            f.balls[o].boost = 0.0;
            f.brain.bclar[k].foe_does = Foe::Ready;
            take_whole(f, k, foe);
        } else {
            f.brain.bclar[k].foe_does = Foe::Own;
        }
    }
    let yes = c.worked == Some(true);
    if s < CAUGHT {
        let u = (s - OFF) / (CAUGHT - OFF);
        f.brain.bclar[k].me_z = 2.6 * dmath::sin(0.5 * PI * u).max(0.0);
        if yes {
            // it runs to be under it
            let p = lerp(c.foe, c.at, smooth(u * 1.15));
            take_whole(f, k, p);
        } else if s < OFF + 0.4 {
            c.at = f.balls[o].p;
        }
        carry_me(f, k, lerp(c.back, c.at, u));
        return;
    }
    if !yes {
        skids(f, k, c, s);
        return;
    }
    take_whole(f, k, c.at);
    if c.done == 0 {
        c.done = 1;
        f.brain.bclar[k].foe_does = Foe::Holds;
        f.ev("bcc_catch", k as i64, vec![iv(1), fv(c.at[0]), fv(c.at[1])]);
    }
    if s < SPLAT {
        // four steps, the last of them up again
        let down: f64 = (0..3).map(|i| 0.33 * smooth((s - SINKS[i]) / 0.2)).sum();
        let up = 0.7 * smooth((s - SINKS[3]) / 0.9);
        f.brain.bclar[k].me_z = 2.6 - down + up;
        carry_me(f, k, c.at);
        while c.done < 5 && s + 1e-9 >= SINKS[c.done - 1] {
            let i = c.done - 1;
            c.done += 1;
            f.ev("bcc_sink", k as i64, vec![iv(i as i64), fv(c.at[0]), fv(c.at[1])]);
            if i < 3 {
                super::blow(f, k, DMG_SINK, "sink", c.at, true);
            }
        }
        return;
    }
    if c.done < 6 {
        c.done = 6;
        f.brain.bclar[k].foe_does = Foe::Flat;
        f.brain.bclar[k].me_z = 0.0;
        f.ev("bcc_splat", k as i64, vec![fv(c.at[0]), fv(c.at[1])]);
        let dmg = DMG_SPLAT * super::sway(f, super::SWAY);
        super::blow(f, k, dmg, "splat", c.at, false);
        // it will step off toward the middle of the ring
        let side = if geom::dot(c.at, U2) > 0.0 { -1.0 } else { 1.0 };
        let way = geom::scale(U2, side);
        c.to = inside(geom::add(c.at, geom::scale(way, 1.9)), f.rules.a - radius(f, k));
        f.brain.bclar[k].t_hit = f.t;
        if f.winner.is_some() {
            return;
        }
    }
    let u = (s - STEPS) / (LEFT - STEPS);
    if u > 0.0 {
        f.brain.bclar[k].me_z = 0.35 * dmath::sin(PI * u.min(1.0)).max(0.0);
    }
    carry_me(f, k, lerp(c.at, c.to, smooth(u)));
    if s + 1e-9 >= LEFT {
        let way = geom::sub(c.at, c.to);
        end(f, k, way, 0.5);
        let b = &mut f.balls[o];
        b.stun = b.stun.max(0.25 * beat);
    }
}

/// Nobody caught it.
fn skids(f: &mut Fight, k: usize, c: &mut Catch, s: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let lim = f.rules.a - radius(f, k);
    if c.done == 0 {
        c.done = 1;
        f.brain.bclar[k].me_z = 0.0;
        let me = f.balls[k].p;
        let way = super::unit(geom::sub(c.at, c.back));
        c.at = me;
        c.to = inside(geom::add(me, geom::scale(way, 2.5)), lim);
        f.ev("bcc_catch", k as i64, vec![iv(0), fv(me[0]), fv(me[1])]);
        let hit = super::nearest(f.balls[o].p, me, c.to) < 1.2 && !super::gone(f, o);
        f.ev(
            "bcc_skid",
            k as i64,
            vec![
                fv(me[0]),
                fv(me[1]),
                fv(c.to[0]),
                fv(c.to[1]),
                fv(t + SKIDS * beat),
                bv(hit),
            ],
        );
    }
    let u = ease_out((s - CAUGHT) / SKIDS);
    carry_me(f, k, lerp(c.at, c.to, u));
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if c.done == 1 && s < CAUGHT + SKIDS && dist(me, foe) < 1.25 {
        c.done = 2;
        if super::blow(f, k, DMG_SKID, "skid", foe, false) {
            f.knock(o, geom::sub(foe, me), 0.7);
        }
    }
    if s + 1e-9 >= MISSED && f.winner.is_none() {
        let way = geom::sub(f.balls[o].p, f.balls[k].p);
        end(f, k, way, 0.0);
    }
}

/// The one that lifts.
fn lifts(f: &mut Fight, k: usize, c: &mut Catch, s: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let lim = f.rules.a - radius(f, k);
    if s < LIFTED {
        // it goes to the enemy, as fast as it has to
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let gap = geom::sub(foe, me);
        let far = (geom::norm(gap) - 1.2).max(0.0);
        let left = ((LIFTED - 0.2 - s) * beat).max(f.rules.dt);
        let to = geom::sub(foe, geom::scale(super::unit(gap), 1.2));
        super::glide(f, k, to, (far / left).clamp(1.5, 9.0));
        f.brain.bclar[k].foe_does = Foe::Own;
        return;
    }
    if c.worked.is_none() {
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let yes = willing(f, k) && dist(me, foe) < 2.2;
        c.worked = Some(yes);
        // it lifts well inside the ring, so that there is room to drop somebody beside it
        c.at = inside(me, lim - 0.5);
        c.me = me;
        c.foe = foe;
        let side = if geom::dot(c.at, U2) > 0.0 { -1.0 } else { 1.0 };
        c.to = inside(
            geom::add(
                c.at,
                geom::add(geom::scale(U2, 1.35 * side), geom::scale(super::D2, 0.35)),
            ),
            f.rules.a - radius(f, o),
        );
        if yes {
            super::hands_off(f, o);
            f.balls[o].boost = 0.0;
            f.brain.bclar[k].foe_does = Foe::Lifted;
            take_whole(f, k, foe);
            super::blow(f, k, DMG_LIFT, "sink", foe, true);
        }
        f.ev("bcc_catch", k as i64, vec![bv(yes), fv(foe[0]), fv(foe[1])]);
    }
    carry_me(f, k, lerp(c.me, c.at, smooth((s - LIFTED) / 0.5)));
    let me = f.balls[k].p;
    if c.worked == Some(false) {
        if s + 1e-9 >= NOTHING {
            let way = geom::sub(f.balls[o].p, me);
            end(f, k, way, 0.0);
        }
        return;
    }
    if s < GO {
        let u = smooth((s - LIFTED) / 0.6);
        f.brain.bclar[k].foe_z = 2.9 * u + 0.06 * dmath::sin(PI * 4.0 * s);
        take_whole(f, k, lerp(c.foe, me, u));
        if c.done == 0 && s + 1e-9 >= FLOWERS {
            c.done = 1;
        }
        return;
    }
    if c.done < 2 {
        c.done = 2;
        f.brain.bclar[k].foe_does = Foe::Dropped;
        f.ev("bcc_go", k as i64, vec![fv(me[0]), fv(me[1]), fv(c.to[0]), fv(c.to[1])]);
    }
    if s < BONK {
        // it hangs there for a moment, and then it knows
        let u = ((s - GO - 0.3) / (BONK - GO - 0.3)).clamp(0.0, 1.0);
        f.brain.bclar[k].foe_z = 2.9 * (1.0 - u * u) + 0.12 * dmath::sin(PI * ((s - GO) / 0.3).min(1.0));
        take_whole(f, k, lerp(me, c.to, smooth((s - GO) / (BONK - GO))));
        return;
    }
    take_whole(f, k, c.to);
    f.brain.bclar[k].foe_z = 0.0;
    if c.done < 3 {
        c.done = 3;
        f.brain.bclar[k].foe_does = Foe::Flat;
        f.ev("bcc_bonk", k as i64, vec![fv(c.to[0]), fv(c.to[1])]);
        let dmg = DMG_BONK * super::sway(f, super::SWAY);
        super::blow(f, k, dmg, "bonk", c.to, false);
        f.brain.bclar[k].t_hit = f.t;
        if f.winner.is_some() {
            return;
        }
    }
    if s + 1e-9 >= SMELLS {
        let way = geom::sub(c.to, me);
        end(f, k, way, 0.6);
    }
}
