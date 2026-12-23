//! BASS OBOE's musical personality: its register, rhythms, intervals, ornament, roles and the signature motifs the
//! composer builds its line and victory solo from. A Studio fighter with no episodes of its own, so its motifs are
//! written for it: slow, stepwise, sighing lines over a ticking clock, and a chime.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BASS OBOE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 52, // E 3: low on the instrument, a minor key
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (47, 77),
    rhythms: &[
        // the sigh: a long note, then its fall
        &[0, 8, 12],
        // the clock: four even steps
        &[0, 4, 8, 12],
        // a long breath
        &[0, 12],
    ],
    intervals: &[1, 2, 5, 7],
    ornament: Ornament::Grace,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // the old man's walk: down by steps, each as slow as the last
        &[s(4, 4), s(3, 4), s(2, 4), s(1, 4), s(0, 8)],
        // a leap up to begin with, then a long fall
        &[s(0, 2), s(5, 6), s(4, 4), s(3, 2), s(2, 2), s(1, 8)],
        // the quarter chime: four notes of the hour
        &[s(2, 4), s(0, 4), s(1, 4), s(-3, 8)],
    ],
};
