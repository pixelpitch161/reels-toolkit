//! The Stage Dive render job: [`run_dive_job`] turns a Stage Dive fight file and its recorded [`Match`] into the
//! 61 s video, as [`crate::run_job`] does a boxing fight, through the same output folder, encoder and checks of the
//! finished file.
//!
//! Stages, in order ([`JobEvent::Stage`]): [`stage::SOUNDTRACK`] (the picture is built, and a clip's soundtrack),
//! [`stage::CHECKS`] (a whole video only), [`stage::FRAMES`], [`stage::ENCODE`], [`stage::VERIFY`],
//! [`stage::SAVE`]. The checks before the render: `safezone`, `levels`, `loudness`, `hits_on_beat`, `ko_in_window` and
//! `same_ending` (Stage Dive's own, [`crate::checks::dive`]), `loop_picture` and `loop_audio`. As for boxing, a whole
//! video's soundtrack is made beside the frames the checks draw ([`sound_beside_with`]); before its checks its end is
//! joined to its start when the loop check of the sound would fail ([`join_loop_audio`], as boxing's render fixes it).
//! None of the checks stops the render: a failed one is only noted ([`never_stop`]). The finished file gets the `mp4_` checks; one
//! that fails makes the video once more (its flashes held one under the rule), and one that still fails is noted.
//!
//! A whole video's folder holds the mp4, `cover.png` (the line-up card, [`DivePicture::cover_frame`], scaled x3),
//! `caption.txt` and the fight file; a clip's holds only its mp4. `audio.wav` is written into the temporary folder
//! for the encoder and removed before the save. The frames the checks drew are kept and given to the encoder in
//! their turn (a frame is a pure function of its number, so the file is the same).
//!
//! The folder, the encode and its second try, the checks of the finished file and the save are boxing's and Bar
//! Fight's own code ([`in_new_folder`], [`Making`]); the frames the checks before the render need are drawn as theirs
//! are ([`check_frames`], with the sound and match checks beside them). Only the soundtrack, the picture and
//! the list of checks are Stage Dive's.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use bf_content::{ContentError, DiveSound, build_dive_soundtrack, dive_levels};
use bf_core::fightfile::{FightFile, Game};
use bf_dive::clock::VIDEO;
use bf_dive::record::Match;
use bf_dive_art::build_dive_picture;
use bf_picture::Rgb8;
use bf_picture::dive::DivePicture;
use bf_picture::dive::cue::Cues;
use bf_picture::ring::FrameReport;
use bf_picture::ui::DrawLog;
use bf_sound::master::Soundtrack;

use crate::ExportError;
use crate::checks::dive::{dive_band_levels, dive_loudness, hits_on_beat, ko_in_window, over_band_aims, same_ending};
use crate::checks::{CheckResult, Kept, as_wav16, check_frames, in_turn, loop_audio, never_stop};
use crate::encode::{Ffmpeg, find_ffmpeg};
use crate::fix::{Fixed, join_loop_audio, with_notes};
use crate::job::{JobEvent, JobOpts, Making, frames_to_make, in_new_folder, report, sound_beside_with, stage, stopped};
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
    // a new fighter is in Boxing before it has moves here
    bf_content::check_moves(ff)?;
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
    if m.t_ko().is_none() {
        return Err(ExportError::Content(format!(
            "Seed {} has no winner before the video ends, so it has no video; choose another seed (ballfight search \
             lists seeds that fit).",
            m.seed
        )));
    }
    let frames = frames_to_make(opts, &|fps| (VIDEO * f64::from(fps)).round() as usize)?;
    let pair = |k: usize| ff.fighters.get(k).map_or("", String::as_str);
    let names = [pair(0), pair(1)];
    let saved = FightFile {
        seed: Some(m.seed),
        ..ff.clone()
    };
    in_new_folder(names, ff.game, m.seed, &frames, opts, on, &stop, |tmp, name| {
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
/// `loudness`, `hits_on_beat`, `ko_in_window`, `same_ending`, `loop_picture`, `loop_audio`, each as measured on the sound and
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
    let pic = build_dive_picture(m.clone(), ff, 30)?;
    let sound = || sound_and_match(ff, m, pic.cues(), &st, cancel);
    Ok(dive_checks(&pic, 30, &sound, workers, cancel)?.0)
}

/// One Stage Dive job's inputs.
struct DiveJob<'a> {
    /// The fight file as it is saved beside the video (its seed the match's).
    ff: &'a FightFile,
    m: &'a Arc<Match>,
    out: Making<'a>,
}

impl DiveJob<'_> {
    /// Everything between the temporary folder and the move, written into `tmp`: the picture and the soundtrack
    /// (for a whole video made, its end joined to its start, beside the frames of the checks before the render); the
    /// file ([`Making::file`]) and the files beside it ([`Making::save`]).
    fn make(&self, tmp: &mut TempFolder, stop: &dyn Fn() -> Result<(), ExportError>) -> Result<(), ExportError> {
        let (ff, on) = (self.ff, self.out.on);
        on(JobEvent::Stage(stage::SOUNDTRACK));
        let pic = build_dive_picture(self.m.clone(), ff, self.out.fps)?;
        stop()?;
        // a clip has no checks: its soundtrack is made here; a whole video's is made beside the frames the checks draw
        let mut st = if self.out.whole {
            None
        } else {
            Some(build_dive_soundtrack(self.m, ff)?)
        };
        stop()?;

        let mut kept = Kept::new();
        if self.out.whole {
            on(JobEvent::Stage(stage::CHECKS));
            let build = || build_dive_soundtrack(self.m, ff);
            // the end of the sound brought to the level of its start, so the loop does not step (not once cancelled)
            let fix = |st: &mut Soundtrack| -> Option<Vec<Fixed>> {
                if self.out.cancel.load(Ordering::SeqCst) {
                    return None;
                }
                let note = join_loop_audio(&mut st.master);
                let fixed = note.map(|note| Fixed {
                    name: "loop_audio",
                    note,
                });
                Some(fixed.into_iter().collect())
            };
            let measure = |st: &Soundtrack| sound_and_match(ff, self.m, pic.cues(), st, self.out.cancel);
            let ((results, drew), sound_made, fixes) = sound_beside_with(&build, &fix, &measure, |sound| {
                dive_checks(&pic, self.out.fps, sound, self.out.workers, self.out.cancel)
            })?;
            st = Some(sound_made);
            kept = drew;
            let mut results = with_notes(results, &fixes);
            never_stop(&mut results);
            report(results, on)?;
            stop()?;
        }

        let st = st.ok_or_else(ExportError::cancelled)?;
        self.out
            .file(tmp, st, &|f| Ok(pic.frame(f)), kept, &BTreeMap::new(), stop)?;
        self.out.save(tmp, ff, stop, &|| Ok(pic.cover_frame()))
    }
}

/// What the checks beside the frames found, in this order: `levels`, `loudness`, `loop_audio`, `hits_on_beat`,
/// `ko_in_window` and `same_ending`; or why the sound could not be measured.
type BesideChecks = Result<[CheckResult; 6], ExportError>;

/// The checks a Stage Dive runs beside its frames, one after another ([`in_turn`]): the levels over the band, the
/// loudness and the loop's sound of the soundtrack `st`, and the match's own three, with its picture's `cues`. `None` once
/// `cancel` is set.
fn sound_and_match(
    ff: &FightFile,
    m: &Match,
    cues: &Cues,
    st: &Soundtrack,
    cancel: &AtomicBool,
) -> Option<BesideChecks> {
    let measured =
        dive_levels(m, ff, st).and_then(|levels| Ok((over_band_aims(m, ff, st)?, levels, DiveSound::of(m)?.score)));
    let (aims, levels, score) = match measured {
        Ok(found) => found,
        Err(e) => return Some(Err(e.into())),
    };
    let master = as_wav16(&st.master);
    in_turn(
        &[
            &|| Some(dive_band_levels(&levels, &aims)),
            &|| Some(dive_loudness(&levels)),
            &|| Some(loop_audio(&master)),
            &|| Some(hits_on_beat(m, cues, &score)),
            &|| Some(ko_in_window(m)),
            &|| Some(same_ending(m, cues)),
        ],
        cancel,
    )?
    .try_into()
    .ok()
    .map(Ok)
}

/// Every check before the render on the picture `pic` (drawn at `fps`), and the frames it drew ([`checks_beside`]).
///
/// # Errors
/// As [`checks_beside`].
fn dive_checks(
    pic: &DivePicture,
    fps: u32,
    sound: &(dyn Fn() -> Option<BesideChecks> + Sync),
    workers: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<CheckResult>, Kept), ExportError> {
    checks_beside(&|f| pic.frame_logged(f), pic.nf(), fps, sound, workers, cancel)
}

/// Every check before the render of a video of `nf` frames at `fps`, drawn by `frame`, and the frames it drew: the
/// safe zone on a frame every 0.25 s and the loop's picture on the last 5 s and the first second, drawn as boxing's
/// are ([`check_frames`]), with `sound` (the sound and match checks, [`sound_and_match`]) beside them. A `sound` that
/// fails stops the frames: nothing would read them.
///
/// # Errors
/// The levels the sound checks read cannot be measured, or the job was cancelled.
fn checks_beside(
    frame: &(dyn Fn(usize) -> (Rgb8, DrawLog) + Sync),
    nf: usize,
    fps: u32,
    sound: &(dyn Fn() -> Option<BesideChecks> + Sync),
    workers: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<CheckResult>, Kept), ExportError> {
    let kept: Mutex<Kept> = Mutex::new(BTreeMap::new());
    let draw = |f: usize| {
        let (img, log) = frame(f);
        kept.lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(f, (img.clone(), FrameReport::default()));
        (img, log)
    };
    let unmeasured: Mutex<Option<ExportError>> = Mutex::new(None);
    let beside = || match sound()? {
        Ok(found) => Some(found),
        Err(e) => {
            *unmeasured.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
            None
        }
    };
    let Some((frames, beside)) = check_frames(&draw, nf, fps, workers, cancel, beside) else {
        let why = unmeasured.into_inner().unwrap_or_else(|e| e.into_inner());
        return Err(why.unwrap_or_else(ExportError::cancelled));
    };
    let [levels_r, loudness_r, loop_audio_r, beat_r, window_r, ending_r] = beside;
    let results = vec![
        frames.safezone,
        levels_r,
        loudness_r,
        beat_r,
        window_r,
        ending_r,
        frames.loop_picture,
        loop_audio_r,
    ];
    Ok((results, kept.into_inner().unwrap_or_else(|e| e.into_inner())))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn a_sound_that_fails_stops_the_check_frames() {
        // the soundtrack cannot be made, or its levels cannot be measured, once the frames beside it are being drawn:
        // the reason is told, and at once: most of the 400 frames are never drawn
        for made in [false, true] {
            let (drawn, cancel) = (AtomicUsize::new(0), AtomicBool::new(false));
            let frame = |f: usize| {
                drawn.fetch_add(1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(10));
                (Rgb8::from_vec(1, 1, 3, vec![(f % 256) as u8, 0, 0]), DrawLog::new())
            };
            let build = || {
                let t0 = Instant::now();
                while drawn.load(Ordering::SeqCst) < 4 && t0.elapsed() < Duration::from_secs(10) {
                    std::thread::sleep(Duration::from_millis(1));
                }
                if made {
                    Ok(Soundtrack {
                        master: Vec::new(),
                        stems: BTreeMap::new(),
                    })
                } else {
                    Err(ContentError::Sound("the tuba has no breath left".into()))
                }
            };
            let measure = |_: &Soundtrack| Some(Err(ExportError::Content("no levels to read".into())));
            let told = sound_beside_with(&build, &|_: &mut Soundtrack| Some(Vec::new()), &measure, |sound| {
                checks_beside(&frame, 1830, 30, sound, 2, &cancel)
            });
            let text = told.map(|_| ()).unwrap_err().to_string();
            let want = if made {
                "no levels to read"
            } else {
                "the tuba has no breath left"
            };
            assert!(text.contains(want), "{text}");
            let drawn = drawn.into_inner();
            assert!((4..200).contains(&drawn), "{want}: {drawn} frames drawn");
        }
    }
}
