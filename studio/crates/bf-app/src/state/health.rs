//! The health lane (UF24): each requested pair's health, checked in the background.
//!
//! - One pair at a time, in the list's order, each pair once per app version and game: the first listed pair that
//!   is in the app and has no row for this version (`HealthBook::get_in`) is checked (`Command::CheckHealth`) with
//!   the draft that starting its request makes (`request_draft`), so the handicap found is the one the desk starts
//!   from. Every listed pair is checked in the desk's game, the one a request starts in, then in boxing when the desk
//!   is in Bar Fight (ruling R52); a pair the autopilot's plan has set to Bar Fight is checked in Bar Fight before
//!   them all, as the owner asked for it. A Bar Fight is checked at its default settings (3 a side, the default cover
//!   and mix). The count the status bar shows (`HealthView::done` of `total`) is of the checks in the desk's game.
//! - A pair that a game has no moves for (`ViewModel::no_moves`) is never checked in it, nor counted: its health there
//!   is Can't make, with who is Boxing only (`ViewModel::left_out`), whatever a check once said. A Stage Dive request
//!   is asked about everyone it names, and on a Stage Dive desk a pair without moves there is Can't make too, though
//!   its check is boxing's.
//! - Only while the foreground is quiet: no balance running or measuring, no search running, no video rendering,
//!   neither the preview nor the review wall playing. When such work starts while a check runs, the check is stopped
//!   (`Command::StopHealth`, sent once); its pair, still without a row, is the first checked again once it is quiet.
//! - `health_tick` decides after every action and event (from `poll_upkeep`, after `settle` and the queue's run, so
//!   a job that has just started counts), once a frame, and when playback starts or stops (`player_view`). Outside
//!   `dispatch` and `apply` its effects wait in `later`.
//! - An answer is kept (`HealthBook::put`, in the check's game) and saved (`Effect::SaveHealth`) when it is about the
//!   pair being checked, the lane still wants that check (the pair is still listed and checked in that game, or
//!   still set to Bar Fight) and the app's version is the one it was checked under; otherwise it is dropped and the
//!   lane goes on. A check that could not finish is kept as Can't make, with its words.
//! - A request whose pair has this version's row in its game starts at the row's handicap, and with its figures when
//!   the checked fight was fed the same way (the game and a Bar Fight's settings, the bars, and the music when notes
//!   are a weapon), so the search starts at once (`start_request`, `adopt_numbers`). `NextRequest` passes over pairs
//!   that can't be made in the desk's game.
//! - A Stage Dive request (two teams, many fighters; Task 21b) is checked as its own match, not as its leads' pair:
//!   the draft starting it makes (`dive_request`), whose Stage Dive the engine tests as Balance does
//!   (`Event::DiveHealth` when fair, else `Event::HealthFailed`), kept in the book by its pair and its match
//!   (`dive_key`), in the desk's game's pass, whatever that game is. On a Stage Dive desk a pair's own check is
//!   boxing's (`checked_game`).
//! - A pair the autopilot's plan has set to Stage Dive (Task 23c) is checked in each kind of match, before the
//!   listed pairs as a Bar Fight pair is: the match its videos would be (`DiveDraft::rolled`, the dice from a roll of
//!   0) with the places its chip's fill fills (the engine fills them first), kept by its pair and its kind and fill
//!   (`chip_key`). These checks are not in the status bar's count.

use bf_core::fightfile::Game;

use super::{AppState, Effect};
use crate::model::autopilot::MatchChip;
use crate::model::balance::BalanceStats;
use crate::model::draft::{DiveDraft, Draft, Fill, Kind};
use crate::model::health::{Health, HealthBook, HealthRow, checked_game, chip_key, dive_key, health_in, match_health};
use crate::model::requests::{Extra, Pair, RequestRow};
use crate::model::shortlist::SearchState;
use crate::seam::Command;

/// The health lane as the desk shows it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HealthView {
    /// The app version whose checks count: this build's (`CARGO_PKG_VERSION`; tests change it).
    pub version: String,
    /// Every pair's last check.
    pub book: HealthBook,
    /// The pair being checked now.
    pub running: Option<[String; 2]>,
    /// The game `running` is checked in (boxing while none is).
    pub running_game: Game,
    /// The Stage Dive match being checked now beyond that pair (`dive_key`), or `None` for the pair's own check.
    pub running_dive: Option<String>,
    /// How many of `total` have this version's check.
    pub done: usize,
    /// How many checks the lane makes in the desk's game (the status bar's count): one for each different pair in
    /// the app the request list has (in boxing on a Stage Dive desk) and each Stage Dive request's match, and in Bar
    /// Fight one for each other pair the autopilot's plan has set to Bar Fight; none for a pair the game has no moves
    /// for.
    pub total: usize,
}

/// The check on its way.
#[derive(Debug)]
struct Running {
    pair: [String; 2],
    game: Game,
    /// Its Stage Dive match (`dive_key`), `None` for the pair's own check.
    dive: Option<String>,
    /// The app version it was asked under.
    version: String,
    /// What fed its fight apart from the pair and the handicap (`fed_words`).
    fed: String,
}

/// One check the lane makes: a pair in a game, and for a Stage Dive request its match beyond the pair (in Stage
/// Dive), or for an autopilot Stage Dive pair one kind of match with its fill.
#[derive(Clone, Debug, PartialEq)]
struct Check {
    pair: [String; 2],
    game: Game,
    extra: Extra,
    chip: Option<MatchChip>,
}

impl Check {
    /// A pair's own check in `game`.
    fn pair(pair: [String; 2], game: Game) -> Check {
        Check {
            pair,
            game,
            extra: Extra::None,
            chip: None,
        }
    }

    /// Everyone its fight names: the pair, and a Stage Dive request's others.
    fn everyone(&self) -> Vec<String> {
        [&self.pair, self.extra.names()].concat()
    }

    /// Its match as the book keys it (`dive_key`, `chip_key`).
    fn dive(&self) -> Option<String> {
        dive_key(&self.extra).or_else(|| self.chip.map(|c| chip_key(c.kind, c.fill)))
    }

    /// Whether `book` has its row for `version`.
    fn made(&self, book: &HealthBook, version: &str) -> bool {
        match self.dive() {
            Some(dive) => book.get_match(&self.pair, &dive, version).is_some(),
            None => book.get_in(&self.pair, self.game, version).is_some(),
        }
    }
}

/// What a check found: a pair's handicap and figures, or a Stage Dive match's fair shares.
pub(super) enum Checked {
    Pair([f64; 2], BalanceStats),
    Match(Vec<f64>),
}

/// The state's own side of the lane.
#[derive(Debug, Default)]
pub(super) struct Lane {
    running: Option<Running>,
    /// `StopHealth` was sent for the running check.
    stopping: bool,
}

impl AppState {
    /// The health book an earlier start saved (`store::health::load_health`).
    pub fn set_health_book(&mut self, book: HealthBook) {
        self.vm.health.book = book;
    }

    /// Tests: the app version the lane checks for.
    #[cfg(test)]
    pub(crate) fn set_health_version(&mut self, version: &str) {
        self.vm.health.version = version.to_string();
    }

    /// The checks the lane makes, in its order, each once: the pairs of the autopilot's plan set to Bar Fight, in
    /// Bar Fight; then the listed requests whose pairs are in the app (two different fighters), in the list's order:
    /// a pair's request its pair in the desk's game, the one a request starts in (ruling R52; boxing on a Stage Dive
    /// desk, `checked_game`), a Stage Dive request its pair and match; then, when the desk is in Bar Fight, the listed
    /// pairs in boxing too. A pair, or a Stage Dive request's match, is left out of a game that has no moves for
    /// everyone in it.
    fn wanted_checks(&self) -> Vec<Check> {
        let mut checks: Vec<Check> = (self.plan_pairs_in(Game::BarFight).into_iter())
            .filter(|p| p[0] != p[1])
            .map(|p| Check::pair(p, Game::BarFight))
            .collect();
        for pair in self.plan_pairs_in(Game::StageDive) {
            if pair[0] == pair[1] {
                continue;
            }
            let fill = self.chip_of(&pair).fill;
            checks.extend(Kind::ALL.map(|kind| Check {
                pair: pair.clone(),
                game: Game::StageDive,
                extra: Extra::None,
                chip: Some(MatchChip { kind, fill }),
            }));
        }
        let games: &[Game] = match self.vm.draft.game {
            Game::Boxing | Game::StageDive => &[Game::Boxing],
            Game::BarFight => &[Game::BarFight, Game::Boxing],
        };
        for (k, &game) in games.iter().enumerate() {
            for row in &self.vm.requests.rows {
                let Pair::Fighters(pair) = &row.pair else {
                    continue;
                };
                if pair[0] == pair[1] {
                    continue;
                }
                let check = match &row.extra {
                    Extra::None => Check::pair(pair.clone(), game),
                    // a Stage Dive request's match is checked once, in the desk's game's pass
                    extra if k == 0 => Check {
                        pair: pair.clone(),
                        game: Game::StageDive,
                        extra: extra.clone(),
                        chip: None,
                    },
                    _ => continue,
                };
                // a plan's Bar Fight pair may be listed too
                if !checks.contains(&check) {
                    checks.push(check);
                }
            }
        }
        checks.retain(|check| self.vm.no_moves(&check.everyone(), check.game).is_none());
        checks
    }

    /// The draft a check measures: the draft starting its pair in its game makes (`request_draft`), a Stage Dive
    /// request's with its match (`dive_request`, the dice from a roll of 0), an autopilot pair's with its kind of match
    /// (`DiveDraft::rolled`, the dice from a roll of 0) and no handicap.
    fn check_draft(&self, check: &Check) -> Draft {
        let mut draft = self.request_draft(&check.pair, check.game);
        if check.extra != Extra::None {
            super::requests::dive_request(&mut draft, &check.extra, 0);
        } else if let Some(chip) = check.chip {
            draft.handicap = [1.0, 1.0];
            draft.dive = DiveDraft::rolled(chip.kind, chip.fill, 0);
        }
        draft
    }

    /// Whether the owner's own work runs (a balance or measurement, a search, a render or playback), or the autopilot's
    /// run finds fights (`autopilot.rs`).
    fn foreground_busy(&self) -> bool {
        self.vm.balance.running.is_some()
            || self.measuring
            || self.vm.shortlist.state == SearchState::Searching
            || self.vm.queue.rendering().is_some()
            || self.vm.transport.playing
            || self.wall_playing()
            || self.finding()
    }

    /// Counts the checks made in the desk's game; stops the running check when foreground work has started;
    /// otherwise, when no check runs, makes the first check (`wanted_checks`) this version has not made.
    pub(crate) fn health_tick(&mut self, fx: &mut Vec<Effect>) {
        let checks = self.wanted_checks();
        let version = self.vm.health.version.as_str();
        let book = &self.vm.health.book;
        let checked = |c: &Check| c.made(book, version);
        let next = checks.iter().find(|c| !checked(c)).cloned();
        // the status bar counts in the desk's game, the one the requests' health is shown in (with every Stage Dive
        // request's match)
        let desk = checked_game(self.vm.draft.game);
        let counted: Vec<_> = (checks.iter())
            .filter(|c| (c.game == desk && c.chip.is_none()) || c.extra != Extra::None)
            .collect();
        self.vm.health.total = counted.len();
        self.vm.health.done = counted.into_iter().filter(|c| checked(c)).count();
        if self.foreground_busy() {
            if self.health.running.is_some() && !self.health.stopping {
                self.health.stopping = true;
                fx.push(Effect::Send(Command::StopHealth));
            }
            return;
        }
        if self.health.running.is_some() || super::upkeep::closing(&self.vm) {
            return;
        }
        let Some(check) = next else {
            return;
        };
        let draft = self.check_draft(&check);
        let (pair, game) = (check.pair.clone(), check.game);
        self.health.running = Some(Running {
            pair: pair.clone(),
            game,
            dive: check.dive(),
            version: self.vm.health.version.clone(),
            fed: self.fed_words(&draft),
        });
        self.health.stopping = false;
        self.vm.health.running = Some(pair.clone());
        self.vm.health.running_game = game;
        self.vm.health.running_dive = check.dive();
        fx.push(Effect::Send(Command::CheckHealth { pair, draft }));
    }

    /// No check runs any more.
    fn health_ended(&mut self) {
        self.health.running = None;
        self.health.stopping = false;
        self.vm.health.running = None;
        self.vm.health.running_game = Game::Boxing;
        self.vm.health.running_dive = None;
    }

    /// `Event::Health` (the handicap found and its figures), `Event::DiveHealth` (a Stage Dive match's fair shares)
    /// or `Event::HealthFailed` (why, in words): kept and saved, in the check's game, when it is the running check's,
    /// the lane still wants that check (`wanted_checks`: its pair is still listed and checked in that game, its Stage
    /// Dive request still listed, or its pair still set to Bar Fight) and the version has not changed since it was
    /// asked.
    pub(super) fn health_answer(&mut self, pair: [String; 2], answer: Result<Checked, String>, fx: &mut Vec<Effect>) {
        let Some(running) = self.health.running.take_if(|r| r.pair == pair) else {
            return;
        };
        self.health_ended();
        let wanted =
            (self.wanted_checks().iter()).any(|c| c.pair == pair && c.game == running.game && c.dive() == running.dive);
        if running.version != self.vm.health.version || !wanted {
            return;
        }
        let (handicap, stats, shares, failed) = match answer {
            Ok(Checked::Pair(handicap, stats)) => (handicap, stats, Vec::new(), None),
            Ok(Checked::Match(shares)) => ([1.0, 1.0], BalanceStats::default(), shares, None),
            Err(text) => ([1.0, 1.0], BalanceStats::default(), Vec::new(), Some(text)),
        };
        self.vm.health.book.put(HealthRow {
            pair,
            game: running.game,
            version: running.version,
            handicap,
            stats,
            failed,
            checked: self.clock.now(),
            fed: running.fed,
            dive: running.dive,
            shares,
        });
        fx.push(Effect::SaveHealth(self.vm.health.book.clone()));
    }

    /// `Event::HealthStopped`: the engine is free again; the pair, still unchecked, comes first again.
    pub(super) fn health_stopped(&mut self, pair: &[String; 2]) {
        if self.health.running.as_ref().is_some_and(|r| &r.pair == pair) {
            self.health_ended();
        }
    }

    /// What feeds the fight of `d` apart from its pair and handicap, in words: "34 bars", and when either fighter's
    /// notes are its weapon "34 bars, big_top loop 1, music seed 7" (`FightKey`); a Bar Fight's start with the game
    /// and its settings ("Bar Fight, 3 a side, cover 0.5, mix 0.5, 34 bars").
    fn fed_words(&self, d: &Draft) -> String {
        let Some(key) = self.key_of(d) else {
            return String::new();
        };
        let fed = match key.music {
            Some((theme, chord_loop, seed)) => {
                format!("{} bars, {theme} loop {chord_loop}, music seed {seed}", key.bars)
            }
            None => format!("{} bars", key.bars),
        };
        match key.bar {
            Some(bar) => format!(
                "Bar Fight, {} a side, cover {}, mix {}, {fed}",
                bar.balls, bar.cover, bar.mix
            ),
            None => fed,
        }
    }

    /// Where a request for `pair` in `d`'s game starts from when this version checked the pair in that game (boxing
    /// for a Stage Dive, `checked_game`): the handicap found, and its figures when `d` is fed the way the checked fight
    /// was. `None` for a pair unchecked in that game or a check that could not finish.
    pub(super) fn checked_start(&self, pair: &[String; 2], d: &Draft) -> Option<([f64; 2], Option<BalanceStats>)> {
        let book = &self.vm.health.book;
        let row = book.get_in(pair, checked_game(d.game), &self.vm.health.version)?;
        if row.failed.is_some() {
            return None;
        }
        let same = row.fed == self.fed_words(d);
        Some((row.handicap, same.then(|| row.stats.clone())))
    }

    /// Whether this version's check says the request's pair can't be made in the desk's game.
    pub(super) fn cant_make(&self, row: &RequestRow) -> bool {
        matches!(self.vm.health_of(row), Health::CantMake { .. })
    }
}

impl super::ViewModel {
    /// A request's health as the desk shows it: Can't make, and who is left out, when the desk's game, the one a request
    /// starts in, has no moves for it; else its health in that game (boxing on a Stage Dive desk, `checked_game`),
    /// [`Self::health_in`].
    pub fn health_of(&self, row: &RequestRow) -> Health {
        let game = self.draft.game;
        if let Some(reason) = self.request_left_out(row, game) {
            return Health::CantMake { reason };
        }
        self.health_in(row, checked_game(game))
    }

    /// The health of the autopilot's Stage Dive pair `pair` made as `kind` of match, its places filled by `fill`: Can't
    /// make, and who is left out, when Stage Dive has no moves for the pair; else this version's check of that match
    /// (`chip_key`), Checking while it runs.
    pub fn kind_health(&self, pair: &[String; 2], kind: Kind, fill: Fill) -> Health {
        if let Some(reason) = self.left_out(pair, Game::StageDive) {
            return Health::CantMake { reason };
        }
        let h = &self.health;
        let running = (h.running.as_ref()).map(|p| (p, h.running_game, h.running_dive.as_deref()));
        match_health(pair, &chip_key(kind, fill), &h.book, running, &h.version)
    }

    /// Who a request names that has no moves where it is made (`Self::left_out`): in `game`, or in Stage Dive for one
    /// that names two teams or many fighters, whatever the game.
    fn request_left_out(&self, row: &RequestRow, game: Game) -> Option<String> {
        let Pair::Fighters(pair) = &row.pair else {
            return None;
        };
        match &row.extra {
            Extra::None => self.left_out(pair, game),
            extra => self.left_out(&[pair, extra.names()].concat(), Game::StageDive),
        }
    }

    /// A request's health in `game`: Can't make, and who is left out, when the game has no moves for its pair (a Stage
    /// Dive request: when Stage Dive has none for someone it names); else this version's check of the pair in that game
    /// (a Stage Dive request's, of its match), Checking while it runs.
    pub fn health_in(&self, row: &RequestRow, game: Game) -> Health {
        if let Some(reason) = self.request_left_out(row, game) {
            return Health::CantMake { reason };
        }
        let h = &self.health;
        let running = (h.running.as_ref()).map(|pair| (pair, h.running_game, h.running_dive.as_deref()));
        health_in(row, &h.book, running, &h.version, game)
    }
}
