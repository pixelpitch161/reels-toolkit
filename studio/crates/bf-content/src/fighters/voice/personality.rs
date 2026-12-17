//! VOICE's musical personality (on the workbench: a singer's tune that steps and leaps through the chord, in a
//! mezzo's register).

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// VOICE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 64, // E4
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (55, 79),
    rhythms: &[&[0, 4, 8, 12], &[0, 4, 8], &[0, 2, 4, 8, 12]],
    intervals: &[2, 3, 4, 5],
    ornament: Ornament::Grace,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // la la oh oh: steps up to the third, then the held top note
        &[s(0, 4), s(0, 4), s(2, 4), s(2, 4), s(4, 8)],
        // the money note: a leap to the octave and down
        &[s(4, 4), s(7, 8), s(4, 4)],
    ],
};
