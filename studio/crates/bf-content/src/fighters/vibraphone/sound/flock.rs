//! COUNTING SHEEP's sounds: a boing a beat, each lower and rounder than the last, and then something that does not boing.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::synth;

use super::super::bars;
use super::{BACK, Desk, Dip, HOME, LOWEST, noises, seed_at, when};

/// What is left of the band while the wolf hangs in the air.
const HANG: f64 = 0.28;

/// The wolf's leap: when it leaves the ground, and when it bites (or was to).
fn leap(of: &[&Event]) -> Option<(f64, f64)> {
    let jump = of.iter().find(|e| e.kind == "vs_jump" && e.i(4) == 1)?;
    let bite = when(of, &["vs_bite"]).or_else(|| when(of, &["vs_end"]));
    Some((jump.f(7), bite.unwrap_or(jump.f(8)).max(jump.f(7))))
}

/// The band thins out under the wolf, and is back after its bite.
pub(super) fn dips(of: &[&Event], beat: f64, t_ko: f64) -> Vec<Dip> {
    let hang = leap(of).map(|(a, z)| Dip {
        a: a + 0.1 * beat,
        z: z.min(t_ko) - 0.004,
        to: HANG,
        go: 0.6 * beat,
        back: BACK,
    });
    // (and a little room for every boing)
    let heads = of.iter().filter(|e| e.kind == "vs_boing").map(|e| Dip {
        a: e.t - 0.03,
        z: e.t + 0.04,
        to: 0.62,
        go: 0.03,
        back: BACK,
    });
    hang.filter(|d| d.z > d.a).into_iter().chain(heads).collect()
}

/// One COUNTING SHEEP, from the first woolly step to the pat.
pub(super) fn play(d: &mut Desk, of: &[&Event]) -> Result<(), MusicError> {
    let Some(start) = of.first() else {
        return Ok(());
    };
    let beat = d.beat;
    let t0 = start.f(3);
    let end = when(of, &["vs_end"]).unwrap_or(f64::MAX);
    // they trot up: three soft steps
    let s = d.scale(t0, HOME)?;
    for (i, step) in [5, 3, 5].into_iter().enumerate() {
        d.say(bars::slipper(s.at(step)), t0 + 0.25 * beat * i as f64, 0.6);
    }
    // 5 3 1 on the heads: one sheep, one note, always under the one before
    let first = if start.i(4) >= 3 { 5 } else { 3 };
    let mut last: Option<f64> = None;
    let mut heads = 0;
    for e in of {
        let t = e.t;
        match e.kind.as_str() {
            "vs_boing" => {
                let note = next(d, t, last, first)?;
                last = Some(note);
                let round = [5200.0, 2300.0, 1300.0, 900.0][heads.min(3)];
                heads += 1;
                d.say(synth::lp(&bars::boing(note), round, 2), t, 1.7);
                d.fx(noises::wool(0.3 + 0.2 * heads as f64, seed_at(t)), t, 0.2);
            }
            // on the floor beside it: no spring in it at all
            "vs_dud" => {
                let note = next(d, t, last, first)?;
                last = Some(note);
                d.say(bars::dead(note, 0.4), t, 1.0);
                d.fx(noises::wool(0.6, seed_at(t)), t, 0.42);
            }
            "vs_shorn" => {
                let s = d.scale(t, HOME)?;
                d.fx(noises::baa(s.at(5)), t, 0.24);
                d.fx(synth::whoosh(0.12, 900.0, 2600.0, true, seed_at(t)), t, 0.25);
            }
            "vs_bite" => {
                if e.i(5) == 1 {
                    d.fx(noises::snap(f64::from(LOWEST)), t, 0.85);
                    let s = d.scale(t, HOME)?;
                    d.say(noises::deeper(&bars::dead(s.at(1), 0.9)), t, 2.2);
                } else {
                    // its teeth in the air, and its face
                    let s = d.scale(t, HOME)?;
                    d.fx(noises::snap(f64::from(LOWEST)), t, 0.36);
                    d.say(bars::sag(s.at(1), 0.6, 0.6 * beat), t + 0.5 * beat, 0.8);
                }
            }
            "vs_shake" => {
                let long = 0.36 * beat;
                d.fx_until(noises::growl(f64::from(LOWEST), long), t, 0.48, end);
                d.fx(noises::wool(0.7, seed_at(t)), t, 0.26);
            }
            // home with it: a trot on two bars
            "vb_fetch" => {
                let (a, z) = (e.f(7), e.f(8));
                let s = d.scale(a, HOME)?;
                let n = (((z - a) / (0.25 * beat)).round().clamp(1.0, 8.0)) as usize;
                for i in 0..n {
                    let at = a + (z - a) * i as f64 / n as f64;
                    if at < end {
                        d.say(bars::slipper(s.at([1, 2][i % 2])), at, 0.6);
                    }
                }
            }
            "vs_drop" => {
                let s = d.scale(t, HOME)?;
                d.say(bars::step(s.at(3), 0.5, 0.5 * beat), t, 0.75);
                d.say(bars::step(s.at(1), 0.5, 0.9 * beat), t + 0.5 * beat, 0.75);
                d.fx(noises::wool(0.8, seed_at(t)), t, 0.24);
            }
            // good dog
            "vs_pat" => {
                let s = d.scale(t, HOME)?;
                for i in 0..2 {
                    let at = t + 0.25 * beat * f64::from(i);
                    d.fx(noises::wool(0.1, seed_at(at)), at, 0.16);
                }
                d.fx(noises::arf(s.at(5)), t + 0.5 * beat, 0.34);
            }
            _ => {}
        }
    }
    if let Some((a, z)) = leap(of) {
        // one chord, held, while its motor runs down; and under it something that is no sheep
        let h = &d.ctx.harmony;
        let mut notes: Vec<f64> = h
            .chord_tones(HOME, HOME + 14, h.chord_at(z.min(d.t_ko)))
            .map_err(super::bad)?
            .into_iter()
            .map(f64::from)
            .collect();
        notes.truncate(4);
        let long = (z - a).max(0.2);
        d.say_until(bars::hold(&notes, long + 0.2, 6.0), a, 0.95, z.min(end), 0.02);
        let from = a + 0.35 * beat;
        if z - from > 0.1 {
            d.fx_until(noises::growl(f64::from(LOWEST), z - from), from, 0.42, z.min(end));
        }
    }
    Ok(())
}

/// The next head's note at `t`: the `first` step of the scale, and from then on the next tone of the chord down.
fn next(d: &Desk, t: f64, last: Option<f64>, first: usize) -> Result<f64, MusicError> {
    match last {
        None => Ok(d.scale(t, HOME)?.at(first)),
        Some(m) => d.lower(t, m),
    }
}
