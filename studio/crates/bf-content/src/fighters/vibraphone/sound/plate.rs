//! VIBE CHECK's sounds: three long notes of the bow, the sand, the sheet going up under the enemy, and what it thinks of it.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::synth;

use super::super::bars;
use super::{BACK, Desk, Dip, noises, seed_at, when};

/// The lowest home of its bowed notes: the 5 on it is C5 at most, where a bowed bar still sings.
const LOW: i32 = 54;
/// What is left of the band under a stroke of the bow, and under the verdict.
const BOW: f64 = 0.38;
const VERDICT: f64 = 0.35;
/// How long the figure stands still in the sand before the sheet goes up, beats.
const STANDS: f64 = 0.35;
/// Beats from the start in which the sand writes the verdict (the picture's), and one of its strokes.
const WRITES: (f64, f64) = (7.6, 9.7);

/// The band gives way to every stroke, and to the verdict.
pub(super) fn dips(of: &[&Event], beat: f64, t_ko: f64) -> Vec<Dip> {
    let end = when(of, &["vp_end"]).unwrap_or(t_ko).min(t_ko);
    let mut out = Vec::new();
    for e in of {
        let (a, z) = match e.kind.as_str() {
            // (and the sheet has its first moment to itself)
            "vb_bow" => (e.f(4), e.f(6) + 0.05),
            "vp_verdict" => (e.t - 0.2 * beat, e.t + 0.95 * beat),
            _ => continue,
        };
        let z = z.min(end) - 0.004;
        if z > a {
            let to = if e.kind == "vp_verdict" { VERDICT } else { BOW };
            out.push(Dip {
                a,
                z,
                to,
                go: 0.12,
                back: BACK,
            });
        }
    }
    out
}

/// One VIBE CHECK, from the thrown sand to the verdict.
pub(super) fn play(d: &mut Desk, of: &[&Event]) -> Result<(), MusicError> {
    let Some(start) = of.first() else {
        return Ok(());
    };
    let beat = d.beat;
    let t0 = start.f(3);
    let end = when(of, &["vp_end"]).unwrap_or(f64::MAX);
    // a handful of sand on the sheet
    d.fx_until(noises::sand(1.1 * beat, 0.9, seed_at(t0)), t0 + 0.1 * beat, 0.12, end);
    let s = d.scale(t0, LOW)?;
    d.say(noises::deeper(&bars::dead(s.at(1), 0.7)), t0, 0.9);

    let mut note: Option<f64> = None;
    let mut iron: Option<f64> = None;
    for (j, e) in of.iter().enumerate() {
        let t = e.t;
        let seed = seed_at(t);
        match e.kind.as_str() {
            "vb_bow" => {
                let i = e.i(3).clamp(0, 2) as usize;
                let (a, up) = (e.f(4), e.f(6));
                let long = (up - a).max(0.3);
                // 5, 3, 1: each the next tone down, in the chord it goes up on
                let m = match note {
                    None => d.scale(up, LOW)?.at(5),
                    Some(m) => d.lower(up, m)?,
                };
                note = Some(m);
                let slip = of[j..]
                    .iter()
                    .take_while(|n| n.kind != "vp_heave")
                    .find(|n| n.kind == "vp_slip")
                    .map_or(f64::MAX, |n| n.t);
                let fade = if slip < up { 0.012 } else { 0.25 };
                let stop = slip.min(up + 0.7 * beat).min(end);
                d.say_until(bars::bowed(m, long), a, [1.5, 1.6, 1.7][i], stop, fade);
                let hiss = noises::sand(long, 1.0 - STANDS * beat / long, seed);
                d.fx_until(hiss, a, [0.1, 0.12, 0.14][i], slip.min(end));
            }
            // off its string: a fourth down and gone, half as loud as the note it was
            "vp_slip" => {
                let m = note.unwrap_or(66.0) + 12.0;
                let m = if m > 81.0 { m - 12.0 } else { m };
                d.fx(noises::screech(m, 0.24, seed), t, 0.17);
            }
            "vp_heave" => {
                let i = e.i(3).clamp(0, 2) as usize;
                // the sheet: a tone of the chord down there, lower every time, bigger every time
                let h = &d.ctx.harmony;
                let under = iron.map_or(45, |m| m as i32 - 2);
                let tones = h.chord_tones(24, under.max(26), h.chord_at(t)).map_err(super::bad)?;
                let m = tones.last().map_or(f64::from(under), |m| f64::from(*m));
                iron = Some(m);
                let size = [0.55, 0.8, 1.0][i];
                d.fx(noises::sheet(synth::mtof(m), size, seed), t, [0.6, 0.68, 0.76][i]);
                // the sand on it jumps
                d.fx(noises::sand(0.3, 0.8, seed + 1), t, 0.09);
                if e.i(4) == 0 {
                    // thrown: it comes down half a beat later
                    d.fx(noises::wool(1.0, seed + 2), t + 0.5 * beat, 0.32);
                    d.fx(noises::blow(0.25, 130.0, 48.0, seed), t + 0.5 * beat, 0.24);
                }
            }
            "vp_verdict" => verdict(d, t, e.i(3), end)?,
            _ => {}
        }
    }
    // the sand writes it down
    let (a, z) = (t0 + WRITES.0 * beat, t0 + WRITES.1 * beat);
    if when(of, &["vp_heave"]).is_some() && end > a {
        d.fx_until(noises::writing(z - a, 0.25 * beat, seed_at(a)), a, 0.075, end);
    }
    Ok(())
}

/// GOOD and OK go up, BAD and NO VIBES go down.
fn verdict(d: &mut Desk, t: f64, passed: i64, end: f64) -> Result<(), MusicError> {
    let s = d.scale(t, LOW)?;
    let (beat, home) = (d.beat, s.at(1));
    let half = 0.5 * beat;
    if passed >= 2 {
        d.fx(noises::mm_hm(home - 5.0, home, half), t, 0.4);
        let (notes, ring) = if passed >= 3 {
            (vec![home, s.at(3), s.at(5), s.at(6)], 2.6)
        } else {
            (vec![home, s.at(5)], 1.4)
        };
        d.say(bars::chord(&notes, 0.6, ring * beat, bars::MOTOR), t + beat, 1.25);
    } else {
        d.fx(noises::nuh_uh(home, home - 5.0, half), t, 0.4);
        if passed == 1 {
            // two low bars that rub
            let x = bars::chord(&[home, home + 1.0], 0.5, 0.8 * beat, 0.0);
            d.say_until(x, t + 1.5 * beat, 0.8, end + 0.5 * beat, 0.1);
        } else {
            d.say(bars::dead(home, 0.5), t + 1.5 * beat, 0.6);
        }
    }
    Ok(())
}
