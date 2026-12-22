//! ALTO CLARINET's musical personality: warm, a little lonely, in the middle of everything. Its motifs are its own (made for
//! the Studio): the phrase it plays when nobody else does (FIRST CHAIR), finished; the climb its seats spell; and the
//! round tune of MUSICAL CHAIRS.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// ALTO CLARINET's personality.
pub static PERSONALITY: Personality = Personality {
    home: 51, // E flat 3
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (46, 70),
    rhythms: &[&[0, 2, 4, 6, 8, 12], &[0, 3, 6, 8, 10, 12], &[0, 4, 6, 8, 12, 14]],
    intervals: &[2, 3, 5, 2],
    ornament: Ornament::Grace,
    roles: &[Role::Answer, Role::Melody, Role::Bass],
    motifs: &[
        // FIRST CHAIR's phrase, and the last note it leaves out there
        &[s(-3, 2), s(2, 5), s(1, 1), s(0, 2), s(-1, 2), s(0, 4)],
        // the seats' climb: 1, 3, 5, 7, 8
        &[s(0, 2), s(2, 2), s(4, 2), s(6, 2), s(7, 4)],
        // round the chairs
        &[s(0, 3), s(0, 1), s(1, 3), s(1, 1), s(2, 2), s(4, 2), s(2, 2), s(0, 2)],
    ],
};
