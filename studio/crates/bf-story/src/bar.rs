//! Bar Fight's story and verdict (design sections 8.3 and 8.4): a match ([`Match`]) read as boxing's [`Story`] and
//! judged against Bar Fight's beat sheet ([`BarSheet`]) into the same [`Candidate`], so the seed search, the statistics
//! and the balance ([`crate::search_by`], [`crate::stats_by`], [`crate::auto_balance_by`]) take Bar Fight's matches as
//! they take boxing's fights: [`fight_bar`] is a seed's match, judged, and [`bar_balance_target`] the balance's aim.
//!
//! **Units.** The story is in boxing's: HP over 10, so a side's 1000 shown HP is boxing's 100 (a sheet's
//! [`BarSheet::hp_x`] is 10, as a rework fight's is). The turns ([`TurnMark`]) keep shown HP.
//!
//! **The K.O.** counts on the one of its turn, whichever eighth of the hit bar it landed on: the story's
//! [`Story::t_ko`] is that turn's [`Clock::t_one`]. Damage left on a ball that goes off at a turn's aim and makes the
//! K.O. there ([`Play::Over`]) lands a bar before that turn's one, so it counts when it lands, the match's
//! [`Match::t_ko`]. A story has a winner exactly when it has a K.O. time: the statistics, which count the decided
//! matches by the winner and the K.O. times by the time, then count a match with no winner as one with no K.O.
//!
//! **The lead** is on the sides' totals after each hit, with [`LEAD_HYST`] of hysteresis, from the first hit on (no
//! time before which a flip does not count, as boxing's 4 s). What a rewind gives back counts from the end of its turn.
//!
//! **The verdict** (design 8.3): a match fits when its K.O. counts in the sheet's window, the lead changed hands at
//! least [`BarSheet::min_lead_changes`] times, every ball shot (a ball shoots only while it is in, so before it
//! popped) and each side fired its LV2 and its LV3. The score ranks matches as boxing's does, term by term: the lead
//! changes, a late one, the specials fired (each side's three at most, counted as boxing counts its captions, past
//! the four a fit fires), both low specials and the K.O.'s distance from 51 s. Boxing's other terms have nothing to
//! read here: no close finish (a stomp ranks as a close finish does), no caption times, no gap.

use std::collections::BTreeSet;
use std::mem;

use bf_barfight::kit::Level;
use bf_barfight::time::{Clock, HP_SIDE, KO_WINDOW};
use bf_barfight::{Match, Play, Setup, Side};
use bf_core::py::round_nd;

use crate::balance::{BalanceTarget, KoBy};
use crate::score::{Verdict, past_from};
use crate::search::Candidate;
use crate::stats::NO_KO_T;
use crate::story::Story;

/// A side takes the lead when its balls' HP adds up to more than this many shown HP over the other side's, and keeps
/// it until the other side is as far ahead (boxing's 5 HP of 100).
pub const LEAD_HYST: f64 = 50.0;

/// Shown HP to the story's: a side's 1000 is boxing's 100.
const SHOWN: f64 = 10.0;
/// The score's late lead change: one after this many seconds (boxing's).
const LATE: f64 = 40.0;
/// The score's aim for the K.O., in seconds (boxing's).
const KO_AIM: f64 = 51.0;
/// The specials a fit fires at least: each side's LV2 and LV3. The score counts those fired past them.
const SPECIALS_TO_FIT: i64 = 4;
/// The video's end, in seconds: where a match with no K.O. counts in Bar Fight's balance.
const VIDEO_END: f64 = 61.0;

/// One turn of a Bar Fight, as its fight's line draws it on the fight cards and the timeline's Story lane (design 8.4,
/// LN2: a block in the shooter's colour as tall as the damage it did, a ring for each pop, a star for a special, gold
/// for the K.O., an outline where it only hit cover).
///
/// What a hit did counts in the turn of the shot that made it (the hit's `from_turn`): damage a shot left on a ball
/// counts in that shot's turn when it goes off at the next turn's aim, and so does a pop or the K.O. it makes there.
/// The turn the match ended at the aim of ([`Play::Over`]), in which nobody shot, has no mark.
#[derive(Clone, Debug, PartialEq)]
pub struct TurnMark {
    /// When its shot's first hit lands: the one of its hit bar.
    pub t: f64,
    /// Whose turn: 0 for side A (the left fighter), 1 for side B.
    pub side: u8,
    /// The ball that shot: its place among its side's balls, from 0; 0 where none did (`lost`).
    pub ball: u8,
    /// The HP its hits took off, in shown HP (a side has 1000), its own side's balls' included.
    pub damage: f64,
    /// The part of `damage` its hits took off its own side's balls (friendly fire), in shown HP.
    pub friendly: f64,
    /// The balls its hits popped, its own side's included.
    pub pops: u8,
    /// Of `pops`, its own side's balls.
    pub own_pops: u8,
    /// The special it fired: its level (2 or 3, 0 for the low special) and its name, as its fighter's kit has it.
    pub special: Option<(u8, String)>,
    /// Whether one of its hits was the K.O.: it popped the loser's last ball.
    pub ko: bool,
    /// Whether its shot touched cover and no ball.
    pub cover_only: bool,
    /// Whether its shot flew through a hole its side opened on purpose in an earlier turn and hit an enemy ball (SR1).
    pub through_hole: bool,
    /// Whether the side lost the turn: its only live balls were frozen, and nobody shot.
    pub lost: bool,
}

/// Bar Fight's beat sheet (design 8.3): the windows a match must meet to fit. Every ball shooting and each side firing
/// its LV2 and LV3 are rules with no setting.
#[derive(Clone, Debug, PartialEq)]
pub struct BarSheet {
    /// The K.O. must count in this window, in seconds on the video clock, both ends included (49 to 53).
    pub t_ko: (f64, f64),
    /// At least this many lead changes (2; the desk's "Also accept 1 lead change" makes it 1).
    pub min_lead_changes: u32,
    /// What a story's HP figure is multiplied by to show it (10: the story's 100 is a side's 1000).
    pub hp_x: f64,
}

impl BarSheet {
    /// The design's sheet: the K.O. between 0:49 and 0:53, two lead changes, HP shown times 10.
    pub fn new() -> BarSheet {
        BarSheet {
            t_ko: KO_WINDOW,
            min_lead_changes: 2,
            hp_x: SHOWN,
        }
    }
}

impl Default for BarSheet {
    /// [`BarSheet::new`].
    fn default() -> BarSheet {
        BarSheet::new()
    }
}

/// A side's specials in the verdict's order: its LV2, its LV3 and its low special.
const LV2: usize = 0;
const LV3: usize = 1;
const LOW: usize = 2;

/// The place of a special of `level` among its side's ([`LV2`], [`LV3`], [`LOW`]).
fn place(level: Level) -> usize {
    match level {
        Level::Lv2 => LV2,
        Level::Lv3 => LV3,
        Level::Low => LOW,
    }
}

/// What the verdict reads off a match besides its story.
struct Played<'m> {
    /// The sides' fighters, side A's first.
    names: &'m [String; 2],
    /// How many of each side's balls never shot.
    silent: [usize; 2],
    /// Whether each side fired its LV2, its LV3 and its low special.
    fired: [[bool; 3]; 2],
}

/// What the hits of one turn's shot did, wherever and whenever they landed: what its [`TurnMark`] shows.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    /// How many hits it landed, those a dome took whole included.
    hits: usize,
    /// The HP they took off, in shown HP.
    damage: f64,
    /// Of `damage`, its own side's.
    friendly: f64,
    /// The balls they popped.
    pops: u8,
    /// Of `pops`, its own side's.
    own_pops: u8,
}

/// The story of the match `m` (see the module's notes): who won and when the K.O. counts, the lead on the sides'
/// totals after each hit, the winner's total, each special's first use, the low specials fired, and a mark for each
/// turn a side played. `max_gap` is 0: Bar Fight has no rule on the time between hits.
///
/// # Panics
/// On a hit on a ball the match does not have, or from a turn it does not have, which the engine never records.
pub fn bar_story(m: &Match) -> Story {
    let ko = ko_of(m);
    // the turn of the shot that made the K.O.: the K.O. turn's last hit that popped one of the loser's balls
    let ko_from = ko.and_then(|(winner, n, _)| {
        let turn = m.turns.iter().find(|turn| turn.n == n)?;
        let hit = (turn.hits.iter().rev()).find(|h| h.popped && m.balls[h.ball].side != winner)?;
        Some(hit.from_turn)
    });
    let mut hp: Vec<f64> = m.balls.iter().map(|b| b.hp0).collect();
    let mut tally = vec![Tally::default(); m.turns.len()];
    let (mut leader, mut lead_changes, mut lc_t, mut lead) = (None, 0, Vec::new(), Vec::new());
    for turn in &m.turns {
        for h in &turn.hits {
            hp[h.ball] -= h.damage;
            let [a, b] = totals(m, &hp);
            let d = a - b;
            lead.push((h.t, d / SHOWN));
            let now = if d > LEAD_HYST {
                Some(Side::A)
            } else if d < -LEAD_HYST {
                Some(Side::B)
            } else {
                leader
            };
            if now != leader {
                if leader.is_some() {
                    lead_changes += 1;
                    lc_t.push(h.t);
                }
                leader = now;
            }
            let from = (m.turns.iter().position(|t| t.n == h.from_turn)).unwrap_or_else(|| {
                panic!(
                    "match of seed {}: a hit from turn {}, which it does not have",
                    m.seed, h.from_turn
                )
            });
            let t = &mut tally[from];
            t.hits += 1;
            t.damage += h.damage;
            if h.friendly {
                t.friendly += h.damage;
            }
            if h.popped {
                t.pops = t.pops.saturating_add(1);
                if h.friendly {
                    t.own_pops = t.own_pops.saturating_add(1);
                }
            }
        }
        // what the turn gave back (a rewind) counts from its end, where the record has every ball's HP
        if turn.hp.len() == hp.len() {
            hp.copy_from_slice(&turn.hp);
        }
    }

    let (mut firsts, mut first, mut lows) = (Vec::new(), [[true; 3]; 2], BTreeSet::new());
    let mut turns = Vec::with_capacity(m.turns.len());
    for (turn, t) in m.turns.iter().zip(&tally) {
        if turn.play == Play::Over {
            continue;
        }
        let side = turn.side.index();
        let special = match &turn.play {
            Play::Special { level, name, .. } => {
                if mem::replace(&mut first[side][place(*level)], false) {
                    firsts.push((turn.t_one, side, name.clone()));
                }
                if *level == Level::Low {
                    lows.insert(name.clone());
                }
                let shown = match level {
                    Level::Lv2 => 2,
                    Level::Lv3 => 3,
                    Level::Low => 0,
                };
                Some((shown, name.clone()))
            }
            _ => None,
        };
        turns.push(TurnMark {
            t: turn.t_one,
            side: u8::from(turn.side == Side::B),
            ball: turn.ball.map_or(0, |b| m.balls[b].idx),
            damage: t.damage,
            friendly: t.friendly,
            pops: t.pops,
            own_pops: t.own_pops,
            special,
            ko: ko_from == Some(turn.n),
            cover_only: turn.ball.is_some() && t.hits == 0 && turn.traces.iter().any(|tr| !tr.contacts.is_empty()),
            through_hole: turn.through_hole,
            lost: turn.play == Play::Lost,
        });
    }
    let total = totals(m, &hp);
    Story {
        seed: m.seed,
        winner: ko.map(|(winner, ..)| winner.index()),
        t_ko: ko.map(|(.., t)| t),
        lead_changes,
        lc_t,
        winner_hp: ko.map_or(HP_SIDE / SHOWN, |(winner, ..)| total[winner.index()] / SHOWN),
        firsts: firsts.clone(),
        caps: firsts,
        max_gap: 0.0,
        lows: lows.into_iter().collect(),
        lead,
        turns,
    }
}

/// The match `m` read ([`bar_story`]) and judged against `sheet`: its candidate, with the match's seed.
///
/// # Panics
/// As [`bar_story`], and on a turn whose shooter is a ball the match does not have, which the engine never records.
pub fn judge(m: &Match, sheet: &BarSheet) -> Candidate {
    let story = bar_story(m);
    let verdict = verdict(&story, &played(m), sheet);
    Candidate {
        seed: m.seed,
        story,
        verdict,
    }
}

/// The Bar Fight `setup` makes, played as the search plays it (`bf_barfight::run` without what only the picture
/// draws) and judged against `sheet`, the candidate's seed the set-up's: the fight a Bar Fight's search, statistics
/// and balance hand to [`crate::search_by`], [`crate::stats_by`] and [`crate::auto_balance_by`]. Refused in words where
/// a handicap or the damage scale is not a finite number (no fight file or balance gives one).
///
/// # Errors
/// The words that say which number is not a finite number.
pub fn fight_bar(setup: &Setup, sheet: &BarSheet) -> Result<Candidate, String> {
    for (name, x) in setup.names.iter().zip(setup.handicap) {
        if !x.is_finite() {
            return Err(format!("{name}'s handicap {x} is not a finite number"));
        }
    }
    if !setup.dmg_scale.is_finite() {
        return Err(format!("the damage scale {} is not a finite number", setup.dmg_scale));
    }
    Ok(judge(&bf_barfight::run(setup, false), sheet))
}

/// Bar Fight's balance target for a match on `clock`: half the wins, and the mean K.O. time at the mean of the K.O.
/// turns' ones (the turns whose first hit lands in the K.O. window, [`Clock::ko_turns`]), a match with no K.O.
/// counting at the video's end (61 s); in the band at 40 to 60 % and within a bar of that time either way: the K.O.
/// turn's two bars where there is one, from one turn's one to the other's where there are two. A clock with no K.O.
/// turn, at which no Bar Fight is played, aims at the one of [`Clock::ko_mean`]'s turn 10.5.
pub fn bar_balance_target(clock: &Clock) -> BalanceTarget {
    let turns = clock.ko_turns();
    let ko = if turns.is_empty() {
        2.0 * clock.ko_mean() * clock.bar
    } else {
        turns.iter().map(|&n| clock.t_one(n)).sum::<f64>() / turns.len() as f64
    };
    BalanceTarget {
        win_share: 0.5,
        ko,
        ko_by: KoBy::Mean,
        band_win: (0.40, 0.60),
        band_ko: (ko - clock.bar, ko + clock.bar),
        no_ko: Some(VIDEO_END),
    }
}

/// The match's K.O., where it has a whole one (winner, K.O. turn and time, which the engine sets together): the
/// winner, the K.O. turn and when the K.O. counts (see the module's notes).
fn ko_of(m: &Match) -> Option<(Side, u32, f64)> {
    let (Some(winner), Some(n), Some(t)) = (m.winner, m.ko_turn, m.t_ko) else {
        return None;
    };
    let over = (m.turns.iter()).any(|turn| turn.n == n && turn.play == Play::Over);
    Some((winner, n, if over { t } else { m.clock.t_one(n) }))
}

/// The sides' totals of the balls' HP `hp`, in shown HP, side A's first, each summed in the balls' order.
fn totals(m: &Match, hp: &[f64]) -> [f64; 2] {
    let mut sum = [0.0; 2];
    for (ball, &x) in m.balls.iter().zip(hp) {
        sum[ball.side.index()] += x;
    }
    sum
}

/// What the verdict reads off the match `m` besides its story.
fn played(m: &Match) -> Played<'_> {
    let mut shot = vec![false; m.balls.len()];
    let mut fired = [[false; 3]; 2];
    for turn in &m.turns {
        if let Some(b) = turn.ball {
            shot[b] = true;
        }
        if let Play::Special { level, .. } = &turn.play {
            fired[turn.side.index()][place(*level)] = true;
        }
    }
    let mut silent = [0; 2];
    for (ball, _) in (m.balls.iter().zip(&shot)).filter(|&(_, &shot)| !shot) {
        silent[ball.side.index()] += 1;
    }
    Played {
        names: &m.names,
        silent,
        fired,
    }
}

/// The verdict on a match of story `st`, `p` what it played, against `sheet` (see the module's notes): boxing's
/// [`crate::score::score`] term by term, with no close-finish term and the specials fired in place of the captions.
fn verdict(st: &Story, p: &Played, sheet: &BarSheet) -> Verdict {
    // tko = st['t_ko'] or 99, as boxing's
    let tko = st.t_ko.filter(|&t| t != 0.0).unwrap_or(NO_KO_T);
    let ko_ok = sheet.t_ko.0 <= tko && tko <= sheet.t_ko.1;
    let lc_ok = st.lead_changes >= sheet.min_lead_changes;
    let balls_ok = p.silent == [0, 0];
    let specials_ok = p.fired.iter().all(|f| f[LV2] && f[LV3]);
    let fits = ko_ok && lc_ok && balls_ok && specials_ok;

    let lc = i64::from(st.lead_changes);
    let fired = p.fired.iter().flatten().filter(|&&f| f).count() as i64;
    let mut s = 0.0;
    s += 2.0 * 4.min(lc - 2) as f64;
    s += 3.0 * f64::from(u8::from(st.lc_t.iter().any(|&t| t > LATE))); // a late lead change
    s += 1.5 * (fired - SPECIALS_TO_FIT) as f64;
    s += 2.0 * f64::from(u8::from(p.fired.iter().all(|f| f[LOW]))); // both low specials
    s -= 2.0 * (tko - KO_AIM).abs();

    let mut misses = Vec::new();
    if !ko_ok && st.t_ko.is_none() {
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
        if !lc_ok {
            let plural = if st.lead_changes == 1 { "" } else { "s" };
            misses.push(format!(
                "{} lead change{plural} (needs {})",
                st.lead_changes, sheet.min_lead_changes
            ));
        }
        for (name, &silent) in p.names.iter().zip(&p.silent) {
            match silent {
                0 => {}
                1 => misses.push(format!("a {name} ball never shot")),
                k => misses.push(format!("{k} {name} balls never shot")),
            }
        }
        for (name, fired) in p.names.iter().zip(&p.fired) {
            for (level, shown) in [(LV2, "LV2"), (LV3, "LV3")] {
                if !fired[level] {
                    misses.push(format!("{name} never fired its {shown}"));
                }
            }
        }
    }
    Verdict {
        fits,
        score: round_nd(s, 2),
        misses,
    }
}

#[cfg(test)]
mod tests;
