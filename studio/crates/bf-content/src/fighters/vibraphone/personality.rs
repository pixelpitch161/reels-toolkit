//! VIBRAPHONE's musical personality (a Studio fighter: its motifs are its own, written for it): the calmest player of
//! the roster. Few notes, most of them late (off the beat, after everybody else), long ones that ring into the next,
//! broken thirds and sixths of a four-mallet grip, and lines that sink.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// VIBRAPHONE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 65, // F4
    scale: [0, 2, 4, 5, 7, 9, 10],
    register: (58, 84),
    // (it waits for the beat to pass)
    rhythms: &[&[2, 6, 12], &[2, 8], &[3, 6, 10], &[0, 6, 14]],
    intervals: &[3, 4, 9, 5],
    ornament: Ornament::None,
    roles: &[Role::Answer, Role::Melody],
    motifs: &[
        // a chord let ring from the top down: the ninth, the seventh, the fifth, the third held
        &[s(8, 4), s(6, 4), s(4, 4), s(2, 8)],
        // the walk that stops one note short of home
        &[s(4, 4), s(3, 4), s(2, 4), s(1, 8)],
        // a rocking sixth, twice, the second lower
        &[s(2, 2), s(7, 6), s(1, 2), s(6, 8)],
    ],
};
