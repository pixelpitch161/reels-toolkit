//! SUB-CONTRABASS SAX's musical personality (on the workbench: BASS SAX's two-beat line, kept to the bottom of that
//! horn's register until its own voice is built).

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// SUB-CONTRABASS SAX's personality.
pub static PERSONALITY: Personality = Personality {
    home: 34, // B flat 1
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (32, 50),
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
