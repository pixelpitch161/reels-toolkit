//! INSIDE JOB (level 3, form 1's GLISSANDO): it swells up to a real grand piano, rolls at the enemy with its lid open, and claps
//! it shut over them. Then its keys go down by themselves, *The Entertainer*, and above each of them a bump comes up through
//! the lid. There is a rest in the tune. In it a bump comes up that nobody has played: the enemy wants out. The piano looks
//! at it, and presses it back in, very slowly. Two notes, a chord, the lid flies open, and they are in the ropes.
//!
//! The second time in a fight there is no rest: the chord comes after the sixth note.
//!
//! Its own ball sits on the music desk; [`MOUTH`] up the screen from there the enemy goes in.
//!
//! Events: `pnj_start` (x, y, 1 for the short one); `pnj_open` (a try: when the lid claps); `pnj_clap` (x, y of the mouth, 1 when
//! it got them); `pnj_key` (which, the pitch in A minor's white keys (MIDI)); `pnj_knock` (the bump nobody has played);
//! `pnj_look`; `pnj_push` (back in); `pnj_shiver` (which of the two notes, the pitch); `pnj_pop` (x, y of the mouth, the way x,
//! y); `pnj_small` (it is itself again); `pnj_end` (1 when it ever got them). Hits: `lidclap`, `bump`, `push`, `pop`.

use super::{
    Does, End, Is, Leg, TUNE, X, Z, between, clamp, dist, done, free, fv, give_back, guess, iv, land_light, now, over,
    release, roll, smooth, take, to_ropes, when,
};
use crate::brain::tells::{self, Shape};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// Beats it takes and beats the enemy is in its hands, the first and the second time.
pub(super) const LONG: i64 = 12;
pub(super) const LONG_SHORT: i64 = 8;
pub(super) const HELD: f64 = 8.5;
pub(super) const HELD_SHORT: f64 = 4.5;

/// From its own ball on the desk up the screen to the middle of its strings (units).
pub const MOUTH: f64 = 1.45;
/// It is big; it rolls; the lid claps.
const SWELL: f64 = 0.5;
const CLAP: f64 = 1.5;
/// How near the middle of its mouth somebody must be, how fast it rolls, how often it tries.
const NEAR: f64 = 1.5;
const ROLLS: f64 = 9.5;
const TRIES: usize = 3;
/// The six notes: beats from its start, the pitch.
pub const NOTES: [(f64, i64); 6] = [(2.0, 64), (2.5, 72), (3.5, 64), (4.0, 72), (5.0, 64), (5.5, 72)];
/// The bump nobody has played, both flames look, it is pressed back in; the two notes; the chord; the short one's chord.
const KNOCK: f64 = 6.75;
const LOOK: f64 = 7.25;
const PUSH: f64 = 8.5;
const SHIVER: [(f64, i64); 2] = [(9.0, 71), (9.5, 74)];
const CHORD: f64 = 10.0;
const CHORD_SHORT: f64 = 6.0;

const DMG_CLAP: f64 = 1.2 * TUNE;
const DMG_BUMP: f64 = 0.6 * TUNE;
const DMG_PUSH: f64 = 0.8 * TUNE;
const DMG_POP: f64 = 3.6 * TUNE;
const DMG_ROPES: f64 = 2.4 * TUNE;

/// INSIDE JOB under way.
#[derive(Clone, Debug)]
pub struct Job {
    x0: f64,
    short: bool,
    /// Where it swelled, whether it has got them, how often it has tried.
    caught: bool,
    tries: usize,
    aim: Option<V2>,
    next: usize,
    steps: usize,
    popped: Option<f64>,
    small: bool,
    dice: f64,
}

/// The middle of its strings for its own ball at `p`.
pub fn mouth(p: V2) -> V2 {
    geom::sub(p, geom::scale(Z, MOUTH))
}

pub(super) fn start(f: &mut Fight, k: usize) {
    let x0 = now(f, k).round();
    let dice = roll(f);
    let p = f.balls[k].p;
    let s = &mut f.brain.piano[k];
    let short = s.times[1] > 0;
    s.times[1] += 1;
    s.job = Some(Job {
        x0,
        short,
        caught: false,
        tries: 0,
        aim: None,
        next: 0,
        steps: 0,
        popped: None,
        small: false,
        dice,
    });
    f.balls[k].carried = true;
    f.ev("pnj_start", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(short))]);
}

/// Rolls its own ball toward `to`, kept where the whole of it can be seen.
fn wheel(f: &mut Fight, k: usize, to: V2, speed: f64, dt: f64) {
    let lim = f.rules.a - 0.62;
    let to = [clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)];
    let me = f.balls[k].p;
    let d = dist(me, to);
    if d > 1e-6 {
        f.balls[k].p = between(me, to, (speed * dt / d).min(1.0));
    }
}

fn end(f: &mut Fight, k: usize, j: &Job, x: f64) {
    if f.brain.piano[k].foe_is == Is::Inside {
        release(f, k, X, 0.0);
    }
    if !j.small {
        f.ev("pnj_small", k as i64, vec![]);
    }
    f.brain.piano[k].job = None;
    f.ev("pnj_end", k as i64, vec![iv(i64::from(j.caught))]);
    done(f, k, x);
    if !j.caught {
        give_back(f, k, 1);
    }
}

pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut j) = f.brain.piano[k].job.take() else {
        return;
    };
    let x = now(f, k) - j.x0;
    if super::snatched(f, k) {
        // something has it all the same: it is small again, and they are free
        let to = j.x0 + x + 1.0;
        end(f, k, &j, to);
        return;
    }
    f.brain.piano[k].does = Does::Grand;
    f.balls[k].carried = true;
    f.balls[k].boost = 0.0;
    f.brain.piano[k].big = smooth(x / SWELL);
    if let Some(at) = j.popped {
        after(f, k, &mut j, x - at, dt);
        if x + 1e-6 >= at + 2.0 {
            let to = j.x0 + at + 2.0;
            end(f, k, &j, to);
            return;
        }
    } else if !j.caught {
        if hunt(f, k, &mut j, x, dt) {
            let to = j.x0 + x + 1.0;
            end(f, k, &j, to);
            return;
        }
    } else {
        play(f, k, &mut j, x, dt);
    }
    f.brain.piano[k].job = Some(j);
}

/// It rolls at them, and claps. Whether it gives up.
fn hunt(f: &mut Fight, k: usize, j: &mut Job, x: f64, dt: f64) -> bool {
    let o = 1 - k;
    let at = CLAP + 2.0 * j.tries as f64;
    if j.aim.is_none() && x >= at - 1.0 {
        let t = when(f, k, j.x0 + at);
        f.ev("pnj_open", k as i64, vec![fv(t)]);
        j.aim = Some(f.balls[k].p);
    }
    if x < at - 0.12 && j.aim.is_some() {
        let foe = guess(f, o, 0.1);
        let to = geom::add(foe, geom::scale(Z, MOUTH));
        wheel(f, k, to, ROLLS, dt);
        if x < at - 0.3 {
            let t1 = when(f, k, j.x0 + at);
            tells_once(f, k, foe, t1, x, at, dt);
        }
    }
    if x + 1e-6 < at {
        return false;
    }
    j.tries += 1;
    j.aim = None;
    let (m, foe) = (mouth(f.balls[k].p), f.balls[o].p);
    let near = dist(m, foe) <= NEAR && f.brain.piano[k].foe.is_none() && !over(f);
    let able = near && free(f, o);
    let hit = near && land_light(f, k, DMG_CLAP * j.dice, "lidclap", foe, 0);
    let got = able && hit;
    f.ev("pnj_clap", k as i64, vec![fv(m[0]), fv(m[1]), iv(i64::from(got))]);
    if got {
        j.caught = true;
        // the notes count from here (a late clap plays them later)
        j.x0 += at - CLAP;
        let leg = Leg {
            a: foe,
            b: m,
            t0: f.t,
            t1: f.t + 0.22 * f.rules.beat,
            z0: 0.0,
            z1: 0.3,
            h: 0.0,
        };
        take(f, k, leg, true, Is::Inside, End::Stay);
        return false;
    }
    j.tries >= TRIES
}

/// The enemy sees the lid coming, a beat before it claps.
fn tells_once(f: &mut Fight, k: usize, foe: V2, t1: f64, x: f64, at: f64, dt: f64) {
    let was = x - dt / f.rules.beat;
    if was < at - 0.7 && x >= at - 0.7 {
        tells::publish(f, k, Shape::Circle { c: foe, r: 0.6 }, t1);
    }
}

/// The enemy goes where its mouth is.
fn inside(f: &mut Fight, k: usize) {
    let (t, m) = (f.t, mouth(f.balls[k].p));
    if let Some(pin) = &mut f.brain.piano[k].foe {
        if pin.leg.t1 > t {
            // (still on their way in)
            pin.leg.b = m;
            return;
        }
        pin.leg = Leg {
            a: m,
            b: m,
            t0: t,
            t1: t,
            z0: 0.3,
            z1: 0.3,
            h: 0.0,
        };
    }
}

/// The keys go down by themselves.
fn play(f: &mut Fight, k: usize, j: &mut Job, x: f64, dt: f64) {
    if f.brain.piano[k].foe_is != Is::Inside {
        // something of its own has it: the lid is open
        j.popped = Some(x);
        f.ev("pnj_small", k as i64, vec![]);
        j.small = true;
        return;
    }
    // to the middle of the ring, a little toward the camera
    wheel(f, k, geom::scale(Z, 1.05), 3.2, dt);
    inside(f, k);
    let m = mouth(f.balls[k].p);
    while let Some(&(at, midi)) = NOTES.get(j.next)
        && x + 1e-6 >= at
    {
        f.ev("pnj_key", k as i64, vec![iv(j.next as i64), iv(midi)]);
        land_light(f, k, DMG_BUMP * j.dice, "bump", m, j.next as i64);
        j.next += 1;
    }
    if !j.short {
        let marks = [KNOCK, LOOK, PUSH, SHIVER[0].0, SHIVER[1].0];
        while j.steps < marks.len() && x + 1e-6 >= marks[j.steps] {
            match j.steps {
                0 => f.ev("pnj_knock", k as i64, vec![]),
                1 => f.ev("pnj_look", k as i64, vec![]),
                2 => {
                    f.ev("pnj_push", k as i64, vec![]);
                    land_light(f, k, DMG_PUSH * j.dice, "push", m, 0);
                }
                n => {
                    let (_, midi) = SHIVER[n - 3];
                    f.ev("pnj_shiver", k as i64, vec![iv(n as i64 - 3), iv(midi)]);
                }
            }
            j.steps += 1;
        }
    }
    let chord = if j.short { CHORD_SHORT } else { CHORD };
    if x + 1e-6 >= chord {
        pop(f, k, j, m);
        j.popped = Some(chord);
    }
}

/// The chord: the lid flies open.
fn pop(f: &mut Fight, k: usize, j: &Job, m: V2) {
    let o = 1 - k;
    // up and out to the side with more room, now and then the other one
    let mut side = if geom::dot(m, X) > 0.0 { -1.0 } else { 1.0 };
    if f.rng.random() < 0.35 {
        side = -side;
    }
    let u = super::unit(geom::add(
        geom::scale(X, side),
        geom::scale(Z, f.rng.uniform(-0.45, 0.35)),
    ));
    let p = f.balls[o].p;
    let (b, far) = to_ropes(f, o, p, u);
    f.ev("pnj_pop", k as i64, vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1])]);
    land_light(f, k, DMG_POP * j.dice, "pop", p, 0);
    let beat = f.rules.beat;
    let leg = Leg {
        a: p,
        b,
        t0: f.t,
        t1: f.t + clamp(far / 6.0, 0.7 * beat, 1.2 * beat),
        z0: 0.3,
        z1: 0.0,
        h: 1.7,
    };
    take(f, k, leg, false, Is::Flies, End::Ropes(DMG_ROPES * j.dice));
}

/// It rolls back from the chord, and shrinks.
fn after(f: &mut Fight, k: usize, j: &mut Job, x: f64, dt: f64) {
    if !j.small && x >= 0.9 {
        j.small = true;
        f.ev("pnj_small", k as i64, vec![]);
    }
    f.brain.piano[k].big = 1.0 - smooth((x - 0.9) / 0.5);
    if x < 0.4 {
        let to = geom::add(f.balls[k].p, geom::scale(Z, 1.0));
        wheel(f, k, to, 1.6, dt);
    } else if x > 1.4 {
        f.balls[k].carried = false;
        f.brain.piano[k].does = Does::Walks;
        let to = super::spot(f, k, 3.2);
        super::go(f, k, to, super::TRAVEL, dt);
    }
}
