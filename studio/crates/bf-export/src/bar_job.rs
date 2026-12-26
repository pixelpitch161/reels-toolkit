//! The Bar Fight render job (the Bar Fight plan's Task 19): the video of a Bar Fight match, made as
//! [`crate::run_job`] makes a boxing fight's. It goes through the same stages and sends the same events
//! ([`stage`], [`JobEvent`]), makes the same folder (`<a>_vs_<b>_bar_fight`, then `_rematch_<N>` for a rematch; a clip
//! `<a>_vs_<b>_frames<A>-<B>` holding only its mp4), encodes with the same encoder from the same `audio.wav`, makes the
//! file a second time when it fails a check of the finished file, and saves the same files beside the video:
//! `cover.png` (here the line-up card, frame 0, at the video's size), `caption.txt` and the fight file, last.
//!
//! What a Bar Fight has of its own is its soundtrack ([`build_bar_soundtrack`]), its picture, the page
//! ([`build_bar_picture_at`], at the job's frames a second), and its checks before the render
//! ([`checks::bar::pre_render`]): the page is checked as a boxing video's ring is (the safe zone, the loop's picture),
//! the sound by the checks of a turn-based fight, whose blows stand out, then the beat grid and the K.O. window.
//! As for boxing, a whole video's soundtrack is made beside the frames the checks draw ([`sound_beside_with`]), and the
//! loop point is joined before the checks, in the sound ([`fix_bar_sound`]) and in the frames they drew
//! ([`fix_frames`]). Nothing evens the sound out, as boxing's fixes do. Every frame goes to ffmpeg through a flash guard,
//! and no check stops the render ([`checks::never_stop`]).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use bf_barfight::Match;
use bf_content::{ContentError, build_bar_soundtrack};
use bf_core::fightfile::FightFile;
use bf_picture::config::DUR;
use bf_picture::page::BarPicture;
use bf_shows::build_bar_picture_at;
use bf_sound::master::Soundtrack;

use crate::ExportError;
use crate::checks::{self, Kept, never_stop, panic_text};
use crate::encode::{Ffmpeg, find_ffmpeg};
use crate::fix::{fix_bar_sound, fix_frames, with_notes};
use crate::job::{
    JobEvent, JobOpts, Making, frame_error, frames_to_make, in_new_folder, report, sound_beside_with, stage, stopped,
};
use crate::output::TempFolder;

/// Renders the Bar Fight `ff` from its match `m` (played with `bf_barfight::run(.., true)`, as
/// [`bf_content::bar_match`] plays it) into a new folder under `opts.out_root` and gives that folder, with the ffmpeg
/// [`find_ffmpeg`] finds. The fight file saved beside the video names the match's seed.
///
/// # Errors
/// An [`ExportError`] in one plain sentence, as [`crate::run_job`]'s; before any work also a file that is no Bar
/// Fight this app can play, and a match that is not the one the file plays (another seed, pair, setting, tempo or
/// handicap) or has no K.O. Nothing is left in the output folder.
pub fn run_bar_job(
    ff: &FightFile,
    m: Arc<Match>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    stopped(cancel)?;
    let ffmpeg = find_ffmpeg()?;
    bar_job_with(&ffmpeg, ff, m, opts, on, cancel)
}

/// [`run_bar_job`] with the ffmpeg given: a stand-in from `ffmpeg_at`. Not for the app: only `bf-export`'s own tests
/// use it, through the `test-support` feature their dev-dependency turns on.
///
/// # Errors
/// As [`run_bar_job`].
#[cfg(feature = "test-support")]
pub fn run_bar_job_using(
    ffmpeg: &Ffmpeg,
    ff: &FightFile,
    m: Arc<Match>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    bar_job_with(ffmpeg, ff, m, opts, on, cancel)
}

/// [`run_bar_job`] with the ffmpeg given. Before any work the fight file and the match are checked; then the job
/// goes as boxing's ([`in_new_folder`]).
fn bar_job_with(
    ffmpeg: &Ffmpeg,
    ff: &FightFile,
    m: Arc<Match>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    let stop = || stopped(cancel);
    stop()?;
    // a new fighter is in Boxing before it has moves here
    bf_content::check_moves(ff)?;
    // that the file is a Bar Fight this app can play
    bf_content::bar_fighter_buses(ff)?;
    let saved = belongs(ff, &m)?;
    let names = [ff.fighters[0].as_str(), ff.fighters[1].as_str()];
    let frames = frames_to_make(opts, &|fps| (f64::from(fps) * DUR) as usize)?;
    in_new_folder(names, ff.game, m.seed, &frames, opts, on, &stop, |tmp, name| {
        let job = BarJob {
            ff: &saved,
            m: &m,
            out: Making::new(ffmpeg, opts, &frames, name, on, cancel),
        };
        job.make(tmp, &stop)
    })
}

/// The fight file to save beside the video of the match `m` (`ff`, naming the match's seed), once `m` is the match
/// `ff` plays and has a K.O.
///
/// # Errors
/// [`ExportError::Content`]: the file names another seed, the file plays another match with the match's seed
/// (another pair, setting, tempo or handicap, or a match played without its shots' paths), or the match has no K.O.
fn belongs(ff: &FightFile, m: &Match) -> Result<FightFile, ExportError> {
    if let Some(seed) = ff.seed
        && seed != m.seed
    {
        return Err(ExportError::Content(format!(
            "The match is the fight of seed {}, but the fight file says seed {seed}, so they do not belong together; \
             nothing was made.",
            m.seed
        )));
    }
    if bf_content::bar_match(ff, m.seed)? != *m {
        return Err(ExportError::Content(format!(
            "The match of seed {} is not the one the fight file plays (its fighters, Bar Fight settings, tempo or \
             handicap differ), so they do not belong together; nothing was made.",
            m.seed
        )));
    }
    if m.winner.is_none() || m.t_ko.is_none() {
        return Err(ExportError::Content(format!(
            "The match of seed {} has no K.O., so it has no video; nothing was made, so choose another seed.",
            m.seed
        )));
    }
    Ok(FightFile {
        seed: Some(m.seed),
        ..ff.clone()
    })
}

/// One Bar Fight job's inputs.
struct BarJob<'a> {
    /// The fight file, as saved beside the video.
    ff: &'a FightFile,
    m: &'a Arc<Match>,
    out: Making<'a>,
}

impl BarJob<'_> {
    /// Everything between the temporary folder and the move, written into `tmp`: the picture and the soundtrack (for a
    /// whole video made and fixed beside the frames of the checks before the render, and those frames fixed); the file
    /// ([`Making::file`]) and the files beside it ([`Making::save`]).
    fn make(&self, tmp: &mut TempFolder, stop: &dyn Fn() -> Result<(), ExportError>) -> Result<(), ExportError> {
        let (ff, m, on) = (self.ff, self.m, self.out.on);
        on(JobEvent::Stage(stage::SOUNDTRACK));
        let pic = picture(m, ff, self.out.fps)?;
        stop()?;
        // a clip has no checks: its soundtrack is made here; a whole video's is made beside the frames the checks draw
        let mut st = if self.out.whole {
            None
        } else {
            Some(build_bar_soundtrack(m, ff)?)
        };
        stop()?;

        // the frames the checks drew, which the video takes instead of drawing them again, and those a fix changed
        let mut kept = Kept::new();
        let mut fixed = BTreeMap::new();
        if self.out.whole {
            on(JobEvent::Stage(stage::CHECKS));
            let build = || build_bar_soundtrack(m, ff);
            let cancelled = || self.out.cancel.load(Ordering::SeqCst);
            let fix = |st: &mut Soundtrack| (!cancelled()).then(|| fix_bar_sound(st));
            // (what cannot be measured is said once the frames are drawn)
            let unheard: Mutex<Option<ContentError>> = Mutex::new(None);
            let measure = |st: &Soundtrack| match checks::bar::sound_checks(m, ff, st, self.out.cancel) {
                Ok(results) => results,
                Err(e) => {
                    *unheard.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                    None
                }
            };
            let made = sound_beside_with(&build, &fix, &measure, |sound| {
                checks::bar::pre_render_keeping(&pic, sound, self.out.workers, self.out.cancel)
                    .ok_or_else(ExportError::cancelled)
            });
            if let Some(e) = unheard.into_inner().unwrap_or_else(|e| e.into_inner()) {
                return Err(e.into());
            }
            let ((mut results, drew), sound_made, mut fixes) = made?;
            st = Some(sound_made);
            kept = drew;
            let (frame_fixes, changed) = fix_frames(&mut results, &mut kept, pic.nf(), pic.fps() as usize);
            fixes.extend(frame_fixes);
            fixed = changed;
            let mut results = with_notes(results, &fixes);
            // no check stops the render: one its fix could not put right is only noted
            never_stop(&mut results);
            report(results, on)?;
            stop()?;
        }

        let st = st.ok_or_else(ExportError::cancelled)?;
        self.out.file(tmp, st, &|f| Ok(pic.frame(f)), kept, &fixed, stop)?;
        self.out.save(tmp, ff, stop, &|| {
            catch_unwind(AssertUnwindSafe(|| pic.cover_frame()))
                .map_err(|payload| frame_error(0, pic.fps(), &panic_text(payload)))
        })
    }
}

/// The picture of the match `m` under `ff` at `fps` frames a second ([`build_bar_picture_at`]).
///
/// # Errors
/// As [`build_bar_picture_at`].
fn picture(m: &Arc<Match>, ff: &FightFile, fps: u32) -> Result<BarPicture, ExportError> {
    Ok(build_bar_picture_at(Arc::clone(m), ff, fps)?)
}
