//! The autopilot (UR3): a run that finds fights for several pairs in the background, lets the owner pick one per
//! pair on the review wall (or picks for them), renders at the run's time and gives each video a posting day.
//!
//! Everything here is plain data and plain rules: the trust dial, when the renders run, the house rules that fill
//! each pair's arena, mood, theme and tempo, the run and its pairs' stages, the plan's rows, posting days and
//! times in words. `state::autopilot` drives a run; `store::autopilot` keeps it in `config/autopilot.toml`.

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::path::PathBuf;

use bf_core::fightfile::{BarSettings, Game, VENUES, venue_moods};
use chrono::{Datelike as _, Days, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};

use crate::model::JobId;
use crate::model::draft::{DiveDraft, Draft, Kind, game_name, is_default, mood_in};
use crate::model::health::{self, Health};
use crate::model::history::{History, RequestLink};
use crate::model::requests::{Answers, Pair, RequestKind, RequestRow, RequestState};
use crate::model::stages::{StageChoice, shapes_for};

/// How far a run may go on its own (the trust dial).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trust {
    /// It finds three fights per pair and waits for the owner to pick one on the review wall.
    #[default]
    FindIPick,
    /// It renders the first fight of each pair's ranked list.
    RenderBest,
    /// As Render the best, and gives each video a posting day.
    ReadyToPost,
}

impl Trust {
    /// All three, in the dial's order.
    pub const ALL: [Trust; 3] = [Trust::FindIPick, Trust::RenderBest, Trust::ReadyToPost];

    pub fn words(self) -> &'static str {
        match self {
            Trust::FindIPick => "Find fights, I pick",
            Trust::RenderBest => "Render the best",
            Trust::ReadyToPost => "Ready to post",
        }
    }

    /// The run picks for the owner, so nothing waits on the wall.
    pub fn picks(self) -> bool {
        self != Trust::FindIPick
    }
}

/// When a run's videos render. Finding always starts at Start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum When {
    Now,
    /// After 10 minutes with no mouse or keys anywhere on the PC.
    Idle,
    /// At the next such time on this PC's clock.
    Tonight {
        hour: u8,
        minute: u8,
    },
}

impl When {
    /// Tonight at 2:00 AM, the usual run's time.
    pub const TONIGHT: When = When::Tonight { hour: 2, minute: 0 };

    pub fn words(&self) -> String {
        match *self {
            When::Now => "Now".to_string(),
            When::Idle => "When the PC is idle".to_string(),
            When::Tonight { hour, minute } => format!("Tonight at {}", clock_words(hour, minute)),
        }
    }
}

/// Whether the usual run starts by itself, at most once a day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SelfStart {
    #[default]
    Off,
    /// When the PC has been idle for 10 minutes.
    WhenIdle,
    /// Every night at 1:00 AM.
    Nightly,
}

impl SelfStart {
    /// All three, in the order Autopilot lists them.
    pub const ALL: [SelfStart; 3] = [SelfStart::Off, SelfStart::WhenIdle, SelfStart::Nightly];
    /// The nightly start's time: 1:00 AM.
    pub const NIGHTLY: (u8, u8) = (1, 0);

    pub fn words(self) -> &'static str {
        match self {
            SelfStart::Off => "Off",
            SelfStart::WhenIdle => "When the PC is idle",
            SelfStart::Nightly => "Every night at 1:00 AM",
        }
    }
}

/// One house rule: the app chooses by its rule, or the owner fixed one value (a `picture.venue` word, a mood word
/// or a theme's id).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rule {
    #[default]
    Auto,
    Fixed(String),
}

/// When videos are given posting days: at `hour` (0 to 23) every `every` days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct PostRule {
    pub hour: u8,
    pub every: u8,
}

impl Default for PostRule {
    /// One a day at 6 PM.
    fn default() -> PostRule {
        PostRule { hour: 18, every: 1 }
    }
}

/// The house rules that fill each pair of a run: arena, mood, theme and posting days.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HouseRules {
    pub arena: Rule,
    pub mood: Rule,
    pub theme: Rule,
    pub post: PostRule,
}

/// The game the plan's pairs are made in until a row's own switch says otherwise ("Make them as", above the plan's
/// rows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MakeAs {
    /// Each in the game its request asks for.
    AsAsked,
    #[default]
    Boxing,
    BarFight,
    StageDive,
}

impl MakeAs {
    pub const ALL: [MakeAs; 4] = [MakeAs::AsAsked, MakeAs::Boxing, MakeAs::BarFight, MakeAs::StageDive];

    pub fn words(self) -> &'static str {
        match self {
            MakeAs::AsAsked => "As asked",
            MakeAs::Boxing => game_name(Game::Boxing),
            MakeAs::BarFight => game_name(Game::BarFight),
            MakeAs::StageDive => game_name(Game::StageDive),
        }
    }

    /// The game of a pair whose request asks for `asked`; none for a pair nobody asked for, which is boxing as asked.
    pub fn game(self, asked: Option<Game>) -> Game {
        match self {
            MakeAs::AsAsked => asked.unwrap_or(Game::Boxing),
            MakeAs::Boxing => Game::Boxing,
            MakeAs::BarFight => Game::BarFight,
            MakeAs::StageDive => Game::StageDive,
        }
    }

    /// How the usual run's line ends: "the top 5 fair requests", and as what when that is not Boxing.
    pub fn of_the_top(self) -> &'static str {
        match self {
            MakeAs::AsAsked => ", each as asked",
            MakeAs::Boxing => "",
            MakeAs::BarFight => ", as Bar Fights",
            MakeAs::StageDive => ", as Stage Dives",
        }
    }
}

/// What "Save as my usual run" keeps, and whether it starts by itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UsualRun {
    pub trust: Trust,
    pub when: When,
    /// How many requests the plan ticks.
    pub count: usize,
    /// The game it makes them in ("Make them as"); written only when it is not Boxing, as a draft's game is.
    #[serde(skip_serializing_if = "is_default")]
    pub make_as: MakeAs,
    pub self_start: SelfStart,
}

impl Default for UsualRun {
    fn default() -> UsualRun {
        UsualRun {
            trust: Trust::FindIPick,
            when: When::TONIGHT,
            count: 3,
            make_as: MakeAs::Boxing,
            self_start: SelfStart::Off,
        }
    }
}

/// How hard each find of a run works (the plan's "Finding" sliders): the threads it searches on and the seeds it
/// checks before it picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FindLimits {
    /// Threads a find runs on; 0: half of Settings' worker threads (at least 1), as before 1.28.
    pub threads: usize,
    /// Seeds a find checks (from seed 1, a cached search's included) before it picks.
    pub seeds: u64,
}

/// The seeds slider: least, most and step (a search chunk).
pub const FIND_SEEDS_RANGE: (u64, u64, u64) = (512, 65_536, 512);

impl Default for FindLimits {
    fn default() -> FindLimits {
        FindLimits {
            threads: 0,
            seeds: 8_192,
        }
    }
}

impl FindLimits {
    /// The threads a find runs on, on a PC with `cores` whose Settings allow `workers`: 1 to `cores`.
    pub fn threads_for(self, workers: usize, cores: usize) -> usize {
        let threads = if self.threads == 0 { workers / 2 } else { self.threads };
        threads.clamp(1, cores.max(1))
    }

    /// The seeds a find checks, kept within [`FIND_SEEDS_RANGE`] on a whole step.
    pub fn seeds(self) -> u64 {
        let (lo, hi, step) = FIND_SEEDS_RANGE;
        (self.seeds.clamp(lo, hi) / step) * step
    }
}

/// What one pair's video shows, as the house rules (or the owner's menus) filled it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PairShow {
    /// The arena (a `picture.venue` word).
    pub venue: String,
    /// The Main Event's mood (a mood word); kept for every arena, used in the Main Event only.
    pub mood: String,
    /// The theme's id.
    pub theme: String,
    /// The tempo, as bars in 61 s.
    pub bars: u32,
    /// A rematch: arena, mood and theme come from the fight it rematches (US21).
    #[serde(default)]
    pub rematch: bool,
    /// The game the pair is made in: "Make them as" (`MakeAs`), or its row's own switch. A Bar Fight has no arena or
    /// mood (`venue` and `mood` are the draft's own, unused). Left out of a boxing pair's saved run.
    #[serde(default, skip_serializing_if = "is_default")]
    pub game: Game,
    /// A Bar Fight's balls a side and page: what a new one starts with (Settings', or a rematch's first video's), or
    /// the owner's menus. Left out of a boxing pair's saved run, and of a Bar Fight's at the game's own start.
    #[serde(default, skip_serializing_if = "is_default")]
    pub bar: BarSettings,
    /// A Stage Dive pair's kind of fight and its stage. Only a Stage Dive pair has them, so a run saved before it is
    /// saved as it was.
    #[serde(default, deserialize_with = "chip_or_new", skip_serializing_if = "Option::is_none")]
    pub dive: Option<MatchChip>,
}

/// A Stage Dive pair's settings on the run plan: the kind of fight and the stage its video is on.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MatchChip {
    pub kind: Kind,
    /// The stage its video is on.
    #[serde(default)]
    pub stage: StageChoice,
    /// The app chose that stage ([`any_stage`]).
    #[serde(default)]
    pub any: bool,
    /// What its dice roll: where everyone starts, and who else is in a Free For All.
    #[serde(default)]
    pub roll: u32,
}

impl Default for MatchChip {
    /// Teams, as the setup sheet starts, on the plain square.
    fn default() -> MatchChip {
        MatchChip {
            kind: DiveDraft::default().kind,
            stage: StageChoice::Plain,
            any: false,
            roll: 0,
        }
    }
}

/// A saved run's chip; one this version can't read (the first Stage Dive's) as a new one.
fn chip_or_new<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<MatchChip>, D::Error> {
    Ok(Some(MatchChip::deserialize(d).unwrap_or_default()))
}

/// Any ready stage with a shape of its own that a fight of `kind` fits on, by the dice of `roll`; never the one called
/// `last`.
pub fn any_stage(kind: Kind, last: Option<&str>, roll: u32) -> StageChoice {
    let of_kind = DiveDraft {
        kind,
        ..DiveDraft::default()
    };
    let stages: Vec<StageChoice> = (shapes_for(of_kind.heads()).into_iter())
        .map(StageChoice::of_key)
        .filter(|stage| Some(stage.name()) != last)
        .collect();
    match stages.len() {
        0 => StageChoice::Plain,
        n => stages[bf_core::rng::Generator::new(u64::from(roll)).choice_index(n)].clone(),
    }
}

/// The name of the stage the newest Stage Dive was on, when the history knows it.
pub fn last_stage(history: &History) -> Option<String> {
    let dives = history
        .fights
        .iter()
        .filter_map(|f| Some((f.made, f.details.as_ref()?.dive.as_ref()?)));
    let (_, newest) = dives.max_by_key(|(made, _)| *made)?;
    Some(newest.stage.clone()).filter(|name| !name.is_empty())
}

/// The key of a pair's card picture on the plan. The card shows the two fighters in the arena
/// (in its mood when it has moods) and REMATCH when it is one; theme and tempo don't show, so
/// changing them keeps the picture. A Bar Fight's card has no arena: its game and its balls a side stand in for it, and
/// a Stage Dive's kind of fight, stage and dice with its game.
pub fn card_key(fighters: &[String; 2], show: &PairShow) -> u64 {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    let mut hasher = DefaultHasher::new();
    match show.game {
        Game::Boxing => {
            let mood = mood_in(&show.venue, &show.mood);
            (fighters, show.venue.as_str(), mood, show.rematch).hash(&mut hasher);
        }
        Game::BarFight => (fighters, show.game.word(), show.bar.balls, show.rematch).hash(&mut hasher),
        // a Stage Dive's card shows its match's line-up
        Game::StageDive => (fighters, show.game.word(), &show.dive, show.rematch).hash(&mut hasher),
    }
    hasher.finish()
}

/// Where one pair of a run is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Stage {
    /// Its finding has not started.
    Waiting,
    /// Its handicap is being found.
    Balancing {
        done: u32,
        total: u32,
    },
    /// Its fights are being found.
    Searching {
        fits: u32,
        checked: u64,
    },
    /// Its fights wait for the owner's pick.
    OnWall,
    /// The owner skipped it for now; it comes back after the others.
    Skipped,
    /// A fight was picked and is on its way to the queue.
    Picked {
        seed: u64,
    },
    Queued {
        job: JobId,
    },
    Rendering {
        job: JobId,
    },
    Done {
        job: JobId,
        folder: PathBuf,
    },
    /// No fight fitted the story: why, in words.
    NoFit {
        reason: String,
    },
    /// Its finding or its video failed: why, in words.
    Failed {
        reason: String,
    },
}

/// One pair of a run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunPair {
    /// Roster names, left then right.
    pub fighters: [String; 2],
    /// The request it answers, if it came from the request list.
    #[serde(default)]
    pub request: Option<RequestLink>,
    pub show: PairShow,
    /// Uneven at the last health check: the side that wins more and its share.
    #[serde(default)]
    pub uneven: Option<(usize, f64)>,
    pub stage: Stage,
    /// The handicap its finding settled on.
    #[serde(default)]
    pub handicap: Option<[f64; 2]>,
    /// "Make it anyway": the story may have one lead change.
    #[serde(default)]
    pub one_lead_change: bool,
    /// Its whole fight, fixed at Start, with the handicap and captions the finding gives.
    #[serde(default)]
    pub draft: Option<Draft>,
    /// Its fit seeds, in the wall's order (`story::different_order`).
    #[serde(default)]
    pub order: Vec<u64>,
    /// Where in `order` the wall's three start.
    #[serde(default)]
    pub shown: usize,
    /// Its posting day (Ready to post).
    #[serde(default, with = "opt_day", skip_serializing_if = "Option::is_none")]
    pub post_day: Option<NaiveDate>,
    /// What the render's checks fixed, in their words.
    #[serde(default)]
    pub fixed: Vec<String>,
}

/// One run of the autopilot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// Its own number, never reused.
    pub id: u64,
    /// The version of the app its fights are found by: a seed is that version's fight. Empty in a run started before
    /// 1.27.0.
    #[serde(default)]
    pub version: String,
    pub trust: Trust,
    pub when: When,
    /// Tonight's time, in seconds since 1970 UTC, fixed at Start.
    #[serde(default)]
    pub hold_at: Option<u64>,
    /// When Start was pressed, in seconds since 1970 UTC.
    pub started: u64,
    pub pairs: Vec<RunPair>,
}

/// What a run is doing as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// A pair waits to be found or is being found.
    Finding,
    /// Every pair found waits for the owner's pick.
    OnYou,
    /// Videos are picked, queued or rendering.
    Rendering,
    /// It made its videos, or could make none: the summary shows.
    Ended,
}

impl Run {
    /// Finding while any pair waits to be found or is being found; else Rendering while any video is picked, queued
    /// or rendering; else Ended once any video is done or every pair is done, has no fit or failed; else OnYou.
    pub fn phase(&self) -> Phase {
        let any = |f: fn(&Stage) -> bool| self.pairs.iter().any(|p| f(&p.stage));
        if any(|s| matches!(s, Stage::Waiting | Stage::Balancing { .. } | Stage::Searching { .. })) {
            Phase::Finding
        } else if any(|s| matches!(s, Stage::Picked { .. } | Stage::Queued { .. } | Stage::Rendering { .. })) {
            Phase::Rendering
        } else if any(|s| matches!(s, Stage::Done { .. }))
            || self
                .pairs
                .iter()
                .all(|p| matches!(p.stage, Stage::Done { .. } | Stage::NoFit { .. } | Stage::Failed { .. }))
        {
            Phase::Ended
        } else {
            Phase::OnYou
        }
    }

    /// Pairs waiting on the wall, skipped ones included.
    pub fn waiting(&self) -> usize {
        self.pairs
            .iter()
            .filter(|p| matches!(p.stage, Stage::OnWall | Stage::Skipped))
            .count()
    }

    /// A new run may start by itself in this one's place: it ended and no pair waits on the wall to be picked or
    /// skipped (skipped pairs do not hold it back).
    pub fn makes_way(&self) -> bool {
        self.phase() == Phase::Ended && !self.pairs.iter().any(|p| matches!(p.stage, Stage::OnWall))
    }

    /// The PC is kept awake while the run finds or renders; not while it only waits for picks.
    pub fn keeps_awake(&self) -> bool {
        matches!(self.phase(), Phase::Finding | Phase::Rendering)
    }
}

/// Everything the autopilot keeps: the house rules, the usual run, the current (or last) run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutopilotBook {
    pub rules: HouseRules,
    pub usual: UsualRun,
    /// How hard each find works.
    pub find: FindLimits,
    pub run: Option<Run>,
    /// The id the next run gets.
    pub next_run: u64,
    /// The day the usual run last started by itself (at most once a day).
    #[serde(with = "opt_day", skip_serializing_if = "Option::is_none")]
    pub self_started: Option<NaiveDate>,
}

impl Default for AutopilotBook {
    fn default() -> AutopilotBook {
        AutopilotBook {
            rules: HouseRules::default(),
            usual: UsualRun::default(),
            find: FindLimits::default(),
            run: None,
            next_run: 1,
            self_started: None,
        }
    }
}

/// One row of the plan: an open request.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanRow {
    /// Its place in the request list.
    pub index: usize,
    /// As the request list writes it ("French Horn vs Trombone").
    pub fight: String,
    /// Roster names, left then right; none when the app lacks a fighter.
    pub fighters: Option<[String; 2]>,
    /// The game its pair is made in (the row's switch); its health is that game's.
    pub game: Game,
    pub health: Health,
    /// It can be ticked: Fair, made fair by the app, Uneven, Unchecked or Checking.
    pub tickable: bool,
    /// Why it is unticked or skipped, in words: an Uneven pair's health line, the reason a pair can't be made, the
    /// fighter the app lacks.
    pub why: Option<String>,
}

/// The plan's rows: the open requests (no video made for them yet) in the request list's order, Other ideas and
/// Stage Dive requests (teams, a Free For All, a stage) left out, each in the game `game` gives its pair
/// (a pair the app lacks a fighter of is boxing's) with its `health` in that game. Fair, Uneven, Unchecked and
/// Checking pairs can be ticked; Can't make and Not in the app cannot.
pub fn plan_rows(
    rows: &[RequestRow],
    history: &History,
    game: impl Fn(&[String; 2]) -> Game,
    health: impl Fn(&RequestRow, Game) -> Health,
) -> Vec<PlanRow> {
    let answers = Answers::of(history);
    rows.iter()
        .enumerate()
        .filter(|(_, row)| {
            row.kind != RequestKind::OtherIdea && row.extra.is_none() && answers.state_of(row) == RequestState::Open
        })
        .map(|(index, row)| {
            let fighters = match &row.pair {
                Pair::Fighters(f) => Some(f.clone()),
                Pair::Missing(_) => None,
            };
            let game = fighters.as_ref().map_or(Game::Boxing, &game);
            let h = health(row, game);
            let (tickable, why) = match &h {
                Health::Fair { .. }
                | Health::FairAll { .. }
                | Health::MadeFair
                | Health::Unchecked
                | Health::Checking => (fighters.is_some(), None),
                Health::Uneven { .. } => {
                    let names = fighters.clone().unwrap_or_default();
                    let names = names.map(|n| crate::wording::display_name(&n));
                    (fighters.is_some(), Some(health::line(&h, [&names[0], &names[1]])))
                }
                Health::CantMake { reason } => (false, Some(reason.clone())),
                Health::NotInApp { name } => (false, Some(format!("{name} isn't a fighter yet."))),
            };
            PlanRow {
                index,
                fight: row.fight.clone(),
                fighters,
                game,
                health: h,
                tickable,
                why,
            }
        })
        .collect()
}

/// The fights of the first `count` Fair rows: what the plan ticks to start with. A Bar Fight nobody has checked yet
/// counts as well (the run balances it): turned to Bar Fight, the plan keeps its ticks while the checks come in, and a
/// night never goes by for want of them.
pub fn first_ticked(rows: &[PlanRow], count: usize) -> Vec<String> {
    let takes = |r: &PlanRow| match r.health {
        Health::Fair { .. } => true,
        Health::Unchecked | Health::Checking => r.game == Game::BarFight,
        _ => false,
    };
    rows.iter()
        .filter(|r| r.tickable && takes(r))
        .take(count)
        .map(|r| r.fight.clone())
        .collect()
}

/// Videos the arena rule looks back over.
const ARENA_LOOKBACK: usize = 5;
/// Videos in an arena with moods that the mood rule looks back over.
const MOOD_LOOKBACK: usize = 3;

/// The arena by `rule`: a fixed arena this version knows, else one not used in the last 5 videos (`recent`, newest
/// first), never the original arena; among those the one used longest ago, one never used first, list order on
/// ties; the Main Event when every arena was used in the last 5.
pub fn pick_venue(rule: &Rule, recent: &[String]) -> String {
    if let Rule::Fixed(word) = rule
        && VENUES.contains(&word.as_str())
    {
        return word.clone();
    }
    least_recent(&VENUES[1..], recent, ARENA_LOOKBACK)
        .unwrap_or(VENUES[1])
        .to_string()
}

/// The mood of the arena `venue` by `rule`: a fixed mood that arena has, else one of its own not used in the last 3
/// videos with a mood (`recent`, newest first), the one used longest ago as for arenas. An arena without moods gets
/// one of the Main Event's, which nothing draws.
pub fn pick_mood(rule: &Rule, venue: &str, recent: &[String]) -> String {
    let own = match venue_moods(venue) {
        [] => venue_moods(VENUES[1]),
        own => own,
    };
    if let Rule::Fixed(word) = rule
        && own.contains(&word.as_str())
    {
        return word.clone();
    }
    least_recent(own, recent, MOOD_LOOKBACK).unwrap_or(own[0]).to_string()
}

/// Of `choices`, those not among the first `skip` of `recent` (newest first), the one used longest ago: one never
/// used first, the earlier in `choices` on a tie.
fn least_recent<'a>(choices: &[&'a str], recent: &[String], skip: usize) -> Option<&'a str> {
    let last_use = |c: &str| recent.iter().position(|r| r == c).unwrap_or(usize::MAX);
    choices
        .iter()
        .copied()
        .filter(|c| !recent.iter().take(skip).any(|r| r == c))
        .min_by_key(|c| Reverse(last_use(c)))
}

/// The theme by `rule`: a fixed theme the pair is offered, else the pair's best recommended theme not in `used`
/// (the themes of the last 7 days' videos and of the run's earlier pairs), else its best recommended, else the
/// first it is offered; none when it is offered none.
pub fn pick_theme(rule: &Rule, recommended: &[String], offered: &[String], used: &[String]) -> Option<String> {
    if let Rule::Fixed(theme) = rule
        && offered.contains(theme)
    {
        return Some(theme.clone());
    }
    recommended
        .iter()
        .find(|t| !used.contains(t))
        .or_else(|| recommended.first())
        .or_else(|| offered.first())
        .cloned()
}

/// The arenas of the boxing videos made, newest first. A Bar Fight has no arena (its video's facts keep the draft's
/// leftover one), so its videos are not counted.
pub fn recent_venues(history: &History) -> Vec<String> {
    history
        .newest_first()
        .into_iter()
        .filter_map(|f| f.video.as_ref())
        .filter(|v| v.game == Game::Boxing)
        .map(|v| v.venue.clone())
        .collect()
}

/// The moods of the boxing videos made in an arena that has moods, newest first (a Bar Fight's video has no mood: see
/// [`recent_venues`]).
pub fn recent_moods(history: &History) -> Vec<String> {
    history
        .newest_first()
        .into_iter()
        .filter_map(|f| f.video.as_ref())
        .filter(|v| v.game == Game::Boxing && !venue_moods(&v.venue).is_empty())
        .filter_map(|v| v.mood.clone())
        .collect()
}

/// The themes of the fights made at or after `since` (seconds since 1970 UTC), newest first.
pub fn themes_since(history: &History, since: u64) -> Vec<String> {
    history
        .newest_first()
        .into_iter()
        .filter(|f| f.made >= since)
        .filter_map(|f| f.details.as_ref().map(|d| d.theme.clone()))
        .collect()
}

/// `count` posting days by `rule`: from `now`'s day (the next day once `now` is at or past the hour), every
/// `rule.every` days (at least 1), skipping the days in `taken`.
pub fn post_days(taken: &BTreeSet<NaiveDate>, now: NaiveDateTime, rule: PostRule, count: usize) -> Vec<NaiveDate> {
    let every = Days::new(u64::from(rule.every.max(1)));
    let mut day = if now.time() < at_hour(rule.hour) {
        now.date()
    } else {
        now.date() + Days::new(1)
    };
    let mut out = Vec::with_capacity(count);
    while out.len() < count {
        if !taken.contains(&day) {
            out.push(day);
        }
        match day.checked_add_days(every) {
            Some(next) => day = next,
            None => break,
        }
    }
    out
}

/// `hour` o'clock (kept within the day).
fn at_hour(hour: u8) -> NaiveTime {
    NaiveTime::from_hms_opt(u32::from(hour.min(23)), 0, 0).unwrap_or(NaiveTime::MIN)
}

/// A posting day in words, against `today`: "Post today, 6 PM", "Post tomorrow, 6 PM", "Post Thu 17, 6 PM", or
/// "Was due Sun 13" once it has passed.
pub fn post_words(day: NaiveDate, hour: u8, today: NaiveDate) -> String {
    let named = || format!("{} {}", day.format("%a"), day.day());
    let when = if day < today {
        return format!("Was due {}", named());
    } else if day == today {
        "today".to_string()
    } else if today.checked_add_days(Days::new(1)) == Some(day) {
        "tomorrow".to_string()
    } else {
        named()
    };
    format!("Post {when}, {}", hour_words(hour))
}

/// An hour in words: "6 PM", "12 AM".
fn hour_words(hour: u8) -> String {
    let (h, half) = twelve(hour);
    format!("{h} {half}")
}

/// A time of day in words: "2:00 AM", "12:05 AM", "11:30 PM".
pub fn clock_words(hour: u8, minute: u8) -> String {
    let (h, half) = twelve(hour);
    format!("{h}:{:02} {half}", minute.min(59))
}

/// An hour (0 to 23) on a twelve-hour clock, with AM or PM.
fn twelve(hour: u8) -> (u8, &'static str) {
    let hour = hour.min(23);
    let h = match hour % 12 {
        0 => 12,
        h => h,
    };
    (h, if hour < 12 { "AM" } else { "PM" })
}

/// The next `hour`:`minute` after `now` (today's when it is still to come, else tomorrow's).
pub fn next_time(now: NaiveDateTime, hour: u8, minute: u8) -> NaiveDateTime {
    let time = NaiveTime::from_hms_opt(u32::from(hour.min(23)), u32::from(minute.min(59)), 0).unwrap_or(NaiveTime::MIN);
    let today = now.date().and_time(time);
    if today > now {
        today
    } else {
        today.checked_add_days(Days::new(1)).unwrap_or(today)
    }
}

/// A Tonight hold's night ends at this hour: 7:00 AM.
const NIGHT_ENDS: u32 = 7;

/// The first 7:00 AM after `t`.
pub fn night_end(t: NaiveDateTime) -> NaiveDateTime {
    let seven = t
        .date()
        .and_time(NaiveTime::from_hms_opt(NIGHT_ENDS, 0, 0).unwrap_or(NaiveTime::MIN));
    if seven > t {
        seven
    } else {
        seven.checked_add_days(Days::new(1)).unwrap_or(seven)
    }
}

/// The latest time at `at`'s time of day that is at or before `now`.
fn latest_such(at: NaiveDateTime, now: NaiveDateTime) -> NaiveDateTime {
    let today = now.date().and_time(at.time());
    if today <= now {
        today
    } else {
        today.checked_sub_days(Days::new(1)).unwrap_or(today)
    }
}

/// A video held for Tonight at `at` may start at `now` (both local): `at` has come, and `now` is in a night that
/// starts at `at`'s time of day (that night or a later one) and runs until the 7:00 AM after it. A video still
/// waiting when the night ends waits for the same time the next night.
pub fn night_lets_go(at: NaiveDateTime, now: NaiveDateTime) -> bool {
    now >= at && now < night_end(latest_such(at, now))
}

/// When a video held for Tonight at `at` may start, seen at `now` (both local): `now` when it may, else the next
/// time of day of `at` that is no earlier than `at`.
pub fn night_start(at: NaiveDateTime, now: NaiveDateTime) -> NaiveDateTime {
    if now < at {
        at
    } else if night_lets_go(at, now) {
        now
    } else {
        latest_such(at, now).checked_add_days(Days::new(1)).unwrap_or(now)
    }
}

/// Tonight's time for a run that started by itself at `now`: `hour`:`minute` of this night when it has already
/// come (`now` is before the 7:00 AM after it), so its videos render once picked; else the next such time.
pub fn self_start_time(now: NaiveDateTime, hour: u8, minute: u8) -> NaiveDateTime {
    let next = next_time(now, hour, minute);
    let latest = next.checked_sub_days(Days::new(1)).unwrap_or(next);
    if latest <= now && now < night_end(latest) {
        latest
    } else {
        next
    }
}

/// The PC's local time at `secs` (seconds since 1970 UTC).
pub fn local_of(secs: u64) -> NaiveDateTime {
    use chrono::TimeZone as _;
    let secs = i64::try_from(secs).unwrap_or(i64::MAX);
    chrono::Local
        .timestamp_opt(secs, 0)
        .earliest()
        .map_or_else(NaiveDateTime::default, |t| t.naive_local())
}

/// The local time `at` in seconds since 1970 UTC (a time skipped by a clock change: an hour later).
pub fn utc_of(at: NaiveDateTime) -> u64 {
    use chrono::TimeZone as _;
    let of = |t: NaiveDateTime| chrono::Local.from_local_datetime(&t).earliest();
    of(at)
        .or_else(|| of(at + chrono::Duration::hours(1)))
        .map_or(0, |t| u64::try_from(t.timestamp()).unwrap_or(0))
}

/// A day kept as text ("2026-12-14") in the autopilot's file, the queue and the history.
pub(crate) mod opt_day {
    use chrono::NaiveDate;
    use serde::{Deserialize as _, Deserializer, Serializer};

    const FORMAT: &str = "%Y-%m-%d";

    pub fn serialize<S: Serializer>(day: &Option<NaiveDate>, to: S) -> Result<S::Ok, S::Error> {
        match day {
            Some(day) => to.serialize_some(&day.format(FORMAT).to_string()),
            None => to.serialize_none(),
        }
    }

    /// A day it cannot read is no day.
    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Option<NaiveDate>, D::Error> {
        let text: Option<String> = Option::deserialize(from)?;
        Ok(text.and_then(|t| NaiveDate::parse_from_str(t.trim(), FORMAT).ok()))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bf_core::fightfile::{VENUE_MOODS, VENUES};
    use chrono::{NaiveDate, NaiveDateTime};

    use super::*;

    #[test]
    fn find_limits_default_to_half_the_workers_and_8192_seeds() {
        let d = FindLimits::default();
        assert_eq!((d.threads_for(15, 16), d.seeds()), (7, 8_192));
        assert_eq!(d.threads_for(1, 16), 1);
        let set = FindLimits {
            threads: 12,
            seeds: 70_000,
        };
        // within the PC's cores and the slider's range, on a whole step
        assert_eq!((set.threads_for(15, 8), set.seeds()), (8, 65_536));
        assert_eq!(
            FindLimits {
                threads: 3,
                seeds: 1_000
            }
            .seeds(),
            512
        );
    }
    use crate::model::health::{self, Health};
    use crate::model::history::{FightDetails, FightRecord, History, RequestLink, VideoFacts};
    use crate::model::requests::{Extra, Pair, RequestKind, RequestRow};

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn at(d: u32, h: u32, m: u32) -> NaiveDateTime {
        day(d).and_hms_opt(h, m, 0).unwrap()
    }

    fn venues(range: std::ops::Range<usize>) -> Vec<String> {
        VENUES[range].iter().map(|v| s(v)).collect()
    }

    fn moods(at: &[usize]) -> Vec<String> {
        at.iter().map(|&i| s(VENUE_MOODS[i])).collect()
    }

    #[test]
    fn the_usual_run_starts_as_the_design_says() {
        let usual = UsualRun::default();
        assert_eq!(usual.trust, Trust::FindIPick);
        assert_eq!(usual.when, When::TONIGHT);
        assert_eq!(When::TONIGHT, When::Tonight { hour: 2, minute: 0 });
        assert_eq!(usual.count, 3);
        assert_eq!(usual.self_start, SelfStart::Off);
        let rules = HouseRules::default();
        assert_eq!(rules.arena, Rule::Auto);
        assert_eq!(rules.mood, Rule::Auto);
        assert_eq!(rules.theme, Rule::Auto);
        assert_eq!(rules.post, PostRule { hour: 18, every: 1 });
        let book = AutopilotBook::default();
        assert_eq!(book.usual, usual);
        assert_eq!(book.rules, rules);
        assert_eq!(book.run, None);
        assert_eq!(book.next_run, 1);
        assert_eq!(book.self_started, None);
    }

    #[test]
    fn words_are_the_designs() {
        let trust: Vec<&str> = Trust::ALL.into_iter().map(Trust::words).collect();
        assert_eq!(trust, ["Find fights, I pick", "Render the best", "Ready to post"]);
        assert_eq!(When::Now.words(), "Now");
        assert_eq!(When::Idle.words(), "When the PC is idle");
        assert_eq!(When::TONIGHT.words(), "Tonight at 2:00 AM");
        assert_eq!(When::Tonight { hour: 23, minute: 30 }.words(), "Tonight at 11:30 PM");
        let starts: Vec<&str> = SelfStart::ALL.into_iter().map(SelfStart::words).collect();
        assert_eq!(starts, ["Off", "When the PC is idle", "Every night at 1:00 AM"]);
        assert_eq!(clock_words(0, 5), "12:05 AM");
        assert_eq!(clock_words(12, 0), "12:00 PM");
    }

    #[test]
    fn the_arena_is_one_not_used_in_the_last_five() {
        assert_eq!(pick_venue(&Rule::Auto, &[]), VENUES[1]);
        assert_eq!(pick_venue(&Rule::Auto, &venues(1..6)), VENUES[6]);
        assert_eq!(pick_venue(&Rule::Auto, &venues(1..13)), VENUES[13]);
        assert_eq!(pick_venue(&Rule::Auto, &venues(1..14)), VENUES[13]);
        for recent in [venues(0..0), venues(1..6), venues(1..13), venues(0..14), venues(2..14)] {
            assert_ne!(pick_venue(&Rule::Auto, &recent), VENUES[0], "{recent:?}");
        }
        assert_eq!(pick_venue(&Rule::Fixed(s(VENUES[3])), &venues(1..6)), VENUES[3]);
        assert_eq!(pick_venue(&Rule::Fixed(s(VENUES[0])), &[]), VENUES[0]);
        assert_eq!(pick_venue(&Rule::Fixed(s("moon_base")), &venues(1..6)), VENUES[6]);
    }

    #[test]
    fn the_mood_skips_the_last_three_moods() {
        for main in ["main_event", "remaster"] {
            let pick = |rule: &Rule, at: &[usize]| pick_mood(rule, main, &moods(at));
            assert_eq!(pick(&Rule::Auto, &[0, 1, 2]), VENUE_MOODS[3]);
            assert_eq!(pick(&Rule::Auto, &[3, 0, 1, 2]), VENUE_MOODS[4]);
            assert_eq!(pick(&Rule::Auto, &[]), VENUE_MOODS[0]);
            assert_eq!(pick(&Rule::Fixed(s(VENUE_MOODS[1])), &[1]), VENUE_MOODS[1]);
            assert_eq!(pick(&Rule::Fixed(s("disco")), &[0, 1, 2]), VENUE_MOODS[3]);
        }
    }

    #[test]
    fn an_arena_gets_only_a_mood_of_its_own() {
        let five = moods(&[0, 1, 2, 3, 4]);
        assert_eq!(pick_mood(&Rule::Auto, "main_event", &five), "winter_gala");
        assert_eq!(pick_mood(&Rule::Auto, "remaster", &five), "emerald");
        assert_eq!(pick_mood(&Rule::Fixed(s("emerald")), "remaster", &five), "emerald");
        assert_eq!(pick_mood(&Rule::Fixed(s("emerald")), "main_event", &[]), "purple");
        assert_eq!(pick_mood(&Rule::Auto, "ice_rink", &[]), "purple");
    }

    #[test]
    fn the_theme_is_the_best_recommended_not_used_this_week() {
        let rec = [s("a"), s("b"), s("c")];
        let offered = [s("a"), s("b"), s("c"), s("x")];
        assert_eq!(pick_theme(&Rule::Auto, &rec, &offered, &[s("a")]), Some(s("b")));
        assert_eq!(pick_theme(&Rule::Auto, &rec, &offered, &rec), Some(s("a")));
        assert_eq!(pick_theme(&Rule::Fixed(s("x")), &rec, &offered, &[]), Some(s("x")));
        assert_eq!(pick_theme(&Rule::Fixed(s("x")), &rec, &rec, &[s("a")]), Some(s("b")));
        assert_eq!(pick_theme(&Rule::Auto, &[], &offered, &[s("a")]), Some(s("a")));
        assert_eq!(pick_theme(&Rule::Auto, &[], &[], &[]), None);
    }

    #[test]
    fn posting_days_skip_taken_days() {
        let daily = PostRule { hour: 18, every: 1 };
        let taken: BTreeSet<NaiveDate> = [day(15)].into();
        assert_eq!(post_days(&taken, at(14, 9, 0), daily, 3), [day(14), day(16), day(17)]);
        assert_eq!(
            post_days(&BTreeSet::new(), at(14, 19, 0), daily, 3),
            [day(15), day(16), day(17)]
        );
        assert_eq!(post_days(&BTreeSet::new(), at(14, 18, 0), daily, 1), [day(15)]);
        let other = PostRule { hour: 18, every: 2 };
        assert_eq!(
            post_days(&BTreeSet::new(), at(14, 9, 0), other, 3),
            [day(14), day(16), day(18)]
        );
        assert_eq!(post_days(&taken, at(14, 9, 0), daily, 0), Vec::<NaiveDate>::new());
    }

    #[test]
    fn post_words_name_the_day() {
        let today = day(14);
        assert_eq!(post_words(day(14), 18, today), "Post today, 6 PM");
        assert_eq!(post_words(day(15), 18, today), "Post tomorrow, 6 PM");
        assert_eq!(post_words(day(17), 18, today), "Post Thu 17, 6 PM");
        assert_eq!(post_words(day(13), 18, today), "Was due Sun 13");
        assert_eq!(post_words(day(15), 9, today), "Post tomorrow, 9 AM");
        assert_eq!(post_words(day(14), 12, today), "Post today, 12 PM");
        assert_eq!(post_words(day(14), 0, today), "Post today, 12 AM");
    }

    #[test]
    fn tonight_is_the_next_such_time() {
        assert_eq!(next_time(at(14, 21, 12), 2, 0), at(15, 2, 0));
        assert_eq!(next_time(at(15, 1, 30), 2, 0), at(15, 2, 0));
        assert_eq!(next_time(at(15, 2, 0), 2, 0), at(16, 2, 0));
        assert_eq!(next_time(at(15, 23, 0), 23, 30), at(15, 23, 30));
    }

    // Review Focus 1: a video held for Tonight starts only at night.
    #[test]
    fn a_tonight_hold_lets_go_only_at_night() {
        // Held for 2:00 AM on the 15th.
        let held = at(15, 2, 0);
        assert!(!night_lets_go(held, at(15, 1, 59)));
        assert!(night_lets_go(held, at(15, 2, 0)));
        assert!(night_lets_go(held, at(15, 6, 59)));
        assert!(!night_lets_go(held, at(15, 7, 0)), "7:00 AM: day has come");
        assert!(!night_lets_go(held, at(15, 12, 0)));
        assert!(!night_lets_go(held, at(16, 1, 59)));
        assert!(night_lets_go(held, at(16, 2, 0)), "the next night");
        // Held for 9:00 PM on the 15th: its night runs on past midnight.
        let held = at(15, 21, 0);
        assert!(!night_lets_go(held, at(15, 20, 59)));
        assert!(night_lets_go(held, at(15, 23, 0)));
        assert!(night_lets_go(held, at(16, 6, 59)));
        assert!(!night_lets_go(held, at(16, 7, 0)));
        assert!(night_lets_go(held, at(16, 21, 0)));
        // Not before its own night, even at that time of day.
        assert!(!night_lets_go(at(16, 21, 0), at(15, 23, 0)));
        assert_eq!(night_end(at(15, 2, 0)), at(15, 7, 0));
        assert_eq!(night_end(at(15, 21, 0)), at(16, 7, 0));
    }

    #[test]
    fn a_tonight_hold_starts_at_its_next_night() {
        let held = at(15, 2, 0);
        assert_eq!(night_start(held, at(14, 21, 0)), at(15, 2, 0));
        assert_eq!(night_start(held, at(15, 3, 0)), at(15, 3, 0), "now, in its night");
        assert_eq!(night_start(held, at(15, 10, 0)), at(16, 2, 0));
        assert_eq!(night_start(held, at(16, 1, 59)), at(16, 2, 0));
        let held = at(15, 21, 0);
        assert_eq!(night_start(held, at(16, 7, 0)), at(16, 21, 0));
        assert_eq!(night_start(held, at(16, 6, 0)), at(16, 6, 0));
    }

    // A self-start after Tonight's time in the same night holds for that time, which has come.
    #[test]
    fn a_self_start_in_the_night_holds_for_this_night() {
        assert_eq!(self_start_time(at(15, 3, 0), 2, 0), at(15, 2, 0));
        assert_eq!(self_start_time(at(15, 1, 0), 1, 0), at(15, 1, 0));
        assert_eq!(self_start_time(at(15, 1, 0), 23, 0), at(14, 23, 0));
        assert_eq!(self_start_time(at(15, 0, 30), 2, 0), at(15, 2, 0), "still to come");
        assert_eq!(
            self_start_time(at(15, 15, 0), 2, 0),
            at(16, 2, 0),
            "day: the next night"
        );
        assert_eq!(self_start_time(at(15, 7, 0), 2, 0), at(16, 2, 0));
    }

    fn row(fight: &str, kind: RequestKind, pair: Pair) -> RequestRow {
        RequestRow {
            fight: s(fight),
            kind,
            pair,
            extra: Extra::default(),
            people: 2,
            asks: Vec::new(),
            last_asked: String::new(),
            example: s("@sample_horn_fan: do this one"),
            notes: String::new(),
        }
    }

    fn fighters(a: &str, b: &str) -> Pair {
        Pair::Fighters([s(a), s(b)])
    }

    /// A history with one video, made for the request `fight`.
    fn made_for(fight: &str) -> History {
        History {
            fights: vec![FightRecord {
                id: 1,
                fighters: [s("CORNET"), s("TRUMPET")],
                seed: Some(7),
                winner: None,
                made: 1_765_700_000,
                uploaded: false,
                details: None,
                video: Some(VideoFacts {
                    game: bf_core::fightfile::Game::Boxing,
                    page: None,
                    venue: s(VENUES[1]),
                    mood: None,
                    folder: None,
                    winner_hp: None,
                    t_ko: None,
                    lead_changes: None,
                    tags: Vec::new(),
                    request: Some(RequestLink {
                        fight: s(fight),
                        handles: vec![s("@sample_cornet")],
                        people: 1,
                        comment: s("cornet vs trumpet please"),
                    }),
                    run: None,
                    post_day: None,
                }),
            }],
            next_id: 2,
        }
    }

    #[test]
    fn plan_rows_tick_the_top_fair_requests() {
        let rows = [
            row("Flute vs Tuba", RequestKind::New, fighters("FLUTE", "TUBA")),
            row("Flute vs French Horn", RequestKind::New, fighters("FLUTE", "HORN")),
            row(
                "Alto Sax vs French Horn",
                RequestKind::New,
                fighters("ALTO SAX", "HORN"),
            ),
            row(
                "French Horn vs Trombone",
                RequestKind::Rematch,
                fighters("HORN", "TROMBONE"),
            ),
            row(
                "Marimba vs Xylophone",
                RequestKind::NotInApp,
                Pair::Missing(s("Xylophone")),
            ),
            row(
                "Bari Sax vs Bass Sax",
                RequestKind::New,
                fighters("BARI SAX", "BASS SAX"),
            ),
            row("Cornet vs Trumpet", RequestKind::New, fighters("CORNET", "TRUMPET")),
            row("Boss fight", RequestKind::OtherIdea, Pair::Missing(s("Boss fight"))),
        ];
        let uneven = Health::Uneven { side: 0, share: 0.63 };
        let health_of = |r: &RequestRow| match r.fight.as_str() {
            "Flute vs French Horn" => uneven.clone(),
            "French Horn vs Trombone" => Health::CantMake {
                reason: s("No test fight ends between 49 and 53 s."),
            },
            "Marimba vs Xylophone" => Health::NotInApp { name: s("Xylophone") },
            _ => Health::Fair { left_share: 0.47 },
        };
        let plan = plan_rows(
            &rows,
            &made_for("Cornet vs Trumpet"),
            |_| Game::Boxing,
            |r, _| health_of(r),
        );
        let fights: Vec<&str> = plan.iter().map(|p| p.fight.as_str()).collect();
        assert_eq!(
            fights,
            [
                "Flute vs Tuba",
                "Flute vs French Horn",
                "Alto Sax vs French Horn",
                "French Horn vs Trombone",
                "Marimba vs Xylophone",
                "Bari Sax vs Bass Sax"
            ]
        );
        let indexes: Vec<usize> = plan.iter().map(|p| p.index).collect();
        assert_eq!(indexes, [0, 1, 2, 3, 4, 5]);
        assert_eq!(
            first_ticked(&plan, 3),
            [
                s("Flute vs Tuba"),
                s("Alto Sax vs French Horn"),
                s("Bari Sax vs Bass Sax")
            ]
        );
        assert_eq!(first_ticked(&plan, 1), [s("Flute vs Tuba")]);
        assert!(plan[1].tickable);
        assert_eq!(plan[1].why, Some(health::line(&uneven, ["Flute", "French Horn"])));
        assert_eq!(plan[1].why.as_deref(), Some("Uneven · Flute wins 63%"));
        assert_eq!(plan[1].fighters, Some([s("FLUTE"), s("HORN")]));
        assert!(!plan[3].tickable);
        assert_eq!(plan[3].why.as_deref(), Some("No test fight ends between 49 and 53 s."));
        assert!(!plan[4].tickable);
        assert_eq!(plan[4].fighters, None);
        assert_eq!(plan[4].why.as_deref(), Some("Xylophone isn't a fighter yet."));
        assert!(plan[0].tickable && plan[0].why.is_none());
    }

    #[test]
    fn unchecked_and_checking_pairs_can_be_ticked() {
        let rows = [
            row("Flute vs Tuba", RequestKind::New, fighters("FLUTE", "TUBA")),
            row("Cornet vs Trumpet", RequestKind::New, fighters("CORNET", "TRUMPET")),
        ];
        let health_of = |r: &RequestRow| {
            if r.fight.starts_with("Flute") {
                Health::Unchecked
            } else {
                Health::Checking
            }
        };
        let plan = plan_rows(&rows, &History::default(), |_| Game::Boxing, |r, _| health_of(r));
        assert!(plan.iter().all(|p| p.tickable));
        assert!(first_ticked(&plan, 3).is_empty());
    }

    fn video(id: u64, made: u64, venue: &str, mood: Option<&str>, theme: &str) -> FightRecord {
        FightRecord {
            id,
            fighters: [s("FLUTE"), s("TUBA")],
            seed: Some(id),
            winner: None,
            made,
            uploaded: false,
            details: Some(FightDetails {
                game: bf_core::fightfile::Game::Boxing,
                tempo_bpm: 120.0,
                theme: s(theme),
                handicap: vec![1.0, 1.0],
                dive: None,
            }),
            video: Some(VideoFacts {
                game: bf_core::fightfile::Game::Boxing,
                page: None,
                venue: s(venue),
                mood: mood.map(s),
                folder: None,
                winner_hp: None,
                t_ko: None,
                lead_changes: None,
                tags: Vec::new(),
                request: None,
                run: None,
                post_day: None,
            }),
        }
    }

    #[test]
    fn recent_uses_come_newest_first() {
        let main = VENUES[1];
        let mut history = History {
            fights: vec![
                video(1, 100, main, Some(VENUE_MOODS[2]), "old"),
                video(2, 300, VENUES[4], None, "jazz"),
                video(3, 200, main, Some(VENUE_MOODS[1]), "rock"),
            ],
            next_id: 4,
        };
        history.fights.push(FightRecord {
            video: None,
            ..video(4, 400, VENUES[9], None, "march")
        });
        assert_eq!(recent_venues(&history), [s(VENUES[4]), s(main), s(main)]);
        assert_eq!(recent_moods(&history), [s(VENUE_MOODS[1]), s(VENUE_MOODS[2])]);
        assert_eq!(themes_since(&history, 200), [s("march"), s("jazz"), s("rock")]);
    }

    /// A Stage Dive video is no boxing video either: boxing's house rules count none of its arenas or moods (as
    /// `a_bar_fight_video_uses_no_arena_or_mood`).
    #[test]
    fn a_stage_dive_video_uses_no_arena_or_mood() {
        let main = VENUES[1];
        let stage_dive = |id: u64, made: u64, venue: &str, mood: Option<&str>| {
            let mut f = video(id, made, venue, mood, "jazz");
            if let Some(v) = f.video.as_mut() {
                v.game = Game::StageDive;
            }
            f
        };
        let history = History {
            fights: vec![
                video(1, 100, main, Some(VENUE_MOODS[2]), "old"),
                stage_dive(2, 300, VENUES[4], None),
                stage_dive(3, 400, main, Some(VENUE_MOODS[1])),
                video(4, 200, VENUES[7], None, "rock"),
            ],
            next_id: 5,
        };
        assert_eq!(recent_venues(&history), [s(VENUES[7]), s(main)]);
        assert_eq!(recent_moods(&history), [s(VENUE_MOODS[2])]);
    }

    /// The house rules' arenas and moods are boxing's: a Bar Fight has none (its video's facts keep the draft's
    /// leftover arena and mood), so a Bar Fight video never counts as an arena or a mood used (final review C, Task 23
    /// #1).
    #[test]
    fn a_bar_fight_video_uses_no_arena_or_mood() {
        let main = VENUES[1];
        let bar_fight = |id: u64, made: u64, venue: &str, mood: Option<&str>| {
            let mut f = video(id, made, venue, mood, "jazz");
            if let Some(v) = f.video.as_mut() {
                v.game = Game::BarFight;
            }
            f
        };
        let history = History {
            fights: vec![
                video(1, 100, main, Some(VENUE_MOODS[2]), "old"),
                bar_fight(2, 300, VENUES[4], None),
                bar_fight(3, 400, main, Some(VENUE_MOODS[1])),
                video(4, 200, VENUES[7], None, "rock"),
            ],
            next_id: 5,
        };
        assert_eq!(recent_venues(&history), [s(VENUES[7]), s(main)]);
        assert_eq!(recent_moods(&history), [s(VENUE_MOODS[2])]);
    }

    fn pair(stage: Stage) -> RunPair {
        RunPair {
            fighters: [s("FLUTE"), s("TUBA")],
            request: None,
            show: PairShow {
                venue: s(VENUES[1]),
                mood: s(VENUE_MOODS[0]),
                theme: s("big_top"),
                bars: 32,
                rematch: false,
                game: Game::Boxing,
                bar: Default::default(),
                dive: None,
            },
            uneven: None,
            stage,
            handicap: None,
            one_lead_change: false,
            draft: None,
            order: Vec::new(),
            shown: 0,
            post_day: None,
            fixed: Vec::new(),
        }
    }

    fn run(stages: Vec<Stage>) -> Run {
        Run {
            id: 1,
            version: String::new(),
            trust: Trust::FindIPick,
            when: When::Now,
            hold_at: None,
            started: 0,
            pairs: stages.into_iter().map(pair).collect(),
        }
    }

    #[test]
    fn a_card_key_follows_what_the_card_shows() {
        let show = pair(Stage::Waiting).show;
        let flute_tuba = [s("FLUTE"), s("TUBA")];
        let key = card_key(&flute_tuba, &show);
        assert_eq!(key, card_key(&flute_tuba, &show.clone()));
        let other_theme = PairShow {
            theme: s("march"),
            bars: 40,
            ..show.clone()
        };
        assert_eq!(
            card_key(&flute_tuba, &other_theme),
            key,
            "the card shows no theme or tempo"
        );
        let changes = [
            PairShow {
                venue: s(VENUES[4]),
                ..show.clone()
            },
            PairShow {
                mood: s(VENUE_MOODS[2]),
                ..show.clone()
            },
            PairShow {
                rematch: true,
                ..show.clone()
            },
        ];
        for changed in changes {
            assert_ne!(card_key(&flute_tuba, &changed), key, "{changed:?}");
        }
        assert_ne!(card_key(&[s("TUBA"), s("FLUTE")], &show), key);
        let elsewhere = PairShow {
            venue: s(VENUES[4]),
            ..show.clone()
        };
        let elsewhere_red = PairShow {
            mood: s(VENUE_MOODS[1]),
            ..elsewhere.clone()
        };
        assert_eq!(
            card_key(&flute_tuba, &elsewhere),
            card_key(&flute_tuba, &elsewhere_red),
            "a mood shows in the Main Event only"
        );
    }

    #[test]
    fn the_phase_follows_the_pairs() {
        let done = Stage::Done {
            job: 3,
            folder: std::path::PathBuf::from("out"),
        };
        let cases = [
            (vec![Stage::Waiting, Stage::OnWall], Phase::Finding),
            (
                vec![Stage::Searching { fits: 3, checked: 512 }, Stage::Queued { job: 1 }],
                Phase::Finding,
            ),
            (vec![Stage::OnWall, Stage::Queued { job: 1 }], Phase::Rendering),
            (vec![Stage::Picked { seed: 4 }, Stage::Skipped], Phase::Rendering),
            (vec![Stage::OnWall, done.clone()], Phase::Ended),
            (vec![Stage::OnWall], Phase::OnYou),
            (vec![Stage::Skipped, Stage::OnWall], Phase::OnYou),
            (
                vec![Stage::NoFit { reason: s("none") }, Stage::Failed { reason: s("gone") }],
                Phase::Ended,
            ),
        ];
        for (stages, want) in cases {
            let r = run(stages.clone());
            assert_eq!(r.phase(), want, "{stages:?}");
            assert_eq!(
                r.keeps_awake(),
                matches!(want, Phase::Finding | Phase::Rendering),
                "{stages:?}"
            );
        }
        assert_eq!(run(vec![Stage::OnWall, Stage::Skipped, Stage::Waiting]).waiting(), 2);
    }
}
