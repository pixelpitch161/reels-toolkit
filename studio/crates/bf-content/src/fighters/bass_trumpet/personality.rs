//! BASS TRUMPET's musical personality (on the workbench: the sword motif, a rising arpeggio, in the register of a
//! trumpet an octave down).

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BASS TRUMPET's personality.
pub static PERSONALITY: Personality = Personality {
    home: 48, // C 3
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (40, 67),
    rhythms: &[&[0, 3, 4, 8], &[0, 4, 8], &[0, 6, 8, 12]],
    intervals: &[4, 3, 5, 12],
    ornament: Ornament::Stab,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // the sword motif: up the chord, dotted, to the octave
        &[s(0, 3), s(2, 1), s(4, 4), s(7, 8)],
        // the fall back: a fifth down to the root
        &[s(4, 4), s(0, 4)],
    ],
};
