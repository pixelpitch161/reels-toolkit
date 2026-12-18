//! The Stage Dive render job: [`run_dive_job`] turns a Stage Dive fight file and its recorded [`Match`] into the
//! 61 s video, as [`crate::run_job`] does a boxing fight, through the same output folder, encoder and checks of the
//! finished file.
//!
//! Stages, in order ([`JobEvent::Stage`]): [`stage::SOUNDTRACK`] (the soundtrack and the picture are built),
//! [`stage::CHECKS`] (a whole video only), [`stage::FRAMES`], [`stage::ENCODE`], [`stage::VERIFY`],
//! [`stage::SAVE`]. The checks before the render: `safezone`, `levels`, `loudness`, `pushes_on_grid` and
//! `ko_in_window` (Stage Dive's own, [`crate::checks::dive`]), `loop_picture` and `loop_audio`. Before them the end
//! of the sound is joined to its start when the loop check of the sound would fail ([`join_loop_audio`], as
//! boxing's render fixes it). None of the checks stops the render: a failed one is only noted ([`never_stop`]). The finished file gets the `mp4_` checks; one
//! that fails makes the video once more (its flashes held one under the rule), and one that still fails is noted.
//!
//! A whole video's folder holds the mp4, `cover.png` (the line-up card, [`DivePicture::cover_frame`], scaled x3),
//! `caption.txt` and the fight file; a clip's holds only its mp4. `audio.wav` is written into the temporary folder
//! for the encoder and removed before the save. The frames the checks drew are kept and given to the encoder in
//! their turn (a frame is a pure function of its number, so the file is the same).
//!
//! The folder, the encode and its second try, the checks of the finished file and the save are boxing's and Bar
//! Fight's own code ([`in_new_folder`], [`Making`]); the frames the checks before the render need are drawn as theirs
//! are ([`check_frames`], the sound and match checks beside them [`in_turn`]). Only the soundtrack, the picture and
//! the list of checks are Stage Dive's.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use bf_content::{ContentError, build_dive_picture, build_dive_soundtrack, dive_levels};
use bf_core::fightfile::{FightFile, Game};
use bf_picture::dive::DivePicture;
use bf_picture::ring::FrameReport;
use bf_sound::master::Soundtrack;
use bf_stagedive::record::Match;

use crate::ExportError;
use crate::checks::dive::{dive_band_levels, dive_loudness, ko_in_window, over_band_aims, pushes_on_grid};
use crate::checks::{CheckResult, Kept, as_wav16, check_frames, in_turn, loop_audio, never_stop};
use crate::encode::{Ffmpeg, find_ffmpeg};
use crate::fix::{Fixed, join_loop_audio, with_notes};
use crate::job::{JobEvent, JobOpts, Making, frames_to_make, in_new_folder, report, stage, stopped};
use crate::output::TempFolder;

/// Renders the Stage Dive `ff` from its recorded match `m` (played from the file's seed, with a K.O.) into a new
/// folder under `opts.out_root` and gives that folder, with the ffmpeg [`find_ffmpeg`] finds. The folder is named
/// as a boxing video's is, from the file's `fighters` pair ([`in_new_folder`]).
///
/// # Errors
/// An [`ExportError`] in one plain sentence; nothing is left in the output folder.
pub fn run_dive_job(
    ff: &FightFile,
    m: Arc<Match>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    stopped(cancel)?;
    let ffmpeg = find_ffmpeg()?;
    dive_job_with(&ffmpeg, ff, m, opts, on, cancel)
}

/// [`run_dive_job`] with the ffmpeg given. Before any work the fight file and the match are checked; then the job
/// goes as boxing's ([`in_new_folder`]).
fn dive_job_with(
    ffmpeg: &Ffmpeg,
    ff: &FightFile,
    m: Arc<Match>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    let stop = || stopped(cancel);
    if ff.game != Game::StageDive {
        return Err(ExportError::Content(
            "This fight file is not a Stage Dive, so it was not rendered as one.".into(),
        ));
    }
    ff.validate(&bf_content::name_status)
        .map_err(|e| ExportError::from(ContentError::from(e)))?;
    if ff.seed.is_some_and(|s| s != m.seed) {
        return Err(ExportError::Content(format!(
            "The match is the one of seed {}, but the fight file says seed {}, so they do not belong together and \
             nothing was made.",
            m.seed,
            ff.seed.unwrap_or_default()
        )));
    }
    if m.t_ko.is_none() {
        return Err(ExportError::Content(format!(
            "Seed {} has no K.O. before the turns run out, so it has no video; choose another seed (ballfight search \
             lists seeds that fit).",
            m.seed
        )));
    }
    let frames = frames_to_make(opts, &|fps| {
        (bf_stagedive::time::VIDEO * f64::from(fps)).round() as usize
    })?;
    let pair = |k: usize| ff.fighters.get(k).map_or("", String::as_str);
    let names = [pair(0), pair(1)];
    let saved = FightFile {
        seed: Some(m.seed),
        ..ff.clone()
    };
    in_new_folder(names, m.seed, &frames, opts, on, &stop, |tmp, name| {
        let job = DiveJob {
            ff: &saved,
            m: &m,
            out: Making::new(ffmpeg, opts, &frames, name, on, cancel),
        };
        job.make(tmp, &stop)
    })
}

/// Every check a Stage Dive video gets before its render ([`run_dive_job`]'s [`stage::CHECKS`]), on the soundtrack
/// and the 30 fps frames the render would make of the recorded match `m` under `ff`: `safezone`, `levels`,
/// `loudness`, `pushes_on_grid`, `ko_in_window`, `loop_picture`, `loop_audio`, each as measured on the sound and
/// picture as built (before the render's fix of the loop point, and not noted through [`never_stop`]), for
/// `ballfight check`.
///
/// # Errors
/// The soundtrack or the picture cannot be built, or `cancel` was set.
pub fn dive_pre_render(
    ff: &FightFile,
    m: &Arc<Match>,
    workers: usize,
    cancel: &AtomicBool,
) -> Result<Vec<CheckResult>, ExportError> {
    let st = build_dive_soundtrack(m, ff)?;
    let pic = build_dive_picture(Arc::clone(m), ff, 30)?;
    Ok(dive_checks(ff, m, &pic, 30, &st, workers, cancel)?.0)
}

/// One Stage Dive job's inputs.
struct DiveJob<'a> {
    /// The fight file as it is saved beside the video (its seed the match's).
    ff: &'a FightFile,
    m: &'a Arc<Match>,
    out: Making<'a>,
}

impl DiveJob<'_> {
    /// Everything between the temporary folder and the move, written into `tmp`: the soundtrack (its end joined to
    /// its start for a whole video) and the picture; for a whole video the checks before the render; the file
    /// ([`Making::file`]) and the files beside it ([`Making::save`]).
    fn make(&self, tmp: &mut TempFolder, stop: &dyn Fn() -> Result<(), ExportError>) -> Result<(), ExportError> {
        let (ff, on) = (self.ff, self.out.on);
        on(JobEvent::Stage(stage::SOUNDTRACK));
        let mut st = build_dive_soundtrack(self.m, ff)?;
        // the end of the sound brought to the level of its start, so the loop does not step (a whole video only)
        let loop_fix = if self.out.whole {
            join_loop_audio(&mut st.master).map(|note| Fixed {
                name: "loop_audio",
                note,
            })
        } else {
            None
        };
        stop()?;
        let pic = build_dive_picture(Arc::clone(self.m), ff, self.out.fps)?;
        stop()?;

        let mut kept = Kept::new();
        if self.out.whole {
            on(JobEvent::Stage(stage::CHECKS));
            let (results, drew) = dive_checks(ff, self.m, &pic, self.out.fps, &st, self.out.workers, self.out.cancel)?;
            kept = drew;
            let mut results = with_notes(results, loop_fix.as_slice());
            never_stop(&mut results);
            report(results, on)?;
            stop()?;
        }

        self.out
            .file(tmp, st, &|f| Ok(pic.frame(f)), kept, &BTreeMap::new(), stop)?;
        self.out.save(tmp, ff, stop, &|| Ok(pic.cover_frame()))
    }
}

/// Every check before the render on the picture `pic` (drawn at `fps`) and the soundtrack `st`, and the frames it
/// drew: the safe zone on a frame every 0.25 s and the loop's picture on the last 5 s and the first second, drawn as
/// boxing's are ([`check_frames`]; a Stage Dive has no flash check), with the sound and match checks beside them
/// ([`in_turn`]).
///
/// # Errors
/// The levels the sound checks read cannot be measured, or `cancel` was set.
fn dive_checks(
    ff: &FightFile,
    m: &Match,
    pic: &DivePicture,
    fps: u32,
    st: &Soundtrack,
    workers: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<CheckResult>, Kept), ExportError> {
    let kept: Mutex<Kept> = Mutex::new(BTreeMap::new());
    let draw = |f: usize| {
        let (img, log) = pic.frame_logged(f);
        kept.lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(f, (img.clone(), FrameReport::default()));
        (img, log)
    };
    // the levels over the band, the loudness and the loop's sound, and the match's own two, beside the frames
    let beside = || -> Option<Result<Vec<CheckResult>, ExportError>> {
        let measured = dive_levels(m, ff, st).and_then(|levels| Ok((over_band_aims(m, ff, st)?, levels)));
        let (aims, levels) = match measured {
            Ok(found) => found,
            Err(e) => return Some(Err(e.into())),
        };
        let master = as_wav16(&st.master);
        in_turn(
            &[
                &|| dive_band_levels(&levels, &aims),
                &|| dive_loudness(&levels),
                &|| loop_audio(&master),
                &|| pushes_on_grid(m),
                &|| ko_in_window(m),
            ],
            cancel,
        )
        .map(Ok)
    };
    let (frames, sound) =
        check_frames(&draw, pic.nf(), fps, (0, 0), workers, cancel, beside).ok_or_else(ExportError::cancelled)?;
    let [levels_r, loudness_r, loop_audio_r, grid_r, window_r]: [CheckResult; 5] =
        sound?.try_into().map_err(|_| ExportError::cancelled())?;
    let results = vec![
        frames.safezone,
        levels_r,
        loudness_r,
        grid_r,
        window_r,
        frames.loop_picture,
        loop_audio_r,
    ];
    Ok((results, kept.into_inner().unwrap_or_else(|e| e.into_inner())))
}
