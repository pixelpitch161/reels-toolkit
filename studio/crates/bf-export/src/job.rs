//! The render job (§9): build the soundtrack, run the checks, draw and encode every frame, check the finished
//! file, write the files beside it and move the folder into place.
//!
//! Stages, in order ([`JobEvent::Stage`]): [`stage::SOUNDTRACK`], [`stage::CHECKS`] (a whole video only),
//! [`stage::FRAMES`] (the frames drawn and piped to ffmpeg; [`JobEvent::Progress`] after each), [`stage::ENCODE`]
//! (ffmpeg finishes the file), [`stage::VERIFY`], [`stage::SAVE`]. Each check's result is sent as
//! [`JobEvent::Check`] when it is known. No check stops the job: what a check would fail is fixed first, a finished
//! file that fails its checks is made once more, and a check that still fails after that is only noted
//! ([`crate::checks::never_stop`]).
//!
//! Cancel is looked at between the stages, before each frame is drawn (in the pre-render checks too), all through the
//! soundtrack's fixes and its band check and before each of its other checks, every 50 ms while a frame is awaited, and
//! while the finished file is decoded: it acts within about a second everywhere except inside the soundtrack's build,
//! which runs to its end (about 4 s in the Classic arrangement, several times that in the Composed one).
//!
//! Frames are drawn on `workers` threads, at most `2 x workers` ahead of the encoder, and given to ffmpeg strictly
//! in order, so memory stays bounded and the video does not depend on the number of workers. Raw frames are never
//! written to disk. The frames the checks drew (400 of a video's 1,830, or 580 of its 3,660 at 60 frames a second)
//! are kept in memory (about 276 MB, or 401 MB) and given to ffmpeg in their turn instead of being drawn twice: a
//! frame is a pure function of its number, so the file is the same.
//!
//! A Bar Fight's job ([`crate::bar_job`]) makes its folder, its soundtrack beside the check frames, its file and the
//! files beside it with the same code ([`in_new_folder`], [`sound_beside`], [`Making`]); only what its sound and its
//! picture are built from and its checks before the render are its own.

use std::collections::BTreeMap;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use bf_content::{ContentError, build_picture, build_soundtrack};
use bf_core::fightfile::{FightFile, Game};
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_picture::Rgb8;
#[cfg(test)]
use bf_picture::config::FPS;
use bf_picture::ring::{FrameReport, Picture, upscale3};
use bf_sound::master::Soundtrack;
use bf_sound::wav::wav16_bytes;

use crate::checks::flash::LIMIT;
use crate::checks::{
    BandPlan, CheckResult, Checked, Kept, SoundChecks, never_stop, panic_text, pre_render_keeping, sound_checks,
};
use crate::encode::{ENCODING_NOTE, EncodeSpeed, Encoder, Ffmpeg, find_ffmpeg};
use crate::fix::{Fixed, FlashGuard, fix_frames, fix_sound_until, with_notes};
use crate::output::{TempFolder, caption_text, clip_folder_name, folder_stem, png_bytes, prepare_root, taken};
use crate::probe::verify_until;
use crate::{ExportError, output};

/// The names of the stages a job goes through, in order.
pub mod stage {
    /// The soundtrack is built.
    pub const SOUNDTRACK: &str = "soundtrack";
    /// The checks before the render (a whole video only): safe zone, levels, band, loudness, loop.
    pub const CHECKS: &str = "checks";
    /// The frames are drawn and given to ffmpeg.
    pub const FRAMES: &str = "frames";
    /// ffmpeg finishes the file.
    pub const ENCODE: &str = "encode";
    /// The finished file is checked.
    pub const VERIFY: &str = "verify";
    /// The cover, the caption and the fight file are written and the folder moved into place.
    pub const SAVE: &str = "save";
    /// All of them, in order.
    pub const ALL: [&str; 6] = [SOUNDTRACK, CHECKS, FRAMES, ENCODE, VERIFY, SAVE];
}

/// What a job is asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobOpts {
    /// The output folder; the video's own folder goes in it. Made if it is missing.
    pub out_root: PathBuf,
    /// The threads that draw frames (at least one is used).
    pub workers: usize,
    /// Only these frames (a clip, for tests and quick looks). A clip is never a finished video (ruling R41): its
    /// folder and file are `<a>_vs_<b>_frames<A>-<B>` and hold only the mp4 (no cover, caption or fight file),
    /// and the checks before the render and the two loop checks of the file are left out, since they are about
    /// the whole video. `None` for the whole video.
    pub frames: Option<Range<usize>>,
    /// How the video is encoded. [`EncodeSpeed::Best`] (the default) makes exactly the files it always made; a
    /// video (or clip) made with [`EncodeSpeed::Faster`] also has [`ENCODING_NOTE`] in its folder, saying so. The
    /// fight file is the same either way.
    pub speed: EncodeSpeed,
    /// Frames a second: 30, the series' own rate (the default), or 60 for smoother motion. The fight is the same
    /// either way (its seed, its moves, its winner and its sound); a 60 fps video's picture is drawn from the
    /// same fight recorded twice as often, and takes about twice as long to make.
    pub fps: u32,
    /// How many times the two fighters have met before in this game: a whole video's folder is a rematch's
    /// (`..._rematch_<N>`) from 1 on ([`output::folder_name`]).
    pub rematches: u32,
}

/// The frame rates a video can be made at.
pub const FRAME_RATES: [u32; 2] = [30, 60];

/// What a running job reports.
#[derive(Clone, Debug, PartialEq)]
pub enum JobEvent {
    /// A stage begins (one of [`stage::ALL`]).
    Stage(&'static str),
    /// `done` of `total` frames are drawn and given to ffmpeg, `seconds` after the first frame was started.
    Progress { done: usize, total: usize, seconds: f64 },
    /// A check's result.
    Check(CheckResult),
    /// The video is saved in this folder.
    Done(PathBuf),
}

/// Renders the fight `ff` from its recording `rec` into a new folder under `opts.out_root` and gives that folder,
/// with the ffmpeg [`find_ffmpeg`] finds.
///
/// # Errors
/// An [`ExportError`] in one plain sentence.
pub fn run_job(
    ff: &FightFile,
    rec: Arc<Recording>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(ExportError::cancelled());
    }
    let ffmpeg = find_ffmpeg()?;
    job_with(&ffmpeg, ff, rec, opts, on, cancel)
}

/// [`run_job`] with the ffmpeg given: a stand-in from `ffmpeg_at`. Not for the app: only `bf-export`'s own tests
/// use it, through the `test-support` feature their dev-dependency turns on.
///
/// # Errors
/// As [`run_job`].
#[cfg(feature = "test-support")]
pub fn run_job_using(
    ffmpeg: &Ffmpeg,
    ff: &FightFile,
    rec: Arc<Recording>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    job_with(ffmpeg, ff, rec, opts, on, cancel)
}

/// [`run_job`] with the ffmpeg given.
///
/// Before any work: the fight file is checked, the output folder is made if missing and the video's folder name
/// is decided ([`output::folder_name`], [`output::clip_folder_name`]); a name that is taken all the same is an error.
/// Everything is written into a hidden temporary folder beside it, which a failure or a cancel removes.
///
/// # Errors
/// An [`ExportError`] in one plain sentence; nothing is left in the output folder (unless the temporary folder
/// could not be removed, which the sentence then says, or the finished video's name was taken at the last
/// moment, when the finished folder is kept and named).
fn job_with(
    ffmpeg: &Ffmpeg,
    ff: &FightFile,
    rec: Arc<Recording>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    let stop = || stopped(cancel);
    stop()?;
    // validate() refuses any fight file without exactly two fighters
    bf_content::validate(ff)?;
    let names = [ff.fighters[0].as_str(), ff.fighters[1].as_str()];
    let seed = ff.seed.unwrap_or(rec.seed);
    let frames = frames_to_make(opts, &|fps| ff.grid().at_fps(fps).nf)?;
    // the picture of a video at another frame rate than the recording's is drawn from the same fight recorded at
    // that rate; the sound is always made from the recording given
    let pic_rec = if rec.fps == opts.fps {
        Arc::clone(&rec)
    } else {
        Arc::new(refight(ff, &rec, seed, opts.fps)?)
    };
    in_new_folder(names, ff.game, seed, &frames, opts, on, &stop, |tmp, name| {
        let job = Job {
            ff,
            rec: &rec,
            pic_rec: &pic_rec,
            out: Making::new(ffmpeg, opts, &frames, name, on, cancel),
        };
        job.make(tmp, &stop)
    })
}

/// `Ok` until `cancel` is set, then the error of a cancelled job.
pub(crate) fn stopped(cancel: &AtomicBool) -> Result<(), ExportError> {
    if cancel.load(Ordering::SeqCst) {
        Err(ExportError::cancelled())
    } else {
        Ok(())
    }
}

/// The frames a job makes: all `nf_at(opts.fps)` of the video, or the clip `opts.frames`.
///
/// # Errors
/// A frame rate that is not one of [`FRAME_RATES`], or a clip that is not a stretch of the video.
pub(crate) fn frames_to_make(opts: &JobOpts, nf_at: &dyn Fn(u32) -> usize) -> Result<Range<usize>, ExportError> {
    if !FRAME_RATES.contains(&opts.fps) {
        return Err(ExportError::Content(format!(
            "A video is made at 30 or 60 frames a second, not {}, so nothing was made.",
            opts.fps
        )));
    }
    let nf = nf_at(opts.fps);
    match &opts.frames {
        None => Ok(0..nf),
        Some(r) if r.start < r.end && r.end <= nf => Ok(r.clone()),
        Some(r) => Err(ExportError::Clip(format!(
            "The frames {} to {} are not a stretch of the video's {nf} frames (0 to {}), so nothing was made; ask \
             for frames inside it.",
            r.start,
            r.end,
            nf - 1
        ))),
    }
}

/// Makes a video of `names` (fought with `seed`) in a new folder under `opts.out_root` and gives that folder: the
/// output folder is made if missing, the video's folder name decided ([`output::folder_name`], or
/// [`output::clip_folder_name`] for the clip `frames`; a name that is taken all the same is an error before any work), and
/// `make(tmp, name)` writes everything into a hidden temporary folder beside it, which is then moved into place and
/// [`JobEvent::Done`] sent. A failure or a cancel removes the temporary folder.
///
/// # Errors
/// As [`run_job`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn in_new_folder(
    names: [&str; 2],
    game: Game,
    seed: u64,
    frames: &Range<usize>,
    opts: &JobOpts,
    on: &(dyn Fn(JobEvent) + Sync),
    stop: &dyn Fn() -> Result<(), ExportError>,
    make: impl FnOnce(&mut TempFolder, &str) -> Result<(), ExportError>,
) -> Result<PathBuf, ExportError> {
    let whole = opts.frames.is_none();
    let root = std::path::absolute(&opts.out_root).unwrap_or_else(|_| opts.out_root.clone());
    prepare_root(&root)?;
    let (target, first) = if whole {
        (
            output::folder_name(names, game, opts.rematches, &root),
            root.join(output::video_name(names, game, 0)),
        )
    } else {
        let stem = folder_stem(names);
        (
            clip_folder_name(names, seed, frames, &root),
            root.join(format!("{stem}_frames{}-{}", frames.start, frames.end)),
        )
    };
    if taken(&target) {
        return Err(ExportError::Folder(format!(
            "Both {} and {} are already taken in the output folder, so nothing was made; move or rename one of \
             them, or choose another folder.",
            first.display(),
            target.display()
        )));
    }
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| folder_stem(names));
    stop()?;
    let mut tmp = TempFolder::create(&root, &name)?;
    let made = make(&mut tmp, &name).and_then(|()| tmp.move_to(&target));
    match made {
        Ok(()) => {
            on(JobEvent::Done(target.clone()));
            Ok(target)
        }
        Err(e) => match tmp.discard() {
            Ok(()) => Err(e),
            Err(left) => Err(e.with_clause(&left)),
        },
    }
}

/// The soundtrack a whole video's checks made beside the frames, with the fixes it took, or why it could not be made.
type SoundMade = Result<(Soundtrack, Vec<Fixed>), ExportError>;

/// Runs the checks before a whole video's render, `check`, while its soundtrack is made, all of it beside the frames
/// the checks draw: `build` builds it, the sound that would fail a check is fixed ([`crate::fix::fix_sound`]) and then
/// checked ([`sound_checks`]), in the closure given to `check`. That closure gives `None` when the soundtrack could not
/// be built or `cancel` was set, which stops the frames too ([`crate::checks::check_frames`]): the build runs to its
/// end, and from there on `cancel` is looked at all the way ([`fix_sound_until`]). Gives what `check` gave, the
/// soundtrack and its fixes. A Bar Fight's and a Stage Dive's fix and checks of the sound are their own, in
/// [`sound_beside_with`].
///
/// # Errors
/// Why the soundtrack could not be made (before anything `check` says of it), then `check`'s own error.
pub(crate) fn sound_beside<C>(
    build: &(dyn Fn() -> Result<Soundtrack, ContentError> + Sync),
    show: &Show,
    plan: &BandPlan,
    cancel: &AtomicBool,
    check: impl FnOnce(&SoundChecks<'_>) -> Result<C, ExportError>,
) -> Result<(C, Soundtrack, Vec<Fixed>), ExportError> {
    sound_beside_with(
        build,
        &|st| fix_sound_until(st, show, plan, &|| cancel.load(Ordering::SeqCst)),
        &|st| sound_checks(st, show, plan, cancel),
        check,
    )
}

/// [`sound_beside`] with the fix and the checks of the sound given: `fix` puts right what it can of the soundtrack
/// `build` built and says what it changed, then `measure` checks it (`None` from either: cancelled).
///
/// # Errors
/// As [`sound_beside`].
pub(crate) fn sound_beside_with<S, C>(
    build: &(dyn Fn() -> Result<Soundtrack, ContentError> + Sync),
    fix: &(dyn Fn(&mut Soundtrack) -> Option<Vec<Fixed>> + Sync),
    measure: &(dyn Fn(&Soundtrack) -> Option<S> + Sync),
    check: impl FnOnce(&(dyn Fn() -> Option<S> + Sync)) -> Result<C, ExportError>,
) -> Result<(C, Soundtrack, Vec<Fixed>), ExportError> {
    let made: Mutex<Option<SoundMade>> = Mutex::new(None);
    let sound = || -> Option<S> {
        let built = match build() {
            Ok(mut st) => {
                let fixes = fix(&mut st)?;
                Ok((st, fixes))
            }
            Err(e) => Err(e.into()),
        };
        let results = match &built {
            Ok((st, _)) => measure(st),
            Err(_) => None,
        };
        *made.lock().unwrap_or_else(|e| e.into_inner()) = Some(built);
        results
    };
    let checked = check(&sound);
    let built = made.into_inner().unwrap_or_else(|e| e.into_inner());
    if let Some(Err(e)) = built {
        return Err(e);
    }
    let checked = checked?;
    let (st, fixes) = built.and_then(Result::ok).ok_or_else(ExportError::cancelled)?;
    Ok((checked, st, fixes))
}

/// One job's inputs.
struct Job<'a> {
    ff: &'a FightFile,
    /// The recording the sound is made from.
    rec: &'a Arc<Recording>,
    /// The recording the picture is drawn from: `rec` itself, or the same fight recorded at the video's frame rate.
    pic_rec: &'a Arc<Recording>,
    out: Making<'a>,
}

impl Job<'_> {
    /// Everything between the temporary folder and the move, written into `tmp`.
    ///
    /// Whatever a check would fail is fixed first where it can be ([`crate::fix`]): the sound (the fighters above
    /// the music, the loudness, the loop point), and on the frames the checks drew the loop point. Every frame is
    /// given to ffmpeg through a [`FlashGuard`] ([`Making::file`]), so the flash rule holds without a check of its own
    /// (none has run since 2026-12-18, nor a focus check: there is no lens blur since 1.30.0).
    fn make(&self, tmp: &mut TempFolder, stop: &dyn Fn() -> Result<(), ExportError>) -> Result<(), ExportError> {
        let (ff, rec, on) = (self.ff, self.rec, self.out.on);
        on(JobEvent::Stage(stage::SOUNDTRACK));
        let mut pic = build_picture(Arc::clone(self.pic_rec), ff)?;
        stop()?;
        // a clip has no checks: its soundtrack is made here; a whole video's is made (and fixed) beside the
        // frames the checks draw
        let mut st = if self.out.whole {
            None
        } else {
            Some(build_soundtrack(rec, ff)?)
        };
        stop()?;

        // the frames the checks drew: the video takes them instead of drawing them again; `fixed` holds the ones
        // a fix changed, which the video always takes
        let mut kept = Kept::new();
        let mut fixed = BTreeMap::new();
        if self.out.whole {
            on(JobEvent::Stage(stage::CHECKS));
            let plan = BandPlan::of(ff)?;
            let build = || build_soundtrack(rec, ff);
            let (checked, sound_made, mut fixes) =
                sound_beside(&build, &pic.ctx().show, &plan, self.out.cancel, |sound| {
                    self.check(&pic, sound)
                })?;
            let st = st.insert(sound_made);
            let mut results = checked.results;
            kept = checked.kept;
            if checked.count_in_outside && results.iter().any(|r| r.name == "safezone" && !r.pass) {
                // a count of the count-in reaching out of the safe zone is kept inside; the checks are run again
                // on the frames as they are now drawn (only when a count was outside: for anything else it
                // would change nothing)
                pic.keep_counts_inside();
                fixes.push(Fixed {
                    name: "safezone",
                    note: "The count-in was kept inside the safe zone automatically before the render.".into(),
                });
                drop(kept);
                let again = self.check(&pic, &|| sound_checks(st, &pic.ctx().show, &plan, self.out.cancel))?;
                (results, kept) = (again.results, again.kept);
            }
            let fps = pic.ctx().show.grid.fps as usize;
            let (frame_fixes, changed) = fix_frames(&mut results, &mut kept, pic.nf(), fps);
            fixes.extend(frame_fixes);
            fixed = changed;
            let mut results = with_notes(results, &fixes);
            // no check stops the render: one its fix could not put right is only noted
            never_stop(&mut results);
            report(results, on)?;
            stop()?;
        }

        let st = st.ok_or_else(ExportError::cancelled)?;
        self.out.file(tmp, st, &|f| draw(&pic, f), kept, &fixed, stop)?;
        self.out.save(tmp, ff, stop, &|| {
            let f = pic.card().cover_frame();
            draw(&pic, f).map_err(|why| frame_error(f, pic.ctx().show.grid.fps, &why))
        })
    }

    /// Every check before the render on the picture `pic` and the soundtrack `sound` checks, and the frames they drew.
    fn check(&self, pic: &Picture, sound: &SoundChecks<'_>) -> Result<Checked, ExportError> {
        pre_render_keeping(pic, sound, &pic.ctx().show, self.out.workers, self.out.cancel)
            .ok_or_else(ExportError::cancelled)
    }
}

/// How a job of either game makes its file and the files beside it once its sound and its picture are ready: the
/// same stages, encoder, tries and checks of the finished file, and the same files saved.
pub(crate) struct Making<'a> {
    pub(crate) ffmpeg: &'a Ffmpeg,
    /// The threads that draw frames (at least one).
    pub(crate) workers: usize,
    /// The frames made: the whole video's, or a clip's.
    pub(crate) frames: Range<usize>,
    /// Whether it is the whole video (with the checks before the render and the files beside the video).
    pub(crate) whole: bool,
    pub(crate) speed: EncodeSpeed,
    /// Frames a second.
    pub(crate) fps: u32,
    /// The video's name: its folder's, its mp4's and its fight file's.
    pub(crate) name: &'a str,
    pub(crate) on: &'a (dyn Fn(JobEvent) + Sync),
    pub(crate) cancel: &'a AtomicBool,
}

impl<'a> Making<'a> {
    /// What the job asked for by `opts` makes of `frames`, as the video `name`.
    pub(crate) fn new(
        ffmpeg: &'a Ffmpeg,
        opts: &JobOpts,
        frames: &Range<usize>,
        name: &'a str,
        on: &'a (dyn Fn(JobEvent) + Sync),
        cancel: &'a AtomicBool,
    ) -> Making<'a> {
        Making {
            ffmpeg,
            workers: opts.workers.max(1),
            frames: frames.clone(),
            whole: opts.frames.is_none(),
            speed: opts.speed,
            fps: opts.fps,
            name,
            on,
            cancel,
        }
    }

    /// The video's file in `tmp` (as `<name>.mp4.part`): the soundtrack `st` written there as `audio.wav`, and every
    /// frame (`fixed`'s where a fix changed it, else `kept`'s where the checks drew it, else `draw_frame(f)`) given
    /// to ffmpeg through a [`FlashGuard`]; then the finished file is checked and the results sent. When the finished
    /// file fails one of its own checks, or ffmpeg stops, the video is made once more (its flashes held one under
    /// the rule, for room to spare) before the render gives up.
    pub(crate) fn file(
        &self,
        tmp: &mut TempFolder,
        st: Soundtrack,
        draw_frame: &(dyn Fn(usize) -> Result<Rgb8, String> + Sync),
        kept: Kept,
        fixed: &BTreeMap<usize, Rgb8>,
        stop: &dyn Fn() -> Result<(), ExportError>,
    ) -> Result<(), ExportError> {
        let on = self.on;
        let wav = tmp.write("audio.wav", &wav16_bytes(&st.master))?;
        drop(st);
        let (part, _) = self.part_and_mp4();
        let part_path = tmp.file(&part);
        let kept = Mutex::new(kept);
        let mut first_try: Option<CheckResult> = None;
        for attempt in 0..2 {
            let last = attempt == 1;
            // the second time the flashes are held one under the rule, in case the encode tipped one over
            let limit = if last { LIMIT - 1 } else { LIMIT };
            // the note on the second try's results when the first try failed a check of the finished file
            let again = |results: Vec<CheckResult>| match &first_try {
                Some(failed) => with_notes(
                    results,
                    &[Fixed {
                        name: failed.name,
                        note: format!(
                            "The first encode did not pass this check ({}), so the video was made again \
                             automatically.",
                            failed.summary.trim_end_matches('.')
                        ),
                    }],
                ),
                None => results,
            };
            match self.encode_and_verify(draw_frame, &kept, fixed, &wav, &part_path, limit, stop) {
                Ok(results) => {
                    report(again(results), on)?;
                    break;
                }
                Err(Retry::Check(failed, _)) if !last => {
                    first_try = Some(failed);
                    stop()?;
                }
                Err(Retry::Encode(_)) if !last => stop()?,
                // the second try still fails a check of the finished file: it is only noted, and the video is
                // kept (no check stops the render)
                Err(Retry::Check(_, results)) => {
                    let mut results = again(results);
                    never_stop(&mut results);
                    report(results, on)?;
                    break;
                }
                Err(Retry::Encode(e)) => {
                    return Err(match &first_try {
                        None => e.with_clause("it stopped the same way when the video was made a second time"),
                        Some(failed) => e.with_clause(&format!(
                            "this was the second try: the first encode did not pass the check of the finished \
                             video ({})",
                            failed.summary.trim_end_matches('.')
                        )),
                    });
                }
                Err(Retry::Stop(e)) => return Err(e),
            }
        }
        stop()
    }

    /// The last stage: the finished file under its name, `audio.wav` removed, the encoding note for a video not
    /// made with the series' own setting; for a whole video also `draw_cover()` at the video's size as `cover.png`,
    /// the caption, and the fight file `ff` last (a folder with it is a finished video).
    pub(crate) fn save(
        &self,
        tmp: &mut TempFolder,
        ff: &FightFile,
        stop: &dyn Fn() -> Result<(), ExportError>,
        draw_cover: &dyn Fn() -> Result<Rgb8, ExportError>,
    ) -> Result<(), ExportError> {
        let name = self.name;
        (self.on)(JobEvent::Stage(stage::SAVE));
        let (part, mp4) = self.part_and_mp4();
        tmp.rename(&part, &mp4)?;
        tmp.remove("audio.wav")?;
        if let Some(note) = self.speed.note() {
            tmp.write(ENCODING_NOTE, note.as_bytes())?;
        }
        if self.whole {
            let cover = draw_cover()?;
            tmp.write("cover.png", &png_bytes(&upscale3(&cover)))?;
            tmp.write("caption.txt", caption_text(ff).as_bytes())?;
            // the fight file last: a folder with it is a finished video
            tmp.write(&format!("{name}.toml"), ff.to_toml().as_bytes())?;
        }
        stop()
    }

    /// The video's file in the temporary folder while it is made (`<name>.mp4.part`) and once it is saved
    /// (`<name>.mp4`). `output.rs`'s `temp_folder_files` lists the first, and its test reads the line below.
    fn part_and_mp4(&self) -> (String, String) {
        let name = self.name;
        let (part, mp4) = (format!("{name}.mp4.part"), format!("{name}.mp4"));
        (part, mp4)
    }

    /// Draws (or takes) every frame, gives it through a [`FlashGuard`] of `limit` to ffmpeg, finishes the file and
    /// checks it. The results of the finished file's checks when they all pass; [`Retry::Check`] when one fails
    /// and [`Retry::Encode`] when ffmpeg stopped, so the video can be made once more.
    #[allow(clippy::too_many_arguments)]
    fn encode_and_verify(
        &self,
        draw_frame: &(dyn Fn(usize) -> Result<Rgb8, String> + Sync),
        kept: &Mutex<Kept>,
        fixed: &BTreeMap<usize, Rgb8>,
        wav: &std::path::Path,
        part_path: &std::path::Path,
        limit: usize,
        stop: &dyn Fn() -> Result<(), ExportError>,
    ) -> Result<Vec<CheckResult>, Retry> {
        let on = self.on;
        let total = self.frames.len();
        let fps = self.fps;
        on(JobEvent::Stage(stage::FRAMES));
        let mut enc = Encoder::start(self.ffmpeg, wav, part_path, total, self.speed, fps).map_err(Retry::Stop)?;
        let t0 = Instant::now();
        let first = self.frames.start;
        let take_or_draw = |f: usize| {
            let held = kept.lock().unwrap_or_else(|e| e.into_inner()).remove(&f);
            match (fixed.get(&f), held) {
                // a frame a fix changed still gets the drawing-fault check of the frame it was made from
                (Some(img), Some((_, report))) => accept(img.clone(), report),
                (Some(img), None) => Ok(img.clone()),
                (None, Some((img, report))) => accept(img, report),
                (None, None) => draw_frame(f),
            }
        };
        let mut guard = FlashGuard::new_at(limit, fps as usize);
        let drawn = draw_in_order_at(
            self.frames.clone(),
            self.workers,
            &take_or_draw,
            &mut |f, img| {
                enc.push(&guard.pass(img))?;
                on(JobEvent::Progress {
                    done: f - first + 1,
                    total,
                    seconds: t0.elapsed().as_secs_f64(),
                });
                Ok(())
            },
            self.cancel,
            fps,
        );
        if let Err(e) = drawn {
            enc.abort();
            return Err(match e {
                e @ ExportError::Encode(_) => Retry::Encode(e),
                e => Retry::Stop(e),
            });
        }
        stop().map_err(Retry::Stop)?;
        on(JobEvent::Stage(stage::ENCODE));
        match enc.finish(self.cancel) {
            Ok(()) => {}
            Err(e @ ExportError::Encode(_)) => return Err(Retry::Encode(e)),
            Err(e) => return Err(Retry::Stop(e)),
        }
        stop().map_err(Retry::Stop)?;

        on(JobEvent::Stage(stage::VERIFY));
        let results = verify_until(self.ffmpeg, part_path, total, fps, self.whole, self.cancel)
            .ok_or_else(|| Retry::Stop(ExportError::cancelled()))?;
        match results.iter().find(|r| !r.pass) {
            Some(failed) => Err(Retry::Check(failed.clone(), results)),
            None => Ok(results),
        }
    }
}

/// Why making the file did not succeed: stop with this error, or make it once more.
enum Retry {
    /// Stop: cancelled, or a fault that another try would not change.
    Stop(ExportError),
    /// Make it again: a check of the finished file failed (the first that did, and every result of the stage).
    Check(CheckResult, Vec<CheckResult>),
    /// Make it again: ffmpeg stopped (its words).
    Encode(ExportError),
}

/// Sends every result, then fails with the first that did not pass.
pub(crate) fn report(results: Vec<CheckResult>, on: &(dyn Fn(JobEvent) + Sync)) -> Result<(), ExportError> {
    let failed = results.iter().find(|r| !r.pass).cloned();
    for r in results {
        on(JobEvent::Check(r));
    }
    match failed {
        Some(r) => Err(ExportError::Check(r)),
        None => Ok(()),
    }
}

/// Frame `f` as the video shows it, or why it cannot be: a frame with a hull the drawing code refused is not
/// the kit's frame and is never written.
fn draw(pic: &Picture, f: usize) -> Result<Rgb8, String> {
    let (img, _, report) = pic.frame_reported(f);
    accept(img, report)
}

/// A drawn frame as the video takes it, or why it cannot be (see [`draw`]).
fn accept(img: Rgb8, report: FrameReport) -> Result<Rgb8, String> {
    if report.hull_errors != 0 {
        return Err(format!(
            "{} of its shapes could not be drawn the way the reference does",
            report.hull_errors
        ));
    }
    Ok(img)
}

/// The fight of `ff` (with `seed`) fought again with its frames recorded `fps` times a second. The fight steps
/// at 120 a second whatever the frame rate, so it is the same fight as `rec`: the same winner at the same moment
/// (checked, in case).
fn refight(ff: &FightFile, rec: &Recording, seed: u64, fps: u32) -> Result<Recording, ExportError> {
    let not = |why: String| {
        ExportError::Content(format!(
            "The fight could not be recorded at {fps} frames a second ({why}), so nothing was made."
        ))
    };
    let mut setup = bf_sim::setup_from(ff, bf_content::roster(), seed).map_err(|e| not(e.to_string()))?;
    setup.rules.fps = fps;
    let again = bf_sim::run(&setup, true).map_err(|e| not(e.to_string()))?;
    if (again.winner, again.t_ko, again.events.len()) != (rec.winner, rec.t_ko, rec.events.len()) {
        return Err(not("it did not come out the same as the fight recorded at 30".into()));
    }
    Ok(again)
}

/// The sentence for frame `f` that could not be drawn.
pub(crate) fn frame_error(f: usize, fps: u32, why: &str) -> ExportError {
    ExportError::Frame(format!(
        "Frame {f} (at {:.2} s) could not be drawn ({}), so nothing was saved; this is a fault in the app, not in \
         your fight.",
        f as f64 / f64::from(fps),
        why.replace(['\n', '\r'], " ").trim().trim_end_matches('.')
    ))
}

/// What the drawing threads and the writer share.
struct Line {
    /// The next frame to start.
    next: usize,
    /// The next frame to give to the writer.
    written: usize,
    /// Drawn frames not yet written.
    ready: BTreeMap<usize, Result<Rgb8, String>>,
    /// The writer has stopped: draw nothing more.
    stop: bool,
}

fn lock(m: &Mutex<Line>) -> MutexGuard<'_, Line> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Tells the drawing threads to stop when dropped, however the writer leaves (a return or a panic).
struct StopOnDrop<'a> {
    line: &'a Mutex<Line>,
    moved: &'a Condvar,
}

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        lock(self.line).stop = true;
        self.moved.notify_all();
    }
}

/// Draws `frames` on `workers` threads, at most `2 x workers` frames ahead of the writer, and gives each to `sink`
/// in order, on the calling thread. A frame `draw` refuses (or panics on) stops it with that frame named;
/// `cancel` is looked at before each frame and every 50 ms while one is awaited. A panic in `sink` stops the
/// drawing threads and goes on up.
#[cfg(test)]
pub(crate) fn draw_in_order(
    frames: Range<usize>,
    workers: usize,
    draw: &(dyn Fn(usize) -> Result<Rgb8, String> + Sync),
    sink: &mut dyn FnMut(usize, Rgb8) -> Result<(), ExportError>,
    cancel: &AtomicBool,
) -> Result<(), ExportError> {
    draw_in_order_at(frames, workers, draw, sink, cancel, FPS)
}

/// [`draw_in_order`] for a video of `fps` frames a second (which only the sentence for a frame that could not be
/// drawn reads, for its time).
pub(crate) fn draw_in_order_at(
    frames: Range<usize>,
    workers: usize,
    draw: &(dyn Fn(usize) -> Result<Rgb8, String> + Sync),
    sink: &mut dyn FnMut(usize, Rgb8) -> Result<(), ExportError>,
    cancel: &AtomicBool,
    fps: u32,
) -> Result<(), ExportError> {
    let workers = workers.max(1);
    let window = 2 * workers;
    let line = Mutex::new(Line {
        next: frames.start,
        written: frames.start,
        ready: BTreeMap::new(),
        stop: false,
    });
    let moved = Condvar::new();
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let f = {
                        let mut l = lock(&line);
                        loop {
                            if l.stop || l.next >= frames.end {
                                return;
                            }
                            if l.next < l.written + window {
                                break;
                            }
                            l = moved.wait(l).unwrap_or_else(|e| e.into_inner());
                        }
                        l.next += 1;
                        l.next - 1
                    };
                    let img = catch_unwind(AssertUnwindSafe(|| draw(f))).unwrap_or_else(|p| Err(panic_text(p)));
                    lock(&line).ready.insert(f, img);
                    moved.notify_all();
                }
            });
        }
        let _stop = StopOnDrop {
            line: &line,
            moved: &moved,
        };
        for f in frames.clone() {
            let img = {
                let mut l = lock(&line);
                loop {
                    if cancel.load(Ordering::SeqCst) {
                        return Err(ExportError::cancelled());
                    }
                    if let Some(img) = l.ready.remove(&f) {
                        l.written = f + 1;
                        break img;
                    }
                    l = moved
                        .wait_timeout(l, Duration::from_millis(50))
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
            };
            moved.notify_all();
            sink(f, img.map_err(|why| frame_error(f, fps, &why))?)?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;

    use bf_picture::ui::DrawLog;

    use super::*;
    use crate::checks::check_frames;
    use crate::fix::fix_sound;

    fn tiny(f: usize) -> Rgb8 {
        Rgb8::from_vec(1, 1, 3, vec![(f % 256) as u8, (f / 256) as u8, 0])
    }

    /// The FLUTE's fight with the TROMBONE under the Composed arrangement: its show and its band plan.
    fn a_fight() -> (Show, BandPlan) {
        let rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let mut ff = FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        ff.music.arrangement = bf_content::themes::COMPOSED.into();
        (Show::new(&rec, &ff).unwrap(), BandPlan::of(&ff).unwrap())
    }

    /// `seconds` of a soundtrack for `plan`, tones in place of its parts: the first fighter well over the band and the
    /// second at the level `second`, well over it at 0.2 and 20 dB under it at 0.01.
    fn tones(plan: &BandPlan, seconds: usize, second: f64) -> Soundtrack {
        let tone = |hz: f64, level: f64| -> Vec<[f64; 2]> {
            let at = |i: usize| level * bf_core::dmath::sin(std::f64::consts::TAU * hz * i as f64 / 48_000.0);
            (0..seconds * 48_000).map(|i| [at(i); 2]).collect()
        };
        let parts = [
            (plan.sounds[0].0.as_str(), tone(1000.0, 0.2)),
            (plan.sounds[1].0.as_str(), tone(400.0, second)),
            (plan.bed()[0], tone(500.0, 0.1)),
        ];
        let master = (0..seconds * 48_000)
            .map(|i| [parts.iter().map(|(_, stem)| stem[i][0]).sum::<f64>(); 2])
            .collect();
        Soundtrack {
            master,
            stems: parts.into_iter().map(|(bus, stem)| (bus.to_string(), stem)).collect(),
        }
    }

    /// [`sound_beside`] for a whole video of [`a_fight`] whose soundtrack `build` makes, beside a stand-in for its 400
    /// check frames: each takes 10 ms on one of two threads and is counted in `drawn` as it is started. Gives the
    /// soundtrack and its fixes.
    fn sound_beside_frames(
        (show, plan): &(Show, BandPlan),
        build: &(dyn Fn() -> Result<Soundtrack, ContentError> + Sync),
        drawn: &AtomicUsize,
        cancel: &AtomicBool,
    ) -> SoundMade {
        let draw = |f: usize| {
            drawn.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(10));
            (tiny(f), DrawLog::new())
        };
        sound_beside(build, show, plan, cancel, |sound| {
            check_frames(&draw, 1830, FPS, 2, cancel, sound)
                .map(|_| ())
                .ok_or_else(ExportError::cancelled)
        })
        .map(|((), st, fixes)| (st, fixes))
    }

    /// How long `work` goes on once it is cancelled, `after` its start: the shortest of three tries, since a busy
    /// machine can hold one of them up.
    fn goes_on(after: Duration, work: &dyn Fn(&AtomicBool)) -> Duration {
        let once = |_| {
            let cancel = AtomicBool::new(false);
            std::thread::scope(|s| {
                let at = s.spawn(|| {
                    std::thread::sleep(after);
                    cancel.store(true, Ordering::SeqCst);
                    Instant::now()
                });
                work(&cancel);
                let ended = Instant::now();
                ended.saturating_duration_since(at.join().unwrap())
            })
        };
        (0..3).map(once).min().expect("three tries")
    }

    #[test]
    fn a_soundtrack_that_cannot_be_made_stops_the_check_frames() {
        // its build fails, or panics, once the frames beside it are being drawn: the soundtrack's own error is told
        // (its own panic goes on up), and at once: most of the 400 frames are never drawn
        for panics in [false, true] {
            let (drawn, cancel) = (AtomicUsize::new(0), AtomicBool::new(false));
            let build = || -> Result<Soundtrack, ContentError> {
                let t0 = Instant::now();
                while drawn.load(Ordering::SeqCst) < 4 && t0.elapsed() < Duration::from_secs(10) {
                    std::thread::sleep(Duration::from_millis(1));
                }
                assert!(!panics, "the tuba fell over");
                Err(ContentError::Sound("the tuba has no breath left".into()))
            };
            let fight = a_fight();
            let told = catch_unwind(AssertUnwindSafe(|| {
                sound_beside_frames(&fight, &build, &drawn, &cancel)
            }));
            let text = match told {
                Ok(told) => told.unwrap_err().to_string(),
                Err(panic) => panic_text(panic),
            };
            let want = if panics {
                "the tuba fell over"
            } else {
                "the tuba has no breath left"
            };
            assert!(text.contains(want), "{text}");
            let drawn = drawn.into_inner();
            assert!((4..200).contains(&drawn), "{want}: {drawn} frames drawn");
        }
    }

    /// A drawer that takes a while, longer for some frames, and counts how many frames are out at once.
    fn slow(out: &AtomicUsize, most: &AtomicUsize, f: usize) -> Result<Rgb8, String> {
        let now = out.fetch_add(1, Ordering::SeqCst) + 1;
        most.fetch_max(now, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(((f * 7919) % 13) as u64));
        out.fetch_sub(1, Ordering::SeqCst);
        Ok(tiny(f))
    }

    #[test]
    fn a_cancel_stops_the_sounds_fixes() {
        // 20 s of sound whose fixes take a while: band checks, a lift and the loudness. When nobody cancels, the job
        // gives it fixed, with what was fixed. Cancelled while it is built (a build runs to its end), or once a tenth
        // of the fixes' time has gone, it says that it was cancelled before another third of that time has gone. A
        // build that fails tells its own error, cancelled or not
        let fight = a_fight();
        let (show, plan) = &fight;
        let st = tones(plan, 20, 0.01);
        let mut fixed = st.clone();
        let t0 = Instant::now();
        let fixes = fix_sound(&mut fixed, show, plan);
        let whole = t0.elapsed();
        assert!(
            ["band", "loudness"]
                .iter()
                .all(|name| fixes.iter().any(|f| f.name == *name)),
            "{fixes:?}"
        );

        let made = |build: &(dyn Fn() -> Result<Soundtrack, ContentError> + Sync), cancel: &AtomicBool| {
            sound_beside_frames(&fight, build, &AtomicUsize::new(0), cancel)
        };
        let told = made(&|| Ok(st.clone()), &AtomicBool::new(false));
        assert!(told == Ok((fixed, fixes)), "not cancelled, it is not the fixed sound");
        let until = |cancel: &AtomicBool| {
            while !cancel.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        for (while_built, after) in [(true, Duration::from_millis(20)), (false, whole / 10)] {
            let went_on = goes_on(after, &|cancel| {
                let ready = st.clone();
                let build = || {
                    if while_built {
                        until(cancel);
                    }
                    Ok(ready.clone())
                };
                let told = made(&build, cancel).map(|_| "a soundtrack");
                assert!(matches!(told, Err(ExportError::Cancelled(_))), "{told:?}");
            });
            assert!(
                went_on < whole / 3,
                "cancelled {after:.2?} in (while it is built: {while_built}), it went on for {went_on:.2?}; all the \
                 fixes take {whole:.2?}"
            );
        }
        goes_on(Duration::from_millis(20), &|cancel| {
            let build = || {
                until(cancel);
                Err(ContentError::Sound("the tuba has no breath left".into()))
            };
            let told = made(&build, cancel).map(|_| "a soundtrack");
            assert!(matches!(told, Err(ExportError::Content(_))), "{told:?}");
        });
    }

    #[test]
    fn a_cancel_stops_the_band_check() {
        // 44 s of sound with nothing to fix. The band check is most of its sound checks: cancelled a fifth of the way
        // through them, they are given up before another quarter of their time has gone
        let (show, plan) = a_fight();
        let st = tones(&plan, 44, 0.2);
        let checks = |cancel: &AtomicBool| sound_checks(&st, &show, &plan, cancel);
        let t0 = Instant::now();
        let results = checks(&AtomicBool::new(false)).expect("not cancelled");
        let whole = t0.elapsed();
        assert!(results[1].name == "band" && results[1].pass, "{results:?}");
        let went_on = goes_on(whole / 5, &|cancel| {
            assert!(checks(cancel).is_none(), "not cancelled in {whole:.2?}");
        });
        assert!(went_on < whole / 4, "it went on for {went_on:.2?} of {whole:.2?}");
    }

    #[test]
    fn frames_come_out_in_order_whatever_the_workers() {
        for workers in [1, 3, 8] {
            let (out, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let mut got = Vec::new();
            draw_in_order(
                5..125,
                workers,
                &|f| slow(&out, &most, f),
                &mut |f, img| {
                    assert_eq!(img, tiny(f));
                    got.push(f);
                    Ok(())
                },
                &AtomicBool::new(false),
            )
            .unwrap();
            assert_eq!(got, (5..125).collect::<Vec<_>>());
            assert!(most.load(Ordering::SeqCst) <= workers);
        }
    }

    #[test]
    fn the_drawers_never_run_far_ahead() {
        // a writer that is slow: the frames waiting for it stay within the window
        let started = AtomicUsize::new(0);
        let mut ahead = 0;
        draw_in_order(
            0..60,
            4,
            &|f| {
                started.fetch_max(f + 1, Ordering::SeqCst);
                Ok(tiny(f))
            },
            &mut |f, _| {
                std::thread::sleep(Duration::from_millis(2));
                ahead = ahead.max(started.load(Ordering::SeqCst) - f);
                Ok(())
            },
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(ahead <= 2 * 4 + 1, "{ahead} frames ahead");
    }

    #[test]
    fn a_broken_frame_is_named() {
        let err = draw_in_order(
            0..40,
            4,
            &|f| {
                if f == 17 {
                    panic!("a look fell over");
                }
                if f == 30 {
                    return Err("2 of its shapes could not be drawn".into());
                }
                Ok(tiny(f))
            },
            &mut |_, _| Ok(()),
            &AtomicBool::new(false),
        )
        .unwrap_err();
        let text = err.to_string();
        assert!(matches!(err, ExportError::Frame(_)));
        assert!(
            text.contains("Frame 17 (at 0.57 s)") && text.contains("a look fell over"),
            "{text}"
        );
    }

    #[test]
    fn cancel_stops_between_frames() {
        let cancel = AtomicBool::new(false);
        let mut seen = 0;
        let err = draw_in_order(
            0..1000,
            2,
            &|f| {
                std::thread::sleep(Duration::from_millis(5));
                Ok(tiny(f))
            },
            &mut |f, _| {
                seen = f + 1;
                if f == 9 {
                    cancel.store(true, Ordering::SeqCst);
                }
                Ok(())
            },
            &cancel,
        )
        .unwrap_err();
        assert!(matches!(err, ExportError::Cancelled(_)));
        assert_eq!(seen, 10);
    }

    #[test]
    fn a_failing_writer_stops_the_drawers() {
        let drawn = AtomicUsize::new(0);
        let err = draw_in_order(
            0..1000,
            4,
            &|f| {
                drawn.fetch_add(1, Ordering::SeqCst);
                Ok(tiny(f))
            },
            &mut |f, _| {
                if f == 3 {
                    Err(ExportError::Encode("ffmpeg stopped.".into()))
                } else {
                    Ok(())
                }
            },
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert!(matches!(err, ExportError::Encode(_)));
        assert!(drawn.load(Ordering::SeqCst) <= 4 + 2 * 4 + 4);
    }

    #[test]
    fn a_panicking_writer_returns() {
        // a progress consumer that panics (a closed pipe, a dropped receiver) must not leave the drawers waiting
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let got = catch_unwind(AssertUnwindSafe(|| {
                draw_in_order(
                    0..1000,
                    4,
                    &|f| Ok(tiny(f)),
                    &mut |f, _| {
                        if f == 5 {
                            panic!("the receiver is gone");
                        }
                        Ok(())
                    },
                    &AtomicBool::new(false),
                )
            }));
            let _ = tx.send(got.is_err());
        });
        let panicked = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("draw_in_order returned instead of hanging");
        assert!(panicked, "the writer's panic goes on up");
    }
}
