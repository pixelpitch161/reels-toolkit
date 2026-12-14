//! The review wall in the state (UR3): which pair of the run it shows, its three fights and their takes, which one
//! is heard, and its keys.
//!
//! Built in Task 7 of the autopilot plan; until then the wall shows nothing and takes no take.

use std::sync::Arc;

use super::{AppState, Effect};
use crate::model::TakeId;
use crate::model::story::StoryView;
use crate::model::take::{AudioTake, FrameSource};
use crate::seam::Event;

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

/// What the wall keeps beside the view: built in Task 7.
#[derive(Debug, Default)]
pub(crate) struct Wall {}

impl AppState {
    /// One of the wall's actions.
    pub(super) fn wall_action(&mut self, _action: WallAction, _fx: &mut Vec<Effect>) {}

    /// A take's answer the wall may own: `None` when it was the wall's (taken here), else the event back for the
    /// desk.
    pub(super) fn wall_event(&mut self, event: Event, _fx: &mut Vec<Effect>) -> Option<Event> {
        Some(event)
    }

    /// Whether `take` is one of the wall's.
    #[expect(dead_code, reason = "the wall's takes come in the autopilot plan's Task 7")]
    pub(crate) fn wall_owns(&self, _take: TakeId) -> bool {
        false
    }

    /// The Review view was opened.
    pub(super) fn wall_opened(&mut self, _fx: &mut Vec<Effect>) {}

    /// The Review view was left for another.
    pub(super) fn wall_left(&mut self, _fx: &mut Vec<Effect>) {}
}
