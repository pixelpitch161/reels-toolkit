//! WRONG NOTE, its standard attack: *Für Elise*, E D# E D# E B D C, and then not the A.
//!
//! Every note is a key under its foot and a hammer down that key's lane. The first tune is a beginner's, a note a beat; then
//! it plays at the right speed, a note on every eighth; from two thirds of the fight on in concert, with the low E's from
//! its other row; and once, the passage of the score in which the E D# really does not stop.
//!
//! After the C the band stops, and its foot hangs over the red key ([`HOLES`]: how it does not dare, no two alike). It
//! leaps to the key in front of the enemy and stamps that one. When it has played the A ([`super::right`]) it is no longer
//! afraid: from then on the A comes, and a big hammer flies out of the corner.
//!
//! Then it goes to the back rope the enemy is farther from, and after two tunes at one rope in any case.
//!
//! Events: `pn_open` (the row: its teeth lie there from now on); `pn_round` (which tune, its stage: 0 beginner, 1 pupil, 2
//! concert, 3 the long one; the row, when the tune is over, when the stamp comes, when the round is over, how it does not
//! dare: 0 to 5, 6 when it dares); `pn_note` (which, the key, the row, its pitch in A minor (MIDI), the stage, 1 when the
//! other row plays it by itself); `pn_miss` (which, the key: its foot could not reach it); `pn_hole` (which hole of the
//! fight, how, how long till the stamp); `pn_leap` (the row, the key, from when, to when, from x, y, to x, y); `pn_stamp` (the
//! row, the key, x, y); `pn_dare` (the row: it plays the A, and the red stump throws the hammer); `pn_row` (the row it goes to);
//! `pn_drop` (something stopped the tune).

use super::hammer::{self, DMG_SOUR, Kind};
use super::{
    DEEP, Does, STEP, TRAVEL, TUNE, along, between, clamp, far_row, fv, go, guess, hindered, iv, key, lane, now,
    on_row, over, place, reaches, ripe, roll, smooth, snatched, spot, unfold, when,
};
use crate::brain::tells::{self, Shape};
use crate::fight::Fight;
use crate::geom::V2;

/// A note: when (beats from the tune's start), the key, whether the other row plays it, its pitch in A minor.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub x: f64,
    pub key: i64,
    pub other: bool,
    pub midi: i64,
}

const fn n(x: f64, key: i64, midi: i64) -> Note {
    Note {
        x,
        key,
        other: false,
        midi,
    }
}

const fn low(x: f64, midi: i64) -> Note {
    Note {
        x,
        key: key::E,
        other: true,
        midi,
    }
}

/// The eight notes.
pub const TUNE8: [Note; 8] = [
    n(0.0, key::E, 76),
    n(0.5, key::DS, 75),
    n(1.0, key::E, 76),
    n(1.5, key::DS, 75),
    n(2.0, key::E, 76),
    n(2.5, key::B, 71),
    n(3.0, key::D, 74),
    n(3.5, key::C, 72),
];

/// In concert: the E's from the other row too, an octave lower.
const CONCERT: [Note; 11] = [
    n(0.0, key::E, 76),
    low(0.0, 64),
    n(0.5, key::DS, 75),
    n(1.0, key::E, 76),
    low(1.0, 64),
    n(1.5, key::DS, 75),
    n(2.0, key::E, 76),
    low(2.0, 64),
    n(2.5, key::B, 71),
    n(3.0, key::D, 74),
    n(3.5, key::C, 72),
];

/// The passage from the score (12 beats): E over E over E, and the E D# that does not stop.
const SCORE: [Note; 19] = [
    n(0.0, key::B, 71),
    low(0.0, 40),
    low(0.5, 52),
    low(1.0, 64),
    n(1.5, key::E, 52),
    n(2.0, key::E, 64),
    n(3.5, key::E, 64),
    low(4.0, 76),
    n(5.5, key::DS, 75),
    n(6.0, key::E, 76),
    n(7.5, key::DS, 75),
    n(8.0, key::E, 76),
    n(8.5, key::DS, 75),
    n(9.0, key::E, 76),
    n(9.5, key::DS, 75),
    n(10.0, key::E, 76),
    n(10.5, key::B, 71),
    n(11.0, key::D, 74),
    n(11.5, key::C, 72),
];

/// How it does not dare, and the beats from the end of the tune to the stamp: it has not seen it coming; it shuts its eyes;
/// it brakes too late; it pokes the key with a hammer's handle; it takes a run-up; it stands on it like on a mine.
pub const HOLES: [f64; 6] = [4.0, 2.0, 2.0, 6.0, 2.0, 6.0];
/// It dares.
pub const DARES: i64 = 6;
/// Beats from the stamp to the end of the round, and from the A when it dares.
const AFTER: f64 = 2.0;
const AFTER_A: f64 = 4.0;
/// The leap to the enemy's lane: beats, and how high.
const LEAP: f64 = 1.0;
const HIGH: f64 = 1.25;
/// With less time than this left it stamps where it stands.
const SHORTEST: f64 = 0.4;
/// Damage of a small hammer, by the stage.
const DMG: [f64; 4] = [1.0 * TUNE, 0.8 * TUNE, 0.6 * TUNE, 0.5 * TUNE];
/// How much farther the other rope must be from the enemy for it to go there.
const FARTHER: f64 = 0.8;
/// Beats something may keep it from its tune before that is over.
const LOST: f64 = 2.0;
/// A knock above this carries its feet along.
const SLIDES: f64 = 0.25;

/// One round: the tune, the hole, the stamp.
#[derive(Clone, Debug)]
pub struct Round {
    x0: f64,
    stage: usize,
    notes: &'static [Note],
    /// How much slower than written.
    slow: f64,
    next: usize,
    /// When the tune is over, when it stamps, when the round is over (beats from its start).
    end: f64,
    stamp: f64,
    all: f64,
    how: i64,
    held: bool,
    /// The leap: from where, to where, the key, when it left the ground.
    leap: Option<(V2, V2, i64, f64)>,
    stamped: bool,
    moved: bool,
    dice: f64,
    blow: f64,
    lost: f64,
}

/// A tune starts, on beat `x0`.
pub(super) fn start(f: &mut Fight, k: usize, x0: i64) {
    let level = f.balls[k].level;
    // (a special that is ready after this tune should not have to wait for the long one)
    let wait = (0..2).any(|slot| ripe(f, k, slot));
    let s = &f.brain.piano[k];
    let stage = match s.rounds {
        0 => 0,
        n if level >= 3 || n >= 6 => {
            if !s.long && !s.brave && !wait {
                3
            } else {
                2
            }
        }
        _ => 1,
    };
    let holes = s.holes;
    let how = if s.brave {
        DARES
    } else if holes < 6 {
        holes
    } else {
        [1, 2, 4][f.rng.integers(3) as usize]
    };
    let (notes, slow, end): (&'static [Note], f64, f64) = match stage {
        0 => (&TUNE8, 2.0, 8.0),
        1 => (&TUNE8, 1.0, 4.0),
        2 => (&CONCERT, 1.0, 4.0),
        _ => (&SCORE, 1.0, 12.0),
    };
    let (stamp, all) = if how == DARES {
        (end, end + AFTER_A)
    } else {
        // (the beginner needs its time)
        let hole = HOLES[how as usize].max(if stage == 0 { 4.0 } else { 0.0 });
        let stamp = end + hole;
        (stamp, ((stamp + AFTER) / 4.0).ceil() * 4.0)
    };
    let (dice, blow) = (roll(f), roll(f));
    let x0 = x0 as f64;
    let s = &mut f.brain.piano[k];
    s.rounds += 1;
    s.long |= stage == 3;
    let (no, row) = (s.rounds, s.row);
    s.round = Some(Round {
        x0,
        stage,
        notes,
        slow,
        next: 0,
        end,
        stamp,
        all,
        how,
        held: false,
        leap: None,
        stamped: false,
        moved: false,
        dice,
        blow,
        lost: 0.0,
    });
    unfold(f, k, row);
    if stage >= 2 {
        unfold(f, k, 1 - row);
    }
    let (t1, t2, t3) = (when(f, k, x0 + end), when(f, k, x0 + stamp), when(f, k, x0 + all));
    f.ev(
        "pn_round",
        k as i64,
        vec![
            iv(no),
            iv(stage as i64),
            iv(row as i64),
            fv(t1),
            fv(t2),
            fv(t3),
            iv(how),
        ],
    );
}

/// The tune gives way to a special, or to whatever has hold of it.
pub(super) fn give_way(f: &mut Fight, k: usize) {
    if f.brain.piano[k].round.take().is_some() {
        f.brain.piano[k].up = 0.0;
        f.ev("pn_drop", k as i64, vec![]);
    }
}

/// Where its middle is along the row as it plays note `i`: the body hardly travels, the legs do the reaching. (The beginner
/// hops onto every key.)
fn stand(r: &Round, i: usize) -> f64 {
    let Some(note) = r.notes[i.min(r.notes.len() - 1)..].iter().find(|n| !n.other) else {
        return 3.2;
    };
    if r.stage == 0 {
        return clamp(along(note.key), 0.9, 5.4);
    }
    match note.key {
        key::B => 2.2,
        key::D => 2.0,
        key::C => 1.8,
        _ => 3.2,
    }
}

/// Where it stands while it does not dare.
fn hangs(how: i64) -> f64 {
    match how {
        2 => 1.5,
        3 => 4.3,
        4 => 0.75,
        5 => 1.0,
        _ => 2.4,
    }
}

pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut r) = f.brain.piano[k].round.take() else {
        return;
    };
    let x = now(f, k) - r.x0;
    let row = f.brain.piano[k].row;
    let able = !hindered(f, k);
    if !able {
        r.lost += dt / f.rules.beat;
        if r.lost > LOST && x < r.stamp {
            let next = ((now(f, k) + 1.0) / 2.0).ceil() as i64 * 2;
            let s = &mut f.brain.piano[k];
            s.next = next;
            f.brain.piano[k].up = 0.0;
            f.ev("pn_drop", k as i64, vec![]);
            return;
        }
    }
    while r.next < r.notes.len() && x + 1e-6 >= r.notes[r.next].x * r.slow {
        let i = r.next;
        r.next += 1;
        sound(f, k, &r, i);
    }
    let walks = able && f.balls[k].boost <= SLIDES;
    if x < r.end - 0.3 {
        f.brain.piano[k].does = Does::Plays;
        if walks {
            let to = spot(f, k, stand(&r, r.next));
            go(f, k, to, STEP, dt);
        }
    } else if r.how == DARES {
        dare(f, k, &mut r, x, walks, dt);
    } else if x < r.stamp - LEAP {
        f.brain.piano[k].does = Does::Hole;
        if !r.held && x + 1e-6 >= r.end {
            r.held = true;
            f.brain.piano[k].holes += 1;
            let no = f.brain.piano[k].holes;
            f.ev(
                "pn_hole",
                k as i64,
                vec![iv(no), iv(r.how), fv((r.stamp - r.end) * f.rules.beat)],
            );
        }
        if walks {
            let to = spot(f, k, hangs(r.how));
            go(f, k, to, STEP, dt);
        }
    } else if !r.stamped {
        leap(f, k, &mut r, x, row);
    } else {
        rest(f, k, &mut r, x, walks, dt);
    }
    if x + 1e-6 >= r.all {
        let s = &mut f.brain.piano[k];
        s.next = (r.x0 + r.all).round() as i64;
        s.since += 1;
        return;
    }
    f.brain.piano[k].round = Some(r);
}

/// One note.
fn sound(f: &mut Fight, k: usize, r: &Round, i: usize) {
    let note = r.notes[i];
    let row = f.brain.piano[k].row;
    let at = if note.other { 1 - row } else { row };
    if over(f) {
        return;
    }
    if !note.other && !reaches(f, k, note.key) {
        f.ev("pn_miss", k as i64, vec![iv(i as i64), iv(note.key)]);
        return;
    }
    f.ev(
        "pn_note",
        k as i64,
        vec![
            iv(i as i64),
            iv(note.key),
            iv(at as i64),
            iv(note.midi),
            iv(r.stage as i64),
            iv(i64::from(note.other)),
        ],
    );
    hammer::from_key(f, k, at, note.key, Kind::Small, DMG[r.stage] * r.dice);
}

/// The leap to the lane in front of the enemy, and the stamp.
fn leap(f: &mut Fight, k: usize, r: &mut Round, x: f64, row: usize) {
    let (o, a) = (1 - k, f.rules.a);
    if r.leap.is_some() && hindered(f, k) {
        // something has it in the air: it begins again from where that leaves it
        r.leap = None;
    }
    if r.leap.is_none() && !hindered(f, k) && r.stamp - x > SHORTEST {
        let secs = (r.stamp - x) * f.rules.beat;
        let (s, _) = on_row(a, row, guess(f, o, secs + 0.2));
        let (s0, from) = (on_row(a, row, f.balls[k].p).0, f.balls[k].p);
        // no farther than it can fly in that time
        let far = 6.0 * (r.stamp - x);
        let key = clamp(clamp(s, s0 - far, s0 + far).floor() + 1.0, 1.0, 6.0) as i64;
        let to = place(a, row, clamp(along(key), 0.65, 5.35), DEEP);
        r.leap = Some((from, to, key, x));
        let (t0, t1) = (f.t, when(f, k, r.x0 + r.stamp));
        f.ev(
            "pn_leap",
            k as i64,
            vec![
                iv(row as i64),
                iv(key),
                fv(t0),
                fv(t1),
                fv(from[0]),
                fv(from[1]),
                fv(to[0]),
                fv(to[1]),
            ],
        );
    }
    if hindered(f, k) {
        f.brain.piano[k].up = 0.0;
    } else if let Some((from, to, _, x0)) = r.leap {
        let u = clamp((x - x0) / (r.stamp - x0), 0.0, 1.0);
        f.balls[k].p = between(from, to, smooth(u));
        let s = &mut f.brain.piano[k];
        s.does = Does::Leaps;
        s.up = HIGH * 4.0 * u * (1.0 - u);
    }
    if x + 1e-6 < r.stamp {
        return;
    }
    r.stamped = true;
    f.brain.piano[k].up = 0.0;
    f.brain.piano[k].does = Does::Stamps;
    let (s, d) = on_row(a, row, f.balls[k].p);
    if snatched(f, k) || d > 1.6 || over(f) {
        return;
    }
    let key = r
        .leap
        .map_or(clamp(s.floor() + 1.0, 1.0, 6.0) as i64, |(_, _, key, _)| key);
    let at = place(a, row, along(key), DEEP);
    f.ev(
        "pn_stamp",
        k as i64,
        vec![iv(row as i64), iv(key), fv(at[0]), fv(at[1])],
    );
    let t1 = f.t + f.rules.beat;
    tells::publish(
        f,
        k,
        Shape::Line {
            p0: place(a, row, along(key), 0.6),
            u: lane(row),
            len: 2.0 * a - 0.6,
            half: 0.85,
        },
        t1,
    );
    hammer::from_key(f, k, row, key, Kind::Sour, DMG_SOUR * r.blow);
}

/// The A, now that it is no longer afraid.
fn dare(f: &mut Fight, k: usize, r: &mut Round, x: f64, walks: bool, dt: f64) {
    if !r.stamped {
        f.brain.piano[k].does = Does::Hole;
        if walks {
            let to = spot(f, k, 1.5);
            go(f, k, to, STEP, dt);
        }
        if x + 1e-6 < r.end {
            return;
        }
        r.stamped = true;
        if hindered(f, k) || over(f) {
            return;
        }
        let row = f.brain.piano[k].row;
        f.ev("pn_dare", k as i64, vec![iv(row as i64)]);
        hammer::from_key(f, k, row, key::A, Kind::Brave, DMG_SOUR * r.blow);
        return;
    }
    rest(f, k, r, x, walks, dt);
}

/// After the big note: it looks what that has done, and goes to its next row.
fn rest(f: &mut Fight, k: usize, r: &mut Round, x: f64, walks: bool, dt: f64) {
    if x < r.stamp + 0.75 {
        return;
    }
    if !r.moved {
        r.moved = true;
        let (far, by) = far_row(f, k);
        let s = &mut f.brain.piano[k];
        if far != s.row && by >= FARTHER || s.same >= 1 {
            s.row = 1 - s.row;
            s.same = 0;
        } else {
            s.same += 1;
        }
        let row = s.row;
        unfold(f, k, row);
        f.ev("pn_row", k as i64, vec![iv(row as i64)]);
    }
    f.brain.piano[k].does = Does::Walks;
    if walks {
        let to = spot(f, k, 3.2);
        go(f, k, to, TRAVEL, dt);
    }
}
