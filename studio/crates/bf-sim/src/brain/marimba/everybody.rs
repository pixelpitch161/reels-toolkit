//! EVERYBODY'S TURN, the Marimba's low special, once in a fight: the bandana goes up, it sees the little star over the corner
//! post for the first time, and hits it with all its might. One sweet falls out. Then the enormous star comes down: its wrecking
//! ball, twice, and then it cracks, and the enemy is under a mountain of sweets when the children come.

use super::*;
use crate::brain::tells::{self, Shape};

/// The beats: the leap to the little star; the blow on it; the big star sets off and is down; the Marimba leaps round it; the
/// two whacks on it and when each is at the enemy; its shadow goes after the enemy, locks, CRACK; one more sweet; the children
/// set off, are there, are gone; the enemy is on its feet; the end.
const LEAP: (f64, f64) = (0.25, 1.25);
const TIK: f64 = 1.5;
const DOWN: (f64, f64) = (2.0, 3.0);
const ROUND: (f64, f64) = (2.1, 3.1);
const SENDS: [(f64, f64); 2] = [(3.5, 4.0), (5.5, 6.0)];
const HUNTS: f64 = 6.5;
const LOCK: f64 = 7.5;
const CRACK: f64 = 8.0;
const HUSH: f64 = 9.5;
const KIDS: f64 = 10.0;
const FIRST: f64 = 11.0;
const BARE: f64 = 13.0;
const UP: f64 = 13.6;
const END: f64 = 14.0;

/// Where the Marimba stands before the little star, and where that hangs on the floor plan.
const BEFORE: V2 = [-1.9, -1.9];
const LITTLE: V2 = [-3.0, -3.0];
/// The big star: how far it reaches, how high its middle hangs, how high up it goes, and how fast it hunts.
const REACH: f64 = 1.7;
const HANGS: f64 = 1.5;
const ALOFT: f64 = 7.0;
const HUNT_V: f64 = 2.6;
/// How near the enemy's middle must be to be under the mountain.
const UNDER: f64 = 1.9;
/// Blows of the sweets and of the children, and how many come if the mountain lies beside the enemy.
const DROPS: usize = 8;
const DROP_EVERY: f64 = 1.0 / 6.0;
const TRAMPS: usize = 10;
const TRAMPS_BESIDE: usize = 6;

/// Damage, in points of a hundred.
const DMG_STAR: f64 = 4.0;
const DMG_SWEETS: f64 = 0.8;
const DMG_TRAMP: f64 = 1.0;

/// One EVERYBODY'S TURN.
#[derive(Clone, Copy, Debug)]
pub struct Every {
    t0: f64,
    done: u32,
    was: V2,
    /// Where the Marimba stands when it whacks the big star.
    place: V2,
    /// The star: where, how high, and what it is (0 whole, 1 cracked, 2 broken); and when it says so again.
    star: V2,
    z: f64,
    state: i64,
    t_said: f64,
    /// Where it was whacked to, last.
    to: V2,
    bowled: usize,
    /// Where the enemy lies under it; blows of the sweets and of the children so far, and whether they have it.
    under: Option<V2>,
    drops: usize,
    tramps: usize,
    trampled: bool,
}

#[cfg(test)]
impl Every {
    /// Its beat now.
    pub(super) fn at(&self, f: &Fight) -> f64 {
        (f.t - self.t0) / f.rules.beat
    }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let was = f.balls[k].p;
    let s = &mut f.brain.marimba[k];
    s.eyes = 2;
    s.open = true;
    s.every = Some(Every {
        t0,
        done: 0,
        was,
        place: BEFORE,
        star: [0.0; 2],
        z: ALOFT,
        state: 0,
        t_said: 0.0,
        to: [0.0; 2],
        bowled: 0,
        under: None,
        drops: 0,
        tramps: 0,
        trampled: false,
    });
    f.ev("mbc_start", k as i64, Vec::<Value>::new());
}

/// Its end, whatever ended it.
fn end(f: &mut Fight, k: usize, q: &Every) {
    let s = &f.brain.marimba[k];
    if (q.under.is_some() || q.trampled) && s.foe.is_some() && s.flight.is_none() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    set_down(f, k);
    let t = f.t;
    let s = &mut f.brain.marimba[k];
    s.every = None;
    s.holder = 0;
    s.t_free = s.t_free.max(t);
    f.ev("mbc_end", k as i64, Vec::<Value>::new());
}

/// The Marimba leaps from `a` to `b` (`u` 0 to 1), `high` high.
fn leap(f: &mut Fight, k: usize, a: V2, b: V2, u: f64, high: f64) {
    let u = clamp(u, 0.0, 1.0);
    carry_me(f, k, lerp(a, b, smooth(u)));
    f.brain.marimba[k].me_z = high * arch(u);
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut q) = f.brain.marimba[k].every else { return };
    let o = 1 - k;
    let beat = f.rules.beat;
    let b = (f.t - q.t0) / beat + 1e-9;
    // (once the star is on its way without it, the rest goes on whatever becomes of the Marimba)
    if b < HUNTS && lost(f, k) && !hugged(f, k) {
        end(f, k, &q);
        return;
    }
    if (q.under.is_some() || q.trampled) && gripped(f, o) {
        // something else has the enemy: the children run over nothing
        q.under = None;
        q.trampled = false;
        let s = &mut f.brain.marimba[k];
        s.foe = None;
        s.does = 0;
        q.tramps = TRAMPS;
    }
    let foe = f.balls[o].p;
    if b < TIK + 0.4 {
        little_star(f, k, &mut q, b, dt);
    } else {
        big_star(f, k, &mut q, b, dt);
    }
    if b >= CRACK {
        mountain(f, k, &mut q, b);
    }
    let sees = if b < TIK + 0.4 {
        LITTLE
    } else if (DOWN.0..HUNTS).contains(&b) {
        q.star
    } else {
        foe
    };
    look(f, k, sees, dt);
    if b >= END {
        end(f, k, &q);
        return;
    }
    f.brain.marimba[k].every = Some(q);
}

/// It leaps at the little star and hits it with all its might: one sweet.
fn little_star(f: &mut Fight, k: usize, q: &mut Every, b: f64, dt: f64) {
    if b < LEAP.0 {
        shoulder(f, k, dt, 9.0);
        return;
    }
    let to = inside(BEFORE, f.rules.a - radius(f, k));
    let u = (b - LEAP.0) / (LEAP.1 - LEAP.0);
    let far = gap(q.was, to);
    leap(f, k, q.was, to, u, 0.5 + 0.35 * far.min(3.0));
    let me = f.balls[k].p;
    let me_z = f.brain.marimba[k].me_z;
    // back over its head on the way, and up at the star
    let back = [me[0] + 0.75, me[1] + 0.75, 3.2 + me_z];
    let v = clamp((b - (TIK - 0.2)) / 0.2, 0.0, 1.0);
    let star = [LITTLE[0] + 0.35, LITTLE[1] + 0.35, 2.9];
    let ring = 0.12 * dmath::exp(-7.0 * (b - TIK).max(0.0)) * dmath::sin(40.0 * (b - TIK).max(0.0));
    if b >= TIK {
        put_head(f, k, [star[0], star[1]], star[2] + ring);
    } else if v > 0.0 {
        let beat = f.rules.beat;
        falls(f, k, [star[0], star[1]], star[2], (TIK - b) * beat, 0.2 * beat);
    } else {
        steer(f, k, [back[0], back[1]], back[2], dt, 12.0);
    }
    if once(&mut q.done, 0, b, TIK) {
        f.ev("mbc_tik", k as i64, vec![fv(LITTLE[0]), fv(LITTLE[1])]);
        sweet(f, k, LITTLE, [-2.35, -2.2], 3, 0.6);
    }
}

/// The big star: down it comes, twice it is the wrecking ball, then it hunts, and cracks.
fn big_star(f: &mut Fight, k: usize, q: &mut Every, b: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let when = |at: f64| q.t0 + at * beat;
    let (t_down, t_crack) = (when(DOWN.1), when(CRACK));
    let t_send = [when(SENDS[0].1), when(SENDS[1].1)];
    let foe = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    if once(&mut q.done, 1, b, DOWN.0) {
        f.ev("mbc_down", k as i64, vec![fv(t_down)]);
    }
    if once(&mut q.done, 15, b, DOWN.1) && geom::norm(foe) < REACH && free(f, o) {
        // whoever stands where it comes down is shouldered away
        let away = if geom::norm(foe) > 0.1 { foe } else { D2 };
        f.knock(o, away, 1.0);
    }
    // the Marimba leaps to the side of the star away from its enemy
    if once(&mut q.done, 2, b, ROUND.0) {
        let away = if geom::norm(foe) > 0.3 { unit(foe) } else { D2 };
        q.place = inside(geom::scale(away, -1.95), f.rules.a - radius(f, k));
        q.was = f.balls[k].p;
    }
    if b >= ROUND.0 && b < SENDS[1].1 + 0.2 {
        let u = (b - ROUND.0) / (ROUND.1 - ROUND.0);
        leap(f, k, q.was, q.place, u, 1.3);
    } else if b >= SENDS[1].1 + 0.2 && f.brain.marimba[k].me.is_some() {
        set_down(f, k);
    }
    let me = f.balls[k].p;
    // where the star is
    let back = geom::scale(unit(q.place), 0.45);
    if b < CRACK {
        let (mut p, mut z) = (q.star, q.z);
        if b < DOWN.0 {
            // (it is still up under the roof)
        } else if b < DOWN.1 {
            let u = (b - DOWN.0) / (DOWN.1 - DOWN.0);
            z = mix(ALOFT, HANGS, u * u);
        } else if b < SENDS[0].0 {
            z = HANGS + 0.12 * dmath::exp(-5.0 * (b - DOWN.1)) * dmath::sin(12.0 * (b - DOWN.1));
        } else if b < HUNTS {
            let i = usize::from(b >= SENDS[1].0);
            let (from, to) = SENDS[i];
            let start = if i == 0 { [0.0; 2] } else { back };
            if b < to {
                let u = (b - from) / (to - from);
                p = lerp(start, q.to, u * (1.4 - 0.4 * u));
                z = HANGS + 0.25 * u - 0.7 * arch(u);
            } else {
                // and back again, like everything that hangs on a rope
                let u = (b - to) / 1.4;
                let home = if i == 0 { back } else { [0.0; 2] };
                p = lerp(q.to, home, smooth(u));
                z = HANGS + 0.25 * (1.0 - clamp(u, 0.0, 1.0)) - 0.4 * arch(u);
            }
        } else if b < LOCK {
            // up, and after the enemy
            let to = geom::sub(inside(geom::scale(foe, 0.97), lim), p);
            let d = geom::norm(to);
            p = geom::add(p, geom::scale(to, (HUNT_V * dt / d.max(1e-6)).min(1.0)));
            z = mix(HANGS, ALOFT, smooth((b - HUNTS) / 0.8));
        } else {
            let v = clamp((b - (CRACK - 0.3)) / 0.3, 0.0, 1.0);
            z = mix(ALOFT, 1.0, v * v);
        }
        (q.star, q.z) = (p, z);
    }
    for (i, (from, to)) in SENDS.into_iter().enumerate() {
        if once(&mut q.done, 3 + 2 * i as u32, b, from) {
            // it takes the enemy's own way into account, but not to the last
            let secs = (to - from) * beat;
            let aim = geom::add(foe, geom::scale(crate::brain::lead(f, q.star, o, secs), 0.8));
            q.to = inside(aim, lim);
            let (p, w) = (q.star, q.to);
            f.ev(
                "mbc_send",
                k as i64,
                vec![iv(i as i64), fv(p[0]), fv(p[1]), fv(w[0]), fv(w[1]), fv(t_send[i])],
            );
            tells::publish(f, k, Shape::Circle { c: w, r: REACH }, t_send[i] - 0.12);
        }
        if once(&mut q.done, 4 + 2 * i as u32, b, to) {
            q.state = i as i64;
            let foe = f.balls[o].p;
            let hit = gap(foe, q.to) <= REACH && free(f, o) && soft_blow(f, k, foe, DMG_STAR, "star");
            f.ev(
                "mbc_bowl",
                k as i64,
                vec![iv(i as i64), fv(foe[0]), fv(foe[1]), bv(hit)],
            );
            if hit {
                q.bowled += 1;
                cone(f, k);
                sweets(f, k, foe, 1, 1.5);
                let way = geom::add(unit(geom::sub(q.to, q.place)), geom::scale(foe, -0.12));
                fling(f, k, way, 2.8, 0.9, 1.2);
            }
        }
    }
    if once(&mut q.done, 7, b, LOCK) {
        let p = q.star;
        f.ev("mbc_lock", k as i64, vec![fv(p[0]), fv(p[1]), fv(t_crack)]);
        tells::publish(f, k, Shape::Circle { c: p, r: UNDER }, t_crack - 0.12);
    }
    if f.t >= q.t_said && b >= DOWN.0 && b < CRACK {
        q.t_said = f.t + 1.0 / 30.0 - 1e-9;
        let (p, z, s) = (q.star, q.z, q.state);
        f.ev("mbc_star", k as i64, vec![fv(p[0]), fv(p[1]), fv(z), iv(s)]);
    }
    // the mallet
    let next = SENDS.into_iter().find(|s| b < s.0 + 0.25);
    let Some((from, _)) = next else {
        shoulder(f, k, dt, 7.0);
        return;
    };
    if b < from - 1.1 {
        shoulder(f, k, dt, 9.0);
        return;
    }
    let me_z = f.brain.marimba[k].me_z;
    let dir = unit(geom::sub(q.star, me));
    let up = geom::sub(me, geom::scale(dir, 1.0));
    let v = clamp((b - (from - 0.2)) / 0.2, 0.0, 1.0);
    if v > 0.0 {
        let there = toward(me, [0.0; 2], 1.05);
        falls(f, k, there, 1.5, (from - b) * beat, 0.2 * beat);
    } else {
        steer(f, k, up, 3.0 + me_z, dt, 11.0);
    }
}

/// CRACK, a mountain of sweets, silence, and the children.
fn mountain(f: &mut Fight, k: usize, q: &mut Every, b: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let lim = f.rules.a - radius(f, o);
    let (t_first, t_bare) = (q.t0 + FIRST * beat, q.t0 + BARE * beat);
    if once(&mut q.done, 8, b, CRACK) {
        let foe = f.balls[o].p;
        let hit = gap(foe, q.star) <= UNDER && !gripped(f, o) && (free(f, o) || f.brain.marimba[k].foe.is_some());
        q.state = 2;
        let p = q.star;
        f.ev("mbc_star", k as i64, vec![fv(p[0]), fv(p[1]), fv(0.8), iv(2)]);
        f.ev("mbc_crack", k as i64, vec![fv(p[0]), fv(p[1]), bv(hit)]);
        if hit {
            f.brain.marimba[k].flight = None;
            take(f, k, foe);
            q.under = Some(inside(lerp(foe, p, 0.7), lim));
            let b = &mut f.balls[o];
            b.slow = 0.0;
            b.boost = 0.0;
        }
    }
    if q.drops < DROPS && b >= CRACK + DROP_EVERY * q.drops as f64 {
        let i = q.drops;
        q.drops += 1;
        let foe = f.balls[o].p;
        let a = f.rng.uniform(-PI, PI);
        let at = geom::add(q.star, geom::scale(dirv(a), 0.6));
        f.ev("mbc_drop", k as i64, vec![iv(i as i64), fv(at[0]), fv(at[1])]);
        if q.under.is_some() {
            soft_blow(f, k, foe, DMG_SWEETS, "sweets");
        }
    }
    if let Some(p) = q.under {
        let was = foe_at(f, k);
        take_whole(f, k, lerp(was, p, 0.12));
        let s = &mut f.brain.marimba[k];
        s.foe_z = 0.0;
        s.does = if b < BARE { 7 } else { 8 };
    }
    let foe = f.balls[o].p;
    if once(&mut q.done, 9, b, HUSH) {
        f.ev("mbc_hush", k as i64, vec![fv(foe[0]), fv(foe[1])]);
    }
    if once(&mut q.done, 10, b, KIDS) {
        f.ev(
            "mbc_kids",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(t_first), fv(t_bare)],
        );
    }
    if once(&mut q.done, 11, b, FIRST) && q.under.is_none() {
        // the mountain lies beside it, and they run over it all the same
        q.trampled = !gripped(f, o) && (free(f, o) || f.brain.marimba[k].foe.is_some());
        if q.trampled {
            f.brain.marimba[k].flight = None;
            let b = &mut f.balls[o];
            b.slow = 0.0;
            b.boost = 0.0;
            q.to = foe;
        }
    }
    if q.trampled {
        take_whole(f, k, q.to);
        let s = &mut f.brain.marimba[k];
        s.foe_z = 0.0;
        s.does = 8;
    }
    let most = if q.under.is_some() {
        TRAMPS
    } else if q.trampled {
        TRAMPS_BESIDE
    } else {
        0
    };
    if q.tramps < most && b >= FIRST + (BARE - FIRST) * q.tramps as f64 / most as f64 {
        let i = q.tramps;
        q.tramps += 1;
        let foe = f.balls[o].p;
        f.ev("mbc_tramp", k as i64, vec![iv(i as i64), fv(foe[0]), fv(foe[1])]);
        if q.tramps == most {
            blow(f, k, foe, DMG_TRAMP, "stampede");
        } else {
            soft_blow(f, k, foe, DMG_TRAMP, "stampede");
        }
    }
    if once(&mut q.done, 12, b, FIRST + 0.5) {
        // and over the Dad
        if let Some(d) = &mut f.brain.marimba[k].dad {
            d.state = d.state.max(MUMMY - 1);
        }
        bandage(f, k, 3);
    }
    if once(&mut q.done, 13, b, BARE) {
        while !f.brain.marimba[k].sweets.is_empty() {
            eat(f, k, 0, 2);
        }
        let foe = f.balls[o].p;
        f.ev("mbc_bare", k as i64, vec![fv(foe[0]), fv(foe[1])]);
    }
    if once(&mut q.done, 14, b, UP) && (q.under.is_some() || q.trampled) {
        q.under = None;
        q.trampled = false;
        let way = geom::scale(f.balls[o].p, -1.0);
        release(f, k, way, 0.0);
    }
}

/// How it moves once it is on its own feet again: out of the picture's way, and it watches.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let q = f.brain.marimba[k].every?;
    let b = (f.t - q.t0) / v.beat;
    Some(if b < CRACK {
        blocks::keep(v, 3.2, 1.2)
    } else {
        let p = q.star;
        let away = if geom::norm(p) > 0.4 {
            geom::scale(unit(p), -1.0)
        } else {
            geom::scale(D2, -1.0)
        };
        go(v, geom::scale(away, 1.9), 1.0)
    })
}
