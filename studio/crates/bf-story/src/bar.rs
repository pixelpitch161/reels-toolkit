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
//! popped) and each side fired its LV2 and its LV3. The score then picks the best story among the fits, by what a
//! viewer remembers of a match ([`Moments`]): no empty turns and no special wasted, shots that hurt or pop two balls, a
//! winner who was behind, the lead in balls going to and fro, the HP lead changing late, a big last blow, no special a
//! third time, a K.O. near 51 s. Boxing's other terms have nothing to read here: no close finish (a stomp ranks as a
//! close finish does), no caption times, no gap.

use std::collections::BTreeSet;
use std::mem;

use bf_barfight::kit::Level;
use bf_barfight::time::{Clock, HP_SIDE, KO_WINDOW, ko_mean, ko_turns};
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Moments, Play, Setup, Side, Status};
use bf_core::py::round_nd;

use crate::balance::{BalanceTarget, KoBy, Pick};
use crate::score::{Verdict, ko_time, misses_with};
use crate::search::Candidate;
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
/// What a turn that hurts nobody costs, and a special that hurts nobody on top of it.
const EMPTY: f64 = 3.0;
/// What a turn that hurts two balls or more is worth, and how many of them count.
const WIDE: (f64, usize) = (1.5, 4);
/// What one shot popping two balls is worth.
const DOUBLE_POP: f64 = 4.0;
/// What each ball the winner was once behind is worth, and how many count.
const BEHIND: (f64, usize) = (3.0, 2);
/// What each change of the lead in balls is worth, and how many count.
const BALL_LEAD: (f64, usize) = (2.0, 3);
/// What the HP lead changing after [`LATE`] is worth.
const LATE_LEAD: f64 = 3.0;
/// The K.O.'s number counts up to the first figure, a point for every so many HP of the second.
const KO_NUMBER: (f64, f64) = (200.0, 40.0);
/// What a K.O. by a special is worth.
const KO_BY_SPECIAL: f64 = 2.0;
/// How often a side may fire the same special before each time more costs this much.
const SAME_SPECIAL: (usize, f64) = (2, 2.0);
/// What each second between the K.O. and [`KO_AIM`] costs.
const OFF_AIM: f64 = 0.5;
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
    /// The glasses its hits broke and left the ball in: with one or two balls a side a ball wears more than one, and the
    /// blow that breaks one knocks it to another place. None of them is a pop.
    pub glasses: u8,
    /// The ball its hardest hit fell on: its side (0 for A, 1 for B) and its place among its side's balls, from 0. `None`
    /// where no hit took anything off a ball.
    pub struck: Option<(u8, u8)>,
    /// The special it fired: its level (2 or 3, 0 for the low special) and its name, as its fighter's kit has it.
    pub special: Option<(u8, String)>,
    /// Whether one of its hits was the K.O.: it popped the loser's last ball.
    pub ko: bool,
    /// Whether its shot touched cover and no ball.
    pub cover_only: bool,
    /// Whether the side lost the turn: its only live balls were frozen, and nobody shot.
    pub lost: bool,
}

/// Bar Fight's beat sheet (design 8.3): the windows a match must meet to fit. Every ball shooting and each side firing
/// its LV2 and LV3 are rules with no setting.
#[derive(Clone, Debug, PartialEq)]
pub struct BarSheet {
    /// The K.O. must count in this window, in seconds on the video clock, both ends included (48.5 to 53.5).
    pub t_ko: (f64, f64),
    /// At least this many lead changes (2; the desk's "Also accept 1 lead change" makes it 1).
    pub min_lead_changes: u32,
    /// What a story's HP figure is multiplied by to show it (10: the story's 100 is a side's 1000).
    pub hp_x: f64,
}

impl BarSheet {
    /// The design's sheet: the K.O. between 0:48.5 and 0:53.5, two lead changes, HP shown times 10.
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
    /// How many times each side fired its LV2, its LV3 and its low special.
    fired: [[usize; 3]; 2],
    /// What a viewer remembers of it.
    moments: Moments,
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
    /// The glasses they broke and left the ball in.
    glasses: u8,
    /// The hardest of them that took something off a ball: the HP and the ball, its place in the match's list.
    hardest: Option<(f64, usize)>,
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
            if h.damage > t.hardest.map_or(0.0, |(damage, _)| damage) {
                t.hardest = Some((h.damage, h.ball));
            }
            if h.popped {
                t.pops = t.pops.saturating_add(1);
                if h.friendly {
                    t.own_pops = t.own_pops.saturating_add(1);
                }
            }
            let broke = |s: &&Status| s.what == StatusKind::Shell && s.ball == h.ball && s.t == h.t;
            let glasses = turn.status.iter().filter(broke).count();
            t.glasses = t.glasses.saturating_add(u8::try_from(glasses).unwrap_or(u8::MAX));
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
            glasses: t.glasses,
            struck: t
                .hardest
                .map(|(_, b)| (u8::from(m.balls[b].side == Side::B), m.balls[b].idx)),
            special,
            ko: ko_from == Some(turn.n),
            cover_only: turn.ball.is_some() && t.hits == 0 && turn.traces.iter().any(|tr| !tr.contacts.is_empty()),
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
/// turns' ones (the turns whose first hit lands in the K.O. window, [`ko_turns`]), a match with no K.O.
/// counting at the video's end (61 s); in the band at 40 to 60 % and within a bar of that time either way: the K.O.
/// turn's two bars where there is one, from one turn's one to the other's where there are two. A clock with no K.O.
/// turn, at which no Bar Fight is played, aims at the one of [`ko_mean`]'s turn 10.5.
///
/// Its search runs six rounds and reports the measured handicap nearest the middle of the band ([`Pick::BestMeasured`],
/// ruling R44): a set-up's figures can still move in steps as the handicap does, though each hit's damage is spread
/// ([`bf_barfight::play::SPREAD`]), and the middle of a bracket may lie across one.
pub fn bar_balance_target(clock: &Clock) -> BalanceTarget {
    let turns = ko_turns(clock);
    let ko = if turns.is_empty() {
        clock.t_one(1) + 2.0 * (ko_mean(clock) - 1.0) * clock.bar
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
        rounds: 6,
        pick: Pick::BestMeasured,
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
    let mut fired = [[0; 3]; 2];
    for turn in &m.turns {
        if let Some(b) = turn.ball {
            shot[b] = true;
        }
        if let Play::Special { level, .. } = &turn.play {
            fired[turn.side.index()][place(*level)] += 1;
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
        moments: Moments::of(m),
    }
}

/// The verdict on a match of story `st`, `p` what it played, against `sheet` (see the module's notes). Its misses open
/// with boxing's own words for the K.O. (or "no K.O." alone) and the lead changes ([`crate::score::misses_with`]), the
/// K.O. time from one decimal, then come the balls that never shot and the LV2s and LV3s never fired.
fn verdict(st: &Story, p: &Played, sheet: &BarSheet) -> Verdict {
    let tko = ko_time(st);
    let ko_ok = sheet.t_ko.0 <= tko && tko <= sheet.t_ko.1;
    let lc_ok = st.lead_changes >= sheet.min_lead_changes;
    let balls_ok = p.silent == [0, 0];
    let specials_ok = p.fired.iter().all(|f| f[LV2] > 0 && f[LV3] > 0);
    let fits = ko_ok && lc_ok && balls_ok && specials_ok;

    let m = &p.moments;
    let count = |(worth, most): (f64, usize), n: usize| worth * n.min(most) as f64;
    let when = |worth: f64, yes: bool| if yes { worth } else { 0.0 };
    let mut s = 0.0;
    s -= EMPTY * (m.empty() + m.wasted()) as f64;
    s += count(WIDE, m.wide());
    s += when(DOUBLE_POP, m.double_pop());
    s += count(BEHIND, m.behind);
    s += count(BALL_LEAD, m.ball_leads);
    s += when(LATE_LEAD, st.lc_t.iter().any(|&t| t > LATE));
    s += m.ko_number.min(KO_NUMBER.0) / KO_NUMBER.1;
    s += when(KO_BY_SPECIAL, m.ko_by_special);
    s -= SAME_SPECIAL.1 * m.same_special.saturating_sub(SAME_SPECIAL.0) as f64;
    s -= OFF_AIM * (tko - KO_AIM).abs();

    let misses = misses_with(st, sheet.t_ko, sheet.min_lead_changes, 1, |misses| {
        for (name, &silent) in p.names.iter().zip(&p.silent) {
            match silent {
                0 => {}
                1 => misses.push(format!("a {name} ball never shot")),
                k => misses.push(format!("{k} {name} balls never shot")),
            }
        }
        for (name, fired) in p.names.iter().zip(&p.fired) {
            for (level, shown) in [(LV2, "LV2"), (LV3, "LV3")] {
                if fired[level] == 0 {
                    misses.push(format!("{name} never fired its {shown}"));
                }
            }
        }
    });
    Verdict {
        fits,
        score: round_nd(s, 2),
        misses,
    }
}

#[cfg(test)]
mod tests;
