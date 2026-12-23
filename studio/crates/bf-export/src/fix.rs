//! The automatic fixes: when a video would fail one of its checks, the problem is put right where it is and the
//! render goes on, instead of stopping at the check.
//!
//! | Check | Fix |
//! | --- | --- |
//! | `safezone` | the count-in (3, 2, 1, FIGHT!) is kept inside the safe zone and the checks run again ([`bf_picture::ring::Picture::keep_counts_inside`], in [`crate::job`]); anything still outside it is only noted, since the safe zone never stops a render |
//! | `band` | a fighter covered by the music is turned up there, and where that is not enough the music is turned down there ([`lift_fighters`]) |
//! | `levels` | the loudness is evened out ([`crate::checks::even_out`]) |
//! | `loop_audio` | the end of the sound is brought to the level of the start and joined to it without a click ([`join_loop_audio`]) |
//! | `loop_picture` | a one-off jump near the end is spread over a few frames, and the end is blended into the first frame ([`join_loop_picture`]) |
//!
//! Every frame of a video is also given to ffmpeg through a [`FlashGuard`], which softens a frame that would make
//! too many flashes toward the one before: the flash rule holds that way, with no check of its own (2026-12-18).
//!
//! Each fix leaves a video that passes already exactly as it was, and says in a plain sentence what it changed,
//! which is added to that check's summary. A check that still fails after its fix is only noted and the video is
//! made anyway ([`crate::checks::never_stop`]): no check stops a render.

use std::collections::{BTreeMap, VecDeque};

use bf_core::dmath;
use bf_core::show::Show;
use bf_picture::{Gray32, Rgb8};
use bf_sound::master::{MASTER_CEILING, Soundtrack};

use crate::checks::band::sections;
use crate::checks::evenout::limit;
use crate::checks::flash::{AREA, FPS, LIMIT, per, rel_lum};
use crate::checks::loopcheck::{
    HEAD_S as HEAD_S_PICTURE, LEAST_DRAWN, TAIL_S as TAIL_S_PICTURE, loop_picture_at, steps,
};
use crate::checks::{BandPlan, CheckResult, Kept, SRF, as_wav16, band_of_until, loop_audio, median};
use bf_sound::polish::loud;

/// What a fix changed: the check it is for and a plain sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Fixed {
    /// The check (`band`, `levels`, ...).
    pub name: &'static str,
    /// What was changed, as a sentence.
    pub note: String,
}

impl Fixed {
    fn new(name: &'static str, note: String) -> Fixed {
        Fixed { name, note }
    }
}

/// `results` with each fix's sentence added to the summary of its check.
pub fn with_notes(mut results: Vec<CheckResult>, fixes: &[Fixed]) -> Vec<CheckResult> {
    for fix in fixes {
        for r in results.iter_mut().filter(|r| r.name == fix.name) {
            r.summary = format!("{} {}", r.summary, fix.note);
        }
    }
    results
}

// ---------------------------------------------------------------- the sound
/// The rounds of the last fixes of the sound tried before giving up.
const SOUND_ROUNDS: usize = 3;

/// Every fix of the sound, in order: the fighters lifted above the music ([`lift_fighters`]), the loudness evened
/// out ([`crate::checks::even_out`]), then the loop point joined ([`join_loop_audio`]). A soundtrack that passes
/// every sound check already is not touched.
pub fn fix_sound(st: &mut Soundtrack, show: &Show, plan: &BandPlan) -> Vec<Fixed> {
    fix_sound_until(st, show, plan, &|| false).unwrap_or_default()
}

/// The one fix of a Bar Fight's soundtrack: its loop point joined. Its loudness and its blows are the master's own work,
/// and nothing may even them out after it (`bf_sound::polish::blows`). The joint may raise the end over the bar of the
/// true peak: there it is held under it, where it stands ([`loud::hold_between`]), and the loop point looked at again.
pub fn fix_bar_sound(st: &mut Soundtrack) -> Vec<Fixed> {
    let mut fixes = Vec::new();
    for _ in 0..SOUND_ROUNDS {
        let Some(note) = join_loop_audio(&mut st.master) else {
            break;
        };
        // (told once, as what it did the first time)
        if fixes.is_empty() {
            fixes.push(Fixed::new("loop_audio", note));
        }
        let mut stems: Vec<&mut Vec<[f64; 2]>> = st.stems.values_mut().collect();
        loud::hold_between(&mut st.master, &mut stems, loud::TARGET, loud::PEAK);
    }
    fixes
}

/// [`fix_sound`] for a job that can be cancelled. The fixes can take many seconds, so it asks `stop` before each round
/// of them, all through each band check ([`lift_fighters_until`]) and each time the loudness is measured
/// ([`loud::to_target_until`]). Once that says yes it gives `None`, and the soundtrack is left half fixed, for nothing
/// to use. Asking changes no sample and no note.
pub(crate) fn fix_sound_until(
    st: &mut Soundtrack,
    show: &Show,
    plan: &BandPlan,
    stop: &dyn Fn() -> bool,
) -> Option<Vec<Fixed>> {
    let mut fixes: Vec<Fixed> = Vec::new();
    // each fix is told once, as what it did the first time
    let add = |fixes: &mut Vec<Fixed>, name: &'static str, note: String| {
        if !fixes.iter().any(|f| f.name == name) {
            fixes.push(Fixed::new(name, note));
        }
    };
    if let Some(note) = lift_fighters_until(st, show, plan, stop)? {
        add(&mut fixes, "band", note);
    }
    // Joining the loop point and setting the loudness move a window by a few tenths of a dB, and a mix that only just
    // passed can be over the limit of the levels after them: then it is evened out, joined and set again.
    for round in 0..SOUND_ROUNDS {
        if stop() {
            return None;
        }
        match crate::checks::even_out(&st.master) {
            Some(e) => {
                add(&mut fixes, "levels", e.note());
                st.master = e.master;
            }
            None if round > 0 => break,
            None => {}
        }
        if let Some(note) = join_loop_audio(&mut st.master) {
            add(&mut fixes, "loop_audio", note);
        }
        if fixes.is_empty() {
            break;
        }
        // Under the Composed arrangement the loudness target comes last (sound upgrade, F1), so it holds whatever a
        // fix did; a soundtrack no fix touched is already on it.
        if plan.composed {
            let mut stems: Vec<&mut Vec<[f64; 2]>> = st.stems.values_mut().collect();
            let r = loud::to_target_until(&mut st.master, &mut stems, loud::TARGET, loud::PEAK, stop)?;
            fixes.retain(|f| f.name != "loudness");
            fixes.push(Fixed::new(
                "loudness",
                format!(
                    "After the fixes the soundtrack was brought back to {:.1} LUFS with its true peak at {:.1} dB.",
                    r.lufs, r.true_peak
                ),
            ));
            // a louder soundtrack also steps further from its end to its start than the one that passed above
            if let Some(note) = join_loop_audio(&mut st.master) {
                add(&mut fixes, "loop_audio", note);
            }
        }
    }
    Some(fixes)
}

/// No fighter is lifted by more than this, in dB.
pub const LIFT_MOST_DB: f64 = 12.0;
/// Where lifting a fighter by [`LIFT_MOST_DB`] is not enough, the music under it is turned down by at most this,
/// in dB.
pub const DUCK_MOST_DB: f64 = 24.0;
/// A lifted fighter is aimed this far above the bed, in dB, so it passes with room to spare.
const LIFT_SPARE_DB: f64 = 1.5;
/// The lift eases in and out over this long on either side of its section, in seconds.
const LIFT_EASE_S: f64 = 0.25;
/// The rounds of measuring and lifting (and turning the music down) before the fix settles for what it has.
const LIFT_ROUNDS: usize = 6;

/// Turns a fighter up in each section of the fight where the band check finds it under the music, by what it
/// lacks and a little more (at most [`LIFT_MOST_DB`]), easing in and out around the section. Where that is not
/// enough, the music (the bed's buses, [`BandPlan::bed`]) is turned down in that section by what is still lacking
/// (at most [`DUCK_MOST_DB`]). The stems and the master get the same changes, and a limiter keeps the master's
/// peaks under its ceiling. Repeats until the check passes (at most [`LIFT_ROUNDS`] rounds). `None` when the check
/// passes already, or when nothing can be lifted (a fighter with no sound bus or that never sounds: the check then
/// says why, and it is only noted).
pub fn lift_fighters(st: &mut Soundtrack, show: &Show, plan: &BandPlan) -> Option<String> {
    lift_fighters_until(st, show, plan, &|| false).flatten()
}

/// [`lift_fighters`] for a job that can be cancelled: `Some` of what that gives, or `None` once `stop` says yes. It is
/// asked before each band check, one a round, and all through it ([`band_of_until`]).
pub(crate) fn lift_fighters_until(
    st: &mut Soundtrack,
    show: &Show,
    plan: &BandPlan,
    stop: &dyn Fn() -> bool,
) -> Option<Option<String>> {
    let sounds = [plan.sounds[0].0.as_str(), plan.sounds[1].0.as_str()];
    let mut r = band_of_until(st, show, plan, stop)?;
    // a check that could not measure (a fighter with no sound bus: it never placed a sound) has nothing to lift
    // and says why itself
    if r.pass || r.numbers.is_empty() {
        return Some(None);
    }
    let spans = sections(show);
    let stem = |bus: &&str| st.stems.get(*bus).cloned();
    let Some(original) = sounds.iter().map(stem).collect::<Option<Vec<_>>>() else {
        return Some(None);
    };
    let bed: Vec<String> = plan
        .bed()
        .into_iter()
        .filter(|b| st.stems.contains_key(*b))
        .map(str::to_string)
        .collect();
    let bed_original: Vec<Vec<[f64; 2]>> = bed.iter().map(|b| st.stems[b].clone()).collect();
    let master = st.master.clone();
    let floor = if plan.composed { plan.floor } else { 0.0 };
    let mut lift = [[0.0f64; 5]; 2];
    let mut duck = [0.0f64; 5];
    for _ in 0..LIFT_ROUNDS {
        let mut changed = false;
        for (k, bus) in sounds.iter().enumerate() {
            for i in 0..5 {
                let Some(&g) = r.numbers.get(&format!("{bus} while it sounds {}", i + 1)) else {
                    continue;
                };
                // a NaN (a section it cannot be measured in) is not over the floor either
                if g > floor {
                    continue;
                }
                // what it lacks (a fighter that cannot be measured there is given the most)
                let need = if g.is_nan() {
                    DUCK_MOST_DB
                } else {
                    LIFT_SPARE_DB + floor - g
                };
                let total = &mut lift[k][i];
                let up = need.min(LIFT_MOST_DB - *total).max(0.0);
                *total += up;
                let down = (need - up).min(DUCK_MOST_DB - duck[i]).max(0.0);
                duck[i] += down;
                changed |= up > 0.0 || down > 0.0;
            }
        }
        if !changed {
            break;
        }
        let mut m = master.clone();
        let mut apply = |bus: &str, orig: &[[f64; 2]], gains: &[f64]| {
            let stem: Vec<[f64; 2]> = orig.iter().zip(gains).map(|(f, &g)| [f[0] * g, f[1] * g]).collect();
            for ((o, s), f) in m.iter_mut().zip(&stem).zip(orig) {
                o[0] += s[0] - f[0];
                o[1] += s[1] - f[1];
            }
            st.stems.insert(bus.to_string(), stem);
        };
        for (k, bus) in sounds.iter().enumerate() {
            apply(bus, &original[k], &lift_gains(&lift[k], &spans, master.len()));
        }
        if duck.iter().any(|&d| d > 0.0) {
            let down: Vec<f64> = lift_gains(&duck, &spans, master.len())
                .iter()
                .map(|g| 1.0 / g)
                .collect();
            for (b, orig) in bed.iter().zip(&bed_original) {
                apply(b, orig, &down);
            }
        }
        st.master = limit(&m, MASTER_CEILING);
        r = band_of_until(st, show, plan, stop)?;
        if r.pass {
            break;
        }
    }
    let parts: Vec<String> = lift
        .iter()
        .enumerate()
        .filter_map(|(k, row)| sections_text(row, &spans).map(|text| format!("the {} by up to {text}", show.names[k])))
        .collect();
    if parts.is_empty() {
        return Some(None);
    }
    let down = sections_text(&duck, &spans).map_or(String::new(), |text| {
        format!(" Where that was not enough the music was turned down under it by up to {text}.")
    });
    Some(Some(format!(
        "Where the music covered a fighter it was turned up automatically before the render ({}).{down}",
        parts.join(", ")
    )))
}

/// "4.5 dB between 10 and 32 s" for the most of `row` and the sections it is above 0 in; `None` when it is 0
/// everywhere.
fn sections_text(row: &[f64; 5], spans: &[(f64, f64); 5]) -> Option<String> {
    let most = row.iter().copied().fold(0.0, f64::max);
    if most <= 0.0 {
        return None;
    }
    let first = row.iter().position(|&l| l > 0.0).unwrap_or(0);
    let last = row.iter().rposition(|&l| l > 0.0).unwrap_or(first);
    Some(format!(
        "{most:.1} dB between {:.0} and {:.0} s",
        spans[first].0, spans[last].1
    ))
}

/// The gain of every sample for the lifts `lift` (dB per section of `spans`): each section's lift is held over
/// it and eased in and out over [`LIFT_EASE_S`] on either side; where two overlap the larger counts.
fn lift_gains(lift: &[f64; 5], spans: &[(f64, f64); 5], n: usize) -> Vec<f64> {
    let mut db = vec![0.0f64; n];
    for (&l, &(a, b)) in lift.iter().zip(spans) {
        if l <= 0.0 || !(a.is_finite() && b.is_finite()) || b <= a {
            continue;
        }
        let i0 = ((a - LIFT_EASE_S) * SRF).max(0.0) as usize;
        let i1 = (((b + LIFT_EASE_S) * SRF).max(0.0) as usize).min(n);
        for (i, v) in db.iter_mut().enumerate().take(i1).skip(i0) {
            let t = i as f64 / SRF;
            let w = if t < a {
                ease((t - (a - LIFT_EASE_S)) / LIFT_EASE_S)
            } else if t > b {
                ease(((b + LIFT_EASE_S) - t) / LIFT_EASE_S)
            } else {
                1.0
            };
            *v = v.max(l * w);
        }
    }
    db.into_iter().map(|d| dmath::pow(10.0, d / 20.0)).collect()
}

/// A raised-cosine ease from 0 to 1 over `u` in 0 to 1.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    0.5 - 0.5 * dmath::cos(std::f64::consts::PI * u)
}

/// The end of the sound is moved to the level of the start over its last 0.3 s.
const TAIL_S: f64 = 0.3;
/// The click at the loop point is smoothed away over the last 10 ms.
const CLICK_S: f64 = 0.01;

/// Joins the end of the soundtrack to its start when the loop check of the sound would fail: the last 0.3 s
/// are brought to the level of the first 20 ms (at most 24 dB), and the last 10 ms are eased onto the first
/// sample so the loop point has no click. A limiter keeps the peaks under the ceiling. `None` when the check
/// passes already or cannot measure the soundtrack (it then says why).
pub fn join_loop_audio(master: &mut Vec<[f64; 2]>) -> Option<String> {
    let r = loop_audio(&as_wav16(master));
    if r.pass || !r.numbers.contains_key("fails") {
        return None;
    }
    let n = master.len();
    let mut parts = Vec::new();
    if let (Some(&la), Some(&lb)) = (r.numbers.get("last_20ms_db"), r.numbers.get("first_20ms_db"))
        && (la - lb).abs() > 6.0
    {
        let shift = (lb - la).clamp(-24.0, 24.0);
        let (t0, t1) = (
            n.saturating_sub((TAIL_S * SRF) as usize),
            n.saturating_sub((0.02 * SRF) as usize),
        );
        for (i, f) in master.iter_mut().enumerate().skip(t0) {
            let u = if t1 > t0 {
                (i - t0) as f64 / (t1 - t0) as f64
            } else {
                1.0
            };
            let g = dmath::pow(10.0, shift * ease(u) / 20.0);
            f[0] *= g;
            f[1] *= g;
        }
        *master = limit(master, MASTER_CEILING);
        parts.push(format!(
            "the last {:.1} s {} by {:.1} dB to meet the start",
            TAIL_S,
            if shift > 0.0 { "raised" } else { "lowered" },
            shift.abs()
        ));
    }
    let after = loop_audio(&as_wav16(master));
    if !after.pass && n > 1 {
        let first = master[0];
        let len = ((CLICK_S * SRF) as usize).min(n - 1);
        let start = n - len;
        let step = [first[0] - master[n - 1][0], first[1] - master[n - 1][1]];
        for (j, f) in master[start..].iter_mut().enumerate() {
            let w = ease((j + 1) as f64 / len as f64);
            for c in 0..2 {
                f[c] = (f[c] + step[c] * w).clamp(-MASTER_CEILING, MASTER_CEILING);
            }
        }
        parts.push(format!(
            "the last {:.0} ms eased onto the first sample",
            CLICK_S * 1000.0
        ));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!(
        "The loop point of the sound was joined automatically before the render ({}).",
        parts.join(", and ")
    ))
}

// ---------------------------------------------------------------- the picture
/// `a` mixed with `b`: `(1 - t) a + t b`, rounded. Pictures of other sizes give `a`.
pub fn mix(a: &Rgb8, b: &Rgb8, t: f64) -> Rgb8 {
    if (a.w, a.h, a.c) != (b.w, b.h, b.c) {
        return a.clone();
    }
    let t = t.clamp(0.0, 1.0);
    let data = a
        .data
        .iter()
        .zip(&b.data)
        .map(|(&x, &y)| (f64::from(x) * (1.0 - t) + f64::from(y) * t).round().clamp(0.0, 255.0) as u8)
        .collect();
    Rgb8::from_vec(a.w, a.h, a.c, data)
}

/// Joins the end of the video to its start when the loop check of the picture would fail. `tail` is the last
/// frames of the video (the check's last 5 s) and `head` its first second, as the check takes them; the fixed
/// frames are written back into `tail`.
///
/// A one-off jump in the tail (a cut that looks like the video starting over early) is spread over the frames
/// before it, each blended a little more into the frame after the jump, until no step is more than 3 times
/// normal. Then, if the last frame still does not flow into the first, the last frames are blended more and
/// more into frame 0 (6, 10, 15, 24, 36, 60, 90 or 120 of them, the fewest that pass). `None` when the check passes already
/// or cannot compare the frames (it then says why).
pub fn join_loop_picture(tail: &mut [Rgb8], head: &[Rgb8]) -> Option<String> {
    join_loop_picture_at(tail, head, FPS)
}

/// [`join_loop_picture`] for frames drawn at `fps` frames a second (30 or 60): the spreads and blends cover as
/// much time as at 30.
pub fn join_loop_picture_at(tail: &mut [Rgb8], head: &[Rgb8], fps: usize) -> Option<String> {
    let k = per(fps);
    let loop_picture = |tail: &[Rgb8], head: &[Rgb8]| loop_picture_at(tail, head, fps, LEAST_DRAWN);
    let r = loop_picture(tail, head);
    if r.pass || !r.numbers.contains_key("fails") || head.is_empty() || tail.len() < 2 {
        return None;
    }
    let mut parts = Vec::new();
    // the one-off jumps, spread out
    let st = steps(tail, head);
    let normal = median(&st).max(LEAST_DRAWN);
    let ntail = tail.len() - 1;
    let big: Vec<(usize, f64)> = st
        .iter()
        .enumerate()
        .map(|(i, s)| (i, s / normal))
        .filter(|&(_, q)| q > 4.0)
        .collect();
    let recurring = |q: f64| big.iter().filter(|&&(_, q2)| q / 1.6 <= q2 && q2 <= q * 1.6).count() >= 3;
    let jumps: Vec<(usize, f64)> = big
        .iter()
        .copied()
        .filter(|&(i, q)| i < ntail && q > 6.0 && !recurring(q))
        .collect();
    for &(i, q) in &jumps {
        let w = (((q / 3.0).ceil() as usize).clamp(2, 20) * k).min(i + 1);
        let after = tail[i + 1].clone();
        for j in 1..=w {
            let at = i + 1 - j;
            tail[at] = mix(&tail[at], &after, (w + 1 - j) as f64 / (w + 1) as f64);
        }
        parts.push(format!(
            "a jump {:.2} s before the end spread over {w} frames",
            (tail.len() - i - 1) as f64 / fps as f64
        ));
    }
    if !loop_picture(tail, head).pass {
        let before: Vec<Rgb8> = tail.to_vec();
        let n = tail.len();
        let mut used = 0;
        for m in [6usize, 10, 15, 24, 36, 60, 90, 120] {
            let m = (m * k).min(n);
            tail.clone_from_slice(&before);
            for j in 0..m {
                let at = n - m + j;
                tail[at] = mix(&before[at], &head[0], (j + 1) as f64 / (m + 1) as f64);
            }
            used = m;
            if loop_picture(tail, head).pass {
                break;
            }
        }
        parts.push(format!("the last {used} frames blended into the first frame"));
    }
    Some(format!(
        "The loop point of the picture was joined automatically before the render ({}).",
        parts.join(", and ")
    ))
}

/// The picture fixes on the frames the checks drew (`kept`, from [`crate::checks::pre_render_keeping`]): the loop
/// point joined ([`join_loop_picture`]) when `loop_picture` failed. The check is run again on the fixed frames and
/// its result replaced in `results`. Gives what was fixed and every frame that changed, by number: the video must
/// show those instead of drawing them again.
pub fn fix_frames(
    results: &mut [CheckResult],
    kept: &mut Kept,
    nf: usize,
    fps: usize,
) -> (Vec<Fixed>, BTreeMap<usize, Rgb8>) {
    let mut fixes = Vec::new();
    let mut changed = BTreeMap::new();
    let failed = |results: &[CheckResult], name: &str| results.iter().any(|r| r.name == name && !r.pass);
    let frames = |kept: &Kept, range: std::ops::Range<usize>| -> Option<Vec<Rgb8>> {
        range.map(|f| kept.get(&f).map(|(img, _)| img.clone())).collect()
    };
    let put = |kept: &mut Kept, changed: &mut BTreeMap<usize, Rgb8>, f: usize, img: Rgb8| {
        if let Some(held) = kept.get_mut(&f)
            && held.0 != img
        {
            held.0 = img.clone();
            changed.insert(f, img);
        }
    };
    let nt = ((TAIL_S_PICTURE * fps as f64) as usize).min(nf);
    let nh = ((HEAD_S_PICTURE * fps as f64) as usize).min(nf);
    if failed(results, "loop_picture")
        && let (Some(mut tail), Some(head)) = (frames(kept, nf - nt..nf), frames(kept, 0..nh))
        && let Some(note) = join_loop_picture_at(&mut tail, &head, fps)
    {
        let r = loop_picture_at(&tail, &head, fps, LEAST_DRAWN);
        for (j, img) in tail.into_iter().enumerate() {
            put(kept, &mut changed, nf - nt + j, img);
        }
        replace(results, r);
        fixes.push(Fixed::new("loop_picture", note));
    }
    (fixes, changed)
}

/// `results` with the result of the same check replaced by `r`.
fn replace(results: &mut [CheckResult], r: CheckResult) {
    if let Some(old) = results.iter_mut().find(|old| old.name == r.name) {
        *old = r;
    }
}

/// Keeps a run of frames under the flash rule as they are given, in order: a frame that would make a second hold
/// more than `limit` flashes (as [`crate::checks::flash`] counts them over the frames given so far) is softened
/// toward the frame before it (half, then more), so the flash becomes a fade. A run that keeps to the rule
/// already comes out exactly as it went in.
pub struct FlashGuard {
    limit: usize,
    /// The frames a second (30 or 60).
    fps: usize,
    /// The last five frames given out, with their luminance.
    last: VecDeque<(Rgb8, Gray32)>,
    /// The transitions so far (`(frame, sign)`, runs of one sign merged), as `analyse` makes them.
    events: Vec<(usize, i32)>,
    /// The next frame's number in the run.
    i: usize,
    /// The frames that were softened.
    pub softened: usize,
}

impl FlashGuard {
    /// A guard that allows `limit` flashes in any second ([`LIMIT`] is the rule).
    pub fn new(limit: usize) -> FlashGuard {
        FlashGuard::new_at(limit, FPS)
    }

    /// [`FlashGuard::new`] for frames drawn at `fps` frames a second (30 or 60).
    pub fn new_at(limit: usize, fps: usize) -> FlashGuard {
        FlashGuard {
            limit,
            fps,
            last: VecDeque::with_capacity(5 * per(fps) + 1),
            events: Vec::new(),
            i: 0,
            softened: 0,
        }
    }

    /// A guard for the rule: [`LIMIT`] flashes in any second.
    pub fn rule() -> FlashGuard {
        FlashGuard::new(LIMIT)
    }

    /// [`FlashGuard::rule`] for frames drawn at `fps` frames a second (30 or 60).
    pub fn rule_at(fps: usize) -> FlashGuard {
        FlashGuard::new_at(LIMIT, fps)
    }

    /// The next frame as it is to be shown: `img` itself, or `img` softened toward the frame before.
    pub fn pass(&mut self, img: Rgb8) -> Rgb8 {
        let lum = rel_lum(&img);
        let (area, sign) = self.measure(&lum);
        if self.allows(area, sign) || self.last.is_empty() {
            return self.keep(img, lum, area, sign);
        }
        let prev = self.last.back().map(|(f, _)| f.clone()).unwrap_or_else(|| img.clone());
        self.softened += 1;
        for t in [0.5, 0.7, 0.85] {
            let soft = mix(&img, &prev, t);
            let l = rel_lum(&soft);
            let (a, s) = self.measure(&l);
            if self.allows(a, s) {
                return self.keep(soft, l, a, s);
            }
        }
        // held on the frame before: no new change at all against it
        let l = rel_lum(&prev);
        let (a, s) = self.measure(&l);
        self.keep(prev, l, a, s)
    }

    fn keep(&mut self, img: Rgb8, lum: Gray32, area: f64, sign: i32) -> Rgb8 {
        if area >= AREA {
            merge(&mut self.events, (self.i, sign), 5 * per(self.fps));
        }
        self.i += 1;
        if self.last.len() == 5 * per(self.fps) {
            self.last.pop_front();
        }
        self.last.push_back((img.clone(), lum));
        img
    }

    /// `analyse`'s area and sign of a frame against the up to five frames before it.
    fn measure(&self, lum: &Gray32) -> (f64, i32) {
        let (mut best, mut sg) = (0.0f64, 0);
        for (_, then) in self.last.iter().rev() {
            let (now, then) = (&lum.data, &then.data);
            if now.len() != then.len() || now.is_empty() {
                continue;
            }
            let (mut up, mut dn) = (0usize, 0usize);
            for (&a, &b) in now.iter().zip(then) {
                let d = a - b;
                let dark = a < 0.8f32 || b < 0.8f32;
                if d >= 0.1f32 && dark {
                    up += 1;
                }
                if d <= -0.1f32 && dark {
                    dn += 1;
                }
            }
            let (up, dn) = (up as f64 / now.len() as f64, dn as f64 / now.len() as f64);
            if up > best {
                (best, sg) = (up, 1);
            }
            if dn > best {
                (best, sg) = (dn, -1);
            }
        }
        (best, sg)
    }

    /// Whether a frame with this area and sign keeps every second at or under the limit.
    fn allows(&self, area: f64, sign: i32) -> bool {
        if area < AREA {
            return true;
        }
        let mut ev = self.events.clone();
        merge(&mut ev, (self.i, sign), 5 * per(self.fps));
        worst(&flashes(&ev), self.fps) <= self.limit
    }
}

/// `analyse`'s merge: a transition of the same sign as the last, at most `gap` frames after it (5 at 30 fps),
/// replaces it.
fn merge(ev: &mut Vec<(usize, i32)>, e: (usize, i32), gap: usize) {
    match ev.last_mut() {
        Some(last) if last.1 == e.1 && e.0 - last.0 <= gap => *last = e,
        _ => ev.push(e),
    }
}

/// `analyse`'s flashes: pairs of opposing transitions.
fn flashes(ev: &[(usize, i32)]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut k = 0;
    while k + 1 < ev.len() {
        if ev[k].1 != ev[k + 1].1 {
            out.push(ev[k].0);
            k += 2;
        } else {
            k += 1;
        }
    }
    out
}

/// The most flashes that start within any one second.
fn worst(flashes: &[usize], fps: usize) -> usize {
    flashes
        .iter()
        .map(|&a| flashes.iter().filter(|&&b| a <= b && b < a + fps).count())
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use bf_picture::ring::FrameReport;
    use bf_picture::ui::DrawLog;
    use bf_sound::heard;

    use super::*;
    use crate::checks::flash;
    use crate::checks::{band, band_of, check_frames, levels, loop_picture};

    fn plain(v: u8) -> Rgb8 {
        Rgb8::filled(8, 8, &[v, v, v])
    }

    #[test]
    fn the_guard_leaves_a_calm_run_alone() {
        let mut g = FlashGuard::rule();
        for f in 0..90 {
            let img = plain((f % 40) as u8 + 60);
            assert_eq!(g.pass(img.clone()), img);
        }
        assert_eq!(g.softened, 0);
    }

    #[test]
    fn the_guard_softens_a_strobe_until_it_passes() {
        let frames: Vec<Rgb8> = (0..90).map(|f| plain(if f % 4 < 2 { 0 } else { 255 })).collect();
        let before: Vec<Gray32> = frames.iter().map(rel_lum).collect();
        assert!(!flash(&before).pass);
        let mut g = FlashGuard::rule();
        let out: Vec<Rgb8> = frames.into_iter().map(|f| g.pass(f)).collect();
        let after: Vec<Gray32> = out.iter().map(rel_lum).collect();
        let r = flash(&after);
        assert!(r.pass, "{}", r.summary);
        assert!(g.softened > 0);
    }

    #[test]
    fn a_seam_that_jumps_is_blended_into_frame_0() {
        // a slow drift that ends far from where it starts
        let mut tail: Vec<Rgb8> = (0..150).map(|f| plain(130 + (f / 10) as u8)).collect();
        let head: Vec<Rgb8> = (0..30).map(|f| plain(100 + (f / 10) as u8)).collect();
        assert!(!loop_picture(&tail, &head).pass);
        let note = join_loop_picture(&mut tail, &head).expect("a fix");
        let r = loop_picture(&tail, &head);
        assert!(r.pass, "{} / {note}", r.summary);
    }

    /// The frames given to the encoder are held to the kit's half a level: 2 levels over the loop of an ending that
    /// stands still are a jump there and are joined, though the finished file's check would take them for the encoder's
    /// noise.
    #[test]
    fn a_small_step_of_a_still_ending_is_joined_before_the_encoder() {
        for fps in [30, 60] {
            let nf = 61 * fps;
            let draw = |f: usize| (plain(if f < nf / 2 { 100 } else { 102 }), DrawLog::new());
            let (frames, ()) = check_frames(&draw, nf, fps as u32, 2, &AtomicBool::new(false), || Some(())).unwrap();
            let mut results = vec![frames.loop_picture];
            assert!(!results[0].pass, "at {fps}: {}", results[0].summary);
            let mut kept: Kept = ((0..fps).chain(nf - 5 * fps..nf))
                .map(|f| (f, (draw(f).0, FrameReport::default())))
                .collect();
            let (fixes, changed) = fix_frames(&mut results, &mut kept, nf, fps);
            assert!(results[0].pass && fixes.len() == 1, "at {fps}: {}", results[0].summary);
            assert!(
                !changed.is_empty() && changed.keys().all(|&f| f >= nf - fps),
                "at {fps}"
            );
        }
    }

    #[test]
    fn a_one_off_cut_is_spread_out() {
        let mut tail: Vec<Rgb8> = (0..150)
            .map(|f| plain(if f < 100 { 100 } else { 160 } + (f % 2) as u8))
            .collect();
        let head: Vec<Rgb8> = (0..30).map(|f| plain(160 + (f % 2) as u8)).collect();
        assert!(!loop_picture(&tail, &head).pass);
        join_loop_picture(&mut tail, &head).expect("a fix");
        let r = loop_picture(&tail, &head);
        assert!(r.pass, "{}", r.summary);
    }

    fn tone(n: usize, hz: f64, amp: f64) -> Vec<[f64; 2]> {
        (0..n)
            .map(|i| {
                let v = amp * dmath::sin(std::f64::consts::TAU * hz * i as f64 / SRF);
                [v, v]
            })
            .collect()
    }

    #[test]
    fn a_fighter_under_the_bed_is_lifted_until_it_passes() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        let n = 12 * 48_000;
        let mut stems = std::collections::BTreeMap::new();
        stems.insert("flute".to_string(), tone(n, 1000.0, 0.2));
        stems.insert("trombone".to_string(), tone(n, 200.0, 0.05));
        let bed: Vec<[f64; 2]> = tone(n, 1100.0, 0.1)
            .iter()
            .zip(tone(n, 220.0, 0.1))
            .map(|(a, b)| [a[0] + b[0], a[1] + b[1]])
            .collect();
        stems.insert("drums".to_string(), bed);
        let mut st = Soundtrack {
            master: vec![[0.0, 0.0]; n],
            stems,
        };
        let plan = BandPlan {
            sounds: [
                ("flute".to_string(), (600.0, 3200.0)),
                ("trombone".to_string(), (70.0, 700.0)),
            ],
            bed_buses: vec!["drums".to_string(), "fx".to_string()],
            composed: false,
            floor: 0.0,
        };
        let sounds = [("flute", (600.0, 3200.0)), ("trombone", (70.0, 700.0))];
        assert!(!band(&st, &show, sounds, &["drums", "fx"]).pass);
        let flute = st.stems["flute"].clone();
        let note = lift_fighters(&mut st, &show, &plan).expect("a lift");
        let r = band(&st, &show, sounds, &["drums", "fx"]);
        assert!(r.pass, "{} / {note}", r.summary);
        assert!(
            note.contains("the TROMBONE by up to") && !note.contains("FLUTE"),
            "{note}"
        );
        // the fighter that was above the bed is not touched, and the master got the same lift
        assert_eq!(st.stems["flute"], flute);
        assert!(st.master.iter().any(|f| f[0] != 0.0));
        // a passing soundtrack is left alone
        assert!(lift_fighters(&mut st, &show, &plan).is_none());
    }

    /// A fighter so far under the bed that the most it may be lifted is not enough (here 20 dB under): the music
    /// is turned down under it as well, until the check passes.
    #[test]
    fn a_fighter_far_under_the_bed_is_lifted_and_the_music_turned_down() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        let n = 12 * 48_000;
        let mut stems = std::collections::BTreeMap::new();
        stems.insert("flute".to_string(), tone(n, 1000.0, 0.2));
        stems.insert("trombone".to_string(), tone(n, 200.0, 0.01));
        let bed: Vec<[f64; 2]> = tone(n, 1100.0, 0.1)
            .iter()
            .zip(tone(n, 220.0, 0.1))
            .map(|(a, b)| [a[0] + b[0], a[1] + b[1]])
            .collect();
        stems.insert("drums".to_string(), bed);
        let mut st = Soundtrack {
            master: vec![[0.0, 0.0]; n],
            stems,
        };
        let plan = BandPlan {
            sounds: [
                ("flute".to_string(), (600.0, 3200.0)),
                ("trombone".to_string(), (70.0, 700.0)),
            ],
            bed_buses: vec!["drums".to_string(), "fx".to_string()],
            composed: false,
            floor: 0.0,
        };
        let drums = st.stems["drums"].clone();
        let note = lift_fighters(&mut st, &show, &plan).expect("a fix");
        let r = band_of(&st, &show, &plan);
        assert!(r.pass, "{} / {note}", r.summary);
        assert!(
            note.contains("the TROMBONE by up to 12.0 dB") && note.contains("the music was turned down under it"),
            "{note}"
        );
        assert!(st.stems["drums"] != drums);
    }

    /// The fixes ask whether to stop before each of their steps and all through a band check, and the look that says
    /// yes is the last one: nothing goes on after it, and nothing comes of what was done. Told so before the first band
    /// check is done they have not touched the soundtrack; never told so they are [`fix_sound`]'s.
    #[test]
    fn the_fixes_end_at_the_look_that_says_stop() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        // to a second after FIGHT!, the trombone 20 dB under the music there
        let n = ((show.grid.t_fight + 1.0) * SRF) as usize;
        let mut stems = std::collections::BTreeMap::new();
        stems.insert("flute".to_string(), tone(n, 1000.0, 0.2));
        stems.insert("trombone".to_string(), tone(n, 400.0, 0.01));
        stems.insert("drums".to_string(), tone(n, 500.0, 0.1));
        let master = (0..n)
            .map(|i| [stems.values().map(|s| s[i][0]).sum::<f64>(); 2])
            .collect();
        let st = Soundtrack { master, stems };
        // whether `work` came to its end when its `last`th look says stop, and how many looks it took
        let looks = |last: usize, work: &mut dyn FnMut(&dyn Fn() -> bool) -> bool| -> (bool, usize) {
            let asked = std::cell::Cell::new(0);
            let done = work(&|| {
                asked.set(asked.get() + 1);
                asked.get() >= last
            });
            (done, asked.get())
        };
        for composed in [false, true] {
            let plan = BandPlan {
                sounds: [
                    ("flute".to_string(), (600.0, 3200.0)),
                    ("trombone".to_string(), (70.0, 700.0)),
                ],
                bed_buses: vec!["drums".to_string()],
                composed,
                floor: 0.0,
            };
            // a band check is asked about before it starts and before each of its two fighters' five sections; under
            // Classic also before each fighter, since all buses go through a filter for each
            let (done, check) = looks(usize::MAX, &mut |stop| band_of_until(&st, &show, &plan, stop).is_some());
            let least = 1 + 2 * 5 + if composed { 0 } else { 2 };
            assert!(
                done && check >= least,
                "composed {composed}: {check} looks in a band check"
            );
            // the lift's band checks, one before it and one after each of its rounds
            let (_, lift) = looks(usize::MAX, &mut |stop| {
                lift_fighters_until(&mut st.clone(), &show, &plan, stop).is_some()
            });
            assert!(lift >= 2 * check, "composed {composed}: {lift} looks in a lift");

            let (mut fixed, mut fixes) = (st.clone(), None);
            let (_, all) = looks(usize::MAX, &mut |stop| {
                fixes = fix_sound_until(&mut fixed, &show, &plan, stop);
                fixes.is_some()
            });
            let mut plain = st.clone();
            assert_eq!(fixes, Some(fix_sound(&mut plain, &show, &plan)), "composed {composed}");
            assert!(fixed == plain, "composed {composed}: asking changed the sound");
            // then two rounds of the other fixes, the second of which finds nothing, and the loudness, measured before
            // it is set and after, with two looks each time
            let least = lift + 2 + if composed { 4 } else { 0 };
            assert!(all >= least, "composed {composed}: {all} looks, {least} at the least");
            for last in [1, check, check + 1, lift + 1, lift + 2, all] {
                let told = looks(last, &mut |stop| {
                    fixed = st.clone();
                    fix_sound_until(&mut fixed, &show, &plan, stop).is_some()
                });
                assert_eq!(told, (false, last), "composed {composed}: it went on");
                assert_eq!(fixed == st, last <= check, "composed {composed}: after look {last}");
            }
        }
    }

    /// The loudness comes last and scales the step from the end of the sound to its start with it: one that was just
    /// small enough before is a click after, and is joined then.
    #[test]
    fn the_loop_point_is_still_joined_after_the_loudness() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        let n = 12 * 48_000;
        let mut stems = std::collections::BTreeMap::new();
        // the fighters wait a second, as in a video: the band alone is in the first one
        let late = |x: Vec<[f64; 2]>| -> Vec<[f64; 2]> {
            let wait = |(i, f): (usize, [f64; 2])| if i < 48_000 { [0.0, 0.0] } else { f };
            x.into_iter().enumerate().map(wait).collect()
        };
        stems.insert("flute".to_string(), late(tone(n, 1000.0, 0.08)));
        // a little under the band, so there is a fix and the loudness is set again
        stems.insert("trombone".to_string(), late(tone(n, 400.0, 0.06)));
        // a quarter of a cycle over: the end is 0.075 away from the start
        stems.insert("drums".to_string(), tone(n, 300.02, 0.075));
        let master: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let v = stems.values().map(|s| s[i][0]).sum::<f64>();
                [v, v]
            })
            .collect();
        assert!(loop_audio(&as_wav16(&master)).pass);
        let mut st = Soundtrack { master, stems };
        let plan = BandPlan {
            sounds: [
                ("flute".to_string(), (600.0, 3200.0)),
                ("trombone".to_string(), (70.0, 700.0)),
            ],
            bed_buses: vec!["drums".to_string()],
            composed: true,
            floor: 0.0,
        };
        let fixes = fix_sound(&mut st, &show, &plan);
        assert!(fixes.iter().any(|f| f.name == "loudness"), "{fixes:?}");
        let r = loop_audio(&as_wav16(&st.master));
        assert!(r.pass, "{} {fixes:?}", r.summary);
    }

    /// Joining the loop point lowers the last window by a few tenths of a dB, which can take a mix that only just
    /// passed over the limit of the levels: it is evened out then.
    #[test]
    fn a_mix_the_loop_joint_tips_over_is_evened_out_again() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        // the level of each 2 s window, in dB: the one at 12 s is just more than 3 dB below the ending, the one dip
        // allowed, until the ending is a little quieter
        let db = [0.0, 0.0, 0.0, 2.1, 0.0, 0.0, -3.13, 0.0, 0.0, 0.0, 0.0, 0.0];
        let n = db.len() * 2 * 48_000;
        let part = |hz: f64, amp: f64| -> Vec<[f64; 2]> {
            let level = |(i, f): (usize, [f64; 2])| {
                let g = dmath::pow(10.0, db[i / 96_000] / 20.0);
                // the first 20 ms are far quieter than the last
                let g = if i < 960 { g * 0.05 } else { g };
                [f[0] * g, f[1] * g]
            };
            tone(n, hz, amp).into_iter().enumerate().map(level).collect()
        };
        for composed in [false, true] {
            let mut stems = std::collections::BTreeMap::new();
            stems.insert("flute".to_string(), part(1000.0, 0.1));
            stems.insert("trombone".to_string(), part(400.0, 0.1));
            stems.insert("drums".to_string(), part(100.0, 0.02));
            let master: Vec<[f64; 2]> = (0..n)
                .map(|i| {
                    let v = stems.values().map(|s| s[i][0]).sum::<f64>();
                    [v, v]
                })
                .collect();
            let before = levels(&as_wav16(&master));
            assert!(before.pass && before.numbers["dips"] == 1.0, "{}", before.summary);
            let mut st = Soundtrack { master, stems };
            let plan = BandPlan {
                sounds: [
                    ("flute".to_string(), (600.0, 3200.0)),
                    ("trombone".to_string(), (70.0, 700.0)),
                ],
                bed_buses: vec!["drums".to_string()],
                composed,
                floor: 0.0,
            };
            let fixes = fix_sound(&mut st, &show, &plan);
            let names: Vec<&str> = fixes.iter().map(|f| f.name).collect();
            assert!(names.contains(&"loop_audio") && !names.contains(&"band"), "{fixes:?}");
            let wav = as_wav16(&st.master);
            for r in [levels(&wav), loop_audio(&wav)] {
                assert!(r.pass, "composed {composed}: {} {fixes:?}", r.summary);
            }
            // each fix is told once
            let mut once = names.clone();
            once.sort_unstable();
            once.dedup();
            assert_eq!(once.len(), names.len(), "{names:?}");
        }
    }

    /// After an early K.O. (here at 30 s) the fighters are silent and the victory music plays on. It is not music that
    /// covers a fighter: it was turned down by up to 24 dB until 44 s.
    #[test]
    fn the_music_after_an_early_ko_is_left_alone() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut show = Show::new(&rec, &ff).unwrap();
        show.t_ko = 30.0;
        let n = 46 * 48_000;
        let after = |x: Vec<[f64; 2]>| -> Vec<[f64; 2]> {
            let quiet = |(i, f): (usize, [f64; 2])| if i < 30 * 48_000 { f } else { [f[0] * 1e-3, f[1] * 1e-3] };
            x.into_iter().enumerate().map(quiet).collect()
        };
        let mut stems = std::collections::BTreeMap::new();
        stems.insert("flute".to_string(), after(tone(n, 1000.0, 0.2)));
        // under the music before the K.O., so there is something to fix
        stems.insert("trombone".to_string(), after(tone(n, 200.0, 0.05)));
        stems.insert("drums".to_string(), tone(n, 220.0, 0.1));
        let drums = stems["drums"].clone();
        let mut st = Soundtrack {
            master: vec![[0.0, 0.0]; n],
            stems,
        };
        let plan = BandPlan {
            sounds: [
                ("flute".to_string(), (600.0, 3200.0)),
                ("trombone".to_string(), (70.0, 700.0)),
            ],
            bed_buses: vec!["drums".to_string()],
            composed: false,
            floor: 0.0,
        };
        let note = lift_fighters(&mut st, &show, &plan).expect("a lift before the K.O.");
        assert!(
            note.contains("the TROMBONE by up to") && note.contains("and 30 s"),
            "{note}"
        );
        assert_eq!(st.stems["drums"], drums, "the music was turned down: {note}");
    }

    /// Under Classic a theme whose band has a part named as a fighter (the hot jazz band's tuba, under a TUBA) plays
    /// it on the fighter's own bus. Measured against itself the fighter could never pass, however far it was turned
    /// up, and it once stopped a TUBA vs SOUSAPHONE render; the fighter's own bus is no longer part of the bed.
    #[test]
    fn a_band_part_on_a_fighters_bus_is_not_measured_against_it() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        let n = 12 * 48_000;
        let mut stems = std::collections::BTreeMap::new();
        stems.insert("flute".to_string(), tone(n, 1000.0, 0.2));
        stems.insert("trombone".to_string(), tone(n, 200.0, 0.2));
        stems.insert("drums".to_string(), tone(n, 220.0, 0.05));
        let mut st = Soundtrack {
            master: vec![[0.0, 0.0]; n],
            stems,
        };
        let plan = BandPlan {
            sounds: [
                ("flute".to_string(), (600.0, 3200.0)),
                ("trombone".to_string(), (70.0, 700.0)),
            ],
            // the band lists a "trombone" part, and `fx` twice as the Composed beds do
            bed_buses: ["drums", "trombone", "fx", "fx"].map(str::to_string).to_vec(),
            composed: false,
            floor: 0.0,
        };
        assert_eq!(plan.bed(), vec!["drums", "fx"]);
        assert!(band_of(&st, &show, &plan).pass);
        assert!(lift_fighters(&mut st, &show, &plan).is_none());
    }

    /// No check stops a render: one that still fails after its fix is noted and let through, under either
    /// arrangement, whether it measured or not.
    #[test]
    fn a_check_that_still_fails_is_only_noted() {
        let mut rs = vec![
            CheckResult::new(
                "band",
                false,
                "Band: the TUBA is 0.4 dB under the band.".into(),
                &[("x", 1.0)],
            ),
            CheckResult::new("mp4_length", false, "Length: short.".into(), &[]),
            CheckResult::new("levels", true, "Levels: fine.".into(), &[]),
        ];
        crate::checks::never_stop(&mut rs);
        assert!(rs.iter().all(|r| r.pass));
        assert!(
            rs[0].summary.ends_with("so the video was made anyway."),
            "{}",
            rs[0].summary
        );
        assert!(
            rs[1].summary.starts_with("Length: short. This is only noted"),
            "{}",
            rs[1].summary
        );
        assert_eq!(rs[2].summary, "Levels: fine.");
    }

    /// Code review of 2026-11-23, F7: a fighter with no sound bus (it never placed a sound) once made the lift
    /// panic; the band check's own sentence says why it fails instead.
    #[test]
    fn a_fighter_with_no_sound_bus_is_not_lifted() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .unwrap();
        let path = bf_testdata::repo_root().join("studio/fights/flute_vs_trombone.toml");
        let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let show = Show::new(&rec, &ff).unwrap();
        let n = 12 * 48_000;
        let mut stems = std::collections::BTreeMap::new();
        stems.insert("flute".to_string(), tone(n, 1000.0, 0.2));
        stems.insert("drums".to_string(), tone(n, 220.0, 0.1));
        let mut st = Soundtrack {
            master: vec![[0.0, 0.0]; n],
            stems,
        };
        let plan = BandPlan {
            sounds: [
                ("flute".to_string(), (600.0, 3200.0)),
                ("trombone".to_string(), (70.0, 700.0)),
            ],
            bed_buses: vec!["drums".to_string()],
            composed: false,
            floor: 0.0,
        };
        let sounds = [("flute", (600.0, 3200.0)), ("trombone", (70.0, 700.0))];
        assert!(!band(&st, &show, sounds, &["drums"]).pass);
        let before = st.clone();
        assert!(lift_fighters(&mut st, &show, &plan).is_none());
        assert_eq!(st.stems, before.stems);
        assert_eq!(st.master, before.master);
    }

    #[test]
    fn a_click_and_a_step_at_the_loop_point_are_joined() {
        let n = 48_000 * 2;
        let mut x: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let v = 0.3 * dmath::sin(std::f64::consts::TAU * 220.0 * i as f64 / SRF);
                let v = if i > n - 4_800 { v * 0.05 + 0.2 } else { v };
                [v, v]
            })
            .collect();
        assert!(!loop_audio(&as_wav16(&x)).pass);
        let note = join_loop_audio(&mut x).expect("a fix");
        let r = loop_audio(&as_wav16(&x));
        assert!(r.pass, "{} / {note}", r.summary);
        // a passing soundtrack is left alone
        let mut again = x.clone();
        assert!(join_loop_audio(&mut again).is_none());
        assert_eq!(again, x);
    }

    /// A Bar Fight starts with a hit and may end on a thin high note. Raised to the hit's level, that note stands far
    /// higher between its samples than in them: the joint must not leave it over the true peak's bar, nor move the
    /// loudness.
    #[test]
    fn a_bar_fights_joint_stays_under_the_true_peak() {
        let n = 48_000 * 8;
        let mut x: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let turn = std::f64::consts::TAU * i as f64;
                let v = if i < 4_800 {
                    0.8 * dmath::tanh(4.0 * dmath::sin(turn * 220.0 / SRF))
                } else if i < n - 14_400 {
                    0.2 * dmath::sin(turn * 220.0 / SRF)
                } else {
                    // (between two samples every time it is at its highest)
                    0.1 * dmath::sin(turn / 4.0 + std::f64::consts::FRAC_PI_4)
                };
                [v, v]
            })
            .collect();
        loud::to_target(&mut x, &mut [], loud::TARGET, loud::PEAK);
        let mut st = Soundtrack {
            stems: [("own".to_string(), x.clone())].into(),
            master: x,
        };
        let peak = |x: &[[f64; 2]]| heard::db(heard::true_peak(x));
        assert!(!loop_audio(&as_wav16(&st.master)).pass);
        assert!(peak(&st.master) <= loud::PEAK);
        let fixes = fix_bar_sound(&mut st);
        assert_eq!(fixes.iter().map(|f| f.name).collect::<Vec<_>>(), ["loop_audio"]);
        let r = loop_audio(&as_wav16(&st.master));
        assert!(r.pass, "{}", r.summary);
        assert!(peak(&st.master) <= loud::PEAK, "{:.2} dB", peak(&st.master));
        let lufs = heard::integrated(&st.master);
        assert!((lufs - loud::TARGET).abs() <= loud::WITHIN, "{lufs:.2} LUFS");
        // the stems go with it
        let (a, b) = (st.master[3 * 48_000 + 7][0], st.stems["own"][3 * 48_000 + 7][0]);
        assert!((a - b).abs() < 1e-9, "{a} against {b}");
        // a soundtrack that passes is left alone
        let before = st.clone();
        assert!(fix_bar_sound(&mut st).is_empty());
        assert_eq!(st.master, before.master);
    }
}
