//! WRONG NOTE, its standard attack: *Für Elise*, E D# E D# E B D C, and then not the A.
//!
//! Its keyboard rolls out through the ring, another way every time ([`super::road`]), and it dances along it: every note is a
//! key under its foot and a hammer at the enemy, and whoever is in the way gets a foot on the head. The first tune is a
//! beginner's, a note a beat; then it plays at the right speed, a note on every eighth; from two thirds of the fight on in
//! concert, with the low E's from the row that still lies along the ropes; and once, the passage of the score in which the
//! E D# really does not stop.
//!
//! All roads end at the red key. After the C the band stops, and its foot hangs over it ([`HOLES`]: how it does not dare, no
//! two alike). It leaps right through the ring to the enemy, a wrong key comes up out of the floor there, and it stamps that
//! one: the hammer throws them the longest way there is into the ropes. When it has played the A ([`super::right`]) it is no
//! longer afraid: from then on the A comes, and a big hammer flies out of the corner.
//!
//! Between two tunes it struts round the enemy, out of reach ([`super::roam`]).
//!
//! Events: `pn_open` (the row: its teeth lie there from now on); `pn_round` (which tune, its stage: 0 beginner, 1 pupil, 2
//! concert, 3 the long one; the row, when the tune is over, when the stamp comes, when the round is over, how it does not
//! dare: 0 to 5, 6 when it dares); `pn_note` (which, the key, the row, its pitch in A minor (MIDI), the stage, 1 when the
//! other row plays it by itself; which note of the road, or -1; x, y); `pn_miss` (which, the key: its foot could not reach it); `pn_hole` (which hole of the
//! fight, how, how long till the stamp); `pn_leap` (the row, the key, from when, to when, from x, y, to x, y); `pn_stamp` (the
//! row, the key, x, y, the way its hammer goes x, y); `pn_dare` (the row: it plays the A, and the red stump throws the hammer); `pn_row` (the row it goes to);
//! `pn_drop` (something stopped the tune).

use super::hammer::{self, DMG_SOUR, Kind};
use super::road::{self, Figure};
use super::{
    Does, HEAD, STEP, TUNE, Z, between, clamp, dist, due, fv, go, guess, hindered, iv, key, now, over, ripe, roam,
    roll, smooth, snatched, spot, to_ropes, unfold, unit, when,
};
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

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
/// The leap to the enemy: beats, how high, and how far from them it lands.
const LEAP: f64 = 1.0;
const HIGH: f64 = 2.1;
const OFF: f64 = 1.95;
/// With less time than this left it stamps where it stands.
const SHORTEST: f64 = 0.4;
/// Damage of a small hammer, by the stage.
const DMG: [f64; 4] = [1.0 * TUNE, 0.8 * TUNE, 0.6 * TUNE, 0.5 * TUNE];
/// Damage of a foot on the head, in small hammers.
const DMG_HEAD: f64 = 1.3;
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
    /// The beats of the notes it plays with its feet, and how many of them have been.
    steps: Vec<f64>,
    done: usize,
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
    // (a special that has not been seen yet should not have to wait for the long one)
    let wait = due(f, k) || (0..2).any(|slot| ripe(f, k, slot) && f.brain.piano[k].times[slot] == 0);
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
    let left: Vec<i64> = (1..6).filter(|h| !s.holes.contains(h)).collect();
    let how = if s.brave {
        DARES
    } else if s.holes.is_empty() {
        0
    } else {
        // (the first time it has not seen the key; after that they come in any order, and none twice before all have been)
        let of = if left.is_empty() { vec![1, 2, 4] } else { left };
        of[f.rng.integers(of.len() as u64) as usize]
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
    let steps: Vec<f64> = notes.iter().filter(|n| !n.other).map(|n| n.x * slow).collect();
    // another way than the last time; the second one goes right over the enemy
    let figure = match (stage, f.brain.piano[k].rounds) {
        (0, _) => Figure::Round,
        (3, _) => Figure::Eight,
        (_, 1) => Figure::Over,
        _ => {
            let mut all = vec![Figure::Over, Figure::Orbit, Figure::Snake, Figure::Round];
            all.retain(|g| Some(*g) != f.brain.piano[k].figure);
            all[f.rng.integers(all.len() as u64) as usize]
        }
    };
    let row = f.brain.piano[k].row;
    let figure = road::lay(f, k, row, figure, steps.len());
    let x0 = x0 as f64;
    let s = &mut f.brain.piano[k];
    s.figure = Some(figure);
    s.rounds += 1;
    s.long |= stage == 3;
    let (no, row) = (s.rounds, s.row);
    s.round = Some(Round {
        x0,
        stage,
        notes,
        slow,
        next: 0,
        steps,
        done: 0,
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
        road::gone(f, k);
        f.brain.piano[k].up = 0.0;
        f.ev("pn_drop", k as i64, vec![]);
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
    let able = !hindered(f, k);
    if !able {
        r.lost += dt / f.rules.beat;
        if r.lost > LOST && x < r.stamp {
            let next = ((now(f, k) + 1.0) / 2.0).ceil() as i64 * 2;
            let s = &mut f.brain.piano[k];
            s.next = next;
            // (most of it counts as one)
            s.since += i64::from(x > 0.5 * r.end);
            s.up = 0.0;
            road::gone(f, k);
            f.ev("pn_drop", k as i64, vec![]);
            return;
        }
    }
    let walks = able && f.balls[k].boost <= SLIDES;
    let plays = x < r.end - if r.how == DARES { 0.3 } else { 0.0 };
    if plays {
        f.brain.piano[k].does = Does::Plays;
        road::dance(f, k, &r.steps, x, dt);
    } else if f.brain.piano[k].road.is_some() {
        road::gone(f, k);
        f.brain.piano[k].up = 0.0;
    }
    while r.next < r.notes.len() && x + 1e-6 >= r.notes[r.next].x * r.slow {
        let i = r.next;
        r.next += 1;
        sound(f, k, &mut r, i);
    }
    if plays {
        // (its feet are on the road)
    } else if r.how == DARES {
        dare(f, k, &mut r, x, walks, dt);
    } else if x < r.stamp - LEAP {
        f.brain.piano[k].does = Does::Hole;
        if !r.held && x + 1e-6 >= r.end {
            r.held = true;
            f.brain.piano[k].holes.push(r.how);
            let no = f.brain.piano[k].holes.len() as i64;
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
        leap(f, k, &mut r, x, dt);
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
fn sound(f: &mut Fight, k: usize, r: &mut Round, i: usize) {
    let note = r.notes[i];
    let row = f.brain.piano[k].row;
    let step = r.done;
    r.done += usize::from(!note.other);
    if over(f) {
        return;
    }
    if note.other {
        // (the row that still lies along the ropes plays that by itself)
        note_on(f, k, i, &note, 1 - row, r.stage, None);
        hammer::from_key(f, k, 1 - row, note.key, Kind::Small, DMG[r.stage] * r.dice);
        return;
    }
    step_on(f, k, i, &note, r.stage, step, DMG[r.stage] * r.dice);
}

/// Says that note `i` is played: with its foot, on note `step` of its road, or by a row.
pub(super) fn note_on(f: &mut Fight, k: usize, i: usize, note: &Note, row: usize, stage: usize, step: Option<usize>) {
    let p = f.balls[k].p;
    let data = vec![
        iv(i as i64),
        iv(note.key),
        iv(row as i64),
        iv(note.midi),
        iv(stage as i64),
        iv(i64::from(note.other)),
        iv(step.map_or(-1, |s| s as i64)),
        fv(p[0]),
        fv(p[1]),
    ];
    f.ev("pn_note", k as i64, data);
}

/// Its foot comes down on note `step` of its road: a hammer flies at the enemy, or that foot is on their head.
pub(super) fn step_on(f: &mut Fight, k: usize, i: usize, note: &Note, stage: usize, step: usize, dmg: f64) {
    if !road::reaches(f, k, step as f64) {
        f.ev("pn_miss", k as i64, vec![iv(i as i64), iv(note.key)]);
        return;
    }
    let row = f.brain.piano[k].row;
    note_on(f, k, i, note, row, stage, Some(step));
    if road::on_head(f, k) {
        let (o, at) = (1 - k, f.balls[1 - k].p);
        f.ev("pn_head", k as i64, vec![fv(at[0]), fv(at[1]), fv(HEAD)]);
        if f.damage(k, o, DMG_HEAD * dmg, "head", at, note.key) {
            let away = geom::sub(at, f.balls[k].p);
            f.knock(o, if geom::norm(away) > 0.1 { away } else { Z }, 0.25);
        }
        return;
    }
    hammer::from_road(f, k, note.key, Kind::Small, dmg);
}

/// Where it lands to throw the enemy the longest way into the ropes, and which way that is.
fn mark(f: &mut Fight, k: usize, secs: f64) -> (V2, V2) {
    let o = 1 - k;
    let lim = f.rules.a - radius(f, k);
    let (me, foe) = (f.balls[k].p, guess(f, o, secs));
    let mut best = None;
    for i in 0..16 {
        let x = std::f64::consts::PI * f64::from(i) / 8.0;
        let u = [bf_core::dmath::cos(x), bf_core::dmath::sin(x)];
        let to = geom::sub(foe, geom::scale(u, OFF));
        let luck = f.rng.uniform(0.0, 0.9);
        if to[0].abs() > lim || to[1].abs() > lim {
            continue;
        }
        // (rather not along the back ropes: there it has just been)
        let back = (geom::dot(to, Z) + 1.2).min(0.0);
        let good = to_ropes(f, o, foe, u).1.min(4.2) - 0.3 * dist(me, to) + 0.4 * back + luck;
        if best.is_none_or(|(_, _, b)| good > b) {
            best = Some((to, u, good));
        }
    }
    best.map_or_else(
        || {
            let u = unit(geom::sub(foe, me));
            (between(me, foe, 0.4), u)
        },
        |(to, u, _)| (to, u),
    )
}

/// The leap through the ring to the enemy, and the stamp.
fn leap(f: &mut Fight, k: usize, r: &mut Round, x: f64, dt: f64) {
    let o = 1 - k;
    if r.leap.is_some() && hindered(f, k) {
        // something has it in the air: it begins again from where that leaves it
        r.leap = None;
    }
    if r.leap.is_none() && !hindered(f, k) && r.stamp - x > SHORTEST {
        let secs = (r.stamp - x) * f.rules.beat;
        let (to, _) = mark(f, k, secs);
        let from = f.balls[k].p;
        let key = 1 + f.rng.integers(6) as i64;
        r.leap = Some((from, to, key, x));
        let row = f.brain.piano[k].row;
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
    f.balls[k].air = false;
    if hindered(f, k) {
        f.brain.piano[k].up = 0.0;
    } else if let Some((from, to, _, x0)) = r.leap {
        let u = clamp((x - x0) / (r.stamp - x0), 0.0, 1.0);
        // (what knocks it on the way there does not move the place it comes down on)
        go(f, k, between(from, to, smooth(u)), 26.0, dt);
        let s = &mut f.brain.piano[k];
        s.does = Does::Leaps;
        s.up = HIGH * 4.0 * u * (1.0 - u);
        f.balls[k].air = (0.12..0.88).contains(&u);
    }
    if x + 1e-6 < r.stamp {
        return;
    }
    r.stamped = true;
    f.balls[k].air = false;
    f.brain.piano[k].up = 0.0;
    f.brain.piano[k].does = Does::Stamps;
    if snatched(f, k) || over(f) {
        return;
    }
    let key = r.leap.map_or(key::E, |l| l.2);
    let me = f.balls[k].p;
    let to = geom::sub(guess(f, o, 0.12), me);
    let u = if geom::norm(to) > 0.1 { unit(to) } else { Z };
    let row = f.brain.piano[k].row;
    f.ev(
        "pn_stamp",
        k as i64,
        vec![iv(row as i64), iv(key), fv(me[0]), fv(me[1]), fv(u[0]), fv(u[1])],
    );
    let t1 = f.t + f.rules.beat;
    let len = to_ropes(f, o, me, u).1;
    tells::publish(
        f,
        k,
        Shape::Line {
            p0: me,
            u,
            len,
            half: 0.85,
        },
        t1,
    );
    hammer::from_road(f, k, key, Kind::Sour, DMG_SOUR * r.blow);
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

/// After the big note: it looks what that has done, and struts off.
fn rest(f: &mut Fight, k: usize, r: &mut Round, x: f64, walks: bool, dt: f64) {
    if x < r.stamp + 0.75 {
        return;
    }
    if !r.moved {
        r.moved = true;
        // (the next road is made of the other row)
        let s = &mut f.brain.piano[k];
        s.row = 1 - s.row;
        let row = s.row;
        unfold(f, k, row);
        f.ev("pn_row", k as i64, vec![iv(row as i64)]);
    }
    f.brain.piano[k].does = Does::Walks;
    if walks {
        roam(f, k, dt);
    }
}
