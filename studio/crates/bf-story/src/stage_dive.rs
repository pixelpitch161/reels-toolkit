//! Stage Dive's story: a whole fight ([`bf_dive::record::Match`]) read for the fight cards and
//! the finale ([`facts`]), for the timeline ([`marks`]) and for its tags ([`tags`]), and judged for Find fights
//! ([`judge`], and [`candidate`] for [`crate::search_by`]).
//!
//! The search keeps every fight in the form all games share ([`Story`], in boxing's units: 100 is all the health a side
//! started with). What only a Stage Dive has, a card or the timeline reads from the fight itself: its seed gives it back
//! in a millisecond or two ([`bf_dive::play::run`]).
//!
//! The lead is on health. A side's health counts as a share of all it started with, and it leads once it is
//! [`LEAD`] ahead, until another one is as far ahead of it; with the last knock-out the winners lead, however little
//! they have left. In a Free For All every fighter is a side.

use std::collections::BTreeSet;

use bf_core::py::round_nd;
use bf_core::roster::shown_name;
use bf_dive::clock::{KO_WINDOW, LV2_AT};
use bf_dive::judge as checks;
use bf_dive::kit::Slot;
use bf_dive::lineup::Kind;
use bf_dive::play::run;
use bf_dive::record::{Cause, Light, Match, Out, Play, Turn, What, move_name};
use bf_dive::setup::Setup;

use crate::bar::TurnMark;
use crate::score::{Verdict, past_from};
use crate::search::Candidate;
use crate::stats::NO_KO_T;
use crate::story::Story;

/// How much further ahead a side has to be to take the lead, in hundredths of all the health a side starts with.
pub const LEAD: f64 = 6.0;
/// How often the lead changes hands at least for a [`Tag::BackAndForth`] (as in Boxing).
pub const BACK_AND_FORTH: usize = 4;
/// How many times the health of the last one of its side the others have at least for a [`Tag::OneAgainstMany`].
pub const AGAINST_MANY: f64 = 1.25;

/// From where on a fight has some of the tags. That depends on the kind of fight: one on one nobody is ever far ahead,
/// and in a Free For All everybody is behind at some time. With these each tag is on about one in ten of the fights that
/// Find fights keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// How far the winners were behind for a [`Tag::Comeback`], in hundredths of all the health they started with.
    pub behind: f64,
    /// How much health the winners have left at most, all together, for a [`Tag::PhotoFinish`].
    pub health: u32,
    /// How much they have left at least for a [`Tag::Stomp`], in the same hundredths.
    pub left: f64,
}

/// The [`Limits`] of a kind of fight.
pub const fn limits(kind: Kind) -> Limits {
    let (behind, health, left) = match kind {
        Kind::Duel => (15.0, 10, 15.0),
        Kind::Teams => (25.0, 15, 20.0),
        Kind::FreeForAll => (30.0, 15, 35.0),
    };
    Limits { behind, health, left }
}

/// A word for what kind of fight it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tag {
    /// The winners were far behind once ([`Limits::behind`]).
    Comeback,
    /// The winners have hardly any health left ([`Limits::health`]).
    PhotoFinish,
    /// The lead changed hands again and again ([`BACK_AND_FORTH`]).
    BackAndForth,
    /// The winners were still behind, by [`LEAD`] or more, when the last turn came.
    LastSecondSwing,
    /// Teams: the last one of its side won against two or more, who had more health together ([`AGAINST_MANY`]).
    OneAgainstMany,
    /// The last attack knocked out two or more. (In big fights that happens too often on the way there to be a story.)
    DoubleKnockOut,
    /// The winners lost nobody (teams), or have a lot of their health left ([`Limits::left`]).
    Stomp,
}

impl Tag {
    /// All of them, in the order the chips and the cards show them.
    pub const ALL: [Tag; 7] = [
        Tag::Comeback,
        Tag::PhotoFinish,
        Tag::BackAndForth,
        Tag::LastSecondSwing,
        Tag::OneAgainstMany,
        Tag::DoubleKnockOut,
        Tag::Stomp,
    ];

    /// The tag as it is shown.
    pub fn words(self) -> &'static str {
        match self {
            Tag::Comeback => "Comeback",
            Tag::PhotoFinish => "Photo finish",
            Tag::BackAndForth => "Back and forth",
            Tag::LastSecondSwing => "Last-second swing",
            Tag::OneAgainstMany => "One against many",
            Tag::DoubleKnockOut => "Double knock-out",
            Tag::Stomp => "Stomp",
        }
    }
}

/// What a search asks of a fight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// The last knock-out lands when the video needs it.
    pub on_time: bool,
    /// Whoever goes out has hurt another side before.
    pub everyone_hit: bool,
    /// Each side shows an LV2 and an LV3; in a Free For All somebody does.
    pub specials: bool,
    /// It has all of these tags.
    pub tags: Vec<Tag>,
}

impl Sheet {
    /// What Find fights always asks, with no tag in particular.
    pub fn new() -> Sheet {
        Sheet {
            on_time: true,
            everyone_hit: true,
            specials: true,
            tags: Vec::new(),
        }
    }
}

impl Default for Sheet {
    /// [`Sheet::new`].
    fn default() -> Sheet {
        Sheet::new()
    }
}

// ---- health and the lead

/// How the health of all sides went.
struct Course {
    /// `(beat, turn, every side's health)` after everything that changed it, in hundredths of what it started with.
    health: Vec<(f64, u32, Vec<f64>)>,
    /// `(beat, turn, side)`: who took the lead when.
    leads: Vec<(f64, u32, u8)>,
}

fn course(m: &Match) -> Course {
    let sides = m.sides();
    let mut full = vec![0.0; sides];
    for f in &m.fighters {
        full[usize::from(f.side)] += 10.0;
    }
    let mut now = vec![100.0; sides];
    let mut all = Course {
        health: Vec::new(),
        leads: Vec::new(),
    };
    for (i, e) in m.log.iter().enumerate() {
        let (who, change) = match e.what {
            What::Hurt { who, dmg, .. } => (who, -f64::from(dmg)),
            What::Heal { who, amount, .. } => (who, f64::from(amount)),
            _ => continue,
        };
        let side = usize::from(m.side(who));
        now[side] += change / full[side];
        // (what happens at the same moment counts together)
        if m.log.get(i + 1).is_some_and(|next| next.beat <= e.beat) && changes_health(&m.log[i + 1].what) {
            continue;
        }
        all.health.push((e.beat, e.sn, now.clone()));
        let best = (0..sides).fold(0, |best, s| if now[s] > now[best] { s } else { best });
        let ahead = match all.leads.last() {
            Some(&(_, _, side)) => now[best] - now[usize::from(side)],
            None => now[best] - next_best(&now, best),
        };
        if ahead >= LEAD {
            all.leads.push((e.beat, e.sn, best as u8));
        }
    }
    if let (Some(winner), Some(ko)) = (m.winner, m.ko())
        && all.leads.last().is_none_or(|l| l.2 != winner)
    {
        all.leads.push((ko.beat, ko.sn, winner));
    }
    all
}

fn changes_health(what: &What) -> bool {
    matches!(what, What::Hurt { .. } | What::Heal { .. })
}

/// The most health any side but `side` has.
fn next_best(health: &[f64], side: usize) -> f64 {
    let others = health.iter().enumerate().filter(|&(s, _)| s != side);
    others.map(|(_, &h)| h).fold(0.0, f64::max)
}

impl Course {
    /// When the lead changed hands, by beat and turn. Who is ahead before the first specials says nothing yet.
    fn changes(&self, m: &Match) -> Vec<(f64, u32)> {
        let from = m.clock.beat_of(LV2_AT);
        let changes = self.leads.iter().skip(1).filter(|l| l.0 >= from);
        changes.map(|&(beat, sn, _)| (beat, sn)).collect()
    }

    /// How far `side` was behind the best other one at worst.
    fn deficit(&self, side: usize) -> f64 {
        deficit(&self.health, side)
    }

    /// The same from the last turn's start on.
    fn deficit_at_last(&self, m: &Match, side: usize) -> f64 {
        let last = m.turns.last().map_or(0, |t| t.sn);
        let before = self.health.iter().rposition(|h| h.1 < last);
        deficit(&self.health[before.unwrap_or(0)..], side)
    }

    /// What `side` has left at the end.
    fn left(&self, side: usize) -> f64 {
        self.health.last().map_or(100.0, |h| h.2[side])
    }
}

/// How far `side` was behind the best other one at worst during `health`.
fn deficit(health: &[(f64, u32, Vec<f64>)], side: usize) -> f64 {
    let behind = health.iter().map(|(_, _, h)| next_best(h, side) - h[side]);
    behind.fold(0.0, f64::max)
}

// ---- tags

/// The tags a fight has, in the order of [`Tag::ALL`]; none when nobody won.
pub fn tags(m: &Match) -> Vec<Tag> {
    tags_of(m, &course(m))
}

fn tags_of(m: &Match, course: &Course) -> Vec<Tag> {
    let Some(winner) = m.winner else { return Vec::new() };
    let (side, limits) = (usize::from(winner), limits(m.kind));
    let earns = |tag: Tag| match tag {
        Tag::Comeback => course.deficit(side) >= limits.behind,
        Tag::PhotoFinish => m.of_side(winner).map(|f| u32::from(m.hp[f])).sum::<u32>() <= limits.health,
        Tag::BackAndForth => course.changes(m).len() >= BACK_AND_FORTH,
        Tag::LastSecondSwing => course.deficit_at_last(m, side) >= LEAD,
        Tag::OneAgainstMany => one_against_many(m, winner),
        Tag::DoubleKnockOut => double_knock_out(m),
        Tag::Stomp => {
            let nobody_out = m.kind == Kind::Teams && m.outs.iter().all(|o| m.side(o.who) != winner);
            nobody_out || course.left(side) >= limits.left
        }
    };
    Tag::ALL.into_iter().filter(|&tag| earns(tag)).collect()
}

/// Whether the winners were down to one while the other side had two or more with more health than it.
fn one_against_many(m: &Match, winner: u8) -> bool {
    let mut hp = vec![1000.0; m.fighters.len()];
    m.kind == Kind::Teams
        && m.log.iter().any(|e| match e.what {
            What::Hurt { who, dmg, .. } => {
                hp[who] -= f64::from(dmg);
                false
            }
            What::Heal { who, amount, .. } => {
                hp[who] += f64::from(amount);
                false
            }
            What::Out { who, .. } if m.side(who) == winner => {
                let standing = |side: u8| {
                    m.of_side(side)
                        .map(|f| hp[f])
                        .filter(|&hp| hp > 0.0)
                        .collect::<Vec<f64>>()
                };
                let (ours, theirs) = (standing(winner), standing(1 - winner));
                ours.len() == 1 && theirs.len() >= 2 && theirs.iter().sum::<f64>() >= AGAINST_MANY * ours[0]
            }
            _ => false,
        })
}

/// Whether the last attack knocked out two or more.
fn double_knock_out(m: &Match) -> bool {
    m.turns.last().is_some_and(|t| {
        let its = |o: &&Out| o.sn == t.sn && o.by == Some(t.who) && m.side(o.who) != t.side;
        m.outs.iter().filter(its).count() >= 2
    })
}

// ---- facts

/// What a fight comes to, for its card and the finale.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    /// The kind of fight.
    pub kind: Kind,
    /// The side that won, if any.
    pub winner: Option<u8>,
    /// When the last knock-out landed, in seconds.
    pub t_ko: Option<f64>,
    /// Every side as a whole.
    pub sides: Vec<Sums>,
    /// Every fighter, as the match numbers them.
    pub fighters: Vec<Sums>,
    /// `(from when in seconds, which side)`: who led when. Nobody does before the first one.
    pub led: Vec<(f64, u8)>,
    /// Its tags.
    pub tags: Vec<Tag>,
}

/// What a fighter or a whole side comes to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sums {
    /// Its name as it is shown: "TUBA", "FLUTES" for a squad of one instrument, "FLUTE + TUBA" for a mixed team.
    pub name: String,
    /// How many fighters that is.
    pub heads: u32,
    /// The health it has left.
    pub left: u32,
    /// The health it took off the other sides, by its moves and by what stays of them on the stage.
    pub dealt: u32,
    /// The health it lost, from anything.
    pub lost: u32,
    /// The health it got back.
    pub healed: u32,
    /// How many LV2, LV3 and LOW it played.
    pub specials: u32,
    /// How many fighters of the other sides it knocked out.
    pub knock_outs: u32,
    /// Its biggest hit.
    pub best: Option<Hit>,
    /// When it went out, a side when its last fighter did, in seconds.
    pub out: Option<f64>,
}

/// One hit of a fighter's attack; what lands on the same fighter within a beat counts as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Who hit.
    pub by: usize,
    /// Whom.
    pub who: usize,
    /// How much health it took.
    pub dmg: u32,
    /// Which of its moves it was.
    pub slot: Slot,
    /// The move's name.
    pub name: &'static str,
}

/// What a fight comes to.
pub fn facts(m: &Match) -> Facts {
    let course = course(m);
    let mut fighters: Vec<Sums> = (0..m.fighters.len())
        .map(|f| Sums {
            name: shown_name(&m.fighters[f].name).to_string(),
            heads: 1,
            left: m.hp[f].into(),
            specials: m.turns.iter().filter(|t| t.who == f && t.special().is_some()).count() as u32,
            ..Sums::default()
        })
        .collect();
    for e in &m.log {
        match e.what {
            What::Hurt { who, by, dmg, .. } => {
                fighters[who].lost += u32::from(dmg);
                if let Some(by) = by.filter(|&by| m.side(by) != m.side(who)) {
                    fighters[by].dealt += u32::from(dmg);
                }
            }
            What::Heal { who, amount, .. } => fighters[who].healed += u32::from(amount),
            What::Out { who, by } => {
                fighters[who].out = Some(m.clock.at(e.beat));
                if let Some(by) = by.filter(|&by| m.side(by) != m.side(who)) {
                    fighters[by].knock_outs += 1;
                }
            }
            _ => {}
        }
    }
    for hit in hits(m) {
        let best = &mut fighters[hit.by].best;
        if best.as_ref().is_none_or(|b| b.dmg < hit.dmg) {
            *best = Some(hit);
        }
    }
    Facts {
        kind: m.kind,
        winner: m.winner,
        t_ko: m.t_ko(),
        sides: (0..m.sides()).map(|s| side_sums(m, s as u8, &fighters)).collect(),
        fighters,
        led: course
            .leads
            .iter()
            .map(|&(beat, _, side)| (m.clock.at(beat), side))
            .collect(),
        tags: tags_of(m, &course),
    }
}

/// Every hit of every attack on another side.
fn hits(m: &Match) -> Vec<Hit> {
    let mut all: Vec<Hit> = Vec::new();
    // (when the last one of `all` on this fighter began, by fighter)
    let mut open: Vec<Option<(usize, u32, f64)>> = vec![None; m.fighters.len()];
    for e in &m.log {
        let What::Hurt {
            who,
            by: Some(by),
            dmg,
            from: Cause::Hit,
            ..
        } = e.what
        else {
            continue;
        };
        let Some(turn) = turn_of(m, e.sn).filter(|t| t.who == by && t.side != m.side(who)) else {
            continue;
        };
        let Play::Move(slot) = turn.play else { continue };
        match open[who] {
            Some((i, sn, from)) if sn == e.sn && e.beat <= from + 1.0 => all[i].dmg += u32::from(dmg),
            _ => {
                open[who] = Some((all.len(), e.sn, e.beat));
                all.push(Hit {
                    by,
                    who,
                    dmg: dmg.into(),
                    slot,
                    name: move_name(m, by, slot),
                });
            }
        }
    }
    all
}

/// The turn with this number.
fn turn_of(m: &Match, sn: u32) -> Option<&Turn> {
    m.turns.get((sn as usize).checked_sub(1)?)
}

/// What the fighters of `side` come to together.
fn side_sums(m: &Match, side: u8, fighters: &[Sums]) -> Sums {
    let its: Vec<&Sums> = m.of_side(side).map(|f| &fighters[f]).collect();
    let sum = |what: fn(&Sums) -> u32| its.iter().map(|s| what(s)).sum();
    let all_out = its.iter().all(|s| s.out.is_some());
    Sums {
        name: side_name(m, side, " + "),
        heads: its.len() as u32,
        left: sum(|s| s.left),
        dealt: sum(|s| s.dealt),
        lost: sum(|s| s.lost),
        healed: sum(|s| s.healed),
        specials: sum(|s| s.specials),
        knock_outs: sum(|s| s.knock_outs),
        best: its.iter().filter_map(|s| s.best.clone()).max_by_key(|h| h.dmg),
        out: its
            .iter()
            .filter_map(|s| s.out)
            .max_by(f64::total_cmp)
            .filter(|_| all_out),
    }
}

/// A side's name: its instrument, of several one after the other joined by `join`.
fn side_name(m: &Match, side: u8, join: &str) -> String {
    let all: Vec<&str> = m.of_side(side).map(|f| shown_name(&m.fighters[f].name)).collect();
    match all.as_slice() {
        [first, rest @ ..] if !rest.is_empty() && rest.iter().all(|n| n == first) => plural(first),
        _ => all.join(join),
    }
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

/// One of an instrument: "a FLUTE", "an OBOE", "a EUPHONIUM" and "a UKULELE" (said "you").
fn a_or_an(word: &str) -> String {
    let vowel = word.starts_with(['A', 'E', 'I', 'O']) && !word.starts_with("EU");
    format!("{} {word}", if vowel { "an" } else { "a" })
}

// ---- the timeline

/// One turn on the timeline.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// The turn's number, from 1, missed ones too ([`Turn::sn`]).
    pub sn: u32,
    /// When it starts and when it hits, in seconds.
    pub from: f64,
    pub t: f64,
    /// Whose turn it is, and its side.
    pub who: usize,
    pub side: u8,
    /// What it did, and its move's name (none when it only walked or missed its turn).
    pub play: Play,
    pub name: Option<&'static str>,
    /// How much health it took off the other sides on this turn.
    pub dealt: u32,
    /// Everybody who lost health on this turn, how much, and to whom: this fighter, or somebody whose earlier move is
    /// still on the stage.
    pub hurt: Vec<(usize, u32, usize)>,
    /// Everybody who got health back, and how much.
    pub healed: Vec<(usize, u32)>,
    /// Who went out, in order.
    pub outs: Vec<usize>,
    /// Whether the last knock-out was on this turn.
    pub ko: bool,
    /// Which specials lit up or went dark, whose, and when ([`Light::beat`] in the video's beats).
    pub lights: Vec<Light>,
}

/// Every turn of a fight, in order.
pub fn marks(m: &Match) -> Vec<Mark> {
    let mut all: Vec<Mark> = m.turns.iter().map(|t| mark(m, t)).collect();
    for e in &m.log {
        let Some(mark) = (e.sn as usize).checked_sub(1).and_then(|i| all.get_mut(i)) else {
            continue;
        };
        match e.what {
            What::Hurt {
                who, by: Some(by), dmg, ..
            } => {
                let dmg = u32::from(dmg);
                if by == mark.who && m.side(who) != mark.side {
                    mark.dealt += dmg;
                }
                match mark.hurt.iter_mut().find(|h| (h.0, h.2) == (who, by)) {
                    Some(h) => h.1 += dmg,
                    None => mark.hurt.push((who, dmg, by)),
                }
            }
            What::Heal { who, amount, .. } => match mark.healed.iter_mut().find(|h| h.0 == who) {
                Some(h) => h.1 += u32::from(amount),
                None => mark.healed.push((who, amount.into())),
            },
            What::Out { who, .. } => mark.outs.push(who),
            _ => {}
        }
    }
    if let Some(mark) = m.ko().and_then(|o| all.get_mut((o.sn as usize).checked_sub(1)?)) {
        mark.ko = true;
    }
    // A light belongs to the last turn that has started by then (what lights up with a turn's start, to that one).
    for light in &m.lights {
        let since = all.iter().rposition(|t| m.clock.beat_of(t.from) <= light.beat + 1e-6);
        if let Some(mark) = all.get_mut(since.unwrap_or(0)) {
            mark.lights.push(light.clone());
        }
    }
    all
}

/// The mark of a turn before anything has happened on it.
fn mark(m: &Match, t: &Turn) -> Mark {
    let name = match t.play {
        Play::Move(slot) | Play::Spoilt(slot) => Some(move_name(m, t.who, slot)),
        Play::Walk | Play::Missed | Play::Taken => None,
    };
    Mark {
        sn: t.sn,
        from: m.clock.at(t.start()),
        t: m.clock.at(t.hit()),
        who: t.who,
        side: t.side,
        play: t.play,
        name,
        dealt: 0,
        hurt: Vec::new(),
        healed: Vec::new(),
        outs: Vec::new(),
        ko: false,
        lights: Vec::new(),
    }
}

// ---- the search

/// A fight's story in the form all games share.
///
/// Stage Dive's readings of boxing's fields: `winner` is the winning side; `winner_hp` what the winners have left (0
/// when nobody won), and `lead` how far side 0 is ahead of side 1 after every change, both in hundredths of all the
/// health a side starts with (a Free For All has no such line); `firsts` and `caps` are the first time a side played
/// each of its specials, at its hit (nothing is captioned here); `max_gap` the longest time in which nobody hurt
/// another side, from the first turn's start; `turns` the [`marks`] as a Bar Fight's strip reads them, a missed turn
/// `lost`.
pub fn story(m: &Match) -> Story {
    story_of(m, &course(m))
}

fn story_of(m: &Match, course: &Course) -> Story {
    let changes = course.changes(m);
    let (mut seen, mut firsts, mut lows) = (BTreeSet::new(), Vec::new(), BTreeSet::new());
    for t in &m.turns {
        let Some(slot) = t.special() else { continue };
        let name = move_name(m, t.who, slot);
        if seen.insert((t.side, name)) {
            firsts.push((m.clock.at(t.hit()), usize::from(t.side), name.to_string()));
        }
        if slot == Slot::Low {
            lows.insert(name.to_string());
        }
    }
    let hurts = m.log.iter().filter_map(|e| match e.what {
        What::Hurt { who, by: Some(by), .. } if m.side(by) != m.side(who) => Some(m.clock.at(e.beat)),
        _ => None,
    });
    let (mut last, mut max_gap) = (m.clock.t_start(1), None);
    for t in hurts {
        max_gap = Some((t - last).max(max_gap.unwrap_or(0.0)));
        last = t;
    }
    let two = |(beat, _, health): &(f64, u32, Vec<f64>)| (m.clock.at(*beat), health[0] - health[1]);
    Story {
        seed: m.seed,
        winner: m.winner.map(usize::from),
        t_ko: m.t_ko(),
        lead_changes: changes.len() as u32,
        lc_t: changes.iter().map(|&(beat, _)| m.clock.at(beat)).collect(),
        winner_hp: m.winner.map_or(0.0, |w| course.left(w.into())),
        caps: firsts.clone(),
        firsts,
        max_gap: max_gap.unwrap_or(NO_KO_T),
        lows: lows.into_iter().collect(),
        lead: match m.kind {
            Kind::FreeForAll => Vec::new(),
            Kind::Duel | Kind::Teams => course.health.iter().map(two).collect(),
        },
        turns: marks(m).iter().map(|mark| turn_mark(m, mark)).collect(),
    }
}

/// A turn as a Bar Fight's strip reads it.
fn turn_mark(m: &Match, mark: &Mark) -> TurnMark {
    let own = |f: usize| m.side(f) == mark.side;
    let special = match mark.play {
        Play::Walk | Play::Missed | Play::Taken => None,
        Play::Move(slot) | Play::Spoilt(slot) => match slot {
            Slot::Ability => None,
            Slot::Lv2 => Some(2),
            Slot::Lv3 => Some(3),
            Slot::Low => Some(0),
        },
    };
    TurnMark {
        t: mark.t,
        side: mark.side,
        ball: m.of_side(mark.side).position(|f| f == mark.who).unwrap_or(0) as u8,
        damage: mark.dealt.into(),
        friendly: 0.0,
        pops: mark.outs.len() as u8,
        own_pops: mark.outs.iter().filter(|&&f| own(f)).count() as u8,
        special: special.map(|level| (level, mark.name.unwrap_or_default().to_string())),
        ko: mark.ko,
        cover_only: false,
        through_hole: false,
        lost: mark.play == Play::Missed,
    }
}

/// Judges a fight against `sheet`: its story, whether it fits, its score and why it doesn't fit.
///
/// The score, rounded to two places, ranks the fits as in the other games: 2 for each lead change up to four, 3 for one
/// after 0:40, 1.5 for each special after the fourth, 2 for each LOW up to two, 2 for a double knock-out, less 2 for
/// each second the last knock-out is off 0:51 (0:99 when nobody won). How close the end was doesn't count, so a stomp
/// ranks as fairly as a photo finish.
pub fn judge(m: &Match, sheet: &Sheet) -> Candidate {
    let course = course(m);
    let (story, tags, verdict) = (story_of(m, &course), tags_of(m, &course), checks::judge(m));
    let mut misses = Vec::new();
    if sheet.on_time && !verdict.on_time {
        misses.push(late_or_early(m));
    }
    // (without a winner the rest means nothing)
    if m.winner.is_some() || !sheet.on_time {
        if sheet.everyone_hit && !verdict.everyone_hit {
            misses.extend(never_hit(m));
        }
        if sheet.specials && !verdict.specials {
            misses.extend(never_shown(m));
        }
        let missing = sheet.tags.iter().filter(|t| !tags.contains(t));
        misses.extend(missing.map(|t| format!("no {}", t.words())));
    }

    let count = |low: bool| {
        let its = m.turns.iter().filter_map(Turn::special);
        its.filter(|&slot| !low || slot == Slot::Low).count() as f64
    };
    let mut score = 2.0 * f64::from(story.lead_changes.min(4));
    score += if story.lc_t.iter().any(|&t| t > 40.0) { 3.0 } else { 0.0 };
    score += 1.5 * (count(false) - 4.0) + 2.0 * count(true).min(2.0);
    score += if tags.contains(&Tag::DoubleKnockOut) { 2.0 } else { 0.0 };
    score -= 2.0 * (m.t_ko().unwrap_or(NO_KO_T) - 51.0).abs();
    Candidate {
        seed: m.seed,
        story,
        verdict: Verdict {
            fits: misses.is_empty(),
            score: round_nd(score, 2),
            misses,
        },
    }
}

/// Plays the set-up's fight and judges it: the fight of one seed for [`crate::search_by`]. A set-up is checked when it
/// is made, so this always gives a candidate.
pub fn candidate(setup: &Setup, sheet: &Sheet) -> Result<Candidate, String> {
    Ok(judge(&run(setup), sheet))
}

/// Why the last knock-out isn't on time.
fn late_or_early(m: &Match) -> String {
    let (from, to) = KO_WINDOW;
    match m.t_ko() {
        None => "no K.O.".to_string(),
        Some(t) => {
            let shown = if t < from {
                past_from(t, from, false, 1)
            } else {
                past_from(t, to, true, 1)
            };
            format!("K.O. at {shown} s (needs {from} to {to} s)")
        }
    }
}

/// Who went out before it had hurt anybody of another side; the same words said once.
fn never_hit(m: &Match) -> Vec<String> {
    let mut has_hit = vec![false; m.fighters.len()];
    let mut misses = Vec::new();
    for e in &m.log {
        match e.what {
            What::Hurt { who, by: Some(by), .. } if m.side(by) != m.side(who) => has_hit[by] = true,
            What::Out { who, .. } if !has_hit[who] => {
                let name = a_or_an(shown_name(&m.fighters[who].name));
                misses.push(format!("{name} went out before it hit anybody"));
            }
            _ => {}
        }
    }
    misses.dedup();
    misses
}

/// Which side never played its LV2 or its LV3; in a Free For All whether nobody did.
fn never_shown(m: &Match) -> Vec<String> {
    let shown = |side: Option<u8>, slot: Slot| {
        let mut its = m.turns.iter().filter(|t| side.is_none_or(|s| t.side == s));
        its.any(|t| t.special() == Some(slot))
    };
    let sides: Vec<Option<u8>> = match m.kind {
        Kind::FreeForAll => vec![None],
        Kind::Duel | Kind::Teams => vec![Some(0), Some(1)],
    };
    let mut misses = Vec::new();
    for side in sides {
        for (slot, level) in [(Slot::Lv2, "LV2"), (Slot::Lv3, "LV3")] {
            if !shown(side, slot) {
                let who = side.map_or("nobody".to_string(), |s| side_name(m, s, " AND "));
                misses.push(match side {
                    Some(_) => format!("{who} never played {level}"),
                    None => format!("{who} played {level}"),
                });
            }
        }
    }
    misses
}

#[cfg(test)]
mod tests;
