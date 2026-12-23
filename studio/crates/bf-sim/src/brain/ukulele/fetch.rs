//! Its level 2 special, FETCH!: a birch stick, held behind its back where only we can see it. The first time it fakes a huge
//! throw, and the enemy runs after nothing with its nose into the ropes; a second, tiny one, and it runs into a corner post
//! (which stays crooked); then it refuses, sits, its back turned, and the stick really flies. The second time it refuses at
//! once, and is hit at once. The third time it holds its paws over its head, nothing comes, one ear peeks, and there it is.
//!
//! Only the enemy's feet are the Ukulele's: its weapon goes on, unless it is what moves them.
//!
//! Events: `ukf_start` (when, which visit (0, 1, 2), where it stands x, y, which way it throws: -1 the picture's left, 1 its
//! right, the beat); `ukf_fake` (0 or 1, x, y, there x, y, when); `ukf_crash` (0 the ropes, 1 the post, x, y);
//! `ukf_refuse` (x, y, 1 if it covers its head); `ukf_peek` (x, y); `ukf_throw` (from x, y, when, when it lands); `ukf_bonk`
//! (x, y); `ukf_end`. Hits: `fetch` (the ropes and the post), `stick`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    Does, TUNE, carry_me, clamp, free, from_screen, fv, inside, iv, lerp, on_beat, on_screen, release, set_down,
    smooth, sway, take, to_rope, unit,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from the start, the first visit: the swing (the enemy is off), the ropes; the twitch, the post; its back is turned,
/// the stick leaves, it lands, the enemy may go.
pub const SWING: f64 = 2.4;
pub const ROPES: f64 = 3.5;
pub const TWITCH: f64 = 5.1;
pub const POST: f64 = 6.5;
pub const REFUSE: f64 = 7.0;
pub const THROW: [f64; 3] = [7.0, 2.0, 5.0];
pub const BONK: [f64; 3] = [8.0, 3.0, 5.5];
/// Beats after the start that it turns its back on the later visits, and that an ear peeks on the third.
const AT_ONCE: f64 = 0.6;
const PEEK: f64 = 4.5;
/// Beats after the bonk that it is over.
const DAZED: f64 = 0.6;
/// How far from the post it sits down again.
const BACK_OFF: f64 = 1.1;
const DMG_ROPES: f64 = 4.0;
const DMG_POST: f64 = 6.0;
const DMG_STICK: [f64; 3] = [6.5, 7.5, 7.5];

/// A FETCH! under way.
#[derive(Clone, Debug)]
pub struct Fetch {
    t0: f64,
    visit: usize,
    /// Which way it throws.
    way: f64,
    from: V2,
    at: V2,
    /// What has happened: how many of the beats below are over.
    done: usize,
    /// The enemy runs: from when to when, from where to where.
    run: Option<(f64, f64, V2, V2, usize)>,
    /// Where the enemy sits.
    sits: Option<(V2, V2, f64)>,
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let visit = {
        let s = &mut f.brain.ukulele[k];
        let n = s.fetches;
        s.fetches += 1;
        if n == 0 { 0 } else { 1 + ((n - 1) % 2) as usize }
    };
    // it stands on the enemy's own side of the picture, so that there is a long way to run
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let x = on_screen(foe).0;
    let side = if x.abs() < 0.3 {
        if on_screen(me).0 > 0.0 { 1.0 } else { -1.0 }
    } else {
        x.signum()
    };
    let lim = f.rules.a - radius(f, k);
    let mut at = (f64::MIN, me);
    for (sx, sy) in [(2.5, 0.5), (2.5, -0.5), (1.7, 1.5), (1.7, -1.5), (1.0, 2.0)] {
        let p = inside(from_screen(side * sx, sy), lim);
        let gain = geom::norm(geom::sub(p, foe)).min(2.2) - 0.05 * geom::norm(geom::sub(p, me));
        if gain > at.0 {
            at = (gain, p);
        }
    }
    let at = at.1;
    f.brain.ukulele[k].fetch = Some(Fetch {
        t0,
        visit,
        way: -side,
        from: me,
        at,
        done: 0,
        run: None,
        sits: None,
    });
    let beat = f.rules.beat;
    f.ev(
        "ukf_start",
        k as i64,
        vec![
            fv(t0),
            iv(visit as i64),
            fv(at[0]),
            fv(at[1]),
            iv(-side as i64),
            fv(beat),
        ],
    );
}

/// The enemy is off after nothing, to be there at `t1`: straight across the picture into the ropes, or into the post.
fn run(f: &mut Fight, k: usize, d: &mut Fetch, which: usize, t1: f64) {
    if !free(f, k) {
        return;
    }
    let o = 1 - k;
    let lim = f.rules.a - radius(f, o);
    let from = f.balls[o].p;
    let to = if which == 0 {
        let u = from_screen(d.way, 0.0);
        geom::add(from, geom::scale(u, to_rope(from, u, lim)))
    } else {
        [lim * d.way, -lim * d.way]
    };
    f.balls[o].slow = 0.0;
    d.run = Some((f.t, t1, from, to, which));
    f.brain.ukulele[k].does = Does::Runs;
    take(f, k, from);
    f.ev(
        "ukf_fake",
        k as i64,
        vec![iv(which as i64), fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(t1)],
    );
}

/// It sits down where it is, or `off` that far from there towards the middle, its back turned or its paws over its head.
fn refuse(f: &mut Fight, k: usize, d: &mut Fetch, off: f64, covers: bool) {
    if !free(f, k) {
        return;
    }
    let p = f.balls[1 - k].p;
    let to = geom::add(p, geom::scale(unit(geom::scale(p, -1.0)), off));
    d.sits = Some((p, to, f.t));
    f.brain.ukulele[k].does = if covers { Does::Covers } else { Does::Refuses };
    take(f, k, p);
    f.ev(
        "ukf_refuse",
        k as i64,
        vec![fv(to[0]), fv(to[1]), iv(i64::from(covers))],
    );
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut d) = f.brain.ukulele[k].fetch.clone() else {
        return;
    };
    if super::lost(f, k) && f.brain.ukulele[k].me.is_none() || super::gripped(f, k) {
        end(f, k);
        return;
    }
    if f.brain.ukulele[k].foe.is_some() && super::gripped(f, o) {
        d.run = None;
        d.sits = None;
        release(f, k, [0.0, 0.0], 0.0);
    }
    let since = (t - d.t0) / beat;
    // it hops to its place, and stays there
    let u = clamp(since / 0.8, 0.0, 1.0);
    carry_me(f, k, lerp(d.from, d.at, smooth(u)), 1.7 * dmath::sin(PI * u));

    if let Some((a, b, from, to, which)) = d.run {
        let u = clamp((t - a) / (b - a).max(1e-6), 0.0, 1.0);
        // it spins its feet on the spot first
        let x = clamp((u - 0.2) / 0.8, 0.0, 1.0);
        let p = lerp(from, to, x * (0.55 + 0.45 * x));
        take(f, k, p);
        if t + 1e-9 >= b {
            d.run = None;
            crash(f, k, &mut d, which, to);
        }
    }
    if let Some((from, to, at)) = d.sits {
        let u = clamp((t - at) / (0.6 * beat), 0.0, 1.0);
        take(f, k, lerp(from, to, smooth(u)));
    }
    let v = d.visit;
    let due = |b: f64| since + 1e-9 >= b;
    match (v, d.done) {
        (0, 0) if due(SWING) => {
            let t1 = d.t0 + ROPES * beat;
            run(f, k, &mut d, 0, t1);
            d.done += 1;
        }
        (0, 1) if due(TWITCH) => {
            let t1 = d.t0 + POST * beat;
            run(f, k, &mut d, 1, t1);
            d.done += 1;
        }
        // (whatever happened to the run, the stick flies)
        (0, 2) if due(THROW[0]) => throw(f, k, &mut d),
        (1 | 2, 0) if due(AT_ONCE) => {
            refuse(f, k, &mut d, 0.0, v == 2);
            d.done += 1;
        }
        (1, 1) if due(THROW[1]) => throw(f, k, &mut d),
        (2, 1) if due(PEEK) => {
            let p = f.balls[o].p;
            f.ev("ukf_peek", k as i64, vec![fv(p[0]), fv(p[1])]);
            d.done += 1;
        }
        (2, 2) if due(THROW[2]) => throw(f, k, &mut d),
        (_, 3) if due(BONK[v]) => {
            let p = f.balls[o].p;
            f.ev("ukf_bonk", k as i64, vec![fv(p[0]), fv(p[1])]);
            let dmg = DMG_STICK[v] * sway(f) * TUNE;
            f.damage(k, o, dmg, "stick", p, 0);
            d.done = 4;
        }
        (_, 4) if due(BONK[v] + DAZED) => {
            end(f, k);
            return;
        }
        _ => {}
    }
    f.brain.ukulele[k].fetch = Some(d);
}

/// The stick leaves its hand, end over end.
fn throw(f: &mut Fight, k: usize, d: &mut Fetch) {
    let p = f.balls[k].p;
    let t1 = d.t0 + BONK[d.visit] * f.rules.beat;
    let t = f.t;
    f.ev("ukf_throw", k as i64, vec![fv(p[0]), fv(p[1]), fv(t), fv(t1)]);
    d.done = 3;
}

/// The enemy is where the stick was not.
fn crash(f: &mut Fight, k: usize, d: &mut Fetch, which: usize, at: V2) {
    let o = 1 - k;
    f.ev("ukf_crash", k as i64, vec![iv(which as i64), fv(at[0]), fv(at[1])]);
    let dmg = [DMG_ROPES, DMG_POST][which] * sway(f) * TUNE;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    if f.damage(k, o, dmg, "fetch", at, which as i64) {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    if which == 0 {
        release(f, k, from_screen(-d.way, 0.35), 0.4);
    } else {
        refuse(f, k, d, BACK_OFF, false);
    }
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    release(f, k, way, 0.3);
    set_down(f, k);
    f.brain.ukulele[k].fetch = None;
    f.ev("ukf_end", k as i64, Vec::<Value>::new());
}
