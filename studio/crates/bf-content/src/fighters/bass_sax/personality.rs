//! BASS SAX's musical personality (a Studio fighter: its motifs are its own, written for it): the two-beat bass
//! line of a 1920s dance band, a hot break that climbs out of it, and a honk that falls away.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BASS SAX's personality.
pub static PERSONALITY: Personality = Personality {
    home: 34, // B flat 1, the horn's own key
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (32, 58),
    rhythms: &[
        // two-beat: 1 and 3, with a pick-up into the next bar
        &[0, 8, 14],
        // the bounce: every beat, the off-beats short
        &[0, 4, 8, 12],
        // a break: a run of eighths
        &[0, 2, 4, 6, 8, 10, 12],
    ],
    intervals: &[7, 5, 12],
    ornament: Ornament::Stab,
    roles: &[Role::Bass, Role::Answer],
    motifs: &[
        // the two-beat line: root, fifth, root, fifth and a step back down into the root
        &[s(0, 4), s(4, 4), s(0, 4), s(4, 2), s(-1, 2)],
        // the hot break: straight up the scale to the fifth above the octave
        &[s(0, 2), s(2, 2), s(4, 2), s(5, 1), s(6, 1), s(7, 2), s(9, 2), s(11, 4)],
        // the honk: a long note at the octave that falls away to the root
        &[s(7, 6), s(6, 2), s(4, 2), s(2, 2), s(0, 4)],
    ],
};
