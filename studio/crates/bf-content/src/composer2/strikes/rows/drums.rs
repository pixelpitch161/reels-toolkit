//! The drums, the marimba and the kits. A drum has no notes to speak with, so its rows are written in pieces, strokes
//! and how far apart they fall.

use bf_sound::voice::engine2::play::{Mallet, Technique};

use super::P::{C, K, L, S};
use super::ways::STAC;
use super::{Row, by_path, n, own, row};
use crate::composer2::idiom::Way;

/// The pieces of a kit, by their General MIDI numbers.
const KICK: super::P = K(36);
const STICKS: super::P = K(37);
const SNARE: super::P = K(38);
const RIM: super::P = K(40);
const FLOOR: super::P = K(41);
const LOW_TOM: super::P = K(45);
const HIGH_TOM: super::P = K(48);
const HAT: super::P = K(42);
const CRASH: super::P = K(49);
const RIDE: super::P = K(51);
const CUP: super::P = K(53);
/// A snare drum's head.
const HEAD: super::P = K(72);

/// A stick laid over the rim; the rim and the head together; the rim alone.
const CROSS: &[Way] = &[Way::Tech(Technique::CrossStick)];
const RIMSHOT: &[Way] = &[Way::Tech(Technique::Rimshot)];
const RIM_ALONE: &[Way] = &[Way::Tech(Technique::Rimshot), Way::At(1.0)];
/// Two strokes that are almost one, and three.
const FLAM: &[Way] = &[Way::Tech(Technique::Flam)];
const DRAG: &[Way] = &[Way::Tech(Technique::Drag)];
/// The snares off: a tap on tiptoe; a brush.
const TIPTOE: &[Way] = &[Way::Tech(Technique::SnaresOff)];
const BRUSH: &[Way] = &[Way::Tech(Technique::BrushSweep)];
/// A buzz, and one that grows.
const BUZZ: &[Way] = &[Way::Tech(Technique::PressRoll)];
const BUZZ_UP: &[Way] = &[Way::Tech(Technique::PressRoll), Way::Hairpin(0.15, 1.0)];
/// A roll, one that comes, and one that goes.
const ROLL: &[Way] = &[Way::Tech(Technique::Roll)];
const ROLL_UP: &[Way] = &[Way::Tech(Technique::Roll), Way::Hairpin(0.15, 1.0)];
const ROLL_AWAY: &[Way] = &[Way::Tech(Technique::Roll), Way::Hairpin(1.0, 0.1)];
/// The stick left lying on it: no ring at all.
const DEAD: &[Way] = &[Way::Tech(Technique::DeadStroke)];
/// A mallet's birch shaft, one wound hard, one wound soft.
const SHAFT: &[Way] = &[Way::Tech(Technique::CrossStick)];
const HARD: &[Way] = &[Way::Mallet(Mallet::HardYarn)];
const SOFT: &[Way] = &[Way::Mallet(Mallet::SoftYarn)];
const SNORES: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::SoftYarn),
    Way::Hairpin(0.2, 0.8),
];

pub(super) const ROWS: [Row; 5] = [
    row(
        "DRUMS",
        [
            // Drumhead rings: one, two, three, four; a drum over the head; and the sticks play on it
            own(
                &[
                    n(-3.0, 0.2, STICKS).db(3.0),
                    n(-2.5, 0.2, STICKS).db(3.0),
                    n(-2.0, 0.2, STICKS).db(3.0),
                    n(-1.5, 0.2, STICKS).db(3.0),
                    n(-1.0, 0.3, HIGH_TOM),
                ],
                &[&[n(0.0, 0.17, RIM), n(0.17, 0.17, LOW_TOM), n(0.34, 0.6, FLOOR)]],
            )
            .act(&[
                n(1.0, 0.2, RIM),
                n(1.5, 0.2, STICKS),
                n(1.75, 0.2, STICKS),
                n(2.0, 0.2, RIM),
                n(2.5, 0.2, STICKS).db(-1.0),
                n(3.0, 0.2, RIM).db(-1.0),
            ]),
            // DRUM ROLL: it rolls, and rolls; ba, dum; tss
            own(
                &[
                    n(-4.0, 0.2, SNARE).db(-9.0),
                    n(-3.75, 0.2, SNARE).db(-8.0),
                    n(-3.5, 0.2, SNARE).db(-8.0),
                    n(-3.25, 0.2, SNARE).db(-7.0),
                    n(-3.0, 0.2, SNARE).db(-6.0),
                    n(-2.75, 0.2, SNARE).db(-6.0),
                    n(-2.5, 0.2, SNARE).db(-5.0),
                    n(-2.25, 0.2, SNARE).db(-5.0),
                    n(-2.0, 0.2, SNARE).db(-4.0),
                    n(-1.75, 0.2, SNARE).db(-3.0),
                    n(-1.5, 0.2, SNARE).db(-2.0),
                    n(-1.25, 0.2, SNARE).db(-1.0),
                    n(-1.0, 0.2, SNARE),
                    n(-0.75, 0.2, SNARE),
                ],
                &[
                    &[n(0.0, 0.6, HIGH_TOM)],
                    &[n(0.0, 0.6, FLOOR)],
                    &[n(0.0, 0.2, SNARE).with(&[CRASH])],
                ],
            ),
            // CRASH CYMBAL: four are dealt; the last one hits; and wobbles to rest like a coin
            own(
                &[
                    n(-4.0, 0.3, CUP),
                    n(-3.5, 0.3, RIDE),
                    n(-3.0, 0.3, CUP),
                    n(-2.5, 0.3, RIDE),
                    n(-1.0, 0.4, HAT),
                ],
                &[
                    &[n(0.0, 1.0, CRASH).with(&[LOW_TOM])],
                    &[n(0.0, 1.0, RIDE).with(&[HIGH_TOM])],
                    &[n(0.0, 1.0, CRASH).with(&[FLOOR])],
                ],
            )
            .stays(&[
                n(1.5, 0.2, RIDE),
                n(2.0, 0.2, RIDE).db(-1.0),
                n(2.4, 0.2, RIDE).db(-2.0),
                n(2.7, 0.17, RIDE).db(-3.0),
                n(2.95, 0.15, RIDE).db(-4.0),
                n(3.15, 0.15, RIDE).db(-5.0),
                n(3.3, 0.15, RIDE).db(-6.0),
            ]),
            // DOUBLE KICK: the skin is screwed tight, a turn a beat; stomp, stomp; and it bounces
            own(
                &[
                    n(-4.0, 0.3, FLOOR),
                    n(-3.0, 0.3, LOW_TOM),
                    n(-2.0, 0.3, HIGH_TOM),
                    n(-1.75, 0.3, HIGH_TOM),
                    n(-1.0, 0.3, HIGH_TOM),
                    n(-0.75, 0.3, HIGH_TOM),
                ],
                &[
                    &[n(0.0, 0.45, KICK).with(&[FLOOR])],
                    &[n(0.0, 0.8, KICK).with(&[CRASH])],
                ],
            )
            .act(&[
                n(1.5, 0.3, FLOOR),
                n(2.25, 0.3, FLOOR).db(-2.0),
                n(2.75, 0.3, FLOOR).db(-4.0),
                n(3.1, 0.3, FLOOR).db(-6.0),
            ]),
        ],
    ),
    row(
        "SNARE DRUM",
        [
            // Paradiddle: a woodpecker: heels, heels; tok, tok, tok, tok; stuck; and off, like a cork
            own(
                &[
                    n(-4.0, 0.2, HEAD).by(CROSS),
                    n(-3.0, 0.2, HEAD).by(CROSS),
                    n(-2.0, 0.2, HEAD).by(CROSS),
                    n(-1.5, 0.95, HEAD).by(BUZZ_UP).db(-4.0),
                ],
                &[
                    &[n(0.0, 0.3, HEAD).by(CROSS)],
                    &[n(0.0, 0.3, HEAD).by(CROSS)],
                    &[n(0.0, 0.3, HEAD).by(CROSS)],
                    &[n(0.0, 0.3, HEAD).by(RIMSHOT)],
                ],
            )
            .stays(&[n(2.25, 0.4, HEAD).by(BUZZ).db(-3.0), n(2.75, 0.2, HEAD).by(RIM_ALONE)]),
            // FLAM: on tiptoe; a tap, nothing at all; and then a tree trunk
            own(
                &[
                    n(-4.0, 0.2, HEAD).by(TIPTOE).db(-3.0),
                    n(-3.0, 0.2, HEAD).by(TIPTOE).db(-3.0),
                    n(-2.0, 0.2, HEAD).by(TIPTOE).db(-3.0),
                    n(-1.0, 0.2, HEAD).by(TIPTOE).db(-3.0),
                ],
                &[&[n(0.0, 0.2, HEAD).by(TIPTOE).soft()], &[n(0.0, 0.6, HEAD).by(FLAM)]],
            )
            .under(-6.0),
            // RIMSHOT: whack; it runs all the way round the rim; and into the net
            own(
                &[
                    n(-4.0, 0.9, HEAD).by(BRUSH),
                    n(-2.0, 0.2, HEAD).by(TIPTOE),
                    n(-1.0, 0.4, HEAD).by(BRUSH),
                ],
                &[&[n(0.0, 0.6, HEAD).by(RIM_ALONE), n(0.17, 0.4, HEAD).by(DRAG)]],
            )
            .stays(&[
                n(1.0, 0.15, HEAD).by(RIM_ALONE).pan(-0.8),
                n(1.33, 0.15, HEAD).by(RIM_ALONE).pan(-0.3),
                n(1.67, 0.15, HEAD).by(RIM_ALONE).pan(0.3),
                n(2.0, 0.15, HEAD).by(RIM_ALONE).pan(0.8),
                n(2.33, 0.15, HEAD).by(RIM_ALONE).pan(0.2),
                n(2.75, 0.8, HEAD).by(BRUSH),
            ]),
            // BUZZ ROLL: a saw starts; it goes round you, a bite an eighth; silence; and the piece falls out: clonk
            own(
                &[n(-4.0, 1.9, HEAD).by(BUZZ_UP), n(-2.0, 1.45, HEAD).by(BUZZ_UP)],
                &[
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                ],
            )
            .stays(&[n(3.0, 0.3, HEAD).by(RIM_ALONE)]),
        ],
    ),
    row(
        "BASS DRUM",
        [
            // Steamroller: a run-up; the kick; and the net throws it back
            own(
                &[
                    n(-4.0, 0.4, C(0)),
                    n(-3.0, 0.4, C(1)),
                    n(-2.0, 0.24, C(0)),
                    n(-1.75, 0.24, C(1)),
                    n(-1.5, 0.24, C(2)),
                    n(-1.0, 0.24, C(2)),
                ],
                &[&[n(0.0, 0.7, C(2)).by(FLAM)]],
            )
            .stays(&[n(1.0, 0.9, C(3)).by(ROLL_AWAY), n(2.0, 0.4, C(1)).db(-2.0)]),
            // FOUL PLAY: a tackle; the whistle; and a card
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(DEAD),
                    n(-3.0, 0.3, C(0)).by(DEAD),
                    n(-2.0, 0.24, C(1)).by(DEAD),
                    n(-1.5, 0.24, C(1)).by(DEAD),
                    n(-1.0, 0.24, C(2)).by(DEAD),
                    n(-0.75, 0.24, C(2)).by(DEAD),
                ],
                &[
                    &[n(0.0, 0.17, C(4)).by(CROSS), n(0.18, 0.6, C(0))],
                    &[n(0.0, 0.5, C(5)).by(ROLL)],
                ],
            )
            .stays(&[
                n(0.6, 0.35, C(6)).by(ROLL),
                n(1.0, 0.2, C(4)).by(CROSS),
                n(2.0, 0.2, C(4)).by(CROSS),
            ]),
            // DRIBBLE: bounced, lower and quicker; round one after the other; and a foot on top
            own(
                &[
                    n(-4.0, 0.5, C(3)),
                    n(-3.0, 0.4, C(3)),
                    n(-2.25, 0.3, C(3)),
                    n(-1.67, 0.3, C(3)),
                    n(-1.25, 0.2, C(3)),
                    n(-0.9, 0.2, C(3)),
                ],
                &[
                    &[n(0.0, 0.2, C(4)).by(DEAD), n(0.25, 0.25, C(3))],
                    &[n(0.0, 0.2, C(3)).by(DEAD), n(0.25, 0.25, C(2))],
                    &[n(0.0, 0.2, C(4)).by(DEAD), n(0.25, 0.25, C(1))],
                    &[n(0.0, 0.2, C(3)).by(DEAD), n(0.25, 0.7, C(0))],
                ],
            )
            .stays(&[n(2.75, 0.3, C(2)).by(DEAD)]),
            // SUDDEN DEATH: it is kept up: one, two, three, four; the volley, right at us; it slides down the glass
            own(
                &[n(-4.0, 1.8, C(2)).by(ROLL_UP), n(-2.0, 1.45, C(3)).by(ROLL_UP)],
                &[
                    &[n(0.0, 0.4, C(3))],
                    &[n(0.0, 0.4, C(4))],
                    &[n(0.0, 0.4, C(5))],
                    &[n(0.0, 0.4, C(6))],
                    &[n(0.0, 1.0, L(0)).with(&[C(2)]).by(FLAM)],
                ],
            )
            .stays(&[
                n(2.75, 0.2, C(6)).by(CROSS).db(-2.0),
                n(3.0, 0.2, C(5)).by(CROSS).db(-3.0),
                n(3.25, 0.2, C(4)).by(CROSS).db(-4.0),
                n(3.5, 0.3, C(1)).by(DEAD).db(-2.0),
            ]),
        ],
    ),
    by_path("TIMPANI"),
    row(
        "MARIMBA",
        [
            // Mallet run: a marble is knocked off, and plays every bar on its way; bonk; and plinks to rest on the last
            own(
                &[
                    n(-2.5, 0.2, C(0)).by(SHAFT),
                    n(-2.25, 0.24, S(7)),
                    n(-2.0, 0.24, S(6)),
                    n(-1.75, 0.24, S(5)),
                    n(-1.5, 0.24, S(4)),
                    n(-1.25, 0.24, S(3)),
                    n(-1.0, 0.24, S(2)),
                    n(-0.75, 0.24, S(1)),
                ],
                &[&[n(0.0, 0.7, C(-2)).with(&[C(1)]).by(HARD)]],
            )
            .stays(&[
                n(1.0, 0.3, S(8)),
                n(1.5, 0.24, S(8)).db(-1.0),
                n(1.8, 0.2, S(8)).db(-3.0),
                n(2.05, 0.2, S(8)).db(-5.0),
            ]),
            // TREMOLO: moles look out; whack, whack, whack
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(STAC),
                    n(-3.0, 0.2, C(3)).by(STAC),
                    n(-2.0, 0.2, C(1)).by(STAC),
                    n(-1.0, 0.45, C(4)).by(ROLL_UP),
                ],
                &[
                    &[n(0.0, 0.14, C(3)).by(SHAFT), n(0.15, 0.6, C(2)).by(ROLL)],
                    &[n(0.0, 0.14, C(4)).by(SHAFT), n(0.15, 0.6, C(1)).by(ROLL)],
                    &[n(0.0, 0.14, C(2)).by(SHAFT), n(0.15, 0.9, C(0)).by(ROLL)],
                ],
            ),
            // DEAD STROKE: a sloth, for once in a hurry; ever so softly it is laid on; and it goes back to sleep
            own(
                &[
                    n(-3.0, 0.4, C(0)).by(SOFT).db(-3.0),
                    n(-2.0, 0.4, C(-1)).by(SOFT).db(-6.0),
                ],
                &[&[n(0.0, 0.3, C(-1)).by(DEAD).soft()]],
            )
            .stays(&[
                n(2.0, 0.6, C(-2)).by(SNORES).db(-3.0),
                n(3.0, 0.6, C(-1)).by(SNORES).db(-4.0),
            ])
            .under(-5.0)
            .band(&[(-1.5, 1.9, -14.0)]),
            // FIVE OCTAVES: a toy, three notes; an armful; and the whole of it, from the top to the bottom
            own(
                &[
                    n(-4.0, 0.2, C(6)).by(SHAFT),
                    n(-3.0, 0.2, C(5)).by(SHAFT),
                    n(-2.75, 0.2, C(6)).by(SHAFT),
                    n(-2.5, 0.2, C(7)).by(SHAFT),
                    n(-2.0, 1.45, C(3)).by(ROLL_UP),
                ],
                &[
                    &[n(0.0, 0.45, C(6)).with(&[C(5), C(4)]).by(HARD)],
                    &[n(0.0, 0.45, C(4)).with(&[C(3), C(2)]).by(HARD)],
                    &[n(0.0, 0.45, C(2)).with(&[C(1), C(0)]).by(HARD)],
                    &[n(0.0, 1.2, C(0)).with(&[C(-1), C(-2)]).by(HARD)],
                ],
            ),
        ],
    ),
];
