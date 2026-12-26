//! BASS RECORDER's musical personality: a calm renaissance dance tune that walks by step, low for a recorder and high for a bass.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BASS RECORDER's personality.
pub static PERSONALITY: Personality = Personality {
    home: 60, // C4, in the warm middle of an F bass
    scale: [0, 2, 4, 5, 7, 9, 11],
    register: (53, 74),
    rhythms: &[&[0, 4, 8], &[0, 4, 8, 12], &[0, 6, 8, 12]],
    intervals: &[2, 3, 5],
    ornament: Ornament::Grace,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // the only song it knows: mi re do, held
        &[s(2, 4), s(1, 4), s(0, 8)],
        // its third bar, turned to face up: do do re re, mi
        &[s(0, 2), s(0, 2), s(1, 2), s(1, 2), s(2, 8)],
    ],
};
