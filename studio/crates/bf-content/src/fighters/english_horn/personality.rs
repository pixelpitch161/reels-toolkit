//! ENGLISH HORN's musical personality: its register, rhythms, intervals, ornament, roles and the signature motifs
//! the composer builds its line and victory solo from. A Studio fighter with no episodes of its own, so its motifs
//! are written for it: the swan's long, falling solo line, and the shepherd's call of the pastoral scenes the English
//! horn is written for.

use crate::personality::{Ornament, Personality, Role, Step};

const fn s(deg: i8, len: u8) -> Step {
    Step { deg, len }
}

/// ENGLISH HORN's personality.
pub static PERSONALITY: Personality = Personality {
    home: 57, // A 3: the swan's key, a minor key a fifth under the oboe's A
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: (52, 77),
    rhythms: &[
        // the swan's line: a long note, then a slow fall
        &[0, 6, 8, 12],
        // the call: three notes, held
        &[0, 2, 4],
        // the glide: long notes a half bar apart
        &[0, 8],
    ],
    intervals: &[2, 1, 3, 5],
    ornament: Ornament::Grace,
    roles: &[Role::Melody, Role::Answer],
    motifs: &[
        // the swan: a long note held, then falling by steps, and a turn back up
        &[s(4, 6), s(3, 2), s(2, 4), s(1, 2), s(2, 2), s(0, 8)],
        // the call: up a fourth and back, held
        &[s(0, 2), s(3, 2), s(0, 4)],
        // the river: a slow rise that falls away a third
        &[s(0, 4), s(1, 4), s(2, 4), s(4, 6), s(2, 6)],
    ],
};
