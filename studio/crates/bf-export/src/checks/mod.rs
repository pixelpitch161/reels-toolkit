//! The checks every video passes before it is saved: the ports of `projects/ballfight/kit/checks.py` and of the
//! `reelkit` modules it runs.
//!
//! | Check | Python | Passes when |
//! | --- | --- | --- |
//! | [`safezone`] | `reelkit/safezone.py check()` | every caption, label and panel is inside the safe zone |
//! | [`levels`] | `reelkit/levels.py` | the loudness is even from frame 0 (opening, dips, spread, build) |
//! | [`band`] | `kit/checks.py band()` | each fighter is louder than the bed in its own band while it plays |
//! | [`loudness`] | `kit/checks.py loudness()` | always (the kit measures it and sets no limit) |
//! | [`loop_picture`], [`loop_audio`] | `reelkit/loopcheck.py` | the loop point is the file boundary |
//! | [`bar::hits_on_grid`], [`bar::ko_in_window`] | (Bar Fight's own) | every hit on the beat grid; the K.O. between 0:48.5 and 0:53.5 |
//! | [`focus`] | `kit/checks.py focus()` | the subject's circle of confusion is 0 px on every frame |
//! | [`flash`] | `reelkit/flashcheck.py analyse()` | no second holds more than 3 general flashes |
//!
//! **What a render runs.** A boxing video ([`pre_render`]): all but Bar Fight's own two and the last two. A Bar Fight
//! video ([`bar::pre_render`]): the same checks on its page and its sound, then its own two. Focus and flashes are no
//! longer run in either game (the owner, Dec 18, 2026: they are redundant): the lens blur is gone, so nothing is ever
//! out of focus, and every frame given to ffmpeg passes through the flash guard (`crate::fix::FlashGuard`), so the
//! flash rule holds by construction. They stay here for the tools and the Python comparisons. The loop checks stay: a
//! fight's last frame and its first can still be far apart, and their result is what has the loop point joined
//! (`crate::fix`).
//!
//! Every check returns a [`CheckResult`] and never panics on its input: silence, no frames, a sample that is
//! not a number or a soundtrack too short to measure give a failed result whose `summary` says in one plain
//! sentence what is wrong and what to change.
//!
//! **The sound the checks read.** The kit runs its sound checks on the 16-bit files it wrote (`audio.wav` and
//! `check/stem_<bus>.wav`), each sample divided by 32,768. [`levels`], [`loudness`] and [`loop_audio`] therefore
//! take the master as that file holds it: pass [`as_wav16`] of the soundtrack's master (as [`pre_render`] does), or
//! the samples of a decoded file. [`band`] takes the [`Soundtrack`] and reads its stems that way itself.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use bf_content::ContentError;
use bf_core::dmath;
use bf_core::fightfile::FightFile;
use bf_core::show::Show;
use bf_picture::Rgb8;
use bf_picture::ring::{FrameReport, Picture};
use bf_picture::ui::DrawLog;
use bf_sound::dsp;
use bf_sound::master::Soundtrack;
use bf_sound::wav::sample_i16;

pub mod band;
pub mod bar;
pub mod evenout;
pub mod flash;
pub mod focus;
pub mod levels;
pub mod loopcheck;
pub mod loudness;
pub mod safezone;

pub use self::band::band;
pub use self::evenout::{Evened, even_out};
pub use self::flash::{flash, flash_span};
pub use self::focus::focus;
pub use self::levels::levels;
pub use self::loopcheck::{loop_audio, loop_picture};
pub use self::loudness::loudness;
pub use self::safezone::safezone;

/// The sample rate of every soundtrack, as a float.
pub(crate) const SRF: f64 = bf_sound::SR as f64;

/// What one check found.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckResult {
    /// The check: `focus`, `safezone`, `levels`, `band`, `loudness`, `flash`, `loop_picture` or `loop_audio`; for a
    /// Bar Fight also `hits_on_grid` or `ko_in_window`; for the finished file one of [`crate::probe`]'s `mp4_` checks.
    pub name: &'static str,
    /// Whether the video may be saved as far as this check goes.
    pub pass: bool,
    /// One plain sentence: what was measured and, when the check failed, what to change.
    pub summary: String,
    /// The measured numbers by name (levels in dB, times in seconds). Only finite numbers are listed: one that
    /// could not be measured is left out.
    pub numbers: BTreeMap<String, f64>,
}

impl CheckResult {
    /// A result with its numbers; a number that is not finite is left out.
    pub(crate) fn new(name: &'static str, pass: bool, summary: String, numbers: &[(&str, f64)]) -> CheckResult {
        let mut r = CheckResult {
            name,
            pass,
            summary,
            numbers: BTreeMap::new(),
        };
        for &(key, value) in numbers {
            r.put(key, value);
        }
        r
    }

    /// A failed result without numbers: the check could not measure its input.
    pub(crate) fn failed(name: &'static str, summary: String) -> CheckResult {
        CheckResult::new(name, false, summary, &[])
    }

    /// Lists a number, unless it is not finite.
    pub(crate) fn put(&mut self, key: &str, value: f64) {
        if value.is_finite() {
            self.numbers.insert(key.to_string(), value);
        }
    }
}

// ---------------------------------------------------------------- the sound as the checks read it
/// A stereo buffer as the kit's sound checks read it back from the 16-bit file `reelkit.audio.write` makes of
/// it: each sample clipped to [-1, 1], scaled by 32,767 and cut toward zero, then divided by 32,768.
pub fn as_wav16(x: &[[f64; 2]]) -> Vec<[f64; 2]> {
    x.iter()
        .map(|f| {
            [
                f64::from(sample_i16(f[0])) / 32768.0,
                f64::from(sample_i16(f[1])) / 32768.0,
            ]
        })
        .collect()
}

/// The first sample of `x` a check cannot measure, as `(frame, why)`: one that is not a number, or one far
/// outside -1 to 1 (a decoded file never holds either).
pub(crate) fn bad_sample(x: &[[f64; 2]]) -> Option<(usize, &'static str)> {
    x.iter().enumerate().find_map(|(i, f)| {
        if !(f[0].is_finite() && f[1].is_finite()) {
            Some((i, "is not a number"))
        } else if f[0].abs() > 2.0 || f[1].abs() > 2.0 {
            Some((i, "is far outside the range -1 to 1"))
        } else {
            None
        }
    })
}

/// A count with a thousands separator: `5,503`.
pub(crate) fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The failed result for a master no sound check can measure (empty, or with a [`bad_sample`]); `None` for a
/// master that can be measured.
pub(crate) fn unusable(name: &'static str, title: &str, master: &[[f64; 2]]) -> Option<CheckResult> {
    if master.is_empty() {
        return Some(CheckResult::failed(
            name,
            format!("{title}: the soundtrack is empty, so there is nothing to measure; build the soundtrack again."),
        ));
    }
    bad_sample(master).map(|(i, why)| {
        CheckResult::failed(
            name,
            format!(
                "{title}: the soundtrack holds a value at {:.3} s that {why}, so it cannot be measured; build the \
                 soundtrack again, and if this stays, one of the instruments is faulty.",
                i as f64 / SRF
            ),
        )
    })
}

/// `x.mean(1)` of a stereo array: the mean of the two channels of each frame.
pub(crate) fn mono(x: &[[f64; 2]]) -> Vec<f64> {
    x.iter().map(|f| (f[0] + f[1]) / 2.0).collect()
}

/// `(x ** 2).mean()`: numpy's pairwise mean of the squares. NaN for no samples.
pub(crate) fn mean_square(x: &[f64]) -> f64 {
    let squares: Vec<f64> = x.iter().map(|v| v * v).collect();
    dsp::mean(&squares)
}

/// `20 * np.log10(np.sqrt((x ** 2).mean()) + floor)`: a level in dB. NaN for no samples.
pub(crate) fn level_db(x: &[f64], floor: f64) -> f64 {
    20.0 * dmath::log10(mean_square(x).sqrt() + floor)
}

/// `np.median(x)`: the middle value, or the mean of the two middle values. NaN for no values or when one is NaN.
pub(crate) fn median(x: &[f64]) -> f64 {
    if x.is_empty() || x.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    let mut v = x.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        // np.mean of the two: (a + b) / 2
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// `int(t * sr)` as an index into a buffer of `len` samples, the way a Python slice bound is read: cut toward
/// zero and held inside the buffer.
pub(crate) fn sample_at(t: f64, len: usize) -> usize {
    let i = t * SRF;
    if i.is_nan() || i <= 0.0 {
        0
    } else if i >= len as f64 {
        len
    } else {
        i as usize
    }
}

/// What a caught panic said.
pub(crate) fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(text) => (*text).to_string(),
            Err(_) => "it stopped without a message".to_string(),
        },
    }
}

// ---------------------------------------------------------------- all of them
/// What the band check needs to know of a fight: the kit's `M.SOUNDS` and `M.bed.buses`.
#[derive(Clone, Debug, PartialEq)]
pub struct BandPlan {
    /// Per fighter (left corner first): its bus (`Sound.bus`, see [`bf_content::fighter_buses`]) and its band in Hz
    /// (`Sound.band`).
    pub sounds: [(String, (f64, f64)); 2],
    /// The buses the fighters must sit above: the bed's own, in the order the theme lists them, then `fx`
    /// (`list(M.bed.buses) + ['fx']`).
    pub bed_buses: Vec<String>,
    /// The fight is under the Composed arrangement: the band check measures by ear ([`band::band_heard`]), the
    /// sound fixes end with the loudness target again, and no measured sound check stops the render.
    pub composed: bool,
    /// The heard level a fighter must stay above against the band under Composed, in dB: 0, or as far under it as
    /// the Band slider brought the band up (`music.band_level`, when it is above 0) and a fighter's Volume slider
    /// brought it down (`music.tuning`).
    pub floor: f64,
}

impl BandPlan {
    /// The plan of the fight file `ff`: each fighter's part gives its bus and band, the theme's arrangement its
    /// buses.
    ///
    /// # Errors
    /// The fight file names a theme, an arrangement or a fighter this app has no sound for, in the words
    /// `bf_content::validate` uses.
    pub fn of(ff: &FightFile) -> Result<BandPlan, ContentError> {
        bf_content::validate(ff)?;
        // validate() has checked all that of_checked() reads; its errors cannot happen after it
        BandPlan::of_checked(ff, &ff.music.arrangement, bf_content::fighter_buses(ff)?)
    }

    /// The plan of the Bar Fight `ff`: each side's bus beside the theme's Composed band, which always plays a Bar
    /// Fight whatever the file's arrangement says ([`bf_content::bar_fighter_buses`]), and that band's buses. It is
    /// measured by ear ([`BandPlan::composed`]), with the Band and Volume sliders' floor as boxing's.
    ///
    /// # Errors
    /// The file is no Bar Fight this app can play (as [`bf_content::bar_fighter_buses`] says), or names a fighter it
    /// has no sound for.
    pub fn of_bar(ff: &FightFile) -> Result<BandPlan, ContentError> {
        // bar_fighter_buses has checked the file and its theme
        let buses = bf_content::bar_fighter_buses(ff)?;
        BandPlan::of_checked(ff, bf_content::themes::COMPOSED, buses)
    }

    /// The plan of the fight file `ff` once its game has checked the file: the fighters on `buses` (left corner
    /// first) with their parts' bands, beside the bed of the theme's `arrangement` (its buses, then `fx`), measured by
    /// ear when that is the Composed arrangement, with the floor the Band and Volume sliders set. Boxing and Bar Fight
    /// both make their plan here, so the band and what counts as over it are worked out the same way for both games.
    ///
    /// # Errors
    /// The theme or the arrangement is not in this app, the options do not fit the theme, or a fighter has no part in
    /// the score: [`bf_content::validate`] rules all of these out, [`bf_content::bar_fighter_buses`] all but the last.
    fn of_checked(ff: &FightFile, arrangement: &str, buses: [String; 2]) -> Result<BandPlan, ContentError> {
        let [a, b] = buses;
        let missing = |what: &str| ContentError::Sound(format!("the fight file's {what} has no sound in this app"));
        let theme = bf_content::themes::theme(&ff.music.theme).ok_or_else(|| missing("theme"))?;
        let bed = theme.bed(arrangement, &theme.options_of(ff)?)?;
        let part = |k: usize, bus: String| -> Result<(String, (f64, f64)), ContentError> {
            let name = ff.fighters.get(k).ok_or_else(|| missing("fighter list"))?;
            let sound = bf_content::fighters::sound(name, k, ff).ok_or_else(|| missing("fighter"))?;
            Ok((bus, sound.band()))
        };
        let mut bed_buses: Vec<String> = bed.buses().iter().map(|(bus, _)| (*bus).to_string()).collect();
        bed_buses.push("fx".to_string());
        Ok(BandPlan {
            sounds: [part(0, a)?, part(1, b)?],
            bed_buses,
            composed: arrangement == bf_content::themes::COMPOSED,
            floor: -ff.music.band_level.unwrap_or(0.0).max(0.0)
                - ff.music.tuning.values().map(|t| -t.level).fold(0.0, f64::max),
        })
    }
}

impl BandPlan {
    /// The buses a fighter is measured against: [`BandPlan::bed_buses`] each once (the Composed bed lists `fx`
    /// itself, and it is added again after it), and never a fighter's own bus (under the Classic arrangement a band
    /// with a part of the same name as a fighter, such as the hot jazz band's tuba under a TUBA, plays it on the
    /// fighter's bus, and a fighter measured against itself could never be heard over it, however far it was turned
    /// up; under Composed the fighter has a bus of its own, and the band's tuba is part of the band).
    pub fn bed(&self) -> Vec<&str> {
        let mut bed: Vec<&str> = Vec::new();
        for b in &self.bed_buses {
            if !bed.contains(&b.as_str()) && self.sounds.iter().all(|(bus, _)| bus != b) {
                bed.push(b);
            }
        }
        bed
    }
}

/// The band check `plan` calls for: [`band::band`] in each fighter's own band, or under the Composed arrangement
/// [`band::band_heard`] by ear, against the bed's buses as [`BandPlan::bed`] gives them.
pub fn band_of(st: &Soundtrack, show: &Show, plan: &BandPlan) -> CheckResult {
    band_of_until(st, show, plan, &|| false).expect("nobody asks it to stop")
}

/// [`band_of`] for a job that can be cancelled: it asks `stop` before it starts and all through ([`band::band_until`],
/// [`band::band_heard_until`]), since it is the longest of the checks, and gives `None` once that says yes.
pub(crate) fn band_of_until(
    st: &Soundtrack,
    show: &Show,
    plan: &BandPlan,
    stop: &dyn Fn() -> bool,
) -> Option<CheckResult> {
    if stop() {
        return None;
    }
    let bed = plan.bed();
    if plan.composed {
        let buses = [plan.sounds[0].0.as_str(), plan.sounds[1].0.as_str()];
        band::band_heard_until(st, show, buses, &bed, plan.floor, stop)
    } else {
        let sounds = [
            (plan.sounds[0].0.as_str(), plan.sounds[0].1),
            (plan.sounds[1].0.as_str(), plan.sounds[1].1),
        ];
        band::band_until(st, show, sounds, &bed, stop)
    }
}

/// No check stops a render (Aedan's rule, 2026-11-22: a check fixes what it finds or it does not stop the video).
/// Every check is fixed first where it can be ([`crate::fix`]; a finished file that fails its checks is made
/// again once); one that still fails after that is noted in its summary and let through, under either
/// arrangement, so the video is made anyway. A fault that leaves no video at all (a frame that cannot be drawn,
/// ffmpeg stopping) is not a check and still stops the render where it happens.
pub fn never_stop(results: &mut [CheckResult]) {
    for r in results.iter_mut().filter(|r| !r.pass) {
        r.pass = true;
        r.summary = format!(
            "{} This is only noted and no longer stops the render, so the video was made anyway.",
            r.summary.trim_end()
        );
    }
}

/// What one drawn frame gives the checks.
struct Drawn {
    log: Option<DrawLog>,
    rgb: Option<Rgb8>,
}

/// Every check a video passes before its one full render, in the kit's order: `safezone`, `levels`, `band`,
/// `loudness`, `loop_picture`, `loop_audio`.
///
/// The frames the picture checks need (a frame every 0.25 s for the safe zone, the last 5 s and the first second
/// for the loop) are drawn once, on `workers` threads (at least one); the sound checks run beside them. The
/// results do not depend on `workers`. `plan` is the fighters' bands and the bed's buses ([`BandPlan::of`]).
///
/// A frame that cannot be drawn (a panic in a look) fails the checks that needed it, with the frame named.
///
/// `cancel` is looked at before each frame is started, between the sound checks and all through the band check, the
/// longest of them ([`band_of_until`]): once it is set no new frame is drawn and `None` is returned as soon as the
/// frames being drawn and the check running are done (about a second at most on the reference PC).
pub fn pre_render(
    pic: &Picture,
    st: &Soundtrack,
    show: &Show,
    plan: &BandPlan,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<Vec<CheckResult>> {
    let sound = || sound_checks(st, show, plan, cancel);
    pre_render_with(&|f| pic.frame_logged(f), pic, &sound, show, workers, cancel)
}

/// The sound checks of [`pre_render`] on the soundtrack `st`, in the kit's order: `levels`, `band`, `loudness`,
/// `loop_audio`; `None` once `cancel` is set (looked at between them and all through the band check).
pub fn sound_checks(st: &Soundtrack, show: &Show, plan: &BandPlan, cancel: &AtomicBool) -> Option<[CheckResult; 4]> {
    let master = as_wav16(&st.master);
    in_turn(
        &[
            &|| Some(levels(&master)),
            &|| band_of_until(st, show, plan, &|| cancel.load(Ordering::SeqCst)),
            &|| Some(loudness(&master, show)),
            &|| Some(loop_audio(&master)),
        ],
        cancel,
    )?
    .try_into()
    .ok()
}

/// What gives [`pre_render_keeping`] the sound checks' results ([`sound_checks`]), run beside the frames: the job
/// builds and fixes the soundtrack in it too, so the sound is made while the frames are drawn. `None` stops the
/// checks (cancelled, or the soundtrack could not be made, which the job then says).
pub type SoundChecks<'a> = dyn Fn() -> Option<[CheckResult; 4]> + Sync + 'a;

/// The frames [`pre_render_keeping`] drew, by number, each with its report: frame `f` exactly as
/// `pic.frame_reported(f)` gives it.
pub type Kept = BTreeMap<usize, (Rgb8, FrameReport)>;

/// What [`pre_render_keeping`] gives back: the results, the frames it drew, and whether a count of the count-in
/// (3, 2, 1, FIGHT!) stuck out of the safe zone in any of them (only then can keeping the count-in inside help).
pub struct Checked {
    pub results: Vec<CheckResult>,
    pub kept: Kept,
    pub count_in_outside: bool,
}

/// [`pre_render`] that also gives back every frame it drew (400 of a 61 s video at 30 fps, 580 at 60), so the render
/// can use them instead of drawing them again. A frame is a pure function of its number, so the video made from them
/// is the same file. The results are [`pre_render`]'s; a frame that could not be drawn is not kept.
pub fn pre_render_keeping(
    pic: &Picture,
    sound: &SoundChecks<'_>,
    show: &Show,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<Checked> {
    let kept: Mutex<Kept> = Mutex::new(BTreeMap::new());
    let count_in_outside = AtomicBool::new(false);
    let counts: Vec<&str> = show.grid.count.iter().map(|c| c.1).collect();
    let draw = |f: usize| {
        let (img, log, report) = pic.frame_reported(f);
        if log.boxes.iter().any(|b| {
            b.kind == bf_picture::ui::Kind::Caption
                && counts.contains(&b.info.as_str())
                && bf_picture::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1) > 0
        }) {
            count_in_outside.store(true, Ordering::Relaxed);
        }
        // as `frame_logged` does
        debug_assert_eq!(
            report.hull_errors, 0,
            "frame {f}: a hull scipy would refuse was left out"
        );
        kept.lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(f, (img.clone(), report));
        (img, log)
    };
    let results = pre_render_with(&draw, pic, sound, show, workers, cancel)?;
    Some(Checked {
        results,
        kept: kept.into_inner().unwrap_or_else(|e| e.into_inner()),
        count_in_outside: count_in_outside.into_inner(),
    })
}

/// [`pre_render`] with the drawing of a frame given: `draw_frame(f)` is `pic.frame_logged(f)` there, and a
/// stand-in in the tests.
#[allow(clippy::too_many_arguments)]
fn pre_render_with(
    draw_frame: &(dyn Fn(usize) -> (Rgb8, DrawLog) + Sync),
    pic: &Picture,
    sound: &SoundChecks<'_>,
    show: &Show,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<Vec<CheckResult>> {
    let (frames, [levels_r, band_r, loudness_r, loop_audio_r]) =
        check_frames(draw_frame, pic.nf(), show.grid.fps, workers, cancel, sound)?;
    Some(vec![
        frames.safezone,
        levels_r,
        band_r,
        loudness_r,
        frames.loop_picture,
        loop_audio_r,
    ])
}

/// The checks `checks`, one after another on this thread, or `None` as soon as `cancel` is set: it is looked at before
/// each, and one that takes long looks at it itself and gives `None`.
pub(crate) fn in_turn(checks: &[&dyn Fn() -> Option<CheckResult>], cancel: &AtomicBool) -> Option<Vec<CheckResult>> {
    let mut out = Vec::with_capacity(checks.len());
    for check in checks {
        if cancel.load(Ordering::SeqCst) {
            return None;
        }
        out.push(check()?);
    }
    Some(out)
}

/// What the picture checks found in the frames [`check_frames`] drew.
pub(crate) struct FrameChecks {
    pub(crate) safezone: CheckResult,
    pub(crate) loop_picture: CheckResult,
}

/// The picture checks of a video of `nf` frames at `fps`, with `beside` (the sound checks) run on this thread
/// meanwhile, and what `beside` gave.
///
/// The frames the picture checks need (a frame every 0.25 s for the safe zone, the last 5 s and the first second for
/// the loop) are drawn once by `draw_frame`, on `workers` threads (at least one); the results do not depend on
/// `workers`. A frame that cannot be drawn (a panic) fails the checks that needed it, with the frame named.
///
/// `None` when `beside` gives `None`, or once `cancel` is set: it is looked at before each frame is started and
/// before `beside`, which then looks at it itself ([`in_turn`]). Once `beside` has given `None`, or panicked (its
/// panic goes on up), no more frames are started either: nothing would read them.
pub(crate) fn check_frames<T>(
    draw_frame: &(dyn Fn(usize) -> (Rgb8, DrawLog) + Sync),
    nf: usize,
    fps: u32,
    workers: usize,
    cancel: &AtomicBool,
    beside: impl FnOnce() -> Option<T>,
) -> Option<(FrameChecks, T)> {
    let cancelled = || cancel.load(Ordering::SeqCst);
    let safe = safezone::frames(nf, fps);
    let nt = ((loopcheck::TAIL_S * f64::from(fps)) as usize).min(nf);
    let nh = ((loopcheck::HEAD_S * f64::from(fps)) as usize).min(nf);
    let safe_set: BTreeSet<usize> = safe.iter().map(|&(_, f)| f).collect();
    let loop_frames: Vec<usize> = (nf - nt..nf).chain(0..nh).collect();
    let loop_set: BTreeSet<usize> = loop_frames.iter().copied().collect();
    let todo: Vec<usize> = safe_set
        .iter()
        .copied()
        .chain(loop_frames.iter().copied())
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();

    let draw = |f: usize| -> Result<Drawn, String> {
        match catch_unwind(AssertUnwindSafe(|| draw_frame(f))) {
            Ok((rgb, log)) => Ok(Drawn {
                log: safe_set.contains(&f).then_some(log),
                rgb: loop_set.contains(&f).then_some(rgb),
            }),
            Err(payload) => Err(panic_text(payload)),
        }
    };
    let next = AtomicUsize::new(0);
    let drawn: Mutex<BTreeMap<usize, Result<Drawn, String>>> = Mutex::new(BTreeMap::new());
    // `beside` gave `None`, or panicked: nothing would read the frames any more
    let unread = AtomicBool::new(false);
    let beside = std::thread::scope(|s| {
        for _ in 0..workers.max(1) {
            s.spawn(|| {
                loop {
                    if cancelled() || unread.load(Ordering::SeqCst) {
                        break;
                    }
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&f) = todo.get(i) else { break };
                    let d = draw(f);
                    drawn.lock().unwrap_or_else(|e| e.into_inner()).insert(f, d);
                }
            });
        }
        // the sound checks, beside the frames
        if cancelled() {
            return None;
        }
        let given = catch_unwind(AssertUnwindSafe(beside));
        if !matches!(given, Ok(Some(_))) {
            unread.store(true, Ordering::SeqCst);
        }
        given.unwrap_or_else(|panic| resume_unwind(panic))
    });
    if cancelled() {
        return None;
    }
    let drawn = drawn.into_inner().unwrap_or_else(|e| e.into_inner());
    let beside = beside?;

    // The first frame of `frames` that could not be drawn, as the failed result of the check `name`.
    let broken = |name: &'static str, title: &str, frames: &[usize]| -> Option<CheckResult> {
        frames.iter().find_map(|&f| match drawn.get(&f) {
            Some(Err(why)) => Some(CheckResult::failed(
                name,
                format!(
                    "{title}: frame {f} (at {:.2} s) could not be drawn ({}), so this check did not run; this is \
                     a fault in the app, not in your fight.",
                    f as f64 / f64::from(fps),
                    why.replace('\n', " ").trim_end_matches('.')
                ),
            )),
            _ => None,
        })
    };
    let safe_broken = broken(
        "safezone",
        "Safe zone",
        &safe.iter().map(|&(_, f)| f).collect::<Vec<_>>(),
    );
    let loop_broken = broken("loop_picture", "Loop point (picture)", &loop_frames);

    let safe_r = safe_broken.unwrap_or_else(|| {
        let logs: Vec<(f64, DrawLog)> = safe
            .iter()
            .map(|&(t, f)| {
                let log = match drawn.get(&f) {
                    Some(Ok(d)) => d.log.clone().unwrap_or_default(),
                    _ => DrawLog::new(),
                };
                (t, log)
            })
            .collect();
        safezone(&logs)
    });
    let loop_r = loop_broken.unwrap_or_else(|| {
        let pics: Vec<Rgb8> = loop_frames
            .iter()
            .filter_map(|f| match drawn.get(f) {
                Some(Ok(d)) => d.rgb.clone(),
                _ => None,
            })
            .collect();
        let (tail, head) = pics.split_at(nt.min(pics.len()));
        loopcheck::loop_picture_at(tail, head, fps as usize, loopcheck::LEAST_DRAWN)
    });
    let frames = FrameChecks {
        safezone: safe_r,
        loop_picture: loop_r,
    };
    Some((frames, beside))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wav_rounding_is_the_kits() {
        // (np.clip(x, -1, 1) * 32767).astype(np.int16) / 32768
        let x = [[0.5, -0.5], [1.5, -1.5], [0.00002, -0.00002], [1.0, 0.0]];
        let want = [
            [16383.0 / 32768.0, -16383.0 / 32768.0],
            [32767.0 / 32768.0, -32767.0 / 32768.0],
            [0.0, 0.0],
            [32767.0 / 32768.0, 0.0],
        ];
        assert_eq!(as_wav16(&x), want);
    }

    #[test]
    fn median_is_numpys() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), 2.5);
        assert!(median(&[]).is_nan());
        assert!(median(&[1.0, f64::NAN]).is_nan());
    }

    #[test]
    fn slice_bounds_stay_inside() {
        assert_eq!(sample_at(1.0, 100_000), 48_000);
        assert_eq!(sample_at(-1.0, 100_000), 0);
        assert_eq!(sample_at(9.0, 100_000), 100_000);
        assert_eq!(sample_at(f64::NAN, 100_000), 0);
        // int(3.5882352941176467 * 48000) = 172235
        assert_eq!(sample_at(3.588_235_294_117_646_7, 3_000_000), 172_235);
    }

    #[test]
    fn a_master_that_cannot_be_measured_is_named() {
        assert!(unusable("levels", "Levels", &[[0.0, 0.0]]).is_none());
        let r = unusable("levels", "Levels", &[]).unwrap();
        assert!(!r.pass && r.summary.contains("empty"));
        let mut x = vec![[0.0, 0.0]; 96_000];
        x[48_000][1] = f64::NAN;
        let r = unusable("levels", "Levels", &x).unwrap();
        assert!(!r.pass && r.summary.contains("1.000 s") && r.summary.contains("not a number"));
        x[48_000][1] = 1.0e200;
        let r = unusable("levels", "Levels", &x).unwrap();
        assert!(!r.pass && r.summary.contains("outside"));
    }

    #[test]
    fn counts_are_grouped_in_thousands() {
        let shown: Vec<String> = [0, 244, 1000, 5503, 1_234_567].into_iter().map(thousands).collect();
        assert_eq!(shown, ["0", "244", "1,000", "5,503", "1,234,567"]);
    }

    /// Under Composed a fighter has a bus of its own, so the band's player of its instrument is part of what it must
    /// stand above, as the rest of the band is (review of 2026-12-16: the DRUMS were never measured against the
    /// band's drum kit). The plan's buses are the ones the soundtrack is built on.
    #[test]
    fn a_fighter_is_measured_against_the_bands_player_of_its_instrument() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let mut ff = FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        // its band has a flute
        ff.music.theme = "samurai_duel".into();
        ff.music.arrangement = bf_content::themes::COMPOSED.into();
        let plan = BandPlan::of(&ff).unwrap();
        assert!(
            plan.bed().contains(&"flute"),
            "the band's flute is left out: {:?}",
            plan.bed()
        );
        let show = Show::new(&rec, &ff).unwrap();
        let build = bf_content::SoundBuild::new(&show, &rec, &ff).unwrap();
        let built = build.plan(None).unwrap().parts.map(|p| p.bus);
        assert_eq!(plan.sounds.clone().map(|(bus, _)| bus), built);
    }

    #[test]
    fn a_frame_that_cannot_be_drawn_fails_the_checks_that_need_it() {
        use std::sync::Arc;

        use bf_core::recording::Recording;

        let rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).unwrap();
        let rec = Arc::new(rec);
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        let pic = bf_content::build_picture(Arc::clone(&rec), &ff).unwrap();
        let st = bf_content::build_soundtrack(&rec, &ff).unwrap();
        let plan = BandPlan::of(&ff).unwrap();
        // Frame 0 is one of the safe zone's and of the loop's; every other frame is a grey picture with one
        // caption inside the safe zone.
        let stand_in = |f: usize| -> (Rgb8, DrawLog) {
            assert!(f != 0, "the look of frame {f} lost its footing.");
            let mut log = DrawLog::new();
            log.note(100, 100, 200, 120, bf_picture::ui::Kind::Caption, "FLUTE");
            (Rgb8::filled(36, 64, &[90, 90, 90]), log)
        };
        let rs = pre_render_with(
            &stand_in,
            &pic,
            &|| sound_checks(&st, &show, &plan, &AtomicBool::new(false)),
            &show,
            4,
            &AtomicBool::new(false),
        )
        .expect("not cancelled");
        let by_name = |name: &str| rs.iter().find(|r| r.name == name).unwrap();
        let r = by_name("safezone");
        assert!(!r.pass && r.summary.contains("frame 0 (at 0.00 s)"), "{}", r.summary);
        assert!(
            r.summary.contains("lost its footing), so this check did not run"),
            "{}",
            r.summary
        );
        assert!(r.summary.ends_with('.') && !r.summary.contains(". "), "{}", r.summary);
        let r = by_name("loop_picture");
        assert!(
            !r.pass && r.summary.contains("frame 0 (at 0.00 s) could not be drawn"),
            "{}",
            r.summary
        );
        // the sound checks ran all the same
        for name in ["levels", "band", "loudness", "loop_audio"] {
            assert!(by_name(name).pass, "{}", by_name(name).summary);
        }
        // focus and flashes are no longer run (the owner, Dec 18, 2026)
        assert_eq!(
            rs.iter().map(|r| r.name).collect::<Vec<_>>(),
            ["safezone", "levels", "band", "loudness", "loop_picture", "loop_audio"]
        );
        // with every frame drawn the stand-in's pictures pass
        let calm = |_: usize| stand_in(1);
        let rs = pre_render_with(
            &calm,
            &pic,
            &|| sound_checks(&st, &show, &plan, &AtomicBool::new(false)),
            &show,
            4,
            &AtomicBool::new(false),
        )
        .expect("not cancelled");
        assert!(rs.iter().all(|r| r.pass), "{rs:?}");
    }

    #[test]
    fn the_checks_draw_each_frame_they_need_once() {
        // a frame every quarter of a second for the safe zone, the last 5 s and the first second for the loop, those
        // that both need drawn once: of a 61 s video 400 frames at 30 a second and 580 at 60. (The job's docs name
        // these numbers, and the memory that they take at 360 x 640 x 3 bytes a frame)
        for (fps, want) in [(30, 244 + 180 - 24), (60, 244 + 360 - 24)] {
            let drawn = Mutex::new(BTreeMap::new());
            let draw = |f: usize| {
                *drawn.lock().unwrap().entry(f).or_insert(0) += 1;
                (Rgb8::filled(36, 64, &[90, 90, 90]), DrawLog::new())
            };
            let nf = 61 * fps as usize;
            assert!(check_frames(&draw, nf, fps, 4, &AtomicBool::new(false), || Some(())).is_some());
            let drawn = drawn.into_inner().unwrap();
            assert_eq!(drawn.len(), want, "at {fps} fps");
            assert!(drawn.iter().all(|(&f, &n)| f < nf && n == 1), "at {fps} fps: {drawn:?}");
        }
    }

    #[test]
    fn numbers_are_finite() {
        let r = CheckResult::new("levels", true, String::new(), &[("a", 1.0), ("b", f64::NAN)]);
        assert_eq!(r.numbers.len(), 1);
    }
}
