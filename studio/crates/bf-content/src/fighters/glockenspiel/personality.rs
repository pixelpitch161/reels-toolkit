//! GLOCKENSPIEL's musical personality (a Studio fighter: its motifs are its own, written for it): a tower tune, a little dance
//! after Papageno's bells, and a row of bars falling over.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// GLOCKENSPIEL's personality.
pub static PERSONALITY: Personality = Personality {
    home: 79, // G5
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (77, 98),
    rhythms: &[&[0, 4, 8, 12], &[0, 2, 4, 8, 10, 12], &[8, 12]],
    intervals: &[4, 3, 5, 12],
    ornament: Ornament::Grace,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // the tower's tune
        &[s(4, 2), s(2, 2), s(5, 2), s(4, 2), s(7, 8)],
        // the dance
        &[s(4, 2), s(4, 2), s(3, 2), s(3, 2), s(2, 1), s(3, 1), s(4, 2), s(0, 4)],
        // bars falling over, one after another
        &[s(7, 2), s(5, 2), s(4, 2), s(2, 2), s(0, 8)],
    ],
};
