//! The health lane (UF24): each requested pair's health, checked in the background.
//!
//! - One pair at a time, in the list's order, each pair once per app version: the first listed pair that is in the
//!   app and has no row for this version (`HealthBook::get`) is checked (`Command::CheckHealth`) with the draft that
//!   starting its request makes (`request_draft`), so the handicap found is the one the desk starts from.
//! - Only while the foreground is quiet: no balance running or measuring, no search running, no video rendering,
//!   neither the preview nor the review wall playing. When such work starts while a check runs, the check is stopped
//!   (`Command::StopHealth`, sent once); its pair, still without a row, is the first checked again once it is quiet.
//! - `health_tick` decides after every action and event (from `poll_upkeep`, after `settle` and the queue's run, so
//!   a job that has just started counts), once a frame, and when playback starts or stops (`player_view`). Outside
//!   `dispatch` and `apply` its effects wait in `later`.
//! - An answer is kept (`HealthBook::put`) and saved (`Effect::SaveHealth`) when it is about the pair being checked,
//!   that pair is still listed and the app's version is the one it was checked under; otherwise it is dropped and the
//!   lane goes on. A check that could not finish is kept as Can't make, with its words.
//! - A request whose pair has this version's row starts at the row's handicap, and with its figures when the checked
//!   fight was fed the same way (the bars, and the music when notes are a weapon), so the search starts at once
//!   (`start_request`, `adopt_numbers`). `NextRequest` passes over pairs that can't be made.
//! - A Stage Dive request (two teams, many fighters; Task 21b) is checked as its own match, not as its leads' pair:
//!   the draft starting it makes (`dive_request`), whose Stage Dive the engine tests as Balance does
//!   (`Event::DiveHealth` when fair, else `Event::HealthFailed`), kept in the book by its pair and its match
//!   (`dive_key`). A pair's own check is boxing's, whatever game the desk is on.

use bf_core::fightfile::Game;

use super::{AppState, Effect};
use crate::model::balance::BalanceStats;
use crate::model::draft::Draft;
use crate::model::health::{Health, HealthBook, HealthRow, dive_key, health_of};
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
    /// The Stage Dive match being checked now beyond that pair (`dive_key`), or `None` for the pair's own check.
    pub running_dive: Option<String>,
    /// How many of `total` have this version's check.
    pub done: usize,
    /// How many different pairs in the app the request list has.
    pub total: usize,
}

/// The check on its way.
#[derive(Debug)]
struct Running {
    pair: [String; 2],
    /// Its Stage Dive match (`dive_key`), `None` for the pair's own check.
    dive: Option<String>,
    /// The app version it was asked under.
    version: String,
    /// What fed its fight apart from the pair and the handicap (`fed_words`).
    fed: String,
}

/// One check the lane makes: a listed request's pair, and for a Stage Dive request its match beyond the pair.
#[derive(Clone, Debug, PartialEq)]
struct Check {
    pair: [String; 2],
    extra: Extra,
}

impl Check {
    /// Its match as the book keys it (`dive_key`).
    fn dive(&self) -> Option<String> {
        dive_key(&self.extra)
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

    /// The listed checks whose pairs are in the app (two different fighters), in the list's order, each once: a
    /// pair's request its pair, a Stage Dive request its pair and match.
    fn listed_checks(&self) -> Vec<Check> {
        let mut checks: Vec<Check> = Vec::new();
        for row in &self.vm.requests.rows {
            if let Pair::Fighters(pair) = &row.pair
                && pair[0] != pair[1]
            {
                let check = Check {
                    pair: pair.clone(),
                    extra: row.extra.clone(),
                };
                if !checks.contains(&check) {
                    checks.push(check);
                }
            }
        }
        checks
    }

    /// The draft a check measures: the draft starting its request makes (`request_draft`), a Stage Dive request's
    /// with its match (`dive_request`, the dice from a roll of 0). A pair's own check is boxing's on a Stage Dive desk
    /// (the desk's game, as before, on the others).
    fn check_draft(&self, check: &Check) -> Draft {
        let mut draft = self.request_draft(&check.pair);
        if check.extra == Extra::None {
            if draft.game == Game::StageDive {
                draft.game = Game::Boxing;
            }
        } else {
            super::requests::dive_request(&mut draft, &check.extra, 0);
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

    /// Counts the checked pairs; stops the running check when foreground work has started; otherwise, when no check
    /// runs, checks the first listed pair this version has not checked.
    pub(crate) fn health_tick(&mut self, fx: &mut Vec<Effect>) {
        let checks = self.listed_checks();
        let version = self.vm.health.version.as_str();
        let book = &self.vm.health.book;
        let has = |c: &Check| book.get_match(&c.pair, c.dive().as_deref(), version).is_some();
        let next = checks.iter().find(|c| !has(c)).cloned();
        let done = checks.iter().filter(|c| has(c)).count();
        self.vm.health.total = checks.len();
        self.vm.health.done = done;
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
        let pair = check.pair.clone();
        self.health.running = Some(Running {
            pair: pair.clone(),
            dive: check.dive(),
            version: self.vm.health.version.clone(),
            fed: self.fed_words(&draft),
        });
        self.health.stopping = false;
        self.vm.health.running = Some(pair.clone());
        self.vm.health.running_dive = check.dive();
        fx.push(Effect::Send(Command::CheckHealth { pair, draft }));
    }

    /// `Event::Health` (the handicap found and its figures), `Event::DiveHealth` (a Stage Dive match's fair shares)
    /// or `Event::HealthFailed` (why, in words): kept and saved when it is the running check's, its check is still
    /// listed and the version has not changed since it was asked.
    pub(super) fn health_answer(&mut self, pair: [String; 2], answer: Result<Checked, String>, fx: &mut Vec<Effect>) {
        let Some(running) = self.health.running.take_if(|r| r.pair == pair) else {
            return;
        };
        self.health.stopping = false;
        self.vm.health.running = None;
        self.vm.health.running_dive = None;
        let listed = (self.listed_checks().iter()).any(|c| c.pair == pair && c.dive() == running.dive);
        if running.version != self.vm.health.version || !listed {
            return;
        }
        let (handicap, stats, shares, failed) = match answer {
            Ok(Checked::Pair(handicap, stats)) => (handicap, stats, Vec::new(), None),
            Ok(Checked::Match(shares)) => ([1.0, 1.0], BalanceStats::default(), shares, None),
            Err(text) => ([1.0, 1.0], BalanceStats::default(), Vec::new(), Some(text)),
        };
        self.vm.health.book.put(HealthRow {
            pair,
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
            self.health.running = None;
            self.health.stopping = false;
            self.vm.health.running = None;
            self.vm.health.running_dive = None;
        }
    }

    /// What feeds the fight of `d` apart from its pair and handicap, in words: "34 bars", and when either fighter's
    /// notes are its weapon "34 bars, big_top loop 1, music seed 7" (`FightKey`).
    fn fed_words(&self, d: &Draft) -> String {
        match self.key_of(d) {
            Some(key) => match key.music {
                Some((theme, chord_loop, seed)) => {
                    format!("{} bars, {theme} loop {chord_loop}, music seed {seed}", key.bars)
                }
                None => format!("{} bars", key.bars),
            },
            None => String::new(),
        }
    }

    /// Where a request for `pair` starts from when this version checked the pair: the handicap found, and its
    /// figures when `d` is fed the way the checked fight was. `None` for an unchecked pair or a check that could not
    /// finish.
    pub(super) fn checked_start(&self, pair: &[String; 2], d: &Draft) -> Option<([f64; 2], Option<BalanceStats>)> {
        let row = self.vm.health.book.get(pair, &self.vm.health.version)?;
        if row.failed.is_some() {
            return None;
        }
        let same = row.fed == self.fed_words(d);
        Some((row.handicap, same.then(|| row.stats.clone())))
    }

    /// Whether this version's check says the request's pair can't be made.
    pub(super) fn cant_make(&self, row: &RequestRow) -> bool {
        matches!(self.vm.health_of(row), Health::CantMake { .. })
    }
}

impl super::ViewModel {
    /// A request's health as the desk shows it: this version's check of its pair, Checking while it runs.
    pub fn health_of(&self, row: &RequestRow) -> Health {
        let h = &self.health;
        let running = h.running.as_ref().map(|pair| (pair, h.running_dive.as_deref()));
        health_of(row, &h.book, running, &h.version)
    }
}
