//! The written score of Composer 2 (design `docs/studio/2026-12-02-composer-2-design.md`): what the composer hands
//! the build under the Composed arrangement. Each written fighter's part is a list of notes as played (a Voice
//! Engine 2 [`Play`] with a start time and a level), which one player ([`super::player`]) plays for every fighter;
//! beside the parts, what the band reads of the song plan: where its drummer kicks a heavy hit and in which bars its
//! own bass plays.
//!
//! A Classic build has no written score ([`MusicCtx::written`] is `None`) and nothing here is read.

use std::collections::BTreeMap;

use super::MusicCtx;
use crate::voice::engine2::play::Play;

/// What a written note is in its part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NoteKind {
    /// A note of the tune.
    Tune,
    /// A held note under the other fighter's tune.
    Backing,
    /// A note of a bass line.
    Bass,
    /// A note of a chord under the other fighter's tune (a strum, a rolled chord, a keyboard's chord).
    Chord,
    /// The fighter's heavy-hit sound, on a heavy hit's exact time.
    Heavy,
    /// A held backing note struck again by the fighter's own strong hit.
    Restrike,
    /// The winner's heavy-hit sound on the K.O. hit: the last note of its part.
    Ko,
    /// A note of the winner's victory solo.
    Solo,
}

/// One note of a written part.
#[derive(Clone, Debug, PartialEq)]
pub struct WrittenNote {
    /// When it starts, seconds.
    pub t: f64,
    /// How it is played.
    pub play: Play,
    /// How long its sound may be, seconds (the held length and the release).
    pub cap: f64,
    /// Its level over the fighter's usual tune level, dB (a backing note under it, a hit's push over it; one note
    /// of a chord further under, so the chord as a whole sits at a backing note's level).
    pub db: f64,
    pub kind: NoteKind,
    /// It is played in a showy way (a growl, a bend, a harmonic, a rolled chord under it...): the performer's word,
    /// since not every showy way can be read off the note alone.
    pub showy: bool,
}

/// A fighter's written part: its notes from FIGHT! to the K.O. in time order, and its victory solo (the winner's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WrittenPart {
    pub notes: Vec<WrittenNote>,
    pub solo: Vec<WrittenNote>,
    /// The notes keep the levels the voice gives them (a drum: a ghost note is quiet because it is struck softly,
    /// a cymbal sits where the kit has it), so the player does not bring each to the plain note's level; a note's
    /// `db` is then over or under the level it has by itself.
    pub own_levels: bool,
}

/// The written score of a fight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Written {
    /// The written fighters' parts, by fighter name. A fighter that is not here (a pinned one, or one whose
    /// instrument has no idiom sheet yet) plays as its own part does.
    pub parts: BTreeMap<String, WrittenPart>,
    /// The exact times of both fighters' heavy hits before the K.O.: the band's drummer kicks each.
    pub kicks: Vec<f64>,
    /// By bar: whether the band's own bass plays (`false` where a bass-role fighter plays the bass line). Empty:
    /// the band's bass does as the build's `hand_bass` says for the whole fight.
    pub band_bass: Vec<bool>,
    /// The band's buses that rest from FIGHT! to the K.O.: a written fighter that backs with chords is the band's
    /// player of that instrument (in a mambo the PIANO fighter is the pianist), and a second one under it on the
    /// same bus would be heard as the fighter's.
    pub band_rests: Vec<String>,
}

impl MusicCtx<'_> {
    /// Whether the composer wrote fighter `name`'s part: its notes from hits and its solo are then the player's,
    /// and its own part keeps to its special-move sounds and effects.
    pub fn writes(&self, name: &str) -> bool {
        self.written.as_ref().is_some_and(|w| w.parts.contains_key(name))
    }

    /// The pitch of fighter `name`'s written note that sounds at `t`: the last one begun by then, while it is held
    /// or a second after. A fighter's own effect that hangs on its note (an echo, a ring of the tube) takes it
    /// from here. `None` in a rest, and for a fighter the composer does not write.
    pub fn written_at(&self, name: &str, t: f64) -> Option<i32> {
        let notes = &self.written.as_ref()?.parts.get(name)?.notes;
        let i = notes.partition_point(|n| n.t <= t + 1e-6);
        let n = notes.get(i.checked_sub(1)?)?;
        (t <= n.t + n.play.dur + 1.0).then(|| n.play.midi.round() as i32)
    }
}
