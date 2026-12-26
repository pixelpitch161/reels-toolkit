//! CIMBASSO's musical personality: an opera pit's bass line, short heavy steps and a leap, in the low brass's register.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// CIMBASSO's personality.
pub static PERSONALITY: Personality = Personality {
    home: 41, // F2, the open horn an octave up
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (29, 65),
    rhythms: &[&[0, 6, 8], &[0, 4, 8, 12], &[0, 3, 6, 8, 12]],
    intervals: &[5, 7, 12],
    ornament: Ornament::Stab,
    roles: &[Role::Bass, Role::Answer],
    motifs: &[
        // the pit's pulse: root, root, fifth, and the blast an octave down
        &[s(0, 2), s(0, 2), s(4, 4), s(0, 8)],
        // the leap a slide could not make: up an octave and a step back
        &[s(0, 4), s(7, 4), s(6, 4), s(4, 4)],
    ],
};
