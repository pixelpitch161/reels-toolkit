//! SWEET DREAMS' sounds: the trill that everything drowns in, and then the enemy, swung by the leg, playing a tune
//! everybody knows on five giant bars, each note in its own voice.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::music::player::loudest;

use super::super::bars;
use super::{Desk, Dip, noises, seed_at, when};

/// A tune for the dream: what the five bars (lowest first) sound, in half steps over home. When it is struck and on
/// which bar is the fight's own (`bf_sim::brain::vibraphone::dream::TUNE_OF`): another tune is another table there and
/// another constant here.
struct Tune {
    bars: &'static [i32],
    /// The two notes nobody plays light up by themselves: is there the least of a sound to it?
    glints: bool,
}

/// "Shave and a Haircut": 8 5 5 6 5, a gap in which 7 and 1 light up, 7, 1.
const SHAVE: Tune = Tune {
    bars: &[0, 7, 9, 11, 12],
    glints: true,
};
/// The one in reserve, a countdown: eight struck eighths falling from 8 to 2, a gap, and the ONE. (Its bars are the
/// whole scale.)
#[allow(dead_code)]
const COUNTDOWN: Tune = Tune {
    bars: &[0, 2, 4, 5, 7, 9, 11, 12],
    glints: false,
};
/// The tune it plays.
const TUNE: Tune = SHAVE;

/// Beats from the start: the trill has everything to itself, and the first note is struck (so that the trill ends).
const DROWNED: f64 = 3.4;
const FIRST: f64 = 4.0;
/// What is left of the band under the tune.
const PILLOW: f64 = 0.16;
/// The gap begins: every bar is stopped.
const STILL: f64 = 8.0;
/// How many notes there are; the last one ends it.
const NOTES: i64 = 7;

/// How far the dream is moved from C, half steps: home is the key's own, the one nearest C4.
pub(super) fn moved(key_pc: i32) -> f64 {
    f64::from((key_pc + 6).rem_euclid(12) - 6)
}

/// The start, the beat, and the end if something broke it off.
fn times(of: &[&Event]) -> Option<(f64, f64, f64)> {
    let e = of.first()?;
    Some((e.f(3), e.f(4), when(of, &["vd_end"]).unwrap_or(f64::MAX)))
}

/// The band goes under, as if heard through a pillow, is gone altogether in the gap, and is back with the last note.
/// (Under the notes it is never quite gone: the mix sets every fighter against the band it plays over
/// ([`bf_sound::polish`]), and against no band at all both of them would come out too loud and be turned down for the
/// whole fight.)
pub(super) fn dips(of: &[&Event], beat: f64, t_ko: f64) -> Vec<Dip> {
    let Some((t0, _, end)) = times(of) else {
        return Vec::new();
    };
    let last = of.iter().find(|e| e.kind == "vd_blow" && e.i(3) == NOTES - 1);
    let z = last.map_or(end, |e| e.t).min(end).min(t_ko);
    let a = t0 + 0.4 * beat;
    if z <= a {
        return Vec::new();
    }
    let mut out = vec![Dip {
        a,
        z: z - 0.004,
        to: PILLOW,
        go: (DROWNED - 0.4) * beat,
        back: 0.1,
    }];
    let gap = (t0 + (STILL - 0.12) * beat, (t0 + (STILL + 2.98) * beat).min(z));
    if gap.1 > gap.0 {
        out.push(Dip {
            a: gap.0,
            z: gap.1 - 0.004,
            to: 0.0,
            go: 0.1,
            back: 0.02,
        });
    }
    out
}

/// The trill, from a standing motor into the waves.
pub(super) fn fall_asleep(d: &mut Desk, of: &[&Event]) -> Result<(), MusicError> {
    if let Some((t0, beat, end)) = times(of) {
        let by = moved(d.ctx.harmony.key_pc);
        let x = bars::shimmer_at(by, FIRST * beat, 0.25 * beat);
        d.say_until(x, t0, 1.25, end, 0.05);
    }
    Ok(())
}

/// In which octave the enemy's voice has the whole tune (from `home` to its octave), half steps from where the bars
/// are: the nearest one, or the one that sticks out the least.
fn octave(home: f64, (lo, hi): (i32, i32)) -> f64 {
    let out = |by: f64| {
        let (a, b) = (home + by, home + by + 12.0);
        (f64::from(lo) - a).max(0.0) + (b - f64::from(hi)).max(0.0)
    };
    (0..=5)
        .flat_map(|k| [-12.0 * f64::from(k), 12.0 * f64::from(k)])
        .fold(0.0, |best, by| if out(by) < out(best) - 1e-9 { by } else { best })
}

/// What is heard inside the dream: the pop, the seven blows, the two lights, the flight's end.
pub(super) fn play(d: &mut Desk, of: &[&Event], enemy: usize) -> Result<(), MusicError> {
    let Some((t0, beat, end)) = times(of) else {
        return Ok(());
    };
    let home = 60.0 + moved(d.ctx.harmony.key_pc);
    let note = |bar: i64| home + f64::from(TUNE.bars[(bar.max(0) as usize).min(TUNE.bars.len() - 1)]);
    let foe = d.ctx.bus_of(&d.ctx.show.names[enemy]);
    let pp = d.ctx.cfg[enemy].pp.clone();
    let up = octave(home, d.ctx.voices[enemy].register());
    let blows: Vec<&&Event> = of.iter().filter(|e| e.kind == "vd_blow").collect();
    for (j, e) in blows.iter().enumerate() {
        let (t, bar, last) = (e.t, note(e.i(4)), e.i(3) == NOTES - 1);
        let next = blows.get(j + 1).map_or(f64::MAX, |n| n.t);
        let still = if t < t0 + STILL * beat {
            t0 + (STILL - 0.12) * beat
        } else {
            f64::MAX
        };
        // the bar rings until the next one, or until every bar is stopped; the last one as long as it likes
        let ring = (next - t)
            .min(still - t)
            .min(if last { 2.6 * beat } else { 0.95 * beat });
        let stop = end.max(t + 0.1);
        if last {
            let x = bars::smack_on(&[bar, bar + 7.0, bar + 12.0], 0.95, 0.6);
            d.say(x, t, 2.3);
            d.say(bars::step(bar, 0.9, ring), t, 1.9);
            d.fx(noises::wool(0.8, seed_at(t)), t, 0.3);
        } else {
            d.say_until(bars::step(bar, 0.85, ring), t, 1.45, stop, 0.03);
        }
        // the one it is struck with: a knock, and its own voice on the note
        d.fx(noises::knock(0.6, seed_at(t)), t, 0.24);
        let dur = (0.82 * ring).clamp(0.08, 1.6);
        let x = d.ctx.note(&pp, bar + up, round(dur), round(dur + 0.35), 0.9)?.to_vec();
        let x = noises::upto(x, stop - t, 0.03);
        // (a drum's voice is all blow and no note: as loud as a singer's it would bury the bar that has the tune)
        let sings = (loudest(&x, 0.3) / loudest(&x, 0.05).max(1e-9)).clamp(0.0, 1.0);
        d.say_on(&foe, x, t, (0.7 + 1.2 * sings) * if last { 1.35 } else { 1.0 }, -d.pan);
    }
    for e in of {
        let t = e.t;
        match e.kind.as_str() {
            "vd_pop" => {
                d.fx(noises::bubble(230.0, 0.1), t, 0.4);
                d.say(bars::dead(home + 7.0, 0.6), t, 0.7);
            }
            "vd_light" if TUNE.glints => {
                d.say_until(bars::chord(&[note(e.i(3))], 0.2, 0.7 * beat, 0.0), t, 0.13, end, 0.05);
            }
            _ => {}
        }
    }
    Ok(())
}

/// To a hundredth of a second, as the voices keep their notes.
fn round(x: f64) -> f64 {
    bf_core::py::round_nd(x, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_the_keys_own_near_c4() {
        for pc in 0..12 {
            let home = 60.0 + moved(pc);
            assert!(
                (54.0..=65.0).contains(&home) && (home as i32).rem_euclid(12) == pc,
                "{pc}: {home}"
            );
        }
    }

    /// The enemy plays the tune where its instrument has it: as near the bars as it can.
    #[test]
    fn the_enemy_plays_in_its_own_register() {
        for (register, up) in [((55, 88), 0.0), ((40, 65), -12.0), ((72, 100), 12.0), ((28, 50), -24.0)] {
            assert_eq!(octave(62.0, register), up, "{register:?}");
        }
        // a drum with hardly a register: the nearest
        assert!(octave(62.0, (36, 40)).abs() <= 36.0);
    }

    /// Both tunes end at home, and nothing in them is over its octave.
    #[test]
    fn both_tunes_fit_their_bars() {
        for t in [SHAVE, COUNTDOWN] {
            assert!(t.bars[0] == 0 && t.bars.last() == Some(&12) && t.bars.is_sorted());
        }
    }
}
