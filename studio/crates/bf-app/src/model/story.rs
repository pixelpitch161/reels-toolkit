use bf_core::fightfile::Game;
use bf_stagedive::lineup::Kind;
use bf_story::{DiveFacts, TurnMark};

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

/// What the interface shows about one seed's fight.
#[derive(Clone, Debug, PartialEq)]
pub struct StoryView {
    pub seed: u64,
    pub winner: Option<usize>,
    pub t_ko: Option<f64>,
    pub winner_hp: f64,
    pub lead_changes: u32,
    pub score: f64,
    pub fits: bool,
    pub misses: Vec<String>,
    pub t_fight: f64,
    /// (seconds, hp[0] - hp[1]) after each hit.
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
    /// Stage Dive's read the same way (a turn with no play has no mark); empty for boxing.
    pub turns: Vec<TurnMark>,
    /// A Stage Dive's own facts (the story's `dive`): what its tags, result words, highlights and turn strip read;
    /// `None` for boxing and Bar Fight.
    pub dive: Option<DiveFacts>,
}

/// A word for what kind of fight a story is (US12), shown on its fight card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StoryTag {
    /// The winner was 120 shown HP or more behind. In a Stage Dive: the winners had fewer fighters on the stage at
    /// some point (from the start, too); in a one on one, they lost round 1.
    Comeback,
    /// Won with 10 shown HP or less (a Bar Fight's winners with [`BAR_PHOTO_FINISH`], 12, or less). In a Stage Dive:
    /// the winners end with one fighter; in a one on one, 2-1.
    PhotoFinish,
    /// Four lead changes or more (a Stage Dive's: [`DIVE_BACK_AND_FORTH`]).
    BackAndForth,
    /// The last lead change came 3 s or less before the K.O. (in a Bar Fight: in the K.O. turn or the one before).
    LastSecondSwing,
    /// Bar Fight: a ball shot through a hole its own side opened on purpose in an earlier turn (SR1).
    ThroughTheHole,
    /// Bar Fight: one shot popped two balls or more (SR2).
    TwoInOne,
    /// Bar Fight: a side popped one of its own balls (SR3). Stage Dive: a fighter was sent off by its own side.
    FriendlyFire,
    /// Bar Fight: teams of 2 or more, the winners down to their last ball (SR4).
    LastBallStanding,
    /// Bar Fight: the winners ended with [`STOMP`], 275, shown HP or more (of their 1000). Stage Dive: the winners
    /// kept everyone; in a one on one, 2-0.
    Stomp,
    /// Stage Dive: one push sent two fighters or more off.
    DoubleDive,
    /// Stage Dive: a fighter an enemy turn left teetering on an edge square was its side's next mover and put someone
    /// out.
    HangingOn,
}

/// Boxing's tags, in the order the chips and the cards show them.
const BOXING_TAGS: [StoryTag; 4] = [
    StoryTag::Comeback,
    StoryTag::PhotoFinish,
    StoryTag::BackAndForth,
    StoryTag::LastSecondSwing,
];
/// Bar Fight's tags: boxing's four, then its own five.
const BAR_TAGS: [StoryTag; 9] = [
    StoryTag::Comeback,
    StoryTag::PhotoFinish,
    StoryTag::BackAndForth,
    StoryTag::LastSecondSwing,
    StoryTag::ThroughTheHole,
    StoryTag::TwoInOne,
    StoryTag::FriendlyFire,
    StoryTag::LastBallStanding,
    StoryTag::Stomp,
];

/// Stage Dive's tags (design 8.5): boxing's four read by fighters on the stage, then its own four. A Free For All
/// earns only Double dive and Hanging on.
const DIVE_TAGS: [StoryTag; 8] = [
    StoryTag::Comeback,
    StoryTag::PhotoFinish,
    StoryTag::BackAndForth,
    StoryTag::LastSecondSwing,
    StoryTag::DoubleDive,
    StoryTag::FriendlyFire,
    StoryTag::Stomp,
    StoryTag::HangingOn,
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
            StoryTag::ThroughTheHole => "Through the hole",
            StoryTag::TwoInOne => "Two in one",
            StoryTag::FriendlyFire => "Friendly fire",
            StoryTag::LastBallStanding => "Last ball standing",
            StoryTag::Stomp => "Stomp",
            StoryTag::DoubleDive => "Double dive",
            StoryTag::HangingOn => "Hanging on",
        }
    }
}

/// Shown HP the winner must have been behind for a comeback.
const COMEBACK: f64 = 120.0;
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
/// Lead changes (of the side with more fighters on the stage) for a Stage Dive's back and forth.
pub const DIVE_BACK_AND_FORTH: u32 = 3;
/// Seconds before the K.O. the last lead change must come for a last-second swing.
const LAST_SECOND: f32 = 3.0;
/// Seconds a Bar Fight's highlight moment starts before a turn's first hit and ends after the turn's end.
const BAR_MARGIN: f32 = 0.6;
/// Room for rounding when a time or a lead sits on one of the lines above.
const EPS: f32 = 1e-4;

/// The tags `s` earns, in [`tags_for`]'s order for its game.
pub fn tags(s: &StoryView) -> Vec<StoryTag> {
    tags_for(s.game).iter().copied().filter(|&tag| earns(s, tag)).collect()
}

/// Whether `s` earns `tag`. Bar Fight's own five are read off its turns, so a boxing fight (no turns) never earns them;
/// a Stage Dive earns its own ([`dive_earns`]).
fn earns(s: &StoryView, tag: StoryTag) -> bool {
    if s.game == Game::StageDive {
        return dive_earns(s, tag);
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
        StoryTag::ThroughTheHole => s.turns.iter().any(|m| m.through_hole),
        StoryTag::TwoInOne => s.turns.iter().any(|m| m.pops >= 2),
        StoryTag::FriendlyFire => s.turns.iter().any(|m| m.own_pops > 0),
        StoryTag::LastBallStanding => last_ball_standing(s),
        StoryTag::Stomp => won && s.winner_hp >= STOMP,
        StoryTag::DoubleDive | StoryTag::HangingOn => false,
    }
}

/// Whether a Stage Dive `s` earns `tag`, read off its facts (none without them). The lead is the side with more
/// fighters on the stage; a one on one's tags read its rounds. A Free For All (no lead, no teammates) earns only
/// Double dive and Hanging on.
fn dive_earns(s: &StoryView, tag: StoryTag) -> bool {
    let Some(d) = &s.dive else {
        return false;
    };
    if d.kind == Kind::FreeForAll && !matches!(tag, StoryTag::DoubleDive | StoryTag::HangingOn) {
        return false;
    }
    let duel = d.kind == Kind::Duel;
    let w = s.winner.filter(|&w| w < 2);
    let at = |v: &[u8], side: usize| v.get(side).copied().unwrap_or(0);
    // the rounds the loser of a one on one won
    let lost_rounds = |w: usize| d.rounds.iter().filter(|&&r| usize::from(r) != w).count();
    match tag {
        StoryTag::Comeback => w.is_some_and(|w| {
            if duel {
                d.rounds.first().is_some_and(|&r| usize::from(r) != w)
            } else {
                at(&d.heads, w) < at(&d.heads, 1 - w) || deficit(s) >= 1.0 - f64::from(EPS)
            }
        }),
        StoryTag::PhotoFinish => w.is_some_and(|w| if duel { lost_rounds(w) == 1 } else { at(&d.left, w) == 1 }),
        StoryTag::Stomp => w.is_some_and(|w| {
            if duel {
                lost_rounds(w) == 0
            } else {
                at(&d.left, w) == at(&d.heads, w)
            }
        }),
        StoryTag::BackAndForth => s.lead_changes >= DIVE_BACK_AND_FORTH,
        StoryTag::LastSecondSwing => last_second_swing(s),
        StoryTag::DoubleDive => d.double_dives > 0,
        StoryTag::FriendlyFire => d.friendly_outs > 0,
        StoryTag::HangingOn => d.hanging_on > 0,
        StoryTag::ThroughTheHole | StoryTag::TwoInOne | StoryTag::LastBallStanding => false,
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

/// Whether a Bar Fight's winners were down to their last ball, in teams of 2 or more. Each turn's pops count against
/// the shooter's side (`own_pops`) and the other (the rest); the losers lost every ball, so theirs count the balls a
/// side.
fn last_ball_standing(s: &StoryView) -> bool {
    let Some(w) = s.winner.filter(|&w| w < 2) else {
        return false;
    };
    let mut popped = [0u32; 2];
    for m in &s.turns {
        let side = usize::from(m.side.min(1));
        popped[side] += u32::from(m.own_pops);
        popped[1 - side] += u32::from(m.pops.saturating_sub(m.own_pops));
    }
    let balls = popped[1 - w];
    balls >= 2 && balls.saturating_sub(popped[w]) == 1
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

/// A Bar Fight's K.O. turn, the number the cards give it (from 1): the turn whose shot made the K.O. A Stage Dive's:
/// the turn its K.O. dive landed in. None without a K.O., or without turns (a Stage Dive's facts).
pub fn ko_turn(s: &StoryView) -> Option<usize> {
    if s.game == Game::StageDive {
        ko(s)?;
        return s.dive.as_ref()?.ko_turn.and_then(|n| usize::try_from(n).ok());
    }
    ko_mark(s).map(|(i, _)| i + 1)
}

/// A bar's length in seconds, read off a Bar Fight's turn `i` (its place in the turns, from 0) whose first hit lands
/// at `t` s: turn `n` (from 1) lands it `2 n` bars in, so the turn runs from `t` less a bar (its aim) to `t` and a
/// bar (its end). None where that makes no sense: a time that is not a finite number above zero.
pub fn turn_bar(i: usize, t: f64) -> Option<f32> {
    let bar = (t / (2.0 * (i + 1) as f64)) as f32;
    (bar.is_finite() && bar > 0.0).then_some(bar)
}

/// A Bar Fight's K.O. turn, its place in `s.turns` (from 0), and a bar's length in seconds, read off the turn's time
/// ([`turn_bar`]). None without a K.O., or where the times make no sense.
fn ko_mark(s: &StoryView) -> Option<(usize, f32)> {
    ko(s)?;
    let i = s.turns.iter().position(|m| m.ko)?;
    Some((i, turn_bar(i, s.turns[i].t)?))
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
/// A Bar Fight's, in place of those: every turn that popped a ball or fired a special, from 0.6 s before its first
/// hit to 0.6 s after its end (a bar after its first hit, [`turn_bar`]), so that its later hits on the hit bar's
/// eighths and the damage it left on a ball going off at the next turn's aim, which count in its pops, are in it;
/// and the K.O. turn from its aim to its end; all kept inside 0 to that end.
///
/// A Stage Dive's: every dive and every special, from a bar and 0.6 s before it lands to a bar and 0.6 s after (the
/// turn it lands in, a push landing on the turn's one), and the K.O. turn from its start to its end (or the K.O.,
/// when that comes later); all kept inside 0 to that end.
pub fn highlights(s: &StoryView) -> Vec<(f32, f32)> {
    let Some(ko) = ko(s) else {
        return Vec::new();
    };
    if s.game == Game::StageDive
        && let Some(d) = &s.dive
    {
        let bar = d.bar as f32;
        if !(bar.is_finite() && bar > 0.0) {
            return Vec::new();
        }
        let specials = s.turns.iter().filter(|m| m.special.is_some()).map(|m| m.t as f32);
        let moments = (d.dives.iter().map(|&t| t as f32))
            .chain(specials)
            .map(|t| (t - bar - BAR_MARGIN, t + bar + BAR_MARGIN));
        let ko_turn = (s.turns.iter().find(|m| m.ko)).map(|m| (m.t as f32 - bar, (m.t as f32 + bar).max(ko)));
        let end = ko_turn.map_or(ko, |(_, end)| end);
        return joined(moments.chain(ko_turn), end);
    }
    if s.game == Game::BarFight
        && let Some((i, bar)) = ko_mark(s)
    {
        let end = ko_end(s, ko, (i, bar));
        let moments = (s.turns.iter().enumerate())
            .filter(|(_, m)| m.pops > 0 || m.special.is_some())
            .filter_map(|(k, m)| {
                let (t, bar) = (m.t as f32, turn_bar(k, m.t)?);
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
/// A Bar Fight's: the first hit of the middle turn (of those up to the K.O. turn), the last lead change (the first hit
/// of the turn three quarters of the way when there was none), and the K.O.
pub fn card_times(s: &StoryView) -> Option<[f32; 3]> {
    let ko = ko(s)?;
    if s.game == Game::BarFight
        && let Some((i, bar)) = ko_mark(s)
    {
        let at = |k: usize| s.turns[k].t as f32;
        let end = ko_end(s, ko, (i, bar));
        let change = match s.lc_t.last() {
            Some(&t) if t.is_finite() && t <= end => t,
            _ => at(3 * i / 4),
        };
        return Some([at(i / 2), change, ko]);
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
    /// 2 s long, its first hit landing at `4 n` s, doing `damage` shown HP and popping nothing.
    fn turn(n: u32, side: u8, ball: u8, damage: f64) -> TurnMark {
        TurnMark {
            t: 4.0 * f64::from(n),
            side,
            ball,
            damage,
            friendly: 0.0,
            pops: 0,
            own_pops: 0,
            special: None,
            ko: false,
            cover_only: false,
            through_hole: false,
            lost: false,
        }
    }

    /// A scripted Bar Fight, 3 a side, bars 2 s long: side A (odd turns) beats side B (even turns) at turn 13
    /// (0:52) with 212 shown HP left, after two lead changes (turns 6 and 9), A 90 shown HP behind at worst. A pops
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
            t_ko: Some(52.0),
            winner_hp: 212.0,
            lead_changes: 2,
            score: 3.0,
            fits: true,
            misses: Vec::new(),
            t_fight: 2.0,
            lead: vec![
                (4.0, -9.0),
                (8.0, -4.0),
                (24.25, 6.0),
                (32.0, -6.5),
                (36.0, 8.0),
                (52.0, 21.2),
            ],
            firsts: vec![
                mark(28.0, 0, "Drum roll"),
                mark(32.0, 1, "Oompah"),
                mark(36.0, 0, "Fanfare"),
            ],
            hp_x: 10.0,
            lc_t: vec![24.25, 36.0],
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
        assert_eq!(
            words,
            [
                "Through the hole",
                "Two in one",
                "Friendly fire",
                "Last ball standing",
                "Stomp"
            ]
        );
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

        // Last-second swing: a lead change in the K.O. turn (from 0:50) or the one before (turn 12, from 0:46)
        for (last, swing) in [(52.5, true), (49.0, true), (46.0, true), (45.9, false), (44.0, false)] {
            let mut s = bar_view();
            s.lc_t = vec![24.25, last];
            assert_eq!(has(&s, StoryTag::LastSecondSwing), swing, "a lead change at {last}");
        }

        // Through the hole: a ball shot through its own side's hole
        let mut s = bar_view();
        s.turns[10].through_hole = true;
        assert_eq!(tags(&s), [StoryTag::ThroughTheHole]);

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
        s.turns[10].through_hole = true;
        s.winner_hp = 600.0;
        assert!(tags(&s).is_empty(), "{:?}", tags(&s));
    }

    #[test]
    fn bar_highlights() {
        // every pop (turns 5, 8, 11, 13) and special (turns 7 to 10 and 12) from 0.6 s before its first hit to 0.6 s
        // after its end (a bar after its first hit), and the K.O. turn from its aim (0:50) to its end (0:54); the
        // lead changes and first uses are not moments of their own
        let spans = highlights(&bar_view());
        let want = [
            (19.4, 22.6),
            (27.4, 30.6),
            (31.4, 34.6),
            (35.4, 38.6),
            (39.4, 42.6),
            (43.4, 46.6),
            (47.4, 54.0),
        ];
        assert_eq!(spans.len(), want.len(), "{spans:?}");
        for (got, want) in spans.iter().zip(want) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "{got:?} is not {want:?}");
        }
        // a cover-only or plain turn is no moment
        let mut s = bar_view();
        s.turns[4].pops = 0;
        assert!(near(highlights(&s)[0].0, 27.4), "{:?}", highlights(&s));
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
                    t: 2.0 * f64::from(n) * bar,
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
            for (i, m) in s.turns.iter().enumerate() {
                let read = turn_bar(i, m.t).expect("a bar");
                assert!(
                    (f64::from(read) - bar).abs() < 1e-5,
                    "{bars} bars, turn {}: {read}",
                    i + 1
                );
            }
        }
        assert_eq!(turn_bar(0, f64::NAN), None);
        assert_eq!(turn_bar(3, 0.0), None);
        assert_eq!(turn_bar(3, -8.0), None);
    }

    #[test]
    fn bar_card_times() {
        // the middle turn (7 of 13), the last lead change, the K.O.
        let [middle, change, ko] = card_times(&bar_view()).expect("a K.O.");
        assert!(
            near(middle, 28.0) && near(change, 36.0) && near(ko, 52.0),
            "{middle} {change} {ko}"
        );
        // no lead change: the turn three quarters of the way (10 of 13)
        let quiet = StoryView {
            lc_t: Vec::new(),
            ..bar_view()
        };
        let [middle, change, ko] = card_times(&quiet).expect("a K.O.");
        assert!(
            near(middle, 28.0) && near(change, 40.0) && near(ko, 52.0),
            "{middle} {change} {ko}"
        );
        let none = StoryView {
            t_ko: None,
            winner: None,
            ..bar_view()
        };
        assert_eq!(card_times(&none), None);
    }

    /// The sample Stage Dive ([`crate::seam::sample::dive_story`]): the FLUTES, behind after turn 4, win 1 v 0 at
    /// turn 13 (0:52) after one lead change (0:36).
    fn dive_view() -> StoryView {
        crate::seam::sample::dive_story(7)
    }

    /// The facts of a Stage Dive view, to change.
    fn facts(s: &mut StoryView) -> &mut DiveFacts {
        s.dive.as_mut().expect("a Stage Dive's facts")
    }

    #[test]
    fn dive_tags() {
        assert_eq!(tags_for(Game::StageDive), DIVE_TAGS);
        let words: Vec<&str> = DIVE_TAGS.iter().map(|t| t.words()).collect();
        assert_eq!(
            words,
            [
                "Comeback",
                "Photo finish",
                "Back and forth",
                "Last-second swing",
                "Double dive",
                "Friendly fire",
                "Stomp",
                "Hanging on"
            ]
        );
        // behind after turn 4, and one FLUTE left
        let base = dive_view();
        assert_eq!(tags(&base), [StoryTag::Comeback, StoryTag::PhotoFinish]);
        assert_eq!(ko_turn(&base), Some(13));

        // Comeback: the winners behind at some point, by the lead or from the start
        let mut s = dive_view();
        s.lead.retain(|&(_, l)| l >= 0.0);
        assert!(!has(&s, StoryTag::Comeback));
        facts(&mut s).heads = vec![2, 3];
        assert!(has(&s, StoryTag::Comeback));

        // Photo finish: one left; Stomp: all kept
        let mut s = dive_view();
        facts(&mut s).left = vec![2, 0];
        assert_eq!(tags(&s), [StoryTag::Comeback]);
        facts(&mut s).left = vec![3, 0];
        assert_eq!(tags(&s), [StoryTag::Comeback, StoryTag::Stomp]);

        // Back and forth: from DIVE_BACK_AND_FORTH lead changes
        let mut s = dive_view();
        s.lead_changes = DIVE_BACK_AND_FORTH;
        assert!(has(&s, StoryTag::BackAndForth));
        s.lead_changes = DIVE_BACK_AND_FORTH - 1;
        assert!(!has(&s, StoryTag::BackAndForth));

        // Last-second swing: the last lead change 3 s or less before the K.O.
        for (last, swing) in [(49.0, true), (52.0, true), (48.9, false)] {
            let mut s = dive_view();
            s.lc_t = vec![36.0, last];
            assert_eq!(has(&s, StoryTag::LastSecondSwing), swing, "a lead change at {last}");
        }

        // Double dive, Friendly fire, Hanging on: from the match's facts
        let mut s = dive_view();
        facts(&mut s).double_dives = 1;
        assert!(has(&s, StoryTag::DoubleDive));
        let mut s = dive_view();
        facts(&mut s).friendly_outs = 1;
        assert!(has(&s, StoryTag::FriendlyFire));
        // ... a FLUTE moving a FLUTE is not enough: it must go off
        s.turns[4].friendly = 2.0;
        facts(&mut s).friendly_outs = 0;
        assert!(!has(&s, StoryTag::FriendlyFire));
        let mut s = dive_view();
        facts(&mut s).hanging_on = 1;
        assert!(has(&s, StoryTag::HangingOn));

        // a one on one: lost round 1 is a comeback, 2-1 a photo finish, 2-0 a stomp
        let mut s = dive_view();
        s.lead.clear();
        facts(&mut s).kind = Kind::Duel;
        for (rounds, want) in [
            (vec![1, 0, 0], vec![StoryTag::Comeback, StoryTag::PhotoFinish]),
            (vec![0, 1, 0], vec![StoryTag::PhotoFinish]),
            (vec![0, 0], vec![StoryTag::Stomp]),
        ] {
            facts(&mut s).rounds = rounds.clone();
            assert_eq!(tags(&s), want, "rounds {rounds:?}");
        }

        // no winner, no Comeback, Photo finish or Stomp; no facts, no tags
        let mut s = dive_view();
        s.winner = None;
        s.t_ko = None;
        facts(&mut s).left = vec![3, 3];
        assert!(tags(&s).is_empty(), "{:?}", tags(&s));
        let s = StoryView {
            dive: None,
            ..dive_view()
        };
        assert!(tags(&s).is_empty(), "{:?}", tags(&s));

        // Bar Fight's own tags never come to a Stage Dive, nor Stage Dive's to a Bar Fight
        let mut s = dive_view();
        s.turns[4].through_hole = true;
        s.turns[4].pops = 2;
        assert!(!has(&s, StoryTag::ThroughTheHole) && !has(&s, StoryTag::TwoInOne));
        let mut s = bar_view();
        s.dive = dive_view().dive;
        facts(&mut s).hanging_on = 1;
        assert!(!has(&s, StoryTag::HangingOn));
    }

    #[test]
    fn ffa_only_two_tags() {
        // the TUBA (side 2 of 4) wins a Free For All whose facts would earn every tag in a squad
        let mut s = dive_view();
        s.winner = Some(2);
        s.lead.clear();
        s.lead_changes = 9;
        s.lc_t = vec![51.0];
        let f = facts(&mut s);
        f.kind = Kind::FreeForAll;
        f.sides = ["FLUTE", "CELLO", "TUBA", "HARP"].map(str::to_string).to_vec();
        f.heads = vec![1, 1, 1, 1];
        f.left = vec![0, 0, 1, 0];
        f.double_dives = 1;
        f.friendly_outs = 1;
        f.hanging_on = 1;
        assert_eq!(tags(&s), [StoryTag::DoubleDive, StoryTag::HangingOn]);
        let f = facts(&mut s);
        f.double_dives = 0;
        f.hanging_on = 0;
        assert!(tags(&s).is_empty(), "{:?}", tags(&s));
    }

    #[test]
    fn dive_highlights() {
        // every dive (0:16, 0:28, 0:36, 0:40, 0:52) and special (0:28, 0:44) from a bar and 0.6 s before it to a bar
        // and 0.6 s after, and the K.O. turn from its start (0:50) to its end (0:54); joined, inside 0 to 0:54
        let spans = highlights(&dive_view());
        let want = [(13.4, 18.6), (25.4, 30.6), (33.4, 46.6), (49.4, 54.0)];
        assert_eq!(spans.len(), want.len(), "{spans:?}");
        for (got, want) in spans.iter().zip(want) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "{got:?} is not {want:?}");
        }
        // a dive at a turn's start (a sticky's pop at 0:22) is a moment of its own; a turn with neither is none
        let mut s = dive_view();
        facts(&mut s).dives = vec![22.0, 52.0];
        s.turns[6].special = None;
        s.turns[10].special = None;
        let spans = highlights(&s);
        assert_eq!(spans.len(), 2, "{spans:?}");
        assert!(near(spans[0].0, 19.4) && near(spans[0].1, 24.6), "{spans:?}");
        // no K.O., no highlights
        let s = StoryView {
            t_ko: None,
            winner: None,
            ..dive_view()
        };
        assert!(highlights(&s).is_empty());
    }
}
