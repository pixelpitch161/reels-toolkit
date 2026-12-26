//! SLEEPWALK's sounds: a road of notes, a tune on somebody else's feet, a breath, and the note that was missing.

use bf_core::dmath;
use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::synth;

use super::super::bars;
use super::super::draw::rnd;
use super::{BACK, Desk, Dip, HOME, noises, seed_at, when};

/// The tunes of the road, by the steps of the scale: every one stops a note short, and the SMACK is that note. A walk of
/// fewer hops plays the last notes. (The picture's bars are as long as these notes are low: `road/lane.rs` has the same
/// table.)
const TUNES: [[usize; 4]; 5] = [[5, 4, 3, 2], [3, 6, 5, 2], [8, 5, 6, 5], [5, 1, 2, 7], [1, 2, 3, 5]];

/// Beats from the road's start: the cap leaves the mallet, and lands (`bf_sim::brain::vibraphone`).
const FLICK: f64 = 0.5;
const LAND: f64 = 1.0;
/// How long the last step rings before the breath, beats.
const LAST: f64 = 0.2;
/// What is left of the band in that breath.
const BREATH: f64 = 0.25;

/// Which way the club comes round (the events' code).
const GOLF: i64 = 1;
const NAIL: i64 = 2;

/// The tune of a road, `walked` roads after the first that somebody walked: the first one teaches, then a verse of
/// four, x x y x, over and over, drawn from the fight's `seed`.
pub(super) fn tune(seed: u64, walked: usize) -> [usize; 4] {
    let x = (rnd(seed, 1) * 5.0) as usize % 5;
    let y = (x + 1 + (rnd(seed, 2) * 4.0) as usize % 4) % 5;
    let verse = [x, x, y, x];
    TUNES[if walked == 0 { 0 } else { verse[(walked - 1) % 4] }]
}

/// The note of bar `i` (0 is the last one walked on, before the club).
fn note_of(tune: &[usize; 4], i: usize) -> usize {
    if i < 4 { tune[3 - i] } else { 7 }
}

/// When the attack was broken off, or the sleeper woke.
fn broken(of: &[&Event]) -> Option<f64> {
    when(of, &["vb_wake", "vb_off"])
}

/// When the last hop lands, and when the club comes round, by what the catch says.
fn walk(of: &[&Event], beat: f64) -> Option<(f64, f64)> {
    let catch = of.iter().find(|e| e.kind == "vb_catch")?;
    let ts = catch.f(8);
    let still = if catch.i(7) == 0 { 0.5 } else { 1.0 };
    let last = of.iter().rfind(|e| e.kind == "vb_step").map(|e| e.t);
    let planned = ts - still * beat;
    // (every hop landed: the last one as it fell; or the walk was broken off before)
    Some((last.map_or(planned, |t| t.max(planned)).min(ts), ts))
}

/// The band steps back a little for the tune of the walk, holds its breath before the SMACK and before the one it gives
/// itself, and lets the ropes and the tiptoes be heard.
pub(super) fn dips(of: &[&Event], beat: f64, t_ko: f64) -> Vec<Dip> {
    let mut out = Vec::new();
    if let Some((last, ts)) = walk(of, beat) {
        let z = broken(of).unwrap_or(ts).min(ts).min(t_ko);
        let a = last + LAST * beat;
        if let Some(first) = when(of, &["vb_step"]) {
            out.push(Dip {
                a: first - 0.05,
                z: a.min(z).max(first),
                to: 0.7,
                go: 0.05,
                back: 0.05,
            });
        }
        if z > a {
            out.push(Dip {
                a,
                z: z - 0.004,
                to: BREATH,
                go: 0.05,
                back: BACK,
            });
        }
    }
    // (and a little room for the ropes)
    if let Some(e) = of.iter().find(|e| e.kind == "vb_slam") {
        out.push(Dip {
            a: e.t - 0.03,
            z: e.t + 0.05,
            to: 0.62,
            go: 0.03,
            back: BACK,
        });
    }
    // (it is on tiptoe, and so is the band)
    if let Some(a) = when(of, &["vb_tip"]) {
        let z = when(of, &["vb_jab", "vb_off"]).unwrap_or(t_ko).min(t_ko);
        out.push(Dip {
            a: a - 0.08,
            z: (z - 0.004).max(a),
            to: 0.6,
            go: 0.08,
            back: 0.03,
        });
    }
    if let (Some(a), Some(z)) = (when(of, &["vb_wake"]), when(of, &["vb_bonk"])) {
        out.push(Dip {
            a,
            z: z.min(t_ko) - 0.004,
            to: 0.3,
            go: 0.03,
            back: BACK,
        });
    }
    out
}

/// One road, from its first bar to whatever ends it.
pub(super) fn play(d: &mut Desk, of: &[&Event], tune: [usize; 4]) -> Result<(), MusicError> {
    let Some(road) = of.first() else {
        return Ok(());
    };
    let beat = d.beat;
    let (t0, bars_n) = (road.f(3), road.i(8).clamp(1, 5) as usize);
    let walk = walk(of, beat);
    let gone = broken(of).unwrap_or(f64::MAX);
    // the whole tune in the chord of the note it is on its way to
    let s = d.scale(walk.map_or(t0 + 3.0 * beat, |w| w.1), HOME)?;

    // the bars, one a 16th, each a clack with a little of its own note
    let every = (0.75 / (bars_n - 1).max(1) as f64).min(0.25) * beat;
    for i in 0..bars_n {
        let t = t0 + i as f64 * every;
        if t < gone {
            d.say(bars::road_bar(s.at(note_of(&tune, i)), 0.5), t, 0.55);
        }
    }
    let caught = walk.is_some();
    // the cap: off the mallet, and down
    let (flick, land) = (t0 + FLICK * beat, t0 + LAND * beat);
    if flick < gone {
        let air = synth::whoosh((0.5 * beat).max(0.08), 420.0, 1500.0, false, seed_at(t0));
        d.fx_until(air, flick, 0.4, land.min(gone));
    }
    if land < gone + 1e-6 {
        d.fx(noises::wool(0.0, seed_at(land)), land, if caught { 0.2 } else { 0.12 });
    }
    if let Some((last, ts)) = walk {
        asleep(d, of, tune, (last, ts), gone);
    }

    for e in of {
        let t = e.t;
        match e.kind.as_str() {
            // a z goes, tiny, and with it a note, each lower: how long it still sleeps can be heard
            "vb_pop" => {
                let left = e.i(3).clamp(0, 4) as usize;
                d.fx(noises::bubble(560.0 + 80.0 * left as f64, 0.045), t, 0.2);
                d.say(bars::choke(s.at([1, 3, 5, 6, 8][left]), 0.5, 0.05), t, 0.6);
            }
            // it hears its own missing note, a half step flat
            "vb_bonk" => {
                d.say(bars::sag(s.at(1), 0.9, 0.9 * beat), t, 1.45);
                d.fx(noises::knock(1.0, seed_at(t)), t, 0.34);
                d.fx(noises::wool(0.0, seed_at(t) + 1), t + 0.25 * beat, 0.2);
                d.fx(noises::breath(0.55 * beat, true, seed_at(t)), t + 0.45 * beat, 0.09);
                d.fx(noises::breath(0.7 * beat, false, seed_at(t)), t + beat, 0.08);
            }
            "vb_smack" => smack(d, e, tune, bars_n)?,
            "vb_slam" => slam(d, t, e.i(5))?,
            "vb_yarn" => {
                let pan = (e.f(6) / 4.0).clamp(-0.5, 0.5);
                d.fx_at(noises::wool(0.2, seed_at(t) + 7), e.f(8), 0.13, pan);
            }
            // its own feet, over its own road to its cap: the tune the other way, and nobody plays home
            "vb_tip" => {
                let i = e.i(3).clamp(0, 4) as usize;
                d.say(bars::slipper(s.at(note_of(&tune, i))), t, 0.7);
            }
            "vb_jab" => {
                let hit = e.i(5) == 1;
                if hit {
                    d.say(bars::dead(s.at(5), 0.75), t, 1.1);
                    d.fx(noises::wool(0.5, seed_at(t)), t, 0.3);
                } else {
                    d.fx(synth::whoosh(0.12, 500.0, 1600.0, true, seed_at(t)), t - 0.03, 0.9);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// The walk: the steps, the sleeper's breath, the club's waggles.
fn asleep(d: &mut Desk, of: &[&Event], tune: [usize; 4], (last, ts): (f64, f64), gone: f64) {
    let beat = d.beat;
    let Some(catch) = of.iter().find(|e| e.kind == "vb_catch") else {
        return;
    };
    let end = ts.min(gone);
    let Ok(s) = d.scale(ts, HOME) else {
        return;
    };
    // in for a beat, out for a beat
    for i in 0..8 {
        let t = catch.t + (0.1 + i as f64) * beat;
        if t < end - 0.1 {
            let x = noises::breath(0.85 * beat, i % 2 == 0, seed_at(t));
            d.fx_until(x, t, 0.075, end);
        }
    }
    // the steps ring, each a little way into the next one (all of them together would be a cluster and no tune), and
    // then nothing does
    let still = (last + LAST * beat).min(end);
    for e in of.iter().filter(|e| e.kind == "vb_step") {
        let hops = e.i(4).clamp(1, 4) as usize;
        let hop = e.i(3).clamp(0, hops as i64 - 1) as usize;
        let ring = (still - e.t).min(if hop + 1 < hops { 0.55 * beat } else { f64::MAX });
        let x = bars::step(s.at(tune[4 - hops + hop]), 0.66, ring.max(0.08));
        d.say_until(x, e.t, 1.2, still + 0.12, 0.05);
    }
    // the club, once more to its place and back: tk, tk; or put down on the head: tok
    let taps: &[(f64, f64)] = match catch.i(7) {
        GOLF => &[(0.64, 0.5), (0.4, 0.42)],
        NAIL => &[(0.76, 0.55)],
        _ => &[],
    };
    for (before, g) in taps {
        let t = ts - before * beat;
        if t < end && t > catch.t {
            d.say(bars::slipper(s.at(1)), t, *g);
            d.fx(noises::knock(0.7, seed_at(t)), t, 0.09);
        }
    }
}

/// The note that was missing.
fn smack(d: &mut Desk, e: &Event, tune: [usize; 4], bars_n: usize) -> Result<(), MusicError> {
    let t = e.t;
    let s = d.scale(t, HOME)?;
    let seed = seed_at(t);
    if e.i(8) == NAIL {
        // into the floor: a dull thump, home struck dead; the note itself comes when the pancake lets go
        d.say(noises::deeper(&bars::dead(s.at(1), 0.9)), t, 2.2);
        d.fx(noises::wool(1.0, seed), t, 0.62);
        d.fx(noises::blow(0.3, 120.0, 46.0, seed), t, 0.45);
        return Ok(());
    }
    // (it rings past the ropes, and is stopped before the song has gone on to another chord)
    let ring = e.f(9).max(t) + 1.1 * d.beat;
    d.say_long(bars::smack_on(&s.home(), 0.95, 0.8), t, 3.2, ring, 0.3);
    d.fx(noises::wool(1.0, seed), t, 0.5);
    d.fx(noises::blow(0.26, 150.0, 52.0, seed), t, 0.3);
    // the bars flip up under it as it flies, from the club outwards: the tune backwards, half as loud
    let (from, to, t1) = ([e.f(3), e.f(4)], [e.f(10), e.f(11)], e.f(9));
    let far = dmath::hypot(to[0] - from[0], to[1] - from[1]).max(0.1);
    let mut was = t;
    for i in 1..bars_n {
        // (its flight slows a little: the time it is over bar i)
        let q = (0.65 * (i as f64 + 0.35) / far).min(1.0);
        let u = (1.3 - (1.69 - 1.2 * q).max(0.0).sqrt()) / 0.6;
        let at = d.ctx.q16(t + (t1 - t) * u);
        if at > was + 0.02 && at < t1 - 0.02 {
            d.say(bars::step(s.at(note_of(&tune, i)), 0.42, 0.16), at, 0.55);
            was = at;
        }
    }
    Ok(())
}

/// The ropes: home an octave down. Or the pancake lets go of the floor, and home comes out of it like rubber.
fn slam(d: &mut Desk, t: f64, swing: i64) -> Result<(), MusicError> {
    let s = d.scale(t, HOME)?;
    if swing == NAIL {
        d.say(noises::deeper(&bars::boing(s.at(1))), t, 2.0);
        d.say(bars::boing(s.at(1)), t + 0.004, 1.2);
        d.fx(noises::bubble(170.0, 0.11), t - 0.02, 0.3);
        return Ok(());
    }
    d.say(noises::deeper(&bars::step(s.at(1), 0.8, 0.22)), t, 2.1);
    d.say(bars::step(s.at(1), 0.6, 0.5), t, 0.9);
    d.fx(noises::wool(0.9, seed_at(t)), t, 0.28);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::event::Value;

    fn ev(t: f64, kind: &str, data: Vec<Value>) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend(data);
        Event {
            t,
            kind: kind.into(),
            fields,
        }
    }

    /// Every tune wants one more note, and it is home: none of them has it last.
    #[test]
    fn no_tune_comes_home_by_itself() {
        for walked in 0..12 {
            for seed in [1, 22, 977] {
                let t = tune(seed, walked);
                assert!(t[3] != 1 && t[3] != 8 && t.iter().all(|s| (1..=8).contains(s)), "{t:?}");
            }
        }
        // the first one teaches; the verse goes x x y x
        assert_eq!(tune(22, 0), [5, 4, 3, 2]);
        let v: Vec<_> = (1..9).map(|w| tune(22, w)).collect();
        assert!(v[0] == v[1] && v[0] == v[3] && v[0] != v[2] && v[..4] == v[4..]);
    }

    /// The band breathes in after the last step and is back on the SMACK; a walk broken off lets it go at once.
    #[test]
    fn the_breath_ends_with_the_smack_or_with_the_walk() {
        let f = Value::Float;
        let catch = ev(
            1.0,
            "vb_catch",
            vec![f(0.0), f(0.0), Value::Int(1), Value::Int(2), Value::Int(1), f(3.0)],
        );
        let step = |t: f64, i: i64| {
            ev(
                t,
                "vb_step",
                vec![Value::Int(i), Value::Int(2), Value::Int(1 - i), f(0.0), f(0.0)],
            )
        };
        let (a, b) = (step(1.75, 0), step(2.0, 1));
        // (the first dip is the walk's own)
        let dip = dips(&[&catch, &a, &b], 1.0, 99.0);
        assert!(dip.len() == 2 && (dip[1].a - 2.2).abs() < 1e-9 && (dip[1].z - 2.996).abs() < 1e-9);
        let wake = ev(2.6, "vb_wake", vec![Value::Int(1), f(0.0), f(0.0)]);
        assert!((dips(&[&catch, &a, &b, &wake], 1.0, 99.0)[1].z - 2.596).abs() < 1e-9);
        let early = ev(1.8, "vb_wake", vec![Value::Int(1), f(0.0), f(0.0)]);
        assert_eq!(dips(&[&catch, &a, &early], 1.0, 99.0).len(), 1);
    }
}
