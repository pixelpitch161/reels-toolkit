use std::sync::Arc;

use bf_core::fightfile::Game;
use bf_dive::record::{Match, Play};
use bf_story::TurnMark;
use bf_story::stage_dive::{self, Facts, Mark, Tag};

use crate::wording;

/// The first use of an ability in a fight.
#[derive(Clone, Debug, PartialEq)]
pub struct AbilityMark {
    /// Seconds into the video, as the story's other times.
    pub t: f32,
    /// Which fighter (0 or 1).
    pub who: usize,
    /// The ability's name as shown ("Snake dance").
    pub name: String,
}

/// What a Stage Dive's cards, timeline and tags tell of its fight beside what every game's story has.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// What the fight came to: its sides and fighters, who led when, and its tags.
    pub facts: Facts,
    /// Its turns, in order.
    pub marks: Vec<Mark>,
    /// A bar in seconds, as long as a turn is.
    pub bar: f64,
    /// Every fighter's roster name and side, as the match numbers them.
    pub fighters: Vec<(String, u8)>,
}

impl Told {
    /// What the fight `m` tells.
    pub fn of(m: &Match) -> Told {
        Told {
            facts: stage_dive::facts(m),
            marks: stage_dive::marks(m),
            bar: m.clock.bar,
            fighters: m.fighters.iter().map(|f| (f.name.clone(), f.side)).collect(),
        }
    }

    /// What fighter `f` is called: "Flute", or "Flute 2" where more of them fight.
    pub fn name_of(&self, f: usize) -> String {
        let Some((key, _)) = self.fighters.get(f) else {
            return String::new();
        };
        let name = wording::display_name(key);
        let same = |i: &usize| self.fighters[*i].0 == *key;
        if (0..self.fighters.len()).filter(same).count() < 2 {
            return name;
        }
        format!("{name} {}", (0..=f).filter(same).count())
    }

    /// A turn in words: who hit whom and how hard, and who went out: "Tuba's Oompah hits Flute for 240 and Harp for 120.
    /// Harp is out."
    pub fn turn_words(&self, m: &Mark) -> String {
        let who = self.name_of(m.who);
        let list = |hits: &[String]| wording::list(&hits.iter().map(String::as_str).collect::<Vec<_>>());
        let by_it = |h: &&(usize, u32, usize)| h.2 == m.who;
        let hits: Vec<String> = (m.hurt.iter().filter(by_it))
            .map(|h| format!("{} for {}", self.name_of(h.0), h.1))
            .collect();
        let mut words = match (m.play, m.name.map(wording::display_name)) {
            (Play::Move(_), Some(name)) if hits.is_empty() => format!("{who} plays {name}."),
            (Play::Move(_), Some(name)) => format!("{who}'s {name} hits {}.", list(&hits)),
            (Play::Missed, _) => format!("{who} misses a turn."),
            (Play::Spoilt(_), Some(name)) => format!("{who} tries {name}."),
            (Play::Taken, _) => format!("{who} has no say in its turn."),
            _ => format!("{who} moves."),
        };
        // (what stays of somebody else's move hit meanwhile)
        for (whom, dmg, _) in m.hurt.iter().filter(|h| !by_it(h)) {
            words.push_str(&format!(" {} loses {dmg}.", self.name_of(*whom)));
        }
        if !m.outs.is_empty() {
            let outs: Vec<String> = m.outs.iter().map(|&f| self.name_of(f)).collect();
            let are = if outs.len() == 1 { "is" } else { "are" };
            words.push_str(&format!(" {} {are} out.", list(&outs)));
        }
        words
    }

    /// What is played at `t` seconds of the video, in words; `None` before the first turn and after the last. Nobody
    /// waits for a missed turn, so it is told with the one after it, on the same bar.
    pub fn words_at(&self, t: f64) -> Option<String> {
        let now = self.marks.iter().filter(|m| (m.from..m.from + self.bar).contains(&t));
        let words: Vec<String> = now.map(|m| self.turn_words(m)).collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// That `side` won, as the desk names it: "Flutes win", "Flute's team wins", and a fighter of its own, "Tuba wins".
    pub fn won_by(&self, side: usize) -> Option<String> {
        let of_side = |f: &usize| usize::from(self.fighters[*f].1) == side;
        let its: Vec<usize> = (0..self.fighters.len()).filter(of_side).collect();
        if let [one] = its[..] {
            return Some(format!("{} wins", self.name_of(one)));
        }
        let names: Vec<&str> = its.iter().map(|&f| self.fighters[f].0.as_str()).collect();
        let first = names.first()?;
        let alike = names.iter().all(|name| name == first);
        let wins = if alike { "win" } else { "wins" };
        Some(format!("{} {wins}", wording::side_name(&names)))
    }

    /// How many of `side`'s fighters are still in at the end.
    pub fn standing(&self, side: usize) -> usize {
        (self.fighters.iter().zip(&self.facts.fighters))
            .filter(|((_, s), sums)| usize::from(*s) == side && sums.out.is_none())
            .count()
    }
}

/// What the interface shows about one seed's fight.
#[derive(Clone, Debug, PartialEq)]
pub struct StoryView {
    pub seed: u64,
    /// The fighter who won, or a Stage Dive's side.
    pub winner: Option<usize>,
    pub t_ko: Option<f64>,
    /// The winner's shown HP at the end (a side's, all its fighters' together).
    pub winner_hp: f64,
    pub lead_changes: u32,
    pub score: f64,
    pub fits: bool,
    pub misses: Vec<String>,
    pub t_fight: f64,
    /// (seconds, hp[0] - hp[1]) after each hit; a Stage Dive's in hundredths of all the health a side starts with, and
    /// none in a Free For All.
    pub lead: Vec<(f32, f32)>,
    pub firsts: Vec<AbilityMark>,
    /// How many shown HP one engine HP is (the fight file's `hp_shown`: 10 in a rework fight, else 1).
    pub hp_x: f64,
    /// When each counted lead change happened, in seconds of the video (the engine's `lc_t`).
    pub lc_t: Vec<f32>,
    /// The game the fight was played in: its tags, highlights and card times are the game's, and a Bar Fight or a
    /// Stage Dive shows its turn strip where a boxing fight shows its ribbon.
    pub game: Game,
    /// A Bar Fight's turns in order, what each did (the story's `turns`: turn `n`, from 1, is `turns[n - 1]`), and a
    /// Stage Dive's read the same way; empty for boxing.
    pub turns: Vec<TurnMark>,
    /// What a Stage Dive's tags, result words, highlights and turn strip read; `None` for boxing and Bar Fight.
    pub dive: Option<Arc<Told>>,
}

/// A word for what kind of fight a story is (US12), shown on its fight card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StoryTag {
    /// The winner was 120 shown HP or more behind. (A Stage Dive's tags are its story's own: [`Tag`].)
    Comeback,
    /// Won with 10 shown HP or less (a Bar Fight's winners with [`BAR_PHOTO_FINISH`], 12, or less).
    PhotoFinish,
    /// Four lead changes or more.
    BackAndForth,
    /// The last lead change came 3 s or less before the K.O. (in a Bar Fight: in the K.O. turn or the one before).
    LastSecondSwing,
    /// Bar Fight: one shot popped two balls or more (SR2).
    TwoInOne,
    /// Bar Fight: a side popped one of its own balls (SR3).
    FriendlyFire,
    /// Bar Fight: teams of 2 or more, the winners down to their last ball (SR4).
    LastBallStanding,
    /// Bar Fight: the winners ended with [`STOMP`], 275, shown HP or more (of their 1000). Stage Dive: the winners
    /// lost nobody, or have a lot of their health left.
    Stomp,
    /// Stage Dive: the last one of its team won against two or more.
    OneAgainstMany,
    /// Stage Dive: the last attack knocked out two or more.
    DoubleKnockOut,
}

/// Boxing's tags, in the order the chips and the cards show them.
const BOXING_TAGS: [StoryTag; 4] = [
    StoryTag::Comeback,
    StoryTag::PhotoFinish,
    StoryTag::BackAndForth,
    StoryTag::LastSecondSwing,
];
/// Bar Fight's tags: boxing's four, then its own four.
const BAR_TAGS: [StoryTag; 8] = [
    StoryTag::Comeback,
    StoryTag::PhotoFinish,
    StoryTag::BackAndForth,
    StoryTag::LastSecondSwing,
    StoryTag::TwoInOne,
    StoryTag::FriendlyFire,
    StoryTag::LastBallStanding,
    StoryTag::Stomp,
];

/// Stage Dive's tags, in its story's order ([`Tag::ALL`]).
const DIVE_TAGS: [StoryTag; 7] = [
    StoryTag::Comeback,
    StoryTag::PhotoFinish,
    StoryTag::BackAndForth,
    StoryTag::LastSecondSwing,
    StoryTag::OneAgainstMany,
    StoryTag::DoubleKnockOut,
    StoryTag::Stomp,
];

/// The tags a fight of `game` can earn, in the order the chips and the cards show them.
pub fn tags_for(game: Game) -> &'static [StoryTag] {
    match game {
        Game::Boxing => &BOXING_TAGS,
        Game::BarFight => &BAR_TAGS,
        Game::StageDive => &DIVE_TAGS,
    }
}

impl StoryTag {
    pub fn words(self) -> &'static str {
        match self {
            StoryTag::Comeback => "Comeback",
            StoryTag::PhotoFinish => "Photo finish",
            StoryTag::BackAndForth => "Back and forth",
            StoryTag::LastSecondSwing => "Last-second swing",
            StoryTag::TwoInOne => "Two in one",
            StoryTag::FriendlyFire => "Friendly fire",
            StoryTag::LastBallStanding => "Last ball standing",
            StoryTag::Stomp => "Stomp",
            StoryTag::OneAgainstMany => Tag::OneAgainstMany.words(),
            StoryTag::DoubleKnockOut => Tag::DoubleKnockOut.words(),
        }
    }
}

/// Shown HP the winner must have been behind for a comeback.
pub const COMEBACK: f64 = 120.0;
/// Shown HP the winner may have left for a photo finish.
const PHOTO_FINISH: f64 = 10.0;
/// Shown HP a Bar Fight's winners may have left for a photo finish (of a side's 1000): set so the tag marks about as
/// many fits as boxing's 10 HP does. Measured over 12 balanced pairs at the desk's defaults (3 a side), the first 150
/// fits of 3000 seeds or fewer each: boxing's 10 HP marked 9.0 % of 1025 fits; a Bar Fight's 30 HP 23.8 % of 1261,
/// its 12 HP 9.9 %.
pub const BAR_PHOTO_FINISH: f64 = 12.0;
/// Shown HP a Bar Fight's winners must have left for a stomp (of a side's 1000): set so the tag marks about as many
/// fits as [`BAR_PHOTO_FINISH`] does (ruling R49; the design's 500 marked 2 of 1261). Measured on the same fits as
/// Photo finish: its 12 HP marked 9.9 %; 275 HP 9.8 %, 250 HP 10.3 %, 300 HP 9.5 %. At 3 a side 7.5 % of fits end
/// with the winners on 333 or 334 shown HP, one ball's whole share, so any line from 270 to 330 marks 9.4 to 9.8 %.
pub const STOMP: f64 = 275.0;
/// Lead changes for back and forth.
const BACK_AND_FORTH: u32 = 4;
/// The most tags a Bar Fight's card shows, the share of its pair's fights over which a tag tells none of them apart, and
/// how many fights that share is read from at least. Tried on 80 fights each of five pairs: 1 card in 3 to 2 in 3 without
/// a tag, 1 in 80 to 1 in 5 with two.
const MOST_TAGS: usize = 2;
const COMMON: f64 = 0.4;
const ENOUGH_FITS: usize = 10;
/// A side's shown HP in a Bar Fight, and what fills a turn's block where a side has one ball: half of it, since no turn of
/// such a match takes a whole ball and most would stand low.
const SIDE_HP: f64 = 1000.0;
const HALF_BALL: f64 = 500.0;
/// How many turns apart a Bar Fight card's three moments are at least.
const APART: usize = 2;
/// Seconds before the K.O. the last lead change must come for a last-second swing.
const LAST_SECOND: f32 = 3.0;
/// Seconds a Bar Fight's highlight moment starts before a turn's first hit and ends after the turn's end.
const BAR_MARGIN: f32 = 0.6;
/// Seconds a Stage Dive's highlight moment starts before its turn and ends after it.
const DIVE_MARGIN: f32 = 0.3;
/// Room for rounding when a time or a lead sits on one of the lines above.
const EPS: f32 = 1e-4;

/// The tags `s` earns, in [`tags_for`]'s order for its game.
pub fn tags(s: &StoryView) -> Vec<StoryTag> {
    tags_for(s.game).iter().copied().filter(|&tag| earns(s, tag)).collect()
}

/// How many of `fits` earn each tag of `game`, in [`tags_for`]'s order: what the cards' chips count and what
/// [`telling`] reads.
pub fn tag_counts(game: Game, fits: &[&StoryView]) -> Vec<(StoryTag, usize)> {
    let mut counts: Vec<(StoryTag, usize)> = tags_for(game).iter().map(|&tag| (tag, 0)).collect();
    for tag in fits.iter().flat_map(|s| tags(s)) {
        if let Some(count) = counts.iter_mut().find(|c| c.0 == tag) {
            count.1 += 1;
        }
    }
    counts
}

/// The tags of `s` that its card or its review tile shows. Boxing's and a Stage Dive's are all it earns. A Bar Fight's are
/// the ones that set it apart among the pair's `fits` fights that fit, `counts` of which earn each: the rarest first, at most [`MOST_TAGS`], and
/// none that more than [`COMMON`] of them have (nine in ten fights of one pair end with the last ball standing). With no
/// counts (the review wall knows three fights of a pair) the first of its tags.
pub fn telling(s: &StoryView, counts: &[(StoryTag, usize)], fits: usize) -> Vec<StoryTag> {
    let mut own = tags(s);
    if s.game != Game::BarFight {
        return own;
    }
    let count = |tag: StoryTag| counts.iter().find(|c| c.0 == tag).map_or(0, |c| c.1);
    if fits >= ENOUGH_FITS {
        own.retain(|&tag| count(tag) as f64 <= COMMON * fits as f64);
    }
    // (a stable sort: tags as rare as each other keep their order)
    own.sort_by_key(|&tag| count(tag));
    own.truncate(MOST_TAGS);
    own
}

/// How many balls a side a Bar Fight's story has: one more than the highest place of a ball that shot or was struck
/// (every ball shoots, so none is missed); 1 for a story with no turns.
pub fn balls_a_side(s: &StoryView) -> usize {
    let places = (s.turns.iter()).flat_map(|m| [(!m.lost).then_some(m.ball), m.struck.map(|(_, ball)| ball)]);
    1 + places.flatten().max().map_or(0, usize::from)
}

/// The shown HP that fill a turn's block of the strip: one whole ball's, a side's 1000 over its balls; half of that where a
/// side has one ball.
pub fn whole_ball(s: &StoryView) -> f64 {
    match balls_a_side(s) {
        1 => HALF_BALL,
        balls => SIDE_HP / balls as f64,
    }
}

/// How many balls a side a Bar Fight had and how many of them its winners kept, read off the pops: each turn's count against
/// the shooter's side (`own_pops`) and the other (the rest), and the losers lost every ball. None without a winner, for a
/// boxing fight, or where the pops make no sense.
pub fn winners_left(s: &StoryView) -> Option<(usize, usize)> {
    let w = s.winner.filter(|&w| w < 2 && s.game == Game::BarFight)?;
    let mut popped = [0usize; 2];
    for m in &s.turns {
        let side = usize::from(m.side.min(1));
        popped[side] += usize::from(m.own_pops);
        popped[1 - side] += usize::from(m.pops.saturating_sub(m.own_pops));
    }
    let balls = popped[1 - w];
    let left = balls.checked_sub(popped[w])?;
    (left > 0).then_some((balls, left))
}

/// What turn `i` of a Bar Fight (its place in the turns, from 0) did, in one line, its side by the fighters' `names`:
/// "Turn 9, Tuba: Oompah (LV2), 219 HP, 1 ball popped". None where the story has no such turn.
pub fn turn_words(s: &StoryView, i: usize, names: &[String; 2]) -> Option<String> {
    let m = s.turns.get(i)?;
    let head = format!("Turn {}, {}:", i + 1, names[usize::from(m.side.min(1))]);
    if m.lost {
        return Some(format!("{head} frozen, no shot"));
    }
    let special = m.special.as_ref().map(|(level, name)| {
        let level = match level {
            0 => "low".to_string(),
            n => format!("LV{n}"),
        };
        format!("{} ({level})", wording::move_name(name))
    });
    if m.cover_only {
        let shot = special.map(|s| format!("{s} ")).unwrap_or_default();
        return Some(format!("{head} {shot}hits cover"));
    }
    let shown = |hp: f64| if hp.is_finite() { hp.max(0.0).round() as u64 } else { 0 };
    let (theirs, own) = (shown(m.damage - m.friendly), shown(m.friendly));
    let mut facts: Vec<String> = special.into_iter().collect();
    match (theirs, own) {
        (0, 0) => facts.push("no damage".to_string()),
        (0, own) => facts.push(format!("{own} HP off its own side")),
        (hp, 0) => facts.push(format!("{hp} HP")),
        (hp, own) => facts.push(format!("{hp} HP, and {own} off its own side")),
    }
    let popped = |n: u8, whose: &str| {
        let balls = if n == 1 { "ball" } else { "balls" };
        format!("{n} {whose}{balls} popped")
    };
    let own_pops = m.own_pops.min(m.pops);
    if m.pops > own_pops && !m.ko {
        facts.push(popped(m.pops - own_pops, ""));
    }
    if own_pops > 0 {
        facts.push(popped(own_pops, "own "));
    }
    // (one or two balls a side wear more than one glass: a ball whose last one holds is not popped)
    if m.glasses > 0 {
        facts.push(wording::plural(u64::from(m.glasses), "glass broken", "glasses broken"));
    }
    if m.ko {
        facts.push("the K.O.".to_string());
    }
    Some(format!("{head} {}", facts.join(", ")))
}

/// Whether `s` earns `tag`. Bar Fight's own four are read off its turns, so a boxing fight (no turns) never earns them;
/// a Stage Dive's story has read its own ([`Facts::tags`]).
fn earns(s: &StoryView, tag: StoryTag) -> bool {
    if s.game == Game::StageDive {
        return s
            .dive
            .as_ref()
            .is_some_and(|d| d.facts.tags.iter().any(|&t| tag_of(t) == tag));
    }
    let won = s.winner.is_some();
    match tag {
        StoryTag::Comeback => deficit(s) >= COMEBACK - f64::from(EPS),
        StoryTag::PhotoFinish => {
            let most = match s.game {
                Game::Boxing | Game::StageDive => PHOTO_FINISH,
                Game::BarFight => BAR_PHOTO_FINISH,
            };
            won && s.winner_hp <= most
        }
        StoryTag::BackAndForth => s.lead_changes >= BACK_AND_FORTH,
        StoryTag::LastSecondSwing => last_second_swing(s),
        StoryTag::TwoInOne => s.turns.iter().any(|m| m.pops >= 2),
        StoryTag::FriendlyFire => s.turns.iter().any(|m| m.own_pops > 0),
        StoryTag::LastBallStanding => last_ball_standing(s),
        StoryTag::Stomp => won && s.winner_hp >= STOMP,
        StoryTag::OneAgainstMany | StoryTag::DoubleKnockOut => false,
    }
}

/// A tag of a Stage Dive's story as the desk has it.
fn tag_of(tag: Tag) -> StoryTag {
    match tag {
        Tag::Comeback => StoryTag::Comeback,
        Tag::PhotoFinish => StoryTag::PhotoFinish,
        Tag::BackAndForth => StoryTag::BackAndForth,
        Tag::LastSecondSwing => StoryTag::LastSecondSwing,
        Tag::OneAgainstMany => StoryTag::OneAgainstMany,
        Tag::DoubleKnockOut => StoryTag::DoubleKnockOut,
        Tag::Stomp => StoryTag::Stomp,
    }
}

/// Whether the last lead change came late: 3 s or less before the K.O.; in a Bar Fight, in the K.O. turn or the one
/// before (from that turn's aim on).
fn last_second_swing(s: &StoryView) -> bool {
    let (Some(ko), Some(&last)) = (ko(s), s.lc_t.last()) else {
        return false;
    };
    if !last.is_finite() {
        return false;
    }
    match (s.game, ko_mark(s)) {
        (Game::BarFight, Some((i, bar))) => last >= s.turns[i.saturating_sub(1)].t as f32 - bar - EPS,
        _ => ko - last <= LAST_SECOND + EPS,
    }
}

/// Whether a Bar Fight's winners were down to their last ball, in teams of 2 or more ([`winners_left`]).
fn last_ball_standing(s: &StoryView) -> bool {
    winners_left(s).is_some_and(|(balls, left)| balls >= 2 && left == 1)
}

/// The winner's biggest deficit, in shown HP: how far the lead ran against them at worst (0 when it never did, and
/// with no winner).
pub fn deficit(s: &StoryView) -> f64 {
    let leads = s.lead.iter().map(|&(_, l)| l).filter(|l| l.is_finite());
    let behind = match s.winner {
        Some(0) => leads.fold(0.0f32, |worst, l| worst.max(-l)),
        Some(1) => leads.fold(0.0f32, |worst, l| worst.max(l)),
        _ => 0.0,
    };
    f64::from(behind) * s.hp_x
}

/// The K.O. time, when there is a usable one.
fn ko(s: &StoryView) -> Option<f32> {
    let ko = s.t_ko? as f32;
    (ko.is_finite() && ko > 0.0).then_some(ko)
}

/// The K.O. turn of a Bar Fight or a Stage Dive, the number the cards give it (from 1). None without a K.O., or without
/// turns.
pub fn ko_turn(s: &StoryView) -> Option<usize> {
    if s.game == Game::StageDive {
        ko(s)?;
        return dive_ko(s.dive.as_ref()?).map(|i| i + 1);
    }
    ko_mark(s).map(|(i, _)| i + 1)
}

/// A Stage Dive's K.O. turn, its place in the turns (from 0).
fn dive_ko(d: &Told) -> Option<usize> {
    d.marks.iter().position(|m| m.ko)
}

/// A bar's length in seconds, read off turn `i` (its place in the turns, from 0) of the Bar Fight `s`: turn `n` (from 1)
/// lands its first hit `2 n - 1` bars after the fight starts, where turn 1 aims, so the turn runs from a bar before that
/// hit (its aim) to a bar after it (its end). None where that makes no sense: a turn that is not there, or whose hit does
/// not land after the fight's start.
pub fn turn_bar(s: &StoryView, i: usize) -> Option<f32> {
    let bar = ((s.turns.get(i)?.t - s.t_fight) / (2 * i + 1) as f64) as f32;
    (bar.is_finite() && bar > 0.0).then_some(bar)
}

/// A Bar Fight's K.O. turn, its place in `s.turns` (from 0), and a bar's length in seconds, read off the turn's time
/// ([`turn_bar`]). None without a K.O., or where the times make no sense.
fn ko_mark(s: &StoryView) -> Option<(usize, f32)> {
    ko(s)?;
    let i = s.turns.iter().position(|m| m.ko)?;
    Some((i, turn_bar(s, i)?))
}

/// Where a Bar Fight's K.O. turn `i` ends (its hit bar's end, or the K.O. when that comes later): the end of its
/// highlights and the latest lead change its cards show.
fn ko_end(s: &StoryView, ko: f32, (i, bar): (usize, f32)) -> f32 {
    (s.turns[i].t as f32 + bar).max(ko)
}

/// The highlight moments (UM5), in seconds of the video, sorted: each first special from 0.3 s before to 1.2 s
/// after, each lead change from 1 s before to 0.8 s after, and the last 3 s before the K.O.; spans 0.4 s apart or
/// closer are joined, and all are kept inside 0 to the K.O. Empty without a K.O.
///
/// A Bar Fight's, in place of those: every turn that popped a ball, broke a glass or fired a special, from 0.6 s before its first
/// hit to 0.6 s after its end (a bar after its first hit, [`turn_bar`]), so that its later hits on the hit bar's
/// eighths and the damage it left on a ball going off at the next turn's aim, which count in its pops, are in it;
/// and the K.O. turn from its aim to its end; all kept inside 0 to that end.
///
/// A Stage Dive's: every turn that knocked somebody out or was a special, from 0.3 s before its start to 0.3 s after its
/// end, and the K.O. turn to its end (or the K.O., when that comes later).
pub fn highlights(s: &StoryView) -> Vec<(f32, f32)> {
    let Some(ko) = ko(s) else {
        return Vec::new();
    };
    if s.game == Game::StageDive
        && let Some(d) = &s.dive
    {
        let turn = |m: &Mark| (m.from as f32, (m.from + d.bar) as f32);
        let end = dive_ko(d).map_or(ko, |i| turn(&d.marks[i]).1.max(ko));
        let moments = (d.marks.iter())
            .filter(|m| m.ko || !m.outs.is_empty() || matches!(m.play, Play::Move(slot) if slot.special()))
            .map(|m| (turn(m).0 - DIVE_MARGIN, turn(m).1 + DIVE_MARGIN));
        return joined(moments, end);
    }
    if s.game == Game::BarFight
        && let Some((i, bar)) = ko_mark(s)
    {
        let end = ko_end(s, ko, (i, bar));
        let moments = (s.turns.iter().enumerate())
            .filter(|(_, m)| m.pops > 0 || m.glasses > 0 || m.special.is_some())
            .filter_map(|(k, m)| {
                let (t, bar) = (m.t as f32, turn_bar(s, k)?);
                Some((t - BAR_MARGIN, t + bar + BAR_MARGIN))
            });
        let ko_turn = (s.turns[i].t as f32 - bar, end);
        return joined(moments.chain(std::iter::once(ko_turn)), end);
    }
    let firsts = s.firsts.iter().map(|m| (m.t - 0.3, m.t + 1.2));
    let changes = s.lc_t.iter().map(|&t| (t - 1.0, t + 0.8));
    let spans = firsts.chain(changes).chain(std::iter::once((ko - 3.0, ko)));
    joined(spans, ko)
}

/// `spans` kept inside 0 to `end` and sorted, those 0.4 s apart or closer joined.
fn joined(spans: impl Iterator<Item = (f32, f32)>, end: f32) -> Vec<(f32, f32)> {
    let mut spans: Vec<(f32, f32)> = spans
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .map(|(a, b)| (a.clamp(0.0, end), b.clamp(0.0, end)))
        .filter(|(a, b)| b > a)
        .collect();
    spans.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut joined: Vec<(f32, f32)> = Vec::with_capacity(spans.len());
    for (a, b) in spans {
        match joined.last_mut() {
            Some(last) if a - last.1 <= 0.4 + EPS => last.1 = last.1.max(b),
            _ => joined.push((a, b)),
        }
    }
    joined
}

/// The three moments a fight card shows (UM4): the middle of the fight (halfway from the first hit to the K.O.;
/// halfway to the K.O. when no hit landed), the last lead change (three quarters of the way when there was none)
/// and the K.O. None without a K.O.
///
/// A Bar Fight's: two turns at their first hits, in the order they happen, and the K.O. The two are the first one that popped
/// a ball of the other side ([`APART`] turns before the K.O. turn at least; else the first that broke a glass, as a duel's
/// balls pop only at its end; else the hardest hit of the first half), and
/// the hardest hit on another ball than that one's, as far from both. A Stage Dive's: the first hit of the middle turn (of those
/// up to the K.O. turn), the last lead change (three quarters of the way when there was none), and the K.O.
pub fn card_times(s: &StoryView) -> Option<[f32; 3]> {
    let ko = ko(s)?;
    if let Some(d) = &s.dive
        && let Some(i) = dive_ko(d)
    {
        let at = |k: usize| d.marks[k].t as f32;
        // (the K.O. can be a lead change of its own)
        let change = s.lc_t.iter().rev().find(|t| t.is_finite() && **t < ko - EPS);
        return Some([at(i / 2), change.copied().unwrap_or(at(3 * i / 4)), ko]);
    }
    if s.game == Game::BarFight
        && let Some((i, _)) = ko_mark(s)
    {
        let [a, b] = card_turns(s, i).map(|k| s.turns[k].t as f32);
        return Some([a, b, ko]);
    }
    let middle = match s.lead.first() {
        Some(&(t, _)) if t.is_finite() && t < ko => (t + ko) / 2.0,
        _ => ko / 2.0,
    };
    let change = match s.lc_t.last() {
        Some(&t) if t.is_finite() && t <= ko => t,
        _ => 0.75 * ko,
    };
    Some([middle, change, ko])
}

/// The two turns before the K.O. turn `ko` that a Bar Fight's card shows ([`card_times`]), the earlier one first: places in
/// `s.turns`, from 0.
fn card_turns(s: &StoryView, ko: usize) -> [usize; 2] {
    let taken = |k: usize| {
        let m = &s.turns[k];
        let hp = m.damage - m.friendly;
        if hp.is_finite() { hp } else { 0.0 }
    };
    // (the first of two that took as much)
    let hardest =
        |turns: &mut dyn Iterator<Item = usize>| turns.reduce(|best, k| if taken(k) > taken(best) { k } else { best });
    let early = |shows: fn(&TurnMark) -> bool| (0..ko).find(|&k| k + APART <= ko && shows(&s.turns[k]));
    let pop = early(|m| m.pops > m.own_pops).or_else(|| early(|m| m.glasses > 0));
    let first = pop.or_else(|| hardest(&mut (0..ko.div_ceil(2)))).unwrap_or(0);
    let far = |k: &usize| k.abs_diff(first) >= APART && ko - k >= APART;
    let other_ball = |k: &usize| s.turns[*k].struck.is_some() && s.turns[*k].struck != s.turns[first].struck;
    let second = hardest(&mut (0..ko).filter(far).filter(other_ball))
        .or_else(|| hardest(&mut (0..ko).filter(far)))
        .unwrap_or(first);
    [first.min(second), first.max(second)]
}

/// The seeds of `rows` (ranked best first) in the review wall's order (UR3): in groups of three, the best left,
/// then each time the best left whose winner or story tags differ from every one already in its group, else the
/// best left. The wall shows one group at a time, so its three fights tell three different stories when they can.
pub fn different_order(rows: &[StoryView]) -> Vec<u64> {
    let kind = |s: &StoryView| (s.winner, tags(s));
    let mut left: Vec<&StoryView> = rows.iter().collect();
    let mut group: Vec<(Option<usize>, Vec<StoryTag>)> = Vec::with_capacity(3);
    let mut out = Vec::with_capacity(rows.len());
    while !left.is_empty() {
        if group.len() == 3 {
            group.clear();
        }
        let at = left
            .iter()
            .position(|s| {
                let k = kind(s);
                group.iter().all(|g| *g != k)
            })
            .unwrap_or(0);
        let s = left.remove(at);
        group.push(kind(s));
        out.push(s.seed);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seed 890 of Flute vs Tuba as the 1.25.0 engine tells it: Flute wins by 4 shown HP at 50.8 s after four lead
    /// changes, the Tuba up by 98 shown HP at worst.
    fn seed_890() -> StoryView {
        let mark = |t: f32, who: usize, name: &str| AbilityMark {
            t,
            who,
            name: name.to_string(),
        };
        StoryView {
            seed: 890,
            winner: Some(0),
            t_ko: Some(50.8),
            winner_hp: 4.0,
            lead_changes: 4,
            score: 7.0,
            fits: true,
            misses: Vec::new(),
            t_fight: 3.6,
            lead: vec![
                (8.53, -2.0),
                (21.6, 3.0),
                (31.9, -9.8),
                (37.4, 2.5),
                (47.2, -1.0),
                (50.6, 0.4),
            ],
            firsts: vec![
                mark(8.53, 1, "Oompah"),
                mark(10.77, 0, "Flutter tongue"),
                mark(21.53, 0, "Snake dance"),
                mark(22.88, 1, "Brass wall"),
                mark(38.58, 1, "Subsonic"),
                mark(39.03, 0, "Piccolo"),
            ],
            hp_x: 10.0,
            lc_t: vec![21.2, 31.85, 37.35, 47.1],
            game: Game::Boxing,
            turns: Vec::new(),
            dive: None,
        }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 0.001
    }

    /// A Stage Dive as the timeline tells it: every turn in a sentence, each fighter by a name of its own, and what is
    /// played at any moment.
    #[test]
    fn a_stage_dive_is_told_turn_by_turn() {
        let ff =
            bf_core::fightfile::FightFile::parse(include_str!("../../../../fights/dive/flutes_vs_euphoniums.toml"))
                .expect("the sample");
        let m = crate::engine::dive::fight_of(&ff, 3).expect("a fight");
        let told = Told::of(&m);
        assert_eq!(told.marks.len(), m.turns.len());
        let names: Vec<String> = (0..m.fighters.len()).map(|f| told.name_of(f)).collect();
        assert_eq!(names[..3], ["Flute 1", "Flute 2", "Flute 3"]);
        assert!(names[3..].iter().all(|n| n.starts_with("Euphonium ")), "{names:?}");
        assert_eq!(told.name_of(99), "");
        for mark in &told.marks {
            let words = told.turn_words(mark);
            assert!(words.starts_with(&names[mark.who]) && words.ends_with('.'), "{words}");
            for (_, dmg, _) in &mark.hurt {
                assert!(words.contains(&dmg.to_string()), "{words}: {dmg}");
            }
            assert_eq!(!mark.outs.is_empty(), words.contains(" out."), "{words}");
            assert!(
                told.words_at(mark.from + 0.01).is_some_and(|now| now.contains(&words)),
                "{words}"
            );
        }
        assert!(
            told.marks.windows(2).any(|w| w[0].from == w[1].from),
            "a missed turn takes no bar"
        );
        assert_eq!(told.words_at(-1.0), None);
        let standing: usize = (0..2).map(|side| told.standing(side)).sum();
        let outs: usize = told.marks.iter().map(|m| m.outs.len()).sum();
        assert_eq!(standing + outs, m.fighters.len());
    }

    /// A ranked story won by `winner` with a deficit of `behind` shown HP at worst and `hp` shown HP left.
    fn ranked(seed: u64, winner: usize, behind: f32, hp: f64) -> StoryView {
        let lead = if winner == 0 { -behind / 10.0 } else { behind / 10.0 };
        StoryView {
            seed,
            winner: Some(winner),
            t_ko: Some(51.0),
            winner_hp: hp,
            lead_changes: 2,
            score: 1.0,
            fits: true,
            misses: Vec::new(),
            t_fight: 3.6,
            lead: vec![(20.0, lead), (30.0, -lead)],
            firsts: Vec::new(),
            hp_x: 10.0,
            lc_t: vec![25.0, 35.0],
            game: Game::Boxing,
            turns: Vec::new(),
            dive: None,
        }
    }

    #[test]
    fn different_order_puts_three_different_stories_first() {
        let a = ranked(1, 0, 130.0, 40.0);
        let b = ranked(2, 0, 125.0, 60.0);
        let c = ranked(3, 1, 130.0, 40.0);
        let d = ranked(4, 0, 0.0, 5.0);
        let e = ranked(5, 0, 0.0, 50.0);
        assert_eq!(tags(&a), [StoryTag::Comeback]);
        assert_eq!(tags(&b), [StoryTag::Comeback]);
        assert_eq!(tags(&c), [StoryTag::Comeback]);
        assert_eq!(tags(&d), [StoryTag::PhotoFinish]);
        assert!(tags(&e).is_empty());
        assert_eq!(different_order(&[a, b, c, d, e]), [1, 3, 4, 2, 5]);
        assert!(different_order(&[]).is_empty());
        let same: Vec<StoryView> = (1..=4).map(|seed| ranked(seed, 0, 0.0, 50.0)).collect();
        assert_eq!(different_order(&same), [1, 2, 3, 4]);
    }

    #[test]
    fn seed_890s_tags() {
        let s = seed_890();
        assert_eq!(tags(&s), vec![StoryTag::PhotoFinish, StoryTag::BackAndForth]);
        assert!((deficit(&s) - 98.0).abs() < 1e-3, "{}", deficit(&s));
        let words: Vec<&str> = [
            StoryTag::Comeback,
            StoryTag::PhotoFinish,
            StoryTag::BackAndForth,
            StoryTag::LastSecondSwing,
        ]
        .iter()
        .map(|t| t.words())
        .collect();
        assert_eq!(
            words,
            ["Comeback", "Photo finish", "Back and forth", "Last-second swing"]
        );
    }

    #[test]
    fn a_comeback_needs_120_shown_hp() {
        let mut s = seed_890();
        s.lead[2].1 = -11.9;
        assert!(!tags(&s).contains(&StoryTag::Comeback));
        s.lead[2].1 = -12.0;
        assert!(tags(&s).contains(&StoryTag::Comeback));
        // The loser's lead is the winner's deficit only when the winner is the one behind.
        s.winner = Some(1);
        assert!(!tags(&s).contains(&StoryTag::Comeback));
        s.winner = None;
        assert_eq!(deficit(&s), 0.0);
    }

    #[test]
    fn last_second_swing_is_three_seconds() {
        let mut s = seed_890();
        *s.lc_t.last_mut().unwrap() = 50.8 - 3.0;
        assert!(tags(&s).contains(&StoryTag::LastSecondSwing));
        *s.lc_t.last_mut().unwrap() = 50.8 - 3.01;
        assert!(!tags(&s).contains(&StoryTag::LastSecondSwing));
        s.lc_t.clear();
        assert!(!tags(&s).contains(&StoryTag::LastSecondSwing));
    }

    #[test]
    fn seed_890s_highlights() {
        let spans = highlights(&seed_890());
        let want = [
            (8.23, 9.73),
            (10.47, 11.97),
            (20.2, 24.08),
            (30.85, 32.65),
            (36.35, 40.23),
            (46.1, 50.8),
        ];
        assert_eq!(spans.len(), want.len(), "{spans:?}");
        for (got, want) in spans.iter().zip(want) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "{got:?} is not {want:?}");
        }
        let total: f32 = spans.iter().map(|(a, b)| b - a).sum();
        assert!((total - 17.26).abs() < 0.01, "{total}");
    }

    #[test]
    fn highlights_stay_inside_the_fight() {
        let mut s = seed_890();
        s.firsts[0].t = 0.1;
        let spans = highlights(&s);
        assert_eq!(spans[0].0, 0.0);
        assert!(spans.iter().all(|&(a, b)| a <= b && b <= 50.8));
    }

    #[test]
    fn no_ko_no_highlights_and_no_card_times() {
        let s = StoryView {
            t_ko: None,
            winner: None,
            ..seed_890()
        };
        assert!(highlights(&s).is_empty());
        assert_eq!(card_times(&s), None);
    }

    #[test]
    fn card_times_are_middle_last_change_and_ko() {
        let s = seed_890();
        let [middle, change, ko] = card_times(&s).expect("a K.O.");
        assert!(
            near(middle, 29.665) && near(change, 47.1) && near(ko, 50.8),
            "{middle} {change} {ko}"
        );
        // No hit and no lead change: the halfway point and three quarters of the way.
        let quiet = StoryView {
            lead: Vec::new(),
            lc_t: Vec::new(),
            ..seed_890()
        };
        let [middle, change, ko] = card_times(&quiet).expect("a K.O.");
        assert!(
            near(middle, 25.4) && near(change, 38.1) && near(ko, 50.8),
            "{middle} {change} {ko}"
        );
    }

    /// A turn of a scripted Bar Fight: side `side`'s ball `ball` shooting turn `n` (from 1) of a match whose bars are
    /// 2 s long, its first hit landing at `4 n - 2` s, doing `damage` shown HP and popping nothing.
    fn turn(n: u32, side: u8, ball: u8, damage: f64) -> TurnMark {
        TurnMark {
            t: 4.0 * f64::from(n) - 2.0,
            side,
            ball,
            damage,
            friendly: 0.0,
            pops: 0,
            own_pops: 0,
            glasses: 0,
            struck: Some((1 - side, ball)),
            special: None,
            ko: false,
            cover_only: false,
            lost: false,
        }
    }

    /// A scripted Bar Fight, 3 a side, bars 2 s long, turn 1 aiming at 0:00: side A (odd turns) beats side B (even turns)
    /// at turn 13 (0:50) with 212 shown HP left, after two lead changes (turns 6 and 9), A 90 shown HP behind at worst. A pops
    /// one of B's balls in turns 5, 11 and 13 (the K.O.), B one of A's in turn 8; the specials are A's LV2 and LV3
    /// (turns 7 and 9) and B's LV2, LV3 and low (turns 8, 10 and 12); turn 3 only hits cover. It earns no tag.
    fn bar_view() -> StoryView {
        let mut turns: Vec<TurnMark> = (1..=13)
            .map(|n| turn(n, if n % 2 == 1 { 0 } else { 1 }, ((n - 1) / 2 % 3) as u8, 90.0))
            .collect();
        turns[2].damage = 0.0;
        turns[2].cover_only = true;
        for n in [5, 8, 11, 13] {
            turns[n - 1].pops = 1;
        }
        turns[12].ko = true;
        let special = |level: u8, name: &str| Some((level, name.to_string()));
        turns[6].special = special(2, "Drum roll");
        turns[7].special = special(2, "Oompah");
        turns[8].special = special(3, "Fanfare");
        turns[9].special = special(3, "Tuba storm");
        turns[11].special = special(0, "Last gasp");
        StoryView {
            seed: 1176,
            winner: Some(0),
            t_ko: Some(50.0),
            winner_hp: 212.0,
            lead_changes: 2,
            score: 3.0,
            fits: true,
            misses: Vec::new(),
            t_fight: 0.0,
            lead: vec![
                (2.0, -9.0),
                (6.0, -4.0),
                (22.25, 6.0),
                (30.0, -6.5),
                (34.0, 8.0),
                (50.0, 21.2),
            ],
            firsts: vec![
                mark(26.0, 0, "Drum roll"),
                mark(30.0, 1, "Oompah"),
                mark(34.0, 0, "Fanfare"),
            ],
            hp_x: 10.0,
            lc_t: vec![22.25, 34.0],
            game: Game::BarFight,
            turns,
            dive: None,
        }
    }

    fn mark(t: f32, who: usize, name: &str) -> AbilityMark {
        AbilityMark {
            t,
            who,
            name: name.to_string(),
        }
    }

    /// Whether the scripted view `s` earns `tag`.
    fn has(s: &StoryView, tag: StoryTag) -> bool {
        tags(s).contains(&tag)
    }

    #[test]
    fn bar_tags() {
        assert_eq!(tags_for(Game::Boxing), BOXING_TAGS);
        assert_eq!(tags_for(Game::BarFight), BAR_TAGS);
        let words: Vec<&str> = BAR_TAGS[4..].iter().map(|t| t.words()).collect();
        assert_eq!(words, ["Two in one", "Friendly fire", "Last ball standing", "Stomp"]);
        let base = bar_view();
        assert!(tags(&base).is_empty(), "{:?}", tags(&base));
        assert_eq!(ko_turn(&base), Some(13));

        // Comeback: 120 shown HP behind (12 of the story's units), as in boxing
        let mut s = bar_view();
        s.lead[0].1 = -11.9;
        assert!(!has(&s, StoryTag::Comeback));
        s.lead[0].1 = -12.0;
        assert!(has(&s, StoryTag::Comeback));

        // Photo finish: the winners with 12 shown HP or less
        assert_eq!(BAR_PHOTO_FINISH, 12.0);
        let mut s = bar_view();
        s.winner_hp = BAR_PHOTO_FINISH;
        assert!(has(&s, StoryTag::PhotoFinish));
        s.winner_hp = BAR_PHOTO_FINISH + 1.0;
        assert!(!has(&s, StoryTag::PhotoFinish));

        // Back and forth: four lead changes
        let mut s = bar_view();
        s.lead_changes = 4;
        assert!(has(&s, StoryTag::BackAndForth));
        s.lead_changes = 3;
        assert!(!has(&s, StoryTag::BackAndForth));

        // Last-second swing: a lead change in the K.O. turn (from 0:48) or the one before (turn 12, from 0:44)
        for (last, swing) in [(50.5, true), (47.0, true), (44.0, true), (43.9, false), (42.0, false)] {
            let mut s = bar_view();
            s.lc_t = vec![22.25, last];
            assert_eq!(has(&s, StoryTag::LastSecondSwing), swing, "a lead change at {last}");
        }

        // Two in one: one shot popped two balls (turn 5 pops two of B's, turn 11 none)
        let mut s = bar_view();
        s.turns[4].pops = 2;
        s.turns[10].pops = 0;
        assert_eq!(tags(&s), [StoryTag::TwoInOne]);

        // Friendly fire: a side popped its own ball; hurting one is not enough
        let mut s = bar_view();
        s.turns[5].friendly = 60.0;
        assert!(!has(&s, StoryTag::FriendlyFire));
        s.turns[5].pops = 1;
        s.turns[5].own_pops = 1;
        s.turns[10].pops = 0;
        assert_eq!(tags(&s), [StoryTag::FriendlyFire]);

        // Last ball standing: B pops a second of A's three balls in turn 10
        let mut s = bar_view();
        s.turns[9].pops = 1;
        assert_eq!(tags(&s), [StoryTag::LastBallStanding]);
        // ... the winners' own pop counts too
        let mut s = bar_view();
        s.turns[8].pops = 1;
        s.turns[8].own_pops = 1;
        assert_eq!(tags(&s), [StoryTag::FriendlyFire, StoryTag::LastBallStanding]);
        // ... but not at 1 a side: B had one ball (the K.O. is the only pop of B's), A still has its one
        let mut s = bar_view();
        for i in [4, 7, 10] {
            s.turns[i].pops = 0;
        }
        assert!(tags(&s).is_empty(), "{:?}", tags(&s));
        // ... nor without a winner
        s.turns[7].pops = 1;
        s.winner = None;
        s.t_ko = None;
        assert!(!has(&s, StoryTag::LastBallStanding));

        // Stomp: the winners with 275 shown HP or more (ruling R49: as often as a photo finish)
        assert_eq!(STOMP, 275.0);
        let mut s = bar_view();
        s.winner_hp = STOMP;
        assert_eq!(tags(&s), [StoryTag::Stomp]);
        s.winner_hp = STOMP - 1.0;
        assert!(tags(&s).is_empty());
        // ... one ball's whole share at 3 a side
        s.winner_hp = 334.0;
        assert_eq!(tags(&s), [StoryTag::Stomp]);
        // ... but not without a winner
        s.winner = None;
        s.t_ko = None;
        assert!(!has(&s, StoryTag::Stomp));

        // a boxing fight never earns Bar Fight's tags, whatever its turns say
        let mut s = bar_view();
        s.game = Game::Boxing;
        s.winner_hp = 600.0;
        assert!(tags(&s).is_empty(), "{:?}", tags(&s));
    }

    /// A Bar Fight's card says what sets its fight apart: the rarest of its tags first, two at most, and none that most of
    /// the pair's fights have. The other games' cards say all of theirs.
    #[test]
    fn a_bar_fights_card_shows_its_rarest_tags() {
        use StoryTag::{BackAndForth, Comeback, LastBallStanding, PhotoFinish};
        let mut s = bar_view();
        s.lead[0].1 = -12.0;
        s.winner_hp = BAR_PHOTO_FINISH;
        s.lead_changes = 4;
        s.turns[9].pops = 1;
        assert_eq!(tags(&s), [Comeback, PhotoFinish, BackAndForth, LastBallStanding]);
        let counted = tag_counts(Game::BarFight, &[&s, &bar_view()]);
        assert_eq!(counted.iter().map(|c| c.0).collect::<Vec<_>>(), BAR_TAGS);
        let earned: Vec<StoryTag> = counted.iter().filter(|c| c.1 == 1).map(|c| c.0).collect();
        assert_eq!((earned, counted.iter().map(|c| c.1).sum::<usize>()), (tags(&s), 4));

        let own = tags(&s);
        let counts = |n: [usize; 4]| -> Vec<(StoryTag, usize)> { own.iter().copied().zip(n).collect() };
        assert_eq!(telling(&s, &counts([30, 9, 12, 90]), 100), [PhotoFinish, BackAndForth]);
        // four in ten have it: it still tells; one more and it does not
        assert_eq!(telling(&s, &counts([41, 90, 40, 90]), 100), [BackAndForth]);
        // among fewer than ten fights a share says nothing yet
        assert_eq!(telling(&s, &counts([9, 8, 7, 9]), 9), [BackAndForth, PhotoFinish]);
        // the review wall has no counts: the first two
        assert_eq!(telling(&s, &[], 0), [Comeback, PhotoFinish]);
        // as rare as each other: their own order
        assert_eq!(telling(&s, &counts([5, 5, 5, 5]), 100), [Comeback, PhotoFinish]);
        s.game = Game::Boxing;
        assert_eq!(telling(&s, &counts([90, 90, 90, 90]), 100), tags(&s));
    }

    #[test]
    fn bar_highlights() {
        // every pop (turns 5, 8, 11, 13) and special (turns 7 to 10 and 12) from 0.6 s before its first hit to 0.6 s
        // after its end (a bar after its first hit), and the K.O. turn from its aim (0:48) to its end (0:52); the
        // lead changes and first uses are not moments of their own
        let spans = highlights(&bar_view());
        let want = [
            (17.4, 20.6),
            (25.4, 28.6),
            (29.4, 32.6),
            (33.4, 36.6),
            (37.4, 40.6),
            (41.4, 44.6),
            (45.4, 52.0),
        ];
        assert_eq!(spans.len(), want.len(), "{spans:?}");
        for (got, want) in spans.iter().zip(want) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "{got:?} is not {want:?}");
        }
        // a cover-only or plain turn is no moment
        let mut s = bar_view();
        s.turns[4].pops = 0;
        assert!(near(highlights(&s)[0].0, 25.4), "{:?}", highlights(&s));
        // no K.O., no highlights
        let s = StoryView {
            t_ko: None,
            winner: None,
            ..bar_view()
        };
        assert!(highlights(&s).is_empty());
    }

    #[test]
    fn bar_highlights_hold_late_hits() {
        // A turn's later hits land on its hit bar's eighths, and damage it left on a ball goes off at the next turn's
        // aim, a bar after its first hit: all are in its moment. At 34 bars (K.O. turn 14) and at 24, the longest
        // bars (K.O. turn 10), turn 5 pops a ball on its hit bar's last eighth and one more at turn 6's aim, and
        // turn 7's special lands its last hit on the last eighth.
        for (bars, ko) in [(34u32, 14u32), (24, 10)] {
            let bar = 61.0 / f64::from(bars);
            let mut turns: Vec<TurnMark> = (1..=ko)
                .map(|n| TurnMark {
                    t: f64::from(2 * n - 1) * bar,
                    ..turn(n, if n % 2 == 1 { 0 } else { 1 }, 0, 90.0)
                })
                .collect();
            turns[4].pops = 2;
            turns[6].special = Some((2, "Drum roll".to_string()));
            let k = ko as usize - 1;
            turns[k].pops = 1;
            turns[k].ko = true;
            let s = StoryView {
                t_ko: Some(turns[k].t),
                turns,
                ..bar_view()
            };
            assert_eq!(ko_turn(&s), Some(ko as usize), "{bars} bars");
            let spans = highlights(&s);
            let inside = |t: f64| spans.iter().any(|&(a, b)| f64::from(a) <= t && t <= f64::from(b));
            let (pop, special) = (s.turns[4].t, s.turns[6].t);
            for (what, t) in [
                ("turn 5's last eighth", pop + 7.0 * bar / 8.0),
                ("turn 5's damage left, at turn 6's aim", pop + bar),
                ("turn 7's last eighth", special + 7.0 * bar / 8.0),
            ] {
                assert!(inside(t), "{bars} bars: {what}, {t:.3} s, is in no span of {spans:?}");
            }
            // the bar each turn reads off its first hit, as the turn strip does
            for i in 0..s.turns.len() {
                let read = turn_bar(&s, i).expect("a bar");
                assert!(
                    (f64::from(read) - bar).abs() < 1e-5,
                    "{bars} bars, turn {}: {read}",
                    i + 1
                );
            }
        }
        // a fight that starts later has the same bars, and a turn that hits before it starts, or never, has none
        let mut s = bar_view();
        s.t_fight = 2.0;
        s.turns.iter_mut().for_each(|m| m.t += 2.0);
        assert!((0..13).all(|i| turn_bar(&s, i).is_some_and(|bar| near(bar, 2.0))));
        assert_eq!(turn_bar(&s, 13), None);
        for t in [2.0, -8.0, f64::NAN] {
            s.turns[3].t = t;
            assert_eq!(turn_bar(&s, 3), None, "{t}");
        }
    }

    /// A Bar Fight card's three moments: the first ball popped, the hardest hit on another ball, the K.O., in their order.
    #[test]
    fn bar_card_times() {
        let times = |s: &StoryView| card_times(s).expect("a K.O.");
        let same = |got: [f32; 3], turns: [f32; 2]| {
            let want = [4.0 * turns[0] - 2.0, 4.0 * turns[1] - 2.0, 50.0];
            assert!(
                got.iter().zip(want).all(|(g, w)| near(*g, w)),
                "{got:?} is not {want:?}"
            );
        };
        // turn 5 pops the first ball (B's third); every other turn takes 90 HP: turn 1 is the first of them
        same(times(&bar_view()), [1.0, 5.0]);
        // turn 9 hits hardest, on B's second ball
        let mut s = bar_view();
        s.turns[8].damage = 240.0;
        same(times(&s), [5.0, 9.0]);
        // ... but not where it is the ball that popped, or the turn before the K.O. turn
        s.turns[8].struck = s.turns[4].struck;
        s.turns[9].damage = 200.0;
        s.turns[11].damage = 400.0;
        same(times(&s), [5.0, 10.0]);
        // no pop before the last two turns: the hardest hit of the first half (turn 4 of 1 to 6)
        let mut s = bar_view();
        for n in [5, 8, 11] {
            s.turns[n - 1].pops = 0;
        }
        s.turns[3].damage = 150.0;
        s.turns[8].damage = 120.0;
        same(times(&s), [4.0, 9.0]);
        // a duel's balls pop only at its end: the first glass broken (turn 6) stands for the pop, beside the hardest hit
        s.turns[5].glasses = 1;
        s.turns[8].glasses = 1;
        same(times(&s), [4.0, 6.0]);
        // a side's own ball popped is no first pop
        let mut s = bar_view();
        s.turns[1].pops = 1;
        s.turns[1].own_pops = 1;
        same(times(&s), [1.0, 5.0]);
        let none = StoryView {
            t_ko: None,
            winner: None,
            ..bar_view()
        };
        assert_eq!(card_times(&none), None);
        // a match of three turns still has three
        let mut s = bar_view();
        s.turns.truncate(3);
        s.turns[2].ko = true;
        s.t_ko = Some(10.0);
        assert!(card_times(&s).is_some_and(|t| t[0] <= t[1] && t[1] <= t[2]));
    }

    /// The balls a side, how many the winners kept, and the HP that fill a block, read off the turns.
    #[test]
    fn a_bar_fights_balls_are_read_off_its_turns() {
        let s = bar_view();
        assert_eq!((balls_a_side(&s), winners_left(&s)), (3, Some((3, 2))));
        assert!((whole_ball(&s) - 1000.0 / 3.0).abs() < 1e-9);
        let mut one = bar_view();
        for m in &mut one.turns {
            (m.ball, m.struck, m.pops) = (0, None, u8::from(m.ko));
        }
        assert_eq!((balls_a_side(&one), winners_left(&one)), (1, Some((1, 1))));
        assert_eq!(whole_ball(&one), 500.0);
        // a ball that was only struck counts too
        one.turns[2].struck = Some((1, 1));
        assert_eq!(balls_a_side(&one), 2);
        let none = StoryView {
            winner: None,
            ..bar_view()
        };
        assert_eq!(winners_left(&none), None);
        assert_eq!(winners_left(&seed_890()), None);
    }

    /// A turn in words, as pointing at its block says it.
    #[test]
    fn a_turn_reads_in_words() {
        let names = ["Trumpet".to_string(), "Tuba".to_string()];
        let mut s = bar_view();
        let words = |s: &StoryView, n: usize| turn_words(s, n - 1, &names).expect("a turn");
        assert_eq!(words(&s, 1), "Turn 1, Trumpet: 90 HP");
        assert_eq!(words(&s, 3), "Turn 3, Trumpet: hits cover");
        assert_eq!(words(&s, 8), "Turn 8, Tuba: Oompah (LV2), 90 HP, 1 ball popped");
        assert_eq!(words(&s, 13), "Turn 13, Trumpet: 90 HP, the K.O.");
        s.turns[8].cover_only = true;
        assert_eq!(words(&s, 9), "Turn 9, Trumpet: Fanfare (LV3) hits cover");
        s.turns[5].friendly = 90.0;
        assert_eq!(words(&s, 6), "Turn 6, Tuba: 90 HP off its own side");
        s.turns[5].damage = 200.0;
        (s.turns[5].pops, s.turns[5].own_pops) = (3, 1);
        assert_eq!(
            words(&s, 6),
            "Turn 6, Tuba: 110 HP, and 90 off its own side, 2 balls popped, 1 own ball popped"
        );
        // a ball that lost one of its glasses is not popped
        s.turns[9].glasses = 1;
        assert_eq!(words(&s, 10), "Turn 10, Tuba: Tuba storm (LV3), 90 HP, 1 glass broken");
        s.turns[9].glasses = 2;
        assert_eq!(
            words(&s, 10),
            "Turn 10, Tuba: Tuba storm (LV3), 90 HP, 2 glasses broken"
        );
        s.turns[6].lost = true;
        assert_eq!(words(&s, 7), "Turn 7, Trumpet: frozen, no shot");
        s.turns[12].special = Some((0, "HIGH C".to_string()));
        assert_eq!(words(&s, 13), "Turn 13, Trumpet: High C (low), 90 HP, the K.O.");
        s.turns[0].damage = 0.0;
        assert_eq!(words(&s, 1), "Turn 1, Trumpet: no damage");
        assert_eq!(turn_words(&s, 13, &names), None);
        assert_eq!(turn_words(&seed_890(), 0, &names), None);
    }

    /// The sample Stage Dive ([`crate::seam::sample::dive_story`]): the FLUTES win with one left in turn 24 (0:50.8).
    fn dive_view() -> StoryView {
        crate::seam::sample::dive_story(7)
    }

    /// `s` with other facts and turns.
    fn told(s: &StoryView, change: impl FnOnce(&mut Told)) -> StoryView {
        let mut told = Told::clone(s.dive.as_ref().expect("what a Stage Dive tells"));
        change(&mut told);
        StoryView {
            dive: Some(Arc::new(told)),
            ..s.clone()
        }
    }

    /// A Stage Dive's tags are the ones its story has, in the desk's order and words; the other games never read them.
    #[test]
    fn dive_tags() {
        assert_eq!(tags_for(Game::StageDive), DIVE_TAGS);
        assert_eq!(DIVE_TAGS, Tag::ALL.map(tag_of));
        assert_eq!(DIVE_TAGS.map(StoryTag::words), Tag::ALL.map(Tag::words));
        let base = dive_view();
        assert_eq!(tags(&base), [StoryTag::OneAgainstMany]);
        assert_eq!(ko_turn(&base), Some(24));
        let all = told(&base, |t| t.facts.tags = Tag::ALL.to_vec());
        assert_eq!(tags(&all), DIVE_TAGS);
        assert!(tags(&told(&base, |t| t.facts.tags.clear())).is_empty());
        let untold = StoryView {
            dive: None,
            ..base.clone()
        };
        assert!(tags(&untold).is_empty());
        assert_eq!(ko_turn(&untold), None);
        // a Bar Fight reads its own
        let mut bar = bar_view();
        bar.dive = all.dive;
        assert!(!has(&bar, StoryTag::OneAgainstMany) && !has(&bar, StoryTag::DoubleKnockOut));
    }

    /// What a real fight tells: everybody's name and side, a mark for every turn, and the story's own tags.
    #[test]
    fn a_real_fight_is_told() {
        let mut draft = crate::engine::dive::won_sample();
        let seed = draft.seed.take().expect("a seed that is won");
        let ff = crate::engine::convert::fight_file(&draft).expect("a fight file");
        let m = crate::engine::dive::fight_of(&ff, seed).expect("a fight");
        let t = Told::of(&m);
        assert_eq!(t.fighters.len(), 6);
        assert_eq!((t.fighters[0].0.as_str(), t.fighters[5].1), ("FLUTE", 1));
        assert_eq!(t.marks.len(), m.turns.len());
        assert_eq!(dive_ko(&t).map(|i| t.marks[i].sn), m.ko().map(|o| o.sn));
        assert_eq!(t.facts.tags, stage_dive::tags(&m));
    }

    #[test]
    fn dive_highlights_and_card_times() {
        // the turns with a knock-out (11, 14, 17, 20, 24) or a special (7, 8, 12, 15, 22), each from 0.3 s before its start
        // to 0.3 s after its end; joined where they follow each other, and none past the K.O. turn's end
        let base = dive_view();
        let d = base.dive.clone().expect("what it tells");
        let from = |n: usize| d.marks[n - 1].from as f32;
        let end = |n: usize| (d.marks[n - 1].from + d.bar) as f32;
        let mut want: Vec<(f32, f32)> = [(7, 8), (11, 12), (14, 15), (17, 17), (20, 20), (22, 22), (24, 24)]
            .map(|(a, b)| (from(a) - 0.3, end(b) + 0.3))
            .to_vec();
        want[6].1 = end(24);
        let spans = highlights(&base);
        assert_eq!(spans.len(), want.len(), "{spans:?}");
        for (got, want) in spans.iter().zip(want) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "{got:?} is not {want:?}");
        }
        // the middle turn's hit, the last lead change before the K.O. (turn 15) and the K.O.; without a change the hit
        // three quarters of the way
        let hit = |n: usize| d.marks[n - 1].t as f32;
        assert_eq!(card_times(&base), Some([hit(12), hit(15), hit(24)]));
        let still = StoryView {
            lc_t: Vec::new(),
            ..base.clone()
        };
        assert_eq!(card_times(&still), Some([hit(12), hit(18), hit(24)]));
        // no K.O., no highlights
        let s = StoryView {
            t_ko: None,
            winner: None,
            ..told(&base, |t| t.marks.iter_mut().for_each(|m| m.ko = false))
        };
        assert!(highlights(&s).is_empty() && card_times(&s).is_none() && ko_turn(&s).is_none());
    }
}
