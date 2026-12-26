//! SOPRILLO SAX's musical personality (a Studio fighter: its motifs are its own): the top line of the band, quick
//! bright skips and tumbles an octave over the soprano, and one long whistle.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// SOPRILLO SAX's personality.
pub static PERSONALITY: Personality = Personality {
    home: 77, // F 5
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (68, 94),
    rhythms: &[
        &[0, 2, 4, 6, 8, 10, 12, 14],
        &[0, 3, 6, 8, 11, 14],
        &[0, 1, 2, 4, 8, 9, 10, 12],
    ],
    intervals: &[2, 4, 7, 12],
    ornament: Ornament::Trill,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // the skip: up a third and back, twice, then a hop to the octave
        &[s(0, 1), s(2, 1), s(0, 1), s(2, 1), s(4, 2), s(7, 2)],
        // the tumble: a quick fall down the chord onto the root
        &[s(7, 1), s(4, 1), s(2, 1), s(0, 1), s(4, 2), s(0, 2)],
        // the whistle: one long top note and a flick under it
        &[s(7, 5), s(6, 1), s(7, 2)],
    ],
};
