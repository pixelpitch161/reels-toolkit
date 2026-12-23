//! BASS TROMBONE's musical personality: the Stone Guest's music. Slow steps in the low register, the statue's minor
//! chord, and the walk down by semitones that its gravestones play.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BASS TROMBONE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 41, // F 2
    scale: [0, 2, 3, 5, 7, 8, 11],
    register: (34, 65),
    rhythms: &[&[0, 8], &[0, 4, 8, 12], &[0, 6, 8]],
    intervals: &[1, 7, 12, 3],
    ornament: Ornament::Stab,
    roles: &[Role::Bass, Role::Answer],
    motifs: &[
        // the statue's steps: TA. TA. TA. TA.
        &[s(0, 4), s(0, 4), s(4, 4), s(0, 4)],
        // the stones: down, each a little longer
        &[s(7, 1), s(6, 1), s(5, 2), s(4, 4)],
    ],
};
