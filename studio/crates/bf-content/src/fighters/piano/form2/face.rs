//! Its acting: how it looks at every moment of the fight ([`Face::look`]). What happens is a list of scenes ([`Cue`]); each
//! says how it looks, and one goes over into the next within a tenth of a second. Over that come the blows it takes, its
//! candles (its health) and the soot.
//!
//! The law of its eyes: the flames look at what comes next.

use bf_core::dmath;
use bf_picture::camera::Cam;

use super::super::holes;
use super::super::keys;
use super::board::*;
use super::body::{Eye, Flame, Foot, Look, Mouth, eye};
use super::boom;
use super::read::{DARES, Data, Round};
use super::rows::{A, THICK, red_at, sole};
use super::sticks;

/// How high its ball stands on its legs (ring units).
pub(super) const LEGS: f64 = 0.96;
/// Seconds one scene takes to go over into the next.
const TURNS: f64 = 0.1;
/// The farthest a sole gets from the middle of its ball (pixels).
const REACH: f64 = 118.0;

/// What it is about.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cue {
    /// Stands, walks, runs, looks at the enemy.
    Rest,
    /// Plays the tune of round `.0`.
    Play(usize),
    /// Does not dare.
    Hole(usize),
    Leap(usize),
    Stamp(usize),
    /// Plays the A, and is not afraid.
    Dare(usize),
    /// CHOPSTICKS `.0`.
    Sticks(usize),
    /// RIGHT NOTE: somebody sits on the red key; it goes there itself; it is black.
    Waits,
    Jumps,
    Black,
}

/// Everything a scene needs to know of one moment.
pub(super) struct Now<'a> {
    pub(super) d: &'a Data,
    pub(super) cam: &'a Cam,
    pub(super) t: f64,
    /// The middle of its ball on the picture; how fast it goes there (pixels a second).
    pub(super) c: P2,
    pub(super) v: P2,
    /// The middle of the enemy's.
    pub(super) foe: P2,
    /// Its health (0 to 100).
    pub(super) hp: f64,
}

/// The scenes of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Face {
    cues: Vec<(f64, Cue)>,
}

/// A sine that is 1 on the beat `x`, -1 between two.
fn wave(x: f64) -> f64 {
    dmath::cos(dmath::TAU * x)
}

impl Now<'_> {
    /// A foot whose sole is at `p` on the picture, `up` pixels over it.
    fn foot(&self, p: P2, deg: f64, up: f64) -> Foot {
        let (x, y) = (p.0 - self.c.0, p.1 - self.c.1 - 6.0 - up);
        let far = (x * x + y * y).sqrt();
        let k = if far > REACH { REACH / far } else { 1.0 };
        ((x * k, y * k), deg)
    }

    /// The way from its ball to `p`: -1 left, 0, 1 right; and how far a flame leans that way.
    fn toward(&self, p: P2) -> (i32, f64) {
        let dx = p.0 - self.c.0;
        let look = if dx.abs() < 14.0 { 0 } else { dx.signum() as i32 };
        (look, (dx / 22.0).clamp(-4.0, 4.0))
    }

    /// Both eyes on `p`.
    fn eyes(&self, kind: Flame, p: P2) -> [Eye; 2] {
        let (look, lean) = self.toward(p);
        [eye(kind, lean, look); 2]
    }

    /// Beats since `t0`.
    fn beats(&self, t0: f64) -> f64 {
        (self.t - t0) / self.d.beat
    }

    /// Beats since the fight's first one.
    fn x(&self) -> f64 {
        self.beats(self.d.bell)
    }
}

/// The foot nearer the red key (0 the left one, 1 the right one) on row `row`; which way is out, away from the key.
fn inner(row: usize) -> usize {
    1 - row
}

fn out(row: usize) -> f64 {
    if row == 0 { -1.0 } else { 1.0 }
}

/// How it leans as it plays `key`: degrees outward.
fn leans(key: i64) -> f64 {
    match key {
        keys::E | keys::F | keys::G => 8.0,
        keys::DS => -8.0,
        keys::B => -15.0,
        keys::D => 4.0,
        _ => -9.0,
    }
}

impl Face {
    pub(super) fn of(d: &Data) -> Face {
        let mut cues = vec![(f64::NEG_INFINITY, Cue::Rest)];
        for (i, r) in d.rounds.iter().enumerate() {
            let last = cues.last().map_or(r.t0, |c: &(f64, Cue)| c.0);
            cues.push(((r.t0 - 0.5 * d.beat).max(last + 0.05), Cue::Play(i)));
            if r.how == DARES {
                cues.push((r.end - 0.4 * d.beat, Cue::Dare(i)));
            } else if let Some(t) = r.hole {
                cues.push((t, Cue::Hole(i)));
            }
            if let Some(l) = r.leap {
                cues.push((l.t0, Cue::Leap(i)));
            }
            if r.stamped.is_some() {
                cues.push((r.stamp - 0.03, Cue::Stamp(i)));
            }
            if let Some(t) = r.goes {
                cues.push((t, Cue::Rest));
            } else {
                cues.push((r.over, Cue::Rest));
            }
        }
        for (i, s) in d.sticks.iter().enumerate() {
            cues.push((s.t0, Cue::Sticks(i)));
            cues.push((s.end, Cue::Rest));
        }
        if let Some(r) = &d.right {
            let mut at = |t: Option<f64>, c: Cue| cues.extend(t.map(|t| (t, c)));
            at(r.thrown, Cue::Waits);
            at(r.jump.map(|j| j.0), Cue::Jumps);
            at(r.boom.map(|b| b.0), Cue::Black);
        }
        cues.sort_by(|a, b| a.0.total_cmp(&b.0));
        Face { cues }
    }

    /// How it looks now.
    pub(super) fn look(&self, n: &Now<'_>) -> Look {
        let i = self.cues.partition_point(|c| c.0 <= n.t).max(1) - 1;
        let (t0, cue) = self.cues[i];
        let mut s = scene(n, cue);
        if i > 0 && n.t < t0 + TURNS {
            s = scene(n, self.cues[i - 1].1).mix(&s, ss(t0, t0 + TURNS, n.t));
        }
        bound(n, &mut s);
        blows(n, &mut s);
        health(n, &mut s);
        s
    }

    /// How far it hops between two notes of a beginner's tune (ring units).
    pub(super) fn hop(&self, d: &Data, t: f64) -> f64 {
        for s in &d.sticks {
            // two taps a beat, a little hop before each
            let i = s.taps.partition_point(|a| *a <= t);
            if let Some(q) = s.taps.get(i).filter(|q| **q - t < 0.5 * d.beat) {
                return 0.2 * hill(q - 0.42 * d.beat, *q, t);
            }
        }
        let i = d.notes.partition_point(|m| m.t <= t);
        let (Some(a), Some(b)) = (i.checked_sub(1).map(|i| d.notes[i]), d.notes.get(i)) else {
            return 0.0;
        };
        let one = |r: Option<usize>| r.is_some_and(|r| d.rounds[r].stage == 0);
        if !one(a.round) || a.round != b.round || b.t - a.t > 2.5 * d.beat {
            return 0.0;
        }
        0.34 * hill(b.t - 0.62 * (b.t - a.t).min(d.beat), b.t, t)
    }
}

/// Before the bell, `x` beats from it: its lid claps, one flame lights, the other, the teeth go onto the rope, and it plays
/// the three notes before the first one.
pub(super) fn count_in(n: &Now<'_>) -> Look {
    let x = n.x();
    let mut s = Look {
        eyes: n.eyes(Flame::Tall, n.foe),
        ..Look::default()
    };
    s.shut = 2.0 * (1.0 - ss(-4.0, -3.8, x));
    s.lid_lift = 9.0 * hill(-3.9, -3.5, x);
    if x < -3.85 {
        s.eyes[0] = eye(Flame::Gone, 0.0, 0);
    }
    if x < -3.0 {
        s.eyes[1] = eye(Flame::Gone, 0.0, 0);
    }
    if x > -3.6 {
        s.mouth = Mouth::Lip;
        // the near foot plays: D# E D#; then up it goes for the first one
        let f = inner(n.d.first);
        let at = |key: i64, up: f64| n.foot(sole(n.cam, n.d.first, key), if f == 0 { 12.0 } else { -12.0 }, up);
        let tune = [(-3.0, keys::DS), (-2.0, keys::E), (-1.0, keys::DS), (0.0, keys::E)];
        let i = tune.partition_point(|q| q.0 <= x);
        let b = tune[i.min(3)];
        let a = tune[i.max(1) - 1];
        let u = ss(b.0 - 0.4, b.0, x);
        let (p, q) = (at(a.1, 0.0), at(b.1, 0.0));
        let up = 13.0 * hill(b.0 - 0.6, b.0, x);
        s.feet[f] = ((lerp(p.0.0, q.0.0, u), lerp(p.0.1, q.0.1, u) - up), p.1);
        s.tilt = 4.0 * out(n.d.first) * wave(0.5 * x);
    }
    s
}

/// How a scene looks.
fn scene(n: &Now<'_>, cue: Cue) -> Look {
    let of = |i: usize| &n.d.rounds[i];
    match cue {
        Cue::Rest => rest(n),
        Cue::Play(i) => play(n, i, of(i)),
        Cue::Hole(i) => hole(n, of(i)),
        Cue::Leap(i) => leap(n, of(i)),
        Cue::Stamp(i) => stamp(n, of(i)),
        Cue::Dare(i) => dare(n, of(i)),
        Cue::Sticks(i) => chopsticks(n, i),
        Cue::Waits => waits(n),
        Cue::Jumps => jumps(n),
        Cue::Black => black(n),
    }
}

/// Its feet as it runs `v` pixels a second.
fn run(s: &mut Look, n: &Now<'_>, speed: f64) {
    let u = ss(24.0, 70.0, speed);
    if u <= 0.0 {
        return;
    }
    let x = dmath::TAU * n.t * 5.2;
    let way = if n.v.0 < 0.0 { -1.0 } else { 1.0 };
    for (i, f) in s.feet.iter_mut().enumerate() {
        let a = x + dmath::PI * i as f64;
        let (dx, up) = (9.0 * dmath::cos(a) * way, 8.0 * dmath::sin(a).max(0.0));
        let was = *f;
        *f = (
            (lerp(was.0.0, was.0.0 + dx, u), lerp(was.0.1, 47.0 - up, u)),
            lerp(was.1, -way * 20.0 * dmath::cos(a), u),
        );
    }
    s.tilt = lerp(s.tilt, 7.0 * way, u);
    s.lid_tilt = lerp(s.lid_tilt, -4.0 * way + 2.0 * dmath::sin(2.0 * x), u);
    for e in &mut s.eyes {
        e.lean = lerp(e.lean, -3.0 * way, u);
        e.look = if u > 0.5 { way as i32 } else { e.look };
    }
}

/// Stands and looks at the enemy, or runs.
fn rest(n: &Now<'_>) -> Look {
    let x = n.x();
    let mut s = Look {
        eyes: n.eyes(Flame::Tall, n.foe),
        lid_tilt: 1.5 * wave(0.25 * x),
        bend: 13.0 + 1.5 * wave(x),
        ..Look::default()
    };
    // toes out, they tap in turn
    let beat = x.floor() as i64;
    let tap = 4.0 * hill(0.5, 1.0, x - x.floor());
    s.feet[beat.rem_euclid(2) as usize].0.1 -= tap;
    s.tilt = 1.6 * wave(0.5 * x);
    let speed = dmath::hypot(n.v.0, n.v.1);
    run(&mut s, n, speed);
    s
}

/// Where both its feet are as it plays round `i`; how it leans; how far down the notes are it plays.
fn play(n: &Now<'_>, i: usize, r: &Round) -> Look {
    let d = n.d;
    let (from, to) = (
        d.notes.partition_point(|m| m.t < r.t0 - 0.01),
        d.notes.partition_point(|m| m.t < r.over),
    );
    let own = || d.notes[from..to].iter().filter(move |m| m.round == Some(i) && !m.other);
    let (inn, way) = (inner(r.row), out(r.row));
    let one = r.stage == 0;
    let foot = |key: i64| {
        if one || matches!(key, keys::DS | keys::B | keys::C) {
            inn
        } else {
            1 - inn
        }
    };
    let mut s = Look {
        mouth: Mouth::Lip,
        ..Look::default()
    };
    let turned = |f: usize| if f == 0 { 12.0 } else { -12.0 };
    for f in 0..2 {
        let last = own().rfind(|m| m.t <= n.t && foot(m.key) == f);
        let next = own().find(|m| m.t > n.t && foot(m.key) == f);
        let on = |key: i64, up: f64| n.foot(sole(n.cam, r.row, key), turned(f), up);
        let rest = |key: i64| on(key, 9.0);
        s.feet[f] = match (last, next) {
            (None, None) => {
                // the beginner's other foot is tucked up
                let p = (if f == 0 { -14.0 } else { 14.0 }, 38.0);
                ((p.0, p.1 + 1.5 * wave(n.x())), turned(f) * 2.5)
            }
            (None, Some(m)) => {
                let u = ss(m.t - 0.12, m.t, n.t);
                on(m.key, 12.0 * (1.0 - u))
            }
            (Some(m), None) => on(m.key, 9.0 * ss(m.t + 0.16, m.t + 0.26, n.t)),
            (Some(m), Some(q)) => {
                let go = (0.6 * (q.t - m.t)).min(0.2);
                if n.t < q.t - go {
                    on(m.key, 8.0 * ss(m.t + 0.14, m.t + 0.24, n.t))
                } else {
                    let u = ss(q.t - go, q.t, n.t);
                    let (a, b) = (rest(m.key), on(q.key, 0.0));
                    let p = lerp2(a.0, b.0, u);
                    ((p.0, p.1 - 6.0 * hill(0.0, 1.0, u)), a.1)
                }
            }
        };
    }
    // it leans to what it plays; its lid comes half a beat later
    let lean = |t: f64| {
        let m = own().rfind(|m| m.t <= t);
        let q = own().find(|m| m.t > t);
        let deg = |m: Option<&super::read::Note>| m.map_or(0.0, |m| way * leans(m.key));
        let u = q.map_or(0.0, |q| ss(q.t - 0.13, q.t, t));
        lerp(deg(m), deg(q.or(m)), u)
    };
    let big = if one { 0.5 } else { 1.0 };
    s.tilt = big * lean(n.t);
    s.lid_tilt = 0.8 * big * (lean(n.t - 0.4 * d.beat) - lean(n.t));
    let last = own().rfind(|m| m.t <= n.t);
    let next = own().find(|m| m.t > n.t);
    let since = last.map_or(9.0, |m| n.t - m.t);
    let kick = dmath::exp(-since / 0.09);
    match r.stage {
        0 => {
            // it looks down at the keys, for the next one
            let at = next.or(last).map_or(n.foe, |m| sole(n.cam, r.row, m.key));
            let (look, lean) = n.toward(at);
            s.eyes = [eye(Flame::Tall, 1.2 * lean, look); 2];
            s.bend = 3.0;
            s.lid_tilt -= 4.0 * way;
            s.tilt += 4.0 * wave(0.5 * n.x()) * 0.5;
        }
        1 => {
            s.eyes = [eye(Flame::Tall, 0.0, 0); 2];
            s.bend = 14.0;
            s.lid_lift = 5.0 * kick * f64::from(u8::from(last.is_some_and(|m| m.key == keys::E)));
        }
        _ => {
            s.eyes = [eye(Flame::Tall, 2.0 * way * kick, 0); 2];
            if kick < 0.35 {
                s.eyes = [eye(Flame::Slit, 0.0, 0); 2];
            }
            s.bend = 17.0;
            s.lid_lift = 7.0 * kick;
            s.lid_tilt *= 1.6;
        }
    }
    // at the B both flames look at the red key for an instant
    if let Some(m) = last.filter(|m| m.key == keys::B && n.t > m.t + 0.05) {
        let _ = m;
        s.eyes = n.eyes(Flame::Tall, red_at(n.cam));
    }
    s
}

/// Its foot hangs over the red key and it does not dare: how, by the round.
fn hole(n: &Now<'_>, r: &Round) -> Look {
    let h = r.hole.unwrap_or(r.end);
    let x = n.beats(h);
    let left = r.leap.map_or(r.stamp - n.d.beat, |l| l.t0) - n.t;
    let red = red_at(n.cam);
    let (inn, way) = (inner(r.row), out(r.row));
    // a sole `gap` pixels over it
    let over = |gap: f64, dx: f64| n.foot((red.0 - 2.0 + dx, red.1 - gap), 20.0 * way, 0.0);
    let shiver = (60.0 * n.t).floor() as i64 % 2;
    let shiver = if shiver == 0 { 0.7 } else { -0.7 };
    let stands = |key: i64| n.foot(sole(n.cam, r.row, key), -16.0 * way, 0.0);
    let mut s = Look {
        mouth: Mouth::Lip,
        bend: 5.0,
        wide: 24.0,
        eyes: n.eyes(Flame::Pin, red),
        shut: 0.16,
        lid_tilt: shiver,
        tilt: 13.0 * way,
        ..Look::default()
    };
    s.feet[1 - inn] = stands(if r.row == 0 { keys::D } else { keys::C });
    s.feet[inn] = over(12.0, shiver);
    match r.how {
        // it has not seen it coming: the foot swings out as for any other key, and stops dead
        0 => {
            let u = ss(0.0, 0.3, x);
            s.feet[inn] = over(lerp(46.0, 20.0, u), 0.0);
            s.tilt = lerp(-12.0, 12.0, ss(0.25, 0.7, x)) * way;
            if x < 0.9 {
                s.eyes = [eye(Flame::Wide, 0.0, 0); 2];
                s.mouth = Mouth::Lip;
                s.bend = -4.0;
            } else if x < 1.9 {
                // along the wire to the bundle, and back
                let to = (red.0 + 70.0 * hill(0.9, 1.9, x), red.1);
                s.eyes = n.eyes(Flame::Tall, (to.0 + 30.0, to.1));
                for e in &mut s.eyes {
                    e.lean = lerp(-1.0, 5.0, hill(0.9, 1.9, x));
                }
            }
            if x > 2.1 && left > 0.0 {
                // the foot hides behind the other one; it looks at the ceiling: nothing was the matter
                let u = ss(2.1, 2.4, x);
                let hid = n.foot(
                    sole(n.cam, r.row, if r.row == 0 { keys::D } else { keys::C }),
                    14.0 * way,
                    6.0,
                );
                let a = s.feet[inn];
                s.feet[inn] = (lerp2(a.0, (hid.0.0 + 9.0 * -way, hid.0.1), u), lerp(a.1, hid.1, u));
                s.tilt = lerp(12.0, 0.0, u) * way;
                s.eyes = [eye(Flame::Tall, 4.0 * wave(0.8 * x), -way as i32); 2];
                s.bend = 9.0;
                s.wide = 26.0;
            }
        }
        // eyes shut: the lid over both flames, and the foot sinks
        1 => {
            s.shut = 2.0 * ss(0.0, 0.25, x);
            s.feet[inn] = over(lerp(30.0, 12.0, ss(0.1, 0.9, x)), 0.6 * shiver);
            s.slit = (x > 0.72).then_some(-way);
            s.lid_tilt = 0.8 * shiver;
        }
        // too fast: on tiptoe, leaning far out over the key, both arms windmilling
        2 => {
            let a = dmath::TAU * 2.6 * x;
            s.tilt = (-22.0 + 4.0 * dmath::sin(2.0 * a)) * way;
            s.arms = [
                (-5.0 - 6.0 * dmath::cos(a), -8.0 * dmath::sin(a)),
                (5.0 + 6.0 * dmath::cos(a), 8.0 * dmath::sin(a)),
            ];
            s.feet[inn] = over(5.0, shiver);
            s.eyes = n.eyes(Flame::Wide, red);
            s.bend = -6.0;
            s.zig = 1.5;
            s.lid_tilt = 9.0 * dmath::sin(a);
        }
        // from as far away as it can it pokes the key with the handle of its own hammer; then it is so proud
        3 => {
            s.tilt = 11.0 * way;
            s.feet[1 - inn] = stands(if r.row == 0 { keys::G } else { keys::F });
            let hand = (-34.0 * way, 26.0);
            s.feet[inn] = if (0.05..holes::POKE + 0.5).contains(&x) {
                (hand, 50.0 * way)
            } else {
                stands(if r.row == 0 { keys::F } else { keys::DS })
            };
            if (0.05..holes::POKE + 0.5).contains(&x) {
                // it comes nearer, loses heart, comes nearer again: *tok*. And away with it
                let at = (red.0 - n.c.0, red.1 + 12.0 - n.c.1);
                let gap = match x {
                    x if x < 1.1 => lerp(34.0, 9.0, ss(0.4, 1.0, x)),
                    x if x < 1.4 => lerp(9.0, 24.0, ss(1.1, 1.25, x)),
                    x if x < holes::POKE + 0.2 => 24.0 * (1.0 - ss(1.45, holes::POKE, x)),
                    x => 50.0 * ss(holes::POKE + 0.2, holes::POKE + 0.5, x),
                };
                let (dx, dy) = (at.0 - hand.0, at.1 - hand.1);
                let long = (dx * dx + dy * dy).sqrt().max(1.0);
                let u = ss(0.05, 0.4, x) * (1.0 - gap / long).max(0.0);
                let shy = if x < holes::POKE { 1.2 * shiver } else { 0.0 };
                s.pole = Some((hand, (hand.0 + dx * u + shy, hand.1 + dy * u)));
            }
            if x > holes::POKE + 0.15 {
                // to you: it tips its lid like a hat
                let u = ss(holes::POKE + 0.15, holes::POKE + 0.4, x);
                s.tilt = lerp(11.0, 0.0, u) * way;
                s.eyes = [eye(Flame::Tall, 0.0, 0); 2];
                s.bend = 16.0;
                s.wide = 34.0;
                s.shut = 0.0;
                s.lid_lift = 12.0 * hill(holes::POKE + 0.3, holes::POKE + 0.9, x);
                s.lid_tilt = 14.0 * way * hill(holes::POKE + 0.3, holes::POKE + 0.9, x);
            }
            if x > holes::DIES - 0.1 {
                // it has heard that
                s.eyes = n.eyes(Flame::Pin, red);
                s.bend = 2.0;
                s.wide = 24.0;
                s.lid_tilt = shiver;
                s.tilt = 6.0 * way;
            }
        }
        // the run-up: it hangs in the air over the key, both feet pulled up, and paddles
        4 => {
            let a = dmath::TAU * 5.0 * x;
            s.tilt = (-6.0 + 5.0 * dmath::sin(a)) * way;
            for (i, f) in s.feet.iter_mut().enumerate() {
                let b = a + dmath::PI * i as f64;
                let side = if i == 0 { -1.0 } else { 1.0 };
                *f = (
                    (side * 13.0 + 9.0 * dmath::cos(b), 36.0 + 6.0 * dmath::sin(b)),
                    30.0 * dmath::cos(b),
                );
            }
            s.arms = [(-4.0, -5.0 * dmath::sin(a)), (4.0, 5.0 * dmath::sin(a))];
            s.eyes = [eye(Flame::Wide, 0.0, 0); 2];
            s.bend = -5.0;
            s.zig = 1.0;
        }
        // it stands on it as on a mine
        _ => {
            let sinks = 2.0 * ss(holes::CLICK - 0.1, holes::CLICK, x);
            s.feet[inn] = n.foot((red.0 - 2.0, red.1 + 6.0 + sinks), 8.0 * way, 0.0);
            s.feet[1 - inn] = stands(if r.row == 0 { keys::C } else { keys::B });
            s.tilt = 6.0 * way + shiver;
            if x < holes::CLICK {
                s.eyes = [eye(Flame::Tall, 0.0, 0); 2];
                s.bend = 13.0;
                s.wide = 32.0;
                s.lid_tilt = 0.0;
                s.shut = 0.0;
            } else {
                // it tries to get away, and the foot stays
                let pull = hill(2.4, 3.4, x) + hill(3.5, 4.7, x) * 1.5;
                s.tilt = (6.0 + 13.0 * pull) * way;
                s.eyes = if x < holes::CLICK + 0.7 {
                    [eye(Flame::Wide, 0.0, 0); 2]
                } else {
                    n.eyes(Flame::Pin, red)
                };
                let key = if pull > 0.3 { keys::D } else { keys::C };
                s.feet[1 - inn] = stands(if r.row == 0 { key } else { keys::B });
            }
        }
    }
    if left < 0.0 {
        s.eyes = n.eyes(Flame::Slit, n.foe);
    }
    s
}

/// In the air, on the way to the lane in front of the enemy: the flames look there.
fn leap(n: &Now<'_>, r: &Round) -> Look {
    let Some(l) = r.leap else { return rest(n) };
    let u = ((n.t - l.t0) / (l.t1 - l.t0).max(1e-6)).clamp(0.0, 1.0);
    let way = if n.v.0 < 0.0 { -1.0 } else { 1.0 };
    let mut s = Look {
        mouth: Mouth::Lip,
        bend: lerp(8.0, 2.0, u),
        zig: 2.0 * u,
        eyes: n.eyes(Flame::Slit, n.foe),
        tilt: 14.0 * way * (1.0 - 1.4 * u),
        lid_tilt: -8.0 * way * hill(0.0, 1.0, u),
        lid_lift: 5.0 * hill(0.0, 1.0, u),
        ..Look::default()
    };
    let tuck = 14.0 * hill(0.0, 1.0, u);
    for (i, f) in s.feet.iter_mut().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        *f = ((side * (13.0 + 0.5 * tuck), 47.0 - tuck), side * -18.0);
    }
    if r.how == holes::MINE {
        // the foot on the mine stays behind, and comes after it like rubber
        let red = red_at(n.cam);
        let back = ss(holes::LEG - 0.1, holes::LEG + 0.3, n.beats(r.hole.unwrap_or(r.end)));
        let i = inner(r.row);
        let (x, y) = (red.0 - 2.0 - n.c.0, red.1 - n.c.1);
        let far = s.feet[i];
        s.feet[i] = (lerp2((x, y), far.0, back), lerp(8.0, far.1, back));
    }
    s
}

/// The wrong key: the lid slams, both feet are down.
fn stamp(n: &Now<'_>, r: &Round) -> Look {
    let since = n.t - r.stamp;
    let key = r.stamped.unwrap_or(keys::E);
    let [a, b] = super::read::sour(key);
    let at = |key: i64, dx: f64| {
        let p = sole(n.cam, r.row, key);
        (p.0 + dx, p.1)
    };
    let (mut pa, mut pb) = (at(a, -5.0), at(b, 5.0));
    if pa.0 > pb.0 {
        std::mem::swap(&mut pa, &mut pb);
    }
    let shut = ss(-0.02, 0.05, since) * (1.0 - ss(0.3, 0.6, since));
    let bump = dmath::exp(-(since - 0.05).max(0.0) / 0.1);
    let mut s = Look {
        mouth: Mouth::Lip,
        shut: shut * 1.0,
        zig: 2.5 * (1.0 - ss(0.45, 0.6, since)),
        bend: 4.0,
        eyes: n.eyes(if since < 0.5 { Flame::Slit } else { Flame::Tall }, n.foe),
        lid_lift: 9.0 * hill(0.05, 0.22, since),
        tilt: 0.0,
        ..Look::default()
    };
    s.feet = [n.foot(pa, 14.0, 0.0), n.foot(pb, -14.0, 0.0)];
    s.arms = [(-4.0 * bump, 5.0 * bump), (4.0 * bump, 5.0 * bump)];
    if since > 0.6 {
        // has it hit?
        s.bend = 12.0;
        s.lid_tilt = 2.0 * wave(2.0 * n.x());
    }
    s
}

/// It is black and not afraid: it plays the A, longer every time.
fn dare(n: &Now<'_>, r: &Round) -> Look {
    let x = n.beats(r.end);
    let (inn, way) = (inner(r.row), out(r.row));
    let red = red_at(n.cam);
    let mut s = Look {
        mouth: Mouth::Lip,
        bend: 16.0,
        eyes: n.eyes(Flame::Tall, n.foe),
        ..Look::default()
    };
    s.feet[1 - inn] = n.foot(sole(n.cam, r.row, keys::C), -14.0 * way, 0.0);
    // up high, and down on the stump
    let y = if x < 0.0 {
        44.0 * ss(-0.4, -0.12, x) * (1.0 - ss(-0.12, 0.0, x))
    } else {
        0.0
    };
    s.feet[inn] = n.foot((red.0 - 2.0, red.1 + 12.0 - y), 14.0 * way, 0.0);
    s.tilt = (if x < 0.0 { -10.0 } else { 9.0 }) * way;
    s.lid_tilt = 6.0 * dmath::exp(-x.max(0.0) / 0.4) * wave(3.0 * x);
    s.lid_lift = if x > 0.0 { 8.0 * dmath::exp(-x / 0.5) } else { 0.0 };
    s
}

/// CHOPSTICKS: a foot on each of the two keys, a flame on each of the two tips.
fn chopsticks(n: &Now<'_>, i: usize) -> Look {
    let c = &n.d.sticks[i];
    let row = 1 - c.row;
    let taps = c.taps.partition_point(|a| *a <= n.t);
    let part = (taps / 6).min(3);
    let since = taps.checked_sub(1).map_or(9.0, |i| n.t - c.taps[i]);
    let to = c.taps.get(taps).copied();
    let mut s = Look {
        mouth: Mouth::Lip,
        bend: 12.0,
        ..Look::default()
    };
    let up = to.map_or(3.0, |q| 13.0 * hill(q - 0.42 * n.d.beat, q, n.t));
    let mut feet = sticks::FEET[part].map(|key| sole(n.cam, row, key));
    feet.sort_by(|a, b| a.0.total_cmp(&b.0));
    s.feet = [n.foot(feet[0], 12.0, up), n.foot(feet[1], -12.0, up)];
    // it waddles to the waltz: every third tap is the strong one
    let strong = taps % 3 == 1;
    let kick = dmath::exp(-since / 0.1);
    let side = if (taps / 3) % 2 == 0 { 1.0 } else { -1.0 };
    s.tilt = side * (3.0 + 4.0 * kick * f64::from(u8::from(strong)));
    s.lid_tilt = -side * 3.0;
    s.lid_lift = if strong { 5.0 * kick } else { 1.5 * kick };
    if let Some(tips) = sticks::tips(c, n.cam, n.t) {
        for (e, p) in s.eyes.iter_mut().zip(tips) {
            let (look, lean) = n.toward(p);
            *e = eye(Flame::Tall, 1.3 * lean, look);
        }
    }
    // it pulls up what hangs between them with all of itself, and stares when it slips through
    if c.grip.is_some_and(|g| n.t > g && n.t < g + 0.35) || c.clap.is_some_and(|(t, got)| got && n.t > t) {
        s.eyes = s.eyes.map(|e| eye(Flame::Slit, e.lean, e.look));
        s.bend = 17.0;
    }
    if c.slip.is_some_and(|t| n.t > t && n.t < t + 0.9) {
        s.eyes = n.eyes(Flame::Wide, n.foe);
        s.bend = -3.0;
    }
    if let Some((t, _)) = c.flick.filter(|f| n.t > f.0) {
        // and turns to you
        let u = ss(t + 0.3, t + 0.5, n.t);
        s.eyes = if u < 0.5 {
            n.eyes(Flame::Wide, n.foe)
        } else {
            [eye(Flame::Tall, 0.0, 0); 2]
        };
        s.bend = 17.0;
        s.lid_lift += 9.0 * hill(t + 0.4, t + 0.9, n.t);
    }
    s
}

/// Somebody sits on the red key, and nothing happens: it sees the key sink, looks at you, and shuts its lid.
fn waits(n: &Now<'_>) -> Look {
    let Some(r) = &n.d.right else { return rest(n) };
    let red = red_at(n.cam);
    let way = out(r.row);
    let shiver = if (60.0 * n.t).floor() as i64 % 2 == 0 {
        0.7
    } else {
        -0.7
    };
    let mut s = Look {
        mouth: Mouth::Lip,
        bend: 15.0,
        eyes: n.eyes(Flame::Wide, n.foe),
        tilt: 5.0 * way,
        ..Look::default()
    };
    let stands = |key: i64, deg: f64| n.foot(sole(n.cam, r.row, key), deg, 0.0);
    let pair = if r.row == 0 {
        [keys::F, keys::D]
    } else {
        [keys::C, keys::E]
    };
    s.feet = [stands(pair[0], 12.0), stands(pair[1], -12.0)];
    if r.sit.is_some_and(|t| n.t > t) || r.sinks[0].is_some() {
        s.eyes = n.eyes(Flame::Pin, red);
        s.bend = 3.0;
        s.wide = 24.0;
        s.lid_tilt = shiver;
    }
    if let Some(t) = r.sinks[0].filter(|t| n.t > t + 0.12) {
        // to you: did you see that?
        let _ = t;
        s.eyes = [eye(Flame::Wide, 0.0, 0); 2];
        s.bend = -4.0;
    }
    if let Some(t) = r.shut {
        s.shut = 2.0 * ss(t - 0.04, t + 0.08, n.t);
        s.lid_lift = 5.0 * hill(t + 0.06, t + 0.2, n.t);
        if n.t > t + 0.35 {
            s.slit = Some(((red.0 - n.c.0) / 60.0).clamp(-1.0, 1.0));
            s.lid_tilt = 1.4 * shiver;
            s.tilt = -5.0 * way + shiver;
        }
    }
    s
}

/// Nobody has come: it goes itself, with both feet.
fn jumps(n: &Now<'_>) -> Look {
    let Some((t0, t1)) = n.d.right.as_ref().and_then(|r| r.jump) else {
        return rest(n);
    };
    let u = ((n.t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
    let red = red_at(n.cam);
    let mut s = Look {
        mouth: Mouth::Lip,
        bend: 17.0,
        eyes: n.eyes(Flame::Slit, red),
        lid_lift: 9.0 * hill(0.0, 1.0, u),
        ..Look::default()
    };
    let tuck = 16.0 * hill(0.0, 1.0, u);
    s.feet = [((-9.0, 44.0 - tuck), 20.0), ((9.0, 44.0 - tuck), -20.0)];
    s
}

/// It has played the A. The lid comes up; its candles are out; one flame, and the other; and then it is not afraid any more.
fn black(n: &Now<'_>) -> Look {
    let Some((r, b)) = n.d.right.as_ref().and_then(|r| r.boom.map(|b| (r, b.0))) else {
        return rest(n);
    };
    let since = n.t - b;
    let mut s = rest(n);
    if since < 1.9 {
        let open = ss(boom::OPENS, boom::OPENS + 0.12, since);
        s.shut = 2.0 * (1.0 - open);
        s.lid_lift = 8.0 * hill(boom::OPENS + 0.05, boom::OPENS + 0.3, since);
        s.bend = 3.0;
        s.eyes = [
            if since < 0.95 {
                eye(Flame::Out, 0.0, 0)
            } else {
                eye(Flame::Wide, 0.0, 0)
            },
            if since < 1.2 {
                eye(Flame::Out, 0.0, 0)
            } else {
                eye(Flame::Wide, 0.0, 0)
            },
        ];
        if since > 1.3 {
            let red = red_at(n.cam);
            s.eyes = n.eyes(Flame::Wide, red);
            s.bend = 9.0;
        }
        return s;
    }
    // it is still alive, and there is more of the piece than anybody knew: it looks at every key that comes down
    let next = r.planks.iter().find(|p| p.t0 <= n.t && p.t1 > n.t - 0.06);
    s.bend = 17.0;
    s.wide = 39.0;
    if let Some(p) = next {
        let up = 9.0 * (1.0 - ((n.t - p.t0) / (p.t1 - p.t0).max(1e-6)).clamp(0.0, 1.0));
        s.eyes = n.eyes(Flame::Tall, px(n.cam, p.at, up));
        s.lid_lift += 6.0 * hill(p.t1 - 0.06, p.t1 + 0.12, n.t);
        s.tilt += 5.0 * wave(0.5 * n.x());
    }
    s
}

/// Dazed, its flames circle against each other; in somebody's hands its lid is shut and its feet dangle.
fn bound(n: &Now<'_>, s: &mut Look) {
    let is = n.d.poses.at(n.t).bound;
    let held = n.d.poses.held(n.t);
    let a = 9.0 * n.t;
    if held > 0.0 {
        let mut h = Look {
            shut: 1.0,
            mouth: s.mouth,
            bend: -3.0,
            ..s.clone()
        };
        for (i, f) in h.feet.iter_mut().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            *f = (
                (side * 11.0 + 3.0 * dmath::sin(a + side), 38.0),
                side * -8.0 + 14.0 * dmath::sin(a + side),
            );
        }
        *s = s.mix(&h, held);
    }
    if is > 0 {
        s.eyes = [
            eye(Flame::Tall, 4.0 * dmath::sin(a), dmath::cos(a).round() as i32),
            eye(Flame::Tall, -4.0 * dmath::sin(a), -dmath::cos(a).round() as i32),
        ];
        s.lid_tilt += 3.0 * dmath::sin(0.7 * a);
    }
}

/// What hits it: for a moment the flames lie flat, the keys of its grin dip in a wave, one foot leaves the floor.
fn blows(n: &Now<'_>, s: &mut Look) {
    let i = n.d.hits.partition_point(|h| h.t <= n.t);
    let Some(h) = i.checked_sub(1).map(|i| n.d.hits[i]) else {
        return;
    };
    let since = n.t - h.t;
    let lasts = if h.big { 0.42 } else { 0.2 };
    if since > lasts {
        return;
    }
    let at = px(n.cam, h.at, 0.6);
    let away = if n.c.0 >= at.0 { 1.0 } else { -1.0 };
    let k = (1.0 - since / lasts) * if h.big { 1.0 } else { 0.45 };
    s.tilt += 13.0 * k * away;
    s.lid_tilt += 11.0 * k * away;
    if s.shut < 1.5 {
        s.away = away;
        s.eyes = [eye(Flame::Flat, 0.0, 0); 2];
    }
    s.wave = Some(if away > 0.0 { since / lasts } else { 1.0 - since / lasts });
    if h.big {
        let f = usize::from(away > 0.0);
        s.feet[f].0.1 -= 12.0 * k;
        s.feet[f].0.0 += 6.0 * k * away;
    }
}

/// Its candles are its health; below a quarter of it, it burns low and hangs its lid.
fn health(n: &Now<'_>, s: &mut Look) {
    let hp = n.hp.clamp(0.0, 100.0);
    s.wax = if hp > 25.0 {
        3.0 + 9.0 * (hp - 25.0) / 75.0
    } else {
        1.5 + 1.5 * hp / 25.0
    };
    let low = hp < 25.0;
    let sooty = n.d.sooty(n.t);
    if low && !sooty {
        s.size = 0.68;
        s.lid_lift -= 5.0;
        s.lid_tilt += 4.0;
    }
    s.chip = low;
    s.soot = f64::from(u8::from(sooty));
    if sooty {
        s.gaps = [4, 8];
    }
}

/// The place of the ball's middle over the floor at `p` when it stands on its row (for whoever draws what it plays on).
#[allow(dead_code)]
pub(super) fn on_floor(cam: &Cam, row: usize, key: i64) -> P2 {
    px(cam, keys::place(A, row, keys::along(key), 0.62), THICK)
}
