//! When everything happens in the two endings of the OPHICLEIDE's second form, in beats: the picture draws it and the
//! sound plays it, both from here.
//!
//! How much time there is: a fight is meant to end 49 to 53 s into the video of 61 s. The loser's pieces fly home on
//! `grid.t_reassemble`, two bars before the end, so after the latest of those K.O.s it has 10 beats (at 140 a minute)
//! to lose in, and the winner, whose name comes 1.3 s after the K.O., has 8. The joke of each ending is over by then; if
//! there is even less, [`loss`] and [`win`] give a clock that runs faster, so that it still is. More time (a short fight
//! leaves 25 s) is left empty: the snake lies there.

use bf_core::py::round_half_even;
use bf_core::show::Show;

/// It has lost. Beats from the end of the hit-stop (`show.t_hs`).
pub mod lost {
    /// It rears up, and all its keys spring open.
    pub const REARS: f64 = 0.0;
    /// It flops on its back, exactly as when it played dead: the first of the same three notes.
    pub const FLOPS: f64 = 1.0;
    /// From one of the three notes to the next (as when it played dead).
    pub const NOTE: f64 = 0.5;
    /// Here the eye opened when it played dead. Everybody waits for it. It stays shut.
    pub const EYE: f64 = FLOPS + 1.5;
    /// One key lifts.
    pub const LIFTS: f64 = 5.0;
    /// It falls shut again.
    pub const SHUTS: f64 = 6.0;
    /// The note that was missing when it played dead, at last, very softly; the ball's light begins to go out.
    pub const LAST: f64 = 7.0;
    /// The note and the light are gone.
    pub const DARK: f64 = 9.0;
}

/// It has won. Beats from its name (`WINS!`, 1.3 s after the K.O., on the sixteenth).
pub mod won {
    /// A silver cup drops in front of it.
    pub const CUP: f64 = 0.0;
    /// It looks left, right, and at us.
    pub const LOOKS: [f64; 3] = [1.0, 1.5, 2.0];
    /// Nothing, from here until it swallows.
    pub const NOTHING: f64 = 2.5;
    /// It swallows the cup whole.
    pub const GULPS: f64 = 3.0;
    /// The lump with two handles sets off down its body.
    pub const LUMP: f64 = 4.0;
    /// How many keys the lump pops up on its way, and from one to the next.
    pub const KEYS: usize = 11;
    pub const KEY: f64 = 0.25;
    /// The lump has come to the ball, and stops: the last of the keys.
    pub const STOPS: f64 = LUMP + KEY * (KEYS - 1) as f64;
    /// Nothing again.
    pub const NOTHING_AGAIN: f64 = 7.0;
    /// One hiccup.
    pub const HICCUP: f64 = 7.5;
    /// The hiccup is over: whatever comes after this is only a bow.
    pub const OVER: f64 = 8.0;
    /// Its last note, held; it lies down round its ball.
    pub const RESTS: f64 = 8.0;
    /// The last note is over.
    pub const ENDS: f64 = 10.0;

    /// When the lump pops up key `i` (0 the one next to the head).
    pub fn key(i: usize) -> f64 {
        LUMP + KEY * i as f64
    }
}

/// The time of an ending: `beat` seconds each of its beats, from `t0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub t0: f64,
    pub beat: f64,
}

impl Clock {
    /// The clock from `t0` on beats of `beat` seconds, or as much faster as it takes to have done `needs` of them by `by`.
    fn fitted(t0: f64, beat: f64, needs: f64, by: f64) -> Clock {
        let room = ((by - t0) / (needs * beat)).clamp(0.2, 1.0);
        Clock { t0, beat: beat * room }
    }

    /// Beat `b`, in seconds of the video.
    pub fn at(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// How many beats of it have gone at `t`.
    pub fn beats(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }
}

/// The clock of [`lost`].
pub fn loss(show: &Show) -> Clock {
    Clock::fitted(show.t_hs, show.grid.beat, lost::DARK, show.grid.t_reassemble)
}

/// The clock of [`won`].
pub fn win(show: &Show) -> Clock {
    let s16 = show.grid.s16;
    let name = round_half_even((show.t_ko + 1.3) / s16) * s16;
    Clock::fitted(name, show.grid.beat, won::OVER, show.grid.t_reassemble)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_endings_are_in_order() {
        use lost::*;
        assert!([REARS, FLOPS, FLOPS + 2.0 * NOTE, EYE, LIFTS, SHUTS, LAST, DARK].is_sorted());
        let w = [
            won::CUP,
            won::LOOKS[0],
            won::LOOKS[1],
            won::LOOKS[2],
            won::NOTHING,
            won::GULPS,
            won::LUMP,
            won::STOPS,
            won::NOTHING_AGAIN,
            won::HICCUP,
            won::OVER,
            won::RESTS,
            won::ENDS,
        ];
        assert!(w.is_sorted());
        assert_eq!(won::key(won::KEYS - 1), won::STOPS);
    }

    /// At 140 beats a minute, after the latest K.O. a fight is meant to have (53 s) and after a much later one.
    #[test]
    fn an_ending_is_over_when_the_pieces_fly_home() {
        let beat = 61.0 / 144.0;
        let by = 34.0 * 4.0 * beat;
        for (t0, needs) in [
            (53.35, lost::DARK),
            (54.3, won::OVER),
            (56.0, won::OVER),
            (30.0, lost::DARK),
        ] {
            let c = Clock::fitted(t0, beat, needs, by);
            assert!(c.at(needs) <= by + 1e-9, "{t0}: {} s", c.at(needs));
            assert!((c.beats(c.at(3.0)) - 3.0).abs() < 1e-9);
        }
        assert_eq!(
            Clock::fitted(53.35, beat, lost::DARK, by).beat,
            beat,
            "no hurry in time"
        );
        assert!(Clock::fitted(54.3, beat, won::OVER, by).beat > 0.95 * beat);
    }
}
