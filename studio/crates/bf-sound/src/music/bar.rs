//! Bar Fight's score (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): the music under a match of
//! two-bar turns, and nothing else (no sound effects).
//!
//! The content crate tells the sound about a match as a [`BarScore`], made from the match's turn log (this crate
//! knows nothing of the Bar Fight engine). What plays:
//!
//! - **the opening** (the first bar, under the line-up card): the band's groove, and the turn order, one note per ball
//!   in its side's instrument, then VS by both sides (the composer writes those); its first sounds start
//!   [`SEAM_IN`] in, so nothing starts where the video loops;
//! - **each turn**, two bars: the band keeps its groove through the aim bar and the hit bar, and plays one plain kick
//!   and snare on every hit, friendly fire too. A special's aim bar is stop time instead (hi-hat only), the band
//!   crashes back in on the one and hits with each of the special's hits; the shooter's whole side plays its tune
//!   together, the fanfare. Only the shooter's side plays in a turn;
//! - **a pop** rests the band's groove for a beat and rings like glass (the bed's [`Bed::pop`] chimes), and **a low
//!   sting** marks the moment a side unlocks its low special; the hits, the band's hits and the sting sound through a
//!   rest;
//! - **the K.O.** tape-stops the music; two bars of victory by the whole winning side follow, then the opening groove
//!   up to the last bar, which builds into the opening as boxing's last bar does, so the video loops.
//!
//! The band's part is [`Bed::play_bar_fight`], which the layered beds of the Composed arrangement play
//! (`music/layers.rs`); the sides' parts are Composer 2's written score ([`MusicCtx::written`]), which
//! [`player`] plays as it does in boxing. [`score_bar`] puts the two together.
//!
//! Stage Dive's score is its own ([`crate::music::dive`]); it takes the glass and the tape stop from here.

use crate::mix::Mix;
use crate::music::{MusicCtx, MusicError, player};
use crate::score::MIX_ROOM;
use crate::synth;
use crate::traits::{Bed, Sound};

/// How long the music takes to sink into silence at the K.O., seconds: the tape stop of the classic beds.
pub const TAPE_STOP: f64 = 0.42;

/// Where the video loops nothing starts: a sound struck on sample 0 begins with a step that the end of the loop
/// does not lead into, a click at the seam. The opening bar's first sounds, the band's and the sides', start this
/// far in, seconds, as boxing's title card starts its first name 4 ms in.
pub const SEAM_IN: f64 = 0.004;

/// A Bar Fight match as its score reads it. Bars count from 0: the opening is bar 0, turn `n` aims in bar `2n - 1`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarScore {
    /// A bar, in seconds: the match's clock, which the show's grid must have.
    pub bar: f64,
    /// The bars of the video.
    pub n_bars: usize,
    /// The turn order the opening plays: each ball's side (0 or 1), in the order the balls take their turns, the
    /// opening side first.
    pub lineup: Vec<u8>,
    /// The turns, in order.
    pub turns: Vec<BarTurn>,
    /// The K.O.: when, in seconds, and the winning side.
    pub ko: Option<(f64, u8)>,
    /// The first of the two victory bars after the K.O.
    pub victory: Option<usize>,
}

/// One turn of a [`BarScore`]: its aim bar and the hit bar after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarTurn {
    /// The shooter's side, 0 or 1: the only side that plays in the turn.
    pub side: u8,
    /// The bar it aims in; its shot's hits land in the next.
    pub aim_bar: usize,
    /// The shooter fired a special: its aim bar is stop time, the band hits with each hit and the whole side plays.
    pub special: bool,
    /// When each of its shot's hits lands, in seconds, in order (friendly fire too).
    pub hits: Vec<f64>,
    /// When each ball the turn pops pops, in seconds.
    pub pops: Vec<f64>,
    /// When a side (either) unlocked its low special in the turn, if one did.
    pub low_sting: Option<f64>,
    /// The turn's place on the technique ramp, 0 to 1: how cool the shooter's riffs are, never how busy.
    pub ramp: f64,
}

impl BarTurn {
    /// The bar its shot's hits land in.
    pub fn hit_bar(&self) -> usize {
        self.aim_bar + 1
    }
}

/// The score of a Bar Fight: the band's part ([`Bed::play_bar_fight`]) under the sides' written turns, the opening
/// and the fanfares ([`player::play_written`]), each side's level window as in boxing ([`player::level_buses`]), the
/// sides' music tape-stopped at the K.O. as the band's is, then the winning side's victory ([`player::play_solo`]).
/// Music only: none of [`crate::score::score`]'s sound effects (no title card, no crowd, no doors, no pieces).
///
/// # Errors
/// The bed has no Bar Fight (a classic bed), `sounds` are not the two sides in order, the K.O. names a side that is
/// not 0 or 1, or a hook of the bed or of a part fails.
pub fn score_bar(ctx: &MusicCtx, bed: &dyn Bed, sounds: [&dyn Sound; 2], score: &BarScore) -> Result<Mix, MusicError> {
    const H: &str = "bar fight";
    for (k, s) in sounds.iter().enumerate() {
        if s.k() != k {
            return Err(MusicError::new(
                H,
                format!("part {k} plays side {}: the parts go side A first", s.k()),
            ));
        }
    }
    let winner = match score.ko {
        Some((_, w)) if w > 1 => {
            return Err(MusicError::new(H, format!("the K.O. names side {w}, not 0 or 1")));
        }
        Some((t, w)) => Some((t, usize::from(w))),
        None => None,
    };
    let mut mix = Mix::new(ctx.show.grid.dur + MIX_ROOM);
    if ctx.composed_on() {
        mix = mix.soft_ends();
    }
    bed.play_bar_fight(ctx, &mut mix, score)?;
    player::play_written(ctx, sounds, &mut mix)?;
    mix.settle();
    player::level_buses(ctx, sounds, &mut mix);
    if let Some((t_ko, win)) = winner {
        // the sides' music stops with the band's
        for s in sounds {
            let bus = s.bus(ctx);
            if let Some(x) = mix.bus(&bus).filter(|x| fits_tape_stop(x, t_ko)) {
                let stopped = synth::tape_stop(x, t_ko, TAPE_STOP);
                *mix.bus_mut(&bus) = stopped;
            }
        }
        player::play_solo(ctx, sounds[win], &mut mix)?;
        mix.settle();
    }
    Ok(mix)
}

/// The glass a pop (or the end of a Stage Dive's fall) rings on the effects bus, from the bed's [`Bed::pop`] chimes, and its gain:
/// `A.chime(p_lo, 0.5) + A.chime(p_hi, 0.5) * 0.5`, as the loser's pop in boxing.
pub fn glass_of(bed: &dyn Bed) -> (Vec<f64>, f64) {
    let (lo, hi, gain) = bed.pop();
    let glass = synth::chime(lo, 0.5)
        .iter()
        .zip(synth::chime(hi, 0.5))
        .map(|(l, h)| l + h * 0.5)
        .collect();
    (glass, gain)
}

/// Whether a tape stop at `t` fits in the bus `x` ([`synth::tape_stop`] panics where it would run past the end).
pub fn fits_tape_stop(x: &[[f64; 2]], t: f64) -> bool {
    t >= 0.0 && (t + TAPE_STOP) * crate::SRF + 2.0 < x.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::testkit::{TestBed, context, episode};
    use crate::traits::BaseSound;

    /// A score of one turn, no K.O.
    fn one_turn(bar: f64, n_bars: usize) -> BarScore {
        BarScore {
            bar,
            n_bars,
            lineup: vec![0, 1],
            turns: vec![BarTurn {
                side: 0,
                aim_bar: 1,
                ..BarTurn::default()
            }],
            ..BarScore::default()
        }
    }

    /// A band that plays boxing only is refused in plain words, never a panic; so are parts out of order.
    #[test]
    fn a_classic_band_has_no_bar_fight() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let grid = &ctx.show.grid;
        let score = one_turn(grid.bar, grid.n_bars);
        let bed = TestBed::new((2.0, 0.5, 0.2));
        let (a, b) = (BaseSound { k: 0 }, BaseSound { k: 1 });
        let said = score_bar(&ctx, &bed, [&a, &b], &score)
            .expect_err("a classic band")
            .to_string();
        assert!(said.contains("Bar Fight"), "{said}");
        let said = score_bar(&ctx, &bed, [&b, &a], &score)
            .expect_err("out of order")
            .to_string();
        assert!(said.contains("side A first"), "{said}");
    }
}
