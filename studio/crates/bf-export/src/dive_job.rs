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
//! `caption.txt` ([`caption_text`]) and the fight file; a clip's holds only its mp4. `audio.wav` is written into
//! the temporary folder for the encoder and removed before the save. The frames the checks drew are kept and given
//! to the encoder in their turn (a frame is a pure function of its number, so the file is the same).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use bf_content::{ContentError, build_dive_picture, build_dive_soundtrack, dive_levels};
use bf_core::fightfile::{FightFile, Game};
use bf_picture::Rgb8;
use bf_picture::dive::DivePicture;
use bf_picture::ring::upscale3;
use bf_picture::ui::DrawLog;
use bf_sound::master::Soundtrack;
use bf_sound::wav::wav16_bytes;
use bf_stagedive::record::Match;

use crate::ExportError;
use crate::checks::dive::{dive_band_levels, dive_loudness, ko_in_window, over_band_aims, pushes_on_grid};
use crate::checks::flash::LIMIT;
use crate::checks::loopcheck::{HEAD_S, TAIL_S, loop_picture_at};
use crate::checks::{CheckResult, as_wav16, loop_audio, never_stop, panic_text, safezone};
use crate::encode::{ENCODING_NOTE, Encoder, Ffmpeg, find_ffmpeg};
use crate::fix::{Fixed, FlashGuard, join_loop_audio, with_notes};
use crate::job::{FRAME_RATES, JobEvent, JobOpts, draw_in_order_at, frame_error, report, stage};
use crate::output::{
    TempFolder, caption_text, clip_folder_name, folder_name, folder_stem, png_bytes, prepare_root, taken,
};
use crate::probe::verify_until;

/// Renders the Stage Dive `ff` from its recorded match `m` (played from the file's seed, with a K.O.) into a new
/// folder under `opts.out_root` and gives that folder, with the ffmpeg [`find_ffmpeg`] finds. The folder is named
/// as a boxing video's is, from the file's `fighters` pair ([`folder_name`], [`clip_folder_name`]).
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
    if cancel.load(Ordering::SeqCst) {
        return Err(ExportError::cancelled());
    }
    let ffmpeg = find_ffmpeg()?;
    let stop = || {
        if cancel.load(Ordering::SeqCst) {
            Err(ExportError::cancelled())
        } else {
            Ok(())
        }
    };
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
    if !FRAME_RATES.contains(&opts.fps) {
        return Err(ExportError::Content(format!(
            "A video is made at 30 or 60 frames a second, not {}, so nothing was made.",
            opts.fps
        )));
    }
    let nf = (bf_stagedive::time::VIDEO * f64::from(opts.fps)).round() as usize;
    let frames = match &opts.frames {
        None => 0..nf,
        Some(r) if r.start < r.end && r.end <= nf => r.clone(),
        Some(r) => {
            return Err(ExportError::Clip(format!(
                "The frames {} to {} are not a stretch of the video's {nf} frames (0 to {}), so nothing was made; \
                 ask for frames inside it.",
                r.start,
                r.end,
                nf - 1
            )));
        }
    };
    let pair = |k: usize| ff.fighters.get(k).map_or("", String::as_str);
    let names = [pair(0), pair(1)];
    let seed = m.seed;
    let whole = opts.frames.is_none();
    let root = std::path::absolute(&opts.out_root).unwrap_or_else(|_| opts.out_root.clone());
    prepare_root(&root)?;
    let stem = folder_stem(names);
    let (target, first) = if whole {
        (folder_name(names, seed, &root), root.join(&stem))
    } else {
        (
            clip_folder_name(names, seed, &frames, &root),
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
        .map_or_else(|| stem.clone(), |n| n.to_string_lossy().into_owned());
    stop()?;
    let mut tmp = TempFolder::create(&root, &name)?;
    let mut saved = ff.clone();
    saved.seed = Some(seed);
    let job = DiveJob {
        ff: &saved,
        m: &m,
        fps: opts.fps,
        workers: opts.workers.max(1),
        frames,
        whole,
        ffmpeg: &ffmpeg,
        opts,
        name: &name,
        on,
        cancel,
    };
    match job.make(&mut tmp, &stop).and_then(|()| tmp.move_to(&target)) {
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

/// Every check a Stage Dive video gets before its render ([`run_dive_job`]'s [`stage::CHECKS`]), on the soundtrack
/// and the 30 fps frames the render would make of the recorded match `m` under `ff`: `safezone`, `levels`,
/// `loudness`, `pushes_on_grid`, `ko_in_window`, `loop_picture`, `loop_audio`, each as measured on the sound and
/// picture as built (before the render's fix of the loop point, and not noted through [`never_stop`]), for
/// `ballfight check`.
///
/// # Errors
/// The soundtrack or the picture cannot be built, a frame cannot be drawn, or `cancel` was set.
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
    fps: u32,
    workers: usize,
    frames: Range<usize>,
    whole: bool,
    ffmpeg: &'a Ffmpeg,
    opts: &'a JobOpts,
    name: &'a str,
    on: &'a (dyn Fn(JobEvent) + Sync),
    cancel: &'a AtomicBool,
}

/// The frames the checks drew, by number, kept for the encoder.
type KeptFrames = BTreeMap<usize, Rgb8>;

/// A frame the checks drew with its draw log, or why it could not be drawn.
type Drawn = Result<(Rgb8, DrawLog), String>;

/// Why an encode did not give a passing file: stop, or make it once more.
enum Again {
    /// Stop: cancelled, or a fault another try would not change.
    Stop(ExportError),
    /// A check of the finished file failed (the first that did, and every result).
    Check(CheckResult, Vec<CheckResult>),
    /// ffmpeg stopped (its words).
    Encode(ExportError),
}

impl DiveJob<'_> {
    /// Everything between the temporary folder and the move, written into `tmp`.
    fn make(&self, tmp: &mut TempFolder, stop: &dyn Fn() -> Result<(), ExportError>) -> Result<(), ExportError> {
        let (ff, on, name) = (self.ff, self.on, self.name);
        on(JobEvent::Stage(stage::SOUNDTRACK));
        let mut st = build_dive_soundtrack(self.m, ff)?;
        // the end of the sound brought to the level of its start, so the loop does not step (a whole video only)
        let loop_fix = if self.whole {
            join_loop_audio(&mut st.master).map(|note| Fixed {
                name: "loop_audio",
                note,
            })
        } else {
            None
        };
        stop()?;
        let pic = build_dive_picture(Arc::clone(self.m), ff, self.fps)?;
        stop()?;

        let mut kept = KeptFrames::new();
        if self.whole {
            on(JobEvent::Stage(stage::CHECKS));
            let (results, frames) = dive_checks(ff, self.m, &pic, self.fps, &st, self.workers, self.cancel)?;
            kept = frames;
            let mut results = with_notes(results, loop_fix.as_slice());
            never_stop(&mut results);
            report(results, on)?;
            stop()?;
        }

        let wav = tmp.write("audio.wav", &wav16_bytes(&st.master))?;
        drop(st);
        let (part, mp4) = (format!("{name}.mp4.part"), format!("{name}.mp4"));
        let part_path = tmp.file(&part);
        let kept = Mutex::new(kept);
        let mut first_try: Option<CheckResult> = None;
        for attempt in 0..2 {
            let last = attempt == 1;
            let limit = if last { LIMIT - 1 } else { LIMIT };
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
            match self.encode_and_verify(&pic, &kept, &wav, &part_path, limit, stop) {
                Ok(results) => {
                    report(again(results), on)?;
                    break;
                }
                Err(Again::Check(failed, _)) if !last => {
                    first_try = Some(failed);
                    stop()?;
                }
                Err(Again::Encode(_)) if !last => stop()?,
                Err(Again::Check(_, results)) => {
                    let mut results = again(results);
                    never_stop(&mut results);
                    report(results, on)?;
                    break;
                }
                Err(Again::Encode(e)) => {
                    return Err(e.with_clause("it stopped the same way when the video was made a second time"));
                }
                Err(Again::Stop(e)) => return Err(e),
            }
        }
        stop()?;

        on(JobEvent::Stage(stage::SAVE));
        tmp.rename(&part, &mp4)?;
        tmp.remove("audio.wav")?;
        if let Some(note) = self.opts.speed.note() {
            tmp.write(ENCODING_NOTE, note.as_bytes())?;
        }
        if self.whole {
            tmp.write("cover.png", &png_bytes(&upscale3(&pic.cover_frame())))?;
            tmp.write("caption.txt", caption_text(ff).as_bytes())?;
            // the fight file last: a folder with it is a finished video
            tmp.write(&format!("{name}.toml"), ff.to_toml().as_bytes())?;
        }
        stop()
    }

    /// Draws (or takes) every frame, gives it through a [`FlashGuard`] of `limit` to ffmpeg, finishes the file and
    /// checks it.
    fn encode_and_verify(
        &self,
        pic: &DivePicture,
        kept: &Mutex<KeptFrames>,
        wav: &Path,
        part_path: &Path,
        limit: usize,
        stop: &dyn Fn() -> Result<(), ExportError>,
    ) -> Result<Vec<CheckResult>, Again> {
        let on = self.on;
        let total = self.frames.len();
        let fps = self.fps;
        on(JobEvent::Stage(stage::FRAMES));
        let mut enc = Encoder::start(self.ffmpeg, wav, part_path, total, self.opts.speed, fps).map_err(Again::Stop)?;
        let t0 = Instant::now();
        let first = self.frames.start;
        let take_or_draw = |f: usize| -> Result<Rgb8, String> {
            // a frame the checks drew is taken, not drawn again (and kept for a second try)
            match kept.lock().unwrap_or_else(|e| e.into_inner()).get(&f) {
                Some(img) => Ok(img.clone()),
                None => Ok(pic.frame(f)),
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
                e @ ExportError::Encode(_) => Again::Encode(e),
                e => Again::Stop(e),
            });
        }
        stop().map_err(Again::Stop)?;
        on(JobEvent::Stage(stage::ENCODE));
        match enc.finish(self.cancel) {
            Ok(()) => {}
            Err(e @ ExportError::Encode(_)) => return Err(Again::Encode(e)),
            Err(e) => return Err(Again::Stop(e)),
        }
        stop().map_err(Again::Stop)?;
        on(JobEvent::Stage(stage::VERIFY));
        let results = verify_until(self.ffmpeg, part_path, total, fps, self.whole, self.cancel)
            .ok_or_else(|| Again::Stop(ExportError::cancelled()))?;
        match results.iter().find(|r| !r.pass) {
            Some(failed) => Err(Again::Check(failed.clone(), results)),
            None => Ok(results),
        }
    }
}

/// Every check before the render, and the frames it drew: the safe zone on a frame every 0.25 s, the loop's
/// picture on the last 5 s and the first second (the picture `pic` drawn at `fps`), and the sound and match checks
/// beside them.
fn dive_checks(
    ff: &FightFile,
    m: &Match,
    pic: &DivePicture,
    fps: u32,
    st: &Soundtrack,
    workers: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<CheckResult>, KeptFrames), ExportError> {
    let nf = pic.nf();
    let safe = safezone::frames(nf, fps);
    let nt = ((TAIL_S * f64::from(fps)) as usize).min(nf);
    let nh = ((HEAD_S * f64::from(fps)) as usize).min(nf);
    let loop_frames: Vec<usize> = (nf - nt..nf).chain(0..nh).collect();
    let todo: Vec<usize> = safe
        .iter()
        .map(|&(_, f)| f)
        .chain(loop_frames.iter().copied())
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();
    let next = AtomicUsize::new(0);
    let drawn: Mutex<BTreeMap<usize, Drawn>> = Mutex::new(BTreeMap::new());
    let sound = std::thread::scope(|s| {
        for _ in 0..workers.max(1) {
            s.spawn(|| {
                while !cancel.load(Ordering::SeqCst) {
                    let Some(&f) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    let d = catch_unwind(AssertUnwindSafe(|| pic.frame_logged(f))).map_err(panic_text);
                    drawn.lock().unwrap_or_else(|e| e.into_inner()).insert(f, d);
                }
            });
        }
        sound_checks(ff, m, st)
    });
    if cancel.load(Ordering::SeqCst) {
        return Err(ExportError::cancelled());
    }
    let [levels_r, loudness_r, loop_audio_r] = sound?;
    let drawn = drawn.into_inner().unwrap_or_else(|e| e.into_inner());
    let mut kept = KeptFrames::new();
    let mut logs = Vec::with_capacity(safe.len());
    for (f, d) in &drawn {
        if let Err(why) = d {
            return Err(frame_error(*f, fps, why));
        }
    }
    for &(t, f) in &safe {
        if let Some(Ok((_, log))) = drawn.get(&f) {
            logs.push((t, log.clone()));
        }
    }
    let pics: Vec<Rgb8> = loop_frames
        .iter()
        .filter_map(|f| drawn.get(f).and_then(|d| d.as_ref().ok()).map(|(img, _)| img.clone()))
        .collect();
    let (tail, head) = pics.split_at(nt.min(pics.len()));
    let loop_r = loop_picture_at(tail, head, fps as usize);
    for (f, d) in drawn {
        if let Ok((img, _)) = d {
            kept.insert(f, img);
        }
    }
    let safe_r = safezone(&logs);
    let results = vec![
        safe_r,
        levels_r,
        loudness_r,
        pushes_on_grid(m),
        ko_in_window(m),
        loop_r,
        loop_audio_r,
    ];
    Ok((results, kept))
}

/// The levels over the band, the loudness and the loop's sound.
fn sound_checks(ff: &FightFile, m: &Match, st: &Soundtrack) -> Result<[CheckResult; 3], ExportError> {
    let levels = dive_levels(m, ff, st)?;
    let aims = over_band_aims(m, ff, st)?;
    Ok([
        dive_band_levels(&levels, &aims),
        dive_loudness(&levels),
        loop_audio(&as_wav16(&st.master)),
    ])
}
