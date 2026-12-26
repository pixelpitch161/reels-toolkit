//! The attacks that are heard as what one sees: a row an attack, played by the shooter's own instrument (design
//! `r09-sound.md` appendix A of the better version, brought up to the shows as they are drawn). A row has up to four
//! parts:
//!
//! - **the wind-up**: what the show's gestures sound like, each on the beat it is seen on (`bf_barfight::cues`), and
//!   what flies until the breath before the blow;
//! - **the strikes**: one a blow of the shot, in order; a shot of more blows goes on with the last, a chord tone lower
//!   each;
//! - **the second act**: what happens to whom it hit, on the beats after the one, where a joke is heard. Nobody else
//!   plays the tune then, the band steps back, and each of its notes is laid on by itself ([`super::ACT`]);
//! - **what goes off** a bar later, of a shot that sticks or lies in wait.
//!
//! An ordinary attack comes back turn after turn, so it has up to three of these: the same joke with another ending each
//! time ([`Row::again`]), by the number the picture goes by (`bf_barfight::Match::nth`).
//!
//! A row is written in the chord of the moment ([`P`]), never in fixed notes, so it is in key in every song, and in
//! beats, so it keeps its place at every tempo. The families have a file each, and so has each of the ten that came last. Every fighter a Bar Fight offers has a
//! row; one that is not in the table yet is heard by its path: the figures of [`super`].

use super::super::idiom::Way;

mod alto_clarinet;
mod bass_flute;
mod bass_oboe;
mod bass_recorder;
mod bass_trombone;
mod brass;
mod cimbasso;
mod contra_alto_clarinet;
mod drums;
mod glockenspiel;
mod keys;
mod sarrusophone;
mod saxes;
mod strings;
mod vibraphone;
mod ways;
mod woodwinds;

/// Which note, counted from the chord that sounds then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum P {
    /// The chord's tones from its root nearest the middle of the instrument's tune: 0 that root, 1 the third, 2 the
    /// fifth, 3 the root over it, -1 the fifth under it.
    C(i32),
    /// Steps of the scale from the same root.
    S(i32),
    /// Half steps from it.
    H(i32),
    /// The chord's tones from the lowest root the instrument has.
    L(i32),
    /// The chord's tones down from the highest one it has for its special moves.
    T(i32),
    /// A piece of a kit, by its General MIDI number.
    K(i32),
}

/// One note of a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct N {
    /// When, in beats: from the one in a wind-up and a second act, from its own blow in a strike.
    pub at: f64,
    /// How long, in beats.
    pub long: f64,
    pub what: P,
    /// Struck with it.
    pub with: &'static [P],
    pub ways: &'static [Way],
    /// Its level beside the other notes of its part, dB.
    pub db: f64,
    /// Where it lies beside its side's place in the stereo, -1 to 1.
    pub pan: f64,
    /// Slurred on from the note before.
    pub slur: bool,
    /// Struck as hard as the instrument goes: a strike's notes are, the others are not, unless they say so.
    pub hard: Option<bool>,
}

/// The note `what` at the beat `at` for `long` beats, played plainly.
pub(super) const fn n(at: f64, long: f64, what: P) -> N {
    N {
        at,
        long,
        what,
        with: &[],
        ways: &[],
        db: 0.0,
        pan: 0.0,
        slur: false,
        hard: None,
    }
}

impl N {
    /// Played in these ways.
    pub const fn by(self, ways: &'static [Way]) -> N {
        N { ways, ..self }
    }

    /// With these notes under it.
    pub const fn with(self, with: &'static [P]) -> N {
        N { with, ..self }
    }

    /// Louder (softer, if negative) by `db`.
    pub const fn db(self, db: f64) -> N {
        N { db, ..self }
    }

    pub const fn pan(self, pan: f64) -> N {
        N { pan, ..self }
    }

    pub const fn slur(self) -> N {
        N { slur: true, ..self }
    }

    pub const fn hard(self) -> N {
        N {
            hard: Some(true),
            ..self
        }
    }

    pub const fn soft(self) -> N {
        N {
            hard: Some(false),
            ..self
        }
    }
}

/// How one attack is heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Own {
    /// The wind-up and the flight, up to the breath before the blow.
    pub wind: &'static [N],
    /// The strikes, one a blow.
    pub blows: &'static [&'static [N]],
    /// The second act.
    pub act: &'static [N],
    /// Whether the second act goes on where the blow pops its ball: it is the thing's own, or its shooter's.
    pub stays: bool,
    /// What is heard in its place where the blow pops its ball, if that is something else.
    pub alone: &'static [N],
    /// What goes off a bar later, from that moment.
    pub off: &'static [N],
    /// Where the band makes room: from beat to beat, and by how much, dB ([`OUT`]: it stops).
    pub band: &'static [(f64, f64, f64)],
    /// How far the blow is under a full one, dB: a joke may be that it is a small one.
    pub under: f64,
}

/// The band is out.
pub(super) const OUT: f64 = -60.0;

/// An attack with this wind-up and these strikes.
pub(super) const fn own(wind: &'static [N], blows: &'static [&'static [N]]) -> Own {
    Own {
        wind,
        blows,
        act: &[],
        stays: false,
        alone: &[],
        off: &[],
        band: &[],
        under: 0.0,
    }
}

impl Own {
    /// Then this happens to whom it hit.
    pub const fn act(self, act: &'static [N]) -> Own {
        Own { act, ..self }
    }

    /// Then this happens, whoever is still there.
    pub const fn stays(self, act: &'static [N]) -> Own {
        Own {
            act,
            stays: true,
            ..self
        }
    }

    /// Where the ball is popped, this happens in its place.
    pub const fn alone(self, alone: &'static [N]) -> Own {
        Own { alone, ..self }
    }

    /// What is heard after a blow that pops its ball.
    pub fn gone(&self) -> &'static [N] {
        if self.stays && self.alone.is_empty() {
            self.act
        } else {
            self.alone
        }
    }

    /// A bar later this goes off.
    pub const fn off(self, off: &'static [N]) -> Own {
        Own { off, ..self }
    }

    pub const fn band(self, band: &'static [(f64, f64, f64)]) -> Own {
        Own { band, ..self }
    }

    pub const fn under(self, under: f64) -> Own {
        Own { under, ..self }
    }
}

/// One fighter's four attacks: its ordinary one, then its LV2, LV3 and LOW special.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Row {
    pub fighter: &'static str,
    pub attacks: [Own; 4],
    /// The ordinary one again, the second time and the third: the same attack with another ending.
    pub again: &'static [Own],
}

/// How `fighter`'s four attacks are heard.
const fn row(fighter: &'static str, attacks: [Own; 4]) -> Row {
    Row {
        fighter,
        attacks,
        again: &[],
    }
}

impl Row {
    /// The ordinary attack ends like this the second time and the third.
    pub const fn again(self, again: &'static [Own]) -> Row {
        Row { again, ..self }
    }
}

/// How many endings an ordinary attack goes round, as the picture does.
const ENDINGS: usize = 3;

/// The table, a family after the other, in the kits' order, and then the ten that came last.
pub(super) const ROWS: [&[Row]; 16] = [
    &brass::ROWS,
    &woodwinds::ROWS,
    &saxes::ROWS,
    &strings::ROWS,
    &drums::ROWS,
    &keys::ROWS,
    &bass_recorder::ROWS,
    &contra_alto_clarinet::ROWS,
    &cimbasso::ROWS,
    &bass_flute::ROWS,
    &bass_trombone::ROWS,
    &alto_clarinet::ROWS,
    &sarrusophone::ROWS,
    &glockenspiel::ROWS,
    &bass_oboe::ROWS,
    &vibraphone::ROWS,
];

/// How `fighter`'s attack `attack` (0 its ordinary one, 1 to 3 its specials) is heard after it was fired `before` times:
/// `None` for one the table does not know.
pub(super) fn attack(fighter: &str, attack: usize, before: usize) -> Option<&'static Own> {
    let row = ROWS.into_iter().flatten().find(|r| r.fighter == fighter)?;
    let other = (before % ENDINGS).checked_sub(1).filter(|_| attack == 0);
    other.and_then(|i| row.again.get(i)).or(row.attacks.get(attack))
}
