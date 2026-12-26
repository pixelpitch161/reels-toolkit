//! RIGHT NOTE (its last special, once, form 1's 88 KEYS): it begins like every other time, E D# E D# E B D C. But the C
//! throws the enemy up onto the red key. Nothing happens. The key sinks a little under them, and a little more; the piano
//! shuts its lid and only a slit of light looks out. Then the A, and the bundle goes off.
//!
//! And for the first time the piece goes on: the keys of its rows come down again one by one, each a note of the next line,
//! and two of them land on the enemy. From then on it is black with soot and no longer afraid ([`super::State::brave`]).
//!
//! An enemy that nothing can take hold of is waited for in the way the piece itself has: E D# E D# goes on. If it still
//! cannot be had, the piano jumps on the key itself, and the blast gets them where they are.
//!
//! Events: `pnr_start` (the row); the notes are [`super::tune`]'s `pn_note` with the stage 4; `pnr_thrown` (x, y: the C has
//! got them, when they sit down); `pnr_sit`; `pnr_sink` (1, 2); `pnr_shut`; `pnr_tick`; `pnr_jump` (from when, to when: it
//! goes itself); `pn_a` (x, y of the red key: the A, and KABOOM, 1 when somebody sat on it); `pnr_land` (x, y); `pnr_plank` (which, x, y,
//! when it comes down, the pitch in A minor (MIDI), 1 when it is meant for the enemy); `pnr_end`. Hits: `key`, `blast`, `crash`,
//! `plank`.

use super::hammer::{self, Kind};
use super::road::{self, Figure};
use super::tune::{TUNE8, note_on, step_on};
use super::{
    Does, End, Is, Leg, STEP, TUNE, clamp, dist, done, eighth, free, fv, go, guess, hindered, iv, key, land,
    land_light, now, over, place, release, roll, seat, spot, take, unfold, when,
};
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The red key begins to sink, sinks more; the lid shuts; it ticks; the A; they land; the end.
const SINK: [f64; 2] = [6.25, 7.0];
const SHUT: f64 = 6.75;
const TICK: f64 = 7.75;
const BOOM: f64 = 8.0;
const LANDS: f64 = 9.5;
const END: f64 = 16.0;
/// How long the way up there takes, and the least they sit there before the A (beats).
const WAY: f64 = 1.25;
/// The red key's height, and how high they fly on the way there and back.
pub const SEAT: f64 = 2.1;
const HIGH_UP: f64 = 1.9;
const HIGH_BACK: f64 = 1.7;
/// The next line of the piece: beats from its start, the pitch, whether that plank is meant for the enemy.
pub const LINE: [(f64, i64, bool); 9] = [
    (9.5, 60, false),
    (10.0, 64, false),
    (10.5, 69, false),
    (11.0, 71, true),
    (12.5, 64, false),
    (13.0, 68, false),
    (13.5, 71, false),
    (14.0, 72, true),
    (15.5, 64, false),
];
/// Beats a plank is seen coming.
const FALLS: f64 = 1.5;
const PLANK_NEAR: f64 = 1.05;
/// How often E D# E D# goes on.
const LOOPS: usize = 4;

const DMG_NOTE: f64 = 0.5 * TUNE;
const DMG_BLAST: f64 = 8.0 * TUNE;
const DMG_CRASH: f64 = 5.0 * TUNE;
const DMG_AWAY: f64 = 8.0 * TUNE;
const DMG_PLANK: f64 = 1.4 * TUNE;

/// RIGHT NOTE under way.
#[derive(Clone, Debug)]
pub struct Right {
    x0: f64,
    next: usize,
    loops: usize,
    /// They have been thrown and are on their way to the seat, when they sit there; or it goes itself.
    seated: Option<f64>,
    sat: bool,
    alone: bool,
    steps: usize,
    boom: bool,
    landed: bool,
    planks: usize,
    fall: Vec<(f64, V2, bool, i64)>,
    dice: f64,
}

pub(super) fn start(f: &mut Fight, k: usize) {
    let x0 = now(f, k).round();
    let dice = roll(f);
    let row = f.brain.piano[k].row;
    f.brain.piano[k].right = Some(Right {
        x0,
        next: 0,
        loops: 0,
        seated: None,
        sat: false,
        alone: false,
        steps: 0,
        boom: false,
        landed: false,
        planks: 0,
        fall: Vec::new(),
        dice,
    });
    unfold(f, k, row);
    f.ev("pnr_start", k as i64, vec![iv(row as i64)]);
    road::lay(f, k, row, Figure::Round, TUNE8.len());
}

fn end(f: &mut Fight, k: usize, x: f64) {
    if matches!(f.brain.piano[k].foe_is, Is::Seat | Is::Blown) {
        release(f, k, super::Z, 0.0);
    }
    f.brain.piano[k].right = None;
    f.ev("pnr_end", k as i64, vec![]);
    done(f, k, x);
}

pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut r) = f.brain.piano[k].right.take() else {
        return;
    };
    let x = now(f, k) - r.x0;
    let able = !hindered(f, k);
    if r.next < TUNE8.len() {
        dance(f, k, &mut r, x, dt);
    } else if !r.boom {
        waits(f, k, &mut r, x, able, dt);
    } else {
        goes_on(f, k, &mut r, x, able, dt);
    }
    if x + 1e-6 >= END {
        let to = r.x0 + END;
        end(f, k, to);
        return;
    }
    f.brain.piano[k].right = Some(r);
}

/// The eight notes, as always, on a road that ends at the red key.
fn dance(f: &mut Fight, k: usize, r: &mut Right, x: f64, dt: f64) {
    // (while the E D# goes on it hops to and fro between those two)
    let at: Vec<f64> = TUNE8.iter().map(|n| n.x).collect();
    if r.loops > 0 && x < 2.0 {
        let back = (x + 2.0 * (r.loops % 2) as f64) % 1.0;
        road::dance(f, k, &at, 2.0 - 0.5 * (1.0 - (2.0 * back - 1.0).abs()), dt);
    } else {
        road::dance(f, k, &at, x, dt);
    }
    let o = 1 - k;
    while r.next < TUNE8.len() && x + 1e-6 >= TUNE8[r.next].x {
        let i = r.next;
        // the B: the enemy cannot be had, so the E D# goes on
        if i == 5 && r.loops < LOOPS && !free(f, o) && f.brain.piano[k].foe.is_none() {
            r.loops += 1;
            r.x0 += 2.0;
            r.next = 1;
            return;
        }
        r.next += 1;
        if over(f) {
            continue;
        }
        let step = if r.loops > 0 && i < 5 { 4 - i % 2 } else { i };
        if i + 1 < TUNE8.len() {
            step_on(f, k, i, &TUNE8[i], 4, step, DMG_NOTE * r.dice);
        } else {
            // the C, wherever it stands
            note_on(f, k, i, &TUNE8[i], f.brain.piano[k].row, 4, Some(step));
            hammer::from_road(f, k, TUNE8[i].key, Kind::Seek, DMG_NOTE * r.dice);
        }
    }
}

/// The C has got the enemy: how that hammer ends.
pub(super) fn thrown(f: &mut Fight, k: usize, dmg: f64, at: V2) -> i64 {
    let o = 1 - k;
    let able = free(f, o) && !over(f);
    let hit = if able {
        land_light(f, k, dmg, "key", at, key::C)
    } else {
        f.damage(k, o, dmg, "key", at, key::C)
    };
    let a = f.rules.a;
    let beat = f.rules.beat;
    let Some(x0) = f.brain.piano[k].right.as_ref().map(|r| r.x0) else {
        return 1;
    };
    if !able {
        return if hit { 1 } else { 3 };
    }
    // (a shield is no help: it is the seat that matters)
    let from = f.balls[o].p;
    let sits = eighth(f, k, WAY);
    let sits = sits.min(when(f, k, x0 + SINK[0])).max(f.t + 0.6 * beat);
    let leg = Leg {
        a: from,
        b: seat(a),
        t0: f.t,
        t1: sits,
        z0: 0.0,
        z1: SEAT,
        h: HIGH_UP,
    };
    take(f, k, leg, true, Is::Seat, End::Stay);
    f.ev("pnr_thrown", k as i64, vec![fv(from[0]), fv(from[1]), fv(sits)]);
    if let Some(r) = &mut f.brain.piano[k].right {
        r.seated = Some(sits);
    }
    1
}

/// They sit on the red key, and nothing happens.
fn waits(f: &mut Fight, k: usize, r: &mut Right, x: f64, able: bool, dt: f64) {
    if f.brain.piano[k].road.is_some() && x >= 4.0 {
        road::gone(f, k);
        f.brain.piano[k].up = 0.0;
    }
    let gone = r.seated.is_some() && f.brain.piano[k].foe_is != Is::Seat;
    if gone {
        r.seated = None;
    }
    if r.seated.is_none() && !r.alone && x >= 6.0 {
        // nobody sits there: it goes itself
        r.alone = true;
        let (t0, t1) = (when(f, k, r.x0 + BOOM - 1.0), when(f, k, r.x0 + BOOM));
        f.ev("pnr_jump", k as i64, vec![fv(t0), fv(t1)]);
    }
    if r.alone {
        f.brain.piano[k].does = Does::Leaps;
        if able {
            let u = clamp(x - BOOM + 1.0, 0.0, 1.0);
            let to = place(f.rules.a, f.brain.piano[k].row, 0.65, super::DEEP);
            go(f, k, to, 5.0, dt);
            f.brain.piano[k].up = 2.2 * u * (2.0 - u);
        }
    } else {
        f.brain.piano[k].does = if x >= SHUT { Does::Hides } else { Does::Hole };
        if able {
            let to = spot(f, k, 2.9);
            go(f, k, to, STEP, dt);
        }
        if !r.sat && r.seated.is_some_and(|t| f.t + 1e-9 >= t) {
            r.sat = true;
            f.ev("pnr_sit", k as i64, vec![]);
        }
        let marks = [SINK[0], SHUT, SINK[1], TICK];
        while r.steps < marks.len() && x + 1e-6 >= marks[r.steps] {
            match r.steps {
                0 => f.ev("pnr_sink", k as i64, vec![iv(1)]),
                1 => f.ev("pnr_shut", k as i64, vec![]),
                2 => f.ev("pnr_sink", k as i64, vec![iv(2)]),
                _ => f.ev("pnr_tick", k as i64, vec![]),
            }
            r.steps += 1;
        }
    }
    if x + 1e-6 >= BOOM {
        boom(f, k, r);
    }
}

/// The A.
fn boom(f: &mut Fight, k: usize, r: &mut Right) {
    let (o, a) = (1 - k, f.rules.a);
    r.boom = true;
    f.brain.piano[k].brave = true;
    f.brain.piano[k].up = 0.0;
    let s = seat(a);
    let sat = f.brain.piano[k].foe_is == Is::Seat;
    f.ev("pn_a", k as i64, vec![fv(s[0]), fv(s[1]), iv(i64::from(sat))]);
    if over(f) {
        return;
    }
    if !sat {
        r.landed = true;
        let at = f.balls[o].p;
        let away = geom::sub(at, s);
        if f.damage(k, o, DMG_AWAY * r.dice, "blast", at, 0) {
            f.knock(o, away, 1.0);
        }
        return;
    }
    land_light(f, k, DMG_BLAST * r.dice, "blast", s, 0);
    let lim = a - radius(f, o);
    let far = 0.72 * lim;
    let b = [
        clamp(far + f.rng.uniform(-0.3, 0.3), -lim, lim),
        clamp(far + f.rng.uniform(-0.3, 0.3), -lim, lim),
    ];
    let leg = Leg {
        a: s,
        b,
        t0: f.t,
        t1: when(f, k, r.x0 + LANDS),
        z0: SEAT,
        z1: 0.0,
        h: HIGH_BACK,
    };
    take(f, k, leg, true, Is::Blown, End::Stay);
}

/// The piece goes on.
fn goes_on(f: &mut Fight, k: usize, r: &mut Right, x: f64, able: bool, dt: f64) {
    let o = 1 - k;
    f.brain.piano[k].does = Does::Black;
    if able && f.balls[k].boost < 0.25 {
        let to = spot(f, k, 3.2);
        go(f, k, to, STEP, dt);
    }
    if !r.landed && x + 1e-6 >= LANDS {
        r.landed = true;
        if f.brain.piano[k].foe_is == Is::Blown {
            let p = f.balls[o].p;
            f.ev("pnr_land", k as i64, vec![fv(p[0]), fv(p[1])]);
            land(f, k, DMG_CRASH * r.dice, "crash", p, 0);
            release(f, k, geom::scale(p, -1.0), 0.25);
        }
    }
    while r.planks < LINE.len() && x + 1e-6 >= LINE[r.planks].0 - FALLS {
        let (at, midi, meant) = LINE[r.planks];
        let t1 = when(f, k, r.x0 + at);
        let p = if meant {
            let c = guess(f, o, 0.4);
            tells::publish(f, k, Shape::Circle { c, r: 0.8 }, t1);
            c
        } else {
            clear(f, k)
        };
        f.ev(
            "pnr_plank",
            k as i64,
            vec![
                iv(r.planks as i64),
                fv(p[0]),
                fv(p[1]),
                fv(t1),
                iv(midi),
                iv(i64::from(meant)),
            ],
        );
        r.fall.push((t1, p, meant, midi));
        r.planks += 1;
    }
    let t = f.t;
    let down: Vec<_> = r.fall.iter().filter(|d| t + 1e-9 >= d.0).copied().collect();
    r.fall.retain(|d| t + 1e-9 < d.0);
    for (_, p, meant, midi) in down {
        let foe = f.balls[o].p;
        if meant && f.brain.piano[k].foe.is_none() && dist(p, foe) <= PLANK_NEAR && !over(f) {
            let hit = f.damage(k, o, DMG_PLANK * r.dice, "plank", foe, midi);
            if hit {
                f.knock(o, geom::sub(foe, p), 0.4);
            }
        }
    }
}

/// A place on the floor away from both of them, and from the way one of them flies back into the ring.
fn clear(f: &mut Fight, k: usize) -> V2 {
    let lim = f.rules.a - 0.5;
    let leg = f.brain.piano[k].foe.as_ref().map(|pin| (pin.leg.a, pin.leg.b));
    let mut best = ([0.0; 2], -1.0);
    for _ in 0..8 {
        let p = [f.rng.uniform(-lim, lim), f.rng.uniform(-lim, lim)];
        let mut d = f.balls.iter().map(|b| dist(p, b.p)).fold(f64::INFINITY, f64::min);
        if let Some((a, b)) = leg {
            let u = geom::sub(b, a);
            let on = clamp(geom::dot(geom::sub(p, a), u) / geom::dot(u, u).max(1e-6), 0.0, 1.0);
            d = d.min(dist(p, geom::add(a, geom::scale(u, on))));
        }
        if d > best.1 {
            best = (p, d);
        }
        if d > 1.7 {
            break;
        }
    }
    best.0
}
