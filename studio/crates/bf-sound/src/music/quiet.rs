//! How far the band gives way to the attacks of a boxing fight (Aedan, Dec 25, 2026: "too many of the attacks cut out the
//! rest of the music. [...] They can cut out music sometimes, or some of the instruments of the music, but right now it's
//! too much").
//!
//! Every fighter's part writes its attacks as if it were the only one to ask for silence, and nearly all of them do. So
//! nobody turns the band down itself: the score holds the band's buses while the parts play ([`Mix::hold`]), what they ask
//! ([`Mix::gives_way`]) gathers for the whole fight, and here it is granted ([`grant`]):
//!
//! - **as a rule the band plays on**, only a little softer under the attack ([`ON`]);
//! - **now and then some of it steps out**: under a long quiet moment the drums and the bass go on and the others are out,
//!   for two bars at the most ([`PART`]) and not again for a while ([`PART_APART`]);
//! - **rarely all of it does**: [`STOPS`] times a fight at the most, for the last beat or so ([`STOP`]) of its longest
//!   silences, right before the blow they lead up to.
//!
//! What is asked after the K.O. is granted as it is: the ending is the winner's.

use std::collections::BTreeMap;

use crate::SRF;
use crate::mix::Mix;

/// What is left of the band under an attack that wants silence, as a rule: the drums and the bass, and the others.
pub const ON: [f64; 2] = [0.8, 0.62];
/// How long some of the band may step out, beats, and how long it is all there before that happens again.
pub const PART: f64 = 8.0;
pub const PART_APART: f64 = 16.0;
/// A quiet moment is long from here on, beats: a shorter one is a breath, and the band plays through it.
const LONG: f64 = 2.0;
/// How often in a fight the whole band may stop, for how many beats at the most, and how far apart, beats.
pub const STOPS: usize = 2;
pub const STOP: f64 = 1.5;
const STOPS_APART: f64 = 16.0;
/// A silence shorter than this is none, seconds.
const LEAST: f64 = 0.12;
/// Quieter than this somebody asks the band to step back; quieter than that, to be silent.
const BACK: f64 = 0.5;
const SILENT: f64 = 0.15;
/// How long it takes from one of the three to another, seconds.
const TURN: f64 = 0.03;
/// How finely the asked gains are looked at, frames.
const STEP: usize = 48;

/// A stretch, seconds.
pub type Span = (f64, f64);

/// Where the band does more than play on, by what was asked of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Granted {
    /// Only the drums and the bass play.
    pub parts: Vec<Span>,
    /// Nobody plays.
    pub stops: Vec<Span>,
}

impl Granted {
    /// What is granted of the gains `asked`, one every [`STEP`] frames, in a fight whose beat is `beat` seconds, up to its
    /// K.O. at `ko`.
    fn of(asked: &[f64], beat: f64, ko: f64) -> Granted {
        let every = STEP as f64 / SRF;
        let mut silent = under(asked, SILENT, every);
        silent.iter_mut().for_each(|s| s.1 = s.1.min(ko));
        silent.retain(|s| s.1 - s.0 >= LEAST);
        // the longest are the great moments of the fight
        silent.sort_by(|a, b| (b.1 - b.0).total_cmp(&(a.1 - a.0)).then(a.0.total_cmp(&b.0)));
        let mut stops: Vec<Span> = Vec::new();
        for (a, z) in silent {
            let s = (a.max(z - STOP * beat), z);
            if stops.len() < STOPS && stops.iter().all(|o| apart(*o, s) >= STOPS_APART * beat) {
                stops.push(s);
            }
        }
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut parts: Vec<Span> = Vec::new();
        for (a, z) in under(asked, BACK, every) {
            let z = z.min(ko);
            let rested = parts.last().is_none_or(|p| a - p.1 >= PART_APART * beat);
            if z - a >= LONG * beat && rested {
                parts.push((a, z.min(a + PART * beat)));
            }
        }
        Granted { parts, stops }
    }
}

/// How far the stretches `a` and `b` lie apart.
fn apart(a: Span, b: Span) -> f64 {
    (b.0 - a.1).max(a.0 - b.1)
}

/// The stretches in which `gains`, one every `every` seconds, stay under `level`.
fn under(gains: &[f64], level: f64, every: f64) -> Vec<Span> {
    let mut out = Vec::new();
    let mut from = None;
    for (i, g) in gains.iter().chain([&1.0]).enumerate() {
        match (from, *g < level) {
            (None, true) => from = Some(i),
            (Some(a), false) => {
                out.push((a as f64 * every, i as f64 * every));
                from = None;
            }
            _ => {}
        }
    }
    out
}

/// 1 inside of `spans`, 0 outside, straight from one to the other over [`TURN`] (on the inside).
fn inside(spans: &[Span], t: f64) -> f64 {
    spans
        .iter()
        .map(|&(a, z)| ((t - a) / TURN).min((z - t) / TURN).clamp(0.0, 1.0))
        .fold(0.0, f64::max)
}

/// Lets the buses of `mix` that are held go ([`Mix::let_go`]) and turns each down by as much of what was asked of it as is
/// granted (see the module notes). `rhythm` are the buses of the drums and the bass, `beat` the fight's beat and `ko` its
/// K.O., seconds.
pub fn grant(mix: &mut Mix, rhythm: &[&str], beat: f64, ko: f64) -> Granted {
    let asked: BTreeMap<String, Vec<[f64; 2]>> = mix.let_go();
    let n = asked.values().map(Vec::len).max().unwrap_or(0);
    // what the band as a whole is asked: as much as the one of it that is asked the most
    let band: Vec<f64> = (0..n)
        .step_by(STEP)
        .map(|i| {
            asked
                .values()
                .filter_map(|x| x.get(i))
                .map(|g| g[0])
                .fold(1.0, f64::min)
        })
        .collect();
    let granted = Granted::of(&band, beat, ko);
    for (name, gains) in asked {
        let plays = rhythm.contains(&name.as_str());
        let on = ON[usize::from(!plays)];
        let bus = mix.bus_mut(&name);
        for (i, (f, g)) in bus.iter_mut().zip(gains).enumerate() {
            if g == [1.0; 2] {
                continue;
            }
            let t = i as f64 / SRF;
            let mut least = if t < ko { on } else { 0.0 };
            if !plays {
                least *= 1.0 - inside(&granted.parts, t);
            }
            least *= 1.0 - inside(&granted.stops, t);
            for c in 0..2 {
                f[c] *= least + (1.0 - least) * g[c];
            }
        }
    }
    granted
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEAT: f64 = 0.5;

    /// A band of ones on `drums` and `strings`, 60 s long, that is asked to be silent (0) in each of `asked`; what it is
    /// granted, and the band's gains then.
    fn asked(spans: &[Span], ko: f64) -> (Granted, impl Fn(&str, f64) -> f64) {
        let mut mix = Mix::new(60.0);
        for bus in ["drums", "strings"] {
            mix.bus_mut(bus).iter_mut().for_each(|f| *f = [1.0; 2]);
        }
        mix.hold(["drums", "strings"]);
        for bus in ["drums", "strings"] {
            let x = mix.gives_way(bus);
            for &(a, z) in spans {
                x[(a * SRF) as usize..(z * SRF) as usize]
                    .iter_mut()
                    .for_each(|f| *f = [0.0; 2]);
            }
        }
        let granted = grant(&mut mix, &["drums"], BEAT, ko);
        (granted, move |bus: &str, t: f64| {
            mix.bus(bus).unwrap()[(t * SRF) as usize][0]
        })
    }

    /// A band asked to be silent under every attack plays on under nearly all of them: it stops twice, for a beat and a
    /// half each, and its drums alone go on now and then.
    #[test]
    fn the_band_plays_on_under_most_attacks() {
        // an attack of three seconds every five
        let spans: Vec<Span> = (1..11)
            .map(|i| (5.0 * f64::from(i), 5.0 * f64::from(i) + 3.0))
            .collect();
        let (granted, gain) = asked(&spans, 55.0);
        assert_eq!(granted.stops.len(), STOPS);
        assert!(granted.stops.iter().all(|s| s.1 - s.0 <= STOP * BEAT + 1e-9));
        for two in granted.parts.windows(2) {
            assert!(two[1].0 - two[0].1 >= PART_APART * BEAT);
        }
        let every = |bus: &str, below: f64| -> f64 {
            let quiet = (0..5500).filter(|i| gain(bus, f64::from(*i) / 100.0) < below).count();
            quiet as f64 / 100.0
        };
        assert!(
            every("drums", 0.5) <= 2.0 * STOP * BEAT,
            "{} s without drums",
            every("drums", 0.5)
        );
        assert!(
            every("strings", 0.5) <= 14.0,
            "{} s without strings",
            every("strings", 0.5)
        );
        assert!(every("strings", 0.5) >= 3.0, "nothing ever steps out");
    }

    /// Nobody asks: nothing changes. After the K.O. the band gives all it is asked.
    #[test]
    fn it_gives_only_what_is_asked_and_all_of_it_after_the_ko() {
        let (granted, gain) = asked(&[], 40.0);
        assert_eq!(granted, Granted::default());
        assert!((0..60).all(|t| gain("strings", f64::from(t)) == 1.0));
        let (_, gain) = asked(&[(45.0, 50.0)], 40.0);
        assert_eq!(
            (gain("drums", 47.0), gain("strings", 47.0), gain("drums", 52.0)),
            (0.0, 0.0, 1.0)
        );
    }
}
