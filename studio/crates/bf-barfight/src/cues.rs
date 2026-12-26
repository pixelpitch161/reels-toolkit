//! When each thing of a turn happens, in beats from the one: the one list that the page and the music both read
//! ([`of_turn`]). A gesture that is seen and the note it is heard by, a thing that leaves and the figure that flies
//! with it, a bounce and its knock are one number here, so they cannot drift apart.
//!
//! A turn's beats count from its first blow as the strike engine's do: -4 is the aim (`a1`), -0.5 the last eighth
//! before the blow (`a4&`), 0 the one (`h1`), 3.5 the last eighth of the hit bar. A list holds, in order:
//!
//! - [`What::Gesture`]: what the wind-up does on its beats (a valve pressed, a hammer struck): the table's
//!   (`winds.rs`), a row for each of the 240 attacks, and for the endings of the ordinary ones that wind up another way;
//! - [`What::Leave`]: the thing leaves, once a turn. The table's too, and where it says nothing the flight's own time
//!   ([`flight::beats`]); never before `a2` (the shooter is seen first) and never after `a4&` (something is on its way
//!   in the breath before the blow);
//! - [`What::Bounce`] and [`What::Step`]: a bank shot meets the page's edge, a stepping one sets its foot down. Both
//!   lie on the sixteenth nearest to where one even speed from the leaving to the blow would put them, at the latest
//!   on the one before `a4&`: the page paces the way to meet them there;
//! - [`What::Strike`]: every moment something is struck, once however many balls it hits: the turn's own hits, its
//!   bites where only cover is hit, and what an earlier turn left on a ball, going off on the aim.
//!
//! [`Cue::force`] says how hard: 1 is a turn's first blow.

use crate::flight::{self, Path};
use crate::kit::{self, Flight, Trick};
use crate::record::{Match, Play, Turn};
use crate::shot::Trace;

mod winds;

/// The beats of the aim bar, counted from the one, by the names the plan calls them: `A1` its first beat, `A1N` the
/// eighth after it.
pub const A1: f64 = -4.0;
/// The eighth after the aim bar's first beat.
pub const A1N: f64 = -3.5;
/// The aim bar's second beat.
pub const A2: f64 = -3.0;
/// The eighth after its second beat.
pub const A2N: f64 = -2.5;
/// Its third beat.
pub const A3: f64 = -2.0;
/// The eighth after its third beat.
pub const A3N: f64 = -1.5;
/// Its fourth beat.
pub const A4: f64 = -1.0;
/// Its last eighth, the breath before the blow.
pub const A4N: f64 = -0.5;

/// The grid bounces and steps lie on: a sixteenth, in beats.
const SIXTEENTH: f64 = 0.25;
/// The last sixteenth before the breath: no bounce and no step later.
const LAST: f64 = A4N - SIXTEENTH;
/// How hard a gesture of the wind-up strikes.
const GESTURE: f64 = 0.4;
/// How hard the thing leaves.
const LEAVE: f64 = 0.6;
/// How hard it meets the page's edge.
const BOUNCE: f64 = 0.5;
/// How hard it sets a foot down.
const STEP: f64 = 0.4;
/// A shot's later blows beside its first: 2.5 dB less.
const AGAIN: f64 = 0.75;
/// A blow that only cover takes beside one on a ball: 3 dB less.
const COVER: f64 = 0.7;

/// What happens on a beat of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// The shooter does something: a gesture of its wind-up.
    Gesture,
    /// The thing leaves.
    Leave,
    /// It meets the page's edge on its way.
    Bounce,
    /// It sets a foot down on its way.
    Step,
    /// Something is struck.
    Strike,
}

/// One thing of a turn, on its beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// When, in beats from the one: -4 the aim, 0 the one.
    pub beat: f64,
    /// What happens.
    pub what: What,
    /// How hard, 0 to 1: a turn's first blow is 1.
    pub force: f64,
}

/// What the table says of one attack: the beats its wind-up's gestures strike on and when its thing leaves (`None`
/// where the flight's own time does).
struct Wind {
    gestures: &'static [f64],
    leaves: Option<f64>,
}

impl Wind {
    /// An attack whose thing leaves on the beat `leaves`.
    const fn from(gestures: &'static [f64], leaves: f64) -> Wind {
        Wind {
            gestures,
            leaves: Some(leaves),
        }
    }

    /// An attack whose thing leaves when its flight says ([`flight::beats`]).
    const fn by_path(gestures: &'static [f64]) -> Wind {
        Wind { gestures, leaves: None }
    }
}

/// One fighter's four attacks in the table: its ordinary one, then its LV2, LV3 and LOW special.
struct Row {
    fighter: &'static str,
    winds: [Wind; 4],
}

/// How many endings an ordinary attack has: it is another one every time.
const ENDINGS: usize = 3;

/// The table's entry for attack `attack` of `fighter` (0 its ordinary one, 1 to 3 its LV2, LV3 and LOW special), fired
/// the `nth` time ([`Match::nth`]).
fn wind(fighter: &str, attack: usize, nth: usize) -> Option<&'static Wind> {
    let again = (attack == 0)
        .then(|| (winds::AGAIN.iter()).find(|(who, ending, _)| *who == fighter && *ending == nth % ENDINGS))
        .flatten();
    if let Some((_, _, wind)) = again {
        return Some(wind);
    }
    let row = winds::WINDS.iter().find(|r| r.fighter == fighter)?;
    row.winds.get(attack)
}

/// When the thing of `fighter`'s attack `attack` (0 its ordinary one, 1 to 3 its LV2, LV3 and LOW special), fired the
/// `nth` time ([`Match::nth`]), leaves, in beats from the one, where it flies `flight`: the one number the page, the
/// camera and the music share. Between [`A2`] and [`A4N`].
pub fn leaves(fighter: &str, attack: usize, nth: usize, flight: Flight) -> f64 {
    let own = wind(fighter, attack, nth).and_then(|w| w.leaves);
    own.unwrap_or(-flight::beats(flight)).clamp(A2, A4N)
}

/// The beats the gestures of `fighter`'s wind-up for its attack `attack` (counted as in [`leaves`]) strike on, in
/// order; only its first beat for a fighter the table does not know.
pub fn gestures(fighter: &str, attack: usize, nth: usize) -> &'static [f64] {
    wind(fighter, attack, nth).map_or(&[A1], |w| w.gestures)
}

/// The attack a turn shows: whose it is, and which of its four (counted as in [`leaves`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    /// Whose attack it is: the shooter's fighter, or the enemy's where a special fires the enemy's last one back.
    pub fighter: &'static str,
    /// Which of its four: 0 its ordinary one, 1 to 3 its LV2, LV3 and LOW special.
    pub attack: usize,
    /// Whether the shooter copied it.
    pub copied: bool,
}

/// The attack the turn `k` (its index in [`Match::turns`]) of `m` shows; `None` where nothing is fired.
pub fn shown(m: &Match, k: usize) -> Option<Shown> {
    let turn = m.turns.get(k)?;
    let own = kit::kit(&m.names[turn.side.index()])?;
    let level = match &turn.play {
        Play::Shot => {
            return Some(Shown {
                fighter: own.fighter,
                attack: 0,
                copied: false,
            });
        }
        Play::Special { level, .. } => *level,
        Play::Lost | Play::Over => return None,
    };
    let at = own.specials.iter().position(|s| s.level == level)?;
    if own.specials[at].trick != Some(Trick::Copy) {
        return Some(Shown {
            fighter: own.fighter,
            attack: at + 1,
            copied: false,
        });
    }
    // it fires the enemy's last special
    let enemy = kit::kit(&m.names[turn.side.other().index()])?;
    let last = (m.turns[..k].iter().rev())
        .filter(|t| t.side != turn.side)
        .find_map(|t| match &t.play {
            Play::Special { level, .. } => Some(*level),
            _ => None,
        })?;
    let at = enemy.specials.iter().position(|s| s.level == last)?;
    Some(Shown {
        fighter: enemy.fighter,
        attack: at + 1,
        copied: true,
    })
}

/// Everything that happens in the turn `k` (its index in [`Match::turns`]) of `m`, in order (see the module's notes).
/// A turn that fires nothing has only what an earlier one left to go off.
pub fn of_turn(m: &Match, k: usize) -> Vec<Cue> {
    let Some(turn) = m.turns.get(k) else {
        return Vec::new();
    };
    let mut cues = Vec::new();
    if let Some(shown) = shown(m, k) {
        let own = kit::kit(shown.fighter).map_or(Flight::Straight, |k| k.attack.flight);
        let trace = turn.traces.first();
        let flight = trace.map_or(own, |t| t.flight);
        let nth = m.nth(k);
        let leaves = leaves(shown.fighter, shown.attack, nth, flight);
        cues.extend(gestures(shown.fighter, shown.attack, nth).iter().map(|&beat| Cue {
            beat,
            what: What::Gesture,
            force: GESTURE,
        }));
        cues.push(Cue {
            beat: leaves,
            what: What::Leave,
            force: LEAVE,
        });
        cues.extend(on_the_way(flight, trace, leaves));
    }
    cues.extend(strikes(turn, m.clock.bar / 4.0));
    cues.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    cues
}

/// The bounces or steps of a shot that flies `flight` along `trace` and leaves on the beat `leaves`.
fn on_the_way(flight: Flight, trace: Option<&Trace>, leaves: f64) -> Vec<Cue> {
    let (what, force) = match flight {
        Flight::Bank => (What::Bounce, BOUNCE),
        Flight::Steps => (What::Step, STEP),
        _ => return Vec::new(),
    };
    // where on the way to the first contact they lie; a match kept without its paths has them where they mostly are
    let shares = match trace.filter(|t| t.path.pts.len() > 1) {
        Some(t) => corners(flight, &t.path, t.contacts.first().map_or(1.0, |c| c.0)),
        None if flight == Flight::Bank => vec![0.5],
        None => vec![1.0 / 3.0, 2.0 / 3.0],
    };
    let mut beats: Vec<f64> = shares
        .into_iter()
        .map(|share| ((leaves * (1.0 - share)) / SIXTEENTH).round() * SIXTEENTH)
        .map(|beat| beat.min(LAST))
        .filter(|&beat| beat > leaves)
        .collect();
    beats.dedup();
    beats.into_iter().map(|beat| Cue { beat, what, force }).collect()
}

/// Where the corners of `path` lie that a shot flying `flight` bounces or steps on, as shares of its way to its first
/// contact, which lies `first` of the path along it: a bank's point on the edge, and the end of each move across of
/// the steps.
fn corners(flight: Flight, path: &Path, first: f64) -> Vec<f64> {
    let pieces: Vec<([f64; 2], f64)> = (path.pts.windows(2))
        .map(|w| {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            (d, (d[0] * d[0] + d[1] * d[1]).sqrt())
        })
        .collect();
    let to_first = first * pieces.iter().map(|p| p.1).sum::<f64>();
    if to_first <= 0.0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut along = 0.0;
    // the way of the last piece that showed one: down the page or up it for a bank, across or not for the steps
    let mut before: Option<bool> = None;
    for (d, long) in pieces {
        let now = match flight {
            Flight::Bank => (d[1].abs() > EVEN * long).then_some(d[1] > 0.0),
            _ if d[1].abs() < EVEN * long => Some(true),
            _ => (d[0].abs() < EVEN * long).then_some(false),
        };
        if let (Some(was), Some(is)) = (before, now)
            && was != is
            && (flight == Flight::Bank || was)
            && along < to_first
        {
            out.push(along / to_first);
        }
        before = now.or(before);
        along += long;
    }
    out
}

/// How far a piece of a path may lean and still count as level or upright: this share of its length.
const EVEN: f64 = 0.02;

/// Every moment something is struck in `turn`, its beat `beat` seconds long.
fn strikes(turn: &Turn, beat: f64) -> Vec<Cue> {
    let on = |t: f64| (t - turn.t_one) / beat;
    let mut out: Vec<Cue> = Vec::new();
    let mut strike = |at: f64, force: f64| match out.iter_mut().find(|c| (c.beat - at).abs() < 1e-6) {
        Some(c) => c.force = c.force.max(force),
        None => out.push(Cue {
            beat: at,
            what: What::Strike,
            force,
        }),
    };
    for h in &turn.hits {
        // what an earlier turn left goes off with a full blow
        let first = h.from_turn != turn.n || h.t <= turn.t_one + 1e-9;
        strike(on(h.t), if first { 1.0 } else { AGAIN });
    }
    // (what a shot tears in passing is no blow)
    for b in turn.bites.iter().filter(|b| !b.on_way) {
        let first = if b.t <= turn.t_one + 1e-9 { 1.0 } else { AGAIN };
        strike(on(b.t), COVER * first);
    }
    out
}

#[cfg(test)]
mod tests;
