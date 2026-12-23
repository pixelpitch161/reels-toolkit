//! What the engine's answers change. An answer for another generation, or for a take that is no longer wanted,
//! is late: it changes nothing and asks for nothing (Review Focus 3).

use bf_core::fightfile::{BarSettings, Game};

use super::health::Checked;
use super::{AppState, Effect};
use crate::model::draft::Draft;
use crate::model::roster::Roster;
use crate::model::shortlist::SearchState;
use crate::model::take::PlayerCmd;
use crate::model::{FPS, NF, Notice, View};
use crate::seam::Event;

impl AppState {
    pub(super) fn on_event(&mut self, event: Event, fx: &mut Vec<Effect>) {
        // A take's answer is the review wall's when the take is one of its own (`review.rs`).
        let event = match event {
            e @ (Event::TakePicture { .. } | Event::TakeSound { .. } | Event::TakeFailed { .. }) => {
                match self.wall_event(e, fx) {
                    Some(e) => e,
                    None => return,
                }
            }
            e => e,
        };
        match event {
            Event::Roster(roster) => self.on_roster(roster, fx),
            Event::FightInfo {
                r#gen,
                pair_rules,
                captions,
                title_card,
                problem,
                music,
            } => {
                // The description is of the fighters, their order and the game only (`Command::DescribeFight`,
                // ruling M2-R15), so any generation since they were last described is theirs.
                if r#gen < self.described || r#gen > self.generation {
                    return;
                }
                // A Stage Dive's settings may be what was refused (a start or counts that do not fit), and they
                // have changed since: the draft as it is now is described instead.
                if problem.is_some() && r#gen < self.generation && self.vm.draft.game == Game::StageDive {
                    self.described = self.generation;
                    fx.push(self.describe_fight());
                    return;
                }
                self.vm.pair_rules = pair_rules;
                self.vm.pair_music = music;
                if !self.vm.draft.captions_edited {
                    self.vm.draft.captions = captions;
                }
                self.title_card = title_card;
                if self.vm.take.story.is_none() {
                    fx.push(self.card_or_clear());
                }
                // a game with no moves for one of the two stays the problem, whatever the engine finds
                let d = &self.vm.draft;
                let problem = self.vm.no_moves(&d.everyone_in(d.game), d.game).or(problem);
                if problem.is_some() {
                    // These two cannot fight: stop what is working on the fight.
                    self.stop_running(fx);
                }
                self.fighters_known = problem.is_none();
                self.vm.fight_problem = problem;
                self.kick(fx);
            }
            Event::BalanceProgress { r#gen, done, total } => {
                if r#gen == self.generation && self.vm.balance.running.is_some() {
                    self.vm.balance.running = Some((done, total));
                }
            }
            Event::Balanced { r#gen, handicap, stats } => {
                if r#gen != self.generation || self.vm.balance.running.is_none() {
                    return;
                }
                self.vm.balance.running = None;
                if handicap != self.vm.draft.handicap {
                    // A new generation, whose numbers these are: not measured again (`refeed`, not `settle`).
                    self.vm.draft.handicap = handicap;
                    self.refeed(fx);
                }
                self.numbers(stats);
                self.kick(fx);
            }
            Event::Measured { r#gen, stats } => {
                if r#gen == self.generation {
                    self.measured(stats, fx);
                }
            }
            // A run that could not finish ends on screen (ruling M2-R29): nothing is running any more, nothing
            // starts again by itself in this generation (neither a balance nor the search), and the reason is a
            // notice.
            Event::BalanceFailed { r#gen, text } => {
                if r#gen != self.generation {
                    return;
                }
                self.vm.balance.running = None;
                self.measuring = false;
                self.balance_stopped = true;
                self.balance_failed = true;
                self.vm.notices.push(Notice { text });
            }
            Event::Shortlist { r#gen, list } => {
                if r#gen != self.generation {
                    return;
                }
                // An update already on its way when the owner stopped the search still says "searching".
                let stopped = self.vm.shortlist.state == SearchState::Stopped;
                self.vm.shortlist = list;
                if stopped && self.vm.shortlist.state == SearchState::Searching {
                    self.vm.shortlist.state = SearchState::Stopped;
                }
                self.fix_ribbon();
            }
            Event::TakePicture { take, story, frames } => {
                if self.wanted != Some(take) {
                    return;
                }
                let at = (story.t_fight * f64::from(FPS)).round();
                let start = if at.is_finite() && at > 0.0 {
                    (at as u32).min(NF - 1)
                } else {
                    0
                };
                fx.push(Effect::Player(PlayerCmd::Load {
                    take,
                    frames,
                    start,
                    autoplay: self.vm.view == View::Desk,
                }));
                // The player turns Highlights and a lane heard alone off for a new take.
                self.vm.transport.highlights = false;
                self.vm.transport.solo = None;
                self.vm.take.story = Some(story);
                self.vm.take.loading = false;
            }
            // The seam sends a take's picture before its sound; the player ignores sound for a take it has not
            // loaded, so a sound arriving first is not held back here.
            Event::TakeSound { take, audio, music } => {
                if self.wanted != Some(take) {
                    return;
                }
                if let (Some(seed), Some(failed)) = (self.vm.draft.seed, music.checks.iter().find(|c| !c.pass))
                    && !self.vm.failed_fits.iter().any(|(s, _)| *s == seed)
                {
                    self.vm.failed_fits.push((seed, failed.title.clone()));
                }
                self.vm.take.music = Some(music);
                self.vm.take.lanes_alone = !audio.stems.is_empty();
                fx.push(Effect::Player(PlayerCmd::Sound { take, audio }));
            }
            Event::TakeFailed { take, problem } => {
                if self.wanted != Some(take) {
                    return;
                }
                self.vm.take.story = None;
                self.vm.take.music = None;
                self.vm.take.loading = false;
                self.vm.take.problem = Some(problem);
                fx.push(self.card_or_clear());
            }
            // The queue, the output folder, the library and opened fights (`queue_run.rs`; `FightOpened` goes
            // through `open_draft` in `fight.rs`, then `ask_take` when the draft has a seed).
            e @ Event::Enqueued { .. } => self.queue_event(e, fx),
            e @ Event::EnqueueFailed { .. } => self.queue_event(e, fx),
            e @ Event::Job { .. } => self.queue_event(e, fx),
            e @ Event::Library { .. } => self.queue_event(e, fx),
            e @ Event::LibraryCover { .. } => self.queue_event(e, fx),
            e @ Event::FightOpened { .. } => self.queue_event(e, fx),
            e @ Event::Tools { .. } => self.queue_event(e, fx),
            e @ Event::Folder { .. } => self.queue_event(e, fx),
            e @ Event::FolderPicked { .. } => self.queue_event(e, fx),
            e @ Event::Problem { .. } => self.queue_event(e, fx),
            // Episodes' Delete answered (`episodes.rs`).
            Event::VideoDeleted { folder, problem } => self.video_deleted(folder, problem, fx),
            // The fight cards' frames and the arena previews (`pictures.rs`).
            e @ (Event::CardFrames { .. }
            | Event::CardFramesFailed { .. }
            | Event::ArenaPreview { .. }
            | Event::PagePreview { .. }) => self.take_pictures(e),
            // A Stage Dive's setup sheet (`match_sheet.rs`).
            Event::PlacesFilled { r#gen, fill, places } => self.on_places_filled(r#gen, fill, places),
            Event::MatchTested { r#gen, shares } => self.on_match_tested(r#gen, shares),
            // A Stage Dive's Balance (`dive_balance.rs`).
            Event::DiveBalanced { r#gen, balance } => self.dive_balanced(r#gen, balance, fx),
            // The health lane (`health.rs`).
            Event::Health { pair, handicap, stats } => self.health_answer(pair, Ok(Checked::Pair(handicap, stats)), fx),
            Event::DiveHealth { pair, shares } => self.health_answer(pair, Ok(Checked::Match(shares)), fx),
            Event::HealthFailed { pair, text } => self.health_answer(pair, Err(text), fx),
            Event::HealthStopped { pair } => self.health_stopped(&pair),
            // The autopilot's finding lane and its run plan's title cards (`autopilot.rs`).
            e @ (Event::FindProgress { .. }
            | Event::Found { .. }
            | Event::FindFailed { .. }
            | Event::FindStopped { .. }
            | Event::PlanCard { .. }) => self.autopilot_event(e, fx),
        }
    }

    /// The roster arrived: the draft starts cleanly from its starting pair, always as a new generation.
    fn on_roster(&mut self, roster: Roster, fx: &mut Vec<Effect>) {
        let theme = roster.themes.first();
        let bars = theme.map_or(34, |t| 34u32.max(t.bars.0).min(t.bars.1));
        self.vm.draft = Draft {
            fighters: roster.start.clone(),
            game: Game::Boxing,
            bar: BarSettings::DEFAULT,
            dive: Default::default(),
            theme: theme.map(|t| t.name.clone()).unwrap_or_default(),
            bars,
            handicap: [1.0, 1.0],
            seed: None,
            chord_loop: 0,
            bass: None,
            music_seed: 1,
            captions: self.vm.draft.captions.clone(),
            captions_edited: false,
            request: Default::default(),
            arrangement: None,
            melody_style: None,
            band_level: None,
            backing_hits: None,
            tuning: Vec::new(),
            pinned: None,
            venue: crate::model::draft::new_venue(),
            venue_mood: crate::model::draft::new_venue_mood(),
            base: None,
            show: None,
        };
        self.vm.roster = Some(roster);
        // A request list that came before the roster is read now.
        self.read_requests();
        self.vm.draft.bass = self.first_bass();
        // The starting pair starts as any new match-up of it does (the kit pair's handicap, its theme's loop).
        self.start_pair();
        self.open_draft(self.vm.draft.clone(), fx);
        // Nobody picked this pair yet: it waits.
        self.vm.waiting = true;
    }
}
