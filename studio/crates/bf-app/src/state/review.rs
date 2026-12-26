//! The review wall in the state (UR3): which pair of the run it shows, its three fights and their takes, which one
//! is heard, and its keys.
//!
//! Review shows the first pair of the run waiting on the wall (OnWall, in run order), else the first Skipped one.
//! Its three slots are the pair's fits `order[shown..shown + 3]`. The engine is asked for the takes of those three
//! and of the next pair's first three (`Command::WallTakes`): when a pair is shown or M is pressed, and from
//! `wall_tick` whenever the next pair changes, so the next pair is ready when this one is picked. During a run this
//! goes on with Review closed (the design: the run makes each pair ready to watch); then nothing goes to the
//! players, and Review loads what came when it opens. A new run forgets the takes of the one before. Take ids come
//! from the desk's own counter (`AppState::last_take`), so the wall's and the desk's never meet; `wall_owns` says
//! which are the wall's and `wall_event` keeps their answers.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::{AppState, Effect};
use crate::model::autopilot::{RunPair, Stage};
use crate::model::draft::ShowChoices;
use crate::model::story::{self, StoryView};
use crate::model::take::{AudioTake, FrameSource, PlayerCmd, TransportAction};
use crate::model::{TakeId, View};
use crate::seam::{Command, Event, WallTake};

/// What the Review view draws from.
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewView {
    /// The run's pair on the wall, by its place in the run.
    pub pair: Option<usize>,
    /// Its three fights (fewer when fewer fit).
    pub slots: Vec<WallSlot>,
    /// The slot whose sound is heard.
    pub heard: usize,
    /// For each pair of the run whose takes are asked, by its place in the run: how many are asked and how many
    /// have come (a picture, or a failure in words). The running page's "Ready to watch".
    pub takes: BTreeMap<usize, PairTakes>,
    /// The players loop the highlights only (as the wall starts: the design's "loops its highlights"); H shows
    /// the whole fights.
    pub highlights: bool,
    /// All three are paused.
    pub paused: bool,
    /// The muted players show their card frames (the PC was too slow for three videos at once).
    pub stills: bool,
}

impl Default for ReviewView {
    fn default() -> ReviewView {
        ReviewView {
            pair: None,
            slots: Vec::new(),
            heard: 0,
            takes: BTreeMap::new(),
            highlights: true,
            paused: false,
            stills: false,
        }
    }
}

/// How far a pair's wall takes are: how many are asked, how many have come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairTakes {
    pub asked: usize,
    pub come: usize,
}

/// One of the wall's three fights.
#[derive(Clone, Debug, PartialEq)]
pub struct WallSlot {
    pub seed: u64,
    /// Its take's number (never one of the desk's).
    pub take: TakeId,
    /// Its story, once its picture came.
    pub story: Option<StoryView>,
    /// Why its take failed, in words.
    pub problem: Option<String>,
}

/// What the owner does on the wall.
#[derive(Clone, Debug, PartialEq)]
pub enum WallAction {
    /// Pick the slot's fight (keys 1, 2, 3).
    Pick(usize),
    /// Hear this slot (the pointer is over it).
    Listen(usize),
    /// Hear the slot to the left (-1) or right (+1) (Left, Right).
    ListenStep(i32),
    /// The next three fights (M).
    More,
    /// Highlights or the whole fight (H).
    Highlights,
    /// Skip the pair for now (X).
    Skip,
    /// Pause or play all three (Space).
    PauseAll,
    /// The PC is too slow for three videos: show the muted ones as card frames.
    Stills,
}

/// What the app does with the wall's three players (`app.rs`, Task 7).
#[derive(Clone, Debug)]
pub enum WallCmd {
    /// Play a take's frames in a slot, from the start or through `moments`.
    Load {
        slot: usize,
        take: TakeId,
        frames: Arc<dyn FrameSource>,
        moments: Option<Vec<(f32, f32)>>,
    },
    /// A slot's take's sound, when it is built.
    Sound {
        slot: usize,
        take: TakeId,
        audio: AudioTake,
    },
    /// Hear this slot, the others muted; `None` silences all three.
    Listen(Option<usize>),
    /// Pause (true) or play (false) all three.
    Pause(bool),
    /// Play a slot's highlights (`Some`) or its whole fight (`None`).
    Moments {
        slot: usize,
        moments: Option<Vec<(f32, f32)>>,
    },
    /// Show a slot's three card frames, 1.5 s each, at these times of the video.
    Stills { slot: usize, times: [f32; 3] },
    /// Show nothing.
    Clear,
}

/// Two commands are the same when they say the same; two `Load`s when they load the very same frames.
impl PartialEq for WallCmd {
    fn eq(&self, other: &WallCmd) -> bool {
        use WallCmd::*;
        match (self, other) {
            (
                Load {
                    slot,
                    take,
                    frames,
                    moments,
                },
                Load {
                    slot: s,
                    take: t,
                    frames: f,
                    moments: m,
                },
            ) => slot == s && take == t && std::ptr::addr_eq(Arc::as_ptr(frames), Arc::as_ptr(f)) && moments == m,
            (
                Sound { slot, take, audio },
                Sound {
                    slot: s,
                    take: t,
                    audio: a,
                },
            ) => slot == s && take == t && audio == a,
            (Listen(a), Listen(b)) => a == b,
            (Pause(a), Pause(b)) => a == b,
            (Moments { slot, moments }, Moments { slot: s, moments: m }) => slot == s && moments == m,
            (Stills { slot, times }, Stills { slot: s, times: t }) => slot == s && times == t,
            (Clear, Clear) => true,
            _ => false,
        }
    }
}

/// What the wall keeps beside the view: the takes it asked for and what of them has come.
#[derive(Debug, Default)]
pub(crate) struct Wall {
    /// Every take id the wall ever asked for: their answers are the wall's, late or not.
    ids: BTreeSet<TakeId>,
    /// The takes of the newest `WallTakes`, with what has come of each.
    asked: Vec<Asked>,
    /// The run these takes are of (`Run::id`).
    run: Option<u64>,
    /// Something reached the wall while Review was closed: the players get it all when Review opens.
    behind: bool,
}

/// One take the wall asked for, and its answers as they come.
#[derive(Debug)]
struct Asked {
    pair: usize,
    seed: u64,
    take: TakeId,
    story: Option<StoryView>,
    frames: Option<Arc<dyn FrameSource>>,
    audio: Option<AudioTake>,
    problem: Option<String>,
}

/// How many fights the wall shows at once.
const SLOTS: usize = 3;

impl AppState {
    /// One of the wall's actions. Each acts only on a pair shown.
    pub(super) fn wall_action(&mut self, action: WallAction, fx: &mut Vec<Effect>) {
        let Some(pair) = self.vm.review.pair else {
            return;
        };
        let n = self.vm.review.slots.len();
        match action {
            WallAction::Pick(i) => {
                let Some(story) = self.vm.review.slots.get(i).and_then(|w| w.story.clone()) else {
                    return;
                };
                let Some(p) = self.run_pair_mut(pair) else {
                    return;
                };
                p.stage = Stage::Picked { seed: story.seed };
                self.autopilot_pick(pair, story, fx);
                let next = self.next_on_wall(Some(pair));
                self.show_pair(next, fx);
                self.save_book(fx);
            }
            WallAction::Listen(i) => self.listen(i, fx),
            WallAction::ListenStep(d) => {
                if n > 0 {
                    let to = (self.vm.review.heard as i64 + i64::from(d)).rem_euclid(n as i64);
                    self.listen(to as usize, fx);
                }
            }
            WallAction::More => {
                let Some(p) = self.run_pair_mut(pair) else {
                    return;
                };
                if p.order.len() <= SLOTS {
                    return;
                }
                p.shown = if p.shown + SLOTS >= p.order.len() {
                    0
                } else {
                    p.shown + SLOTS
                };
                self.vm.review.stills = false;
                self.fill_slots(fx);
                self.save_book(fx);
            }
            WallAction::Highlights => {
                let on = !self.vm.review.highlights;
                self.vm.review.highlights = on;
                for (slot, w) in self.vm.review.slots.iter().enumerate() {
                    if let Some(story) = &w.story {
                        let moments = on.then(|| story::highlights(story));
                        fx.push(Effect::Wall(WallCmd::Moments { slot, moments }));
                    }
                }
            }
            WallAction::Skip => {
                if let Some(p) = self.run_pair_mut(pair) {
                    p.stage = Stage::Skipped;
                }
                let next = self.next_on_wall(Some(pair)).or(Some(pair));
                self.show_pair(next, fx);
                self.save_book(fx);
            }
            WallAction::PauseAll => {
                self.vm.review.paused = !self.vm.review.paused;
                fx.push(Effect::Wall(WallCmd::Pause(self.vm.review.paused)));
            }
            WallAction::Stills => {
                if self.vm.review.stills {
                    return;
                }
                self.vm.review.stills = true;
                for slot in 0..n {
                    if slot != self.vm.review.heard {
                        self.still(slot, fx);
                    }
                }
            }
        }
    }

    /// A take's answer the wall may own: `None` when it was the wall's (taken here), else the event back for the
    /// desk.
    pub(super) fn wall_event(&mut self, event: Event, fx: &mut Vec<Effect>) -> Option<Event> {
        let take = match &event {
            Event::TakePicture { take, .. } | Event::TakeSound { take, .. } | Event::TakeFailed { take, .. } => *take,
            _ => return Some(event),
        };
        if !self.wall_owns(take) {
            return Some(event);
        }
        // A take the newest set no longer holds is late: its answer is dropped.
        let asked = self.wall.asked.iter_mut().find(|a| a.take == take)?;
        let slot = self.vm.review.slots.iter().position(|w| w.take == take);
        // With Review closed nothing goes to the players: they get it when it opens.
        let open = self.vm.view == View::Review;
        if slot.is_some() && !open && matches!(event, Event::TakePicture { .. } | Event::TakeSound { .. }) {
            self.wall.behind = true;
        }
        match event {
            Event::TakePicture { story, frames, .. } => {
                asked.story = Some(story.clone());
                asked.frames = Some(frames);
                if let Some(slot) = slot {
                    self.vm.review.slots[slot].story = Some(story);
                    if open {
                        self.load_slot(slot, fx);
                        if self.vm.review.stills && slot != self.vm.review.heard {
                            self.still(slot, fx);
                        }
                    }
                }
            }
            Event::TakeSound { audio, .. } => {
                asked.audio = Some(audio.clone());
                if let Some(slot) = slot
                    && open
                {
                    fx.push(Effect::Wall(WallCmd::Sound { slot, take, audio }));
                }
            }
            Event::TakeFailed { problem, .. } => {
                asked.problem = Some(problem.clone());
                if let Some(slot) = slot {
                    self.vm.review.slots[slot].problem = Some(problem);
                }
            }
            _ => {}
        }
        self.tally();
        None
    }

    /// Whether the wall plays: Review shows a pair whose first fight at least has come, and it is not paused.
    pub(crate) fn wall_playing(&self) -> bool {
        let review = &self.vm.review;
        self.vm.view == View::Review && !review.paused && review.slots.iter().any(|w| w.story.is_some())
    }

    /// Whether `take` is one of the wall's.
    pub(crate) fn wall_owns(&self, take: TakeId) -> bool {
        self.wall.ids.contains(&take)
    }

    /// The Review view was opened: a playing desk preview pauses, and the wall shows the first pair waiting (the
    /// same pair as before plays on where it was).
    pub(super) fn wall_opened(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.transport.playing {
            fx.push(Effect::Player(PlayerCmd::Transport(TransportAction::PlayPause)));
        }
        self.forget_old_run(fx);
        let target = self.first_waiting();
        if target.is_some() && target == self.vm.review.pair && !self.vm.review.slots.is_empty() {
            if self.wall.behind {
                // What came while Review was closed goes to the players now.
                self.load_players(fx);
            } else {
                fx.push(Effect::Wall(WallCmd::Listen(Some(self.vm.review.heard))));
                fx.push(Effect::Wall(WallCmd::Pause(self.vm.review.paused)));
            }
            if self.wanted() != self.asked_keys() {
                self.ask(fx);
            }
            return;
        }
        if target.is_none() && self.vm.review.pair.is_none() && self.wall.asked.is_empty() {
            return;
        }
        self.show_pair(target, fx);
    }

    /// The pair Review shows when it opens: the pair shown before while it still waits, unless a pair newly on the
    /// wall comes before it; else the first pair waiting.
    fn first_waiting(&self) -> Option<usize> {
        let current = self.vm.review.pair.filter(|&p| self.waits(p));
        let first = self.next_on_wall(None);
        match (current, first) {
            (Some(c), Some(f)) if c == f || !self.on_wall(f) => Some(c),
            (Some(c), None) => Some(c),
            _ => first,
        }
    }

    /// A run other than the wall's (a new one, or none) once the wall has one: its takes, slots and ids are
    /// forgotten, and the engine stops making them.
    fn forget_old_run(&mut self, fx: &mut Vec<Effect>) {
        let run = self.vm.autopilot.book.run.as_ref().map(|r| r.id);
        if self.wall.run == run {
            return;
        }
        // The first run the wall sees is its own (nothing of an earlier one was asked).
        let first = self.wall.run.is_none();
        self.wall.run = run;
        if first {
            return;
        }
        if !self.wall.asked.is_empty() {
            fx.push(Effect::Send(Command::WallTakes { takes: Vec::new() }));
        }
        let had = self.vm.review.pair.is_some() || !self.vm.review.slots.is_empty();
        self.wall.asked.clear();
        self.wall.ids.clear();
        let review = &mut self.vm.review;
        review.pair = None;
        review.slots.clear();
        review.heard = 0;
        review.paused = false;
        review.stills = false;
        self.tally();
        if had {
            if self.vm.view == View::Review {
                fx.push(Effect::Wall(WallCmd::Clear));
            } else {
                self.wall.behind = true;
            }
        }
    }

    /// The Review view was left for another: the wall pauses and goes silent.
    pub(super) fn wall_left(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.review.pair.is_some() {
            fx.push(Effect::Wall(WallCmd::Pause(true)));
            fx.push(Effect::Wall(WallCmd::Listen(None)));
        }
    }

    /// Keeps the wall's takes up with the run, Review open or not. While Review is open, a wall whose pair no
    /// longer waits (or that has none while one waits) moves to the first pair waiting; while it is closed, the wall
    /// holds the pair Review will show when it opens (nothing goes to the players). When the next pair changes (a
    /// pair reached the wall), its takes are asked, the shown pair's kept. From the end of `poll_upkeep`, after
    /// `autopilot_tick`.
    pub(crate) fn wall_tick(&mut self, fx: &mut Vec<Effect>) {
        self.forget_old_run(fx);
        let shown = self.vm.review.pair;
        let target = if self.vm.view != View::Review {
            self.first_waiting()
        } else if shown.is_some_and(|p| self.waits(p)) {
            shown
        } else {
            self.next_on_wall(shown)
        };
        if target != shown {
            self.show_pair(target, fx);
        } else if self.wanted() != self.asked_keys() {
            self.ask(fx);
        }
    }

    /// The run's pair at `i`.
    fn run_pair(&self, i: usize) -> Option<&RunPair> {
        self.vm.autopilot.book.run.as_ref()?.pairs.get(i)
    }

    fn on_wall(&self, i: usize) -> bool {
        self.run_pair(i).is_some_and(|p| p.stage == Stage::OnWall)
    }

    /// Pair `i` waits for the owner: on the wall or skipped.
    fn waits(&self, i: usize) -> bool {
        self.run_pair(i)
            .is_some_and(|p| matches!(p.stage, Stage::OnWall | Stage::Skipped))
    }

    /// The pair the wall shows next, other than `current`: the first OnWall in run order, else the first Skipped
    /// after `current` (from the start again after the last).
    fn next_on_wall(&self, current: Option<usize>) -> Option<usize> {
        let n = self.vm.autopilot.book.run.as_ref().map_or(0, |r| r.pairs.len());
        if let Some(i) = (0..n).find(|&i| Some(i) != current && self.on_wall(i)) {
            return Some(i);
        }
        let from = current.map_or(0, |c| c + 1);
        (0..n)
            .map(|k| (from + k) % n)
            .find(|&i| Some(i) != current && self.waits(i))
    }

    /// Shows pair `pair` (or nothing): heard from the first slot, playing, as card frames no longer.
    fn show_pair(&mut self, pair: Option<usize>, fx: &mut Vec<Effect>) {
        let review = &mut self.vm.review;
        review.pair = pair;
        review.heard = 0;
        review.paused = false;
        review.stills = false;
        self.fill_slots(fx);
    }

    /// The takes the wall wants, in order: the shown pair's three from its `shown`, then the next pair's first three.
    fn wanted(&self) -> Vec<(usize, u64)> {
        let three = |i: usize| -> Vec<(usize, u64)> {
            self.run_pair(i)
                .map(|p| {
                    p.order
                        .iter()
                        .skip(p.shown)
                        .take(SLOTS)
                        .map(|&seed| (i, seed))
                        .collect()
                })
                .unwrap_or_default()
        };
        let Some(pair) = self.vm.review.pair else {
            return Vec::new();
        };
        let mut wanted = three(pair);
        if let Some(next) = self.next_on_wall(Some(pair)) {
            wanted.extend(three(next));
        }
        wanted
    }

    /// The takes asked, in order.
    fn asked_keys(&self) -> Vec<(usize, u64)> {
        self.wall.asked.iter().map(|a| (a.pair, a.seed)).collect()
    }

    /// Asks the engine for the takes `wanted` says, when they differ from those asked. A take already asked for the
    /// same pair and fight is kept, with what of it came (the next pair's three, asked while this one showed, are
    /// ready when it comes); the rest are new. Leaves the slots and the players alone.
    fn ask(&mut self, fx: &mut Vec<Effect>) {
        let wanted = self.wanted();
        if wanted == self.asked_keys() {
            return;
        }
        let mut old = std::mem::take(&mut self.wall.asked);
        let mut asked = Vec::with_capacity(wanted.len());
        for &(p, seed) in &wanted {
            let kept = old
                .iter()
                .position(|a| a.pair == p && a.seed == seed)
                .map(|at| old.swap_remove(at));
            asked.push(kept.unwrap_or_else(|| {
                self.last_take += 1;
                self.wall.ids.insert(self.last_take);
                Asked {
                    pair: p,
                    seed,
                    take: self.last_take,
                    story: None,
                    frames: None,
                    audio: None,
                    problem: None,
                }
            }));
        }
        let takes: Vec<WallTake> = asked
            .iter()
            .filter_map(|a| self.wall_take(self.run_pair(a.pair)?, a.seed, a.take))
            .collect();
        self.wall.asked = asked;
        self.tally();
        fx.push(Effect::Send(Command::WallTakes { takes }));
    }

    /// The pair's three slots from its `shown`, their takes asked (with the next pair's first three), and what of
    /// them has already come loaded into the players.
    fn fill_slots(&mut self, fx: &mut Vec<Effect>) {
        self.ask(fx);
        let pair = self.vm.review.pair;
        let mine = self.wall.asked.iter().take_while(|a| Some(a.pair) == pair).count();
        self.vm.review.slots = self.wall.asked[..mine]
            .iter()
            .map(|a| WallSlot {
                seed: a.seed,
                take: a.take,
                story: a.story.clone(),
                problem: a.problem.clone(),
            })
            .collect();
        if self.vm.review.heard >= mine {
            self.vm.review.heard = 0;
        }
        self.load_players(fx);
    }

    /// The players start over with the slots: cleared, then each slot's picture and sound as far as they came, the
    /// heard one heard, paused or playing as the wall is. With Review closed, nothing: they get it when it opens.
    fn load_players(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.view != View::Review {
            self.wall.behind = true;
            return;
        }
        self.wall.behind = false;
        fx.push(Effect::Wall(WallCmd::Clear));
        let n = self.vm.review.slots.len();
        for slot in 0..n {
            self.load_slot(slot, fx);
            let a = &self.wall.asked[slot];
            if let Some(audio) = &a.audio {
                fx.push(Effect::Wall(WallCmd::Sound {
                    slot,
                    take: a.take,
                    audio: audio.clone(),
                }));
            }
        }
        if n > 0 {
            fx.push(Effect::Wall(WallCmd::Listen(Some(self.vm.review.heard))));
            fx.push(Effect::Wall(WallCmd::Pause(self.vm.review.paused)));
        }
    }

    /// The running page's count of each pair's takes asked and come.
    fn tally(&mut self) {
        let mut takes: BTreeMap<usize, PairTakes> = BTreeMap::new();
        for a in &self.wall.asked {
            let t = takes.entry(a.pair).or_default();
            t.asked += 1;
            if a.story.is_some() || a.problem.is_some() {
                t.come += 1;
            }
        }
        self.vm.review.takes = takes;
    }

    /// A slot's picture into its player, with the highlights when they are on; nothing before it has come.
    fn load_slot(&self, slot: usize, fx: &mut Vec<Effect>) {
        let Some(a) = self.wall.asked.get(slot) else {
            return;
        };
        let (Some(frames), Some(story)) = (&a.frames, &a.story) else {
            return;
        };
        fx.push(Effect::Wall(WallCmd::Load {
            slot,
            take: a.take,
            frames: frames.clone(),
            moments: self.vm.review.highlights.then(|| story::highlights(story)),
        }));
    }

    /// A slot's three card frames in place of its video, when its story has them.
    fn still(&self, slot: usize, fx: &mut Vec<Effect>) {
        let times = self
            .vm
            .review
            .slots
            .get(slot)
            .and_then(|w| w.story.as_ref())
            .and_then(story::card_times);
        if let Some(times) = times {
            fx.push(Effect::Wall(WallCmd::Stills { slot, times }));
        }
    }

    /// Hear slot `i`: the others muted. With card frames up, the heard one plays its video again and the one left
    /// shows its frames.
    fn listen(&mut self, i: usize, fx: &mut Vec<Effect>) {
        let was = self.vm.review.heard;
        if i >= self.vm.review.slots.len() || i == was {
            return;
        }
        self.vm.review.heard = i;
        if self.vm.review.stills {
            self.load_slot(i, fx);
            if let Some(a) = self.wall.asked.get(i)
                && let Some(audio) = &a.audio
            {
                fx.push(Effect::Wall(WallCmd::Sound {
                    slot: i,
                    take: a.take,
                    audio: audio.clone(),
                }));
            }
            self.still(was, fx);
        }
        fx.push(Effect::Wall(WallCmd::Listen(Some(i))));
    }

    /// A wall take of `pair` with fight `seed`: the pair's whole fight, its intro as Settings' intro card says (with
    /// REMATCH on a rematch when that switch is on) and its damage numbers' size.
    fn wall_take(&self, pair: &RunPair, seed: u64, take: TakeId) -> Option<WallTake> {
        let mut draft = pair.draft.clone()?;
        draft.seed = Some(seed);
        let choices = draft.show.unwrap_or_else(|| ShowChoices::of(&self.vm.settings));
        Some(WallTake {
            take,
            rematch: choices.rematch_text && pair.show.rematch,
            intro: self.intro_plan(choices.intro, &draft.everyone_in(draft.game), None),
            number_size: crate::model::number_scale(choices.number_size),
            draft,
        })
    }
}
