//! Takes: `LoadTake`, the picture and the sound of one seed.
//!
//! **How a take is made.** `LoadTake` starts one worker thread. In order it makes the draft's fight file, fights
//! the seed with recording on, makes the show (a fight with no K.O. ends here, in words), reads the story and its
//! verdict, builds the picture and sends `TakePicture` (the story as the interface shows it and the engine's own
//! frames, [`PictureSource`]). Then it builds the soundtrack, runs the three sound checks (`levels`, `loudness`,
//! `band`, beside each other) and makes the lanes, and sends `TakeSound` with the master as `f32` and the Music
//! view. A fight that fits the story can still fail a check: that is a check line on Music, never a failed take.
//!
//! **A Bar Fight's take** is made the same way from its own parts, as its render job makes its video: the seed's
//! match played by `bf_barfight` with its shots' paths (a match with no K.O. ends here, in words), its story judged
//! against Bar Fight's beat sheet (`bf_story::bar::judge`, hit points shown times ten, ruling R50), its picture
//! ([`bf_shows::build_bar_picture`], [`BarPictureSource`]) and its soundtrack ([`bf_content::build_bar_soundtrack`]),
//! its loop joined and checked as a turn-based fight's ([`bf_export::checks::bar::sound_checks`]).
//!
//! **The newest take wins.** A newer `LoadTake` silences every older take at once (its cancel flag): an older
//! worker stops before its next stage and sends nothing more. A soundtrack being built cannot be interrupted, so
//! one that is replaced is finished and thrown away. The new worker first waits, up to a second (`HUSH_WAIT`; a
//! send takes far less), for any older one that is in the middle of sending an event, so nothing of an older take
//! arrives after the first event of a newer one. A late event would in any case be ignored by the state, which
//! takes only the take id it asked for last. Only one soundtrack is built at a time (a turn the workers pass on, never a lock held by
//! the handler): a replaced take that is still waiting for its turn gives up, so quick clicks through the seeds
//! never build several half-gigabyte soundtracks together. A new take may therefore wait for the replaced build
//! (about 4 s) before its own starts. The takes waiting for the turn stand in a line ([`SoundLine`]): the desk's take
//! goes first, then the wall's in the order of its newest set (the pair shown before the next pair), so the sound
//! follows what the owner is looking at.
//!
//! **Kept takes.** The last [`KEEP`] finished takes are kept, keyed by the fight file's text, so going back to a
//! seed answers at once. A kept take holds the picture, the story view, the `f32` master and the Music view: the
//! `f64` master and the stems (about half a gigabyte) are dropped as soon as the checks and the lanes are made.
//!
//! **Wall takes.** `WallTakes` asks for the takes the autopilot's review wall wants now, in its order (the pair
//! shown first, then the next pair). Each is made as a desk take is, on a thread of its own, its picture sent after
//! the one before it in the set has sent its own (or ended), so the pictures come in the wall's order. A wall take in
//! progress that the newest set no longer holds is silenced before its next stage, as a replaced desk take is; one
//! the newest set still holds goes on and is not started again. Wall takes and desk takes never silence each other:
//! a `LoadTake` silences only desk takes and a `WallTakes` only wall takes. They share the one-soundtrack turn, the
//! desk's take ahead of the wall's.
//! Finished wall takes are kept apart from the desk's: the last [`KEEP_WALL`], keyed by the fight file's text, so a
//! take wanted again answers at once.
//!
//! **Failures.** Every failure is `TakeFailed` with a plain sentence. A panic on the worker is caught there and is
//! also `TakeFailed` ("Something went wrong while making the take, so it stopped. Try again."), unless a newer take
//! has replaced it. The engine's ending silences every take; a soundtrack being built then finishes by itself.
//!
//! **A Stage Dive take** is made the same way from its own parts ([`dive::take`]): its match, its story, its
//! picture and its soundtrack.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use bf_content::ContentError;
use bf_core::fightfile::{FightFile, Game};
use bf_core::show::{Show, ShowError};
use bf_export::checks::{BandPlan, CheckResult, as_wav16, band_of, levels, loudness};
use bf_export::fix::Fixed;
use bf_picture::page::BarPicture;
use bf_picture::ring::Picture;
use bf_sound::master::Soundtrack;
use bf_story::{BarSheet, BeatSheet, Candidate, Story};

use super::convert::{self, plain};
use super::search::story_view;
use super::{Ctx, dive, files, panic_sentence};
use crate::model::TakeId;
use crate::model::draft::Draft;
use crate::model::story::StoryView;
use crate::model::take::{AudioTake, CheckLine, Frame, FrameSource, Lane, LaneGroup, MusicView};
use crate::seam::{Command, Event};
use crate::wording;

/// How many finished takes are kept.
pub const KEEP: usize = 3;
/// How many finished wall takes are kept (two pairs' three fights).
pub const KEEP_WALL: usize = 6;
/// What a take's worker does, in the panic sentence.
const WHAT: &str = "making the take";
/// A beat is sounding when its RMS is above -50 dBFS: its mean square above (10 ^ (-50 / 20)) ^ 2.
const SOUNDING_MS: f64 = 1e-5;
/// How long a new take waits at most for an older one to finish sending an event.
const HUSH_WAIT: Duration = Duration::from_secs(1);

/// The frames of a take: the engine's picture, drawn on demand on any thread.
///
/// Each frame is `Picture::frame_reported`, exactly as the render job draws it, so the preview shows the frames the
/// video will hold. A frame whose report says a shape could not be drawn the way the reference does is a frame the
/// render refuses; the preview refuses it too, by panicking, which is how a frame source says a frame failed: the
/// preview's scheduler catches it, marks the frame failed and keeps its thread (widget rule 11). `Picture::frame`
/// is not used because it stops a debug build on such a frame and lets a release build show it.
pub struct PictureSource(pub Arc<Picture>);

impl FrameSource for PictureSource {
    fn frames(&self) -> u32 {
        u32::try_from(self.0.nf()).unwrap_or(u32::MAX)
    }

    fn draw(&self, f: u32) -> Frame {
        let (img, _, report) = self.0.frame_reported(f as usize);
        assert!(
            report.hull_errors == 0,
            "frame {f}: {} of its shapes could not be drawn the way the reference does",
            report.hull_errors
        );
        Frame {
            w: u32::try_from(img.w).unwrap_or(u32::MAX),
            h: u32::try_from(img.h).unwrap_or(u32::MAX),
            rgb: img.data.into(),
        }
    }
}

/// The frames of a Bar Fight take: its picture, drawn on demand on any thread, each frame `BarPicture::frame`, exactly
/// as its render job draws it.
pub struct BarPictureSource(pub Arc<BarPicture>);

impl FrameSource for BarPictureSource {
    fn frames(&self) -> u32 {
        u32::try_from(self.0.nf()).unwrap_or(u32::MAX)
    }

    fn draw(&self, f: u32) -> Frame {
        let img = self.0.frame(f as usize);
        Frame {
            w: u32::try_from(img.w).unwrap_or(u32::MAX),
            h: u32::try_from(img.h).unwrap_or(u32::MAX),
            rgb: img.data.into(),
        }
    }
}

/// Where a stem sounds, in seconds: the beats (`beat_samples` long, the last one possibly shorter) whose RMS over
/// both channels is above -50 dBFS, with neighbouring beats joined into one stretch.
pub fn sounding(stem: &[[f64; 2]], beat_samples: usize) -> Vec<(f32, f32)> {
    if beat_samples == 0 {
        return Vec::new();
    }
    let sr = bf_sound::SR as f64;
    let at = |sample: usize| (sample as f64 / sr) as f32;
    let mut out = Vec::new();
    let mut open: Option<usize> = None;
    for (i, beat) in stem.chunks(beat_samples).enumerate() {
        let start = i * beat_samples;
        let sum: f64 = beat.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum();
        // a NaN is not sounding
        let loud = sum / (2 * beat.len()) as f64 > SOUNDING_MS;
        match (loud, open) {
            (true, None) => open = Some(start),
            (false, Some(from)) => {
                out.push((at(from), at(start)));
                open = None;
            }
            _ => {}
        }
    }
    if let Some(from) = open {
        out.push((at(from), at(stem.len())));
    }
    out
}

/// A stem's name as shown: sentence case, an underscore read as a space ("band_hits" -> "Band hits").
fn stem_name(stem: &str) -> String {
    wording::display_name(&stem.replace('_', " "))
}

/// Which of the two fighters plays on a stem: the one whose bus (`buses`, compared without case) it is.
fn fighter_of(stem: &str, buses: [&str; 2]) -> Option<usize> {
    buses.iter().position(|b| b.to_lowercase() == stem.to_lowercase())
}

/// The name of a stem's lane, as [`lanes`] names it: the name as shown of the fighter whose bus it is (`names` and
/// `buses`, left corner first), else the stem in sentence case. The band's player of a fighter's instrument is told
/// from the fighter: "Band drums" beside the DRUMS' "Drums".
pub fn lane_name(stem: &str, names: [&str; 2], buses: [&str; 2]) -> String {
    if let Some(k) = fighter_of(stem, buses) {
        return wording::display_name(names[k]);
    }
    let name = stem_name(stem);
    if names.iter().any(|n| wording::display_name(n) == name) {
        stem_name(&format!("band {stem}"))
    } else {
        name
    }
}

/// Each stem as `f32`, keyed by its lane's name ([`lane_name`]), for hearing a lane alone.
pub fn stems_by_lane(
    stems: &BTreeMap<String, Vec<[f64; 2]>>,
    names: [&str; 2],
    buses: [&str; 2],
) -> Vec<(String, Arc<[[f32; 2]]>)> {
    stems
        .iter()
        .map(|(stem, samples)| {
            let sound: Arc<[[f32; 2]]> = samples.iter().map(|f| [f[0] as f32, f[1] as f32]).collect();
            (lane_name(stem, names, buses), sound)
        })
        .collect()
}

/// The Music screen's lanes: one per stem. The stem of a fighter's bus (`buses`, [`bf_content::fighter_buses`]) is a
/// `Fighters` lane with that fighter's colour and its name as shown (`names`), the fighters first in their order;
/// every other stem is a `Band` lane ([`lane_name`]). `beat` is the beat in seconds: where a stem sounds is read beat
/// by beat ([`sounding`]).
pub fn lanes(
    stems: &BTreeMap<String, Vec<[f64; 2]>>,
    names: [&str; 2],
    buses: [&str; 2],
    colors: [[u8; 3]; 2],
    beat: f64,
) -> Vec<Lane> {
    let beat_samples = {
        let n = (beat * bf_sound::SR as f64).round();
        if n.is_finite() && n >= 1.0 { n as usize } else { 0 }
    };
    let fighter = |stem: &str| fighter_of(stem, buses);
    let mut fighters: Vec<(usize, Lane)> = Vec::new();
    let mut band = Vec::new();
    for (stem, samples) in stems {
        let clips = sounding(samples, beat_samples);
        match fighter(stem) {
            Some(k) => fighters.push((
                k,
                Lane {
                    group: LaneGroup::Fighters,
                    name: lane_name(stem, names, buses),
                    color: Some(colors[k]),
                    clips,
                },
            )),
            None => band.push(Lane {
                group: LaneGroup::Band,
                name: lane_name(stem, names, buses),
                color: None,
                clips,
            }),
        }
    }
    fighters.sort_by_key(|(k, _)| *k);
    fighters.into_iter().map(|(_, lane)| lane).chain(band).collect()
}

/// The fight's moments on the Music screen, in time order: the title card at 0, "Fight" at FIGHT!, each lead
/// change, each fighter's first desperation move (the first use of its low ability), the K.O. and the reset. A
/// time that is not a finite, non-negative number is left out.
pub fn markers(story: &Story, show: &Show) -> Vec<(f32, String)> {
    let mut m: Vec<(f64, &str)> = vec![(0.0, "Title card"), (show.grid.t_fight, "Fight")];
    m.extend(story.lc_t.iter().map(|&t| (t, "Lead change")));
    for (k, name) in show.names.iter().enumerate() {
        let low = bf_content::roster()
            .iter()
            .find(|f| &f.name == name)
            .map(|f| f.low.name.as_str());
        // a rework form can show the move by another name (the second form's Horn: FLASHOVER)
        let first = story.firsts.iter().find(|(_, who, ability)| {
            *who == k && low.is_some_and(|low| bf_core::roster::same_move(name, low, ability))
        });
        if let Some(&(t, _, _)) = first {
            m.push((t, "Desperation"));
        }
    }
    m.push((show.t_ko, "K.O."));
    m.push((show.grid.t_reassemble, "Reset"));
    in_time_order(m)
}

/// A Bar Fight's moments on the Music screen, as [`markers`] marks a boxing fight's: the line-up card at 0, "Fight"
/// where turn 1 aims, each lead change, each side's first desperation move (its first low special turn), the K.O.,
/// and the reset where the music runs back into the opening (`bf_content::BarSound`'s show).
pub fn bar_markers(story: &Story, show: &Show) -> Vec<(f32, String)> {
    let mut m: Vec<(f64, &str)> = vec![(0.0, "Line-up card"), (show.grid.t_fight, "Fight")];
    m.extend(story.lc_t.iter().map(|&t| (t, "Lead change")));
    for side in 0..2 {
        // a low special is the one a turn shows at level 0
        let low = story
            .turns
            .iter()
            .find(|t| t.side == side && matches!(t.special, Some((0, _))));
        if let Some(turn) = low {
            m.push((turn.t, "Desperation"));
        }
    }
    m.push((show.t_ko, "K.O."));
    m.push((show.grid.t_reassemble, "Reset"));
    in_time_order(m)
}

/// Moments as Music shows them: in time order, a time that is not a finite, non-negative number left out.
fn in_time_order(mut m: Vec<(f64, &str)>) -> Vec<(f32, String)> {
    m.retain(|(t, _)| t.is_finite() && *t >= 0.0);
    m.sort_by(|a, b| a.0.total_cmp(&b.0));
    m.into_iter().map(|(t, label)| (t as f32, label.to_string())).collect()
}

/// The title of a check's line on Music.
fn check_title(name: &str) -> String {
    match name {
        "levels" => "Loudness".to_string(),
        "loudness" => "Perceived loudness".to_string(),
        "band" => "Fighters above the music".to_string(),
        other => stem_name(other),
    }
}

/// The title a check puts before its own summary ("Levels: the loudness is even ..."), which Music does not repeat
/// under its own title.
fn summary_title(name: &str) -> Option<&'static str> {
    match name {
        "levels" => Some("Levels"),
        "loudness" => Some("Perceived loudness"),
        "band" => Some("Band"),
        _ => None,
    }
}

/// A check's summary as the note under its line: without the check's own "{title}: " in front, as a sentence.
fn check_note(name: &str, summary: &str) -> String {
    let text = summary_title(name)
        .and_then(|title| summary.strip_prefix(title))
        .and_then(|rest| rest.strip_prefix(": "))
        .unwrap_or(summary);
    plain(&text)
}

/// The check lines of Music: "Loudness" for `levels`, "Perceived loudness" for `loudness`, "Fighters above the
/// music" for `band`, in the order given; each note is the check's own sentence, without the check's own title in
/// front ("Levels: the loudness is even ..." is noted "The loudness is even ...").
pub fn check_lines(results: &[CheckResult]) -> Vec<CheckLine> {
    results
        .iter()
        .map(|r| CheckLine {
            title: check_title(r.name),
            pass: r.pass,
            note: check_note(r.name, &r.summary),
        })
        .collect()
}

/// Why seed `seed` has no show, as a sentence: no K.O., or a recording that does not belong to the fight file
/// (whose own words list names in code form), or the tempo's own sentence.
fn show_problem(seed: u64, e: &ShowError) -> String {
    match e {
        ShowError::NoKo => {
            format!("Seed {seed} has no K.O. before 58 s, so it cannot be made into a video. Pick another seed.")
        }
        ShowError::Names { .. } | ShowError::Winner(_) | ShowError::Event { .. } => format!(
            "The fight of seed {seed} does not match this fight file, so it cannot be shown. Pick the seed again, \
             and if this stays, pick another seed."
        ),
        ShowError::Tempo(_) => plain(e),
    }
}

/// A lock that a panic elsewhere cannot poison for good.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A finished take, as it is kept.
#[derive(Clone)]
struct Kept {
    /// The fight file's text.
    key: String,
    story: StoryView,
    frames: Arc<dyn FrameSource>,
    audio: AudioTake,
    music: MusicView,
}

/// Puts `take` first in `kept`, replacing one of the same key, and returns what no longer fits past `most` (to be dropped
/// outside the lock: a picture is large). Only the newest take keeps its stems: every older one drops them, as the
/// `f64` master is dropped (freeing a buffer is quick, so they are dropped here).
fn keep(kept: &mut Vec<Kept>, take: Kept, most: usize) -> Vec<Kept> {
    kept.retain(|k| k.key != take.key);
    for older in kept.iter_mut() {
        older.audio.stems = Vec::new();
    }
    kept.insert(0, take);
    if kept.len() > most {
        kept.split_off(most)
    } else {
        Vec::new()
    }
}

/// The kept take of `key`, moved first.
fn kept_take(kept: &mut Vec<Kept>, key: &str) -> Option<Kept> {
    let i = kept.iter().position(|k| k.key == key)?;
    let take = kept.remove(i);
    kept.insert(0, take.clone());
    Some(take)
}

/// One take's right to send: silenced by a newer take or the engine's ending. While it is sending, `speaking` is
/// set, so a newer take can wait until it is done.
struct Voice {
    quiet: Arc<AtomicBool>,
    speaking: AtomicBool,
    /// Set once the take has sent its picture or ended (a wall take after it in its set waits for this).
    pictured: AtomicBool,
    /// Its place in the line for the soundtrack turn ([`SoundLine`]): 0 for the desk's take, 1 + its index in the
    /// wall's newest set for a wall take.
    place: AtomicUsize,
}

impl Voice {
    fn new(ctx: &Ctx) -> Voice {
        Voice {
            quiet: ctx.cancel_flag(),
            speaking: AtomicBool::new(false),
            pictured: AtomicBool::new(false),
            place: AtomicUsize::new(0),
        }
    }
}

/// Clears `speaking` when the send is over, even by a panic.
struct Said<'a>(&'a AtomicBool);

impl Drop for Said<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Voice {
    /// Whether this take may still send.
    fn heard(&self, ctx: &Ctx) -> bool {
        !self.quiet.load(Ordering::SeqCst) && !ctx.stopping()
    }

    /// Sends `e` unless the take has been silenced; whether it was sent. `speaking` is set before the flag is read
    /// (both sequentially consistent), so a newer take that set the flag and then sees `speaking` clear knows this
    /// take will send nothing more.
    fn say(&self, ctx: &Ctx, e: Event) -> bool {
        self.speaking.store(true, Ordering::SeqCst);
        let _said = Said(&self.speaking);
        if self.heard(ctx) {
            ctx.emit(e);
            true
        } else {
            false
        }
    }
}

/// How long a take waiting in the [`SoundLine`] sleeps at most before it looks again, so it sees the engine's ending
/// (which wakes nobody) soon. A finished turn, a silenced take and a new wall order wake the line at once.
const LINE_WAKE: Duration = Duration::from_millis(50);

/// The line for the turn to build a soundtrack: one at a time, the waiting take with the lowest
/// [`Voice::place`] next (the first to arrive among equals). A take that is silenced leaves the line.
#[derive(Default)]
struct SoundLine {
    line: Mutex<Line>,
    moved: Condvar,
}

#[derive(Default)]
struct Line {
    /// A soundtrack is being built.
    busy: bool,
    /// The takes waiting, in the order they came.
    waiting: Vec<Arc<Voice>>,
}

impl SoundLine {
    /// Wakes every take in the line to look again: after a take was silenced or the wall's order changed. The lock is
    /// taken first, so a take that has looked but not yet gone to sleep cannot miss it.
    fn stir(&self) {
        drop(lock(&self.line));
        self.moved.notify_all();
    }
}

/// The turn to build a soundtrack, given back when dropped.
struct SoundTurn<'a>(&'a SoundLine);

impl SoundTurn<'_> {
    /// Waits in the line for the turn; `None` once the take is silenced (or the engine ends) while it waits.
    fn take<'a>(sound: &'a SoundLine, me: &Arc<Voice>, ctx: &Ctx) -> Option<SoundTurn<'a>> {
        let mut line = lock(&sound.line);
        line.waiting.push(me.clone());
        loop {
            if !me.heard(ctx) {
                line.waiting.retain(|v| !Arc::ptr_eq(v, me));
                drop(line);
                sound.moved.notify_all();
                return None;
            }
            let next = line
                .waiting
                .iter()
                .filter(|v| v.heard(ctx))
                .min_by_key(|v| v.place.load(Ordering::SeqCst));
            if !line.busy && next.is_some_and(|v| Arc::ptr_eq(v, me)) {
                line.waiting.retain(|v| !Arc::ptr_eq(v, me));
                line.busy = true;
                return Some(SoundTurn(sound));
            }
            line = sound
                .moved
                .wait_timeout(line, LINE_WAKE)
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .0;
        }
    }
}

impl Drop for SoundTurn<'_> {
    fn drop(&mut self) {
        lock(&self.0.line).busy = false;
        self.0.moved.notify_all();
    }
}

/// What this handler keeps between commands: the desk's takes still running (to silence them), the wall's takes
/// started for its newest set, the kept takes of each, and the line for the turn to build a soundtrack.
#[derive(Default)]
pub struct State {
    voices: Vec<Arc<Voice>>,
    kept: Arc<Mutex<Vec<Kept>>>,
    wall: Vec<(TakeId, Arc<Voice>)>,
    wall_kept: Arc<Mutex<Vec<Kept>>>,
    sound: Arc<SoundLine>,
}

/// Takes one command and returns at once; each take is made on its own thread.
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    if let Command::WallTakes { takes } = command {
        wall_takes(state, ctx, takes);
        return;
    }
    let Command::LoadTake {
        take,
        draft,
        rematch,
        intro,
        number_size,
    } = command
    else {
        return;
    };
    // A voice whose worker has ended is held by this state alone (newer workers may hold it a while longer).
    state.voices.retain(|v| Arc::strong_count(v) > 1);
    // The older takes are silenced before `ctx.spawn`, not after it returns: the handshake in `Voice::say` needs
    // every older flag set before the new worker looks at their `speaking`. If the thread cannot start, the new take
    // still ends in `TakeFailed` (spawn's answer), and silencing the old ones is right either way.
    for v in &state.voices {
        v.quiet.store(true, Ordering::SeqCst);
    }
    state.sound.stir();
    let voice = Arc::new(Voice::new(ctx));
    let worker = Worker {
        take,
        rematch,
        intro,
        number_size,
        me: voice.clone(),
        older: state.voices.clone(),
        after: None,
        kept: state.kept.clone(),
        keep: KEEP,
        sound: state.sound.clone(),
    };
    if ctx.spawn(
        "engine: take",
        WHAT,
        move |ctx| worker.run(&ctx, &draft),
        move |problem| Event::TakeFailed { take, problem },
    ) {
        state.voices.push(voice);
    }
}

/// The wall's newest set: the started takes it no longer holds are silenced, those it still holds go on, and the
/// rest are started in its order, each after the one before it in the set (see the module's words).
fn wall_takes(state: &mut State, ctx: &Ctx, takes: Vec<crate::seam::WallTake>) {
    let (still, dropped): (Vec<_>, Vec<_>) = std::mem::take(&mut state.wall)
        .into_iter()
        .partition(|(id, _)| takes.iter().any(|t| t.take == *id));
    // silenced before any new worker starts, as `handle` does for the desk (the handshake in `Voice::say`)
    for (_, v) in &dropped {
        v.quiet.store(true, Ordering::SeqCst);
    }
    // the line for the soundtrack follows the newest set's order
    for (id, v) in &still {
        if let Some(i) = takes.iter().position(|t| t.take == *id) {
            v.place.store(1 + i, Ordering::SeqCst);
        }
    }
    state.sound.stir();
    let older: Vec<Arc<Voice>> = dropped
        .into_iter()
        .map(|(_, v)| v)
        .filter(|v| Arc::strong_count(v) > 1)
        .collect();
    let mut started = still;
    let mut before: Option<Arc<Voice>> = None;
    for (i, t) in takes.into_iter().enumerate() {
        if let Some((_, v)) = started.iter().find(|(id, _)| *id == t.take) {
            before = Some(v.clone());
            continue;
        }
        let voice = Arc::new(Voice::new(ctx));
        voice.place.store(1 + i, Ordering::SeqCst);
        let worker = Worker {
            take: t.take,
            rematch: t.rematch,
            intro: t.intro,
            number_size: t.number_size,
            me: voice.clone(),
            older: older.clone(),
            after: before.clone(),
            kept: state.wall_kept.clone(),
            keep: KEEP_WALL,
            sound: state.sound.clone(),
        };
        let (take, draft) = (t.take, t.draft);
        if ctx.spawn(
            "engine: wall take",
            WHAT,
            move |ctx| worker.run(&ctx, &draft),
            move |problem| Event::TakeFailed { take, problem },
        ) {
            started.push((take, voice.clone()));
        } else {
            // never made: the take after it does not wait for it
            voice.pictured.store(true, Ordering::SeqCst);
        }
        before = Some(voice);
    }
    state.wall = started;
}

/// Tests: a take with this number panics as it starts.
#[cfg(test)]
const PANICS: TakeId = 9_999;
/// Tests: a take with this number panics once a newer take has replaced it.
#[cfg(test)]
const PANICS_REPLACED: TakeId = 9_998;

/// One take's worker.
struct Worker {
    take: TakeId,
    /// What the take's card shows beyond the fight file ([`convert::dress_card`]).
    rematch: bool,
    intro: crate::seam::IntroPlan,
    /// Settings' "Damage numbers" ([`Command::LoadTake`]).
    number_size: f64,
    me: Arc<Voice>,
    /// The takes before it, already silenced.
    older: Vec<Arc<Voice>>,
    /// A wall take: the take before it in its set, whose picture goes first.
    after: Option<Arc<Voice>>,
    /// The kept takes it looks in and joins (the desk's or the wall's), and how many of them are kept.
    kept: Arc<Mutex<Vec<Kept>>>,
    keep: usize,
    sound: Arc<SoundLine>,
}

impl Worker {
    fn run(&self, ctx: &Ctx, draft: &Draft) {
        let deadline = Instant::now() + HUSH_WAIT;
        for v in &self.older {
            while v.speaking.load(Ordering::SeqCst) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let fail = |problem: String| {
            self.me.say(
                ctx,
                Event::TakeFailed {
                    take: self.take,
                    problem,
                },
            )
        };
        match catch_unwind(AssertUnwindSafe(|| self.make(ctx, draft))) {
            Ok(Ok(())) => {}
            Ok(Err(problem)) => {
                fail(problem);
            }
            Err(_) => {
                fail(panic_sentence(WHAT));
            }
        }
        self.me.pictured.store(true, Ordering::SeqCst);
    }

    /// A wall take waits until the take before it in its set has sent its picture (or ended); false once it is
    /// silenced meanwhile.
    fn in_turn(&self, ctx: &Ctx) -> bool {
        if let Some(before) = &self.after {
            while !before.pictured.load(Ordering::SeqCst) {
                if !self.me.heard(ctx) {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        self.me.heard(ctx)
    }

    /// Sends the picture once it is this take's turn ([`Worker::in_turn`]); whether it was sent.
    fn picture(&self, ctx: &Ctx, story: StoryView, frames: Arc<dyn FrameSource>) -> bool {
        let take = self.take;
        let sent = self.in_turn(ctx) && self.me.say(ctx, Event::TakePicture { take, story, frames });
        self.me.pictured.store(true, Ordering::SeqCst);
        sent
    }

    /// Makes the take, sending its events; the words of a failure. Returns quietly once the take is silenced.
    fn make(&self, ctx: &Ctx, draft: &Draft) -> Result<(), String> {
        let (me, take) = (&*self.me, self.take);
        #[cfg(test)]
        {
            if take == PANICS {
                panic!("on purpose");
            }
            if take == PANICS_REPLACED {
                let deadline = Instant::now() + Duration::from_secs(10);
                while me.heard(ctx) && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(2));
                }
                panic!("on purpose, after it was replaced");
            }
        }
        if !me.heard(ctx) {
            return Ok(());
        }
        let mut ff = convert::fight_file(draft)?;
        convert::dress_card(&mut ff, Some(&self.intro), self.rematch);
        ff.picture.number_size = self.number_size;
        let Some(seed) = ff.seed else {
            return Err("Pick a seed first.".to_string());
        };
        let key = ff.to_toml();
        // Bound first, so the lock's guard (a temporary) is dropped before anything is sent.
        let found = kept_take(&mut lock(&self.kept), &key);
        if let Some(k) = found {
            if self.picture(ctx, k.story, k.frames) {
                me.say(
                    ctx,
                    Event::TakeSound {
                        take,
                        audio: k.audio,
                        music: k.music,
                    },
                );
            }
            return Ok(());
        }
        if ff.game == Game::StageDive {
            return self.make_dive(ctx, &ff, seed, key);
        }
        if ff.game == Game::BarFight {
            return self.make_bar(ctx, &ff, seed, key);
        }

        // the fight, its show and its story
        let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed)
            .map_err(|e| plain(&format!("This fight cannot be fought: {e}")))?;
        if !me.heard(ctx) {
            return Ok(());
        }
        let rec = bf_sim::run(&setup, true).map_err(|e| plain(&format!("Seed {seed} cannot be fought: {e}")))?;
        let show = Show::new(&rec, &ff).map_err(|e| show_problem(seed, &e))?;
        let sheet = BeatSheet::for_fight(setup.fighters, ff.bold()).shown_hp(ff.hp_shown());
        let lows = setup.lows();
        let story = bf_story::story(&rec, &show.grid, &sheet, lows);
        let verdict = bf_story::score(&story, &sheet);
        let candidate = Candidate { seed, story, verdict };
        let view = story_view(&candidate, show.grid.t_fight, ff.hp_shown(), ff.game, None);
        let colors = setup.fighters.map(|f| f.color);
        if !me.heard(ctx) {
            return Ok(());
        }

        // the picture
        let rec = Arc::new(rec);
        let mut picture = bf_content::build_picture(Arc::clone(&rec), &ff).map_err(|e| plain(&e))?;
        // as the render does: a subject the lens would blur is kept sharp
        picture.widen_focus();
        let frames: Arc<dyn FrameSource> = Arc::new(PictureSource(Arc::new(picture)));
        if !self.picture(ctx, view.clone(), frames.clone()) {
            return Ok(());
        }

        // the sound: one soundtrack at a time, its f64 buffers dropped as soon as the checks and lanes are made
        let Some(turn) = SoundTurn::take(&self.sound, &self.me, ctx) else {
            return Ok(());
        };
        let mut st = bf_content::build_soundtrack(&rec, &ff).map_err(|e| plain(&e))?;
        // the render fixes a soundtrack that would fail a sound check (the fighters under the music, the
        // loudness, the loop point); Music plays and checks the same
        let plan = BandPlan::of(&ff);
        let fixes = match &plan {
            Ok(plan) => bf_export::fix::fix_sound(&mut st, &show, plan),
            Err(_) => Vec::new(),
        };
        if !me.heard(ctx) {
            // finished, and thrown away
            return Ok(());
        }
        let names = [show.names[0].as_str(), show.names[1].as_str()];
        let buses = bf_content::fighter_buses(&ff).map_err(|e| plain(&e))?;
        let buses = [buses[0].as_str(), buses[1].as_str()];
        let (mut checks, lanes) = sound_views(&st, &show, &plan, names, buses, colors);
        note_fixes(&mut checks, &fixes);
        // as the render does (`bf_export::checks::never_stop`), a check its fix could not put right is only
        // noted: no check stops a video, so none keeps the take off the queue
        let_through(&mut checks);
        let audio = audio_of(&st, names, buses);
        drop(st);
        drop(turn);
        let music = MusicView {
            checks,
            lanes,
            markers: markers(&candidate.story, &show),
        };
        self.finish(ctx, key, view, frames, audio, music);
        Ok(())
    }

    /// A Bar Fight's take of `seed` under its fight file `ff` (`key` its text), made as [`Worker::make`] makes a
    /// boxing take, from the Bar Fight's own parts (see the module's words).
    fn make_bar(&self, ctx: &Ctx, ff: &FightFile, seed: u64, key: String) -> Result<(), String> {
        let me = &*self.me;
        // the match, its story and its picture
        let setup = bf_barfight::Setup::from_fight_file(ff, seed).map_err(|e| convert::bar_problem(&e))?;
        if !me.heard(ctx) {
            return Ok(());
        }
        let m = bf_barfight::run(&setup, true);
        if m.winner.is_none() || m.t_ko.is_none() {
            return Err(format!(
                "Seed {seed} has no K.O., so it cannot be made into a video. Pick another seed."
            ));
        }
        let sheet = BarSheet::new();
        let candidate = bf_story::bar::judge(&m, &sheet);
        let view = story_view(&candidate, m.clock.t_aim(1), sheet.hp_x, Game::BarFight, None);
        if !me.heard(ctx) {
            return Ok(());
        }
        let m = Arc::new(m);
        let picture = bf_shows::build_bar_picture(Arc::clone(&m), ff).map_err(|e| plain(&e))?;
        let frames: Arc<dyn FrameSource> = Arc::new(BarPictureSource(Arc::new(picture)));
        if !self.picture(ctx, view.clone(), frames.clone()) {
            return Ok(());
        }

        // the sound, as the render job makes it: one soundtrack at a time
        let Some(turn) = SoundTurn::take(&self.sound, &self.me, ctx) else {
            return Ok(());
        };
        let mut st = bf_content::build_bar_soundtrack(&m, ff).map_err(|e| plain(&e))?;
        let show = bf_content::BarSound::of(&m).map_err(|e| plain(&e))?.show;
        let fixes = bf_export::fix::fix_bar_sound(&mut st);
        if !me.heard(ctx) {
            // finished, and thrown away
            return Ok(());
        }
        let names = [show.names[0].as_str(), show.names[1].as_str()];
        let buses = bf_content::bar_fighter_buses(ff).map_err(|e| plain(&e))?;
        let buses = [buses[0].as_str(), buses[1].as_str()];
        let colors = names.map(files::color_of);
        let lanes = lanes(&st.stems, names, buses, colors, show.grid.beat);
        let mut checks = bar_checks(&m, ff, &st).map_err(|e| plain(&e))?;
        note_fixes(&mut checks, &fixes);
        let_through(&mut checks);
        let audio = audio_of(&st, names, buses);
        drop(st);
        drop(turn);
        let music = MusicView {
            checks,
            lanes,
            markers: bar_markers(&candidate.story, &show),
        };
        self.finish(ctx, key, view, frames, audio, music);
        Ok(())
    }

    /// Keeps the finished take and sends its sound, unless it was silenced meanwhile.
    fn finish(
        &self,
        ctx: &Ctx,
        key: String,
        story: StoryView,
        frames: Arc<dyn FrameSource>,
        audio: AudioTake,
        music: MusicView,
    ) {
        if !self.me.heard(ctx) {
            return;
        }
        let gone = keep(
            &mut lock(&self.kept),
            Kept {
                key,
                story,
                frames,
                audio: audio.clone(),
                music: music.clone(),
            },
            self.keep,
        );
        drop(gone);
        self.me.say(
            ctx,
            Event::TakeSound {
                take: self.take,
                audio,
                music,
            },
        );
    }
}

/// Each fix's note after the note of the check line it fixed.
fn note_fixes(checks: &mut [CheckLine], fixes: &[Fixed]) {
    for fix in fixes {
        if let Some(line) = checks.iter_mut().find(|l| l.title == check_title(fix.name)) {
            line.note = format!("{} {}", line.note, fix.note);
        }
    }
}

/// What the player plays of a soundtrack: the master and each stem as `f32` ([`stems_by_lane`]).
fn audio_of(st: &Soundtrack, names: [&str; 2], buses: [&str; 2]) -> AudioTake {
    AudioTake {
        samples: st.master.iter().map(|f| [f[0] as f32, f[1] as f32]).collect(),
        stems: stems_by_lane(&st.stems, names, buses),
    }
}

impl Worker {
    /// Makes a Stage Dive take ([`dive::take`]) after the kept takes were looked in: its picture, then its sound in
    /// the soundtrack turn, kept and sent as a boxing take's are.
    fn make_dive(&self, ctx: &Ctx, ff: &FightFile, seed: u64, key: String) -> Result<(), String> {
        let (me, take) = (&*self.me, self.take);
        let (m, candidate) = dive::take::fight(ff, seed)?;
        let view = dive::take::view(&m, &candidate);
        if !me.heard(ctx) {
            return Ok(());
        }
        let frames = dive::take::frames(&m, ff)?;
        if !self.picture(ctx, view.clone(), frames.clone()) {
            return Ok(());
        }
        let Some(turn) = SoundTurn::take(&self.sound, &self.me, ctx) else {
            return Ok(());
        };
        let (audio, music) = dive::take::sound(&m, ff, &candidate)?;
        drop(turn);
        if !me.heard(ctx) {
            return Ok(());
        }
        let gone = keep(
            &mut lock(&self.kept),
            Kept {
                key,
                story: view,
                frames,
                audio: audio.clone(),
                music: music.clone(),
            },
            self.keep,
        );
        drop(gone);
        me.say(ctx, Event::TakeSound { take, audio, music });
        Ok(())
    }
}

/// Every line of `checks` that fails is passed with a note saying so: the render lets every check through once
/// its fix has run ([`bf_export::checks::never_stop`]), so Music says the video will be made all the same.
pub(super) fn let_through(checks: &mut [CheckLine]) {
    for line in checks.iter_mut().filter(|l| !l.pass) {
        line.pass = true;
        line.note = format!(
            "{} This is only noted and does not stop the render, so the video will be made anyway.",
            line.note.trim_end()
        );
    }
}

/// The check lines of a Bar Fight's soundtrack: its own checks' ([`bf_export::checks::bar::sound_checks`]) that Music
/// has a line for, in Music's order.
fn bar_checks(m: &bf_barfight::Match, ff: &FightFile, st: &Soundtrack) -> Result<Vec<CheckLine>, ContentError> {
    let results = bf_export::checks::bar::sound_checks(m, ff, st, &AtomicBool::new(false))?.unwrap_or_default();
    let line = |name: &str| results.iter().find(|r| r.name == name).cloned();
    let shown: Vec<CheckResult> = ["levels", "loudness", "band"].into_iter().filter_map(line).collect();
    Ok(check_lines(&shown))
}

/// The check lines and the lanes of a soundtrack: `band` (the slowest, about 3 s; by `plan`, the fight's band plan),
/// `levels` with `loudness`, and the lanes run beside each other. The sound checks read the master as its 16-bit file
/// holds it, as `bf_export::checks::pre_render` does.
fn sound_views(
    st: &Soundtrack,
    show: &Show,
    plan: &Result<BandPlan, ContentError>,
    names: [&str; 2],
    buses: [&str; 2],
    colors: [[u8; 3]; 2],
) -> (Vec<CheckLine>, Vec<Lane>) {
    std::thread::scope(|s| {
        let band_r = s.spawn(|| match plan {
            Ok(plan) => band_of(st, show, plan),
            Err(e) => CheckResult {
                name: "band",
                pass: false,
                summary: plain(&format!("The fighters could not be measured against the music: {e}")),
                numbers: BTreeMap::new(),
            },
        });
        let loud_r = s.spawn(|| {
            let master = as_wav16(&st.master);
            [levels(&master), loudness(&master, show)]
        });
        let lanes = lanes(&st.stems, names, buses, colors, show.grid.beat);
        let [levels_r, loudness_r] = loud_r.join().unwrap_or_else(|p| std::panic::resume_unwind(p));
        let band_r = band_r.join().unwrap_or_else(|p| std::panic::resume_unwind(p));
        (check_lines(&[levels_r, loudness_r, band_r]), lanes)
    })
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;
    use std::time::{Duration, Instant};

    use super::*;
    use crate::engine::tests::posted_draft;
    use crate::engine::{test_engine, wait_for};
    use crate::seam::EngineHandle;

    /// The starting draft under the kit's handicap for this pair, 2.0 and 0.4, with `seed`.
    fn draft(seed: Option<u64>) -> Draft {
        let mut d = posted_draft();
        d.handicap = [2.0, 0.4];
        d.seed = seed;
        d
    }

    /// The first seeds (from 1) whose fight under `d` has a K.O. (`ko`) or has none (`!ko`): a short search.
    fn seeds_where(d: &Draft, ko: bool, n: usize) -> Vec<u64> {
        let ff = convert::fight_file(d).expect("a fight file");
        let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
        let sheet = BeatSheet::for_fight(base.fighters, ff.bold()).shown_hp(ff.hp_shown());
        let mut found = Vec::new();
        for seed in 1..2_000 {
            let c = bf_story::fight(&bf_sim::Setup { seed, ..base.clone() }, &sheet).expect("a fight");
            if c.story.winner.is_some() == ko {
                found.push(seed);
                if found.len() == n {
                    return found;
                }
            }
        }
        panic!("no such seed under 2,000");
    }

    fn load(engine: &EngineHandle, take: TakeId, d: &Draft) {
        engine.send(Command::LoadTake {
            take,
            draft: d.clone(),
            rematch: false,
            intro: crate::seam::IntroPlan::default(),
            number_size: 1.0,
        });
    }

    /// The take an event is about.
    fn take_of(e: &Event) -> Option<TakeId> {
        match e {
            Event::TakePicture { take, .. } | Event::TakeSound { take, .. } | Event::TakeFailed { take, .. } => {
                Some(*take)
            }
            _ => None,
        }
    }

    /// Every take event that arrives within `seconds`, or until `stop` accepts one (included).
    fn gather(engine: &EngineHandle, seconds: f64, mut stop: impl FnMut(&Event) -> bool) -> Vec<Event> {
        let deadline = Instant::now() + Duration::from_secs_f64(seconds);
        let mut out = Vec::new();
        while Instant::now() < deadline {
            while let Some(e) = engine.poll() {
                if take_of(&e).is_some() {
                    let done = stop(&e);
                    out.push(e);
                    if done {
                        return out;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        out
    }

    fn close(engine: EngineHandle, root: std::path::PathBuf) {
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(root);
    }

    /// Asks for the wall's takes `takes` (take id, draft), in that order.
    fn wall(engine: &EngineHandle, takes: &[(TakeId, &Draft)]) {
        engine.send(Command::WallTakes {
            takes: takes
                .iter()
                .map(|(take, d)| crate::seam::WallTake {
                    take: *take,
                    draft: (*d).clone(),
                    rematch: false,
                    intro: crate::seam::IntroPlan::default(),
                    number_size: 1.0,
                })
                .collect(),
        });
    }

    /// The takes `want` each answered with a picture and a sound (or failed), gathered for up to `seconds`.
    fn answered(engine: &EngineHandle, seconds: f64, want: &[TakeId]) -> Vec<Event> {
        let mut pictures: Vec<TakeId> = Vec::new();
        let mut sounds: Vec<TakeId> = Vec::new();
        gather(engine, seconds, |e| {
            match e {
                Event::TakePicture { take, .. } => pictures.push(*take),
                Event::TakeSound { take, .. } => sounds.push(*take),
                Event::TakeFailed { take, problem } => panic!("take {take} failed: {problem}"),
                _ => {}
            }
            want.iter().all(|t| pictures.contains(t) && sounds.contains(t))
        })
    }

    /// Whether `events` hold a picture and a sound for each of `takes`.
    fn each_has_both(events: &[Event], takes: &[TakeId]) -> bool {
        takes.iter().all(|t| {
            events
                .iter()
                .any(|e| matches!(e, Event::TakePicture { take, .. } if take == t))
                && events
                    .iter()
                    .any(|e| matches!(e, Event::TakeSound { take, .. } if take == t))
        })
    }

    fn ko_drafts(n: usize) -> Vec<Draft> {
        seeds_where(&draft(None), true, n)
            .into_iter()
            .map(|s| draft(Some(s)))
            .collect()
    }

    #[test]
    fn wall_takes_never_silence_the_desk_take() {
        let d = ko_drafts(3);
        let (engine, root) = test_engine();
        load(&engine, 1, &d[0]);
        wall(&engine, &[(2, &d[1]), (3, &d[2])]);
        let got = answered(&engine, 240.0, &[1, 2, 3]);
        assert!(each_has_both(&got, &[1, 2, 3]), "{got:?}");
        close(engine, root);
    }

    #[test]
    fn a_desk_take_never_silences_wall_takes() {
        let d = ko_drafts(3);
        let (engine, root) = test_engine();
        wall(&engine, &[(2, &d[0]), (3, &d[1])]);
        load(&engine, 4, &d[2]);
        let got = answered(&engine, 240.0, &[2, 3, 4]);
        assert!(each_has_both(&got, &[2, 3, 4]), "{got:?}");
        close(engine, root);
    }

    #[test]
    fn a_newer_wall_set_drops_what_it_no_longer_wants() {
        let d = ko_drafts(3);
        let (engine, root) = test_engine();
        wall(&engine, &[(2, &d[0]), (3, &d[1])]);
        wall(&engine, &[(4, &d[2])]);
        let got = answered(&engine, 240.0, &[4]);
        assert!(each_has_both(&got, &[4]), "{got:?}");
        let pictured = got
            .iter()
            .position(|e| matches!(e, Event::TakePicture { take: 4, .. }))
            .expect("4's picture");
        let more = gather(&engine, 3.0, |_| false);
        let late: Vec<&Event> = got[pictured..]
            .iter()
            .chain(&more)
            .filter(|e| take_of(e) == Some(3))
            .collect();
        assert!(late.is_empty(), "{late:?}");
        close(engine, root);
    }

    #[test]
    fn a_kept_wall_take_answers_at_once() {
        let d = ko_drafts(1);
        let (engine, root) = test_engine();
        wall(&engine, &[(2, &d[0])]);
        let got = answered(&engine, 240.0, &[2]);
        assert!(each_has_both(&got, &[2]), "{got:?}");
        let asked = Instant::now();
        wall(&engine, &[(5, &d[0])]);
        let again = answered(&engine, 1.0, &[5]);
        assert!(each_has_both(&again, &[5]), "{again:?}");
        assert!(asked.elapsed() < Duration::from_secs(1));
        close(engine, root);
    }

    /// The soundtrack turn goes in order: the desk's take first, then the wall's in the order asked.
    #[test]
    fn the_desk_then_the_wall_in_order_get_the_soundtrack_turn() {
        let d = ko_drafts(4);
        let (engine, root) = test_engine();
        wall(&engine, &[(2, &d[0]), (3, &d[1]), (4, &d[2])]);
        load(&engine, 1, &d[3]);
        // four soundtracks one after another: more time than the others' 240 s, for a busy machine
        let got = answered(&engine, 480.0, &[1, 2, 3, 4]);
        let sounds: Vec<TakeId> = got
            .iter()
            .filter_map(|e| match e {
                Event::TakeSound { take, .. } => Some(*take),
                _ => None,
            })
            .collect();
        // the wall's first soundtrack may already be under way when the desk's take reaches the turn
        assert!(sounds.iter().position(|t| *t == 1) <= Some(1), "{sounds:?}");
        let wall: Vec<TakeId> = sounds.into_iter().filter(|t| *t != 1).collect();
        assert_eq!(wall, vec![2, 3, 4]);
        close(engine, root);
    }

    // ------------------------------------------------------------ units

    #[test]
    fn sounding_joins_neighbouring_beats() {
        let mut stem = vec![[0.0; 2]; 1_600];
        for (i, f) in stem.iter_mut().enumerate().take(800).skip(400) {
            let v = 0.1 * (2.0 * PI * 440.0 * i as f64 / 48_000.0).sin();
            *f = [v, v];
        }
        assert_eq!(
            sounding(&stem, 100),
            vec![((400.0 / 48_000.0) as f32, (800.0 / 48_000.0) as f32)]
        );
        // a quiet beat in between splits it; a loud last beat runs to the end
        let mut split = stem.clone();
        for f in &mut split[500..600] {
            *f = [0.0, 0.0];
        }
        split[1_550] = [0.5, 0.5];
        let at = |s: f64| (s / 48_000.0) as f32;
        assert_eq!(
            sounding(&split, 100),
            vec![
                (at(400.0), at(500.0)),
                (at(600.0), at(800.0)),
                (at(1_500.0), at(1_600.0))
            ]
        );
        // under -50 dBFS is silence; nothing at all, or a beat of 0 samples, sounds nowhere
        let hush = vec![[0.003, 0.003]; 400];
        assert!(sounding(&hush, 100).is_empty());
        assert_eq!(sounding(&vec![[0.0032, 0.0032]; 400], 100), vec![(0.0, at(400.0))]);
        assert!(sounding(&[], 100).is_empty());
        assert!(sounding(&stem, 0).is_empty());
        let nan = vec![[f64::NAN, 0.0]; 200];
        assert!(sounding(&nan, 100).is_empty());
    }

    #[test]
    fn a_fighters_stem_is_a_fighter_lane() {
        let loud = vec![[0.2, 0.2]; 9_600];
        let quiet = vec![[0.0, 0.0]; 9_600];
        let stems: BTreeMap<String, Vec<[f64; 2]>> = [
            ("band_hits", &loud),
            ("calliope", &quiet),
            ("flute", &loud),
            ("Trombone", &loud),
        ]
        .into_iter()
        .map(|(n, s)| (n.to_string(), s.clone()))
        .collect();
        let (names, buses) = (["TROMBONE", "FLUTE"], ["trombone", "flute"]);
        let got = lanes(&stems, names, buses, [[1, 2, 3], [4, 5, 6]], 0.05);
        let shown: Vec<(LaneGroup, &str, Option<[u8; 3]>)> =
            got.iter().map(|l| (l.group, l.name.as_str(), l.color)).collect();
        assert_eq!(
            shown,
            [
                (LaneGroup::Fighters, "Trombone", Some([1, 2, 3])),
                (LaneGroup::Fighters, "Flute", Some([4, 5, 6])),
                (LaneGroup::Band, "Band hits", None),
                (LaneGroup::Band, "Calliope", None),
            ]
        );
        assert_eq!(got[0].clips, vec![(0.0, 0.2)]);
        assert!(got[3].clips.is_empty());
        // a beat that is no number of samples gives no clips, not a panic
        assert!(
            lanes(&stems, names, buses, [[0; 3]; 2], f64::NAN)
                .iter()
                .all(|l| l.clips.is_empty())
        );
    }

    #[test]
    fn check_lines_are_named_for_music() {
        let r = |name: &'static str, pass: bool| CheckResult {
            name,
            pass,
            summary: format!("{name} said this."),
            numbers: BTreeMap::new(),
        };
        let lines = check_lines(&[r("levels", false), r("loudness", true), r("band", true)]);
        assert_eq!(
            lines,
            [
                CheckLine {
                    title: "Loudness".to_string(),
                    pass: false,
                    note: "Levels said this.".to_string(),
                },
                CheckLine {
                    title: "Perceived loudness".to_string(),
                    pass: true,
                    note: "Loudness said this.".to_string(),
                },
                CheckLine {
                    title: "Fighters above the music".to_string(),
                    pass: true,
                    note: "Band said this.".to_string(),
                },
            ]
        );
    }

    #[test]
    fn a_note_does_not_repeat_the_checks_title() {
        let r = |name: &'static str, summary: &str| CheckResult {
            name,
            pass: true,
            summary: summary.to_string(),
            numbers: BTreeMap::new(),
        };
        // the three summaries as the checks write them
        let lines = check_lines(&[
            r(
                "levels",
                "Levels: the loudness is even from the first frame: the opening (first 10 s) is -0.6 dB against the \
                 rest.",
            ),
            r(
                "loudness",
                "Perceived loudness: to the ear the intro (title card and count-in) is 0.4 LU under the fight.",
            ),
            r(
                "band",
                "Band: each fighter is louder than the bed in its own band in every section of the fight.",
            ),
        ]);
        let notes: Vec<&str> = lines.iter().map(|l| l.note.as_str()).collect();
        assert_eq!(
            notes,
            [
                "The loudness is even from the first frame: the opening (first 10 s) is -0.6 dB against the rest.",
                "To the ear the intro (title card and count-in) is 0.4 LU under the fight.",
                "Each fighter is louder than the bed in its own band in every section of the fight.",
            ]
        );
        // another check's title, or none, is kept as it is
        assert_eq!(check_note("band", "Levels: odd."), "Levels: odd.");
        assert_eq!(check_note("levels", "no title here"), "No title here.");
    }

    #[test]
    fn a_show_that_cannot_be_made_is_a_sentence() {
        let mismatch = "The fight of seed 7 does not match this fight file, so it cannot be shown. Pick the seed \
                        again, and if this stays, pick another seed.";
        for e in [
            ShowError::Names {
                recording: vec!["FLUTE".to_string()],
                fight_file: vec!["FLUTE".to_string(), "TROMBONE".to_string()],
            },
            ShowError::Winner(3),
            ShowError::Event {
                index: 12,
                problem: "element 2 is missing".to_string(),
            },
        ] {
            let words = show_problem(7, &e);
            assert_eq!(words, mismatch);
            assert!(!words.contains('[') && !words.contains('"'), "{words}");
        }
        assert_eq!(
            show_problem(7, &ShowError::NoKo),
            "Seed 7 has no K.O. before 58 s, so it cannot be made into a video. Pick another seed."
        );
        assert_eq!(
            show_problem(7, &ShowError::Tempo("the recording was fought at 120 BPM".to_string())),
            "The recording was fought at 120 BPM."
        );
    }

    /// A dummy frame source for the kept takes.
    struct Blank;

    impl FrameSource for Blank {
        fn frames(&self) -> u32 {
            1
        }

        fn draw(&self, _: u32) -> Frame {
            Frame {
                w: 1,
                h: 1,
                rgb: Arc::from(vec![0u8; 3]),
            }
        }
    }

    fn kept(key: &str) -> Kept {
        Kept {
            key: key.to_string(),
            story: crate::seam::sample::story(1),
            frames: Arc::new(Blank),
            audio: AudioTake {
                samples: Arc::from(Vec::new()),
                stems: Vec::new(),
            },
            music: crate::seam::sample::music(),
        }
    }

    #[test]
    fn the_last_three_takes_are_kept() {
        let mut list = Vec::new();
        for key in ["a", "b", "c"] {
            assert!(keep(&mut list, kept(key), KEEP).is_empty());
        }
        let keys = |list: &Vec<Kept>| list.iter().map(|k| k.key.clone()).collect::<Vec<_>>();
        assert_eq!(keys(&list), ["c", "b", "a"]);
        // going back moves a take first
        assert_eq!(kept_take(&mut list, "a").map(|k| k.key), Some("a".to_string()));
        assert_eq!(keys(&list), ["a", "c", "b"]);
        assert!(kept_take(&mut list, "z").is_none());
        // a fourth pushes out the oldest; the same key again replaces itself
        let gone = keep(&mut list, kept("d"), KEEP);
        assert_eq!(keys(&gone), ["b"]);
        assert_eq!(keys(&list), ["d", "a", "c"]);
        assert!(keep(&mut list, kept("c"), KEEP).is_empty());
        assert_eq!(keys(&list), ["c", "d", "a"]);
    }

    #[test]
    fn kept_takes_drop_their_stems() {
        let with_stems = |key: &str| {
            let mut k = kept(key);
            k.audio.stems = vec![
                ("Flute".to_string(), Arc::from(vec![[0.1f32; 2]; 8])),
                ("Band hits".to_string(), Arc::from(vec![[0.2f32; 2]; 8])),
            ];
            k
        };
        let mut list = Vec::new();
        keep(&mut list, with_stems("a"), KEEP);
        assert_eq!(list[0].audio.stems.len(), 2, "the newest take keeps its stems");
        keep(&mut list, with_stems("b"), KEEP);
        assert_eq!(list[0].key, "b");
        assert_eq!(list[0].audio.stems.len(), 2);
        assert!(list[1].audio.stems.is_empty(), "a kept older take drops them");
        assert_eq!(list[1].audio.samples.len(), 0, "and keeps its mix");
        // Going back to a kept take gives its mix without stems.
        let back = kept_take(&mut list, "a").expect("kept");
        assert!(back.audio.stems.is_empty());
    }

    #[test]
    fn stems_are_keyed_by_their_lane_names() {
        let stems: BTreeMap<String, Vec<[f64; 2]>> = [("band_hits", 0.25), ("flute", 0.5)]
            .into_iter()
            .map(|(name, v)| (name.to_string(), vec![[v, -v]; 3]))
            .collect();
        let (names, buses) = (["FLUTE", "TROMBONE"], ["flute", "trombone"]);
        let keyed = stems_by_lane(&stems, names, buses);
        let lane_names: Vec<String> = lanes(&stems, names, buses, [[1, 2, 3], [4, 5, 6]], 0.5)
            .into_iter()
            .map(|l| l.name)
            .collect();
        let mut keys: Vec<&str> = keyed.iter().map(|(n, _)| n.as_str()).collect();
        keys.sort_unstable();
        let mut want: Vec<&str> = lane_names.iter().map(String::as_str).collect();
        want.sort_unstable();
        assert_eq!(keys, want);
        let flute = &keyed.iter().find(|(n, _)| n == "Flute").expect("Flute's stem").1;
        assert_eq!(&flute[..], &[[0.5f32, -0.5]; 3]);
    }

    /// The DRUMS beside a band with a drum kit: each has its lane, told apart by name, and a lane heard alone plays
    /// its own stem.
    #[test]
    fn the_bands_player_of_a_fighters_instrument_has_its_own_lane() {
        let stems: BTreeMap<String, Vec<[f64; 2]>> = [("drums", 0.25), ("drums fighter", 0.5), ("flute", 0.75)]
            .into_iter()
            .map(|(name, v)| (name.to_string(), vec![[v, v]; 3]))
            .collect();
        let (names, buses) = (["DRUMS", "FLUTE"], ["drums fighter", "flute"]);
        let shown: Vec<(LaneGroup, String)> = lanes(&stems, names, buses, [[1, 2, 3], [4, 5, 6]], 0.5)
            .into_iter()
            .map(|l| (l.group, l.name))
            .collect();
        let want = [
            (LaneGroup::Fighters, "Drums"),
            (LaneGroup::Fighters, "Flute"),
            (LaneGroup::Band, "Band drums"),
        ];
        assert_eq!(shown, want.map(|(g, n)| (g, n.to_string())));
        let keyed = stems_by_lane(&stems, names, buses);
        let alone = |lane: &str| keyed.iter().find(|(n, _)| n == lane).map(|(_, x)| x[0][0]);
        assert_eq!([alone("Drums"), alone("Band drums")], [Some(0.5), Some(0.25)]);
    }

    #[test]
    fn markers_follow_the_story() {
        let d = draft(None);
        let seed = seeds_where(&d, true, 1)[0];
        let ff = convert::fight_file(&draft(Some(seed))).expect("a fight file");
        let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).expect("a set-up");
        let rec = bf_sim::run(&setup, false).expect("the fight");
        let show = Show::new(&rec, &ff).expect("a show");
        let lows = [setup.fighters[0].low.name.clone(), setup.fighters[1].low.name.clone()];
        let story = Story {
            seed,
            winner: Some(show.win),
            t_ko: Some(show.t_ko),
            lead_changes: 2,
            lc_t: vec![30.0, 20.0],
            winner_hp: 10.0,
            firsts: vec![
                (12.0, 1, "SOMETHING ELSE".to_string()),
                (25.0, 1, lows[1].clone()),
                (37.0, 1, lows[1].clone()),
                // fighter 1's low, but used by fighter 0: not fighter 0's desperation
                (26.0, 0, lows[1].clone()),
                (38.5, 0, lows[0].clone()),
            ],
            caps: Vec::new(),
            max_gap: 3.0,
            lows: Vec::new(),
            lead: Vec::new(),
            turns: Vec::new(),
        };
        let m = markers(&story, &show);
        let want: Vec<(f32, String)> = [
            (0.0, "Title card"),
            (show.grid.t_fight, "Fight"),
            (20.0, "Lead change"),
            (25.0, "Desperation"),
            (30.0, "Lead change"),
            (38.5, "Desperation"),
            (show.t_ko, "K.O."),
            (show.grid.t_reassemble, "Reset"),
        ]
        .into_iter()
        .map(|(t, l)| (t as f32, l.to_string()))
        .collect();
        assert_eq!(m, want);
        assert!(show.grid.t_fight < 20.0 && 38.5 < show.t_ko && show.t_ko < show.grid.t_reassemble);
    }

    #[test]
    fn a_take_without_a_seed_or_a_fight_fails_in_words() {
        let (engine, root) = test_engine();
        load(&engine, 1, &draft(None));
        let e = wait_for(&engine, 10.0, |e| take_of(e).is_some());
        assert!(
            matches!(&e, Event::TakeFailed { take: 1, problem } if problem == "Pick a seed first."),
            "{e:?}"
        );
        let mut d = draft(Some(5));
        d.handicap = [0.0, 1.0];
        load(&engine, 2, &d);
        let Event::TakeFailed { take: 2, problem } = wait_for(&engine, 10.0, |e| take_of(e).is_some()) else {
            panic!("not a failed take");
        };
        assert!(
            problem.starts_with("This fight cannot be used: ") && problem.ends_with('.'),
            "{problem}"
        );
        close(engine, root);
    }

    #[test]
    fn a_panic_fails_the_take_in_words() {
        let (engine, root) = test_engine();
        load(&engine, PANICS, &draft(Some(1)));
        let e = wait_for(&engine, 10.0, |e| take_of(e).is_some());
        assert!(
            matches!(&e, Event::TakeFailed { take: PANICS, problem }
                if problem == "Something went wrong while making the take, so it stopped. Try again."),
            "{e:?}"
        );
        // the engine keeps making takes
        load(&engine, 2, &draft(None));
        assert!(matches!(
            wait_for(&engine, 10.0, |e| take_of(e).is_some()),
            Event::TakeFailed { take: 2, .. }
        ));
        close(engine, root);
    }

    #[test]
    fn a_replaced_take_that_panics_says_nothing() {
        let (engine, root) = test_engine();
        // in whichever order the two workers run, take 9,998 is replaced and panics
        load(&engine, PANICS_REPLACED, &draft(Some(1)));
        load(&engine, 2, &draft(None));
        let events = gather(&engine, 1.5, |_| false);
        let takes: Vec<Option<TakeId>> = events.iter().map(take_of).collect();
        assert_eq!(takes, [Some(2)], "{events:?}");
        close(engine, root);
    }

    // ------------------------------------------------------------ through the engine (slow in debug)

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug; run with --release --include-ignored")]
    fn a_seed_with_no_ko_fails_in_words() {
        let mut d = draft(None);
        d.handicap = [0.05, 0.05];
        let seed = seeds_where(&d, false, 1)[0];
        d.seed = Some(seed);
        let (engine, root) = test_engine();
        load(&engine, 1, &d);
        let e = wait_for(&engine, 30.0, |e| take_of(e).is_some());
        let want =
            format!("Seed {seed} has no K.O. before 58 s, so it cannot be made into a video. Pick another seed.");
        assert!(
            matches!(&e, Event::TakeFailed { take: 1, problem } if *problem == want),
            "{e:?}"
        );
        close(engine, root);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug; run with --release --include-ignored")]
    fn a_take_arrives_picture_first() {
        let seed = seeds_where(&draft(None), true, 1)[0];
        let (engine, root) = test_engine();
        let asked = Instant::now();
        load(&engine, 1, &draft(Some(seed)));
        let mut picture_at = None;
        let events = gather(&engine, 120.0, |e| {
            if matches!(e, Event::TakePicture { .. }) {
                picture_at = Some(asked.elapsed());
            }
            matches!(e, Event::TakeSound { .. } | Event::TakeFailed { .. })
        });
        let sound_at = asked.elapsed();
        eprintln!(
            "seed {seed}: LoadTake to TakePicture {:.2} s, to TakeSound {:.2} s",
            picture_at.map_or(f64::NAN, |d| d.as_secs_f64()),
            sound_at.as_secs_f64()
        );
        let [
            Event::TakePicture { take: 1, story, frames },
            Event::TakeSound { take: 1, audio, music },
        ] = &events[..]
        else {
            panic!("not a picture then a sound: {events:?}");
        };
        assert_eq!(story.seed, seed);
        assert!(story.t_ko.is_some() && story.winner.is_some());
        assert_eq!(frames.frames(), 1_830);
        let f = frames.draw(0);
        assert_eq!((f.w, f.h, f.rgb.len()), (360, 640, 691_200));
        assert_eq!(audio.samples.len(), 2_928_640);
        let titles: Vec<&str> = music.checks.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Loudness", "Perceived loudness", "Fighters above the music"]);
        assert!(music.checks.iter().all(|c| c.note.ends_with('.')), "{:?}", music.checks);
        let roster = bf_content::roster();
        let color = |name: &str| roster.iter().find(|f| f.name == name).map(|f| f.color);
        let fighters: Vec<(&str, Option<[u8; 3]>)> = music
            .lanes
            .iter()
            .filter(|l| l.group == LaneGroup::Fighters)
            .map(|l| (l.name.as_str(), l.color))
            .collect();
        assert_eq!(fighters, [("Flute", color("FLUTE")), ("Trombone", color("TROMBONE"))]);
        assert!(music.lanes.iter().any(|l| l.group == LaneGroup::Band));
        assert!(
            music
                .lanes
                .iter()
                .all(|l| l.clips.iter().all(|&(a, b)| 0.0 <= a && a < b && b <= 61.1))
        );
        assert_eq!(music.markers.first().map(|m| m.1.as_str()), Some("Title card"));
        assert!(
            music.markers.windows(2).all(|w| w[0].0 <= w[1].0),
            "{:?}",
            music.markers
        );
        let ko = music.markers.iter().find(|m| m.1 == "K.O.").expect("a K.O. marker");
        assert_eq!(ko.0, story.t_ko.unwrap() as f32);
        close(engine, root);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug; run with --release --include-ignored")]
    fn frames_are_the_engines_own() {
        let seed = seeds_where(&draft(None), true, 1)[0];
        let d = draft(Some(seed));
        let (engine, root) = test_engine();
        load(&engine, 1, &d);
        let Event::TakePicture { frames, .. } = wait_for(&engine, 60.0, |e| take_of(e).is_some()) else {
            panic!("not a picture");
        };
        let ff = convert::fight_file(&d).expect("a fight file");
        let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).expect("a set-up");
        let rec = bf_sim::run(&setup, true).expect("the fight");
        let pic = bf_content::build_picture(Arc::new(rec), &ff).expect("the picture");
        assert_eq!(&frames.draw(500).rgb[..], &pic.frame(500).data[..]);
        close(engine, root);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug; run with --release --include-ignored")]
    fn the_newest_take_wins() {
        // Every draft is made before the first take is asked for: making one reads the whole roster (about 0.1 s,
        // longer than the first take needs for its picture), so making the second between the two `LoadTake`s
        // would let the first send its picture before the second was even asked for.
        let drafts: Vec<Draft> = seeds_where(&draft(None), true, 3)
            .into_iter()
            .map(|s| draft(Some(s)))
            .collect();
        let (engine, root) = test_engine();
        // two in a row: once the second is heard from, the first is silent
        load(&engine, 1, &drafts[0]);
        load(&engine, 2, &drafts[1]);
        let first = wait_for(&engine, 60.0, |e| take_of(e).is_some());
        assert_eq!(take_of(&first), Some(2), "{first:?}");
        assert!(matches!(first, Event::TakePicture { .. }), "{first:?}");
        // a third while the second builds its soundtrack: the second's sound never comes
        load(&engine, 3, &drafts[2]);
        let third = wait_for(&engine, 60.0, |e| take_of(e).is_some());
        assert_eq!(take_of(&third), Some(3), "{third:?}");
        let late = gather(&engine, 3.0, |_| false);
        assert!(late.iter().all(|e| take_of(e) == Some(3)), "{late:?}");
        // the third still gets its sound, once the thrown-away soundtrack is done
        let rest = gather(&engine, 120.0, |e| matches!(e, Event::TakeSound { .. }));
        assert!(rest.iter().all(|e| take_of(e) == Some(3)), "{rest:?}");
        assert!(
            matches!(rest.last(), Some(Event::TakeSound { take: 3, .. })),
            "{rest:?}"
        );
        close(engine, root);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug; run with --release --include-ignored")]
    fn going_back_is_instant() {
        let seeds = seeds_where(&draft(None), true, 2);
        let (engine, root) = test_engine();
        let mut kept_sound = None;
        for (take, seed) in [(1, seeds[0]), (2, seeds[1])] {
            load(&engine, take, &draft(Some(seed)));
            let events = gather(&engine, 120.0, |e| matches!(e, Event::TakeSound { .. }));
            assert!(matches!(events.last(), Some(Event::TakeSound { .. })), "{events:?}");
            if take == 1 {
                kept_sound = events.into_iter().last();
            }
        }
        let asked = Instant::now();
        load(&engine, 3, &draft(Some(seeds[0])));
        let events = gather(&engine, 1.0, |e| matches!(e, Event::TakeSound { .. }));
        let took = asked.elapsed();
        let [
            Event::TakePicture { take: 3, story, .. },
            Event::TakeSound { take: 3, audio, music },
        ] = &events[..]
        else {
            panic!("not both within 1 s: {events:?}");
        };
        eprintln!("going back took {:.3} s", took.as_secs_f64());
        assert_eq!(story.seed, seeds[0]);
        let Some(Event::TakeSound {
            audio: was_audio,
            music: was_music,
            ..
        }) = kept_sound
        else {
            unreachable!()
        };
        assert!(Arc::ptr_eq(&audio.samples, &was_audio.samples), "the kept sound itself");
        assert_eq!(*music, was_music);
        close(engine, root);
    }
    /// Note (d) of Task 60 (milestone 3 Task 54): a K.O. late enough leaves the winner no time for its solo (FLUTE
    /// vs SOUSAPHONE's own fight, seed 146: the SOUSAPHONE wins at 54.15 s and its solo would start where the reset
    /// does). That is how the kit plays it, and the take is made all the same: its picture, its sound, its checks.
    #[test]
    fn a_late_ko_that_leaves_no_solo_is_a_take() {
        const TEXT: &str = include_str!("../../../../fights/flute_vs_sousaphone.toml");
        let ff = bf_core::fightfile::FightFile::parse(TEXT).expect("the kit's fight file");
        let d = convert::draft_of(&ff, TEXT);
        assert_eq!(d.seed, Some(146));
        let (engine, root) = test_engine();
        load(&engine, 1, &d);
        let events = gather(&engine, 180.0, |e| {
            matches!(e, Event::TakeSound { .. } | Event::TakeFailed { .. })
        });
        let [
            Event::TakePicture { take: 1, story, .. },
            Event::TakeSound { take: 1, music, .. },
        ] = &events[..]
        else {
            panic!("a picture and a sound: {events:?}");
        };
        assert_eq!(story.winner, Some(1), "the SOUSAPHONE wins");
        let ko = story.t_ko.expect("a K.O.");
        assert!((54.0..54.3).contains(&ko), "{ko}");
        let marks: Vec<&str> = music.markers.iter().map(|(_, name)| name.as_str()).collect();
        assert!(marks.contains(&"K.O.") && marks.contains(&"Reset"), "{marks:?}");
        assert_eq!(music.checks.len(), 3, "{:?}", music.checks);
        assert!(!music.lanes.is_empty());
        close(engine, root);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug; run with --release --include-ignored")]
    fn bar_take_plays() {
        let d = crate::engine::tests::bar_draft();
        let seed = d.seed.expect("the sample's seed");
        let (engine, root) = test_engine();
        load(&engine, 1, &d);
        let events = gather(&engine, 240.0, |e| {
            matches!(e, Event::TakeSound { .. } | Event::TakeFailed { .. })
        });
        let [
            Event::TakePicture { take: 1, story, frames },
            Event::TakeSound { take: 1, audio, music },
        ] = &events[..]
        else {
            panic!("not a picture then a sound: {events:?}");
        };
        // the match Bar Fight's engine plays, as the desk shows it: from the first turn's aim, HP times ten
        let ff = convert::fight_file(&d).expect("a fight file");
        let m = bf_content::bar_match(&ff, seed).expect("the match");
        let c = bf_story::bar::judge(&m, &bf_story::BarSheet::new());
        assert_eq!(
            *story,
            story_view(&c, m.clock.t_aim(1), 10.0, bf_core::fightfile::Game::BarFight, None)
        );
        // (whether this seed fits is the search's business: it changes with every change of the rules)
        assert!(!story.turns.is_empty(), "{story:?}");
        // the frame source draws the Bar Fight's own picture: the line-up card first, then the page
        let pic = bf_shows::build_bar_picture(Arc::new(m.clone()), &ff).expect("the picture");
        assert_eq!(frames.frames(), 1_830);
        for f in [0, 700, 1_500] {
            let drawn = frames.draw(f);
            assert_eq!((drawn.w, drawn.h), (360, 640));
            assert_eq!(&drawn.rgb[..], &pic.frame(f as usize).data[..], "frame {f}");
        }
        // the soundtrack is the Bar Fight's, the video's length, checked as the render checks it
        let st = bf_content::build_bar_soundtrack(&m, &ff).expect("the soundtrack");
        assert_eq!(audio.samples.len(), bf_sound::NA);
        assert_eq!(st.master.len(), bf_sound::NA);
        let titles: Vec<&str> = music.checks.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Loudness", "Perceived loudness", "Fighters above the music"]);
        let fighters: Vec<&str> = music
            .lanes
            .iter()
            .filter(|l| l.group == LaneGroup::Fighters)
            .map(|l| l.name.as_str())
            .collect();
        assert_eq!(fighters, ["Trumpet", "Tuba"]);
        let ko = music.markers.iter().find(|m| m.1 == "K.O.").expect("a K.O. marker");
        assert_eq!(f64::from(ko.0), f64::from(m.t_ko.expect("a K.O.") as f32));
        // the video opens on the line-up card, and the fight starts where turn 1 aims
        let first: Vec<(f32, &str)> = music.markers.iter().take(2).map(|(t, l)| (*t, l.as_str())).collect();
        assert_eq!(first, [(0.0, "Line-up card"), (m.clock.t_aim(1) as f32, "Fight")]);
        close(engine, root);
    }
}
