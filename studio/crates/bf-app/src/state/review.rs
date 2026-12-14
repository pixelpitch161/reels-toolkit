//! The review wall in the state (UR3): which pair of the run it shows, its three fights and their takes, which one
//! is heard, and its keys.
//!
//! Review shows the first pair of the run waiting on the wall (OnWall, in run order), else the first Skipped one.
//! Its three slots are the pair's fits `order[shown..shown + 3]`. Showing a pair (or M) asks the engine for the
//! takes of its three and of the next pair's first three (`Command::WallTakes`), so the next pair is ready when
//! this one is picked. Take ids come from the desk's own counter (`AppState::last_take`), so the wall's and the
//! desk's never meet; `wall_owns` says which are the wall's and `wall_event` keeps their answers.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::{AppState, Effect};
use crate::model::TakeId;
use crate::model::autopilot::{RunPair, Stage};
use crate::model::draft::ShowChoices;
use crate::model::story::{self, StoryView};
use crate::model::take::{AudioTake, FrameSource, PlayerCmd, TransportAction};
use crate::seam::{Command, Event, WallTake};

/// What the Review view draws from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReviewView {
    /// The run's pair on the wall, by its place in the run.
    pub pair: Option<usize>,
    /// Its three fights (fewer when fewer fit).
    pub slots: Vec<WallSlot>,
    /// The slot whose sound is heard.
    pub heard: usize,
    /// The players play the highlights only.
    pub highlights: bool,
    /// All three are paused.
    pub paused: bool,
    /// The muted players show their card frames (the PC was too slow for three videos at once).
    pub stills: bool,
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
                if p.shown + SLOTS >= p.order.len() {
                    return;
                }
                p.shown += SLOTS;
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
        match event {
            Event::TakePicture { story, frames, .. } => {
                asked.story = Some(story.clone());
                asked.frames = Some(frames);
                if let Some(slot) = slot {
                    self.vm.review.slots[slot].story = Some(story);
                    self.load_slot(slot, fx);
                    if self.vm.review.stills && slot != self.vm.review.heard {
                        self.still(slot, fx);
                    }
                }
            }
            Event::TakeSound { audio, .. } => {
                asked.audio = Some(audio.clone());
                if let Some(slot) = slot {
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
        None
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
        let current = self.vm.review.pair.filter(|&p| self.waits(p));
        let first = self.next_on_wall(None);
        let keep = match (current, first) {
            (Some(c), Some(f)) => c == f || !self.on_wall(f),
            (Some(_), None) => true,
            (None, _) => false,
        };
        if keep && !self.vm.review.slots.is_empty() {
            fx.push(Effect::Wall(WallCmd::Listen(Some(self.vm.review.heard))));
            fx.push(Effect::Wall(WallCmd::Pause(self.vm.review.paused)));
            return;
        }
        let target = if keep { current } else { first };
        if target.is_none() && self.vm.review.pair.is_none() && self.wall.asked.is_empty() {
            return;
        }
        self.show_pair(target, fx);
    }

    /// The Review view was left for another: the wall pauses and goes silent.
    pub(super) fn wall_left(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.review.pair.is_some() {
            fx.push(Effect::Wall(WallCmd::Pause(true)));
            fx.push(Effect::Wall(WallCmd::Listen(None)));
        }
    }

    /// While Review is open, a wall whose pair no longer waits (or that has none while one waits) moves to the
    /// first pair waiting. Meant for the end of `poll_upkeep`, beside `autopilot_tick` (the thread wires it at the
    /// merge: `state/mod.rs` is shared).
    #[expect(dead_code, reason = "called from poll_upkeep once the autopilot lanes are merged")]
    pub(crate) fn wall_tick(&mut self, fx: &mut Vec<Effect>) {
        if self.vm.view != crate::model::View::Review {
            return;
        }
        let shown = self.vm.review.pair;
        if shown.is_some_and(|p| self.waits(p)) {
            return;
        }
        let next = self.next_on_wall(shown);
        if next != shown {
            self.show_pair(next, fx);
        }
    }

    /// The run's pair at `i`.
    fn run_pair(&self, i: usize) -> Option<&RunPair> {
        self.vm.autopilot.book.run.as_ref()?.pairs.get(i)
    }

    fn run_pair_mut(&mut self, i: usize) -> Option<&mut RunPair> {
        self.vm.autopilot.book.run.as_mut()?.pairs.get_mut(i)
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

    /// The pair's three slots from its `shown`, their takes asked (with the next pair's first three), and what of
    /// them has already come loaded into the players.
    fn fill_slots(&mut self, fx: &mut Vec<Effect>) {
        let pair = self.vm.review.pair;
        let three = |p: &RunPair| p.order.iter().skip(p.shown).take(SLOTS).copied().collect::<Vec<_>>();
        let mine = pair.and_then(|i| self.run_pair(i)).map(three).unwrap_or_default();
        let next = pair.and_then(|i| self.next_on_wall(Some(i)));
        let theirs = next.and_then(|i| self.run_pair(i)).map(three).unwrap_or_default();
        let wanted: Vec<(usize, u64)> = mine
            .iter()
            .map(|&seed| (pair.unwrap_or_default(), seed))
            .chain(theirs.iter().map(|&seed| (next.unwrap_or_default(), seed)))
            .collect();
        // A take already asked for the same pair and fight is kept, with what of it came (the next pair's three,
        // asked while this one showed, are ready when it comes); the rest are new.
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
        let had = !old.is_empty() || !self.vm.review.slots.is_empty();
        self.wall.asked = asked;
        self.vm.review.slots = self.wall.asked[..mine.len()]
            .iter()
            .map(|a| WallSlot {
                seed: a.seed,
                take: a.take,
                story: a.story.clone(),
                problem: a.problem.clone(),
            })
            .collect();
        if !takes.is_empty() || had {
            fx.push(Effect::Send(Command::WallTakes { takes }));
        }
        fx.push(Effect::Wall(WallCmd::Clear));
        let n = self.vm.review.slots.len();
        if self.vm.review.heard >= n {
            self.vm.review.heard = 0;
        }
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
            intro: self.intro_plan(choices.intro, &draft.fighters, None),
            number_size: crate::model::number_scale(choices.number_size),
            draft,
        })
    }

    /// The book changed by the wall (a pick, a skip, M): kept on disk.
    fn save_book(&self, fx: &mut Vec<Effect>) {
        fx.push(Effect::SaveAutopilot(self.vm.autopilot.book.clone()));
    }
}
