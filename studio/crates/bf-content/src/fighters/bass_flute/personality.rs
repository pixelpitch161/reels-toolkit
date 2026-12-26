//! BASS FLUTE's musical personality (a Studio fighter: its motifs are its own, written for it): low and unhurried in a
//! minor mode, half a bar's breath to a phrase, creeping by step and then one wide, quiet leap, as the low flutes of
//! 1960s and 70s spy music do.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// BASS FLUTE's personality.
pub static PERSONALITY: Personality = Personality {
    home: 55, // G3
    scale: [0, 2, 3, 5, 7, 9, 10],
    register: (48, 79),
    rhythms: &[&[0, 6, 8, 12], &[0, 3, 6, 12], &[0, 4, 7, 8, 14]],
    intervals: &[1, 2, 7, 10],
    ornament: Ornament::Grace,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // on tiptoe: three steps up, a wait, a leap to the seventh and a long sigh
        &[s(0, 3), s(1, 3), s(2, 2), s(6, 6), s(4, 2)],
        // round the corner: down the scale by step and back up to look
        &[s(4, 4), s(3, 2), s(2, 2), s(1, 2), s(0, 4), s(2, 2)],
        // the tip taps: two short notes and a held one
        &[s(0, 1), s(0, 3), s(4, 8), s(3, 4)],
    ],
};
