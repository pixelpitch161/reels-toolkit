//! BIGGER BOAT, the CONTRABASS CLARINET's last special in form 2 (in the place of the roster's SHIP'S HORN): once, when it
//! is low.
//!
//! Five toots, a heave, and all the lights in the fog come on. They were only the bridge. The bow of a ship as high as a
//! house comes over the post and down the ring, the tug full astern before it. The enemy runs at it: *tink*. The tug gives
//! its rope one tiny pull, and the ship goes on, down the whole ring into the near ropes, with the enemy flat on its stem. Then the
//! tug's tyre bumps the hull, and one of its two anchors comes down on the enemy.
//!
//! Places on the screen's own axes: *across* is along `U` (to the right), *depth* along `D` (toward the camera).
//!
//! Events: `kcs_start` (when), `kcs_bow` (when it comes out of the fog, how far across its stem is, the depth at which it stops
//! first, when), `kcs_tink` (where), `kcs_pull` (when), `kcs_push` (0 to 2, where), `kcs_boop` (where the tyre meets the
//! hull), `kcs_anchor` (where, its side: -1 left, 1 right; 1 if it hit), `kcs_end` (1 if it had the enemy to the end).

use super::*;
use crate::brain::pacing;

/// The heave, and when the lights that are missing have come on.
const HEAVES_AT: f64 = 1.0;
const LIGHTS: f64 = 2.5;
/// The bow comes out of the fog, and stops for the first time.
const COMES: f64 = 4.0;
const STOPS: f64 = 8.0;
/// The enemy stares, runs at it, and may still do so until.
const STARES: f64 = 6.0;
const RUNS: f64 = 7.0;
const TRIES: f64 = 9.0;
/// The tug's tiny pull, the ship's way to the near ropes, the tyre on the hull, the anchor, the peep, the end.
const PULLS: f64 = 9.0;
const PUSHES: [f64; 3] = [10.0, 11.0, 12.0];
const BOOPS: f64 = 13.0;
const DROPS: f64 = 14.0;
const PEEPS: f64 = 15.0;
const ENDS: f64 = 16.0;
/// It ends then when nobody was there.
const PAST: f64 = 13.0;
/// How far across the stem may be, and the depths at which it stops first.
const ACROSS: f64 = 1.2;
const DEPTH: (f64, f64) = (-1.3, 0.2);
/// How far before the stem the tug goes, and how far beside it later; how near the hull its tyre comes.
const BEFORE: f64 = 1.75;
const BESIDE: f64 = 2.15;
/// How wide the bow wave is that takes along whoever is not on the stem.
const WAVE: f64 = 1.3;
/// Damage, of 100 HP.
const DMG_TINK: f64 = 0.1;
const DMG_PUSH: f64 = 1.6;
const DMG_ANCHOR: f64 = 13.0;
const DMG_WAVE: f64 = 4.0;
const KNOCK: f64 = 1.6;
/// How much of a hit lands on the tug: before the enemy is on the stem, and from then on.
const COMING: f64 = 0.35;
const THERE: f64 = 0.12;

/// The special under way.
#[derive(Clone, Debug)]
pub struct Liner {
    t0: f64,
    from: V2,
    base: V2,
    /// Where the tug was when the bow came out.
    ahead: Option<V2>,
    lights: bool,
    /// How far across the stem is; the depth of its first stop, and of its last.
    across: f64,
    first: f64,
    last: f64,
    /// The side the tug slips to (-1 left, 1 right); the anchor of the other side comes down.
    side: f64,
    /// Whether the enemy is on the stem (`None`: not yet), where it ran from, when.
    has: Option<bool>,
    at: V2,
    x_in: f64,
    tink: bool,
    pull: bool,
    pushes: usize,
    boop: bool,
    drop: bool,
    let_go: bool,
    peep: bool,
    wave: bool,
}

/// How much of a hit lands on the tug at `t`.
pub(super) fn guard(s: &Liner, _t: f64, _beat: f64) -> f64 {
    if s.has == Some(true) { THERE } else { COMING }
}

/// The place `across` and `depth`.
fn spot(across: f64, depth: f64) -> V2 {
    geom::add(geom::scale(U, across), geom::scale(D, depth))
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Liner {
    let (me, base) = (f.balls[k].p, hauling(f, k));
    f.ev("kcs_start", k as i64, vec![fv(t0)]);
    toot(f, k, 5, t0);
    Liner {
        t0,
        from: me,
        base,
        ahead: None,
        lights: false,
        across: 0.0,
        first: 0.0,
        last: 0.0,
        side: 1.0,
        has: None,
        at: [0.0, 0.0],
        x_in: 0.0,
        tink: false,
        pull: false,
        pushes: 0,
        boop: false,
        drop: false,
        let_go: false,
        peep: false,
        wave: false,
    }
}

/// The depth of the stem on beat `x`.
fn stem(f: &Fight, s: &Liner, x: f64) -> f64 {
    let back = -f.rules.a / S2 - 0.4;
    if x < STOPS {
        let u = clamp((x - COMES) / (STOPS - COMES), 0.0, 1.0);
        // it does not hurry, and it does not brake
        back + (s.first - back) * (0.3 * smooth(u) + 0.7 * ease_out(u))
    } else {
        let u = (x - PULLS - 0.15) / (PUSHES[2] - PULLS - 0.15);
        s.first + (s.last - s.first) * (0.5 * smooth(u) + 0.5 * clamp(u, 0.0, 1.0))
    }
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Liner, torn: bool) -> Option<Liner> {
    let (o, beat) = (1 - k, f.rules.beat);
    let x = (f.t - s.t0) / beat + 1e-9;
    let r = radius(f, o);
    if torn {
        return over(f, k, &s, false);
    }
    if !s.lights && x >= HEAVES_AT + 0.5 {
        s.lights = true;
        haul(f, k, MOST, s.t0 + LIGHTS * beat);
    }
    if s.ahead.is_none() && x >= COMES {
        out_of_the_fog(f, k, &mut s);
    }
    place(f, k, &s, x);
    if x >= STARES && s.has.is_none() {
        stares(f, o);
    }
    let on_stem = |f: &Fight, x: f64| spot(s.across, stem(f, &s, x) + r);
    match s.has {
        None if x >= RUNS => {
            if free(f, o) {
                s.has = Some(true);
                (s.at, s.x_in) = (f.balls[o].p, x);
                let at = s.at;
                take(f, k, at, 7, 0.0);
                clear(f, k);
            } else if x >= TRIES {
                s.has = Some(false);
            }
        }
        None => {}
        Some(false) => {
            if !s.pull && x >= PULLS {
                pull(f, k, &mut s);
            }
            if !s.wave && x >= PULLS + 0.5 {
                wave(f, k, &mut s, x);
            }
            if x >= PAST {
                return over(f, k, &s, false);
            }
        }
        Some(true) if !s.let_go => {
            // it takes a run at it: whole, or whatever is left until the stem is there
            let hits = STOPS.max(s.x_in + 0.5);
            if x < hits {
                let u = clamp((x - s.x_in) / (hits - s.x_in), 0.0, 1.0);
                let to = on_stem(f, x);
                // a step back first
                let back = geom::scale(
                    unit(geom::sub(s.at, to)),
                    0.35 * bf_core::dmath::sin(std::f64::consts::PI * (u / 0.4).min(1.0)),
                );
                let p = geom::add(between(s.at, to, clamp((u - 0.3) / 0.7, 0.0, 1.0)), back);
                take(f, k, p, 7, 0.0);
            } else {
                let p = on_stem(f, x);
                take(f, k, p, if x >= DROPS { 9 } else { 8 }, 0.0);
            }
            if !s.tink && x >= hits {
                s.tink = true;
                let p = f.balls[o].p;
                f.ev("kcs_tink", k as i64, vec![fv(p[0]), fv(p[1])]);
                hit(f, k, DMG_TINK, "tink", p, false);
            }
            if !s.pull && x >= PULLS {
                pull(f, k, &mut s);
            }
            if s.pushes < PUSHES.len() && x >= PUSHES[s.pushes] {
                let p = f.balls[o].p;
                f.ev("kcs_push", k as i64, vec![iv(s.pushes as i64), fv(p[0]), fv(p[1])]);
                s.pushes += 1;
                hit(f, k, DMG_PUSH, "stem", p, false);
            }
            if !s.drop && x >= DROPS {
                s.drop = true;
                let p = f.balls[o].p;
                let data = vec![fv(p[0]), fv(p[1]), iv(-s.side as i64), iv(1)];
                f.ev("kcs_anchor", k as i64, data);
                hit(f, k, DMG_ANCHOR, "anchor", p, true);
                pacing::flung(f, o);
            }
            if x >= DROPS + 0.35 {
                s.let_go = true;
                // out from under it, to the tug's side, up the ropes
                let way = astray(f, unit(spot(s.side, -0.8)), 0.25);
                put_down(f, k, way, KNOCK);
            }
        }
        Some(true) => {}
    }
    if s.has == Some(true) {
        if !s.boop && x >= BOOPS {
            s.boop = true;
            let p = geom::add(f.balls[k].p, geom::scale(U, -s.side * BOW));
            f.ev("kcs_boop", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        if !s.peep && x >= PEEPS {
            s.peep = true;
            let t = s.t0 + PEEPS * beat;
            toot(f, k, 1, t);
        }
        if x >= ENDS {
            return over(f, k, &s, true);
        }
    }
    Some(s)
}

/// Beat 4: where it comes down the ring is settled.
fn out_of_the_fog(f: &mut Fight, k: usize, s: &mut Liner) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let r = radius(f, o);
    s.ahead = Some(me);
    s.across = clamp(geom::dot(foe, U), -ACROSS, ACROSS);
    s.first = clamp(geom::dot(foe, D) - 0.5, DEPTH.0, DEPTH.1);
    // the near ropes, there
    s.last = (f.rules.a - r) / S2 - s.across.abs() - r;
    s.first = s.first.min(s.last - 0.8);
    // the tug slips to the side where there is more room
    s.side = if s.across > 0.0 { -1.0 } else { 1.0 };
    let beat = f.rules.beat;
    let data = vec![
        fv(s.t0 + COMES * beat),
        fv(s.across),
        fv(s.first),
        fv(s.t0 + STOPS * beat),
        fv(s.last),
        fv(s.side),
    ];
    f.ev("kcs_bow", k as i64, data);
}

/// The tug gives its rope one tiny pull.
fn pull(f: &mut Fight, k: usize, s: &mut Liner) {
    s.pull = true;
    f.ev("kcs_pull", k as i64, vec![fv(s.t0 + PULLS * f.rules.beat)]);
}

/// Nobody ran at it: the bow wave takes the enemy aside if it is near.
fn wave(f: &mut Fight, k: usize, s: &mut Liner, x: f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let (u, d) = (geom::dot(foe, U) - s.across, geom::dot(foe, D));
    let b = &f.balls[o];
    if b.held || b.carried || gone(f, o) || x > PUSHES[2] {
        return;
    }
    if u.abs() < WAVE && d < stem(f, s, x) + 1.2 {
        s.wave = true;
        let way = unit(spot(if u >= 0.0 { 1.0 } else { -1.0 }, 0.3));
        if hit(f, k, DMG_WAVE, "bow_wave", foe, false) {
            f.knock(o, way, 1.5);
        }
    }
}

/// The tug: it heaves, runs before the bow, slips aside, keeps level with it, and bumps it.
fn place(f: &mut Fight, k: usize, s: &Liner, x: f64) {
    let y = x - HEAVES_AT;
    let Some(from) = s.ahead else {
        if y < HEAVES {
            heave(f, k, y.max(0.0), s.from, s.base);
            if y < 0.0 {
                // it finds its place first
                f.brain.cbclar[k].slack = 0.5;
            }
        } else {
            // straining
            let p = heaved(f, s.base);
            let shake = 0.05 * bf_core::dmath::sin(26.0 * x);
            stand(f, k, geom::add(p, geom::scale(U, shake)));
            f.brain.cbclar[k].slack = 0.0;
        }
        return;
    };
    let front = stem(f, s, x);
    let before = spot(s.across, front + BEFORE);
    let beside = spot(s.across + s.side * BESIDE, front + 0.2);
    let slips = smooth((x - RUNS + 0.9) / 1.3);
    let p = between(between(from, before, smooth((x - COMES) / 2.2)), beside, slips);
    // the tiny pull, and the bump on the hull
    let tug = 0.25 * (smooth((x - PULLS + 0.15) / 0.2) - smooth((x - PULLS - 0.3) / 0.5));
    let run = smooth((x - BOOPS + 0.35) / 0.35) - smooth((x - BOOPS - 0.05) / 0.5);
    let near = BESIDE - BOW - 0.3;
    let p = geom::add(p, geom::add(geom::scale(D, tug), geom::scale(U, -s.side * near * run)));
    stand(f, k, p);
    // its bow away from the ship while it hauls; round to the hull for the bump
    let look = if x > PUSHES[2] + 0.3 {
        geom::scale(U, -s.side)
    } else if x > STOPS - 0.6 {
        unit(spot(0.35 * s.side, 1.0))
    } else {
        D
    };
    let st = &mut f.brain.cbclar[k];
    st.look = Some(ang(look));
    st.slack = if x < PULLS { 0.4 * slips } else { 0.3 };
}

fn over(f: &mut Fight, k: usize, s: &Liner, whole: bool) -> Option<Liner> {
    done(f, k, s.t0, Slot::Low, AGAIN[1]);
    f.ev("kcs_end", k as i64, vec![iv(i64::from(whole))]);
    None
}
