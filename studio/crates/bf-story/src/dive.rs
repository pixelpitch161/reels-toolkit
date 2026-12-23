//! Stage Dive's story and verdict: a recorded match ([`bf_stagedive::record::Match`]) read the way [`crate::story`]
//! reads a boxing fight, judged against Stage Dive's beat sheet (design section 8.4), and each side's win shares for
//! Balance.
//!
//! The beat sheet keeps a match when its K.O. dive lands in the window (DF1), every fighter was the mover before it
//! went out (FT3), each side fired its LV2 and its LV3 (FT5), and, with two sides but not a one on one, it is close
//! or a stomp (LC4). The lead is the side with more fighters on the stage; a tie keeps the last leader. The score
//! has no close-finish term, so stomps rank as fairly as close fights.

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::atomic::AtomicBool;

use bf_core::py::round_nd;
use bf_core::rng::Generator;
use bf_core::turns::KO_WINDOW;
use bf_stagedive::kit::{Level, kit};
use bf_stagedive::lineup::{Formation, Kind, dice, formation, place_extra};
use bf_stagedive::play::{Setup, run};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Out, Turn, TurnPlay};
use bf_stagedive::stage::{Stage, size_for};
use bf_stagedive::world::{MoveEnd, Moved};

use crate::bar::TurnMark;
use crate::score::{Verdict, past_from};
use crate::search::{Candidate, End, Halt, run_seeds};
use crate::stats::NO_KO_T;
use crate::story::Story;

/// Stage Dive's beat sheet: the hard windows a match must meet to fit.
#[derive(Clone, Debug, PartialEq)]
pub struct DiveSheet {
    /// The K.O. dive must land in this window, in seconds on the video clock (49 to 53).
    pub t_ko: (f64, f64),
    /// Whether a match of two sides (not a one on one) must be close or a stomp (LC4).
    pub lead_rule: bool,
}

impl DiveSheet {
    /// The series sheet: the K.O. between 0:49 and 0:53, with the lead rule.
    pub fn new() -> DiveSheet {
        DiveSheet {
            t_ko: KO_WINDOW,
            lead_rule: true,
        }
    }
}

impl Default for DiveSheet {
    /// [`DiveSheet::new`].
    fn default() -> DiveSheet {
        DiveSheet::new()
    }
}

/// The fighters that went off, in time order: turn by turn, each turn's by landing time (a sticky pop at the
/// turn's start comes first).
fn outs_in_order(m: &Match) -> Vec<&Out> {
    let mut all = Vec::new();
    for t in &m.turns {
        let mut outs: Vec<&Out> = t.outs.iter().collect();
        outs.sort_by(|a, b| a.t.total_cmp(&b.t));
        all.extend(outs);
    }
    all
}

/// How many fighters each side started with.
fn start_counts(m: &Match) -> Vec<i32> {
    let sides = m.fighters.iter().map(|f| usize::from(f.side) + 1).max().unwrap_or(0);
    let mut counts = vec![0; sides];
    for f in &m.fighters {
        counts[usize::from(f.side)] += 1;
    }
    counts
}

/// The leading side of two: the one with more, a tie keeping `last`.
fn leader_of(a: i32, b: i32, last: Option<u8>) -> Option<u8> {
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => Some(0),
        std::cmp::Ordering::Less => Some(1),
        std::cmp::Ordering::Equal => last,
    }
}

/// The lead of two sides by heads on the stage: the ribbon `(t, side 0 - side 1)` after each out, how often the lead
/// changed hands and when.
fn head_lead(m: &Match) -> (Vec<(f64, f64)>, u32, Vec<f64>) {
    let mut count = start_counts(m);
    count.resize(2, 0);
    let mut leader = leader_of(count[0], count[1], None);
    let (mut ribbon, mut changes, mut times) = (Vec::new(), 0, Vec::new());
    for o in outs_in_order(m) {
        count[usize::from(m.fighters[o.who].side)] -= 1;
        ribbon.push((o.t, f64::from(count[0] - count[1])));
        let new = leader_of(count[0], count[1], leader);
        if leader.is_some() && new != leader {
            changes += 1;
            times.push(o.t);
        }
        leader = new;
    }
    (ribbon, changes, times)
}

/// A one on one's lead by round score: the ribbon `(t, rounds of side 0 - rounds of side 1)` at each round's last
/// dive, how often the lead changed hands and when.
fn round_lead(m: &Match) -> (Vec<(f64, f64)>, u32, Vec<f64>) {
    let mut wins = [0i32; 2];
    let mut leader = None;
    let (mut ribbon, mut changes, mut times) = (Vec::new(), 0, Vec::new());
    for (i, &w) in m.rounds.iter().enumerate() {
        let round = u8::try_from(i + 1).unwrap_or(u8::MAX);
        let end = m
            .turns
            .iter()
            .filter(|t| t.round == round && !matches!(t.play, TurnPlay::RoundCard { .. }))
            .flat_map(|t| &t.outs)
            .map(|o| o.t)
            .max_by(f64::total_cmp);
        let Some(t) = end else { continue };
        wins[usize::from(w).min(1)] += 1;
        ribbon.push((t, f64::from(wins[0] - wins[1])));
        let new = leader_of(wins[0], wins[1], leader);
        if leader.is_some() && new != leader {
            changes += 1;
            times.push(t);
        }
        leader = new;
    }
    (ribbon, changes, times)
}

/// The story of a match: who won and when, the lead (none in a Free For All; a one on one's by round score), each
/// special's first use, the LOWs fired, the winners left on the stage and the longest stretch without a dive.
///
/// Stage Dive's own readings of boxing's fields: `winner` is the winning side; `winner_hp` the winners left on the
/// stage (0 without a winner); `firsts` and `caps` are both every special's first use by its side, `(t_one of its
/// turn, side, name)` (Stage Dive shows no captions); `lows` the LOW names fired, sorted; `max_gap` the longest time
/// without a dive, from the first turn's start (99 when nobody went off); `turns` a mark for each turn played
/// ([`turn_marks`]).
pub fn dive_story(m: &Match) -> Story {
    let (lead, lead_changes, lc_t) = match m.kind {
        Kind::FreeForAll => (Vec::new(), 0, Vec::new()),
        Kind::Duel => round_lead(m),
        Kind::Squads | Kind::Pairs => head_lead(m),
    };
    let mut seen = BTreeSet::new();
    let mut firsts = Vec::new();
    let mut lows = BTreeSet::new();
    for t in &m.turns {
        if let TurnPlay::Special { level, name, .. } = &t.play {
            if seen.insert((t.side, name.clone())) {
                firsts.push((t.t_one, usize::from(t.side), name.clone()));
            }
            if *level == Level::Low {
                lows.insert(name.clone());
            }
        }
    }
    let winner_hp = m
        .winner
        .and_then(|w| m.turns.last().and_then(|t| t.on_stage.get(usize::from(w))))
        .map_or(0.0, |&c| f64::from(c));
    let mut max_gap: Option<f64> = None;
    let mut a = m.clock.t_aim(1);
    for o in outs_in_order(m) {
        let g = o.t - a;
        max_gap = Some(max_gap.map_or(g, |x| x.max(g)));
        a = o.t;
    }
    Story {
        seed: m.seed,
        winner: m.winner.map(usize::from),
        t_ko: m.t_ko,
        lead_changes,
        lc_t,
        winner_hp,
        caps: firsts.clone(),
        firsts,
        max_gap: max_gap.unwrap_or(NO_KO_T),
        lows: lows.into_iter().collect(),
        lead,
        turns: turn_marks(m),
        dive: Some(dive_facts(m)),
    }
}

/// What a Stage Dive's own story tags, result words, highlights and turn strip read (design 8.5), from its match.
#[derive(Clone, Debug, PartialEq)]
pub struct DiveFacts {
    /// The kind of match.
    pub kind: Kind,
    /// Each side's name as the result words say it: its instrument ("TRUMPET", or "FLUTES" for a squad), or a mixed
    /// pair's two joined as the captions join them ("FLUTE + CLARINET", ruling 78); in a Free For All each fighter is
    /// a side.
    pub sides: Vec<String>,
    /// Each side's first fighter's roster key, by side: what the app colours the side's turns by (a Free For All's
    /// every fighter, a pair's named one).
    pub keys: Vec<String>,
    /// How many fighters each side started with, by side.
    pub heads: Vec<u8>,
    /// How many each side has on the stage at the end, by side.
    pub left: Vec<u8>,
    /// A one on one's round winners in order (empty for the other kinds).
    pub rounds: Vec<u8>,
    /// The turn (its number, from 1) the K.O. dive landed in; `None` without a K.O.
    pub ko_turn: Option<u32>,
    /// A bar's length in seconds: a turn is two bars, turn `n` from `(2n - 1)` bars to `(2n + 1)`.
    pub bar: f64,
    /// When each dive landed, in time order.
    pub dives: Vec<f64>,
    /// How many times one push sent two fighters or more off together ([`double_dives`]).
    pub double_dives: u32,
    /// How many fighters were sent off by their own side (a teammate's push, or a teammate's guard bouncing them).
    pub friendly_outs: u32,
    /// How many turns a fighter that an enemy turn moved onto an edge square was its side's next mover and put
    /// someone out ([`hanging_on`]).
    pub hanging_on: u32,
}

impl DiveFacts {
    /// How many fighters side `side` started with (0 for a side the facts do not have).
    pub fn heads_of(&self, side: usize) -> u8 {
        self.heads.get(side).copied().unwrap_or(0)
    }

    /// How many fighters side `side` has on the stage at the end (0 for a side the facts do not have).
    pub fn left_of(&self, side: usize) -> u8 {
        self.left.get(side).copied().unwrap_or(0)
    }
}

/// A Stage Dive's own facts ([`DiveFacts`]) of the match `m`.
pub fn dive_facts(m: &Match) -> DiveFacts {
    let heads: Vec<u8> = start_counts(m)
        .into_iter()
        .map(|c| u8::try_from(c).unwrap_or(u8::MAX))
        .collect();
    let left = m.turns.last().map_or_else(|| heads.clone(), |t| t.on_stage.clone());
    let outs = outs_in_order(m);
    DiveFacts {
        kind: m.kind,
        sides: (0..heads.len()).map(|s| side_name(m, s as u8, " + ")).collect(),
        keys: (0..heads.len())
            .map(|s| {
                (m.fighters.iter().find(|f| usize::from(f.side) == s)).map_or_else(String::new, |f| f.name.clone())
            })
            .collect(),
        heads,
        left,
        rounds: m.rounds.clone(),
        ko_turn: m.ko_turn,
        bar: m.clock.bar,
        dives: outs.iter().map(|o| o.t).collect(),
        double_dives: double_dives(m),
        friendly_outs: outs.iter().filter(|o| o.friendly).count() as u32,
        hanging_on: hanging_on(m),
    }
}

/// Hanging on (design 8.5, ruling 77): how many turns were played by a fighter that the last turn of an enemy side,
/// in the same round, moved onto an edge square (pushed, pulled, thrown, swapped or popped there in that turn, not
/// already standing on an edge before it) and left on the stage, its side's next turn played, that put someone out
/// with its own play (a sticky popping at the turn's start is an earlier play's).
fn hanging_on(m: &Match) -> u32 {
    let side = |f: usize| m.fighters[f].side;
    let stage = Stage { n: m.stage };
    let mut turns = BTreeSet::new();
    for (k, t) in m.turns.iter().enumerate() {
        if t.mover.is_none() {
            continue;
        }
        let was_teetering = |f: usize| match k.checked_sub(1) {
            Some(p) => m.turns[p].teetering.contains(&f),
            None => stage.is_edge(m.fighters[f].start),
        };
        let moved_onto = |f: usize| !was_teetering(f) && moved_in(t, f);
        for &f in t.teetering.iter().filter(|&&f| side(f) != t.side && moved_onto(f)) {
            let next = m.turns[k + 1..]
                .iter()
                .position(|u| u.side == side(f) && u.mover.is_some())
                .map(|j| k + 1 + j);
            let Some(j) = next else { continue };
            let u = &m.turns[j];
            let puts_out = u.outs.iter().any(|o| o.by == Some(f) && o.who != f && o.t > u.t_start);
            if u.round == t.round && u.mover == Some(f) && puts_out {
                turns.insert(j);
            }
        }
    }
    turns.len() as u32
}

/// Whether the turn `t` moved fighter `f` to another square: a push, pull or throw, a swap, a rewind or a sticky's
/// pop at its start.
fn moved_in(t: &Turn, f: usize) -> bool {
    let crossed = |mv: &Moved| mv.who == f && mv.path.len() > 1;
    (t.pops.iter().chain(&t.events)).any(|e| match &e.what {
        What::Moved(mv) | What::Thrown(mv) => crossed(mv),
        What::Rewound(mvs) => mvs.iter().any(crossed),
        What::Swapped { a, b } => *a == f || *b == f,
        _ => false,
    })
}

/// Which of the match's dives was the K.O.: `(turn index, out index)`, the K.O. turn's dive at the K.O. time of a
/// fighter not on the winning side.
fn ko_out(m: &Match) -> Option<(usize, usize)> {
    let (w, n, t_ko) = (m.winner?, m.ko_turn?, m.t_ko?);
    let k = m.turns.iter().position(|t| t.n == n)?;
    let o = m.turns[k]
        .outs
        .iter()
        .position(|o| o.t == t_ko && m.fighters[o.who].side != w)?;
    Some((k, o))
}

/// Whether the turn has a mark: a turn with a mover, or a round card.
fn marked(t: &Turn) -> bool {
    t.mover.is_some() || matches!(t.play, TurnPlay::RoundCard { .. })
}

/// The turn (an index) of the play that made the turn `k`'s pops at its start: the stickies of a side pop at the
/// start of its next turn, so its last turn with a mover before stuck them.
fn sticky_turn(m: &Match, k: usize) -> Option<usize> {
    let side = m.turns[k].side;
    (0..k)
        .rev()
        .find(|&j| m.turns[j].side == side && m.turns[j].mover.is_some())
}

/// The turn (an index) of the play that sent off the dive `o` of the turn `k`: a sticky's pop (at the turn's start)
/// its sticky's turn, a square giving way the turn that cracked it, any other the turn `k`; one whose turn has no
/// mover goes to the last turn with a mover before it.
fn cause_of(m: &Match, k: usize, o: &Out) -> Option<usize> {
    let t = &m.turns[k];
    let cracked =
        |j: usize| (m.turns[j].events.iter()).any(|e| matches!(&e.what, What::Cracked(sqs) if sqs.contains(&o.over)));
    let cause = if o.by.is_some() && o.t == t.t_start {
        sticky_turn(m, k)
    } else if o.by.is_none() && t.falls.iter().any(|&(_, sq)| sq == o.over) {
        (0..=k).rev().find(|&j| cracked(j))
    } else {
        None
    };
    cause.or_else(|| (0..=k).rev().find(|&j| m.turns[j].mover.is_some()))
}

/// How many squares a move took a fighter: the squares it crossed on the stage, and one more for going off.
fn squares_moved(mv: &Moved) -> f64 {
    let off = matches!(mv.end, MoveEnd::Out { .. });
    (mv.path.len().saturating_sub(1) + usize::from(off)) as f64
}

/// A mark for each turn played, in order (design 8.4, ruling 45): Bar Fight's [`TurnMark`] read for Stage Dive.
///
/// - `t` is the turn's one, its push's landing; `side` the mover's side (a Free For All's fighter's own side, as
///   the match numbers them); `ball` the mover's place in its side, from 0.
/// - `damage` is the squares the play moved fighters other than the mover, in all, going off counting one;
///   `friendly` the part of it that moved the mover's own side. A match played unrecorded keeps no paths, so its
///   damage counts only the squares off.
/// - `pops` are the fighters the play put out, its own side's (the mover's included) counted again in `own_pops`;
///   `ko` whether one of them was the K.O.; `special` the special fired, its level (2 or 3, 0 for a LOW) and its
///   name.
/// - A round card is a mark with `lost` set and nothing else. A turn with no mover (`TurnPlay::Over`: the stickies
///   at its start ended the round or the match, or its side had nobody left) has no mark.
/// - As in Bar Fight, what a play did counts in its own turn: a sticky's pop, and its dive, in the turn that stuck it
///   (its side's last turn with a mover before the pop), a square giving way in the turn that cracked it.
/// - `cover_only` and `through_hole` are false: Stage Dive has neither.
pub fn turn_marks(m: &Match) -> Vec<TurnMark> {
    let mut at: Vec<Option<usize>> = vec![None; m.turns.len()];
    let mut marks = Vec::new();
    for (k, t) in m.turns.iter().enumerate() {
        if !marked(t) {
            continue;
        }
        let ball = t.mover.map_or(0, |f| {
            let side = m.fighters[f].side;
            (0..f).filter(|&g| m.fighters[g].side == side).count() as u8
        });
        let special = match &t.play {
            TurnPlay::Special { level, name, .. } => {
                let shown = match level {
                    Level::Lv2 => 2,
                    Level::Lv3 => 3,
                    Level::Low => 0,
                };
                Some((shown, name.clone()))
            }
            _ => None,
        };
        at[k] = Some(marks.len());
        marks.push(TurnMark {
            t: t.t_one,
            side: t.side,
            ball,
            damage: 0.0,
            friendly: 0.0,
            pops: 0,
            own_pops: 0,
            special,
            ko: false,
            cover_only: false,
            through_hole: false,
            lost: matches!(t.play, TurnPlay::RoundCard { .. }),
        });
    }
    // the squares each play moved fighters: its own events, and its stickies' pops
    for (k, t) in m.turns.iter().enumerate() {
        let plays = [(t.mover.map(|_| k), &t.events), (sticky_turn(m, k), &t.pops)];
        for (j, events) in plays {
            let Some((j, mark)) = j.and_then(|j| Some((j, at[j]?))) else {
                continue;
            };
            let Some(mover) = m.turns[j].mover else { continue };
            for e in events {
                let moved = match &e.what {
                    What::Moved(mv) | What::Thrown(mv) => vec![mv],
                    What::Rewound(all) => all.iter().collect(),
                    _ => continue,
                };
                for mv in moved.into_iter().filter(|mv| mv.who != mover) {
                    let squares = squares_moved(mv);
                    marks[mark].damage += squares;
                    if m.fighters[mv.who].side == m.fighters[mover].side {
                        marks[mark].friendly += squares;
                    }
                }
            }
        }
    }
    let ko = ko_out(m);
    for (k, t) in m.turns.iter().enumerate() {
        for (i, o) in t.outs.iter().enumerate() {
            let Some(mark) = cause_of(m, k, o).and_then(|j| at[j]) else {
                continue;
            };
            let mark = &mut marks[mark];
            mark.pops = mark.pops.saturating_add(1);
            if m.fighters[o.who].side == mark.side {
                mark.own_pops = mark.own_pops.saturating_add(1);
            }
            mark.ko |= ko == Some((k, i));
        }
    }
    marks
}

/// A fighter's name as the misses say it: its table name in capitals ("FRENCH HORN").
fn shown(name: &str) -> String {
    kit(name).map_or_else(|| name.to_string(), |k| k.shown.to_uppercase())
}

/// One of an instrument: "a FLUTE", "an OBOE", "a EUPHONIUM" and "a UKULELE" (said "you").
fn a_or_an(word: &str) -> String {
    let vowel = word.starts_with(['A', 'E', 'I', 'O']) && !word.starts_with("EU");
    format!("{} {word}", if vowel { "an" } else { "a" })
}

/// More than one of an instrument: "FLUTES", "BASS SAXES", "OCTOBASSES"; "BAGPIPES", "DRUMS", "TIMPANI" stay.
fn plural(word: &str) -> String {
    if word.ends_with("SS") || word.ends_with('X') {
        format!("{word}ES")
    } else if word.ends_with('S') || word.ends_with('I') {
        word.to_string()
    } else {
        format!("{word}S")
    }
}

/// A side's name: its instrument ("FLUTE", or "FLUTES" for a squad), or a mixed pair's two joined by `join` (the
/// misses' " AND ": "FLUTE AND CLARINET").
fn side_name(m: &Match, side: u8, join: &str) -> String {
    let mut names: Vec<String> = Vec::new();
    let mut heads = 0;
    for f in m.fighters.iter().filter(|f| f.side == side) {
        heads += 1;
        let name = shown(&f.name);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    match names.as_slice() {
        [one] if heads > 1 => plural(one),
        _ => names.join(join),
    }
}

/// FT3: every fighter was the mover at least once, and before it went out (a one on one: over the whole match).
/// One miss per failing fighter, the same words said once.
fn ft3_misses(m: &Match) -> Vec<String> {
    let duel = m.kind == Kind::Duel;
    let mut misses = Vec::new();
    for (f, info) in m.fighters.iter().enumerate() {
        let moved = m.turns.iter().position(|t| t.mover == Some(f));
        let out = m.turns.iter().position(|t| t.outs.iter().any(|o| o.who == f));
        let words = match (moved, out) {
            (None, _) => Some(format!("{} never pushed", a_or_an(&shown(&info.name)))),
            (Some(mv), Some(o)) if !duel && mv > o => {
                Some(format!("{} went out before it pushed", a_or_an(&shown(&info.name))))
            }
            _ => None,
        };
        if let Some(words) = words.filter(|w| !misses.contains(w)) {
            misses.push(words);
        }
    }
    misses
}

/// FT5: each side fired its LV2 and its LV3 (a one on one each fighter, mixed pairs by either fighter); in a Free
/// For All each level fired at least once by anyone. One miss per level not fired.
fn ft5_misses(m: &Match) -> Vec<String> {
    let ffa = m.kind == Kind::FreeForAll;
    let sides: u8 = if ffa { 1 } else { 2 };
    let mut fired = vec![[false; 2]; usize::from(sides)];
    for t in &m.turns {
        if let TurnPlay::Special { level, .. } = &t.play {
            let s = if ffa { 0 } else { usize::from(t.side).min(1) };
            match level {
                Level::Lv2 => fired[s][0] = true,
                Level::Lv3 => fired[s][1] = true,
                Level::Low => {}
            }
        }
    }
    let mut misses = Vec::new();
    for s in 0..sides {
        for (i, level) in ["LV2", "LV3"].into_iter().enumerate() {
            if !fired[usize::from(s)][i] {
                misses.push(if ffa {
                    format!("nobody fired {level}")
                } else {
                    format!("{} never fired {level}", side_name(m, s, " AND "))
                });
            }
        }
    }
    misses
}

/// LC4 for two sides but a one on one: close (a lead change, or the winners end with one left) or a stomp (the
/// winners keep everyone). The miss, if any.
fn lc4_miss(m: &Match, st: &Story) -> Option<String> {
    let Some(w) = m.winner else {
        return Some("neither close nor a stomp (no winner)".to_string());
    };
    let start = start_counts(m).get(usize::from(w)).copied().unwrap_or(0);
    let left = m
        .turns
        .last()
        .and_then(|t| t.on_stage.get(usize::from(w)))
        .map_or(0, |&c| i32::from(c));
    if st.lead_changes > 0 || left == 1 || left == start {
        return None;
    }
    Some(format!(
        "neither close nor a stomp (winners kept {left} of {start}, no lead change)"
    ))
}

/// How many times one push sent two or more fighters off together (the dives of one push land at the same time).
fn double_dives(m: &Match) -> u32 {
    let mut doubles = 0;
    for t in &m.turns {
        let mut times: Vec<f64> = t.outs.iter().filter(|o| o.by.is_some()).map(|o| o.t).collect();
        times.sort_by(f64::total_cmp);
        let mut i = 0;
        while i < times.len() {
            let same = times[i..].iter().take_while(|&&x| x == times[i]).count();
            if same >= 2 {
                doubles += 1;
            }
            i += same;
        }
    }
    doubles
}

/// Judges a recorded match against `sheet`: its story, whether it fits, its score and why it does not fit.
///
/// The score, rounded to 2 places: `2 * min(4, lead changes)`, `+ 3` for a lead change after 40 s, `+ 1.5 *
/// (specials fired - 4)` (every special played, LOWs included), `+ 2 * min(2, LOWs fired)`, `+ 1` per double dive,
/// `- 2 * |t_ko - 51|` (99 s without a K.O.). No close-finish term. The misses come in the order K.O., FT3, FT5,
/// LC4; a match with no K.O. gives only "no K.O.".
pub fn judge_dive(m: &Match, sheet: &DiveSheet) -> Candidate {
    let story = dive_story(m);
    let tko = m.t_ko.unwrap_or(NO_KO_T);
    let ko_ok = sheet.t_ko.0 <= tko && tko <= sheet.t_ko.1;
    let ft3 = ft3_misses(m);
    let ft5 = ft5_misses(m);
    let lc4 = if sheet.lead_rule && matches!(m.kind, Kind::Squads | Kind::Pairs) {
        lc4_miss(m, &story)
    } else {
        None
    };
    let fits = ko_ok && ft3.is_empty() && ft5.is_empty() && lc4.is_none();

    let specials = m
        .turns
        .iter()
        .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
        .count() as i64;
    let lows = m
        .turns
        .iter()
        .filter(|t| matches!(t.play, TurnPlay::Special { level: Level::Low, .. }))
        .count() as i64;
    let mut s = 0.0;
    s += 2.0 * 4.min(i64::from(story.lead_changes)) as f64;
    s += 3.0 * f64::from(u8::from(story.lc_t.iter().any(|&t| t > 40.0)));
    s += 1.5 * (specials - 4) as f64;
    s += 2.0 * 2.min(lows) as f64;
    s += f64::from(double_dives(m));
    s -= 2.0 * (tko - 51.0).abs();

    let mut misses = Vec::new();
    if !ko_ok && m.t_ko.is_none() {
        misses.push("no K.O.".to_string());
    } else {
        if !ko_ok {
            let shown = if tko < sheet.t_ko.0 {
                past_from(tko, sheet.t_ko.0, false, 1)
            } else {
                past_from(tko, sheet.t_ko.1, true, 1)
            };
            misses.push(format!(
                "K.O. at {shown} s (needs {} to {} s)",
                sheet.t_ko.0, sheet.t_ko.1
            ));
        }
        misses.extend(ft3);
        misses.extend(ft5);
        misses.extend(lc4);
    }
    Candidate {
        seed: m.seed,
        story,
        verdict: Verdict {
            fits,
            score: round_nd(s, 2),
            misses,
        },
    }
}

/// Plays the set-up (unrecorded: the story needs no steps or floor) and judges it against `sheet`: Stage Dive's
/// fight of one seed for [`crate::search_by`]. A set-up is checked when it is made, so this always gives a
/// candidate; a panic in the engine is caught by the search as a fight that broke off.
pub fn fight_dive(setup: &Setup, sheet: &DiveSheet) -> Result<Candidate, String> {
    Ok(judge_dive(&run(setup, false), sheet))
}

/// Each side's share of the matches won, for Balance.
#[derive(Clone, Debug, PartialEq)]
pub struct Shares {
    /// Each side's share of the matches that ended by K.O., 0 to 1, by side (all 0 when none did).
    pub per_side: Vec<f64>,
    /// The share of the matches with no K.O., 0 to 1.
    pub no_ko: f64,
    /// Whether the shares are fair: every side wins at least [`FAIR`] of an even share ([`fair_shares`]). Never fair
    /// when no match ended by K.O.
    pub fair: bool,
    /// How many of the matches fit the beat sheet ([`DiveSheet::new`]). 0 of a few hundred says that the search will
    /// look long for a fight, or in vain.
    pub fits: u64,
}

/// How far a share may be past a band's edge and still count as in it: a share is a ratio of counts, and `0.25 -
/// 0.18` is a hair over `0.07` in floating point.
const BAND_SLACK: f64 = 1e-9;

/// The least a side may win and the match still count as fair, as a part of an even share (`1/k` of `k` sides): 30
/// percent of two sides, 15 of a Free For All of four. Boxing asks for 40 percent, but it can turn a handicap up
/// until it has them; here every fighter keeps its own numbers (IT1), so the weaker side of a match-up may be an
/// underdog that wins three in ten.
pub const FAIR: f64 = 0.6;

/// Whether these shares are fair (see [`FAIR`]). Shares that are all 0 (no K.O.) are never fair; the app's setup sheet
/// and Balance row judge with this, so they agree with [`dive_shares`].
pub fn fair_shares(per_side: &[f64]) -> bool {
    let least = FAIR / per_side.len() as f64;
    !per_side.is_empty() && per_side.iter().all(|&s| s >= least - BAND_SLACK)
}

/// How far the side furthest from an even share is from it: 0 is dead even, 0.2 of two sides is 30 to 70 percent.
fn uneven(per_side: &[f64]) -> f64 {
    let even = 1.0 / per_side.len() as f64;
    per_side.iter().map(|&s| (s - even).abs()).fold(0.0, f64::max)
}

/// Plays the set-up from each seed of `seeds` (unrecorded) on `workers` threads (0 counts as 1; the shares do not
/// depend on it) and counts each side's wins and the matches that fit the beat sheet. `cancel` is tested before every match: `Halt::Cancelled` when it was
/// set first. An empty range, or a match that broke off (a panic, caught), is `Halt::Failed` with the reason.
pub fn dive_shares(setup: &Setup, seeds: Range<u64>, workers: usize, cancel: &AtomicBool) -> Result<Shares, Halt> {
    let count = seeds.end.saturating_sub(seeds.start);
    if count == 0 {
        return Err(Halt::Failed(format!(
            "no matches to count: the seeds {} to {} are none",
            seeds.start, seeds.end
        )));
    }
    let k = setup.sides.len();
    let sheet = DiveSheet::new();
    let mut wins = vec![0u64; k];
    let (mut n, mut fits) = (0u64, 0u64);
    let end = run_seeds(
        seeds.start,
        Some(count),
        workers,
        &|seed| {
            let m = run(&setup.with_seed(seed), false);
            Ok((m.winner, judge_dive(&m, &sheet).verdict.fits))
        },
        &mut |_, (winner, fit): (Option<u8>, bool)| {
            n += 1;
            fits += u64::from(fit);
            if let Some(w) = winner.and_then(|w| wins.get_mut(usize::from(w))) {
                *w += 1;
            }
            false
        },
        cancel,
    );
    match end {
        End::Ran | End::Enough => {}
        End::Cancelled => return Err(Halt::Cancelled),
        End::Failed(words) => return Err(Halt::Failed(words)),
    }
    let decided: u64 = wins.iter().sum();
    let per_side: Vec<f64> = wins
        .iter()
        .map(|&w| if decided == 0 { 0.0 } else { w as f64 / decided as f64 })
        .collect();
    let fair = decided > 0 && fair_shares(&per_side);
    Ok(Shares {
        per_side,
        no_ko: (n - decided) as f64 / n as f64,
        fair,
        fits,
    })
}

/// The presets a two-sided start can be, in the order a set-up's squares are matched against them.
const PRESETS: [Formation; 3] = [Formation::Line, Formation::Wall, Formation::Arrow];

/// Balance's one step for an uneven squad (BL2, design 8.4): the side under 40 percent gets one more fighter, or,
/// when it is already at four, the other side has one fewer (its last). `None` when there is nothing to do or it
/// cannot be done: not squads, no side under 40 percent, no match ended by K.O., or the step would leave the sides
/// more than one apart or a side outside 2 to 4.
///
/// The stage follows the new head count ([`size_for`]). The squares follow ruling 8: squares that are a preset's
/// (Line, Wall or Arrow on the old stage) become that preset's for the new line-up; other squares (by hand or by the
/// dice) are kept when the stage keeps its size, the extra fighter taking the first free square of its half
/// ([`place_extra`]) or the removed one's square left empty; when the stage changes size they belong to the old
/// stage, so the Line places everyone ([`balance_squads_from`] rolls the dice again for a start that was the dice).
pub fn balance_squads(setup: &Setup, shares: &Shares) -> Option<Setup> {
    if setup.kind != Kind::Squads || setup.sides.len() != 2 || shares.per_side.len() != 2 {
        return None;
    }
    if shares.per_side.iter().sum::<f64>() <= 0.0 {
        return None;
    }
    let weak = (0..2).find(|&s| shares.per_side[s] < 0.40 - BAND_SLACK)?;
    let counts: Vec<u8> = setup.sides.iter().map(|s| s.len() as u8).collect();
    let mut sides = setup.sides.clone();
    let (changed, grow) = if counts[weak] < 4 {
        (weak, true)
    } else {
        (1 - weak, false)
    };
    if grow {
        let first = *sides[changed].first()?;
        sides[changed].push(first);
    } else {
        sides[changed].pop();
    }
    let new_counts: Vec<u8> = sides.iter().map(|s| s.len() as u8).collect();
    if new_counts.iter().any(|c| !(2..=4).contains(c)) || new_counts[0].abs_diff(new_counts[1]) > 1 {
        return None;
    }
    let n = size_for(new_counts.iter().map(|&c| usize::from(c)).sum());
    let preset = PRESETS
        .into_iter()
        .find(|&f| formation(setup.stage, &counts, f) == setup.squares);
    let squares = match preset {
        Some(f) => formation(n, &new_counts, f),
        None if n != setup.stage => formation(n, &new_counts, Formation::Line),
        None if grow => place_extra(n, &setup.squares, &counts, changed as u8, None),
        None => {
            let last: usize = counts[..=changed].iter().map(|&c| usize::from(c)).sum::<usize>() - 1;
            let mut kept = setup.squares.clone();
            kept.remove(last);
            kept
        }
    };
    Some(Setup {
        sides,
        stage: n,
        squares,
        ..setup.clone()
    })
}

/// What the dice's re-roll mixes into the fight file's seed: the re-roll's generator is
/// `Generator::from_seq(&[seed, DICE_REROLL])`, apart from the match's own `Generator::new(seed)`.
pub const DICE_REROLL: u64 = 8;

/// Balance's one step ([`balance_squads`]) for a set-up made from a fight file whose start is `start` (one of its
/// start words: "line", "dice", "hand", ...) and whose seed is `seed`. Ruling 8: when the start was the dice and the
/// step changes the stage's size, the dice are rolled again for the new line-up on the new stage, from
/// `Generator::from_seq(&[seed, DICE_REROLL])`, the same roll every time; every other start is [`balance_squads`]'s.
/// The command line's balance and the desk both take this step.
pub fn balance_squads_from(setup: &Setup, shares: &Shares, start: &str, seed: u64) -> Option<Setup> {
    let mut step = balance_squads(setup, shares)?;
    if start == "dice" && step.stage != setup.stage {
        let counts: Vec<u8> = step.sides.iter().map(|s| s.len() as u8).collect();
        step.squares = dice(step.stage, &counts, &mut Generator::from_seq(&[seed, DICE_REROLL]));
    }
    Some(step)
}

/// What Balance makes of a Stage Dive ([`balance_dive`]).
#[derive(Clone, Debug)]
pub struct Balanced {
    /// The match as set, tested.
    pub first: Shares,
    /// The match with Balance's one step, tested. `None`: it had no step to take.
    pub tried: Option<(Setup, Shares)>,
    /// Whether the step's match is the better of the two: then it is the one to play.
    pub taken: bool,
}

impl Balanced {
    /// The step's match and its shares, when it is the one to play.
    pub fn step(&self) -> Option<&(Setup, Shares)> {
        self.tried.as_ref().filter(|_| self.taken)
    }

    /// The shares of the match to play: the step's when it is taken, else those of the match as set.
    pub fn shares(&self) -> &Shares {
        self.step().map_or(&self.first, |(_, shares)| shares)
    }
}

/// Balance of a Stage Dive (design 8.4): tests the match as set on `seeds` ([`dive_shares`]) and, when `step` names its
/// start word and its file's seed, takes BL2's one step ([`balance_squads_from`]) for a squad side under 40 percent and
/// tests that match too. The step is taken when its match is the better one: fair before unfair, then one that fits the
/// beat sheet at all before one that never does, then the more even. The desk and the command line both ask this.
pub fn balance_dive(
    setup: &Setup,
    step: Option<(&str, u64)>,
    seeds: Range<u64>,
    workers: usize,
    cancel: &AtomicBool,
) -> Result<Balanced, Halt> {
    let first = dive_shares(setup, seeds.clone(), workers, cancel)?;
    let stepped = step.and_then(|(start, seed)| balance_squads_from(setup, &first, start, seed));
    let Some(stepped) = stepped else {
        return Ok(Balanced {
            first,
            tried: None,
            taken: false,
        });
    };
    let second = dive_shares(&stepped, seeds, workers, cancel)?;
    let taken = second.fair && better(&second, &first);
    Ok(Balanced {
        first,
        tried: Some((stepped, second)),
        taken,
    })
}

/// Whether the match of shares `a` is a better one to play than `b`'s (see [`balance_dive`]).
fn better(a: &Shares, b: &Shares) -> bool {
    let rank = |s: &Shares| (s.fair, s.fits > 0);
    match rank(a).cmp(&rank(b)) {
        std::cmp::Ordering::Equal => uneven(&a.per_side) < uneven(&b.per_side),
        order => order.is_gt(),
    }
}

#[cfg(test)]
mod tests;
