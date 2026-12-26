//! CONTRA-ALTO CLARINET's musical personality: a dry, funny slap-tongue bass, its motifs built on the odd overtones of
//! a closed tube (the root, the fifth over the octave, the third, the flat seventh) and on an office clock's tick.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// CONTRA-ALTO CLARINET's personality.
pub static PERSONALITY: Personality = Personality {
    home: 30, // G flat 1, its lowest key, so the tube's seventh harmonic is its top note
    scale: [0, 2, 4, 5, 7, 9, 10],
    register: (30, 64),
    rhythms: &[
        // the paperclips' own: 3 + 3 + 2
        &[0, 6, 12],
        // the clock on the wall
        &[0, 4, 8, 12],
        // typing
        &[0, 3, 4, 6, 10, 11, 14],
    ],
    intervals: &[7, 12, 4, 10],
    ornament: Ornament::Grace,
    roles: &[Role::Bass, Role::Answer],
    motifs: &[
        // clip after clip: the tube's odd overtones, stacked up and left unfinished
        &[s(0, 3), s(11, 3), s(16, 2), s(20, 8)],
        // the yank: a jump over the octave, slammed down onto the root
        &[s(4, 2), s(6, 2), s(11, 4), s(0, 8)],
        // nine to five: a dry walk to the desk and back
        &[s(0, 2), s(0, 2), s(2, 2), s(4, 2), s(3, 2), s(1, 2), s(0, 4)],
    ],
};
