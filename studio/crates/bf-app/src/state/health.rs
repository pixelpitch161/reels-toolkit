//! The health lane (UF24): each requested pair's health, checked in the background.
//!
//! - One pair at a time, in the list's order, each pair once per app version and game: the first listed pair that
//!   is in the app and has no row for this version (`HealthBook::get_in`) is checked (`Command::CheckHealth`) with
//!   the draft that starting its request makes (`request_draft`), so the handicap found is the one the desk starts
//!   from. Every listed pair is checked in the game its request asks for, the one it starts in
//!   (`RequestRow::asked_game`), then in Bar Fight when the desk is in Bar Fight, then in boxing (ruling R52); a pair the
//!   autopilot's plan makes as a Bar Fight is checked in Bar Fight before them all, as the owner asked for it. A Bar Fight
//!   is checked with the balls a side and on the page it would start with (`AppState::plan_bar`: Settings', a rematch's
//!   first video's, or the plan's own menus), and again when that changes: its numbers say nothing of another page. The
//!   count the status bar shows (`HealthView::done` of `total`) is of the requests' own checks, the ones their health is
//!   read from.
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
//!   that can't be made in the game they are asked for.
//! - A Stage Dive request (teams, a Free For All, a stage) is checked as its own match, not as its first two: the one it
//!   asks for (`dive_request`), on the plain square when it names no stage, which the engine tests as Balance does
//!   (`Event::DiveHealth` when fair, else `Event::HealthFailed`), kept in the book by its pair and its match
//!   (`dive_key`). A pair's own check is never a Stage Dive's: a pair asked for in one shows boxing's (`checked_game`).
//! - A pair the autopilot's plan has set to Stage Dive is not checked: finding its fights makes it fair on its stage, or
//!   takes a stage where it is (`Health::MadeFair`).

use bf_core::fightfile::{BarSettings, Game};

use super::{AppState, Effect};
use crate::model::balance::BalanceStats;
use crate::model::draft::{DiveDraft, Draft};
use crate::model::health::{Health, HealthBook, HealthRow, checked_game, dive_key, health_in, page_words};
use crate::model::requests::{Extra, Pair, RequestRow, can_start, dive_refusal};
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
    /// How many checks the requests' health is read from (the status bar's count): one for each different pair in the app
    /// the request list has, in the game its request asks for, and each Stage Dive request's match; none for a pair that
    /// game has no moves for.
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

/// One check the lane makes: a pair in a game, and for a Stage Dive request its match beyond the pair (in Stage Dive).
#[derive(Clone, Debug, PartialEq)]
struct Check {
    pair: [String; 2],
    game: Game,
    extra: Extra,
}

impl Check {
    /// A pair's own check in `game`.
    fn pair(pair: [String; 2], game: Game) -> Check {
        Check {
            pair,
            game,
            extra: Extra::default(),
        }
    }

    /// Everyone its fight names: the pair, and a Stage Dive request's others.
    fn everyone(&self) -> Vec<String> {
        [&self.pair, self.extra.names().as_slice()].concat()
    }

    /// Its match as the book keys it.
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

    /// The listed requests that can start (`can_start`), in the list's order, each with the check its health is read from
    /// (`ViewModel::health_of`): its pair in the game it asks for and starts in (boxing for a Stage Dive, `checked_game`),
    /// or its pair and the match of a Stage Dive request.
    fn own_checks(&self) -> impl Iterator<Item = Check> {
        let can = |row: &&RequestRow| can_start(row, self.vm.roster.as_ref());
        (self.vm.requests.rows.iter().filter(can)).filter_map(|row| match &row.pair {
            Pair::Fighters(pair) if row.extra.is_none() => {
                Some(Check::pair(pair.clone(), checked_game(row.asked_game())))
            }
            Pair::Fighters(pair) => Some(Check {
                pair: pair.clone(),
                game: Game::StageDive,
                extra: row.extra.clone(),
            }),
            Pair::Missing(_) => None,
        })
    }
    /// The checks the lane makes, in its order, each once: the pairs of the autopilot's plan set to Bar Fight, in
    /// Bar Fight; then the listed requests' own ([`Self::own_checks`]); then every listed pair in Bar Fight when the desk
    /// is in Bar Fight, and in boxing: the games a request can be turned to (ruling R52). A pair is left out of a game
    /// that has no moves for it, and a Stage Dive request that can't be started (`dive_refusal`) needs no check.
    fn wanted_checks(&self) -> Vec<Check> {
        let mut checks: Vec<Check> = (self.bar_fight_pairs().into_iter())
            .filter(|p| p[0] != p[1])
            .map(|p| Check::pair(p, Game::BarFight))
            .collect();
        let games: &[Game] = match self.vm.draft.game {
            Game::Boxing | Game::StageDive => &[Game::Boxing],
            Game::BarFight => &[Game::BarFight, Game::Boxing],
        };
        let own: Vec<Check> = self.own_checks().collect();
        let pairs = || own.iter().filter(|check| check.extra.is_none());
        let others = (games.iter()).flat_map(|&game| pairs().map(move |c| Check::pair(c.pair.clone(), game)));
        for check in own.iter().cloned().chain(others) {
            // two rows may name one pair, and a plan's Bar Fight pair may be listed too
            if !checks.contains(&check) {
                checks.push(check);
            }
        }
        checks.retain(|check| self.vm.no_moves(&check.everyone(), check.game).is_none());
        checks
    }

    /// The draft a check measures: the draft starting its pair in its game makes (`request_draft`), a Bar Fight's on the
    /// page the plan has for it (`plan_bar`), a Stage Dive request's with the match it asks for (`dive_request`, a roll of
    /// 0) and nothing of the desk's own.
    fn check_draft(&self, check: &Check) -> Draft {
        let mut draft = self.request_draft(&check.pair, check.game);
        if check.game == Game::BarFight {
            draft.bar = self.plan_bar(&check.pair);
        }
        if !check.extra.is_none() {
            draft.dive = DiveDraft::default();
            super::requests::dive_request(&mut draft, &check.extra, &self.pool(), 0);
        }
        draft
    }

    /// Whether the owner's own work runs (a balance or measurement, a search, a render or playback), or the autopilot's
    /// run finds fights (`autopilot.rs`).
    fn foreground_busy(&self) -> bool {
        self.vm.balance.running.is_some()
            || self.vm.balance.measuring
            || self.vm.shortlist.state == SearchState::Searching
            || self.vm.queue.rendering().is_some()
            || self.vm.transport.playing
            || self.wall_playing()
            || self.finding()
    }

    /// Counts the requests' own checks that are made; stops the running check when foreground work has started;
    /// otherwise, when no check runs, makes the first check (`wanted_checks`) this version has not made.
    pub(crate) fn health_tick(&mut self, fx: &mut Vec<Effect>) {
        let checks = self.wanted_checks();
        let version = self.vm.health.version.as_str();
        let book = &self.vm.health.book;
        // (one row a pair and game, and one page wanted of it, so no two wants can take turns for ever)
        let checked = |c: &Check| match c.dive() {
            Some(dive) => book.get_match(&c.pair, &dive, version).is_some(),
            None => (book.get_in(&c.pair, c.game, version)).is_some_and(|row| row.is_of(self.plan_bar(&c.pair))),
        };
        let next = checks.iter().find(|c| !checked(c)).cloned();
        // the status bar counts what the requests' health is read from
        let own: Vec<Check> = self.own_checks().collect();
        let counted = || checks.iter().filter(|c| own.contains(c));
        let (total, done) = (counted().count(), counted().filter(|c| checked(c)).count());
        (self.vm.health.total, self.vm.health.done) = (total, done);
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
            Some(bar) => format!("{}, {fed}", page_words(bar)),
            None => fed,
        }
    }

    /// Where a request for `pair` in `d`'s game starts from when this version checked the pair in that game: the
    /// handicap found, and its figures when `d` is fed the way the checked fight was. `None` for a pair unchecked in
    /// that game or a check that could not finish, and for a Stage Dive: a pair's own check is boxing's there
    /// (`checked_game`), and a Stage Dive has no handicap and a Balance of its own.
    pub(super) fn checked_start(&self, pair: &[String; 2], d: &Draft) -> Option<([f64; 2], Option<BalanceStats>)> {
        if d.game == Game::StageDive {
            return None;
        }
        let book = &self.vm.health.book;
        let row = book.get_in(pair, d.game, &self.vm.health.version)?;
        if row.failed.is_some() {
            return None;
        }
        let same = row.fed == self.fed_words(d);
        Some((row.handicap, same.then(|| row.stats.clone())))
    }
}

impl super::ViewModel {
    /// A request's health as the desk shows it: in the game it asks for (it starts in it), [`Self::health_in`]; boxing's
    /// for a pair asked for in a Stage Dive (`checked_game`).
    pub fn health_of(&self, row: &RequestRow) -> Health {
        let game = row.asked_game();
        if let Some(reason) = self.request_left_out(row, game) {
            return Health::CantMake { reason };
        }
        self.health_in(row, checked_game(game))
    }

    /// Why a request can't be made whatever its check says: who of its pair has no moves in `game` (`Self::left_out`), or
    /// what is wrong with the Stage Dive it asks for (`dive_refusal`), whatever the game.
    fn request_left_out(&self, row: &RequestRow, game: Game) -> Option<String> {
        let Pair::Fighters(pair) = &row.pair else {
            return None;
        };
        if row.extra.is_none() {
            self.left_out(pair, game)
        } else {
            dive_refusal(row, self.roster.as_ref())
        }
    }

    /// A request's health in `game`: Can't make, and who is left out, when the game has no moves for its pair (a Stage
    /// Dive request: what is wrong with it); else this version's check of the pair in that game (a Stage Dive request's,
    /// of its match), Checking while it runs. A Bar Fight's is of the page a new one of the pair starts with
    /// ([`Self::start_bar`]).
    pub fn health_in(&self, row: &RequestRow, game: Game) -> Health {
        let bar = match &row.pair {
            Pair::Fighters(pair) => self.start_bar(pair),
            Pair::Missing(_) => self.settings.bar,
        };
        self.health_on(row, game, bar)
    }

    /// [`Self::health_in`] for a Bar Fight with `bar`'s balls a side on its page.
    pub fn health_on(&self, row: &RequestRow, game: Game, bar: BarSettings) -> Health {
        if let Some(reason) = self.request_left_out(row, game) {
            return Health::CantMake { reason };
        }
        let h = &self.health;
        let running = (h.running.as_ref()).map(|pair| (pair, h.running_game, h.running_dive.as_deref()));
        health_in(row, &h.book, running, &h.version, game, bar)
    }
}
