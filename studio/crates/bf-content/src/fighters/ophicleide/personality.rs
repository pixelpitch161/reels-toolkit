//! OPHICLEIDE's musical personality (a Studio fighter: its motifs are its own, written for it): a slow chant in the
//! bass, as the serpent it replaced once doubled the plainchant in church, and a winding run that slithers up the
//! scale two steps forward and one back.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// OPHICLEIDE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 38, // D2: the chant's old home note
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (36, 64),
    rhythms: &[
        // the chant: even, heavy steps
        &[0, 4, 8, 12],
        // a held note and two key claps
        &[0, 6, 8, 14],
        // the slither: a run that starts off the beat
        &[2, 4, 6, 8, 10, 12],
    ],
    intervals: &[2, 1, 5],
    ornament: Ornament::Slide,
    roles: &[Role::Bass, Role::Answer],
    motifs: &[
        // the chant: down a step and back, then down to the home note
        &[s(9, 4), s(8, 4), s(9, 4), s(7, 4)],
        // the slither: two steps up, one back, winding to the octave
        &[s(0, 2), s(1, 2), s(2, 2), s(1, 2), s(2, 2), s(3, 2), s(4, 2), s(7, 2)],
        // the coil: round the fifth, tighter each time, then home
        &[s(4, 3), s(5, 1), s(4, 2), s(3, 2), s(4, 4), s(0, 4)],
    ],
};
