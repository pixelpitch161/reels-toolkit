//! The fight request list as the state keeps it (UF1).
//!
//! - It is fetched through the upkeep (`seam::upkeep`, from the request branch on GitHub) at start, every
//!   [`REFRESH_EVERY`] seconds and on "Refresh", one fetch at a time; `poll_requests` runs from `poll_upkeep`, after
//!   every action and event and once a frame.
//! - A good answer replaces the rows and, when it differs from the list shown, is saved (`Effect::SaveRequests`). A
//!   failure, or text that is not the list, keeps the rows and sets `problem`, with a notice only when it is of
//!   another kind than the last failure's (`failure_kind`), whatever git's own words in it.
//! - The rows are read against the roster, so a list that comes before the roster is shown once it arrives.
//! - `StartRequest` opens a new draft for a request in the game it asks for (`RequestRow::asked_game`), `StartRequestIn`
//!   in the one picked: the one picking its pair makes (`request_draft`), with the request's handles, comment, pick and
//!   count, at the handicap its pair's health check found (`health.rs`). A request that asks for teams, a Free For All or
//!   a stage starts as that Stage Dive (`dive_request`). The desk's Mode turns with it, before anything is measured.
//!   `NextRequest` starts the first open one that can start and is not Can't make.
//!   Whether a request is open, made or done follows the history (`model::requests::state_of`).

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use bf_core::fightfile::Game;

use super::fight::{first_bass_of, pair_start};
use super::{AppState, Effect};
use crate::model::Notice;
use crate::model::draft::{DiveDraft, Draft, Kind, Request};
use crate::model::history::History;
use crate::model::requests::{
    Answers, AskedKind, Extra, Pair, RequestKind, RequestRow, RequestState, can_start, check_list, parse_requests,
};
use crate::model::stages::StageChoice;

/// How often the list is fetched again, in seconds.
pub const REFRESH_EVERY: u64 = 1_800;

/// Which requests the Requests drawer lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RequestFilter {
    /// Requests not posted yet whose two fighters are in the app.
    #[default]
    CanMake,
    /// Requests for a fighter the app does not have yet.
    NotInApp,
    /// Requests that are not one-on-one fights.
    OtherIdeas,
    /// Requests whose video was posted.
    Done,
}

impl RequestFilter {
    /// Every filter, in the order the drawer shows them.
    pub const ALL: [RequestFilter; 4] = [
        RequestFilter::CanMake,
        RequestFilter::NotInApp,
        RequestFilter::OtherIdeas,
        RequestFilter::Done,
    ];
}

/// The request list as the desk shows it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RequestsView {
    /// The rows, in the list's own order (most asked first).
    pub rows: Vec<RequestRow>,
    /// When the list shown was fetched (for the copy saved by an earlier start: when it was saved), in seconds since
    /// 1970 UTC.
    pub fetched: Option<u64>,
    /// Why the last fetch failed, in words; `None` once one succeeds.
    pub problem: Option<String>,
    /// How many rows of the list could not be read.
    pub skipped: usize,
    pub filter: RequestFilter,
    pub search: String,
    /// The row open in the drawer.
    pub selected: Option<usize>,
}

/// Which filter a row is listed under: Done once its video is ticked Uploaded, else Other ideas for a request
/// that is not a one-on-one fight, else Not in the app yet when a name is not a fighter, else Can make (Made rows
/// too: they stay until ticked).
pub fn filter_of(row: &RequestRow, answers: &Answers<'_>) -> RequestFilter {
    if matches!(answers.state_of(row), RequestState::Done { .. }) {
        RequestFilter::Done
    } else if row.kind == RequestKind::OtherIdea {
        RequestFilter::OtherIdeas
    } else if matches!(row.pair, Pair::Missing(_)) {
        RequestFilter::NotInApp
    } else {
        RequestFilter::CanMake
    }
}

/// Whether `row` matches the search `needle` (any case): a part of its fight as written, of a fighter's roster or
/// shown name (everybody a Stage Dive request names), of a handle (with or without its "@"), or of what they said
/// ("bar fight"). An empty search matches every row.
pub fn matches_search(row: &RequestRow, needle: &str) -> bool {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let bare = needle.trim_start_matches('@');
    let mut words: Vec<String> = vec![row.fight.to_lowercase()];
    if let Pair::Fighters(pair) = &row.pair {
        for name in pair.iter().chain(&row.extra.names()) {
            words.push(name.to_lowercase());
            words.push(crate::wording::display_name(name).to_lowercase());
        }
    }
    let in_words = words.iter().any(|w| w.contains(&needle));
    in_words
        || row.asks.iter().any(|a| {
            let handle = a.handle.to_lowercase();
            handle.contains(&needle)
                || (!bare.is_empty() && handle.trim_start_matches('@').contains(bare))
                || a.said.to_lowercase().contains(&needle)
        })
}

impl RequestsView {
    /// The rows the drawer lists (indexes into `rows`): those under the filter that match the search, most asked
    /// first (rows asked by as many people keep the list's order).
    pub fn listed(&self, history: &History) -> Vec<usize> {
        let answers = Answers::of(history);
        let mut at: Vec<usize> = (0..self.rows.len())
            .filter(|&i| {
                let row = &self.rows[i];
                filter_of(row, &answers) == self.filter && matches_search(row, &self.search)
            })
            .collect();
        at.sort_by_key(|&i| std::cmp::Reverse(self.rows[i].people));
        at
    }

    /// How many rows each of [`RequestFilter::ALL`] holds, in its order, whatever the search.
    pub fn counts(&self, history: &History) -> [usize; 4] {
        let answers = Answers::of(history);
        let of: Vec<RequestFilter> = self.rows.iter().map(|row| filter_of(row, &answers)).collect();
        RequestFilter::ALL.map(|filter| of.iter().filter(|f| **f == filter).count())
    }
}

/// The request fields a draft started from `row` carries: the row's fight, every handle, the example comment (else
/// the first ask's words) and its pick, and how many asked (`StartRequest`, the autopilot's run).
pub fn request_of(row: &RequestRow) -> Request {
    let shown = if row.example.trim().is_empty() {
        row.asks.first().map(|a| a.said.clone()).unwrap_or_default()
    } else {
        row.example.clone()
    };
    let pick = row
        .asks
        .iter()
        .find(|a| a.said.trim() == shown.trim())
        .and_then(|a| a.pick);
    Request {
        by: row
            .asks
            .iter()
            .map(|a| a.handle.as_str())
            .filter(|h| !h.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        comment: shown,
        pick,
        count: (row.people > 0).then_some(row.people),
        fight: Some(row.fight.clone()),
    }
}

/// How long ago `then` was at `now` (seconds since 1970 UTC), in words: "just now", "5 minutes ago", "3 hours
/// ago", "2 days ago"; a time after `now` is "just now".
pub fn ago(then: u64, now: u64) -> String {
    let secs = now.saturating_sub(then);
    let (n, one, many) = match secs {
        0..60 => return "just now".to_string(),
        60..3_600 => (secs / 60, "minute", "minutes"),
        3_600..86_400 => (secs / 3_600, "hour", "hours"),
        _ => (secs / 86_400, "day", "days"),
    };
    format!("{} ago", crate::wording::plural(n, one, many))
}

/// The time in seconds since 1970 UTC: the PC's, or a test's.
#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> u64 + Send + Sync>);

impl Clock {
    pub fn new(now: impl Fn() -> u64 + Send + Sync + 'static) -> Clock {
        Clock(Arc::new(now))
    }

    /// The PC's clock.
    pub fn system() -> Clock {
        Clock::new(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()))
    }

    pub fn now(&self) -> u64 {
        (self.0)()
    }
}

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Clock")
    }
}

/// What kind of failure a failed fetch was, so a notice is given once for each kind: git's own words in it (a
/// changing figure such as "after 21045 ms") never make a new one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FailureKind {
    /// Git could not fetch the branch (no network, GitHub not answering, git too slow).
    NotFetched,
    /// GitHub has no request branch yet.
    NoBranch,
    /// The branch holds no requests.json.
    NoFile,
    /// What came is not the list.
    NotTheList,
    /// There is no copy of the source, and git could not make one.
    NoCopy,
    /// The copy of the source is not the app's own.
    NotOwnCopy,
    /// Another copy of the app is using the copy of the source.
    AnotherCopy,
    /// Any other failure: its words.
    Other(String),
}

/// The kind of the failure `why` (the words the upkeep gave).
pub(super) fn failure_kind(why: &str) -> FailureKind {
    use crate::update::git::{NO_COPY, NO_REQUEST_BRANCH, NO_REQUEST_FILE, NOT_OWN_COPY, REQUESTS_NOT_FETCHED};
    match why {
        _ if why.starts_with(REQUESTS_NOT_FETCHED) => FailureKind::NotFetched,
        _ if why.starts_with(NO_COPY) => FailureKind::NoCopy,
        NO_REQUEST_BRANCH => FailureKind::NoBranch,
        NO_REQUEST_FILE => FailureKind::NoFile,
        crate::model::requests::NOT_THE_LIST => FailureKind::NotTheList,
        crate::update::ANOTHER_COPY => FailureKind::AnotherCopy,
        _ if why.contains(NOT_OWN_COPY) => FailureKind::NotOwnCopy,
        _ => FailureKind::Other(why.to_string()),
    }
}

/// What the state remembers about fetching the list.
#[derive(Debug, Default)]
pub(super) struct Fetching {
    /// The list's text as last taken, read again when the roster arrives.
    text: Option<String>,
    /// When the last fetch was asked for; `None`: never, so the next poll asks.
    asked: Option<u64>,
    /// A fetch was asked for and has not been answered.
    waiting: bool,
    /// "Refresh" was asked for.
    refresh: bool,
    /// The newest of the upkeep's answers taken.
    seen: u64,
    /// The kind of the last failure a notice was given for (`failure_kind`).
    said: Option<FailureKind>,
}

impl Fetching {
    /// A new upkeep starts afresh: its first poll fetches, and its answers are numbered from 1 again.
    pub(super) fn new_upkeep(&mut self) {
        self.asked = None;
        self.waiting = false;
        self.seen = 0;
    }
}

impl AppState {
    /// Sets the clock the request list's times come from (tests; the PC's otherwise).
    pub fn set_clock(&mut self, clock: Clock) {
        self.clock = clock;
    }

    /// The effects a poll gave outside `dispatch` and `apply` (a list to save), for the caller to carry out; the
    /// next `dispatch` or `apply` gives them too.
    pub fn take_later(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.later)
    }

    /// The copy an earlier start saved (`store::requests::load_requests`), shown until a fetch answers: not when one
    /// already has, nor when it is not the list.
    pub fn show_saved_requests(&mut self, text: String, saved: u64) {
        if self.vm.requests.fetched.is_some() || check_list(&text).is_err() {
            return;
        }
        self.requests.text = Some(text);
        self.vm.requests.fetched = Some(saved);
        self.read_requests();
    }

    /// Asks for the list when a fetch is due (at start, `REFRESH_EVERY` after the last, or after "Refresh") and no
    /// other is waiting, then takes the upkeep's answer if there is a new one. `now` is in seconds since 1970 UTC; a
    /// clock that went back fetches at once.
    pub fn poll_requests(&mut self, now: u64) {
        let r = &self.requests;
        let due = r.refresh || r.asked.is_none_or(|at| now < at || now - at >= REFRESH_EVERY);
        if due && !r.waiting && !super::upkeep::closing(&self.vm) {
            self.requests.asked = Some(now);
            self.requests.refresh = false;
            self.requests.waiting = true;
            self.upkeep.fetch_requests();
        }
        let Some((n, answer)) = self.upkeep.requests(self.requests.seen) else {
            return;
        };
        self.requests.seen = n;
        self.requests.waiting = false;
        match answer.and_then(|text| check_list(&text).map(|()| text)) {
            Ok(text) => {
                if self.requests.text.as_deref() != Some(text.as_str()) {
                    self.later.push(Effect::SaveRequests(text.clone()));
                    self.requests.text = Some(text);
                    self.read_requests();
                }
                self.vm.requests.fetched = Some(now);
                self.vm.requests.problem = None;
                self.requests.said = None;
            }
            Err(why) => {
                let kind = failure_kind(&why);
                if self.requests.said.as_ref() != Some(&kind) {
                    self.vm.notices.push(Notice { text: why.clone() });
                    self.requests.said = Some(kind);
                }
                self.vm.requests.problem = Some(why);
            }
        }
    }

    /// The rows of the list's text, read against the roster (none until it arrives); the open row stays open when
    /// the new list still has it.
    pub(super) fn read_requests(&mut self) {
        let (Some(text), Some(roster)) = (self.requests.text.as_deref(), self.vm.roster.as_ref()) else {
            return;
        };
        let Ok((rows, skipped)) = parse_requests(text, roster) else {
            return;
        };
        let view = &mut self.vm.requests;
        let open = view.selected.and_then(|i| view.rows.get(i)).map(|r| r.fight.clone());
        view.selected = open.and_then(|fight| rows.iter().position(|r| r.fight == fight));
        view.rows = rows;
        view.skipped = skipped;
    }

    /// `RequestSearch`: the drawer's search; the open row closes when the search hides it.
    pub(super) fn request_search(&mut self, text: String) {
        self.vm.requests.search = text;
        self.keep_selection_listed();
    }

    /// `FilterRequests`: the drawer's filter; the open row closes when the filter hides it.
    pub(super) fn filter_requests(&mut self, filter: RequestFilter) {
        self.vm.requests.filter = filter;
        self.keep_selection_listed();
    }

    /// `SelectRequest(i)`: opens row `i` of the list in the drawer (no work starts); a row the drawer does not list
    /// changes nothing.
    pub(super) fn select_request(&mut self, i: usize) {
        if self.vm.requests.listed(&self.vm.history).contains(&i) {
            self.vm.requests.selected = Some(i);
        }
    }

    /// Closes the open row when the drawer no longer lists it, so Enter never starts a row that is not shown.
    fn keep_selection_listed(&mut self) {
        let listed = self.vm.requests.listed(&self.vm.history);
        if self.vm.requests.selected.is_some_and(|i| !listed.contains(&i)) {
            self.vm.requests.selected = None;
        }
    }

    /// `RefreshRequests`: fetch now (once the fetch on its way, if any, has answered).
    pub(super) fn refresh_requests(&mut self) {
        self.requests.refresh = true;
    }

    /// The draft that starting the pair `pair` in `game` makes: the current draft with these two fighters in that
    /// game, as picking them would start them (`pair_start`'s rules: the kit pair's handicap in that game, the bass,
    /// the theme they can play), with no seed and no request; and the notice the theme change gives, if any.
    fn paired_draft(&self, pair: &[String; 2], game: Game) -> (Draft, Option<String>) {
        let mut d = self.vm.draft.clone();
        d.game = game;
        d.fighters = pair.clone();
        d.handicap = [1.0, 1.0];
        d.base = None;
        d.captions_edited = false;
        d.seed = None;
        d.request = Request::default();
        let Some(roster) = self.vm.roster.as_ref() else {
            return (d, None);
        };
        d.bass = first_bass_of(roster, &d);
        let notice = pair_start(roster, &mut d);
        // a Stage Dive keeps its kind, its numbers and its stage, and nobody of the fight before
        d.dive.new_pair(pair, &self.pool(), d.music_seed);
        d.dive.settle(d.music_seed);
        // a new video: Settings' show choices, and a rematch's look (US21)
        self.rematch_look(&mut d);
        (d, notice)
    }

    /// The draft that starting the pair `pair` in `game` makes (see `paired_draft`): Task 7's health check measures it,
    /// so a checked handicap is the one the desk uses, and the autopilot makes its pairs from it.
    pub fn request_draft(&self, pair: &[String; 2], game: Game) -> Draft {
        self.paired_draft(pair, game).0
    }

    /// `StartRequest(i)`: a new draft for row `i` when it can start (`can_start`: two different fighters in the app, and
    /// for a Stage Dive request nothing `dive_refusal` names), in the game it asks for (`RequestRow::asked_game`), or in
    /// `game` (`StartRequestIn`): the request names the row's fight, every handle, the example comment (else the first
    /// ask's words) and its pick, and how many asked. A Stage Dive request sets the desk to the match it asks for
    /// (`dive_request`). The row is the one open in the drawer, and the Requests drawer closes over the fights.
    pub(super) fn start_request(&mut self, i: usize, game: Option<Game>, fx: &mut Vec<Effect>) {
        let Some(row) = self.vm.requests.rows.get(i).cloned() else {
            return;
        };
        let Pair::Fighters(pair) = &row.pair else {
            return;
        };
        if !can_start(&row, self.vm.roster.as_ref()) || self.vm.roster.is_none() {
            return;
        }
        // its own game from the start, so nothing is balanced for another one first
        let game = game.unwrap_or_else(|| row.asked_game());
        let (mut draft, notice) = self.paired_draft(pair, game);
        let checked = if row.extra.is_none() {
            // A pair this version checked starts at the handicap found, with its figures when fed the same
            // (`health.rs`).
            self.checked_start(pair, &draft)
        } else {
            let roll = self.next_roll();
            dive_request(&mut draft, &row.extra, &self.pool(), roll);
            None
        };
        if draft.game == Game::StageDive && row.extra.stage.is_none() {
            self.new_stage(&mut draft.dive);
        }
        if let Some((handicap, _)) = &checked {
            draft.handicap = *handicap;
        }
        draft.request = request_of(&row);
        self.vm.requests.selected = Some(i);
        // Started from the Requests drawer (Enter, "Make this fight", a drag, N): it closes, so the fight cards show
        // and the next Enter is a fight's, never this request again.
        if self.vm.desk.drawer == Some(crate::model::desk::Drawer::Requests) {
            self.vm.desk.drawer = None;
        }
        if let Some(text) = notice {
            self.vm.notices.push(Notice { text });
        }
        self.open_draft(draft, fx);
        if let Some((_, Some(stats))) = checked {
            self.adopt_numbers(stats, fx);
        }
    }

    /// `NextRequest`: starts the request the To post panel names as next (`post::next_request`), if there is one.
    pub(super) fn next_request(&mut self, fx: &mut Vec<Effect>) {
        if let Some(i) = super::post::next_request(&self.vm) {
            self.start_request(i, None, fx);
        }
    }
}

/// What the Stage Dive request `extra` asks for, on `draft`: Stage Dive with no handicap, the kind of fight it names (for
/// one that names none, One on one or Teams as `draft` has them), the fighters it names, and its stage. Whoever a Free For
/// All still needs comes from `pool`, by the dice of `roll`.
pub(super) fn dive_request(draft: &mut Draft, extra: &Extra, pool: &[String], roll: u64) {
    if extra.is_none() {
        return;
    }
    draft.game = Game::StageDive;
    draft.handicap = [1.0, 1.0];
    let (pair, d) = (&draft.fighters, &mut draft.dive);
    d.new_pair(pair, &[], roll);
    match &extra.fight {
        AskedKind::Any if d.kind == Kind::FreeForAll => d.kind = Kind::Teams,
        AskedKind::Any => {}
        AskedKind::Duel => d.kind = Kind::Duel,
        AskedKind::Teams { a_side, mates } => {
            d.kind = Kind::Teams;
            d.a_side = *a_side;
            d.mates = mates.clone();
        }
        AskedKind::FreeForAll(others) => {
            d.kind = Kind::FreeForAll;
            d.players = match others.len() {
                0 => DiveDraft::default().players,
                n => u8::try_from(n + 2).unwrap_or(u8::MAX),
            };
            d.others = others.clone();
        }
    }
    if let Some(key) = extra.stage {
        d.stage = StageChoice::of_key(key);
    }
    d.fill_up(pair, pool, roll);
    d.settle(roll);
}
