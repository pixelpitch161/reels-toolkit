//! SUB-CONTRABASS SAX's musical personality (a Studio fighter: its motifs are its own): the floor of the band, a
//! bourdon and a slow walk at the very bottom, one breath a note.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// SUB-CONTRABASS SAX's personality.
pub static PERSONALITY: Personality = Personality {
    home: 22, // B flat 0
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (20, 46),
    rhythms: &[&[0, 8], &[0, 8, 14], &[0, 4, 8, 12]],
    intervals: &[7, 5, 12],
    ornament: Ornament::Stab,
    roles: &[Role::Bass],
    motifs: &[
        // the bourdon: one long root and its fifth
        &[s(0, 8), s(4, 8)],
        // the slow walk down into the root
        &[s(4, 4), s(2, 4), s(1, 4), s(0, 4)],
    ],
};
