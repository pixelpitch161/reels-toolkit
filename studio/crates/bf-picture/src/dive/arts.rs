//! Which of the picture's drawings each fighter's moves take: one row a roster key, its ability by its [`Shape`] and its
//! three specials by their [`Form`]. The rules of the moves are the engine's (`bf_dive::kits`); here is only what they
//! look like, and what the director ([`super::director`]) has to put round a strike for its drawing to work.

use bf_dive::kit::Slot;

/// How an ability travels and lands: which drawing it takes ([`super::shapes`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shape {
    /// Along a line at one fighter.
    Shove,
    /// All round it.
    Stomp,
    /// Through everyone in a line.
    Pierce,
    /// Over heads onto a square.
    Lob,
    /// Three lines at once: straight ahead and the two slants beside it.
    Fan,
    /// From one to the next.
    Chain,
    /// Out and back, with whom it caught.
    Hook,
    /// It takes hold of a neighbour.
    Throw,
    /// It and a fighter trade places.
    Swap,
    /// The squares round it turn.
    Spin,
    /// The boards crack.
    Crack,
    /// Something goes up from the boards.
    Wall,
    /// Water over the boards.
    Slick,
    /// Something that stays on a fighter.
    Sticky,
}

/// The picture of a special ([`super::specials`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Form {
    /// Its ability's own drawing at every strike, each with a burst round it.
    TwoPushes,
    /// The same, three times.
    ThreePushes,
    /// The same, many times.
    ManyPushes,
    /// Its ability's own drawing as it is.
    Once,
    /// A ring that lands round it, over everyone near.
    BigRing,
    /// A beam down its row, or three side by side.
    Line,
    /// A wave across the stage, each by its name; it reaches one after the other.
    Wave,
    /// A bolt at everyone on the other side.
    EveryEnemy,
    /// Three comets.
    Swarm,
    /// Something heavy out of the sky onto a marked square.
    Drop,
    /// The same on everyone's square.
    Drops,
    /// The fighter itself out of the sky onto a marked square.
    Leap,
    /// It grows as big as a house and strikes.
    Giant,
    /// Several of the thing its name says at once, each by its name.
    BigFan,
    /// Lightning from one to the next.
    Chain,
    /// A charge that sticks to somebody.
    Sticky(On),
    /// A dome of glass over whom it protects, and then its ability.
    Guard,
    /// Its ability with a beam of frost.
    Freeze,
    /// A bank of fog.
    Wall,
    /// A record under it that spins backwards.
    Rewind,
    /// The lights go down, and something creeps over the boards.
    LightsOut,
    /// A tiny dart.
    Dart,
    /// Whatever it plays back, after a mirror's shimmer.
    Copy,
}

/// Whom a sticky charge stays on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum On {
    /// Whom it hits.
    Foe,
    /// Its own fighter.
    Itself,
    /// Whom it hits, or its own fighter when it hits nobody.
    Either,
}

/// One fighter's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Art {
    /// Its roster key.
    pub key: &'static str,
    /// Its ability.
    pub shape: Shape,
    /// Its LV2, LV3 and LOW.
    pub forms: [Form; 3],
}

impl Art {
    /// The picture of its special in `slot` (none for the ability).
    pub fn form(&self, slot: Slot) -> Option<Form> {
        (slot as usize).checked_sub(1).map(|i| self.forms[i])
    }
}

/// The row of a roster key, if that fighter has Stage Dive moves.
pub fn art(key: &str) -> Option<&'static Art> {
    ARTS.iter().find(|a| a.key == key)
}

const fn row(key: &'static str, shape: Shape, forms: [Form; 3]) -> Art {
    Art { key, shape, forms }
}

/// All 49, in the order of the kits.
pub static ARTS: [Art; 49] = [
    row("TRUMPET", Shape::Shove, [Form::BigRing, Form::TwoPushes, Form::Line]),
    row(
        "CORNET",
        Shape::Sticky,
        [Form::Guard, Form::Sticky(On::Foe), Form::Freeze],
    ),
    row("FLUGELHORN", Shape::Fan, [Form::TwoPushes, Form::BigFan, Form::Giant]),
    row(
        "BASS TRUMPET",
        Shape::Shove,
        [Form::Swarm, Form::Giant, Form::EveryEnemy],
    ),
    row(
        "MELLOPHONE",
        Shape::Shove,
        [Form::ThreePushes, Form::BigFan, Form::Wave],
    ),
    row("HORN", Shape::Pierce, [Form::Guard, Form::TwoPushes, Form::Wave]),
    row("TROMBONE", Shape::Pierce, [Form::BigRing, Form::TwoPushes, Form::Drop]),
    row("TUBA", Shape::Stomp, [Form::TwoPushes, Form::Guard, Form::EveryEnemy]),
    row("EUPHONIUM", Shape::Lob, [Form::ThreePushes, Form::Copy, Form::BigFan]),
    row(
        "BARITONE HORN",
        Shape::Fan,
        [Form::ThreePushes, Form::Sticky(On::Foe), Form::Giant],
    ),
    row("SOUSAPHONE", Shape::Crack, [Form::BigFan, Form::TwoPushes, Form::Wave]),
    row(
        "OPHICLEIDE",
        Shape::Hook,
        [Form::Guard, Form::Sticky(On::Foe), Form::Swarm],
    ),
    row("FLUTE", Shape::Shove, [Form::TwoPushes, Form::Swarm, Form::Wave]),
    row("PICCOLO", Shape::Shove, [Form::ThreePushes, Form::Line, Form::BigFan]),
    row("CLARINET", Shape::Swap, [Form::Freeze, Form::TwoPushes, Form::Chain]),
    row(
        "BASS CLARINET",
        Shape::Shove,
        [Form::Giant, Form::TwoPushes, Form::LightsOut],
    ),
    row(
        "CONTRABASS CLARINET",
        Shape::Pierce,
        [Form::Wall, Form::ThreePushes, Form::Line],
    ),
    row("OBOE", Shape::Chain, [Form::TwoPushes, Form::Line, Form::Wave]),
    row(
        "ENGLISH HORN",
        Shape::Swap,
        [Form::Wave, Form::Sticky(On::Either), Form::Drop],
    ),
    row(
        "BASSOON",
        Shape::Shove,
        [Form::ThreePushes, Form::Freeze, Form::ManyPushes],
    ),
    row(
        "CONTRABASSOON",
        Shape::Hook,
        [Form::BigFan, Form::TwoPushes, Form::Line],
    ),
    row("BAGPIPES", Shape::Stomp, [Form::BigRing, Form::TwoPushes, Form::Wave]),
    row(
        "SOPRANO SAX",
        Shape::Fan,
        [Form::Swarm, Form::Sticky(On::Itself), Form::Giant],
    ),
    row(
        "ALTO SAX",
        Shape::Sticky,
        [Form::Chain, Form::Sticky(On::Foe), Form::EveryEnemy],
    ),
    row(
        "TENOR SAX",
        Shape::Lob,
        [Form::ThreePushes, Form::TwoPushes, Form::Leap],
    ),
    row("BARI SAX", Shape::Shove, [Form::BigRing, Form::TwoPushes, Form::Drop]),
    row("BASS SAX", Shape::Wall, [Form::Guard, Form::Swarm, Form::EveryEnemy]),
    row("SOPRILLO SAX", Shape::Spin, [Form::Once, Form::BigRing, Form::Dart]),
    row(
        "SUB-CONTRABASS SAX",
        Shape::Stomp,
        [Form::Line, Form::Giant, Form::Sticky(On::Either)],
    ),
    row("VIOLIN", Shape::Fan, [Form::BigFan, Form::ThreePushes, Form::Wave]),
    row("VIOLA", Shape::Shove, [Form::TwoPushes, Form::ManyPushes, Form::Drop]),
    row(
        "CELLO",
        Shape::Throw,
        [Form::Sticky(On::Foe), Form::ManyPushes, Form::Drop],
    ),
    row("CONTRABASS", Shape::Shove, [Form::BigRing, Form::TwoPushes, Form::Wave]),
    row("OCTOBASS", Shape::Shove, [Form::Freeze, Form::BigFan, Form::Giant]),
    row("HARP", Shape::Wall, [Form::BigFan, Form::Guard, Form::Wave]),
    row("UKULELE", Shape::Slick, [Form::BigRing, Form::TwoPushes, Form::Wave]),
    row("ACOUSTIC", Shape::Pierce, [Form::TwoPushes, Form::BigFan, Form::Wave]),
    row("ELECTRIC", Shape::Chain, [Form::Chain, Form::ManyPushes, Form::BigRing]),
    row("BASS GUITAR", Shape::Shove, [Form::Line, Form::BigFan, Form::Giant]),
    row("DRUMS", Shape::Lob, [Form::ThreePushes, Form::Guard, Form::Drops]),
    row(
        "SNARE DRUM",
        Shape::Shove,
        [Form::TwoPushes, Form::Freeze, Form::BigRing],
    ),
    row("BASS DRUM", Shape::Shove, [Form::TwoPushes, Form::Wave, Form::Drops]),
    row(
        "TIMPANI",
        Shape::Crack,
        [Form::TwoPushes, Form::TwoPushes, Form::EveryEnemy],
    ),
    row("MARIMBA", Shape::Crack, [Form::ThreePushes, Form::Freeze, Form::BigFan]),
    row(
        "PIANO",
        Shape::Wall,
        [Form::Sticky(On::Itself), Form::BigFan, Form::BigFan],
    ),
    row("ORGAN", Shape::Lob, [Form::Guard, Form::ThreePushes, Form::Drop]),
    row(
        "ACCORDION",
        Shape::Hook,
        [Form::ThreePushes, Form::Guard, Form::EveryEnemy],
    ),
    row("SYNTH", Shape::Chain, [Form::TwoPushes, Form::BigFan, Form::Wave]),
    row("TURNTABLES", Shape::Spin, [Form::TwoPushes, Form::Rewind, Form::Drop]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use bf_dive::kit::KITS;

    #[test]
    fn every_kit_has_its_row() {
        let keys = |a: &Art| a.key;
        assert_eq!(ARTS.iter().map(keys).collect::<Vec<_>>(), KITS.map(|k| k.key));
        let trumpet = art("TRUMPET").expect("a row");
        assert_eq!(trumpet.form(Slot::Ability), None);
        assert_eq!(trumpet.form(Slot::Low), Some(Form::Line));
        assert_eq!(art("VOICE"), None);
    }
}
