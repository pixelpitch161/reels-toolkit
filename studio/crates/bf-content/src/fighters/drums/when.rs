//! When what happens before the bell and after the K.O. in a fight of the DRUMS' second form (the wind-up drummer): the picture (`windup/ends.rs`)
//! draws it and the part (`sound/windup.rs`) plays it, both from here. Times are the video's seconds.

use bf_core::event::Event;

/// Whether the recording has a wind-up drummer on side `k`.
pub(super) fn second_form(events: &[Event], k: usize) -> bool {
    events.iter().any(|e| e.kind == "dk_ready" && e.who() == Some(k))
}

/// How long a jerk of its key takes, on each word of the count.
pub(super) const JERK: f64 = 0.3;

/// Seconds it takes to the middle of the ring once the K.O.'s freeze is over.
const WALK: f64 = 1.5;

/// The first beat at or after `t`.
fn beat_from(t: f64, beat: f64) -> f64 {
    (t / beat - 1e-6).ceil() * beat
}

/// It has won: what is left of the enemy is flat, and becomes the ride cymbal of its kit.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Won {
    /// It is in the middle of the ring.
    pub there: f64,
    /// Its tail flips the flat enemy up; it lands on its stand, ting.
    pub flip: f64,
    pub on: f64,
    /// The strokes on it: when, and how loud (1 the beat, less the notes between). The last ones come slower and slower.
    pub strokes: Vec<(f64, f64)>,
    /// The tiny one claps along under the hat, on 2 and 4.
    pub claps: Vec<f64>,
    /// It begins to run down; stands still; opens one eye.
    pub slows: f64,
    pub stops: f64,
    pub eye: f64,
}

/// When it has won with the hit-stop over at `t_hs`; `beat` is a beat's length, `t_glide` the time both leave for their corners.
pub(super) fn won(t_hs: f64, beat: f64, t_glide: f64) -> Won {
    let there = beat_from(t_hs + WALK - 0.1, beat);
    let mut w = Won {
        there,
        flip: there + beat,
        on: there + 2.0 * beat,
        ..Won::default()
    };
    // it needs three beats at the end to run down in
    let n = ((t_glide - 0.2 - w.on) / beat).floor();
    let play = (n - 5.0).max(0.0);
    w.slows = w.on + (2.0 + play) * beat;
    let mut b = 2.0;
    while b < 2.0 + play - 1e-6 {
        let at = w.on + b * beat;
        w.strokes.push((at, 1.0));
        if (b as i64) % 2 == 1 {
            // ting, ting-ka ting
            w.strokes.push((at + 0.667 * beat, 0.6));
            w.claps.push(at);
        }
        b += 1.0;
    }
    if play >= 1.0 {
        for (off, loud) in [(0.0, 0.9), (0.8, 0.7), (1.9, 0.5)] {
            w.strokes.push((w.slows + off * beat, loud));
        }
    }
    w.stops = w.slows + 2.2 * beat;
    w.eye = (t_glide - 0.55).max(w.stops + 0.1);
    w
}

/// It has lost: it bursts open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Lost {
    /// The spring jumps out of it.
    pub spring: f64,
    /// Its key drops off, and has rolled round and falls over.
    pub rolls: f64,
    pub falls: f64,
    /// The hat lifts, and the tiny one looks at us; claps once; is at the key; drags it off until then.
    pub lifts: f64,
    pub clap: f64,
    pub grabs: f64,
    pub gone: f64,
}

/// When it has lost.
pub(super) fn lost(t_hs: f64, beat: f64, t_glide: f64) -> Lost {
    let spring = beat_from(t_hs + 0.15, beat);
    // (all of it has to be over before both leave for their corners)
    let room = ((t_glide - spring) / beat).max(6.0);
    let fit = (room / 15.0).min(1.0);
    let at = |b: f64| spring + b * fit * beat;
    Lost {
        spring,
        rolls: at(1.0),
        falls: at(5.0),
        lifts: at(6.0),
        clap: at(8.0),
        grabs: at(10.0),
        gone: at(15.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_endings_fit_into_any_time_there_is() {
        for left in [5.0, 7.5, 12.0, 20.0] {
            for beat in [0.36, 0.42, 0.5] {
                let (hs, glide) = (30.0, 30.0 + left);
                let w = won(hs, beat, glide);
                assert!(
                    w.there > hs && w.flip < w.on && w.on < w.stops && w.stops < w.eye,
                    "{w:?}"
                );
                assert!(w.strokes.windows(2).all(|p| p[0].0 < p[1].0), "{w:?}");
                assert!(w.strokes.iter().all(|s| s.0 < w.stops + 1e-6), "{w:?}");
                let l = lost(hs, beat, glide);
                assert!(
                    l.spring < l.rolls && l.rolls < l.falls && l.lifts < l.clap && l.gone <= glide + 1.0,
                    "{l:?}"
                );
            }
        }
    }
}
