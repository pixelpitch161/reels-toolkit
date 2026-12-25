//! The checks of a Bar Fight video (`docs/studio/2026-12-17-bar-fight-design.md` sections 1 and 11, the Bar Fight
//! plan's Task 19): those only a Bar Fight needs, and every check its picture and sound pass before the render
//! ([`pre_render`]).
//!
//! | Check | Passes when |
//! | --- | --- |
//! | `levels` ([`blows`]) | every blow steps out of a breath, the K.O. is the loudest moment, the start is loud, nothing is silent for long, the match gets louder to its end |
//! | `band` ([`sides`]) | in every blow the shooter's own instrument leads; in the groove each side stands 3 dB over the band |
//! | `loudness` ([`loudness`]) | -14 LUFS and a peak under -1 dB |
//! | [`strikes`] | no two attacks of the match sound alike |
//! | [`hits_on_grid`] | every hit lands on the beat grid: a shot's on the one or an eighth note of its turn's hit bar, damage left in an earlier turn on its turn's aim |
//! | [`ko_in_window`] | the K.O. counts between 0:48.5 and 0:53.5 (on the one of its turn, as the story counts it) |
//!
//! The first four take the place of boxing's sound checks, which want an even sound: in a turn-based fight the blow is
//! the event and must stand out (`r09-sound.md` 3.5 of the better version). They read what [`bf_content::bar_heard`]
//! measured on the finished samples. All of these only take notes: the master has already brought every blow to its
//! loudness, and a render cannot change a match, so a fail says what is off, and the video is made anyway
//! ([`super::never_stop`]). The picture's checks and the loop's run as on a boxing video; only the count-in has nothing
//! to keep inside here (the page has none).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use bf_barfight::Match;
use bf_barfight::time::KO_WINDOW;
use bf_content::{BarHeard, ContentError, TurnHeard};
use bf_core::fightfile::FightFile;
use bf_picture::Rgb8;
use bf_picture::page::BarPicture;
use bf_picture::ring::FrameReport;
use bf_picture::ui::DrawLog;
use bf_sound::master::Soundtrack;
use bf_sound::polish::OVER_BAND;
use bf_sound::polish::loud::{PEAK, TARGET, WITHIN};

use super::{CheckResult, Kept, as_wav16, check_frames, in_turn, loop_audio, thousands};

/// The least a blow steps out of the eighth before it, dB: one of a turn (the band plays on up to most of them), and the
/// K.O.'s, which comes out of silence.
pub const STEP: f64 = 3.5;
pub const STEP_KO: f64 = 18.0;
/// The first second is at least this loud, LUFS.
pub const START: f64 = -14.0;
/// Nothing may be as good as silent for longer, seconds: the K.O.'s silence is part of the blow, a longer one sounds
/// like a fault.
pub const QUIET: f64 = 0.75;
/// The last 15 s before the K.O. are at least so much louder than the first 15 s, dB.
pub const RISE: f64 = 1.5;
/// How far a side may be from its place over the band in the groove, dB.
pub const OVER_WITHIN: f64 = 1.5;
/// Two strikes that are more the same sound than this are one sound to the ear (1 is the same samples).
pub const ALIKE: f64 = 0.6;
/// What a measured level may be over or under a limit and still be on it, dB.
const NEAR: f64 = 0.05;

const LEVELS: &str = "levels";
const LEVELS_TITLE: &str = "Levels";
const BAND: &str = "band";
const BAND_TITLE: &str = "Band";
const LOUDNESS: &str = "loudness";
const LOUDNESS_TITLE: &str = "Perceived loudness";
const STRIKES: &str = "strikes";
const STRIKES_TITLE: &str = "Strikes";

/// How far a hit may be from its place on the grid and still be on it, in seconds: a microsecond, far under a
/// sample (the engine puts every hit exactly on its place).
pub const GRID_TOLERANCE: f64 = 1e-6;

const GRID: &str = "hits_on_grid";
const GRID_TITLE: &str = "Beat grid";
const WINDOW: &str = "ko_in_window";
const WINDOW_TITLE: &str = "K.O. window";

/// The beat-grid check: every hit of the match `m` lands on its place on the grid of the match's clock. A hit of a
/// turn's own shot lands on the one of the turn's hit bar or on one of its eighth notes; damage left on a ball in an
/// earlier turn goes off on the turn's aim, and its ring reaches the balls near it an eighth note later. Notes only.
///
/// Numbers: `hits`, `off_grid` (the hits not on their place) and, when one is off, `worst_off_ms`.
pub fn hits_on_grid(m: &Match) -> CheckResult {
    let c = m.clock;
    let mut hits = 0usize;
    // (turn, when it landed, where it may land)
    let mut off: Vec<(u32, f64, f64)> = Vec::new();
    for turn in &m.turns {
        for h in &turn.hits {
            hits += 1;
            let eighth = c.bar / 8.0;
            let place = if h.from_turn < turn.n {
                let aim = c.t_aim(turn.n);
                aim + ((h.t - aim) / eighth).round().clamp(0.0, 1.0) * eighth
            } else {
                // the nearest eighth note of the hit bar
                let k = ((h.t - c.t_one(turn.n)) / eighth).round().clamp(0.0, 7.0) as u8;
                c.eighth(turn.n, k)
            };
            // written so a time that is not a number is off the grid too
            let on_grid = (h.t - place).abs() <= GRID_TOLERANCE;
            if !on_grid {
                off.push((turn.n, h.t, place));
            }
        }
    }
    if hits == 0 {
        return CheckResult::failed(
            GRID,
            format!(
                "{GRID_TITLE}: the match has no hits, so there is nothing to check; this is a fault in the app, not \
                 in your fight."
            ),
        );
    }
    let mut numbers = vec![("hits", hits as f64), ("off_grid", off.len() as f64)];
    let worst = off
        .iter()
        .copied()
        .max_by(|a, b| (a.1 - a.2).abs().total_cmp(&(b.1 - b.2).abs()));
    let summary = match worst {
        None => format!(
            "{GRID_TITLE}: all {} hits of the {} turns land on the beat grid (a shot's on the one or an eighth note \
             of its turn's hit bar, damage left in an earlier turn on its turn's aim).",
            thousands(hits),
            m.turns.len()
        ),
        Some((n, t, place)) => {
            let ms = 1000.0 * (t - place).abs();
            numbers.push(("worst_off_ms", ms));
            let more = match off.len() {
                1 => String::new(),
                k => format!(", and {} more hits are off it too", k - 1),
            };
            format!(
                "{GRID_TITLE}: a hit of turn {n} lands at {t:.3} s, {ms:.1} ms off the beat grid (its place is \
                 {place:.3} s){more}, so the picture and the music part there; this is a fault in the app, not in \
                 your fight."
            )
        }
    };
    CheckResult::new(GRID, worst.is_none(), summary, &numbers)
}

/// The K.O.-window check: the K.O. of the match `m` counts between 0:48.5 and 0:53.5 ([`KO_WINDOW`], both ends in), at
/// the time the story counts it ([`bf_story::bar_story`]: the one of its turn, or its aim where damage left earlier
/// made the K.O. there). Notes only.
///
/// Numbers: `t_ko` (when it counts), `t_ko_landed` (when the hit that made it landed) and `ko_turn`.
pub fn ko_in_window(m: &Match) -> CheckResult {
    let (from, to) = KO_WINDOW;
    let counts = bf_story::bar_story(m).t_ko;
    let (Some(t), Some(n), Some(landed)) = (counts, m.ko_turn, m.t_ko) else {
        return CheckResult::failed(
            WINDOW,
            format!(
                "{WINDOW_TITLE}: the match of seed {} has no K.O., so it has no video; fight another seed.",
                m.seed
            ),
        );
    };
    let numbers = [("t_ko", t), ("t_ko_landed", landed), ("ko_turn", f64::from(n))];
    let window = format!("the window from {from} to {to} s");
    let pass = from <= t && t <= to;
    let summary = if pass {
        format!("{WINDOW_TITLE}: the K.O. of turn {n} counts at {t:.2} s, inside {window}.")
    } else {
        let (side, ending) = if t < from {
            ("before", "early")
        } else {
            ("after", "late")
        };
        format!(
            "{WINDOW_TITLE}: the K.O. of turn {n} counts at {t:.2} s, {side} {window}, so the video ends its fight \
             {ending}; search for another seed, whose K.O. counts in the window."
        )
    };
    CheckResult::new(WINDOW, pass, summary, &numbers)
}

/// The turn whose `of` is the least, if any.
fn least<'a>(turns: &[&'a TurnHeard], of: impl Fn(&TurnHeard) -> f64) -> Option<(&'a TurnHeard, f64)> {
    let all = turns.iter().map(|t| (*t, of(t)));
    all.min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The shape of the sound (r09 3.5): every blow steps out of the breath before it, by [`STEP`], the K.O.'s by
/// [`STEP_KO`]; the K.O. is the loudest moment of the video; the first second is loud;
/// nothing is silent for longer than [`QUIET`]; the end of the match is louder than its start.
///
/// Numbers: `step` and `step_ko` (the least of each, dB), `ko_over`, `first_second`, `longest_silence` and `rise`.
pub fn blows(h: &BarHeard) -> CheckResult {
    let (last, plain): (Vec<&TurnHeard>, Vec<&TurnHeard>) = h.turns.iter().filter(|t| !t.through).partition(|t| t.ko);
    let mut numbers = Vec::new();
    let mut off = Vec::new();
    for (turns, limit, key, what) in [
        (plain, STEP, "step", "the blow"),
        (last, STEP_KO, "step_ko", "the K.O.'s blow"),
    ] {
        if let Some((t, step)) = least(&turns, TurnHeard::step) {
            numbers.push((key, step));
            if step < limit - NEAR {
                off.push(format!(
                    "{what} of turn {} is only {step:.1} dB over the breath before it, not {limit}",
                    t.n
                ));
            }
        }
    }
    numbers.extend([
        ("ko_over", h.ko_over),
        ("first_second", h.first_second),
        ("longest_silence", h.silence),
    ]);
    if h.ko_over < 0.0 {
        off.push(format!(
            "the K.O. is not the loudest moment (another one is {:.1} dB louder)",
            -h.ko_over
        ));
    }
    if h.first_second < START - NEAR {
        off.push(format!(
            "the first second is quiet ({:.1} LUFS, not {START:.0})",
            h.first_second
        ));
    }
    if h.silence > QUIET {
        off.push(format!(
            "it is silent for {:.2} s at one place, longer than {QUIET:.2} s",
            h.silence
        ));
    }
    if let Some(rise) = h.rise {
        numbers.push(("rise", rise));
        if rise < RISE - NEAR {
            off.push(format!(
                "the last 15 s before the K.O. are only {rise:.1} dB over the first 15, not {RISE:.1}"
            ));
        }
    }
    let summary = if off.is_empty() {
        format!(
            "{LEVELS_TITLE}: every blow steps out of the breath before it, the K.O. is the loudest moment of the video \
             (by {:.1} dB), and the match gets louder to its end.",
            h.ko_over
        )
    } else {
        format!(
            "{LEVELS_TITLE}: {}; the video is made anyway, listen to it there.",
            off.join("; ")
        )
    };
    CheckResult::new(LEVELS, off.is_empty(), summary, &numbers)
}

/// The two sides against the band (r09 3.5): in every blow the shooter's own instrument stands over everything else
/// where the ear tells instruments apart, and where the turns play plain groove each side stands as far over the band
/// as it should, give or take [`OVER_WITHIN`]. `aims` are the sides' names and how far that is, dB.
///
/// Numbers: `lead` (the least of all blows, dB), `lead_mean`, `over_band_a` and `over_band_b`.
pub fn sides(h: &BarHeard, aims: [(&str, f64); 2]) -> CheckResult {
    let struck: Vec<&TurnHeard> = h.turns.iter().filter(|t| t.lead.is_some()).collect();
    let lead = |t: &TurnHeard| t.lead.unwrap_or(0.0);
    let mut numbers = Vec::new();
    let mut off = Vec::new();
    if let Some((t, worst)) = least(&struck, lead) {
        numbers.push(("lead", worst));
        numbers.push((
            "lead_mean",
            struck.iter().map(|t| lead(t)).sum::<f64>() / struck.len() as f64,
        ));
        if worst < 0.0 {
            off.push(format!(
                "in the blow of turn {} the shooter is {:.1} dB under the rest",
                t.n, -worst
            ));
        }
    }
    for (over, ((name, aim), key)) in h
        .over_band
        .iter()
        .zip(aims.into_iter().zip(["over_band_a", "over_band_b"]))
    {
        let Some(over) = *over else { continue };
        numbers.push((key, over));
        if (over - aim).abs() > OVER_WITHIN + NEAR {
            off.push(format!("the {name} plays {over:.1} dB over the band, not {aim:.1}"));
        }
    }
    let summary = if off.is_empty() {
        format!(
            "{BAND_TITLE}: in every blow the shooter's own instrument stands over the rest, and both play over the band."
        )
    } else {
        format!("{BAND_TITLE}: {}; the video is made anyway.", off.join("; "))
    };
    CheckResult::new(BAND, off.is_empty(), summary, &numbers)
}

/// The loudness of the whole: [`TARGET`] LUFS, give or take [`WITHIN`], and no peak over [`PEAK`].
///
/// Numbers: `lufs` and `true_peak`.
pub fn loudness(h: &BarHeard) -> CheckResult {
    let pass = (h.lufs - TARGET).abs() <= WITHIN + NEAR && h.peak <= PEAK + NEAR;
    let summary = if pass {
        format!(
            "{LOUDNESS_TITLE}: {:.1} LUFS with peaks under {:.1} dB, as the phones' apps want it.",
            h.lufs, h.peak
        )
    } else {
        format!(
            "{LOUDNESS_TITLE}: {:.1} LUFS with peaks at {:.1} dB, not {TARGET:.0} and {PEAK:.0}, so an app may turn it \
             down; the video is made anyway.",
            h.lufs, h.peak
        )
    };
    CheckResult::new(LOUDNESS, pass, summary, &[("lufs", h.lufs), ("true_peak", h.peak)])
}

/// Whether two attacks of the match sound alike: the first moment of every attack's strike against every other's.
///
/// Numbers: `alike` (1 is the same samples).
pub fn strikes(h: &BarHeard) -> CheckResult {
    let Some(a) = &h.alike else {
        let summary = format!("{STRIKES_TITLE}: the match has no two attacks to tell apart.");
        return CheckResult::new(STRIKES, true, summary, &[]);
    };
    let pass = a.by <= ALIKE;
    let summary = if pass {
        format!("{STRIKES_TITLE}: no two attacks of the match sound alike.")
    } else {
        format!(
            "{STRIKES_TITLE}: the attacks of turns {} and {} strike with the same sound; the video is made anyway.",
            a.turns[0], a.turns[1]
        )
    };
    CheckResult::new(STRIKES, pass, summary, &[("alike", a.by)])
}

/// The checks of the soundtrack `st` of the match `m` under its fight file `ff`, in this order: `levels`, `band`,
/// `loudness`, `strikes`, `loop_audio`. `None` once `cancel` is set (looked at between them).
///
/// # Errors
/// As [`bf_content::bar_heard`].
pub fn sound_checks(
    m: &Match,
    ff: &FightFile,
    st: &Soundtrack,
    cancel: &AtomicBool,
) -> Result<Option<Vec<CheckResult>>, ContentError> {
    let heard = bf_content::bar_heard(m, ff, st)?;
    // (the Music screen's Band and Volume sliders move the sides on purpose)
    let aims = [0, 1].map(|k| {
        let name = m.names[k].as_str();
        let own = ff.music.tuning.get(name).map_or(0.0, |t| t.level);
        (name, OVER_BAND - ff.music.band_level.unwrap_or(0.0) + own)
    });
    Ok(in_turn(
        &[
            &|| Some(blows(&heard)),
            &|| Some(sides(&heard, aims)),
            &|| Some(loudness(&heard)),
            &|| Some(strikes(&heard)),
            &|| Some(loop_audio(&as_wav16(&st.master))),
        ],
        cancel,
    ))
}

/// What gives [`pre_render_keeping`] the sound's checks ([`sound_checks`]), run beside the frames; `None` stops the
/// checks.
pub type SoundChecks<'a> = dyn Fn() -> Option<Vec<CheckResult>> + Sync + 'a;

/// Every check a Bar Fight video passes before its render, in this order: `safezone`, `loop_picture`, the sound's
/// ([`sound_checks`]), `hits_on_grid`, `ko_in_window`.
///
/// `pic` is the match's picture, `ff` its fight file and `st` its soundtrack.
/// The frames the picture checks need (a frame every 0.25 s for the safe zone, the last 5 s and the first second for
/// the loop) are drawn once, on `workers` threads (at least one), while the sound checks run beside them; the results
/// do not depend on `workers`. A frame that cannot be drawn (a panic) fails the checks that needed it, with the frame
/// named. `None` once `cancel` is set (looked at before each frame and between the sound checks).
///
/// # Errors
/// As [`sound_checks`].
pub fn pre_render(
    pic: &BarPicture,
    ff: &FightFile,
    st: &Soundtrack,
    workers: usize,
    cancel: &AtomicBool,
) -> Result<Option<Vec<CheckResult>>, ContentError> {
    let sounds = sound_checks(pic.record(), ff, st, cancel)?;
    Ok(pre_render_with(
        &|f| pic.frame_logged(f),
        pic,
        &|| sounds.clone(),
        workers,
        cancel,
    ))
}

/// [`pre_render`] that also gives back every frame it drew, so the render takes them instead of drawing them again
/// (a frame is a pure function of its number, so the video is the same). `sound` gives the sound checks' results. A Bar
/// Fight frame has no shapes to refuse, so each comes with an empty report.
pub fn pre_render_keeping(
    pic: &BarPicture,
    sound: &SoundChecks<'_>,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<(Vec<CheckResult>, Kept)> {
    let kept: Mutex<Kept> = Mutex::new(BTreeMap::new());
    let draw = |f: usize| {
        let (img, log) = pic.frame_logged(f);
        kept.lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(f, (img.clone(), FrameReport::default()));
        (img, log)
    };
    let results = pre_render_with(&draw, pic, sound, workers, cancel)?;
    Some((results, kept.into_inner().unwrap_or_else(|e| e.into_inner())))
}

/// [`pre_render`] with the drawing of a frame given: `draw_frame(f)` is `pic.frame_logged(f)` there.
fn pre_render_with(
    draw_frame: &(dyn Fn(usize) -> (Rgb8, DrawLog) + Sync),
    pic: &BarPicture,
    sound: &SoundChecks<'_>,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<Vec<CheckResult>> {
    let m = pic.record();
    let (frames, (sounds, own)) = check_frames(draw_frame, pic.nf(), pic.fps(), workers, cancel, || {
        // the sound checks and then the match's own, beside the frames
        Some((
            sound()?,
            in_turn(&[&|| Some(hits_on_grid(m)), &|| Some(ko_in_window(m))], cancel)?,
        ))
    })?;
    let mut results = vec![frames.safezone, frames.loop_picture];
    results.extend(sounds);
    results.extend(own);
    Some(results)
}

#[cfg(test)]
mod tests {
    use bf_barfight::Hit;
    use bf_core::fightfile::FightFile;

    use super::*;

    /// The sample Bar Fight's match (`studio/fights/bar/trumpet_vs_tuba.toml`), whose seed fits.
    fn sample() -> Match {
        let ff = FightFile::parse(include_str!("../../../../fights/bar/trumpet_vs_tuba.toml")).expect("the sample");
        bf_content::bar_match(&ff, ff.seed.expect("the sample's seed")).expect("the sample's match")
    }

    /// A soundtrack as it should be, one ordinary turn, one special and the K.O. in it.
    fn heard() -> BarHeard {
        let turn = |n: u32, special: bool, ko: bool| TurnHeard {
            n,
            special,
            ko,
            through: false,
            breath: if ko { -44.0 } else { -19.0 },
            blow: if ko { -8.7 } else { -11.0 },
            lead: Some(4.0),
        };
        BarHeard {
            lufs: -14.0,
            peak: -1.0,
            over_band: [Some(3.0), Some(2.5)],
            turns: vec![turn(1, false, false), turn(2, true, false), turn(3, false, true)],
            first_second: -13.5,
            ko_over: 0.8,
            silence: 0.5,
            rise: Some(2.4),
            alike: Some(bf_content::Alike { turns: [1, 2], by: 0.2 }),
        }
    }

    /// Every fault of the sound's shape is named by itself, with the turn it is in; none is found where all is well,
    /// and a call that sounds through its breath on purpose is no fault.
    #[test]
    fn each_fault_of_the_sound_is_named() {
        let well = heard();
        let aims = [("TRUMPET", 3.0), ("TUBA", 3.0)];
        for r in [blows(&well), sides(&well, aims), loudness(&well), strikes(&well)] {
            assert!(r.pass, "{}", r.summary);
        }
        type Break = fn(&mut BarHeard);
        let faults: [(Break, &str); 6] = [
            (|h| h.turns[0].breath = -13.0, "the blow of turn 1 is only 2.0 dB"),
            (
                |h| h.turns[2].breath = -25.7,
                "the K.O.'s blow of turn 3 is only 17.0 dB",
            ),
            (|h| h.ko_over = -1.0, "the K.O. is not the loudest moment"),
            (|h| h.first_second = -16.0, "the first second is quiet"),
            (|h| h.silence = 1.4, "it is silent for 1.40 s"),
            (|h| h.rise = Some(0.7), "only 0.7 dB over the first 15"),
        ];
        for (fault, said) in faults {
            let mut h = heard();
            fault(&mut h);
            let r = blows(&h);
            assert!(!r.pass && r.summary.contains(said), "{}", r.summary);
        }
        let mut h = heard();
        (h.turns[1].breath, h.turns[1].through) = (-12.0, true);
        assert!(blows(&h).pass, "{}", blows(&h).summary);
        h.turns[2].lead = Some(-1.5);
        h.over_band[1] = Some(5.0);
        let r = sides(&h, aims);
        assert!(!r.pass && r.summary.contains("turn 3"), "{}", r.summary);
        assert!(
            r.summary.contains("the TUBA plays 5.0 dB over the band"),
            "{}",
            r.summary
        );
        (h.lufs, h.alike) = (-15.1, Some(bf_content::Alike { turns: [1, 3], by: 0.9 }));
        assert!(!loudness(&h).pass);
        let r = strikes(&h);
        assert!(!r.pass && r.summary.contains("turns 1 and 3"), "{}", r.summary);
    }

    /// The first hit of a turn's own shot: (turn, hit) indices.
    fn a_shots_hit(m: &Match) -> (usize, usize) {
        m.turns
            .iter()
            .enumerate()
            .find_map(|(i, t)| t.hits.iter().position(|h: &Hit| h.from_turn == t.n).map(|j| (i, j)))
            .expect("a shot that hits")
    }

    #[test]
    fn the_samples_hits_are_on_the_grid() {
        let m = sample();
        let r = hits_on_grid(&m);
        assert!(r.pass, "{}", r.summary);
        let hits: usize = m.turns.iter().map(|t| t.hits.len()).sum();
        assert_eq!((r.numbers["hits"], r.numbers["off_grid"]), (hits as f64, 0.0));
        assert!(r.summary.contains(&format!("all {hits} hits")), "{}", r.summary);
    }

    /// A hit a sixteenth late (between two eighth notes) and one a millisecond off are named with the turn, the worst
    /// first; damage left in an earlier turn is on the grid only on its turn's aim.
    #[test]
    fn a_hit_off_the_grid_is_named() {
        let mut m = sample();
        let (i, j) = a_shots_hit(&m);
        let sixteenth = m.clock.bar / 16.0;
        m.turns[i].hits[j].t += sixteenth;
        let n = m.turns[i].n;
        let r = hits_on_grid(&m);
        assert!(!r.pass, "{}", r.summary);
        assert_eq!(r.numbers["off_grid"], 1.0);
        assert!(
            (r.numbers["worst_off_ms"] - 1000.0 * sixteenth).abs() < 1e-6,
            "{:?}",
            r.numbers
        );
        assert!(
            r.summary.contains(&format!("a hit of turn {n} lands at")),
            "{}",
            r.summary
        );
        assert!(r.summary.ends_with("not in your fight."), "{}", r.summary);
        // a millisecond off another turn's hit: two off, the sixteenth still the worst
        let (k, l) = m
            .turns
            .iter()
            .enumerate()
            .skip(i + 1)
            .find_map(|(k, t)| (!t.hits.is_empty()).then_some((k, 0)))
            .expect("a later turn that hits");
        m.turns[k].hits[l].t += 0.001;
        let r = hits_on_grid(&m);
        assert_eq!(r.numbers["off_grid"], 2.0);
        assert!(
            r.summary.contains(&format!("turn {n}")) && r.summary.contains("1 more"),
            "{}",
            r.summary
        );
        // a shot's hit on its turn's aim is not on the grid: the aim is only for damage left earlier
        let mut m = sample();
        m.turns[i].hits[j].t = m.turns[i].t_aim;
        assert!(!hits_on_grid(&m).pass);
        m.turns[i].hits[j].from_turn = m.turns[i].n - 1;
        assert!(hits_on_grid(&m).pass, "{}", hits_on_grid(&m).summary);
    }

    #[test]
    fn the_samples_ko_is_in_the_window() {
        let m = sample();
        let r = ko_in_window(&m);
        assert!(r.pass, "{}", r.summary);
        let n = m.ko_turn.expect("the sample's K.O.");
        let one = m.clock.t_one(n);
        assert_eq!(r.numbers["ko_turn"], f64::from(n));
        assert!((r.numbers["t_ko"] - one).abs() < 1e-9, "{:?}", r.numbers);
        let said = format!("turn {n} counts at {one:.2} s");
        assert!(r.summary.contains(&said), "{}", r.summary);
    }

    /// The K.O. counts on the one of its turn: a K.O. turn out of the window is named, early or late, and a match without
    /// a K.O. has no video.
    #[test]
    fn a_ko_outside_the_window_is_named() {
        let mut m = sample();
        let turns = bf_barfight::time::ko_turns(&m.clock);
        let (first, last) = (turns[0], turns[turns.len() - 1]);
        for (n, word) in [(first - 1, "before"), (last + 1, "after")] {
            let mut moved = m.clone();
            moved.ko_turn = Some(n);
            let r = ko_in_window(&moved);
            assert!(!r.pass, "turn {n}: {}", r.summary);
            let at = format!("turn {n} counts at {:.2} s, {word} the window", m.clock.t_one(n));
            assert!(r.summary.contains(&at), "{}", r.summary);
        }
        m.winner = None;
        m.ko_turn = None;
        m.t_ko = None;
        let r = ko_in_window(&m);
        assert!(!r.pass && r.summary.contains("has no K.O."), "{}", r.summary);
    }
}
