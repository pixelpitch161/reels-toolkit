//! The notes of a Stage Dive's turn: the tune's bar ([`super::tune`]) on the moments the picture shows.
//!
//! - every step of the fighter has a short note, and the walk leads to the note on the big beat, where its hit lands;
//! - one or two light notes between the steps give the walk its rhythm, never before the first step;
//! - hits that build up to the big beat are notes of the tune too, struck harder than steps;
//! - a fighter that stands still plays a pickup into its hit;
//! - hits that play on after the big beat go down the chord from it: sixteenths four in a row at the most, and never
//!   more than the instrument can play; once the next fighter walks they keep to the beats;
//! - a turn that hits nobody ends in a short, softer answer.
//!
//! The last turns before the last knock-out take the same notes another way ([`cool`]): round the landing, by
//! semitones, from an octave under. They get no more notes and no higher ones.

use bf_sound::music::dive::{DiveTurn, Force};

use super::super::fight_map::Grade;
use super::super::idiom::{Idiom, Kit};
use super::super::writer::grinds;
use super::tune::{Bar, along};

/// How long a step's note is, sixteenths: half the beat to the next step, short enough to walk.
const SHORT: i64 = 2;

/// How long the note of a hit is held at the most, sixteenths.
const LONGEST: i64 = 8;

/// How near the big beat a moment is the big beat itself, sixteenths.
const NEAR: f64 = 0.3;

/// How many sixteenths come in a row at the most: after the big beat, and running up to it.
const ROW: (usize, usize) = (4, 6);

/// The quickest two notes of any instrument follow each other, seconds: quicker ones are heard as one.
const QUICKEST: f64 = 0.075;

/// What a note is there for, the lightest first: of two on one sixteenth the later in this list stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// A light note between two steps.
    Between,
    /// The end of a turn that hits nobody.
    Answer,
    /// Something the fighter has left on the stage hits somebody by itself.
    Boom,
    /// A step after the big beat.
    RunOn,
    /// A hit that plays on after the big beat.
    Follow,
    /// The way into the hit of a fighter that stands still.
    Pickup,
    /// A step.
    Step,
    /// A hit that builds up to the big beat.
    Lead,
    /// The big beat.
    Land,
}

/// A note of a turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The sixteenth of the song it is on.
    pub slot: i64,
    /// Where the moment it belongs to is, in sixteenths of the song, to the hair (`None`: the band's own place for
    /// its sixteenth, swing and all).
    pub at: Option<f64>,
    /// Its length, sixteenths.
    pub len: i64,
    pub midi: i32,
    pub role: Role,
    /// How hard its hit is.
    pub hit: Option<Grade>,
    /// The first and the last note of its turn.
    pub first: bool,
    pub last: bool,
}

/// A turn and what the composer knows about its place in the song.
pub struct Place<'a> {
    pub turn: &'a DiveTurn,
    /// Its bar of the tune, on its instrument ([`super::tune::fit`]).
    pub bar: Bar,
    /// The notes of the big beat's chord in the instrument's tune range, low to high.
    pub tones: &'a [i32],
    pub sheet: &'a Idiom,
    /// A sixteenth, seconds.
    pub s16: f64,
    /// The sixteenth the next fighter's first step is on.
    pub next: i64,
    /// Where the music or this fighter ends, in sixteenths of the song; its own last hit may land there.
    pub stop: f64,
    /// How many light notes it may put between its steps.
    pub light: usize,
    /// Which variation of the tune's bar this is.
    pub vary: usize,
}

/// A moment of the record on its sixteenth, counted from the big beat.
#[derive(Clone, Copy)]
struct Moment {
    slot: i64,
    at: f64,
    role: Role,
}

/// The fewest sixteenths from one note of `sheet`'s instrument to the next.
pub fn gap(sheet: &Idiom, s16: f64) -> i64 {
    ((sheet.fastest / s16 - 0.05).ceil() as i64).max(1)
}

/// The moments among `all` an instrument plays that needs `gap` sixteenths a note, `apart` of them to the hair: one a
/// sixteenth, the stronger role first, those on the beats before those on the eighths before the rest, and what lies
/// between two sixteenths last; the one where the music ends (`stop`) always stays.
fn thinned(all: Vec<Moment>, gap: i64, apart: f64, stop: f64) -> Vec<Moment> {
    let mut all = all;
    let weight = |m: &Moment| {
        let place = match m.slot.rem_euclid(4) {
            0 => 0,
            2 => 1,
            _ => 2,
        };
        let off = (m.at - m.slot as f64).abs() > 0.25;
        (!ends(m, stop), off, place, std::cmp::Reverse(m.role), m.slot)
    };
    all.sort_by(|a, b| weight(a).cmp(&weight(b)).then(a.at.total_cmp(&b.at)));
    let mut out: Vec<Moment> = Vec::new();
    for m in all {
        if out
            .iter()
            .all(|o| (o.slot - m.slot).abs() >= gap && (o.at - m.at).abs() >= apart)
        {
            out.push(m);
        }
    }
    out.sort_by_key(|m| m.slot);
    out
}

/// Whether moment `m` is where the music ends.
fn ends(m: &Moment, stop: f64) -> bool {
    (m.at - stop).abs() < NEAR
}

/// Leaves at most `most` moments in a row a sixteenth apart: of a longer row its `most` at the big beat's end stay, and
/// those of the rest that are on eighths (the one where the music ends always does).
fn calm(ms: &mut Vec<Moment>, most: usize, stop: f64) {
    let mut from = 0;
    let mut out: Vec<Moment> = Vec::new();
    while from < ms.len() {
        let mut to = from + 1;
        while to < ms.len() && ms[to].slot == ms[to - 1].slot + 1 {
            to += 1;
        }
        let row = &ms[from..to];
        let n = row.len();
        out.extend(row.iter().enumerate().filter_map(|(i, m)| {
            let by_the_beat = if m.slot < 0 { n - 1 - i } else { i };
            let stays = n <= most || by_the_beat < most || m.slot % 2 == 0 || ends(m, stop);
            stays.then_some(*m)
        }));
        from = to;
    }
    *ms = out;
}

/// The note of the tune's bar `rel` sixteenths from the landing (under 0): the walk's own on the beats, and on the way
/// from one to the next between them.
fn note_at(bar: &Bar, rel: i64) -> i32 {
    let i = (rel.div_euclid(4) + 3).clamp(0, 2) as usize;
    let a = bar.walk[i];
    let b = if i == 2 { bar.land } else { bar.walk[i + 1] };
    let part = rel.rem_euclid(4);
    if part == 0 || a == b {
        return a;
    }
    // the notes of the scale from one to the other
    let far = bar.scale.iter().filter(|&&m| a.min(b) < m && m < a.max(b)).count() as i64;
    let up = if b > a { 1 } else { -1 };
    if far > 0 {
        let n = ((far + 1) * part + 2) / 4;
        along(&bar.scale, a, up * n.clamp(1, far) as i32)
    } else if part >= 2 {
        // a step apart: over the next note first, to come to it from its other side
        along(&bar.scale, b, up)
    } else {
        a
    }
}

/// The turn's notes, in order.
pub fn write(p: &Place) -> Vec<Placed> {
    let turn = p.turn;
    let big = turn.bar as i64 * 16;
    let rel = |t: f64| t / p.s16 - big as f64;
    let gap = gap(p.sheet, p.s16);
    let apart = 0.95 * p.sheet.fastest.max(QUICKEST) / p.s16;
    // where the music, or its fighter, ends; the hit that ends it still sounds
    let out = turn.out.map_or(f64::INFINITY, rel);
    let stop = p.stop - big as f64;
    let alive = |x: f64| x <= stop + NEAR && x < out - NEAR;
    let moments = |ts: &[f64], role: Role| -> Vec<Moment> {
        ts.iter()
            .map(|&t| rel(t))
            .filter(|&x| alive(x))
            .map(|x| Moment {
                slot: x.round() as i64,
                at: x,
                role,
            })
            .collect()
    };
    let (mut before, mut after) = (moments(&turn.steps, Role::Step), moments(&turn.steps, Role::RunOn));
    before.extend(moments(&turn.hits, Role::Lead));
    after.extend(moments(&turn.hits, Role::Follow));
    before.retain(|m| m.at <= -apart && m.slot <= -gap);
    after.retain(|m| (m.at >= apart && m.slot >= gap || ends(m, stop)) && m.at > NEAR && m.slot < 16);
    let mut before = thinned(before, gap, apart, stop);
    calm(&mut before, ROW.1, stop);
    let lands = turn.force != Force::Nothing && alive(0.0);
    if lands {
        lead_in(&mut before, p, gap);
    }
    between(&mut before, p, gap, lands);
    let next = p.next - big;
    let mut after = thinned(after, gap, apart, stop);
    // (the note on the big beat is the row's first; a row that ran up to it leaves less room after it)
    let run = before
        .iter()
        .rev()
        .zip(1_i64..)
        .take_while(|(m, n)| m.slot == -n)
        .count();
    calm(&mut after, (ROW.0 - 1).min(ROW.1.saturating_sub(run)), stop);
    after.retain(|m| m.slot < next || m.slot % 4 == 0 || ends(m, stop));

    let mut notes: Vec<Placed> = Vec::new();
    let mut put = |m: &Moment, midi: i32, tied: bool| {
        notes.push(Placed {
            slot: big + m.slot,
            at: tied.then_some(big as f64 + m.at),
            len: SHORT,
            midi,
            role: m.role,
            hit: matches!(m.role, Role::Lead | Role::Follow).then_some(Grade::Plain),
            first: false,
            last: false,
        });
    };
    let walk = walk_pitches(&before, p, lands);
    for (m, midi) in before.iter().zip(walk) {
        put(m, midi, matches!(m.role, Role::Step | Role::Lead));
    }
    let land = Moment {
        slot: 0,
        at: 0.0,
        role: if lands { Role::Land } else { Role::Answer },
    };
    // the chord's notes under the landing, the nearest first (over it where it is the instrument's lowest)
    let mut under: Vec<i32> = p.tones.iter().rev().copied().filter(|&m| m < p.bar.land).collect();
    if under.is_empty() {
        under.extend(p.tones.iter().copied().find(|&m| m > p.bar.land));
    }
    let down = |n: usize| match n.checked_sub(1) {
        Some(i) if !under.is_empty() => under[i % under.len()],
        _ => p.bar.land,
    };
    if lands {
        put(&land, p.bar.land, true);
        let quick = after.windows(2).any(|w| w[1].slot - w[0].slot == 1);
        for (j, m) in after.iter().enumerate() {
            const WAVE: [usize; 8] = [1, 0, 1, 2, 1, 2, 3, 2];
            let midi = match m.role {
                // steps walk on down the scale
                Role::RunOn => along(&p.bar.scale, p.bar.land, -(j as i32 + 1)).max(p.sheet.tune.0),
                _ if quick => down(WAVE[(j + p.vary) % WAVE.len()]),
                _ => down([1, 2, 1, 2][(j + p.vary) % 4]),
            };
            put(m, midi, true);
        }
    } else if alive(0.0) {
        // a question nobody answers: the landing, short, and a note under it
        let falls = if p.vary.is_multiple_of(2) { 1 } else { 2 };
        put(&land, p.bar.land, true);
        let second = Moment {
            slot: gap.max(2),
            ..land
        };
        put(&second, down(falls), false);
    }
    if let Some(n) = notes.iter_mut().find(|n| n.role == Role::Land) {
        let hits = turn.hits.iter().any(|&t| rel(t).abs() < NEAR);
        n.hit = match turn.force {
            Force::Hard => Some(Grade::Heavy),
            Force::Strong => Some(Grade::Strong),
            Force::Plain if hits => Some(Grade::Plain),
            _ => None,
        };
    }
    lengths(&mut notes, p.next);
    if let Some(n) = notes.first_mut() {
        n.first = true;
    }
    if let Some(n) = notes.last_mut() {
        n.last = true;
    }
    notes
}

/// The way into the hit where no step or hit leads to it: a pickup on the last beat or so.
fn lead_in(before: &mut Vec<Moment>, p: &Place, gap: i64) {
    let last = before.last().map(|m| m.slot);
    if last.is_some_and(|s| s >= -5) {
        return;
    }
    const ALONE: [&[i64]; 4] = [&[-6, -4, -2], &[-4, -2], &[-4, -2, -1], &[-3, -2, -1]];
    const AFTER: [&[i64]; 2] = [&[-4, -2], &[-2]];
    // where the hit plays on in sixteenths, the pickup leaves them to it
    let big = p.turn.bar as f64 * 16.0;
    let quick = p.turn.hits.iter().any(|&t| (NEAR..3.5).contains(&(t / p.s16 - big)));
    let step = if quick { gap.max(2) } else { gap };
    let ways: Vec<&[i64]> = if last.is_none() { &ALONE[..] } else { &AFTER[..] }
        .iter()
        .copied()
        .filter(|w| w.windows(2).all(|x| x[1] - x[0] >= step) && w.last().is_some_and(|&s| -s >= step))
        .filter(|w| last.is_none_or(|s| w[0] - s >= gap))
        .collect();
    let way = if ways.is_empty() {
        vec![-(4.max(gap))]
    } else {
        ways[(p.turn.bar + p.vary) % ways.len()].to_vec()
    };
    before.extend(way.into_iter().map(|slot| Moment {
        slot,
        at: slot as f64,
        role: Role::Pickup,
    }));
}

/// The light notes between the steps, where the walk is one step a beat: the tune's own rhythm, the nearest to the
/// landing first, each leading straight on to a step or the landing.
fn between(before: &mut Vec<Moment>, p: &Place, gap: i64, lands: bool) {
    let steps: Vec<i64> = before.iter().map(|m| m.slot).collect();
    let Some(&first) = steps.first() else { return };
    let mut walk = steps.clone();
    if lands {
        walk.push(0);
    }
    if walk.windows(2).any(|w| w[1] - w[0] < 4) {
        return;
    }
    // the last turns put it right before the landing
    let own: Vec<i64> = if p.turn.cool && lands && gap == 1 && !p.bar.between.is_empty() {
        std::iter::once(-1)
            .chain(p.bar.between.iter().rev().copied().filter(|&s| s < -4))
            .collect()
    } else {
        p.bar.between.iter().rev().copied().collect()
    };
    let mut added: Vec<i64> = Vec::new();
    for s in own {
        let room = walk.iter().chain(&added).all(|&w| (w - s).abs() >= gap);
        let leads = walk.iter().any(|&w| (1..=3).contains(&(w - s)));
        if added.len() < p.light && s > first && room && leads {
            added.push(s);
        }
    }
    before.extend(added.into_iter().map(|slot| Moment {
        slot,
        at: slot as f64,
        role: Role::Between,
    }));
    before.sort_by_key(|m| m.slot);
}

/// The pitches of the notes that lead to the big beat.
fn walk_pitches(before: &[Moment], p: &Place, lands: bool) -> Vec<i32> {
    let (bar, (lo, hi)) = (&p.bar, p.sheet.tune);
    let n = before.len();
    // a run of sixteenths up to the landing goes along the scale to it
    let run = (1..=n)
        .take_while(|&k| before[n - k].slot == -(k as i64))
        .last()
        .filter(|&k| lands && k >= 3)
        .unwrap_or(0);
    let steps_up = |up: i32| (1..=run as i32).map(move |k| along(&bar.scale, bar.land, -up * k));
    let under = bar.walk[2] <= bar.land;
    let fits = |up: i32| steps_up(up).all(|m| (lo..=hi).contains(&m));
    let up = match (under, fits(1), fits(-1)) {
        (true, true, _) | (false, true, false) => 1,
        _ => -1,
    };
    // steps, or a pickup, that stand still on the tune's beats take its notes; the others lie between them
    let pickup: Vec<usize> = (0..n).filter(|&i| before[i].role == Role::Pickup).collect();
    before
        .iter()
        .enumerate()
        .map(|(i, m)| {
            if i >= n - run {
                return along(&bar.scale, bar.land, -up * (n - i) as i32);
            }
            // the walk twice as fast: its last notes
            if let Some(j) = pickup.iter().position(|&k| k == i) {
                return bar.walk[(3 + j).saturating_sub(pickup.len()).min(2)];
            }
            note_at(bar, m.slot)
        })
        .map(|m| m.clamp(lo, hi))
        .collect()
}

/// Every note's length: a step is short, a note between two steps joins them, a hit rings until the next note or the
/// next fighter's first step.
fn lengths(notes: &mut [Placed], next: i64) {
    for i in 0..notes.len() {
        let n = &notes[i];
        let room = match notes.get(i + 1) {
            Some(m) => m.slot - n.slot,
            None if next > n.slot => next - n.slot,
            None => 4,
        };
        let most = match n.role {
            Role::Land => LONGEST,
            Role::Lead => 3,
            Role::Follow | Role::Boom => 4,
            _ => SHORT,
        };
        notes[i].len = room.min(most).max(1);
    }
}

/// `bar` as the last turns before the last knock-out play it: the same landing and as many notes, in one of four ways
/// (`way`): round the landing, up or down to it by semitones, from an octave under, or with a slide from the semitone
/// over it.
pub fn cool(bar: &Bar, way: usize, sheet: &Idiom) -> Bar {
    let (lo, hi) = sheet.tune;
    let land = bar.land;
    let inside = |m: i32| (lo..=hi).contains(&m);
    let from_under = bar.walk[2] < land;
    let walk = match way % 4 {
        0 => [bar.walk[0], along(&bar.scale, land, 1), land - 1],
        1 => {
            let up = if from_under { -1 } else { 1 };
            [land + 3 * up, land + 2 * up, land + up]
        }
        2 => {
            // the lowest note of the landing's name the instrument has under it, else a fourth under
            let low = if inside(land - 12) {
                land - 12
            } else {
                along(&bar.scale, land, -3)
            };
            [low, low, land - 1]
        }
        _ => [bar.walk[0], bar.walk[1], land + 1],
    };
    let walk = std::array::from_fn(|i| if inside(walk[i]) { walk[i] } else { bar.walk[i] });
    Bar { walk, ..bar.clone() }
}

/// Moves the follow-ups in `notes` that grind with what `other` plays on their sixteenth to another note of the chord
/// `tones`.
pub fn clear(notes: &mut [Placed], tones: &[i32], other: &dyn Fn(i64) -> Option<i32>) {
    for n in notes
        .iter_mut()
        .filter(|n| matches!(n.role, Role::Follow | Role::RunOn | Role::Boom))
    {
        let heard: Vec<i32> = (n.slot..n.slot + n.len.min(2)).filter_map(other).collect();
        let rubs = |m: i32| heard.iter().any(|&h| grinds(m, h));
        if rubs(n.midi) {
            let near = tones.iter().copied().filter(|&m| !rubs(m));
            if let Some(m) = near.min_by_key(|&m| ((m - n.midi).abs(), m)) {
                n.midi = m;
            }
        }
    }
}

/// The piece of a drum kit `midi`, a note of the tune, is played on: the note's hit on the piece its backbeat has, the
/// others on its other pieces, the high ones on the notes over the landing `land` and the low ones on those under it.
/// `root` is where a drum tuned to the chord has its lowest piece.
pub fn piece(kit: &Kit, role: Role, midi: i32, land: i32, root: i32) -> i32 {
    if kit.tuned {
        return root + kit.back;
    }
    if matches!(role, Role::Land) || kit.fills.is_empty() {
        return kit.back;
    }
    let i = match midi - land {
        3.. => 0,
        1..=2 => 1,
        -2..=0 => 2,
        _ => 3,
    };
    kit.fills[i.min(kit.fills.len() - 1)]
}
