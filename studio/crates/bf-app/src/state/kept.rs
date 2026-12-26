//! What the desk has found for a fight, kept when the fight is left and put back when it comes again, so that a look at
//! something else costs nothing.
//!
//! - **Each game** keeps its own for the pair on the desk: the Mode row turned there and back finds the balance, the
//!   handicap, the fights, the stars, the pick and the captions as they were ([`AppState::set_game`]).
//! - **A Bar Fight's pages** do too: a change of Cover, Note heads or Balls a side starts over, and the page it left is
//!   kept (the last [`PAGES`] of them). "Undo" in the fights panel puts the last one back ([`AppState::undo_page`]), and
//!   so does a page set by hand to what it was.
//!
//! Both are the pair's: a fighter picked or another draft opened forgets them ([`AppState::forget_kept`]).
//!
//! [`Found`] is all that a new generation forgets, in one struct with one place that names its fields
//! ([`AppState::exchange`]): a new generation exchanges what is there for nothing, and a kept fight is exchanged for what
//! is there, so a new field is kept, forgotten and put back, or it does not compile.
//!
//! **The engine** is told of a search that is put back at rest (`Command::KeepSearch`), so that a filter goes through
//! its fights and it stays at rest; one that ran goes on by itself (`AppState::kick`).

use std::collections::BTreeSet;

use bf_core::fightfile::{BarSettings, Game};

use super::fight::start_handicap;
use super::{AppState, BalanceView, Effect, FightKey, MusicKey, idle_shortlist};
use crate::model::draft::CaptionTexts;
use crate::model::shortlist::{SearchState, Shortlist};
use crate::model::story::StoryTag;
use crate::seam::Command;
use crate::widgets::ribbon::RibbonScale;

/// How many pages of a pair's Bar Fight are kept, the newest ones.
const PAGES: usize = 4;

/// What the pair on the desk had besides what it has now.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    /// Its fight in each game that the Mode row left, one a game.
    games: Vec<KeptFight>,
    /// Its Bar Fights on the pages it left, the newest last, each page once.
    pages: Vec<KeptFight>,
}

/// A fight that was left, as it was.
#[derive(Debug)]
struct KeptFight {
    /// What fed it: its fighters in their corners, its game, its page, its tempo, its handicap.
    key: FightKey,
    /// The music its takes were made with.
    music: Option<MusicKey>,
    /// The fight file it was opened from, as TOML (`Draft::base`), if it was.
    base: Option<String>,
    by_hand: bool,
    seed: Option<u64>,
    captions: CaptionTexts,
    captions_edited: bool,
    /// A Stage Dive's two dials (`DiveDraft::pace`, `DiveDraft::home`), which every change of the fight forgets.
    dials: (f64, Vec<f64>),
    /// The lead changes that its Bar Fights had to have to fit (`FilterSpec::bar_lead_changes`).
    lead_changes: u32,
    found: Found,
}

/// What the desk has found for a fight, and what the owner marked in it: all that a new generation forgets.
#[derive(Clone, Debug)]
pub(super) struct Found {
    waiting: bool,
    balance: BalanceView,
    balance_stopped: bool,
    balance_failed: bool,
    shortlist: Shortlist,
    failed_fits: Vec<(u64, String)>,
    pub(super) marks: Marks,
}

/// The part of [`Found`] that stays while the match-up does: what the owner marked, and how its fights are shown.
#[derive(Clone, Debug, Default)]
pub(super) struct Marks {
    ribbon: RibbonScale,
    ribbon_fixed: bool,
    stars: BTreeSet<u64>,
    tag: Option<StoryTag>,
    starred_only: bool,
    /// The filter "This ability lands": a move of one of these two, in this game.
    ability: Option<String>,
}

impl Found {
    /// Nothing found yet.
    pub(super) fn nothing(workers: usize) -> Found {
        Found {
            waiting: false,
            balance: BalanceView::default(),
            balance_stopped: false,
            balance_failed: false,
            shortlist: idle_shortlist(workers),
            failed_fits: Vec::new(),
            marks: Marks::default(),
        }
    }
}

impl AppState {
    /// Puts `next` where the desk holds what it has found, and gives back what was there: the one list of what that is.
    pub(super) fn exchange(&mut self, next: Found) -> Found {
        use std::mem::replace;
        let Found {
            waiting,
            balance,
            balance_stopped,
            balance_failed,
            shortlist,
            failed_fits,
            marks,
        } = next;
        let vm = &mut self.vm;
        Found {
            waiting: replace(&mut vm.waiting, waiting),
            balance: replace(&mut vm.balance, balance),
            balance_stopped: replace(&mut self.balance_stopped, balance_stopped),
            balance_failed: replace(&mut self.balance_failed, balance_failed),
            shortlist: replace(&mut vm.shortlist, shortlist),
            failed_fits: replace(&mut vm.failed_fits, failed_fits),
            marks: self.exchange_marks(marks),
        }
    }

    /// [`Self::exchange`] for the marks alone.
    pub(super) fn exchange_marks(&mut self, next: Marks) -> Marks {
        use std::mem::replace;
        let Marks {
            ribbon,
            ribbon_fixed,
            stars,
            tag,
            starred_only,
            ability,
        } = next;
        let vm = &mut self.vm;
        Marks {
            ribbon: replace(&mut vm.ribbon, ribbon),
            ribbon_fixed: replace(&mut self.ribbon_fixed, ribbon_fixed),
            stars: replace(&mut vm.desk.stars, stars),
            tag: replace(&mut vm.desk.tag, tag),
            starred_only: replace(&mut vm.desk.starred_only, starred_only),
            ability: replace(&mut vm.filters.ability, ability),
        }
    }

    /// The desk's fight as it stands, with a copy of what was found for it. `None` before the roster is here.
    fn fight_as_it_is(&mut self) -> Option<KeptFight> {
        let key = self.fight_key()?;
        let there = self.exchange(Found::nothing(0));
        let found = there.clone();
        self.exchange(there);
        let d = &self.vm.draft;
        Some(KeptFight {
            key,
            music: self.music.clone(),
            base: d.base.clone(),
            by_hand: self.by_hand,
            seed: d.seed,
            captions: d.captions.clone(),
            captions_edited: d.captions_edited,
            dials: (d.dive.pace, d.dive.home.clone()),
            lead_changes: self.vm.filters.bar_lead_changes(),
            found,
        })
    }

    /// Another pair, or another draft: what was kept for the one before is not its.
    pub(super) fn forget_kept(&mut self) {
        self.kept = Kept::default();
        self.vm.desk.page_before = None;
    }

    /// The corners changed over: the games come back with them changed over ([`Self::reopen`]), and the pages' fights
    /// were the other order's.
    pub(super) fn forget_pages(&mut self) {
        self.kept.pages.clear();
        self.vm.desk.page_before = None;
    }

    /// The recipe's Mode row: the game the video is. Another game is another match-up of the pair (`refeed` describes
    /// it again). Each game keeps its own balance, handicap, fights, stars, pick and captions for the pair on the desk:
    /// the one that is left is kept as it is, and the other comes back as it was left ([`Self::reopen`]), a fight file
    /// that was opened too (ruling R56).
    ///
    /// A game the pair has not been in yet starts as when a fighter is picked: the handicap where the pair starts in
    /// that game ([`start_handicap`]), balanced, never measured at a handicap found or set for the other game and kept
    /// (`keeps_handicap`), and with no base, so its file is never written over the other game's. A Bar Fight takes the
    /// page a new one starts with (`ViewModel::start_bar`), a Stage Dive another ready stage (`AppState::new_stage`).
    /// Everything else the owner chose stays: the music, the arena.
    ///
    /// The pair stays in its corners, also when the new game has no moves for one of them (ruling R94): the desk then
    /// says so and starts nothing (`begin_generation`).
    pub(super) fn set_game(&mut self, game: Game, fx: &mut Vec<Effect>) {
        if game == self.vm.draft.game {
            return;
        }
        if let Some(left) = self.fight_as_it_is() {
            self.kept.games.retain(|other| other.key.game != left.key.game);
            self.kept.games.push(left);
        }
        if let Some(at) = self.kept.games.iter().position(|kept| kept.key.game == game) {
            let kept = self.kept.games.remove(at);
            return self.reopen(kept, fx);
        }
        let even = [1.0, 1.0];
        let handicap = (self.vm.roster.as_ref()).map_or(even, |r| start_handicap(r, &self.vm.draft.fighters, game));
        let page = (game == Game::BarFight).then(|| self.vm.start_bar(&self.vm.draft.fighters));
        if game == Game::StageDive {
            let mut dive = self.vm.draft.dive.clone();
            self.new_stage(&mut dive);
            self.vm.draft.dive = dive;
        }
        let d = &mut self.vm.draft;
        d.bar = page.unwrap_or(d.bar);
        d.base = None;
        d.game = game;
        d.handicap = handicap;
        self.by_hand = false;
        self.held = false;
    }

    /// A Bar Fight's page changes to `next`: what was found on the page it leaves is kept, and the new page starts with
    /// no star, as a star is a fight's. A page nothing was found on, as each step of a drag is, is not kept.
    pub(super) fn leave_page(&mut self) {
        if self.vm.shortlist.fits_total == 0 && self.vm.draft.seed.is_none() {
            return;
        }
        let Some(left) = self.fight_as_it_is().filter(|left| left.key.bar.is_some()) else {
            return;
        };
        self.vm.desk.page_before = left.key.bar;
        self.kept.pages.retain(|page| page.key.bar != left.key.bar);
        self.kept.pages.push(left);
        if self.kept.pages.len() > PAGES {
            self.kept.pages.remove(0);
        }
        self.vm.desk.stars.clear();
        self.vm.desk.starred_only = false;
    }

    /// The page was set to `bar` and let go of: when it is one that was kept, it comes back with all that was found on
    /// it, and nothing starts over.
    pub(super) fn page_again(&mut self, bar: BarSettings, fx: &mut Vec<Effect>) {
        if let Some(at) = self.kept.pages.iter().position(|page| page.key.bar == Some(bar)) {
            let page = self.kept.pages.remove(at);
            self.reopen_page(page, fx);
        }
    }

    /// The fights panel's "Undo": the page before the last change, with all that was found on it. The page it leaves is
    /// kept, as any page that is left.
    pub(super) fn undo_page(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.draft.game != Game::BarFight {
            return;
        }
        let Some(page) = self.kept.pages.pop() else {
            return;
        };
        self.leave_page();
        self.reopen_page(page, fx);
    }

    /// `page` stands on the desk again. The captions are the pair's, not a page's: they stay as they are.
    fn reopen_page(&mut self, page: KeptFight, fx: &mut Vec<Effect>) {
        self.vm.desk.page_before = None;
        let d = &self.vm.draft;
        let page = KeptFight {
            captions: d.captions.clone(),
            captions_edited: d.captions_edited,
            ..page
        };
        self.reopen(page, fx);
    }

    /// A kept fight, on the desk again as it was: its game, page, base, handicap, seed and captions, its handicap kept
    /// as it was (by hand or by the file: measured, never balanced away). The fighters stay in the corners they are in
    /// now: changed over meanwhile, each one's handicap goes along, as a swap in its game leaves it. Its seed, and what
    /// was found for it, come back only while what feeds the fight is still the same (the corners, tempo and music), as a
    /// change of any of them drops them in its game too: then it is measured again.
    ///
    /// Another game is a new generation of another match-up, described again; another page is one of the same.
    fn reopen(&mut self, kept: KeptFight, fx: &mut Vec<Effect>) {
        let mut d = self.vm.draft.clone();
        let [left, right] = kept.key.handicap;
        d.game = kept.key.game;
        d.bar = kept.key.bar.unwrap_or(d.bar);
        d.handicap = if d.fighters == kept.key.fighters {
            [left, right]
        } else {
            [right, left]
        };
        d.base = kept.base;
        d.captions = kept.captions;
        d.captions_edited = kept.captions_edited;
        let same = self.key_of(&d).as_ref() == Some(&kept.key);
        d.seed = kept.seed.filter(|_| same);
        d.dive.undial();
        if same {
            (d.dive.pace, d.dive.home) = kept.dials;
        }
        let seed = d.seed;
        let new_game = d.game != self.vm.draft.game;
        let new_balls = d.bar.balls != self.vm.draft.bar.balls;
        self.vm.draft = d;
        self.fed = self.fight_key();
        self.begin_generation(new_game, seed, fx);
        self.by_hand = kept.by_hand;
        self.held = false;
        if new_balls && !new_game {
            self.redraw_card(fx);
        }
        let music = self.music_key();
        if same {
            let mut found = kept.found;
            // a take that failed did so with the music of then
            if kept.music.as_ref() != Some(&music) {
                found.failed_fits.clear();
            }
            self.put_back(found, kept.lead_changes, fx);
        }
        self.music = Some(music);
        self.ask_take(fx);
    }

    /// What was found for the fight that the draft is again. The engine's work on it ended when it was left: a balance
    /// starts again, a search that ran goes on where it was (`kick`), and so does one whose Bar Fights had to have other
    /// lead changes (`lead_changes`) than the filters ask for now. A search at rest stays at rest, and the engine is told
    /// of it.
    fn put_back(&mut self, mut found: Found, lead_changes: u32, fx: &mut Vec<Effect>) {
        found.balance.running = None;
        found.balance.measuring = false;
        let other_sheet = self.vm.draft.game == Game::BarFight && lead_changes != self.vm.filters.bar_lead_changes();
        if found.shortlist.state == SearchState::Searching || other_sheet {
            found.shortlist.state = SearchState::Idle;
        }
        self.exchange(found);
        let list = &self.vm.shortlist;
        if matches!(list.state, SearchState::Stopped | SearchState::Full) && self.can_ask() {
            fx.push(Effect::Send(Command::KeepSearch {
                r#gen: self.generation,
                draft: self.vm.draft.clone(),
                filters: self.vm.filters.clone(),
                checked: list.checked,
            }));
        }
    }
}
