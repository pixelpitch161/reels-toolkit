//! BARITONE HORN's musical personality: its register, rhythms, intervals, ornament, roles and the signature motifs
//! the composer builds its line and victory solo from. A Studio fighter with no episodes of its own, so its motifs
//! are written for it: the brass band's inner voice, hymn-like and in thirds, and the off-beats of a march.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BARITONE HORN's personality.
pub static PERSONALITY: Personality = Personality {
    home: 46, // B-flat 2: the horn's own key
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (46, 70),
    rhythms: &[
        // the march's off-beats, then beat four: its three caps and the chord
        &[2, 6, 10, 12],
        // the hymn: a note a beat
        &[0, 4, 8, 12],
        // the inner line moving under a held tune
        &[0, 4, 6, 8, 12, 14],
    ],
    intervals: &[3, 4, 2],
    ornament: Ornament::None,
    roles: &[Role::Answer, Role::Melody],
    motifs: &[
        // the hymn: up a third, a step back, home, and up to the fifth
        &[s(7, 4), s(9, 4), s(8, 2), s(7, 2), s(11, 4)],
        // the triad: root, third, fifth, and the octave on beat four
        &[s(7, 4), s(9, 4), s(11, 4), s(14, 4)],
        // the inner line: a turn in the middle of the chord that settles on the fifth
        &[s(5, 2), s(6, 2), s(7, 4), s(6, 2), s(5, 2), s(4, 4)],
    ],
};
