//! The checks of a Bar Fight video (`docs/studio/2026-12-17-bar-fight-design.md` sections 1 and 11, the Bar Fight
//! plan's Task 19): the two only a Bar Fight needs, and every check its picture and sound pass before the render
//! ([`pre_render`]).
//!
//! | Check | Passes when |
//! | --- | --- |
//! | [`hits_on_grid`] | every hit lands on the beat grid: a shot's on the one or an eighth note of its turn's hit bar, damage left in an earlier turn on its turn's aim |
//! | [`ko_in_window`] | the K.O. counts between 0:49 and 0:53 (on the one of its turn, as the story counts it) |
//!
//! Both read the match alone and only take notes: a render cannot change a match, so a fail says what is off, and
//! the video is made anyway ([`super::never_stop`]). The shared checks run on the page and the sound as on a boxing
//! video's ring, but for the focus (the page has no lens) and the count-in (it has none either).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use bf_barfight::kit::Level;
use bf_barfight::time::KO_WINDOW;
use bf_barfight::{Match, Play};
use bf_core::py::{py_max, py_min};
use bf_core::show::Show;
use bf_picture::Rgb8;
use bf_picture::config::DUR;
use bf_picture::page::BarPicture;
use bf_picture::ring::FrameReport;
use bf_picture::ui::DrawLog;
use bf_sound::master::Soundtrack;

use super::thousands;
use super::{BandPlan, CheckResult, Kept, as_wav16, band_of, check_frames, in_turn, levels, loop_audio, loudness};

/// How far a hit may be from its place on the grid and still be on it, in seconds: a microsecond, far under a
/// sample (the engine puts every hit exactly on its place).
pub const GRID_TOLERANCE: f64 = 1e-6;

const GRID: &str = "hits_on_grid";
const GRID_TITLE: &str = "Beat grid";
const WINDOW: &str = "ko_in_window";
const WINDOW_TITLE: &str = "K.O. window";

/// The beat-grid check: every hit of the match `m` lands on its place on the grid of the match's clock. A hit of a
/// turn's own shot lands on the one of the turn's hit bar or on one of its eighth notes; damage left on a ball in an
/// earlier turn goes off on the turn's aim. Notes only.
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
            let place = if h.from_turn < turn.n {
                c.t_aim(turn.n)
            } else {
                // the nearest eighth note of the hit bar
                let k = ((h.t - c.t_one(turn.n)) / (c.bar / 8.0)).round().clamp(0.0, 7.0) as u8;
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

/// The K.O.-window check: the K.O. of the match `m` counts between 0:49 and 0:53 ([`KO_WINDOW`], both ends in), at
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
    let window = format!("the window from {from:.0} to {to:.0} s");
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

/// The stretch the flash check looks at before the render, as frames `(f0, f1)` of a video at `fps` (`f1` is one
/// past the last): boxing's busiest stretch ([`super::flash_span`]) on the match `m`, from 1 s before the first
/// turn that fires a low special (or 8 s before the K.O. if that is earlier; never before the first aim) to 1.5 s
/// after the K.O. Every frame is checked again in the finished file (`mp4_flash`), and the render softens any frame
/// that would flash too often as it is encoded.
pub fn flash_span(m: &Match, fps: u32) -> (usize, usize) {
    let t_ko = m.t_ko.unwrap_or(DUR);
    let low = m
        .turns
        .iter()
        .find(|t| matches!(t.play, Play::Special { level: Level::Low, .. }))
        .map(|t| t.t_aim);
    let earliest = low.map_or(t_ko - 8.0, |at| py_min(at, t_ko - 8.0));
    let t0 = py_max(m.clock.t_aim(1), earliest - 1.0);
    let t1 = py_min(DUR, t_ko + 1.5);
    let frame = |x: f64| {
        let f = x * f64::from(fps);
        if f.is_nan() || f <= 0.0 { 0 } else { f as usize }
    };
    (frame(t0), frame(t1))
}

/// Every check a Bar Fight video passes before its render, in this order: `safezone`, `levels`, `band`,
/// `loudness`, `flash`, `loop_picture`, `loop_audio`, `hits_on_grid`, `ko_in_window`.
///
/// `pic` is the match's picture, `st` its soundtrack, `show` the show its music reads the match by
/// ([`bf_content::BarSound`]) and `plan` the sides' buses against the theme's Composed band ([`BandPlan::of_bar`]).
/// The frames the picture checks need (a frame every 0.25 s for the safe zone, [`flash_span`] for the flashes, the
/// last 5 s and the first second for the loop) are drawn once, on `workers` threads (at least one), while the sound
/// checks run beside them; the results do not depend on `workers`. A frame that cannot be drawn (a panic) fails the
/// checks that needed it, with the frame named. `None` once `cancel` is set (looked at before each frame and between
/// the sound checks).
pub fn pre_render(
    pic: &BarPicture,
    st: &Soundtrack,
    show: &Show,
    plan: &BandPlan,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<Vec<CheckResult>> {
    pre_render_with(&|f| pic.frame_logged(f), pic, st, show, plan, workers, cancel)
}

/// [`pre_render`] that also gives back every frame it drew, so the render takes them instead of drawing them again
/// (a frame is a pure function of its number, so the video is the same). A Bar Fight frame has no shapes to refuse,
/// so each comes with an empty report.
pub fn pre_render_keeping(
    pic: &BarPicture,
    st: &Soundtrack,
    show: &Show,
    plan: &BandPlan,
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
    let results = pre_render_with(&draw, pic, st, show, plan, workers, cancel)?;
    Some((results, kept.into_inner().unwrap_or_else(|e| e.into_inner())))
}

/// [`pre_render`] with the drawing of a frame given: `draw_frame(f)` is `pic.frame_logged(f)` there.
fn pre_render_with(
    draw_frame: &(dyn Fn(usize) -> (Rgb8, DrawLog) + Sync),
    pic: &BarPicture,
    st: &Soundtrack,
    show: &Show,
    plan: &BandPlan,
    workers: usize,
    cancel: &AtomicBool,
) -> Option<Vec<CheckResult>> {
    let m = pic.record();
    let span = flash_span(m, pic.fps());
    let (frames, sound) = check_frames(draw_frame, pic.nf(), pic.fps(), span, workers, cancel, || {
        // the sound checks and the match's own, beside the frames
        let master = as_wav16(&st.master);
        in_turn(
            &[
                &|| levels(&master),
                &|| band_of(st, show, plan),
                &|| loudness(&master, show),
                &|| loop_audio(&master),
                &|| hits_on_grid(m),
                &|| ko_in_window(m),
            ],
            cancel,
        )
    })?;
    let [levels_r, band_r, loudness_r, loop_audio_r, grid_r, window_r]: [CheckResult; 6] = sound.try_into().ok()?;
    Some(vec![
        frames.safezone,
        levels_r,
        band_r,
        loudness_r,
        frames.flash,
        frames.loop_picture,
        loop_audio_r,
        grid_r,
        window_r,
    ])
}

#[cfg(test)]
mod tests {
    use bf_barfight::Hit;
    use bf_core::fightfile::FightFile;

    use super::*;

    /// The sample Bar Fight's match (`studio/fights/bar/trumpet_vs_tuba.toml`, seed 1176): TUBA wins by K.O. on turn
    /// 13, whose one is at 52.87 s.
    fn sample() -> Match {
        let ff = FightFile::parse(include_str!("../../../../fights/bar/trumpet_vs_tuba.toml")).expect("the sample");
        bf_content::bar_match(&ff, ff.seed.expect("the sample's seed")).expect("the sample's match")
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
        assert_eq!(r.numbers["ko_turn"], 13.0);
        assert!((r.numbers["t_ko"] - m.clock.t_one(13)).abs() < 1e-9, "{:?}", r.numbers);
        assert!(r.summary.contains("turn 13 counts at 52.87 s"), "{}", r.summary);
    }

    /// The K.O. counts on the one of its turn: a K.O. turn out of the window (turn 11 hits at 44.73 s, turn 14 at
    /// 56.93 s) is named, early or late, and a match without a K.O. has no video.
    #[test]
    fn a_ko_outside_the_window_is_named() {
        let mut m = sample();
        for (n, word) in [(11, "before"), (14, "after")] {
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

    /// The flash check's stretch ends 1.5 s after the K.O. and starts at least 8 s before it, never before the first
    /// aim.
    #[test]
    fn the_flash_stretch_reaches_past_the_ko() {
        let m = sample();
        let t_ko = m.t_ko.expect("a K.O.");
        for fps in [30, 60] {
            let (f0, f1) = flash_span(&m, fps);
            let at = |f: usize| f as f64 / f64::from(fps);
            assert!((at(f1) - (t_ko + 1.5)).abs() <= 1.0 / f64::from(fps), "{fps}: {f1}");
            assert!(
                at(f0) <= t_ko - 9.0 + 1e-9 && at(f0) >= m.clock.t_aim(1) - 1e-9,
                "{fps}: {f0}"
            );
        }
    }
}
