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

use super::{AppState, Effect};
use crate::model::balance::BalanceStats;
use crate::model::draft::Draft;
use crate::model::health::{Health, HealthBook, HealthRow, health_of};
use crate::model::requests::{Pair, RequestRow};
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
    /// How many of `total` have this version's check.
    pub done: usize,
    /// How many different pairs in the app the request list has.
    pub total: usize,
}

/// The check on its way.
#[derive(Debug)]
struct Running {
    pair: [String; 2],
    /// The app version it was asked under.
    version: String,
    /// What fed its fight apart from the pair and the handicap (`fed_words`).
    fed: String,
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

    /// The listed pairs that are in the app (two different fighters), in the list's order, each once.
    fn listed_pairs(&self) -> Vec<[String; 2]> {
        let mut pairs: Vec<[String; 2]> = Vec::new();
        for row in &self.vm.requests.rows {
            if let Pair::Fighters(pair) = &row.pair
                && pair[0] != pair[1]
                && !pairs.contains(pair)
            {
                pairs.push(pair.clone());
            }
        }
        pairs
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
        let pairs = self.listed_pairs();
        let version = self.vm.health.version.as_str();
        let book = &self.vm.health.book;
        let next = pairs.iter().find(|p| book.get(p, version).is_none()).cloned();
        let done = pairs.iter().filter(|p| book.get(p, version).is_some()).count();
        self.vm.health.total = pairs.len();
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
        let Some(pair) = next else {
            return;
        };
        let draft = self.request_draft(&pair);
        self.health.running = Some(Running {
            pair: pair.clone(),
            version: self.vm.health.version.clone(),
            fed: self.fed_words(&draft),
        });
        self.health.stopping = false;
        self.vm.health.running = Some(pair.clone());
        fx.push(Effect::Send(Command::CheckHealth { pair, draft }));
    }

    /// `Event::Health` (the handicap found and its figures) or `Event::HealthFailed` (why, in words): kept and saved
    /// when it is the running check's, its pair is still listed and the version has not changed since it was asked.
    pub(super) fn health_answer(
        &mut self,
        pair: [String; 2],
        answer: Result<([f64; 2], BalanceStats), String>,
        fx: &mut Vec<Effect>,
    ) {
        let Some(running) = self.health.running.take_if(|r| r.pair == pair) else {
            return;
        };
        self.health.stopping = false;
        self.vm.health.running = None;
        if running.version != self.vm.health.version || !self.listed_pairs().contains(&pair) {
            return;
        }
        let (handicap, stats, failed) = match answer {
            Ok((handicap, stats)) => (handicap, stats, None),
            Err(text) => ([1.0, 1.0], BalanceStats::default(), Some(text)),
        };
        self.vm.health.book.put(HealthRow {
            pair,
            version: running.version,
            handicap,
            stats,
            failed,
            checked: self.clock.now(),
            fed: running.fed,
        });
        fx.push(Effect::SaveHealth(self.vm.health.book.clone()));
    }

    /// `Event::HealthStopped`: the engine is free again; the pair, still unchecked, comes first again.
    pub(super) fn health_stopped(&mut self, pair: &[String; 2]) {
        if self.health.running.as_ref().is_some_and(|r| &r.pair == pair) {
            self.health.running = None;
            self.health.stopping = false;
            self.vm.health.running = None;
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
        health_of(row, &h.book, h.running.as_ref(), &h.version)
    }
}
