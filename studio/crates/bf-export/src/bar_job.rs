//! The Bar Fight render job (the Bar Fight plan's Task 19): the video of a Bar Fight match, made as
//! [`crate::run_job`] makes a boxing fight's. It goes through the same stages and sends the same events
//! ([`stage`], [`JobEvent`]), makes the same folder (`<a>_vs_<b>`, or `<a>_vs_<b>_seed<N>` when that is taken; a clip
//! `<a>_vs_<b>_frames<A>-<B>` holding only its mp4), encodes with the same encoder from the same `audio.wav`, makes the
//! file a second time when it fails a check of the finished file, and saves the same files beside the video:
//! `cover.png` (here the line-up card, frame 0, at the video's size), `caption.txt` and the fight file, last.
//!
//! What a Bar Fight has of its own is its soundtrack ([`build_bar_soundtrack`]), its picture, the page
//! ([`build_bar_picture`]), and its checks before the render ([`checks::bar::pre_render`]): the page and the sound are
//! checked as a boxing video's ring and sound are (the safe zone, the levels, the band, the loudness, the flashes and
//! the loop's picture and sound; not the focus, as the page has no lens), then the beat grid and the K.O. window. As
//! for boxing, what a check would fail is fixed first where it can be: the sound before the checks ([`fix_sound`]:
//! the sides over the band, the loudness evened out and set, the loop point joined), the frames the checks drew at the
//! loop point and for flashes ([`fix_frames`]); every frame goes to ffmpeg through a flash guard, the finished file is
//! checked frame by frame for flashes, and no check stops the render ([`checks::never_stop`]).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use bf_barfight::Match;
use bf_content::{BarSound, build_bar_picture, build_bar_soundtrack};
use bf_core::fightfile::FightFile;
use bf_picture::config::DUR;
use bf_picture::page::{BarArt, BarPicture};

use crate::ExportError;
use crate::checks::{self, BandPlan, Kept, never_stop, panic_text};
use crate::encode::{Ffmpeg, find_ffmpeg};
use crate::fix::{fix_frames, fix_sound, with_notes};
use crate::job::{JobEvent, JobOpts, Making, frame_error, frames_to_make, in_new_folder, report, stage, stopped};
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
    // the sides' buses against the band: the plan also checks that the file is a Bar Fight this app can play
    let plan = BandPlan::of_bar(ff)?;
    let saved = belongs(ff, &m)?;
    let names = [ff.fighters[0].as_str(), ff.fighters[1].as_str()];
    let frames = frames_to_make(opts, &|fps| (f64::from(fps) * DUR) as usize)?;
    in_new_folder(names, m.seed, &frames, opts, on, &stop, |tmp, name| {
        let job = BarJob {
            ff: &saved,
            m: &m,
            plan: &plan,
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
    /// The sides' buses against the band ([`BandPlan::of_bar`]).
    plan: &'a BandPlan,
    out: Making<'a>,
}

impl BarJob<'_> {
    /// Everything between the temporary folder and the move, written into `tmp`: the soundtrack and the picture; for
    /// a whole video the sound fixed, the checks before the render and the frames they drew fixed; the file
    /// ([`Making::file`]) and the files beside it ([`Making::save`]).
    fn make(&self, tmp: &mut TempFolder, stop: &dyn Fn() -> Result<(), ExportError>) -> Result<(), ExportError> {
        let (ff, m, on) = (self.ff, self.m, self.out.on);
        on(JobEvent::Stage(stage::SOUNDTRACK));
        let mut st = build_bar_soundtrack(m, ff)?;
        stop()?;
        let pic = picture(m, ff, self.out.fps)?;
        stop()?;

        // the frames the checks drew, which the video takes instead of drawing them again, and those a fix changed
        let mut kept = Kept::new();
        let mut fixed = BTreeMap::new();
        if self.out.whole {
            // the show the music reads the match by: the fight from the first aim to the K.O.
            let show = BarSound::of(m)?.show;
            let mut fixes = fix_sound(&mut st, &show, self.plan);
            stop()?;
            on(JobEvent::Stage(stage::CHECKS));
            let (mut results, drew) =
                checks::bar::pre_render_keeping(&pic, &st, &show, self.plan, self.out.workers, self.out.cancel)
                    .ok_or_else(ExportError::cancelled)?;
            kept = drew;
            let span = checks::bar::flash_span(m, pic.fps());
            let (frame_fixes, changed) = fix_frames(&mut results, &mut kept, pic.nf(), span, pic.fps() as usize);
            fixes.extend(frame_fixes);
            fixed = changed;
            let mut results = with_notes(results, &fixes);
            // no check stops the render: one its fix could not put right is only noted
            never_stop(&mut results);
            report(results, on)?;
            stop()?;
        }

        self.out.file(tmp, st, &|f| Ok(pic.frame(f)), kept, &fixed, stop)?;
        self.out.save(tmp, ff, stop, &|| {
            catch_unwind(AssertUnwindSafe(|| pic.cover_frame()))
                .map_err(|payload| frame_error(0, pic.fps(), &panic_text(payload)))
        })
    }
}

/// The picture of the match `m` under `ff` at `fps`: [`build_bar_picture`]'s, drawn as often as the video shows it.
///
/// # Errors
/// As [`build_bar_picture`]; or the picture code panicked at `fps` (caught here).
fn picture(m: &Arc<Match>, ff: &FightFile, fps: u32) -> Result<BarPicture, ExportError> {
    let pic = build_bar_picture(Arc::clone(m), ff)?;
    if pic.fps() == fps {
        return Ok(pic);
    }
    let art = BarArt {
        fps,
        ..pic.art().clone()
    };
    catch_unwind(AssertUnwindSafe(|| BarPicture::new(Arc::clone(m), art))).map_err(|payload| {
        ExportError::Content(format!(
            "This fight cannot be rendered: its picture could not be built at {fps} frames a second ({}).",
            panic_text(payload).trim_end_matches('.')
        ))
    })
}
