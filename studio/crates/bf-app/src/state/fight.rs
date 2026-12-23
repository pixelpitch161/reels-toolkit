//! The draft and what feeds the fight: the game, the fighters, the tempo, the handicap and the music settings, the
//! balance run, the captions, and the one place where a new generation begins (`AppState::settle`), which also starts
//! the fight's background work as soon as both corners are filled (`AppState::kick`, US3).
//!
//! A pair whose game has no moves for one of its fighters (`ViewModel::no_moves`) stays in its corners and gets no work:
//! the sentence about it is `ViewModel::fight_problem` from the moment its generation begins, so nothing is asked of the
//! engine but the description (ruling R94).

use std::collections::BTreeSet;

use bf_core::fightfile::{BALLS, BarSettings, DiveSettings, Game};

use super::{AppState, BalanceView, Effect, FightKey, MusicKey, TakeView, TuningAsk, idle_shortlist};
use crate::model::Platform;
use crate::model::balance::{BalanceStats, DiveBalance};
use crate::model::draft::{CaptionTexts, Draft, FighterTuning};
use crate::model::health::{self, Health};
use crate::model::roster::Roster;
use crate::model::shortlist::{FilterSpec, SearchState, Shortlist};
use crate::model::story::StoryTag;
use crate::model::take::PlayerCmd;
use crate::seam::Command;
use crate::widgets::ribbon::RibbonScale;

/// The lowest and highest damage multiplier.
const HANDICAP: (f64, f64) = (0.05, 12.0);
/// A Bar Fight's Cover and Mix are set in twentieths, the Page row's sliders' steps (ruling R45).
const SHARE_STEPS: f64 = 20.0;

/// Who a Stage Dive is between beyond its pair: the kind of fight and every side's fighters. Another of either is another
/// match-up, described again like other fighters.
fn line_up(dive: &DiveSettings) -> (&str, &[Vec<String>]) {
    (&dive.kind, &dive.sides)
}

/// The pair's fight in a game that the Mode row left: flipping back brings it back as it was (`AppState::set_game`).
/// An opened fight file is kept so (ruling R56), and any fight whose pair the next game has no moves for (ruling R94).
#[derive(Debug)]
pub(crate) struct KeptFight {
    /// What fed it: its fighters in their corners, its game, its handicap.
    key: FightKey,
    /// The fight file it was opened from, as TOML (`Draft::base`), if it was.
    base: Option<String>,
    by_hand: bool,
    seed: Option<u64>,
    captions: CaptionTexts,
    captions_edited: bool,
    /// A Stage Dive's two dials (`DiveDraft::pace`, `DiveDraft::home`), which every change of the fight forgets.
    dials: (f64, Vec<f64>),
    /// What the desk had found for it, when the pair was left with no moves: that flip starts nothing over.
    found: Option<Box<Found>>,
}

/// What the desk has found for a fight, and what the owner marked in it: all that a new generation forgets.
#[derive(Debug)]
struct Found {
    waiting: bool,
    stats: Option<BalanceStats>,
    /// A Stage Dive's Balance, in place of `stats`.
    dive: Option<DiveBalance>,
    balance_stopped: bool,
    balance_failed: bool,
    shortlist: Shortlist,
    /// The filters the shortlist went through.
    filters: FilterSpec,
    failed_fits: Vec<(u64, String)>,
    ribbon: RibbonScale,
    ribbon_fixed: bool,
    stars: BTreeSet<u64>,
    tag: Option<StoryTag>,
    starred_only: bool,
}

impl AppState {
    /// The one place every action and event goes through, at its end (and wherever an action must ask the engine
    /// something about the fight it has just made): `refeed`, then `kick`. Calling it again with nothing changed
    /// does nothing.
    pub(crate) fn settle(&mut self, fx: &mut Vec<Effect>) {
        self.refeed(fx);
        self.kick(fx);
    }

    /// When what feeds the fight differs from what fed the current generation, a new generation begins: another
    /// game counts as other fighters do, so the match-up is described again, and as the drafted captions name the
    /// game (BAR FIGHT, #barfight), the new game's take the place of edited ones. A Stage Dive's other kind of match
    /// or other fighters in its places count as other fighters too, and so does any change to a Stage Dive whose
    /// description found a problem (its start or counts may be what did not fit). A Bar Fight's card, its line-up
    /// card, shows each side's balls, so another Balls a side draws it again (Task 20's decision 4). When only the
    /// music settings changed and a seed is chosen, a new take of that seed is asked for.
    ///
    /// A Stage Dive's two dials are its Balance's: a change of the fight forgets them, and once Balance has set them the
    /// draft has them whatever its match went through meanwhile.
    pub(crate) fn refeed(&mut self, fx: &mut Vec<Effect>) {
        let Some(key) = self.fight_key() else {
            return;
        };
        if self.fed.as_ref() != Some(&key) {
            let new_game = self.fed.as_ref().is_some_and(|fed| fed.game != key.game);
            let new_matchup = new_game
                || self.fed.as_ref().is_none_or(|fed| {
                    fed.fighters != key.fighters
                        || fed.dive.as_ref().map(line_up) != key.dive.as_ref().map(line_up)
                        // a Stage Dive the description refused (a start or counts that do not fit) is asked again
                        // once its settings change, as only the description lifts the problem
                        || (self.vm.fight_problem.is_some() && fed.dive != key.dive)
                });
            let new_balls = !new_matchup
                && self
                    .fed
                    .as_ref()
                    .is_some_and(|fed| fed.bar.map(|b| b.balls) != key.bar.map(|b| b.balls));
            if new_game {
                self.vm.draft.captions_edited = false;
            }
            self.vm.draft.dive.undial();
            self.fed = Some(key);
            self.begin_generation(new_matchup, None, fx);
            if new_balls {
                self.redraw_card(fx);
            }
        }
        if let Some(found) = &self.vm.balance.dive {
            let d = &mut self.vm.draft.dive;
            (d.pace, d.home) = (found.pace, found.home.clone());
        }
        let music = self.music_key();
        if self.music.as_ref() != Some(&music) {
            let had = self.music.replace(music).is_some();
            self.vm.failed_fits.clear();
            if had && self.vm.draft.seed.is_some() {
                self.ask_take(fx);
            }
        }
    }

    /// A whole new draft (the roster's starting draft, or a fight file that was opened): always a new generation,
    /// as if the fighters had changed, even when it feeds the same fight as the draft before, so the fighters are
    /// described again and everything found or asked for before is dropped. The draft's own seed is kept; the
    /// caller asks for its take (`ask_take`) when it has one. Task 12 calls this for `Event::FightOpened`. The fights
    /// kept aside for the other games (`set_game`) are forgotten: this is another match-up.
    pub(super) fn open_draft(&mut self, draft: Draft, fx: &mut Vec<Effect>) {
        let seed = draft.seed;
        self.vm.draft = draft;
        self.by_hand = false;
        self.kept.clear();
        self.fed = self.fight_key();
        if self.fed.is_none() {
            return;
        }
        self.begin_generation(true, seed, fx);
        // The take, if any, is the caller's to ask for, so `settle` must not ask for one as a music change.
        self.music = Some(self.music_key());
    }

    /// What feeds the fight (§4): the two fighters in order, the game (and a Bar Fight's or a Stage Dive's
    /// settings), the bars it is played at and the handicap; and in boxing or a Stage Dive, when either fighter's
    /// notes are its weapon, the theme (it gives the key and the chord loops), the chord loop and the music seed
    /// (ruling M2-R14). `None` until the roster arrives.
    pub(crate) fn fight_key(&self) -> Option<FightKey> {
        self.key_of(&self.vm.draft)
    }

    /// What feeds the fight of the draft `d` (see `fight_key`); the health lane compares a request's draft with the
    /// one its pair was checked with.
    pub(crate) fn key_of(&self, d: &Draft) -> Option<FightKey> {
        let roster = self.vm.roster.as_ref()?;
        let notes_are_a_weapon = d.fighters.iter().any(|name| {
            roster
                .fighters
                .iter()
                .find(|f| &f.name == name)
                .is_some_and(|f| f.music_feeds_fight)
        });
        Some(FightKey {
            fighters: d.fighters.clone(),
            game: d.game,
            bar: match d.game {
                Game::Boxing | Game::StageDive => None,
                Game::BarFight => Some(d.bar),
            },
            dive: match d.game {
                Game::Boxing | Game::BarFight => None,
                // the dials are the app's own answer to all this, and a stage's name feeds nothing
                Game::StageDive => Some(DiveSettings {
                    name: String::new(),
                    pace: 0.0,
                    home: Vec::new(),
                    ..d.dive.settings(&d.fighters)
                }),
            },
            bars: d.game_bars(),
            handicap: d.handicap,
            // a Bar Fight's match is the same whoever's notes play it (Task 20's decision 5); a Stage Dive's search
            // key counts them as boxing's does
            music: (d.game != Game::BarFight && notes_are_a_weapon)
                .then(|| (d.theme.clone(), d.chord_loop, d.music_seed)),
        })
    }

    /// The music settings a take is made with.
    pub(crate) fn music_key(&self) -> MusicKey {
        let d = &self.vm.draft;
        MusicKey {
            theme: d.theme.clone(),
            bass: d.bass,
            chord_loop: d.chord_loop,
            music_seed: d.music_seed,
            arrangement: d.arrangement.clone(),
            melody_style: d.melody_style.clone(),
            band_level: d.band_level,
            backing_hits: d.backing_hits,
            tuning: d.tuning.clone(),
            pinned: d.pinned.clone(),
        }
    }

    /// The fight changed: forget everything found for the old one and stop what is still working on it. The draft's
    /// seed becomes `seed` (`None` unless a whole draft was opened). A new match-up (other fighters, another order or
    /// another game) is described again, and what was known of the old one is forgotten; when its game has no moves for
    /// one of the two, that is the fight's problem at once, so nothing is asked for it (`can_ask`).
    fn begin_generation(&mut self, new_matchup: bool, seed: Option<u64>, fx: &mut Vec<Effect>) {
        self.generation += 1;
        self.vm.waiting = false;
        self.stop_running(fx);
        self.vm.draft.seed = seed;
        self.vm.shortlist = idle_shortlist(self.vm.settings.workers);
        self.vm.balance = BalanceView::default();
        self.measuring = false;
        self.balance_stopped = false;
        self.balance_failed = false;
        self.vm.take = TakeView::default();
        self.vm.failed_fits.clear();
        self.wanted = None;
        if new_matchup {
            // The pair rules, the problem and the title card were the other pair's (or the other order's or game's).
            self.title_card = None;
            self.vm.pair_rules.clear();
            self.vm.pair_music = None;
            let d = &self.vm.draft;
            self.vm.fight_problem = self.vm.no_moves(&d.everyone_in(d.game), d.game);
            self.described = self.generation;
            self.fighters_known = false;
            self.held = false;
            self.vm.ribbon = RibbonScale::DEFAULT;
            self.ribbon_fixed = false;
            self.forget_stars();
            self.close_hidden_row();
        }
        self.forget_pictures(new_matchup, fx);
        fx.push(self.card_or_clear());
        if new_matchup {
            fx.push(self.describe_fight());
        }
    }

    /// Starts the fight's background work as soon as it may (US3): once both fighters are described with no
    /// problem and no handicap is held, a fight with no numbers is balanced when its handicap is even (and is not one
    /// to keep, `keeps_handicap`) and measured otherwise; once it has numbers, or the owner stopped its balance, the
    /// search starts. A balance or measurement that failed starts nothing more in its generation, and the pair the app
    /// opened with waits (`ViewModel::waiting`). On any view; the arena, the mood, the intro switches, the
    /// captions and the request never get here with anything new to start, as they feed no fight.
    ///
    /// A Stage Dive is balanced while its two dials are not set, whatever its handicap, and measured with those it has.
    /// While its setup sheet is open the search waits: Done lets it go.
    pub(crate) fn kick(&mut self, fx: &mut Vec<Effect>) {
        if !self.can_ask() || !self.fighters_known || self.held || self.balance_failed || self.vm.waiting {
            return;
        }
        let b = &self.vm.balance;
        // a Stage Dive's Balance (`dive_balance.rs`) counts as numbers
        let numbers = b.stats.is_some() || b.dive.is_some();
        if !numbers && b.running.is_none() && !self.measuring && !self.balance_stopped {
            let set = match self.vm.draft.game {
                Game::Boxing | Game::BarFight => self.vm.draft.handicap != [1.0, 1.0] || self.keeps_handicap(),
                Game::StageDive => self.vm.draft.dive.pace > 0.0,
            };
            if set {
                self.measure(fx);
            } else {
                self.auto_balance(fx);
            }
            return;
        }
        let ready = numbers || (self.balance_stopped && b.running.is_none() && !self.measuring);
        if ready && self.vm.shortlist.state == SearchState::Idle && self.vm.desk.sheet.is_none() {
            self.start_search(fx);
        }
    }

    /// Stops a running search and a running balance, and marks them stopped.
    pub(super) fn stop_running(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.shortlist.state == SearchState::Searching {
            self.vm.shortlist.state = SearchState::Stopped;
            fx.push(Effect::Send(Command::StopSearch));
        }
        if self.vm.balance.running.take().is_some() {
            fx.push(Effect::Send(Command::StopBalance));
        }
        self.measuring = false;
    }

    /// Asks the engine to describe the draft's fighters for this generation, the card with REMATCH in place of VS
    /// when Settings' "Rematch intro" is on and the pairing has an uploaded fight, and with the opening's parts as
    /// Settings' "Intro card" and the history have them.
    pub(crate) fn describe_fight(&self) -> Effect {
        let (rematch, intro) = self.card_facts();
        Effect::Send(Command::DescribeFight {
            r#gen: self.generation,
            draft: self.vm.draft.clone(),
            rematch,
            intro,
        })
    }

    /// Asks for the preview card again, when the engine may be asked.
    pub(crate) fn redraw_card(&mut self, fx: &mut Vec<Effect>) {
        if self.can_ask() {
            fx.push(self.describe_fight());
        }
        // a take's video has the card in it too
        if self.wanted.is_some() {
            self.retake = true;
        }
    }

    /// Asks for the take again when its card is out of date ([`AppState::redraw_card`]).
    pub(crate) fn retake_if_stale(&mut self, fx: &mut Vec<Effect>) {
        if self.retake {
            self.ask_take(fx);
            self.retake = false;
        }
    }

    /// What the preview card of the draft's pairing shows beyond the fighters: REMATCH, and the opening's parts.
    /// The card is drawn again when either changes.
    pub(crate) fn card_facts(&self) -> (bool, crate::seam::IntroPlan) {
        let d = &self.vm.draft;
        (
            self.vm.show_choices().rematch_text && self.vm.history.has_uploaded(&d.fighters, d.game, d.dive_kind()),
            self.intro_plan(self.vm.show_choices().intro, &self.vm.draft.fighters, None),
        )
    }

    /// What the opening of a fight of `fighters` shows now: the video's "Intro card" switches `card`, and each fighter's
    /// wins and losses over the uploaded fights and the videos made and still to post (`still_to_post`) when "Records" is on. `this` (seed, details) is the fight being
    /// made, which is not counted on its own card.
    pub(crate) fn intro_plan(
        &self,
        card: crate::model::IntroCard,
        fighters: &[String; 2],
        this: Option<(u64, &crate::model::history::FightDetails)>,
    ) -> crate::seam::IntroPlan {
        let this = this.map(|(seed, details)| (fighters, seed, Some(details)));
        crate::seam::IntroPlan {
            together: card.together,
            question: card.question,
            records: card.records.then(|| {
                [0, 1].map(|k| {
                    self.vm
                        .history
                        .tally_with(&fighters[k], this, &|row| self.still_to_post(row))
                })
            }),
        }
    }

    /// The title card when there is one, else an empty preview.
    pub(crate) fn card_or_clear(&self) -> Effect {
        Effect::Player(match &self.title_card {
            Some(card) => PlayerCmd::Still(card.clone()),
            None => PlayerCmd::Clear,
        })
    }

    /// The engine may be asked about the fight: the roster is there and nothing says the pair cannot fight.
    pub(crate) fn can_ask(&self) -> bool {
        self.fed.is_some() && self.vm.fight_problem.is_none()
    }

    /// The first of the two fighters whose part can play the bass line.
    pub(crate) fn first_bass(&self) -> Option<usize> {
        (0..2).find(|&side| {
            self.vm
                .fighter(side)
                .and_then(|f| f.card.as_ref())
                .is_some_and(|card| card.can_play_bass)
        })
    }

    /// The fighter `name` in corner `side`: only one the app offers and the draft's game has moves for, as the roster
    /// panel lists them.
    pub(super) fn pick_fighter(&mut self, side: usize, name: &str) {
        if side > 1 {
            return;
        }
        let game = self.vm.draft.game;
        let known = (self.vm.roster.as_ref())
            .is_some_and(|r| (r.fighters.iter()).any(|f| f.name == name && f.available && f.has_moves(game)));
        if known {
            // also the fighter already there: picked now
            self.vm.waiting = false;
        }
        if !known || self.vm.draft.fighters[side] == name {
            return;
        }
        if self.vm.draft.fighters[1 - side] == name {
            self.swap_sides();
            return;
        }
        let d = &mut self.vm.draft;
        let mut pair = d.fighters.clone();
        let was = std::mem::replace(&mut pair[side], name.to_string());
        // nobody is in a Free For All twice: who was here takes the other's spot
        for there in d.dive.others.iter_mut().filter(|there| *there == name) {
            there.clone_from(&was);
        }
        self.new_pair(pair);
        let mut dive = self.vm.draft.dive.clone();
        if game == Game::StageDive {
            self.new_stage(&mut dive);
            self.vm.draft.dive = dive;
        }
    }

    /// Two other fighters in the corners: a new match-up, from its own start (`start_pair`).
    pub(super) fn new_pair(&mut self, pair: [String; 2]) {
        let d = &mut self.vm.draft;
        d.fighters = pair;
        // The request row the draft was started from (hidden) goes once the two are not its pair any more, so this
        // video never answers it; what the request fields show stays, to keep or clear by hand.
        if d.request.fight.as_deref().is_some_and(|fight| {
            !self
                .vm
                .roster
                .as_ref()
                .is_some_and(|r| names_pair(fight, &d.fighters, r))
        }) {
            d.request.fight = None;
        }
        d.handicap = [1.0, 1.0];
        d.base = None;
        d.captions_edited = false;
        self.by_hand = false;
        // a new match-up: the fights kept aside for the other games go too (ruling R56)
        self.kept.clear();
        self.vm.draft.bass = self.first_bass();
        self.start_pair();
        // a new video: Settings' show choices, and a rematch's look (US21)
        let mut d = self.vm.draft.clone();
        self.rematch_look(&mut d);
        self.vm.draft = d;
    }

    /// The draft's two fighters begin a new match-up from their starter: `pair_start`'s rules, with its notice. What
    /// was said about the other pair's music is not this pair's.
    pub(super) fn start_pair(&mut self) {
        let Some(roster) = self.vm.roster.as_ref() else {
            return;
        };
        self.vm.pair_music = None;
        if let Some(text) = pair_start(roster, &mut self.vm.draft) {
            self.vm.notices.push(crate::model::Notice { text });
        }
    }

    /// The fighters change corners; each keeps its handicap, if it plays bass the bass, and its Stage Dive side
    /// (`DiveDraft::swap_sides`). When each order has a kit config of its own (HORN against TROMBONE) and the draft
    /// is not a file that was opened, the match-up starts from the new order's config instead (its handicap, parts
    /// and loop).
    pub(super) fn swap_sides(&mut self) {
        let d = &mut self.vm.draft;
        d.fighters.swap(0, 1);
        d.handicap.swap(0, 1);
        d.bass = d.bass.map(|side| 1 - side);
        // the requester picked a fighter, not a corner
        d.request.pick = d.request.pick.map(|side| 1 - side);
        // a Stage Dive's sides go with their fighters (kept whatever the game, as the draft keeps them)
        d.dive.swap_sides();
        let now = self.vm.draft.fighters.clone();
        let before = [now[1].clone(), now[0].clone()];
        // both orders written apart: the other order is another kit config, not this one swapped
        let own = self
            .vm
            .roster
            .as_ref()
            .is_some_and(|r| r.has_own_config(&now) && r.has_own_config(&before));
        if own && self.vm.draft.base.is_none() {
            self.by_hand = false;
            self.start_pair();
        }
    }

    pub(super) fn set_theme(&mut self, name: &str) {
        let Some(theme) = self
            .vm
            .roster
            .as_ref()
            .and_then(|r| r.themes.iter().find(|t| t.name == name))
        else {
            return;
        };
        let (bars, loops) = (theme.bars, theme.chord_loops.len());
        // Back in the fight file's own theme, its own chord loop is the one chosen.
        let own = self.vm.pair_music.as_ref().filter(|m| m.theme == name).map(|m| {
            theme
                .chord_loops
                .iter()
                .position(|l| *l == m.chord_loop)
                .unwrap_or(loops)
        });
        let d = &mut self.vm.draft;
        let other = d.theme != name;
        d.theme = name.to_string();
        d.bars = d.bars.max(bars.0).min(bars.1);
        if let Some(own) = own {
            d.chord_loop = own;
        } else if other || d.chord_loop >= loops {
            // a new theme starts on its own first loop
            d.chord_loop = 0;
        }
    }

    /// The tempo, kept inside the theme's range.
    pub(super) fn set_bars(&mut self, bars: u32) {
        let range = self.vm.theme().map(|t| t.bars);
        self.vm.draft.bars = match range {
            Some((lo, hi)) => bars.max(lo).min(hi),
            None => bars,
        };
    }

    /// The recipe's Mode row: the game the video is. Another game is another match-up of the pair (`refeed` describes
    /// it again), and it starts Balance and Find fights over for that game (design 8.1): as when a fighter is picked,
    /// the handicap goes back to where the pair starts in that game ([`start_handicap`]), so the new game's fight is
    /// balanced, never measured at a handicap found or set for the other game and kept (`keeps_handicap`). Everything
    /// else the owner chose stays: the music, the arena, a Bar Fight's settings.
    ///
    /// A fight file that was opened is kept aside when its game is left (ruling R56): its base, handicap, whether that
    /// was set by hand, seed and captions. The draft has no base while it plays the other game, so that game is
    /// balanced afresh and its file is never written over the other game's. Flipping back with the same fighters opens
    /// the file again as it was (`reopen`), so "flipping back to Boxing finds the boxing fights again" holds for an
    /// episode reopened too, whichever games the Mode row passes through on the way; a fighter picked or another draft
    /// opened meanwhile forgets it.
    ///
    /// The pair stays in its corners, also when the new game has no moves for one of them (ruling R94): the desk then
    /// says so and starts nothing (`begin_generation`). As there is no fight to start over in that game, the one left is
    /// kept aside whole, with everything found for it, and flipping back shows it as it was.
    pub(super) fn set_game(&mut self, game: Game, fx: &mut Vec<Effect>) {
        if game == self.vm.draft.game {
            return;
        }
        self.keep_fight(game);
        if let Some(at) = self.kept.iter().position(|kept| kept.key.game == game) {
            let kept = self.kept.remove(at);
            if self.is_pair(&kept.key.fighters) {
                self.reopen(kept, fx);
                return;
            }
        }
        let even = [1.0, 1.0];
        let handicap = (self.vm.roster.as_ref()).map_or(even, |r| start_handicap(r, &self.vm.draft.fighters, game));
        if game == Game::StageDive {
            let mut dive = self.vm.draft.dive.clone();
            self.new_stage(&mut dive);
            self.vm.draft.dive = dive;
        }
        let d = &mut self.vm.draft;
        d.base = None;
        d.game = game;
        d.handicap = handicap;
        self.by_hand = false;
        self.held = false;
    }

    /// The Mode row leaves the draft's game for `game`: its fight is kept aside when it is a fight file's, or when
    /// `game` has no moves for the pair, then with what was found for it (`set_game`).
    fn keep_fight(&mut self, game: Game) {
        let d = &self.vm.draft;
        let no_moves = self.vm.no_moves(&d.everyone_in(game), game).is_some();
        let Some(key) = self.fight_key().filter(|_| d.base.is_some() || no_moves) else {
            return;
        };
        let kept = KeptFight {
            base: d.base.clone(),
            by_hand: self.by_hand,
            seed: d.seed,
            captions: d.captions.clone(),
            captions_edited: d.captions_edited,
            dials: (d.dive.pace, d.dive.home.clone()),
            found: no_moves.then(|| Box::new(self.found())),
            key,
        };
        self.kept.retain(|other| other.key.game != kept.key.game);
        self.kept.push(kept);
    }

    /// What the desk has found for the fight as it stands.
    fn found(&self) -> Found {
        let vm = &self.vm;
        Found {
            waiting: vm.waiting,
            stats: vm.balance.stats.clone(),
            dive: vm.balance.dive.clone(),
            balance_stopped: self.balance_stopped,
            balance_failed: self.balance_failed,
            shortlist: vm.shortlist.clone(),
            filters: vm.filters.clone(),
            failed_fits: vm.failed_fits.clone(),
            ribbon: vm.ribbon,
            ribbon_fixed: self.ribbon_fixed,
            stars: vm.desk.stars.clone(),
            tag: vm.desk.tag,
            starred_only: vm.desk.starred_only,
        }
    }

    /// Puts back what was found for the fight that the draft is again. A search that ran, or one whose list went
    /// through other filters than the desk's now, goes on by itself (`kick`): the engine takes it up where it was.
    fn put_back(&mut self, found: Found) {
        let vm = &mut self.vm;
        vm.waiting = found.waiting;
        vm.balance.stats = found.stats;
        vm.balance.dive = found.dive;
        self.balance_stopped = found.balance_stopped;
        self.balance_failed = found.balance_failed;
        vm.shortlist = found.shortlist;
        if vm.shortlist.state == SearchState::Searching || vm.filters != found.filters {
            vm.shortlist.state = SearchState::Idle;
        }
        vm.failed_fits = found.failed_fits;
        vm.ribbon = found.ribbon;
        self.ribbon_fixed = found.ribbon_fixed;
        vm.desk.stars = found.stars;
        vm.desk.tag = found.tag;
        vm.desk.starred_only = found.starred_only;
    }

    /// The draft's two fighters are `pair`, either way round.
    fn is_pair(&self, pair: &[String; 2]) -> bool {
        let now = &self.vm.draft.fighters;
        *now == *pair || (now[0] == pair[1] && now[1] == pair[0])
    }

    /// The fight kept aside for its game (`set_game`), opened again as it was in that game (`open_draft`: a new
    /// generation, the fighters described again, its take asked for): its base, handicap, seed and captions, its
    /// handicap kept as it was (by hand or by the file: measured, never balanced away). The fighters stay in the
    /// corners they are in now: changed over meanwhile, each one's handicap goes along, as a swap in its game leaves
    /// it. Its seed, and what was found for it, come back only while what feeds the fight is still the same (the
    /// corners, tempo and music), as a change of any of them drops them in its game too.
    fn reopen(&mut self, kept: KeptFight, fx: &mut Vec<Effect>) {
        let mut d = self.vm.draft.clone();
        let [left, right] = kept.key.handicap;
        d.game = kept.key.game;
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
        // the same pair: what is kept of it for the other games stays
        let others = std::mem::take(&mut self.kept);
        self.open_draft(d, fx);
        self.kept = others;
        self.by_hand = kept.by_hand;
        self.held = false;
        if let Some(found) = kept.found.filter(|_| same) {
            self.put_back(*found);
        }
        self.ask_take(fx);
    }

    /// A Bar Fight's settings (the Fighters row's Balls a side, the Page row's Cover and Mix), kept in range: 1 to 4
    /// balls a side, cover and mix from 0 to 1. A cover or mix that moved is set on the nearest twentieth, so the
    /// fight file says 0.3, not the slider's 0.30000000000000004, and it is the same fight as a file's 0.3 (ruling
    /// R45); one that did not move (a file's 0.33 while Balls a side is pressed), or that is not a number, stays as
    /// it is. They feed a Bar Fight (`key_of`), so each change is a new fight; while a slider is held (`released`
    /// false) nothing starts (`kick`), and letting it go starts Balance, then Find fights, for the settings it was
    /// let go at (design 8.2).
    pub(super) fn set_bar_settings(&mut self, bar: BarSettings, released: bool) {
        let now = self.vm.draft.bar;
        let share = |v: f64, now: f64| {
            if v.is_nan() || v == now {
                now
            } else {
                (v.clamp(0.0, 1.0) * SHARE_STEPS).round() / SHARE_STEPS
            }
        };
        self.vm.draft.bar = BarSettings {
            balls: bar.balls.clamp(BALLS.0, BALLS.1),
            cover: share(bar.cover, now.cover),
            mix: share(bar.mix, now.mix),
        };
        self.held = !released;
    }

    /// One fighter's damage multiplier, kept in 0.05 to 12.0 and rounded to two decimals; measured on release.
    /// While the slider or field is held nothing starts (`kick`), so a drag does not measure every step.
    pub(super) fn set_handicap(&mut self, side: usize, value: f64, released: bool, fx: &mut Vec<Effect>) {
        if side > 1 || !value.is_finite() {
            return;
        }
        self.vm.draft.handicap[side] = (value.clamp(HANDICAP.0, HANDICAP.1) * 100.0).round() / 100.0;
        self.held = !released;
        self.by_hand = true;
        if released {
            self.refeed(fx);
            self.measure(fx);
        }
    }

    /// The kit pair's own handicap again (ruling M3-R6); nothing for a pair with no kit config, nor in a Bar Fight
    /// (ruling R47, `ViewModel::series_handicap`).
    pub(super) fn use_series_handicap(&mut self, fx: &mut Vec<Effect>) {
        let Some(series) = self.vm.series_handicap() else {
            return;
        };
        self.vm.draft.handicap = series;
        self.held = false;
        self.by_hand = true;
        self.refeed(fx);
        self.measure(fx);
    }

    /// An even fight, measured (a handicap set by hand is measured, never balanced away).
    pub(super) fn reset_handicap(&mut self, fx: &mut Vec<Effect>) {
        self.vm.draft.handicap = [1.0, 1.0];
        self.held = false;
        self.by_hand = true;
        self.refeed(fx);
        self.measure(fx);
    }

    /// Asks for the numbers of the draft's handicap. The engine stops a balance that runs for it, without a word.
    fn measure(&mut self, fx: &mut Vec<Effect>) {
        if !self.can_ask() {
            return;
        }
        self.vm.waiting = false;
        self.vm.balance.running = None;
        self.measuring = true;
        fx.push(Effect::Send(Command::Measure {
            r#gen: self.generation,
            draft: self.vm.draft.clone(),
        }));
    }

    pub(super) fn auto_balance(&mut self, fx: &mut Vec<Effect>) {
        if !self.can_ask() || self.vm.balance.running.is_some() {
            return;
        }
        self.vm.waiting = false;
        self.by_hand = false;
        self.vm.balance.running = Some((0, 0));
        fx.push(Effect::Send(Command::AutoBalance {
            r#gen: self.generation,
            draft: self.vm.draft.clone(),
        }));
    }

    /// Stops a balance run; its progress and result, if still on their way, are then ignored. No other starts by
    /// itself in this generation (ruling M2-R16); the search starts with the handicap the draft has (`kick`).
    pub(super) fn stop_balance(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.balance.running.take().is_some() {
            self.balance_stopped = true;
            fx.push(Effect::Send(Command::StopBalance));
        }
    }

    /// The handicap is one to keep, even or not: set by hand, or that of a fight file that was opened (its video
    /// made again must be the same fight). It is measured and never balanced away by itself. The draft's base is
    /// always a file of the draft's game: while the Mode row has the pair in the other game, the file is kept aside
    /// (`set_game`), so that game is balanced afresh (ruling R56).
    fn keeps_handicap(&self) -> bool {
        self.by_hand || self.vm.draft.base.is_some() || self.vm.draft.seed.is_some()
    }

    /// A measurement came back. An old handicap (the series' own, or one found under other settings) that is no longer
    /// fair, or that no fight fits, is balanced before the search starts; one set by hand or by an opened fight file
    /// is kept, whatever its numbers. A balance's own numbers never come here, so a pair that cannot be made fair is
    /// balanced once.
    pub(super) fn measured(&mut self, stats: BalanceStats, fx: &mut Vec<Effect>) {
        let fair = matches!(health::judge(&stats, self.vm.draft.game), Health::Fair { .. });
        let kept = self.keeps_handicap();
        self.numbers(stats);
        if !fair && !kept && !self.balance_stopped && self.vm.balance.running.is_none() {
            // these numbers are of the handicap being replaced
            self.vm.balance.stats = None;
            self.auto_balance(fx);
        }
        self.kick(fx);
    }

    /// A balance run or a measurement came back with numbers for the current fight.
    pub(super) fn numbers(&mut self, stats: BalanceStats) {
        self.measuring = false;
        self.vm.balance.stats = Some(stats);
    }

    /// Numbers for the current fight that came from elsewhere (a request's health check, UF24): kept as a
    /// balance's are, then the work they allow starts (`kick`: the search, once the fighters are described).
    pub(super) fn adopt_numbers(&mut self, stats: BalanceStats, fx: &mut Vec<Effect>) {
        self.numbers(stats);
        self.kick(fx);
    }

    /// One of the theme's chord loops, or the fight file's own, which is offered one past the theme's last
    /// (`ViewModel::own_loop`).
    pub(super) fn set_chord_loop(&mut self, i: usize) {
        let own = usize::from(self.vm.own_loop().is_some());
        if self.vm.theme().is_some_and(|t| i < t.chord_loops.len() + own) {
            self.vm.draft.chord_loop = i;
        }
    }

    /// Who plays bass: only a fighter whose part can.
    pub(super) fn set_bass(&mut self, side: usize) {
        let can = self
            .vm
            .fighter(side)
            .and_then(|f| f.card.as_ref())
            .is_some_and(|card| card.can_play_bass);
        if can {
            self.vm.draft.bass = Some(side);
        }
    }

    /// The arrangement, when it is one this app has.
    pub(super) fn set_arrangement(&mut self, name: &str) {
        if bf_core::fightfile::ARRANGEMENTS.contains(&name) {
            self.vm.draft.arrangement = Some(name.to_string());
        }
    }

    /// The melody style, when it is Auto (`None`) or one the composer has.
    pub(super) fn set_melody_style(&mut self, style: Option<String>) {
        if style
            .as_deref()
            .is_none_or(|key| bf_sound::music::Style::from_key(key).is_some())
        {
            self.vm.draft.melody_style = style;
        }
    }

    /// The band's level under the fighters, kept in -6 to +6 dB and moved to the nearest half dB; 0 (the usual mix)
    /// is held as `None`, so a draft at the usual mix writes no `music.band_level`.
    pub(super) fn set_band_level(&mut self, level: f64) {
        if !level.is_finite() {
            return;
        }
        let most = bf_core::fightfile::BAND_LEVEL;
        let level = (level.clamp(-most, most) * 2.0).round() / 2.0;
        self.vm.draft.band_level = (level != 0.0).then_some(level);
    }

    /// The Backing hits switch: off is held as `Some(false)`, on (the usual) as `None`.
    pub(super) fn set_backing_hits(&mut self, on: bool) {
        self.vm.draft.backing_hits = (!on).then_some(false);
    }

    /// The tuning of the fighter on `side`: its level and its backing hits' level kept in -6 to +6 dB and moved to
    /// the nearest half dB, its steps kept in -1 to +1, a note limit that is not one of the four the usual one. The
    /// usual tuning is not held, so a draft without tuning writes no `music.tuning`.
    pub(super) fn set_tuning(&mut self, side: usize, t: TuningAsk) {
        let TuningAsk {
            level,
            showy,
            busy,
            hits,
            limit,
        } = t;
        if side > 1 || !level.is_finite() || !hits.is_finite() {
            return;
        }
        let hits_most = bf_core::fightfile::HITS_LEVEL;
        let most = bf_core::fightfile::FIGHTER_LEVEL;
        let steps = bf_core::fightfile::TUNING_STEPS;
        let name = self.vm.draft.fighters[side].clone();
        let tuning = FighterTuning {
            fighter: name.clone(),
            level: (level.clamp(-most, most) * 2.0).round() / 2.0,
            showy: showy.clamp(-steps, steps),
            busy: busy.clamp(-steps, steps),
            hits: (hits.clamp(-hits_most, hits_most) * 2.0).round() / 2.0,
            limit: if bf_core::fightfile::HIT_LIMITS.contains(&limit) {
                limit
            } else {
                bf_core::fightfile::HIT_LIMIT
            },
        };
        self.vm.draft.tuning.retain(|t| t.fighter != name);
        if !tuning.is_usual() {
            self.vm.draft.tuning.push(tuning);
        }
    }

    /// A new music seed; everything else stays.
    pub(super) fn reroll_music(&mut self) {
        self.vm.draft.music_seed = super::next_music_seed(self.vm.draft.music_seed);
    }

    /// Whether the fighter on `side` keeps its written line and solo under Composed.
    pub(super) fn set_pinned(&mut self, side: usize, keep: bool) {
        if side > 1 {
            return;
        }
        let name = self.vm.draft.fighters[side].clone();
        let mut list: Vec<String> = [0, 1]
            .into_iter()
            .filter(|&s| self.vm.pinned(s))
            .map(|s| self.vm.draft.fighters[s].clone())
            .filter(|n| *n != name)
            .collect();
        if keep {
            list.push(name);
        }
        self.vm.draft.pinned = Some(list);
    }

    /// The owner's own caption. The fight file has one caption line, so the Instagram and TikTok texts share their
    /// first line: editing either one's first line rewrites the other's, and each keeps its own tags.
    pub(super) fn set_caption(&mut self, platform: Platform, text: String) {
        let c = &mut self.vm.draft.captions;
        match platform {
            Platform::Instagram => {
                c.tiktok = with_first_line(&c.tiktok, first_line(&text));
                c.instagram = text;
            }
            Platform::TikTok => {
                c.instagram = with_first_line(&c.instagram, first_line(&text));
                c.tiktok = text;
            }
            Platform::Shorts => c.shorts = text,
        }
        self.vm.draft.captions_edited = true;
    }
}

fn first_line(text: &str) -> &str {
    text.split('\n').next().unwrap_or("")
}

/// `text` with its first line replaced by `line`.
fn with_first_line(text: &str, line: &str) -> String {
    match text.find('\n') {
        Some(i) => format!("{line}{}", &text[i..]),
        None => line.to_string(),
    }
}

/// The fighter (0 or 1) that plays bass in a new match-up of `d`'s two: the first whose card says it can.
pub(crate) fn first_bass_of(roster: &Roster, d: &Draft) -> Option<usize> {
    (0..2).find(|&side| {
        roster
            .fighters
            .iter()
            .find(|f| f.name == d.fighters[side])
            .and_then(|f| f.card.as_ref())
            .is_some_and(|card| card.can_play_bass)
    })
}

/// `d`'s two fighters begin a new match-up from their starter (`Roster::start_of`, the engine's own rule): the kit
/// pair's handicap (ruling M3-R6), the fighter whose part is the bass on bass, and, while the draft is in the
/// starter's theme, the starter's chord loop. When the draft's theme cannot be played by the two (ruling M3-R2), the
/// draft moves to the starter's theme, and the notice that says so is given back. A pair the roster knows no start
/// for keeps the even handicap and the first fighter that can play bass, and moves to the first theme it can play
/// if it must.
pub(crate) fn pair_start(roster: &Roster, d: &mut Draft) -> Option<String> {
    let fighters = d.fighters.clone();
    let start = roster.start_of(&fighters);
    let offered: Vec<String> = roster.themes_for(&fighters).iter().map(|t| t.name.clone()).collect();
    let old = d.theme.clone();
    let mut notice = None;
    if !offered.contains(&old) {
        let new = start
            .as_ref()
            .map(|s| s.theme.clone())
            .filter(|t| offered.contains(t))
            .or_else(|| offered.first().cloned());
        if let Some(theme) = new.and_then(|new| roster.themes.iter().find(|t| t.name == new)) {
            let display = |name: &str| {
                roster
                    .themes
                    .iter()
                    .find(|t| t.name == name)
                    .map_or_else(|| name.to_string(), |t| t.display.clone())
            };
            let refused: Vec<String> = roster
                .themes
                .iter()
                .find(|t| t.name == old)
                .map(|t| {
                    fighters
                        .iter()
                        .filter(|f| t.refuses.contains(f))
                        .map(|f| crate::wording::display_name(f))
                        .collect()
                })
                .unwrap_or_default();
            let who = if refused.is_empty() {
                crate::wording::versus(&fighters)
            } else {
                refused.join(" and ")
            };
            notice = Some(format!(
                "{who} cannot play in {}, so the theme is now {}.",
                display(&old),
                theme.display
            ));
            // As `set_theme` with no fight file's music: the theme's tempo range, and its first loop.
            d.theme = theme.name.clone();
            d.bars = d.bars.max(theme.bars.0).min(theme.bars.1);
            d.chord_loop = 0;
        }
    }
    if let Some(start) = start {
        d.handicap = start_handicap(roster, &fighters, d.game);
        if let Some(side) = start.roles.iter().position(|r| r == crate::model::roster::BASS_ROLE) {
            d.bass = Some(side);
        } else {
            d.bass = None;
        }
        if d.theme == start.theme {
            d.chord_loop = start.chord_loop;
        }
    }
    notice
}

/// The handicap a match-up of `fighters` starts from in `game`: in boxing the kit pair's own (ruling M3-R6), else
/// even; a Bar Fight always from even, as the kit pairs' handicaps were found for boxing; a Stage Dive has no
/// handicap (design 8.4), so even too.
pub(crate) fn start_handicap(roster: &Roster, fighters: &[String; 2], game: Game) -> [f64; 2] {
    let even = [1.0, 1.0];
    match game {
        Game::Boxing => roster.start_of(fighters).map_or(even, |start| start.handicap),
        Game::BarFight | Game::StageDive => even,
    }
}

/// Whether the request row's fight `fight` has the two `fighters` as its pair, in either order
/// (`requests::split_match`'s pair key, `requests::roster_name`).
fn names_pair(fight: &str, fighters: &[String; 2], roster: &Roster) -> bool {
    use crate::model::requests::{roster_name, split_match};
    let Some(asked) = split_match(fight) else {
        return false;
    };
    let [a, b] = asked.pair();
    let (Some(a), Some(b)) = (roster_name(a, roster), roster_name(b, roster)) else {
        return false;
    };
    let [left, right] = fighters;
    (&a == left && &b == right) || (&a == right && &b == left)
}
