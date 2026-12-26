//! SARRUSOPHONE's musical personality: a heavy bass that walks in big steps, two stomps and a bite.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// SARRUSOPHONE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 27, // E flat 1, the key it is built in
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (27, 55),
    rhythms: &[&[0, 4, 8], &[0, 4, 8, 10, 12], &[0, 3, 6, 8, 12]],
    intervals: &[3, 5, 7, 12],
    ornament: Ornament::Grace,
    roles: &[Role::Bass, Role::Answer, Role::Melody],
    motifs: &[
        // stomp, stomp, CHOMP: the root twice and a bite up a fifth, twice, the second bite higher
        &[s(7, 4), s(7, 4), s(11, 8), s(7, 4), s(7, 4), s(12, 8)],
        // the sorcerer's broom: the instrument's one famous tune trots like this
        &[s(7, 2), s(9, 2), s(11, 2), s(9, 2), s(12, 4), s(11, 4)],
        // the prowl: down by step to the bottom and a pounce back up
        &[s(11, 2), s(10, 2), s(9, 2), s(8, 2), s(7, 4), s(14, 4)],
    ],
};
