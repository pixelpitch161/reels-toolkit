//! The autopilot's run in the state (UR3): the plan, Start, the run's finding one pair at a time, picks into the
//! queue, following each pair's job, the summary and the usual run starting by itself.
//!
//! - The plan's rows are the open requests (`model::autopilot::plan_rows`), read again whenever the request list,
//!   the health book or the history changes (`autopilot_tick` compares them with what it last read). Until the
//!   owner ticks or unticks a row, the ticks follow `first_ticked` with the usual run's count.
//! - Each pair of the run plan (`PlanView::pairs`) gets a `PairShow` from the house rules, earlier pairs counting as
//!   used; a rematch keeps its last arena, mood and theme (US21); a cell the owner set by hand stands for this run.
//!   While the Autopilot view is open, each pair's title card is asked for once (`Command::PlanCard`).
//! - "Make them as" (`MakeAs`, boxing until the owner says otherwise; the usual run keeps it) sets the game of every pair,
//!   and a row's own switch wins over it, for this plan (`SetGame`). A Bar Fight pair starts with the balls a side and
//!   the page that a new one starts with on the desk (`ViewModel::start_bar`: Settings', or a rematch's first video's),
//!   which its menus change for this run; it has no arena or mood, and its health, its rematch and its finding are its
//!   Bar Fight ones, on that page.
//! - A Stage Dive pair has no arena or mood either, but a kind of fight and a stage (`PairShow::dive`): Teams until the
//!   owner picks another kind (`SetMatchKind`), and any ready stage that fits until they pick one (`SetMatchStage`),
//!   rolled for each video and never the one of the Stage Dive before (`ap::any_stage`). Everybody starts on the dice,
//!   rolled from the desk's music seed, the run and the pair (`dive_roll`). Finding its fights makes it fair on its stage,
//!   or takes a stage where it is by itself (`Event::Found`'s `dive`), so its row is not checked before
//!   (`Health::MadeFair`).
//! - A pair is only planned and found in a game that has moves for both its fighters (`ViewModel::no_moves`). In any
//!   other game its row cannot be ticked (its health says who is left out), its switch does not turn, a pair typed in
//!   is not added, no card is asked for, and a pair that a saved run has there fails with the sentence.
//! - Start fixes the run: each pair's whole draft (`new_run_draft`), the hold of When, the next run id. Then the
//!   finding lane finds one pair at a time (`Command::FindFights`), and each answer moves its pair on: OnWall for
//!   Find fights, I pick; a pick of the first fight for the other two; NoFit or Failed with why. A desk balance,
//!   measurement or search pauses finding (`PauseFinding`), and the health check waits while the run finds
//!   (`health.rs`, `foreground_busy`).
//! - A pick queues the pair's draft with its seed, its facts and the run's hold, once; the pair follows its job by
//!   reading the queue (`autopilot_tick`), to Rendering, Done (with what the checks fixed) or Failed.
//! - Every change of the book is saved (`Effect::SaveAutopilot`); progress figures are not (a pair that was finding
//!   finds again when the app starts).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use bf_core::fightfile::{BarSettings, Game, VENUE_MOODS, VENUES};
use chrono::NaiveDate;

use super::{AppState, Effect};
use crate::model::autopilot::{
    self as ap, AutopilotBook, FindLimits, MakeAs, MatchChip, PairShow, Phase, PlanRow, PostRule, Rule, Run, RunPair,
    SelfStart, Stage, Trust, When,
};
use crate::model::draft::{DiveDraft, Draft, Kind, ShowChoices, Start, mood_in};
use crate::model::health::{self, Health, HealthBook};
use crate::model::history::{History, RequestLink, VideoFacts};
use crate::model::queue::{Hold, Job, JobState, Queue};
use crate::model::requests::{Pair, RequestRow};
use crate::model::shortlist::{FilterSpec, SearchState, ko_window};
use crate::model::stages::{StageBook, StageChoice};
use crate::model::story::{self, StoryView};
use crate::model::take::Frame;
use crate::model::{JobId, Notice, View, balance::BalanceStats, fit_bar};
use crate::seam::{Command, Event, FindStep};

/// What the Autopilot view draws from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutopilotView {
    /// The house rules, the usual run and the current (or last) run, as kept in `config/autopilot.toml`.
    pub book: AutopilotBook,
    /// The plan being made, until Start.
    pub plan: PlanView,
    /// The run plan's title cards, by the key they were asked with (`Command::PlanCard`).
    pub cards: BTreeMap<u64, Frame>,
    /// This PC says when it is idle (When the PC is idle can be chosen).
    pub idle_known: bool,
}

/// The plan, until Start: the request rows, what is ticked, the pairs added by hand, the dial, When and each
/// pair's show.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanView {
    pub rows: Vec<PlanRow>,
    /// The ticked rows' fights ("Flute vs Tuba").
    pub ticked: BTreeSet<String>,
    /// Pairs typed in by hand, roster names, left then right.
    pub added: Vec<[String; 2]>,
    pub trust: Trust,
    pub when: When,
    /// "Make them as": the game of every pair whose row's switch was not turned.
    pub make_as: MakeAs,
    /// Each pair's arena, mood, theme and tempo, in the run plan's order (ticked rows, then added pairs).
    pub shows: Vec<PairShow>,
    /// The run plan's columns changed by hand for this run.
    pub edited: BTreeSet<CellKind>,
    /// The house rules table is open.
    pub editing_rules: bool,
}

impl Default for PlanView {
    fn default() -> PlanView {
        PlanView {
            rows: Vec::new(),
            ticked: BTreeSet::new(),
            added: Vec::new(),
            trust: Trust::FindIPick,
            when: When::TONIGHT,
            make_as: MakeAs::Boxing,
            shows: Vec::new(),
            edited: BTreeSet::new(),
            editing_rules: false,
        }
    }
}

/// One pair of the run plan.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanPair {
    /// Roster names, left then right.
    pub fighters: [String; 2],
    /// The request's place in the request list, when the pair comes from one.
    pub request: Option<usize>,
}

impl PlanView {
    /// The run plan's pairs in its order: the ticked rows as the list orders them, then the pairs added by hand.
    /// `shows` follows this order.
    pub fn pairs(&self) -> Vec<PlanPair> {
        let ticked = self.rows.iter().filter(|r| self.ticked.contains(&r.fight));
        let from_rows = ticked.filter_map(|r| {
            r.fighters.clone().map(|fighters| PlanPair {
                fighters,
                request: Some(r.index),
            })
        });
        let added = self.added.iter().map(|f| PlanPair {
            fighters: f.clone(),
            request: None,
        });
        from_rows.chain(added).collect()
    }
}

/// One of a run plan pair's menus, with its new value.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    /// A `picture.venue` word.
    Arena(String),
    /// A mood word.
    Mood(String),
    /// A theme's id.
    Theme(String),
    /// A Bar Fight's balls a side.
    Team(u8),
    /// A Bar Fight's cover, from 0 to 1.
    Cover(f64),
}

/// Which of the run plan's columns (and house rules) a change is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CellKind {
    Arena,
    Mood,
    Theme,
}

/// What the owner does on the Autopilot view.
#[derive(Clone, Debug, PartialEq)]
pub enum AutopilotAction {
    /// Tick or untick a request row (by its fight).
    Tick {
        fight: String,
        on: bool,
    },
    /// Add a pair typed by hand (roster names).
    AddPair([String; 2]),
    /// Take out the run plan's pair at this place.
    RemovePair(usize),
    SetTrust(Trust),
    SetWhen(When),
    /// "Make them as": the game of every pair, but those whose row's switch was turned.
    MakeAs(MakeAs),
    /// Change one pair's arena, mood or theme, or a Bar Fight's team or cover, for this run.
    SetCell {
        pair: usize,
        cell: Cell,
    },
    /// Make the plan's pair `fighters` (a request row's or one added by hand) in `game`, for this plan: the row's
    /// Boxing / Bar Fight / Stage Dive switch.
    SetGame {
        fighters: [String; 2],
        game: Game,
    },
    /// A Stage Dive pair: make its video this kind of fight, for this plan.
    SetMatchKind {
        fighters: [String; 2],
        kind: Kind,
    },
    /// A Stage Dive pair: make its video on `stage`, or (`None`) on any that fits, for this plan.
    SetMatchStage {
        fighters: [String; 2],
        stage: Option<StageChoice>,
    },
    /// Keep this column's change as a house rule.
    SaveCell(CellKind),
    SetRule {
        kind: CellKind,
        rule: Rule,
    },
    SetPostRule(PostRule),
    /// Open or close the house rules table.
    EditRules(bool),
    /// "Save as my usual run": the dial, When, the number ticked and "Make them as".
    SaveUsual,
    SetSelfStart(SelfStart),
    /// The "Finding" sliders: the threads and the seeds of each find.
    SetFindLimits(FindLimits),
    Start,
    /// Stop the run: its finding ends.
    Stop,
    /// "Make it anyway": find the pair at this place again with one lead change allowed.
    Anyway(usize),
    /// Play the video of the pair at this place with the PC's own player.
    PlayVideo(usize),
    /// Show the video of the pair at this place in its folder.
    ShowVideo(usize),
    /// Clear an ended run and plan the next.
    PlanNext,
}

/// The words of a pair that Stop caught before its fights were found.
pub const STOPPED: &str = "Stopped before its fights were found.";
/// The words of a pair skipped on the wall when the app is updated.
pub const OUTDATED: &str = "Skipped, and its fights were found by an older version of the app.";
/// How long the PC must be quiet before the usual run starts by itself (When the PC is idle), in seconds.
const SELF_START_IDLE: u64 = 600;
/// The nightly start's window ends at this hour (1:00 to 6:00 AM).
const NIGHTLY_UNTIL: u32 = 6;

/// A run plan pair's cells set by hand for this run.
#[derive(Clone, Debug, Default, PartialEq)]
struct HandCells {
    venue: Option<String>,
    mood: Option<String>,
    theme: Option<String>,
    balls: Option<u8>,
    cover: Option<f64>,
}

/// A Stage Dive pair's kind of fight and stage as the owner set them for this plan, if they did.
#[derive(Clone, Debug, Default, PartialEq)]
struct HandChip {
    kind: Option<Kind>,
    stage: Option<StageChoice>,
}

/// What the plan's rows were last read from.
#[derive(Debug, PartialEq)]
struct Seen {
    rows: Vec<RequestRow>,
    make_as: MakeAs,
    games: BTreeMap<[String; 2], Game>,
    chips: BTreeMap<[String; 2], HandChip>,
    stages: StageBook,
    /// What a Bar Fight's page is made of, as its health is read on that page.
    bar: BarSettings,
    cells: BTreeMap<[String; 2], HandCells>,
    book: HealthBook,
    running: Option<[String; 2]>,
    running_game: Game,
    version: String,
    history: History,
    roster: bool,
    count: usize,
}

/// What the run keeps beside the view.
#[derive(Debug, Default)]
pub(crate) struct Lane {
    /// What the plan's rows were last read from: read again when any of it changes.
    seen: Option<Seen>,
    /// The run plan's shows are to be worked out again.
    dirty: bool,
    /// The owner ticked or unticked a row: the ticks no longer follow `first_ticked`.
    hand_ticked: bool,
    /// Cells set by hand, by the pair's fighters.
    cells: BTreeMap<[String; 2], HandCells>,
    /// The game of the pairs whose row's switch was turned away from "Make them as" (`SetGame`), by their fighters.
    games: BTreeMap<[String; 2], Game>,
    /// The Stage Dive pairs' kinds and stages set by hand, by their fighters.
    chips: BTreeMap<[String; 2], HandChip>,
    /// Each column's last value set by hand (what `SaveCell` keeps).
    last_cell: BTreeMap<CellKind, String>,
    /// The title cards asked for.
    cards_asked: BTreeSet<u64>,
    /// The run's pairs whose `Enqueue` was sent: (run, pair).
    enqueued: BTreeSet<(u64, usize)>,
    /// `PauseFinding(true)` was sent and not yet `PauseFinding(false)`.
    paused: bool,
}

/// What the dice of a Stage Dive video of the autopilot roll from: the desk's music seed and the run, mixed with the
/// pair's names (FNV-1a), so that each pair of a run has dice of its own, the same each time, and others in the next run.
fn dive_roll(music_seed: u64, run: u64, fighters: &[String; 2]) -> u32 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let words = format!("{music_seed}|{run}|{}", fighters.join("|"));
    for byte in words.bytes() {
        h = (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h >> 32) as u32
}

/// The request a draft names, as the history links it (`queue_run::video_facts`' rule).
fn link_of(d: &Draft) -> Option<RequestLink> {
    d.request.fight.clone().map(|fight| {
        let handles = d.request.handles();
        RequestLink {
            fight,
            people: d.request.count.unwrap_or(handles.len() as u32),
            handles,
            comment: d.request.comment.clone(),
        }
    })
}

/// The queue's job of a run's pick: the job whose facts carry run `run`, with `fighters` and the picked `seed`.
fn job_of_pick<'a>(queue: &'a Queue, run: u64, fighters: &[String; 2], seed: u64) -> Option<&'a Job> {
    (queue.jobs.iter()).find(|j| j.spec.seed == seed && of_run(j, run, fighters))
}

/// Whether `job` is a video of run `run`'s pair `fighters`.
fn of_run(job: &Job, run: u64, fighters: &[String; 2]) -> bool {
    job.spec.fighters.as_ref() == Some(fighters) && job.spec.facts.as_ref().and_then(|f| f.run) == Some(run)
}

/// What the render's checks fixed, in their words: the sentences of the job's check notes that say a fix was made
/// (every fix's sentence says it was made "automatically", `bf_export::fix`).
fn fixed_of(job: &Job) -> Vec<String> {
    job.steps
        .iter()
        .filter_map(|l| l.note.as_deref())
        .flat_map(|note| note.split_inclusive(". ").map(str::trim))
        .filter(|s| s.contains("automatically"))
        .map(str::to_string)
        .collect()
}

/// Why no fight fits, in words: "No fight fits: ..." with the balance's reason in `game` when it balanced
/// (`model::health::reason`), else the seeds checked.
fn no_fit_words(stats: Option<&BalanceStats>, game: Game, checked: u64, one_lead_change: bool) -> String {
    let reason = match stats {
        Some(stats) if stats.fit_rate <= 0.0 || !stats.fit_rate.is_finite() => health::reason(stats, game),
        _ => {
            let (from, to) = ko_window(game);
            format!(
                "none of {} ends between {from} and {to} s with {}.",
                crate::wording::plural(checked, "fight checked", "fights checked"),
                if one_lead_change {
                    "a lead change"
                } else {
                    "2 lead changes"
                }
            )
        }
    };
    format!("No fight fits: {reason}")
}

impl AppState {
    /// One of the Autopilot view's actions.
    pub(super) fn autopilot_action(&mut self, action: AutopilotAction, fx: &mut Vec<Effect>) {
        match action {
            AutopilotAction::Tick { fight, on } => {
                let tickable = self
                    .vm
                    .autopilot
                    .plan
                    .rows
                    .iter()
                    .any(|r| r.fight == fight && r.tickable);
                if !tickable {
                    return;
                }
                self.autopilot.hand_ticked = true;
                let ticked = &mut self.vm.autopilot.plan.ticked;
                if on {
                    ticked.insert(fight);
                } else {
                    ticked.remove(&fight);
                }
                self.autopilot.dirty = true;
            }
            AutopilotAction::AddPair(fighters) => {
                let known = |name: &str| {
                    self.vm
                        .roster
                        .as_ref()
                        .is_some_and(|r| r.fighters.iter().any(|f| f.name == name && f.available))
                };
                let swapped = [fighters[1].clone(), fighters[0].clone()];
                let planned = self
                    .vm
                    .autopilot
                    .plan
                    .pairs()
                    .iter()
                    .any(|p| p.fighters == fighters || p.fighters == swapped);
                if fighters[0] != fighters[1] && known(&fighters[0]) && known(&fighters[1]) && !planned {
                    if let Some(text) = self.vm.no_moves(&fighters, self.game_of(&fighters)) {
                        self.vm.notices.push(Notice { text });
                        return;
                    }
                    self.vm.autopilot.plan.added.push(fighters);
                    self.autopilot.dirty = true;
                }
            }
            AutopilotAction::RemovePair(i) => {
                let Some(pair) = self.vm.autopilot.plan.pairs().get(i).cloned() else {
                    return;
                };
                let plan = &mut self.vm.autopilot.plan;
                match pair.request.and_then(|r| plan.rows.iter().find(|row| row.index == r)) {
                    Some(row) => {
                        let fight = row.fight.clone();
                        plan.ticked.remove(&fight);
                        self.autopilot.hand_ticked = true;
                    }
                    None => {
                        plan.added.retain(|f| f != &pair.fighters);
                        self.autopilot.games.remove(&pair.fighters);
                        self.autopilot.chips.remove(&pair.fighters);
                    }
                }
                self.autopilot.cells.remove(&pair.fighters);
                self.autopilot.dirty = true;
            }
            AutopilotAction::SetTrust(trust) => self.vm.autopilot.plan.trust = trust,
            AutopilotAction::SetWhen(when) => {
                // A PC that cannot say when it is idle cannot wait for it.
                if when != When::Idle || self.vm.autopilot.idle_known {
                    self.vm.autopilot.plan.when = when;
                }
            }
            // (the rows are read again in their new games, `refresh_plan`)
            AutopilotAction::MakeAs(make_as) => self.vm.autopilot.plan.make_as = make_as,
            AutopilotAction::SetCell { pair, cell } => self.set_cell(pair, cell),
            AutopilotAction::SetGame { fighters, game } => self.set_pair_game(fighters, game),
            AutopilotAction::SetMatchKind { fighters, kind } => {
                if self.game_of(&fighters) == Game::StageDive {
                    self.autopilot.chips.entry(fighters).or_default().kind = Some(kind);
                    self.autopilot.dirty = true;
                }
            }
            AutopilotAction::SetMatchStage { fighters, stage } => {
                if self.game_of(&fighters) == Game::StageDive {
                    self.autopilot.chips.entry(fighters).or_default().stage = stage;
                    self.autopilot.dirty = true;
                }
            }
            AutopilotAction::SaveCell(kind) => {
                let Some(value) = self.autopilot.last_cell.get(&kind).cloned() else {
                    return;
                };
                let rules = &mut self.vm.autopilot.book.rules;
                *match kind {
                    CellKind::Arena => &mut rules.arena,
                    CellKind::Mood => &mut rules.mood,
                    CellKind::Theme => &mut rules.theme,
                } = Rule::Fixed(value);
                // the rule now gives every pair this value: the hand-set cells of the column go
                for cells in self.autopilot.cells.values_mut() {
                    match kind {
                        CellKind::Arena => cells.venue = None,
                        CellKind::Mood => cells.mood = None,
                        CellKind::Theme => cells.theme = None,
                    }
                }
                self.vm.autopilot.plan.edited.remove(&kind);
                self.autopilot.dirty = true;
                self.save_book(fx);
            }
            AutopilotAction::SetRule { kind, rule } => {
                let rules = &mut self.vm.autopilot.book.rules;
                let slot = match kind {
                    CellKind::Arena => &mut rules.arena,
                    CellKind::Mood => &mut rules.mood,
                    CellKind::Theme => &mut rules.theme,
                };
                if *slot != rule {
                    *slot = rule;
                    self.autopilot.dirty = true;
                    self.save_book(fx);
                }
            }
            AutopilotAction::SetPostRule(rule) => {
                let rule = PostRule {
                    hour: rule.hour.min(23),
                    every: rule.every.max(1),
                };
                if self.vm.autopilot.book.rules.post != rule {
                    self.vm.autopilot.book.rules.post = rule;
                    self.save_book(fx);
                }
            }
            AutopilotAction::EditRules(open) => self.vm.autopilot.plan.editing_rules = open,
            AutopilotAction::SaveUsual => {
                let plan = &self.vm.autopilot.plan;
                let count = plan.rows.iter().filter(|r| plan.ticked.contains(&r.fight)).count();
                let usual = &mut self.vm.autopilot.book.usual;
                usual.trust = plan.trust;
                usual.when = plan.when;
                usual.count = count;
                usual.make_as = plan.make_as;
                self.save_book(fx);
            }
            AutopilotAction::SetSelfStart(start) => {
                if (start != SelfStart::WhenIdle || self.vm.autopilot.idle_known)
                    && self.vm.autopilot.book.usual.self_start != start
                {
                    self.vm.autopilot.book.usual.self_start = start;
                    self.save_book(fx);
                }
            }
            AutopilotAction::SetFindLimits(limits) => {
                if self.vm.autopilot.book.find != limits {
                    self.vm.autopilot.book.find = limits;
                    self.save_book(fx);
                }
            }
            AutopilotAction::Start => self.start_run(false, fx),
            AutopilotAction::Stop => self.stop_run(fx),
            AutopilotAction::Anyway(i) => {
                let Some(pair) = self.run_pair_mut(i) else {
                    return;
                };
                if matches!(pair.stage, Stage::NoFit { .. } | Stage::Failed { .. }) && pair.draft.is_some() {
                    pair.stage = Stage::Waiting;
                    pair.one_lead_change = true;
                    self.save_book(fx);
                    self.find_next(fx);
                }
            }
            AutopilotAction::PlayVideo(i) => {
                if let Some(path) = self.video_of(i) {
                    fx.push(Effect::Send(Command::OpenFile { path }));
                }
            }
            AutopilotAction::ShowVideo(i) => {
                if let Some(path) = self.video_of(i) {
                    fx.push(Effect::Send(Command::RevealFile { path }));
                }
            }
            AutopilotAction::PlanNext => {
                if self
                    .vm
                    .autopilot
                    .book
                    .run
                    .as_ref()
                    .is_some_and(|r| r.phase() == Phase::Ended)
                {
                    self.vm.autopilot.book.run = None;
                    self.autopilot.hand_ticked = false;
                    self.autopilot.cells.clear();
                    self.autopilot.games.clear();
                    self.autopilot.chips.clear();
                    self.autopilot.last_cell.clear();
                    let plan = &mut self.vm.autopilot.plan;
                    plan.added.clear();
                    plan.edited.clear();
                    // the ticks follow the usual run again ("Make them as" stays as it is)
                    self.autopilot.seen = None;
                    self.save_book(fx);
                }
            }
        }
    }

    /// `SetCell`: one pair's arena, mood or theme for this run (a value this version knows and, for a theme, one
    /// the pair may be set in), or a Bar Fight's balls a side or cover (kept in range).
    fn set_cell(&mut self, pair: usize, cell: Cell) {
        let Some(p) = self.vm.autopilot.plan.pairs().get(pair).cloned() else {
            return;
        };
        let bar_fight = self.game_of(&p.fighters) == Game::BarFight;
        let (kind, value) = match cell {
            Cell::Arena(v) => (CellKind::Arena, v),
            Cell::Mood(v) => (CellKind::Mood, v),
            Cell::Theme(v) => (CellKind::Theme, v),
            Cell::Team(_) | Cell::Cover(_) => {
                if bar_fight {
                    let now = self.plan_bar(&p.fighters);
                    let cells = self.autopilot.cells.entry(p.fighters).or_default();
                    match cell {
                        Cell::Team(balls) => cells.balls = Some(fit_bar(BarSettings { balls, ..now }).balls),
                        Cell::Cover(cover) => cells.cover = Some(fit_bar(BarSettings { cover, ..now }).cover),
                        _ => {}
                    }
                    self.autopilot.dirty = true;
                }
                return;
            }
        };
        let known = match kind {
            CellKind::Arena => VENUES.contains(&value.as_str()),
            CellKind::Mood => VENUE_MOODS.contains(&value.as_str()),
            CellKind::Theme => self
                .vm
                .roster
                .as_ref()
                .is_some_and(|r| r.themes_for(&p.fighters).iter().any(|t| t.name == value)),
        };
        // a Bar Fight and a Stage Dive have no arena or mood
        if !known || (kind != CellKind::Theme && self.game_of(&p.fighters) != Game::Boxing) {
            return;
        }
        let cells = self.autopilot.cells.entry(p.fighters).or_default();
        match kind {
            CellKind::Arena => cells.venue = Some(value.clone()),
            CellKind::Mood => cells.mood = Some(value.clone()),
            CellKind::Theme => cells.theme = Some(value.clone()),
        }
        self.autopilot.last_cell.insert(kind, value);
        self.vm.autopilot.plan.edited.insert(kind);
        self.autopilot.dirty = true;
    }

    /// The game the plan's pair `fighters` is made in: its row's own switch, else "Make them as".
    pub(crate) fn game_of(&self, fighters: &[String; 2]) -> Game {
        let own = self.autopilot.games.get(fighters).copied();
        own.unwrap_or_else(|| self.made_as(self.vm.autopilot.plan.make_as, fighters))
    }

    /// The game `make_as` gives the pair `fighters`. A pair added by hand, which has no health line to say so, stays in
    /// boxing when the other game has no moves for it.
    fn made_as(&self, make_as: MakeAs, fighters: &[String; 2]) -> Game {
        let row = (self.vm.requests.rows.iter()).find(|r| matches!(&r.pair, Pair::Fighters(pair) if pair == fighters));
        let game = make_as.game(row.map(RequestRow::asked_game));
        if row.is_none() && self.vm.no_moves(fighters, game).is_some() {
            return Game::Boxing;
        }
        game
    }

    /// The balls a side and the page the plan's pair `fighters` has as a Bar Fight: what a new one starts with
    /// (`ViewModel::start_bar`), and the menus the owner changed for this run.
    pub(crate) fn plan_bar(&self, fighters: &[String; 2]) -> BarSettings {
        let start = self.vm.start_bar(fighters);
        self.autopilot.cells.get(fighters).map_or(start, |cells| BarSettings {
            balls: cells.balls.unwrap_or(start.balls),
            cover: cells.cover.unwrap_or(start.cover),
            ..start
        })
    }

    /// The pairs the plan makes as Bar Fights, in its order (its request rows, then the pairs added by hand), then those
    /// that the usual run will, when it starts by itself; each once: the health lane checks them in Bar Fight first
    /// (`health.rs`).
    pub(crate) fn bar_fight_pairs(&self) -> Vec<[String; 2]> {
        let (plan, usual) = (&self.vm.autopilot.plan, &self.vm.autopilot.book.usual);
        let rows = || plan.rows.iter().filter_map(|r| r.fighters.as_ref());
        let now = rows().chain(&plan.added).filter(|f| self.game_of(f) == Game::BarFight);
        let by_itself = usual.self_start != SelfStart::Off;
        let later = rows().filter(|f| by_itself && self.made_as(usual.make_as, f) == Game::BarFight);
        let mut pairs: Vec<[String; 2]> = Vec::new();
        for fighters in now.chain(later) {
            if !pairs.contains(fighters) {
                pairs.push(fighters.clone());
            }
        }
        pairs
    }

    /// The kind of fight and the stage of the plan's Stage Dive pair `fighters`, as the owner set them; else Teams, on any
    /// stage that fits but the one called `last`.
    fn chip_of(&self, fighters: &[String; 2], last: Option<&str>) -> MatchChip {
        let hand = self.autopilot.chips.get(fighters).cloned().unwrap_or_default();
        let kind = hand.kind.unwrap_or(MatchChip::default().kind);
        let run = self.vm.autopilot.book.next_run;
        let roll = dive_roll(self.vm.draft.music_seed, run, fighters);
        // (one of the user's own stages as it is now, or as it was when it is gone)
        let stage = hand.stage.map(|stage| match stage {
            StageChoice::Own(own) => StageChoice::Own(self.vm.stages.get(&own.name).cloned().unwrap_or(own)),
            stage => stage,
        });
        MatchChip {
            kind,
            any: stage.is_none(),
            stage: stage.unwrap_or_else(|| ap::any_stage(kind, last, roll)),
            roll,
        }
    }

    /// A plan row's health in `game`: a Stage Dive is made fair when its fights are found, or can't be made when Stage
    /// A plan row's health in `game` (a Bar Fight's on the page the plan has for the pair, `plan_bar`): a Stage Dive is made
    /// fair when its fights are found, or can't be made when Stage Dive has no moves for someone.
    fn row_health(&self, row: &RequestRow, game: Game) -> Health {
        match (&row.pair, game) {
            (Pair::Fighters(pair), Game::StageDive) => match self.vm.left_out(pair, game) {
                Some(reason) => Health::CantMake { reason },
                None => Health::MadeFair,
            },
            (Pair::Fighters(pair), _) => self.vm.health_on(row, game, self.plan_bar(pair)),
            (Pair::Missing(_), _) => self.vm.health_in(row, game),
        }
    }

    /// `SetGame`: the plan's pair `fighters` is made in `game` for this plan, whatever "Make them as" says, its rows read
    /// again in that game. A row set to Bar Fight or Stage Dive is ticked (`refresh_plan` unticks it again when it can't
    /// be made there either). A game without moves for the pair is refused in words, and the pair stays as it is.
    fn set_pair_game(&mut self, fighters: [String; 2], game: Game) {
        let plan = &self.vm.autopilot.plan;
        let fights: Vec<String> = (plan.rows.iter())
            .filter(|r| r.fighters.as_ref() == Some(&fighters))
            .map(|r| r.fight.clone())
            .collect();
        if (fights.is_empty() && !plan.added.contains(&fighters)) || self.game_of(&fighters) == game {
            return;
        }
        if let Some(text) = self.vm.no_moves(&fighters, game) {
            self.vm.notices.push(Notice { text });
            return;
        }
        // (a switch turned to what "Make them as" gives follows it again)
        if self.made_as(self.vm.autopilot.plan.make_as, &fighters) == game {
            self.autopilot.games.remove(&fighters);
        } else {
            self.autopilot.games.insert(fighters, game);
        }
        if game != Game::Boxing && !fights.is_empty() {
            self.autopilot.hand_ticked = true;
            self.vm.autopilot.plan.ticked.extend(fights);
        }
        self.autopilot.seen = None;
        self.autopilot.dirty = true;
    }

    /// The finding lane's answers (`FindProgress`, `Found`, `FindFailed`, `FindStopped`) and the run plan's title
    /// cards (`PlanCard`).
    pub(super) fn autopilot_event(&mut self, event: Event, fx: &mut Vec<Effect>) {
        match event {
            Event::PlanCard {
                key,
                frame: Some(frame),
            } => {
                self.vm.autopilot.cards.insert(key, frame);
            }
            Event::FindProgress {
                run,
                pair,
                step,
                done,
                total,
            } => {
                let Some(p) = self.finding_pair(run, pair) else {
                    return;
                };
                p.stage = match step {
                    FindStep::Balance => Stage::Balancing {
                        done: u32::try_from(done).unwrap_or(u32::MAX),
                        total: u32::try_from(total).unwrap_or(u32::MAX),
                    },
                    FindStep::Search => Stage::Searching {
                        fits: u32::try_from(done).unwrap_or(u32::MAX),
                        checked: total,
                    },
                };
            }
            Event::Found {
                run,
                pair,
                handicap,
                stats,
                fits,
                checked,
                captions,
                dive,
            } => {
                let picks = self.vm.autopilot.book.run.as_ref().is_some_and(|r| r.trust.picks());
                let Some(p) = self.finding_pair(run, pair) else {
                    return;
                };
                p.handicap = Some(handicap);
                if let Some(d) = p.draft.as_mut() {
                    d.handicap = handicap;
                    d.captions = captions;
                    // a Stage Dive with its dials, on another stage where its own did not do
                    if let Some(dive) = dive {
                        d.dive = *dive;
                    }
                }
                if fits.is_empty() {
                    p.stage = Stage::NoFit {
                        reason: no_fit_words(stats.as_ref(), p.show.game, checked, p.one_lead_change),
                    };
                } else {
                    p.order = story::different_order(&fits);
                    p.shown = 0;
                    if !picks {
                        p.stage = Stage::OnWall;
                    }
                }
                if picks && let Some(best) = fits.first() {
                    // Render the best and Ready to post: the first fight of the ranked list
                    self.autopilot_pick(pair, best.clone(), fx);
                } else {
                    self.save_book(fx);
                }
                self.find_next(fx);
            }
            Event::FindFailed { run, pair, text } => {
                let Some(p) = self.finding_pair(run, pair) else {
                    return;
                };
                p.stage = Stage::Failed { reason: text };
                self.save_book(fx);
                self.find_next(fx);
            }
            Event::FindStopped { run, pair } => {
                // Stopped by anything but Stop (which already failed it): it is found again.
                let Some(p) = self.finding_pair(run, pair) else {
                    return;
                };
                p.stage = Stage::Waiting;
                self.find_next(fx);
            }
            _ => {}
        }
    }

    /// The run's pair `pair` while it is being found, when `run` is the current run.
    fn finding_pair(&mut self, run: u64, pair: usize) -> Option<&mut RunPair> {
        let r = self.vm.autopilot.book.run.as_mut().filter(|r| r.id == run)?;
        r.pairs
            .get_mut(pair)
            .filter(|p| matches!(p.stage, Stage::Balancing { .. } | Stage::Searching { .. }))
    }

    /// The current run's pair at `i` (the wall uses it too).
    pub(super) fn run_pair_mut(&mut self, i: usize) -> Option<&mut RunPair> {
        self.vm.autopilot.book.run.as_mut()?.pairs.get_mut(i)
    }

    /// The Autopilot view was opened: the run plan's title cards not asked for yet are asked for.
    pub(super) fn autopilot_opened(&mut self, fx: &mut Vec<Effect>) {
        self.refresh_plan();
        self.ask_cards(fx);
    }

    /// After every action and event, once a frame, from `poll_upkeep`: the plan's rows, pausing the finding for
    /// desk work, the usual run starting by itself.
    pub(crate) fn autopilot_tick(&mut self, fx: &mut Vec<Effect>) {
        self.refresh_plan();
        if self.vm.view == View::Autopilot {
            self.ask_cards(fx);
        }
        self.follow_jobs(fx);
        self.self_start(fx);
        self.find_next(fx);
        self.pause_for_desk(fx);
    }

    /// Keeps the autopilot's book (`config/autopilot.toml`); the wall's picks, skips and M keep it too.
    pub(super) fn save_book(&self, fx: &mut Vec<Effect>) {
        fx.push(Effect::SaveAutopilot(self.vm.autopilot.book.clone()));
    }

    /// The plan's rows, read again when what they come from changed; the ticks (following `first_ticked` until
    /// the owner ticks); then the run plan's shows, when anything they come from changed.
    fn refresh_plan(&mut self) {
        let seen = Seen {
            rows: self.vm.requests.rows.clone(),
            make_as: self.vm.autopilot.plan.make_as,
            games: self.autopilot.games.clone(),
            chips: self.autopilot.chips.clone(),
            stages: self.vm.stages.clone(),
            bar: self.vm.settings.bar,
            cells: self.autopilot.cells.clone(),
            book: self.vm.health.book.clone(),
            running: self.vm.health.running.clone(),
            running_game: self.vm.health.running_game,
            version: self.vm.health.version.clone(),
            history: self.vm.history.clone(),
            roster: self.vm.roster.is_some(),
            count: self.vm.autopilot.book.usual.count,
        };
        if self.autopilot.seen.as_ref() != Some(&seen) {
            let rows = ap::plan_rows(
                &seen.rows,
                &seen.history,
                |fighters| self.game_of(fighters),
                |row, game| self.row_health(row, game),
            );
            let plan = &mut self.vm.autopilot.plan;
            if self.autopilot.hand_ticked {
                plan.ticked
                    .retain(|fight| rows.iter().any(|r| &r.fight == fight && r.tickable));
            } else {
                plan.ticked = ap::first_ticked(&rows, seen.count).into_iter().collect();
            }
            plan.rows = rows;
            self.autopilot.seen = Some(seen);
            self.autopilot.dirty = true;
        }
        if self.autopilot.dirty {
            self.autopilot.dirty = false;
            self.vm.autopilot.plan.shows = self.plan_shows();
        }
    }

    /// Each run plan pair's show, in `pairs()` order: the house rules with the earlier pairs counting as used, a
    /// rematch's own look (a rematch is the same pair in the same game, and for a Stage Dive the same kind), and the
    /// cells set by hand. A Bar Fight and a Stage Dive have no arena or mood: they keep the starting draft's, and do
    /// not count as using them. A Stage Dive's show holds its kind of fight and its stage (`chip_of`).
    fn plan_shows(&self) -> Vec<PairShow> {
        let Some(roster) = self.vm.roster.as_ref() else {
            return Vec::new();
        };
        let history = &self.vm.history;
        let rules = &self.vm.autopilot.book.rules;
        let mut venues = ap::recent_venues(history);
        let mut moods = ap::recent_moods(history);
        let week_ago = self.clock.now().saturating_sub(7 * 86_400);
        let mut themes = ap::themes_since(history, week_ago);
        let mut last_stage = ap::last_stage(history);
        let mut shows = Vec::new();
        for pair in self.vm.autopilot.plan.pairs() {
            let fighters = &pair.fighters;
            let game = self.game_of(fighters);
            let d = self.request_draft(fighters, game);
            let dive = (game == Game::StageDive).then(|| self.chip_of(fighters, last_stage.as_deref()));
            if let Some(chip) = &dive {
                last_stage = Some(chip.stage.name().to_string());
            }
            let rematch = history.has_uploaded(fighters, game, dive.as_ref().map(|chip| chip.kind));
            let no_arena = game != Game::Boxing;
            let names = |ts: Vec<&crate::model::roster::ThemeEntry>| -> Vec<String> {
                ts.into_iter().map(|t| t.name.clone()).collect()
            };
            let picked_theme = || {
                ap::pick_theme(
                    &rules.theme,
                    &names(roster.recommended(fighters)),
                    &names(roster.themes_for(fighters)),
                    &themes,
                )
                .unwrap_or_else(|| d.theme.clone())
            };
            let (mut venue, mut mood, mut theme) = match (rematch, game) {
                (true, _) => (d.venue.clone(), d.venue_mood.clone(), d.theme.clone()),
                (false, Game::BarFight | Game::StageDive) => (d.venue.clone(), d.venue_mood.clone(), picked_theme()),
                (false, Game::Boxing) => {
                    // the mood is one of the arena the pair is really shown in, chosen by hand or by the rule
                    let hand = self.autopilot.cells.get(fighters).and_then(|c| c.venue.clone());
                    let venue = hand.unwrap_or_else(|| ap::pick_venue(&rules.arena, &venues));
                    let mood = ap::pick_mood(&rules.mood, &venue, &moods);
                    (venue, mood, picked_theme())
                }
            };
            if let Some(cells) = self.autopilot.cells.get(fighters) {
                if !no_arena {
                    venue = cells.venue.clone().unwrap_or(venue);
                    mood = cells.mood.clone().unwrap_or(mood);
                }
                theme = cells.theme.clone().unwrap_or(theme);
            }
            let range = roster
                .themes
                .iter()
                .find(|t| t.name == theme)
                .map_or((d.bars, d.bars), |t| (t.bars.0.min(t.bars.1), t.bars.0.max(t.bars.1)));
            let bars = match roster.recommended_bpm(fighters, &theme) {
                Some(bpm) => crate::model::draft::nearest_bars(&d, range, bpm),
                None => d.bars.clamp(range.0, range.1),
            };
            if !no_arena {
                venues.insert(0, venue.clone());
                if let Some(own) = mood_in(&venue, &mood) {
                    moods.insert(0, own.clone());
                    mood = own;
                }
            }
            themes.insert(0, theme.clone());
            shows.push(PairShow {
                venue,
                mood,
                theme,
                bars,
                rematch,
                game,
                dive,
                bar: if game == Game::BarFight {
                    self.plan_bar(fighters)
                } else {
                    BarSettings::DEFAULT
                },
            });
        }
        shows
    }

    /// Asks for the title card of each pair of the run plan (and of the run) whose card is neither here nor asked. A pair
    /// its game has no moves for has none.
    fn ask_cards(&mut self, fx: &mut Vec<Effect>) {
        let mut wanted: Vec<(u64, Draft, bool)> = Vec::new();
        if let Some(run) = &self.vm.autopilot.book.run {
            for p in &run.pairs {
                if let Some(d) = &p.draft {
                    wanted.push((ap::card_key(&p.fighters, &p.show), d.clone(), p.show.rematch));
                }
            }
        }
        let plan = &self.vm.autopilot.plan;
        for (pair, show) in plan.pairs().iter().zip(&plan.shows) {
            let key = ap::card_key(&pair.fighters, show);
            if self.autopilot.cards_asked.contains(&key) || self.vm.autopilot.cards.contains_key(&key) {
                continue;
            }
            let row = pair.request.and_then(|i| self.vm.requests.rows.get(i));
            wanted.push((key, self.new_run_draft(&pair.fighters, row, show), show.rematch));
        }
        for (key, draft, rematch) in wanted {
            if self.autopilot.cards_asked.contains(&key)
                || self.vm.autopilot.cards.contains_key(&key)
                || self.vm.no_moves(&draft.everyone_in(draft.game), draft.game).is_some()
            {
                continue;
            }
            self.autopilot.cards_asked.insert(key);
            let show = draft.show.unwrap_or_else(|| ShowChoices::of(&self.vm.settings));
            let intro = self.intro_plan(show.intro, &draft.everyone_in(draft.game), None);
            fx.push(Effect::Send(Command::PlanCard {
                key,
                rematch: rematch && show.rematch_text,
                intro,
                draft,
            }));
        }
    }

    /// Start: the run plan becomes the run (each pair's whole fight fixed now), it is saved, and its first pair is
    /// found. Nothing starts while another run has not ended, or with no pair.
    ///
    /// Tonight is the next such time; for a run that started by itself (`by_itself`) in a night whose Tonight time
    /// has already come, it is that time (`ap::self_start_time`), so its videos render once picked.
    fn start_run(&mut self, by_itself: bool, fx: &mut Vec<Effect>) {
        if self
            .vm
            .autopilot
            .book
            .run
            .as_ref()
            .is_some_and(|r| r.phase() != Phase::Ended)
            || self.vm.roster.is_none()
        {
            return;
        }
        self.refresh_plan();
        let plan = self.vm.autopilot.plan.clone();
        let mut pairs = Vec::new();
        for (pair, show) in plan.pairs().into_iter().zip(plan.shows.iter()) {
            let row = pair.request.and_then(|i| self.vm.requests.rows.get(i));
            let mut draft = self.new_run_draft(&pair.fighters, row, show);
            // a Stage Dive has no handicap
            if draft.game != Game::StageDive
                && let Some((handicap, _)) = self.checked_start(&pair.fighters, &draft)
            {
                draft.handicap = handicap;
            }
            let uneven = pair
                .request
                .and_then(|i| plan.rows.iter().find(|r| r.index == i))
                .and_then(|r| match r.health {
                    Health::Uneven { side, share } => Some((side, share)),
                    _ => None,
                });
            pairs.push(RunPair {
                fighters: pair.fighters.clone(),
                request: link_of(&draft),
                show: show.clone(),
                uneven,
                stage: Stage::Waiting,
                handicap: None,
                one_lead_change: false,
                draft: Some(draft),
                order: Vec::new(),
                shown: 0,
                post_day: None,
                fixed: Vec::new(),
            });
        }
        if pairs.is_empty() {
            return;
        }
        let now = self.clock.now();
        let hold_at = match plan.when {
            When::Tonight { hour, minute } if by_itself => {
                Some(ap::utc_of(ap::self_start_time(ap::local_of(now), hour, minute)))
            }
            When::Tonight { hour, minute } => Some(ap::utc_of(ap::next_time(ap::local_of(now), hour, minute))),
            When::Now | When::Idle => None,
        };
        let book = &mut self.vm.autopilot.book;
        book.run = Some(Run {
            id: book.next_run,
            version: crate::version::VERSION.to_string(),
            trust: plan.trust,
            when: plan.when,
            hold_at,
            started: now,
            pairs,
        });
        book.next_run += 1;
        self.autopilot.enqueued.clear();
        self.save_book(fx);
        self.find_next(fx);
    }

    /// Stop: the finding ends, and the pairs not found yet fail with `STOPPED`.
    fn stop_run(&mut self, fx: &mut Vec<Effect>) {
        let finding = self.finding();
        let Some(run) = self.vm.autopilot.book.run.as_mut() else {
            return;
        };
        let mut changed = false;
        for p in &mut run.pairs {
            if matches!(
                p.stage,
                Stage::Waiting | Stage::Balancing { .. } | Stage::Searching { .. }
            ) {
                p.stage = Stage::Failed {
                    reason: STOPPED.to_string(),
                };
                changed = true;
            }
        }
        if finding {
            fx.push(Effect::Send(Command::StopFinding));
        }
        if changed {
            self.save_book(fx);
        }
    }

    /// When no pair is being found: the first pair waiting is found (`FindFights`), with no balance when this
    /// version's health check gave numbers fed the same way or the pair is made anyway. A pair whose fighter the
    /// roster lost, whose request left the list, or whose game has no moves for it, fails with why and the next is
    /// taken.
    fn find_next(&mut self, fx: &mut Vec<Effect>) {
        if self.finding() || self.vm.roster.is_none() || super::upkeep::closing(&self.vm) {
            return;
        }
        loop {
            let Some(run) = self.vm.autopilot.book.run.as_ref() else {
                return;
            };
            let Some(i) = run.pairs.iter().position(|p| p.stage == Stage::Waiting) else {
                return;
            };
            let id = run.id;
            let p = &run.pairs[i];
            let roster = self.vm.roster.as_ref().expect("checked above");
            let lost = p
                .fighters
                .iter()
                .find(|name| !roster.fighters.iter().any(|f| &f.name == *name && f.available));
            let rows = &self.vm.requests.rows;
            let left = p
                .request
                .as_ref()
                .is_some_and(|link| !rows.is_empty() && !rows.iter().any(|r| r.fight == link.fight));
            let failed = match (&p.draft, lost) {
                (None, _) => Some("Its fight was not kept.".to_string()),
                (_, Some(name)) => Some(format!(
                    "{} is no longer a fighter in the app.",
                    crate::wording::display_name(name)
                )),
                _ if left => Some("Its request left the request list.".to_string()),
                (Some(draft), None) => self.vm.no_moves(&draft.everyone_in(draft.game), draft.game),
            };
            if let Some(reason) = failed {
                if let Some(p) = self.run_pair_mut(i) {
                    p.stage = Stage::Failed { reason };
                }
                self.save_book(fx);
                continue;
            }
            let draft = p.draft.clone().expect("checked above");
            let one = p.one_lead_change;
            // a Stage Dive's balance sets its dials: always taken
            let numbers = draft.game != Game::StageDive
                && self
                    .checked_start(&p.fighters, &draft)
                    .is_some_and(|(_, stats)| stats.is_some());
            let balance = !one && !numbers;
            let filters = FilterSpec {
                min_lead_changes: if one { 1 } else { FilterSpec::default().min_lead_changes },
                ..FilterSpec::default()
            };
            if let Some(p) = self.run_pair_mut(i) {
                p.stage = if balance {
                    Stage::Balancing { done: 0, total: 0 }
                } else {
                    Stage::Searching { fits: 0, checked: 0 }
                };
            }
            let limits = self.vm.autopilot.book.find;
            fx.push(Effect::Send(Command::FindFights {
                run: id,
                pair: i,
                draft,
                balance,
                filters,
                threads: limits.threads_for(self.vm.settings.workers, self.vm.cores),
                seeds: limits.seeds(),
            }));
            // a find started while the desk works waits for it too
            if self.autopilot.paused {
                fx.push(Effect::Send(Command::PauseFinding(true)));
            }
            self.save_book(fx);
            return;
        }
    }

    /// Whether the desk's own work runs that finding gives way to: a balance, a measurement or a search.
    fn desk_busy(&self) -> bool {
        self.vm.balance.running.is_some()
            || self.vm.balance.measuring
            || self.vm.shortlist.state == SearchState::Searching
    }

    /// `PauseFinding(true)` once when desk work starts while the run finds, `PauseFinding(false)` once it ends.
    fn pause_for_desk(&mut self, fx: &mut Vec<Effect>) {
        let busy = self.desk_busy();
        if busy && self.finding() && !self.autopilot.paused {
            self.autopilot.paused = true;
            fx.push(Effect::Send(Command::PauseFinding(true)));
        } else if !busy && self.autopilot.paused {
            self.autopilot.paused = false;
            fx.push(Effect::Send(Command::PauseFinding(false)));
        }
    }

    /// Each picked, queued or rendering pair follows its job in the queue: the job whose facts carry this run, with
    /// the pair's fighters and the picked seed. A job taken out of the queue fails the pair. A failed pair whose video
    /// is queued again ("Queue again") follows it again.
    fn follow_jobs(&mut self, fx: &mut Vec<Effect>) {
        let Some(run) = self.vm.autopilot.book.run.as_ref() else {
            return;
        };
        let id = run.id;
        let queue = &self.vm.queue;
        // the jobs pairs follow already: a run may have the same two fighters twice
        let mut followed: BTreeSet<JobId> = (run.pairs.iter())
            .filter_map(|p| match p.stage {
                Stage::Queued { job } | Stage::Rendering { job } | Stage::Done { job, .. } => Some(job),
                _ => None,
            })
            .collect();
        let mut moves = Vec::new();
        for (i, p) in run.pairs.iter().enumerate() {
            let job = match p.stage {
                Stage::Picked { seed } => job_of_pick(queue, id, &p.fighters, seed),
                Stage::Queued { job } | Stage::Rendering { job } => match queue.job(job) {
                    Some(j) => Some(j),
                    None => {
                        moves.push((
                            i,
                            Stage::Failed {
                                reason: "Its video was taken out of the queue.".to_string(),
                            },
                            Vec::new(),
                        ));
                        continue;
                    }
                },
                Stage::Failed { .. } => queue.jobs.iter().find(|j| {
                    !matches!(j.state, JobState::Failed { .. } | JobState::Cancelled)
                        && of_run(j, id, &p.fighters)
                        && followed.insert(j.id)
                }),
                _ => continue,
            };
            let Some(job) = job else {
                continue;
            };
            let (stage, fixed) = match &job.state {
                JobState::Waiting => (Stage::Queued { job: job.id }, Vec::new()),
                JobState::Rendering { .. } => (Stage::Rendering { job: job.id }, Vec::new()),
                JobState::Done { folder, .. } => (
                    Stage::Done {
                        job: job.id,
                        folder: folder.clone(),
                    },
                    fixed_of(job),
                ),
                JobState::Failed { headline, .. } => (
                    Stage::Failed {
                        reason: headline.clone(),
                    },
                    Vec::new(),
                ),
                JobState::Cancelled => (
                    Stage::Failed {
                        reason: "Its video was cancelled.".to_string(),
                    },
                    Vec::new(),
                ),
            };
            if stage != p.stage {
                moves.push((i, stage, fixed));
            }
        }
        if moves.is_empty() {
            return;
        }
        for (i, stage, fixed) in moves {
            if let Some(p) = self.run_pair_mut(i) {
                p.stage = stage;
                p.fixed = fixed;
            }
        }
        self.save_book(fx);
    }

    /// The usual run starts by itself, at most once a day: with no run going, Start by itself on, and the PC idle
    /// for 10 minutes (When the PC is idle) or the local time between 1:00 and 6:00 AM (Every night). It ticks the
    /// plan's first rows with the usual count, makes them as the usual run does and runs with the usual dial and When;
    /// nothing to tick still marks the day.
    fn self_start(&mut self, fx: &mut Vec<Effect>) {
        let book = &self.vm.autopilot.book;
        let usual = book.usual.clone();
        if usual.self_start == SelfStart::Off
            || book.run.as_ref().is_some_and(|r| !r.makes_way())
            || self.vm.roster.is_none()
            || self.vm.requests.fetched.is_none()
        {
            return;
        }
        let now = ap::local_of(self.clock.now());
        let today: NaiveDate = now.date();
        if book.self_started == Some(today) {
            return;
        }
        let due = match usual.self_start {
            SelfStart::Off => false,
            SelfStart::WhenIdle => self.idle_seconds().is_some_and(|s| s >= SELF_START_IDLE),
            SelfStart::Nightly => {
                let (h, m) = SelfStart::NIGHTLY;
                let from = chrono::NaiveTime::from_hms_opt(u32::from(h), u32::from(m), 0).unwrap_or_default();
                let until = chrono::NaiveTime::from_hms_opt(NIGHTLY_UNTIL, 0, 0).unwrap_or_default();
                now.time() >= from && now.time() < until
            }
        };
        if !due {
            return;
        }
        self.vm.autopilot.book.self_started = Some(today);
        // the plan as the usual run makes it
        self.autopilot.hand_ticked = false;
        self.autopilot.cells.clear();
        self.autopilot.games.clear();
        self.autopilot.chips.clear();
        self.autopilot.seen = None;
        let plan = &mut self.vm.autopilot.plan;
        plan.added.clear();
        plan.edited.clear();
        plan.make_as = usual.make_as;
        plan.trust = usual.trust;
        plan.when = if usual.when == When::Idle && !self.vm.autopilot.idle_known {
            When::Now
        } else {
            usual.when
        };
        self.refresh_plan();
        let started = self.vm.autopilot.book.next_run;
        self.start_run(true, fx);
        if self.vm.autopilot.book.next_run == started {
            self.save_book(fx);
        }
    }

    /// The video file of the run's pair `i`, once it is done: the library's entry for its folder, else the folder's
    /// own name with ".mp4" in it.
    fn video_of(&self, i: usize) -> Option<PathBuf> {
        let p = self.vm.autopilot.book.run.as_ref()?.pairs.get(i)?;
        let Stage::Done { folder, .. } = &p.stage else {
            return None;
        };
        match self.vm.library.entries.iter().find(|e| &e.folder == folder) {
            Some(entry) => Some(super::post::video_file(entry)),
            None => {
                let name = folder.file_name()?.to_string_lossy().into_owned();
                Some(folder.join(format!("{name}.mp4")))
            }
        }
    }

    /// The fight `story` was picked for pair `pair` of the run (on the wall, or by the run itself): the pair is
    /// Picked and its video queued, once, with the run's hold, its facts and (Ready to post) its posting day. A pair
    /// already queued, rendering, done, without a fit or failed is left alone.
    pub(crate) fn autopilot_pick(&mut self, pair: usize, story: StoryView, fx: &mut Vec<Effect>) {
        let Some(run) = self.vm.autopilot.book.run.as_ref() else {
            return;
        };
        let (id, trust, when, hold_at) = (run.id, run.trust, run.when, run.hold_at);
        let Some(p) = run.pairs.get(pair) else {
            return;
        };
        let open = matches!(
            p.stage,
            Stage::OnWall | Stage::Skipped | Stage::Balancing { .. } | Stage::Searching { .. } | Stage::Picked { .. }
        );
        let Some(draft) = p.draft.clone().filter(|_| open) else {
            return;
        };
        if self.autopilot.enqueued.contains(&(id, pair)) {
            return;
        }
        let post_day = (trust == Trust::ReadyToPost)
            .then(|| self.next_post_day(pair))
            .flatten();
        let Some(p) = self.run_pair_mut(pair) else {
            return;
        };
        p.stage = Stage::Picked { seed: story.seed };
        if post_day.is_some() {
            p.post_day = post_day;
        }
        let post_day = p.post_day;
        let request = p.request.clone();
        let draft = Draft {
            seed: Some(story.seed),
            ..draft
        };
        let facts = VideoFacts {
            game: draft.game,
            page: (draft.game == Game::BarFight).then_some(draft.bar),
            venue: draft.venue.clone(),
            mood: mood_in(&draft.venue, &draft.venue_mood),
            folder: None,
            winner_hp: Some(story.winner_hp),
            t_ko: story.t_ko,
            lead_changes: Some(story.lead_changes),
            tags: story::tags(&story).iter().map(|t| t.words().to_string()).collect(),
            request,
            run: Some(id),
            post_day,
        };
        let hold = match when {
            When::Now => None,
            When::Idle => Some(Hold::Idle),
            When::Tonight { .. } => hold_at.map(Hold::At),
        };
        self.autopilot.enqueued.insert((id, pair));
        fx.push(Effect::Send(Command::Enqueue {
            draft,
            out_root: self.vm.settings.output_folder.clone(),
            facts: Some(Box::new(facts)),
            hold,
        }));
        self.save_book(fx);
    }

    /// The engine could not queue a video (`EnqueueFailed`; the desk's notice shows its words too). When it was
    /// this run's pick (the run its facts named, the pair's fighters and the picked seed), the pair fails with the
    /// engine's words, so the summary shows why and the run can end; its posting day is free again. A desk video's
    /// refusal changes nothing here.
    pub(super) fn autopilot_refused(
        &mut self,
        run: Option<u64>,
        fighters: &[String; 2],
        seed: Option<u64>,
        problem: &str,
        fx: &mut Vec<Effect>,
    ) {
        let Some(r) = self.vm.autopilot.book.run.as_mut().filter(|r| Some(r.id) == run) else {
            return;
        };
        let Some(p) = r
            .pairs
            .iter_mut()
            .find(|p| &p.fighters == fighters && matches!(p.stage, Stage::Picked { seed: s } if Some(s) == seed))
        else {
            return;
        };
        p.stage = Stage::Failed {
            reason: problem.to_string(),
        };
        p.post_day = None;
        self.save_book(fx);
    }

    /// The next posting day for the run's pair `pair` (Ready to post): by the posting rule from now, skipping the
    /// days that already have a video, uploaded or not, and those of this run's other pairs.
    fn next_post_day(&self, pair: usize) -> Option<NaiveDate> {
        let run = self.vm.autopilot.book.run.as_ref()?;
        let mut taken: BTreeSet<NaiveDate> = self
            .vm
            .history
            .fights
            .iter()
            .filter_map(|row| row.video.as_ref()?.post_day)
            .collect();
        taken.extend(
            run.pairs
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != pair)
                .filter_map(|(_, p)| p.post_day),
        );
        let now = ap::local_of(self.clock.now());
        ap::post_days(&taken, now, self.vm.autopilot.book.rules.post, 1)
            .first()
            .copied()
    }

    /// The run is finding a pair now: one of its pairs is balancing or searching.
    pub(crate) fn finding(&self) -> bool {
        self.vm.autopilot.book.run.as_ref().is_some_and(|r| {
            r.pairs
                .iter()
                .any(|p| matches!(p.stage, Stage::Balancing { .. } | Stage::Searching { .. }))
        })
    }

    /// The whole fight of a run's pair, fixed at Start: the draft starting the pair in its game makes
    /// (`request_draft`: a rematch's look included) with a Bar Fight's balls a side and page, the pair's theme, tempo,
    /// the theme's first chord loop, arena and mood, the request's fields, and Settings' show choices as they stand
    /// now (REMATCH kept for a rematch). The pair's game is its plan row's, never a Stage Dive desk's (ruling 73): a Stage
    /// Dive row's match is its chip's (the kind, the stage, and everybody on the dice, as far apart as can be in a Free
    /// For All), with no handicap; any other pair's Stage Dive match is left at its default, as the autopilot never moves
    /// a pair to Stage Dive by itself.
    pub(crate) fn new_run_draft(&self, fighters: &[String; 2], request: Option<&RequestRow>, show: &PairShow) -> Draft {
        let mut d = self.request_draft(fighters, show.game);
        match show.dive.as_ref().filter(|_| show.game == Game::StageDive) {
            Some(chip) => {
                let roll = u64::from(chip.roll);
                d.handicap = [1.0, 1.0];
                d.dive = DiveDraft {
                    kind: chip.kind,
                    stage: chip.stage.clone(),
                    start: match chip.kind {
                        Kind::Duel | Kind::Teams => Start::Dice,
                        Kind::FreeForAll => Start::Apart,
                    },
                    ..DiveDraft::default()
                };
                d.dive.fill_up(fighters, &self.pool(), roll);
                d.dive.settle(roll);
            }
            None => {
                if d.game == Game::StageDive {
                    d.game = Game::Boxing;
                }
                if self.vm.draft.game == Game::StageDive {
                    d.dive = DiveDraft::default();
                }
            }
        }
        // a Bar Fight in the theme it starts in on the desk keeps the desk's loop: it is the desk's video
        let desks_loop = (show.game == Game::BarFight && d.theme == show.theme).then_some(d.chord_loop);
        if show.game == Game::BarFight {
            d.bar = show.bar;
        }
        d.theme = show.theme.clone();
        d.bars = show.bars;
        d.chord_loop = desks_loop.unwrap_or(0);
        d.venue = show.venue.clone();
        d.venue_mood = show.mood.clone();
        if let Some(row) = request {
            d.request = super::requests::request_of(row);
        }
        d.show = Some(d.show.unwrap_or_else(|| ShowChoices::of(&self.vm.settings)));
        d
    }

    /// The book kept in `config/autopilot.toml`, as the app starts (the queue is read first): a pair that was
    /// being found waits to be found again (finding starts from the next tick). A pick whose job the queue does not
    /// hold never reached it (the app closed before the engine's answer) and is undone: with Find fights, I pick
    /// the pair goes back on the wall, its fights and place kept; with the other two it is found and picked again,
    /// its posting day given anew. Nothing else is sent again.
    ///
    /// A run whose fights another version of the app found (`Run::version`): a seed may be another fight now, so a
    /// pair waiting on the wall waits to be found again, and a skipped one is let go (its request is still in the
    /// list). A job in the queue has its own fight file and stays.
    pub fn set_autopilot_book(&mut self, mut book: AutopilotBook) {
        if let Some(run) = book.run.as_mut() {
            let (id, picks) = (run.id, run.trust.picks());
            let outdated = run.version != crate::version::VERSION;
            run.version = crate::version::VERSION.to_string();
            for p in &mut run.pairs {
                match p.stage {
                    Stage::Balancing { .. } | Stage::Searching { .. } => p.stage = Stage::Waiting,
                    Stage::Picked { seed } if job_of_pick(&self.vm.queue, id, &p.fighters, seed).is_none() => {
                        p.stage = if picks || p.order.is_empty() {
                            Stage::Waiting
                        } else {
                            Stage::OnWall
                        };
                        p.post_day = None;
                    }
                    _ => {}
                }
                if outdated && matches!(p.stage, Stage::OnWall | Stage::Skipped) {
                    p.stage = match p.stage {
                        Stage::OnWall => Stage::Waiting,
                        _ => Stage::Failed {
                            reason: OUTDATED.to_string(),
                        },
                    };
                    p.order.clear();
                    p.shown = 0;
                }
            }
            // a pair picked (its job in the queue), queued or done was sent to the queue before the app closed:
            // never again
            self.autopilot.enqueued = run
                .pairs
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    matches!(
                        p.stage,
                        Stage::Picked { .. } | Stage::Queued { .. } | Stage::Rendering { .. } | Stage::Done { .. }
                    )
                })
                .map(|(i, _)| (id, i))
                .collect();
        }
        // the plan starts as the usual run makes its fights
        self.vm.autopilot.plan.make_as = book.usual.make_as;
        self.vm.autopilot.book = book;
        self.autopilot.seen = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::health::Health;

    fn row(index: usize, fight: &str, fighters: Option<[&str; 2]>) -> PlanRow {
        PlanRow {
            index,
            fight: fight.to_string(),
            fighters: fighters.map(|f| f.map(str::to_string)),
            game: Game::Boxing,
            health: Health::Unchecked,
            tickable: fighters.is_some(),
            why: None,
        }
    }

    #[test]
    fn the_run_plan_lists_ticked_rows_in_list_order_then_added_pairs() {
        let plan = PlanView {
            rows: vec![
                row(0, "Flute vs Tuba", Some(["FLUTE", "TUBA"])),
                row(2, "Marimba vs Xylophone", None),
                row(3, "Cornet vs Trumpet", Some(["CORNET", "TRUMPET"])),
                row(5, "Alto Sax vs Clarinet", Some(["ALTO_SAX", "CLARINET"])),
            ],
            ticked: ["Alto Sax vs Clarinet", "Flute vs Tuba", "Marimba vs Xylophone"]
                .map(str::to_string)
                .into(),
            added: vec![["PIANO".to_string(), "ORGAN".to_string()]],
            ..PlanView::default()
        };
        let pairs: Vec<_> = plan.pairs().into_iter().map(|p| (p.fighters, p.request)).collect();
        let f = |a: &str, b: &str| [a.to_string(), b.to_string()];
        assert_eq!(
            pairs,
            vec![
                (f("FLUTE", "TUBA"), Some(0)),
                (f("ALTO_SAX", "CLARINET"), Some(5)),
                (f("PIANO", "ORGAN"), None),
            ]
        );
    }
}
