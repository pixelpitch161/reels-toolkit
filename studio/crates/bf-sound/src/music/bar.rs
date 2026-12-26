//! Bar Fight's score (design `docs/studio/2026-12-17-bar-fight-design.md` section 7, and `r09-sound.md` of the better
//! version): the music under a match of two-bar turns, and nothing else (no sound effects). In a turn-based fight the
//! blow is the event, so the music is written around it.
//!
//! The content crate tells the sound about a match as a [`BarScore`], made from the match's turn log (this crate
//! knows nothing of the Bar Fight engine), and its composer hands over what the two sides' instruments strike at the
//! blows as [`Strikes`]. What plays:
//!
//! - **0:00**: the build of the video's last bar lands on the blow of a kit and both sides' chord; then the turn order,
//!   one note a ball in its side's instrument on its side of the stereo, and VS by both sides. The band waits for the
//!   first blow;
//! - **an aim bar**: the band's groove leans into the blow, the shooter plays its tune until its thing leaves and then
//!   the thing's flight; in the last eighth all let go: a breath. The first time a side fires a special, and every last
//!   resort, the band stops instead and one dry tick a beat is left under the call;
//! - **a blow**: a kit by the instrument's weight ([`super::blow`]), the shooter's own strike over it, the band
//!   crashing in under both. A second hit of the same shot is smaller; balls struck at the same moment are one blow;
//! - **a pop**: a full blow, the ball's glass falling through the chord of that moment, and the next beat empty;
//! - **the K.O.**: the biggest blow, held an eighth; everything winds down within a beat; two single strokes and a
//!   pick-up; two bars of victory by the whole winning side, then the opening groove up to the last bar;
//! - **the last blow once more** ([`Replay`]), where the picture has the time for it: a whoosh, the band as if through a
//!   wall, a slow drone and a heart, the K.O.'s own blow an octave lower and half as loud, a whoosh, and the band is back.
//!
//! The band's part is [`Bed::play_bar_fight`], which the layered beds of the Composed arrangement play
//! (`music/layers/bar.rs`); the sides' tunes and flights are Composer 2's written score ([`MusicCtx::written`]), which
//! [`player`] plays as it does in boxing. The blows, the breaths and the single sounds do not go through the mix's
//! evening-out: [`super::late`] lists them for the master ([`crate::polish::blows`]). [`score_bar`] puts them together.
//! Stage Dive's score is its own ([`crate::music::dive`]).

use crate::mix::Mix;
use crate::music::blow::Weight;
use crate::music::written::WrittenNote;
use crate::music::{MusicCtx, MusicError, late, player};
use crate::polish::Late;
use crate::polish::blows::STRIKES;
use crate::score::MIX_ROOM;
use crate::traits::{Bed, Sound};
use crate::{heard, synth};

/// Where the video loops nothing starts: a sound struck on sample 0 begins with a step that the end of the loop
/// does not lead into, a click at the seam. The opening bar's first sounds, the band's and the sides', start this
/// far in, seconds, as boxing's title card starts its first name 4 ms in.
pub const SEAM_IN: f64 = 0.004;

/// A Bar Fight match as its score reads it. Bars count from 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarScore {
    /// A bar, in seconds: the match's clock, which the show's grid must have.
    pub bar: f64,
    /// The bars of the video.
    pub n_bars: usize,
    /// The turn order the opening plays: each ball's side (0 or 1), in the order the balls take their turns, the
    /// opening side first.
    pub lineup: Vec<u8>,
    /// How heavy each side's instrument strikes.
    pub weights: [Weight; 2],
    /// The turns, in order.
    pub turns: Vec<BarTurn>,
    /// The match's small moments, in time order.
    pub moments: Vec<Moment>,
    /// The K.O.: when, in seconds, and the winning side.
    pub ko: Option<(f64, u8)>,
    /// When the winners' glasses meet, seconds: two or three of them clink on every second beat of their victory.
    pub clinks: Vec<f64>,
    /// The first of the two victory bars after the K.O.
    pub victory: Option<usize>,
    /// Where the picture shows the K.O. once more, if it does.
    pub replay: Option<Replay>,
}

/// The last blow once more, between the winners' headline and their photo: a board sweeps across the screen and the
/// picture goes back, the K.O. lands again in slow motion, another board and it is the present again. All in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Replay {
    /// When the picture goes back, and when it is the present again: the middles of the two boards' ways.
    pub from: f64,
    pub to: f64,
    /// When the blow lands again.
    pub again: f64,
    /// When the band is back: on the beat the winners' photo lands on.
    pub back: f64,
}

/// One turn of a [`BarScore`]: its aim bar and the hit bar after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarTurn {
    /// The shooter's side, 0 or 1: the only side that plays in the turn.
    pub side: u8,
    /// The bar it aims in; its shot's hits land in the next.
    pub aim_bar: usize,
    /// What the shooter fired: 0 its ordinary attack, 1 to 3 its LV2, LV3 or last special; `None` where nothing was
    /// fired (a lost turn).
    pub level: Option<u8>,
    /// The match stands still for it: the band leaves out its whole aim bar. Once a side at the most
    /// ([`BarScore::choose_events`]).
    pub event: bool,
    /// The call sounds through the breath before the blow (a horn's rip, a glissando, an endless note): the band drops
    /// out under it instead.
    pub through: bool,
    /// What is seen to knock while its shot is under way, seconds: a bounce off the page's edge, a paw set down.
    pub knocks: Vec<f64>,
    /// How its blow rings on.
    pub tail: Tail,
    /// How far its blow is under a full one, dB: some jokes are a small one.
    pub under: f64,
    /// What lands in the turn, in order: one [`Blow`] a moment, however many balls are struck then.
    pub blows: Vec<Blow>,
    /// How loud the match has become: 0, then 1 and 2 in its last turns.
    pub loud: u8,
    /// The turn's place on the technique ramp, 0 to 1: how cool the shooter's riffs are, never how busy.
    pub ramp: f64,
}

/// One moment at which something lands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    /// When, seconds.
    pub t: f64,
    pub force: Force,
    /// Whose instrument strikes it, 0 or 1.
    pub by: u8,
    /// How many balls it pops, or knocks out of a burst glass to another place.
    pub pops: u8,
    /// A dome took it: the strike is muted, and its glass is the dome's.
    pub dome: bool,
    /// How many shells it breaks off the balls it hits: with one or two balls a side each wears more than its own glass.
    pub shells: u8,
}

/// What a blow is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Force {
    /// A shot's first blow.
    #[default]
    Full,
    /// A later hit of the same shot, a piece of it, a glance.
    Again,
    /// A ring or a splash running over the balls beside the one struck.
    Rolling,
    /// The shot flies on from a ball it popped.
    FlyOn,
    /// So many balls of the side strike a chord with it.
    Together(u8),
    /// A shot left on a ball goes off as the next turn aims.
    GoesOff,
    /// It sticks, or lies in wait: half a blow, the rest comes with [`Force::GoesOff`].
    Sticks,
    /// Only cover is struck.
    Cover,
}

/// How a blow rings on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tail {
    /// Dry: the groove is back on the next eighth.
    #[default]
    Dry,
    /// A blast's ring runs out over the page: a low drum rolls on under it for so many beats.
    Roll(f64),
    /// It digs: buried, with a rumble after it.
    Buried,
    /// It ticks on the ball it sticks to, a beat at a time.
    Ticks,
    /// It is stopped short (a dome, a freeze, a trap): its cymbal is choked after an eighth.
    Choked,
    /// It writes: the band answers with nothing low.
    Written,
}

/// A small moment of a match, where something changes beside the hits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// When it happens, seconds (when it sounds is the score's to say).
    pub t: f64,
    pub what: What,
}

/// What happens at a [`Moment`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// This side's last special is ready: the low sting.
    Low(u8),
    /// A side's next special is ready.
    Ready(u8),
    /// The other side leads now.
    Lead,
    /// A ball freezes; it thaws.
    Frozen,
    Thawed,
}

/// A note of a side's strike: a written note with where it lies beside its side's own place in the stereo.
#[derive(Clone, Debug, PartialEq)]
pub struct StrikeNote {
    pub note: WrittenNote,
    /// -1 to 1, added to the side's place.
    pub pan: f64,
}

/// What the sides' instruments strike at the blows, as the composer writes it; the master lays it on at the blows'
/// own loudness.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strikes {
    /// Each side's notes: at the instant of a blow, and what rings on after it.
    pub notes: [Vec<StrikeNote>; 2],
    /// The opening's notes: when each ball's sounds and whose it is, in turn order.
    pub opening: Vec<(f64, u8)>,
    /// When both sides play VS.
    pub vs: Option<f64>,
    /// What happens after a blow, a sound at a time (a bell, a wah, a spring): when it starts, whose it is, and how loud it
    /// is by itself, LUFS. Its notes are among `notes`.
    pub acts: Vec<(f64, u8, f64)>,
    /// Where the band makes room for an attack: from when to when, seconds, and by how much, dB.
    pub room: Vec<(f64, f64, f64)>,
}

impl BarTurn {
    /// The bar its shot's hits land in.
    pub fn hit_bar(&self) -> usize {
        self.aim_bar + 1
    }

    /// Whether the shooter fired a special.
    pub fn special(&self) -> bool {
        self.level.is_some_and(|l| l > 0)
    }

    /// What the band does in the breath before the turn's blow; at the K.O. (`ko`) it is silent.
    pub fn breath(&self, ko: bool) -> Breath {
        match self.level {
            _ if ko || self.event => Breath::Silent,
            Some(2..) => Breath::Hats,
            _ => Breath::PlaysOn,
        }
    }
}

/// What the band does in the last eighth before a blow (Aedan, Dec 25, 2026: too many attacks cut out the music; sometimes,
/// or some of the instruments, is fine).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breath {
    /// It plays on, a little softer: before an ordinary shot and an LV2.
    PlaysOn,
    /// Only its hats go on: before an LV3 and a last resort.
    Hats,
    /// Nobody plays: before the K.O. and where the match stands still.
    Silent,
}

/// How many turns lie between two for which the match stands still, at the least.
pub const EVENTS_APART: usize = 5;

impl BarScore {
    /// Whether the opening is the first turn's aim bar (the video starts in it) or a bar of its own before it.
    pub fn opens_aiming(&self) -> bool {
        self.turns.first().is_some_and(|t| t.aim_bar == 0)
    }

    /// Chooses the turns the match stands still for ([`BarTurn::event`]): each side's first last resort, or its first LV3
    /// where it fires none, unless the match just did ([`EVENTS_APART`]).
    pub fn choose_events(&mut self) {
        let first = |side: u8, level: u8| {
            let is = |t: &BarTurn| t.side == side && t.level == Some(level) && self.fires(t);
            self.turns.iter().position(is)
        };
        let mut at: Vec<usize> = [0, 1]
            .into_iter()
            .filter_map(|side| first(side, 3).or_else(|| first(side, 2)))
            .collect();
        at.sort_unstable();
        at.dedup_by(|b, a| *b < *a + EVENTS_APART);
        for (i, t) in self.turns.iter_mut().enumerate() {
            t.event = at.contains(&i);
        }
    }

    /// Every blow of the match with its turn, in time order.
    pub fn blows(&self) -> impl Iterator<Item = (&BarTurn, &Blow)> {
        self.turns.iter().flat_map(|t| t.blows.iter().map(move |b| (t, b)))
    }

    /// Whether `t` is the K.O.'s own instant.
    pub fn is_ko(&self, t: f64) -> bool {
        self.ko.is_some_and(|(ko, _)| (t - ko).abs() < 1e-6)
    }

    /// The beats left empty by a pop, from the beat after it to the next: from when to when, seconds. The K.O. has its
    /// own silence.
    pub fn rests(&self) -> Vec<(f64, f64)> {
        let beat = self.bar / 4.0;
        self.blows()
            .filter(|(_, b)| b.pops > 0 && self.ko.is_none_or(|(ko, _)| b.t < ko - 1e-6))
            .map(|(_, b)| (b.t + beat, b.t + 2.0 * beat))
            .collect()
    }

    /// Whether `turn` fires something that lands (else its groove just goes on).
    pub fn fires(&self, turn: &BarTurn) -> bool {
        let one = turn.hit_bar() as f64 * self.bar;
        turn.level.is_some() && turn.blows.iter().any(|b| b.t > one - 1e-6)
    }

    /// The breath before a K.O. that no turn's own breath comes before: what an earlier shot left on a ball goes off, a
    /// beat or more after the last blow.
    pub fn last_breath(&self) -> Option<(f64, f64)> {
        let (ko, _) = self.ko?;
        let beat = self.bar / 4.0;
        let own = |t: f64| {
            self.turns
                .iter()
                .any(|u| self.fires(u) && (u.hit_bar() as f64 * self.bar - t).abs() < 1e-6)
        };
        let near = self.blows().any(|(_, b)| b.t < ko - 1e-6 && b.t > ko - beat + 1e-6);
        (!own(ko) && !near).then_some((ko - beat / 2.0, ko))
    }

    /// The beat in which the band is back after the last blow of `turn`, from when to when, seconds: from the next
    /// eighth, or from the end of a pop's empty beat. `None` where nothing is fired, at the K.O., and where the turn is
    /// over by then.
    pub fn back(&self, turn: &BarTurn) -> Option<(f64, f64)> {
        let beat = self.bar / 4.0;
        let end = (turn.hit_bar() + 1) as f64 * self.bar;
        if !self.fires(turn) || turn.blows.iter().any(|b| self.is_ko(b.t)) {
            return None;
        }
        let next = turn.blows.last()?.t + beat / 2.0;
        let rests = turn.blows.iter().filter(|b| b.pops > 0).map(|b| b.t + 2.0 * beat);
        let from = rests.fold(next, f64::max);
        (from < end - 1e-6).then_some((from, (from + beat).min(end)))
    }

    /// The stretches of plain groove, from when to when, seconds: a turn's aim up to its last beat, and what follows the
    /// beat the band is [back](BarScore::back) in. Everywhere else the band or the sides give way on purpose, so the two
    /// are weighed against each other here alone.
    pub fn grooves(&self) -> Vec<(f64, f64)> {
        let beat = self.bar / 4.0;
        let mut out = Vec::new();
        for turn in &self.turns {
            let aim = turn.aim_bar as f64 * self.bar;
            let one = aim + self.bar;
            let end = one + self.bar;
            if !self.fires(turn) {
                out.push((aim, end));
                continue;
            }
            if !turn.event && turn.aim_bar > 0 {
                out.push((aim, one - beat));
            }
            if let Some((_, from)) = self.back(turn)
                && from < end - 1e-6
            {
                out.push((from, end));
            }
        }
        out
    }

    /// When the low sting of each side's last resort sounds and whose it is: a beat after the hit that readied it, two
    /// where that hit popped a ball (the beat between is empty), and never on a blow or in the breath before one.
    pub fn stings(&self) -> Vec<(f64, u8)> {
        let beat = self.bar / 4.0;
        let end = self.ko.map_or(f64::INFINITY, |(ko, _)| ko - beat);
        let near = |t: f64, u: f64| (t - u).abs() < beat / 4.0;
        self.moments
            .iter()
            .filter_map(|m| match m.what {
                What::Low(side) => Some((m.t, side)),
                _ => None,
            })
            .filter_map(|(t, side)| {
                let popped = self.blows().any(|(_, b)| b.pops > 0 && near(b.t, t));
                let first = if popped { 2 } else { 1 };
                (first..first + 4)
                    .map(|n| t + f64::from(n) * beat)
                    .find(|&t| t < end && !self.blows().any(|(_, b)| near(b.t, t)))
                    .map(|t| (t, side))
            })
            .collect()
    }

    /// From when and for how long everything winds down at the K.O., seconds: the blow is held an eighth, then a beat,
    /// or what the victory leaves of it.
    pub fn winds_down(&self) -> Option<(f64, f64)> {
        let (ko, _) = self.ko?;
        let beat = self.bar / 4.0;
        let from = ko + beat / 2.0;
        let room = self
            .victory
            .map_or(f64::INFINITY, |v| v as f64 * self.bar - from - beat / 4.0);
        Some((from, beat.min(room).max(beat / 4.0)))
    }
}

/// `x` wound down at the K.O. of `score`: nothing of it after.
pub fn wound_down(x: &[[f64; 2]], score: &BarScore) -> Option<Vec<[f64; 2]>> {
    let (from, length) = score.winds_down()?;
    let fits = from >= 0.0 && (from + length) * crate::SRF + 2.0 < x.len() as f64;
    fits.then(|| synth::tape_stop(x, from, length))
}

/// The score of a Bar Fight: the band's part ([`Bed::play_bar_fight`]) under the sides' written turns
/// ([`player::play_written`]), each side's level window as in boxing ([`player::level_buses`]), the sides' strikes on
/// buses of their own ([`STRIKES`]), all of it wound down at the K.O., then the winning side's victory
/// ([`player::play_solo`]); and the list of what the master lays on by itself ([`late::late`]). Music only: none of
/// [`crate::score::score`]'s sound effects (no title card, no crowd, no doors, no pieces).
///
/// # Errors
/// The bed has no Bar Fight (a classic bed), `sounds` are not the two sides in order, the K.O. names a side that is
/// not 0 or 1, or a hook of the bed or of a part fails.
pub fn score_bar(
    ctx: &MusicCtx,
    bed: &dyn Bed,
    sounds: [&dyn Sound; 2],
    score: &BarScore,
    strikes: &Strikes,
) -> Result<(Mix, Late), MusicError> {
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
        Some((_, w)) => Some(usize::from(w)),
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
    for (k, s) in sounds.into_iter().enumerate() {
        player::play_strikes(ctx, s, &strikes.notes[k], STRIKES[k], &mut mix)?;
    }
    mix.settle();
    // (what they struck at the K.O. is heard once more: as it was before it winds down)
    let struck = STRIKES.map(|bus| {
        let of = score.replay.zip(score.ko).zip(mix.bus(bus));
        of.map_or(Vec::new(), |((replay, (ko, _)), x)| {
            heard::span(x, ko, ko + (replay.back - replay.again) / late::SLOWED).to_vec()
        })
    });
    if let Some(win) = winner {
        // the sides' music winds down with the band's
        for bus in sounds.iter().map(|s| s.bus(ctx)).chain(STRIKES.map(str::to_string)) {
            if let Some(stopped) = mix.bus(&bus).and_then(|x| wound_down(x, score)) {
                *mix.bus_mut(&bus) = stopped;
            }
        }
        player::play_solo(ctx, sounds[win], &mut mix)?;
        mix.settle();
    }
    let late = late::late(ctx, bed, score, strikes, &struck)?;
    Ok((mix, late))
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
                aim_bar: 1,
                level: Some(0),
                ..BarTurn::default()
            }],
            ..BarScore::default()
        }
    }

    /// The match stands still once a side at the most: for its first last resort, or its first LV3 where it fires none,
    /// and not twice in a row; never for a special that hits nothing.
    #[test]
    fn the_match_rarely_stands_still() {
        let events = |fired: &[(usize, u8, u8)], misses: &[usize]| -> Vec<usize> {
            let mut score = BarScore {
                bar: 2.0,
                ..BarScore::default()
            };
            for i in 0..14 {
                let aim_bar = 1 + 2 * i;
                let level = fired.iter().find(|f| f.0 == i).map_or(0, |f| f.2);
                let side = fired.iter().find(|f| f.0 == i).map_or((i % 2) as u8, |f| f.1);
                let t = (aim_bar + 1) as f64 * score.bar;
                let blows = if misses.contains(&i) {
                    Vec::new()
                } else {
                    vec![Blow { t, ..Blow::default() }]
                };
                score.turns.push(BarTurn {
                    side,
                    aim_bar,
                    level: Some(level),
                    blows,
                    ..BarTurn::default()
                });
            }
            score.choose_events();
            (0..14).filter(|&i| score.turns[i].event).collect()
        };
        assert_eq!(events(&[(2, 0, 1), (3, 1, 1)], &[]), [0; 0]);
        assert_eq!(
            events(&[(2, 0, 2), (4, 0, 3), (6, 0, 3), (11, 1, 2), (13, 1, 2)], &[]),
            [4, 11]
        );
        assert_eq!(events(&[(6, 0, 3), (9, 1, 3)], &[]), [6]);
        assert_eq!(events(&[(4, 0, 3), (6, 0, 3)], &[4]), [6]);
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
        let said = score_bar(&ctx, &bed, [&a, &b], &score, &Strikes::default())
            .expect_err("a classic band")
            .to_string();
        assert!(said.contains("Bar Fight"), "{said}");
        let said = score_bar(&ctx, &bed, [&b, &a], &score, &Strikes::default())
            .expect_err("out of order")
            .to_string();
        assert!(said.contains("side A first"), "{said}");
    }
}
