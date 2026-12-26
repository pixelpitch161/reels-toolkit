//! BASS OBOE's attacks as they are heard, as `bf-shows/src/fighters/bass_oboe.rs` draws them. What it says is tick, tock:
//! two keys without a tone, and time goes by. A double reed cannot slap, and a growl chokes it: it clicks, breathes, sags
//! and slides.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, S, T};
use super::ways::*;
use super::{N, Row, n, own, row};
use crate::composer2::idiom::Way;

/// A note that grows old: clear at first, then flat, and shaking.
const GROWS_OLD: &[Way] = &[Way::Vibrato(70.0), Way::Slide(-150.0), Way::Hairpin(1.0, 0.4)];
/// What does it see there? An old back, bent slowly; and what it says when it goes.
const ASKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.4, 0.9)];
const BENDS: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(-500.0),
    Way::Hairpin(0.8, 0.4),
];
const BLAT: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-300.0),
    Way::Hairpin(1.0, 0.3),
];
/// A petal that falls; the last one, held tight; a stalk that bows.
const PETAL: &[Way] = &[Way::Slide(-250.0), Way::Hairpin(1.0, 0.2)];
const HELD_TIGHT: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Wobble(40.0, 12.0),
    Way::Hairpin(0.4, 0.9),
];
const BOWS: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(-700.0),
    Way::Hairpin(0.9, 0.2),
];
/// A balloon: blown up, and tight; a hand's breadth of it goes slack; it scrapes over the page; pfff. And its ribbon.
const BLOWN_UP: &[Way] = &[Way::Slide(800.0), Way::Hairpin(0.4, 1.0)];
const SLACK: &[Way] = &[Way::Slide(260.0), Way::Hairpin(1.0, 0.5)];
const SCRAPES: &[Way] = &[Way::Wobble(80.0, 16.0), Way::Slide(-150.0)];
const PFFF: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-900.0),
    Way::Hairpin(1.0, 0.05),
];
const THIN_LINE: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(500.0),
    Way::Hairpin(0.4, 0.8),
];
/// Low and blunt, with a cushion on it: something parks on you. And a beep, as it backs.
const BLUNT: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Fall(-150.0)];
const BEEP: &[Way] = STOP;
/// A ring that flies out, wider and wider; one that comes home, and hangs; one that slides down like a pair of trousers.
const FLIES_OUT: &[Way] = &[Way::Slide(700.0), Way::Hairpin(0.5, 1.0)];
const HANGS: &[Way] = &[Way::Wobble(70.0, 4.0), Way::Slide(-200.0), Way::Hairpin(0.8, 0.3)];
const TROUSERS: &[Way] = &[Way::Slide(-900.0), Way::Hairpin(0.9, 0.6)];
/// Sand that runs down, and that runs the other way; a cork in a neck; a plop; out of the heap.
const SAND: &[Way] = &[
    Way::Tech(Technique::AirTone),
    Way::Slide(-400.0),
    Way::Hairpin(0.4, 1.0),
];
const SAND_TURNED: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(700.0), Way::Hairpin(0.4, 1.0)];
const STUCK: &[Way] = &[Way::Slide(150.0), Way::Staccato];
const PLOP: &[Way] = &[Way::Fall(-700.0), Way::Staccato];
const DIGS_OUT: &[Way] = &[Way::Slide(500.0), Way::Hairpin(0.4, 1.0)];

/// What the endings of the ordinary attack share: tick, tock; and time goes faster.
const YEARS: &[N] = &[
    n(-4.0, 0.12, C(3)).by(CLICK).db(4.0),
    n(-3.0, 0.12, C(0)).by(CLICK).db(4.0),
    n(-2.0, 0.12, C(3)).by(CLICK).db(4.0),
    n(-1.5, 0.12, C(0)).by(CLICK).db(4.0),
    n(-1.0, 0.12, C(3)).by(CLICK).db(5.0),
    n(-0.75, 0.12, C(0)).by(CLICK).db(5.0),
];

pub(super) const ROWS: [Row; 1] = [row(
    "BASS OBOE",
    [
        // Time flies, the peanut: tick, tock, tick tock tick tock; a note that grows old; oh?, a peanut; down it bends, so slowly;
        // CRACK, its back; shuffle, shuffle, and a sigh. With you gone the peanut grows old; tick, tock, tick
        own(
            YEARS,
            &[
                &[n(0.0, 0.9, C(0)).by(GROWS_OLD)],
                &[n(0.0, 0.08, C(3)).with(&[C(2)]).by(STOP), n(0.09, 0.35, L(0)).by(BLAT)],
            ],
        )
        .act(&[
            n(1.0, 0.3, C(2)).by(ASKS).db(-2.0),
            n(1.5, 0.7, C(1)).by(BENDS).db(-2.0),
            n(3.25, 0.14, C(0)).by(STAC).db(-3.0),
            n(3.5, 0.14, C(-1)).by(STAC).db(-3.0),
            n(3.7, 0.25, C(0)).by(SIGH).db(-2.0),
        ])
        .alone(&[
            n(1.0, 0.3, C(2)).by(ASKS).db(-2.0),
            n(1.5, 0.7, C(1)).by(GROWS_OLD).db(-4.0),
            n(3.0, 0.12, C(3)).by(CLICK).db(4.0),
            n(3.25, 0.12, C(0)).by(CLICK).db(3.0),
            n(3.7, 0.12, C(3)).by(CLICK).db(2.0),
        ]),
        // PARKING: tick, tock, tick, tock, and never late: her indicator; and that was you; tock, beep: she backs; and that was
        // you; tock; you; tock, beep; you; and off she goes, tock. With you gone it is tick, tock, tick, and out
        own(
            &[
                n(-4.0, 0.12, C(3)).by(CLICK).db(4.0),
                n(-3.5, 0.12, C(0)).by(CLICK).db(3.0),
                n(-3.0, 0.12, C(3)).by(CLICK).db(4.0),
                n(-2.5, 0.12, C(0)).by(CLICK).db(3.0),
                n(-2.0, 0.12, C(3)).by(CLICK).db(4.0),
                n(-1.5, 0.12, C(0)).by(CLICK).db(3.0),
                n(-1.0, 0.12, C(3)).by(CLICK).db(4.0),
            ],
            &[
                &[n(0.0, 0.35, L(1)).by(BLUNT), n(0.01, 0.12, C(3)).by(CLICK).db(4.0)],
                &[n(0.0, 0.35, L(0)).by(BLUNT), n(0.01, 0.12, C(3)).by(CLICK).db(4.0)],
                &[n(0.0, 0.35, L(1)).by(BLUNT), n(0.01, 0.12, C(3)).by(CLICK).db(4.0)],
                &[
                    n(0.0, 0.45, L(0)).with(&[L(2)]).by(BLUNT),
                    n(0.01, 0.12, C(3)).by(CLICK).db(4.0),
                ],
            ],
        )
        .act(&[
            n(0.5, 0.12, C(0)).by(CLICK).db(3.0),
            n(0.75, 0.15, T(1)).by(BEEP).db(-4.0),
            n(1.5, 0.12, C(0)).by(CLICK).db(3.0),
            n(2.5, 0.12, C(0)).by(CLICK).db(3.0),
            n(2.75, 0.15, T(1)).by(BEEP).db(-4.0),
            n(3.5, 0.12, C(0)).by(CLICK).db(3.0),
        ])
        .alone(&[
            n(0.5, 0.12, C(0)).by(CLICK).db(3.0),
            n(1.0, 0.12, C(3)).by(CLICK).db(4.0),
            n(1.5, 0.12, C(0)).by(CLICK).db(3.0),
        ]),
        // SATURN RETURNS: two soft chords, to and fro: the old man's own tick and tock; one long note, wider and wider, out over
        // the page; home it comes, and hangs crooked; down it slides, clonk; oh. With you gone they go to and fro
        own(
            &[
                n(-4.0, 0.9, C(2)).with(&[C(0)]).by(SOFT),
                n(-3.0, 0.9, S(3)).with(&[S(-1)]).by(SOFT),
                n(-2.0, 0.9, C(2)).with(&[C(0)]).by(SOFT).db(1.0),
                n(-1.0, 0.45, S(3)).with(&[S(-1)]).by(SOFT),
            ],
            &[
                &[n(0.0, 1.2, C(0)).with(&[L(0)]).by(FLIES_OUT)],
                &[n(0.0, 0.25, C(2)).with(&[C(0)]).by(STAC)],
            ],
        )
        .act(&[
            n(2.0, 0.6, C(1)).by(HANGS).db(-3.0),
            n(2.75, 0.3, C(0)).by(TROUSERS).db(-2.0),
            n(3.1, 0.2, L(0)).with(&[L(1)]).by(STOP).db(1.0),
            n(3.5, 0.25, C(2)).by(ASKS).db(-5.0),
        ])
        .alone(&[
            n(1.0, 0.9, C(2)).with(&[C(0)]).by(SOFT).db(-2.0),
            n(2.0, 0.9, S(3)).with(&[S(-1)]).by(SOFT).db(-3.0),
            n(3.0, 0.9, C(2)).with(&[C(0)]).by(SOFT).db(-4.0),
        ]),
        // THE LAST GRAIN: sand; sand; mmf, the cork; and in the hush one grain: tick; plop; plop; plop, each lower; out of the heap;
        // alive, hop, hop; and the glass is turned: sand. With you gone it is one grain
        own(
            &[
                n(-4.0, 0.95, C(2)).by(SAND).db(3.0),
                n(-3.0, 0.95, C(1)).by(SAND).db(3.0),
                n(-2.0, 0.2, C(0)).by(STUCK),
                n(-1.0, 0.12, T(0)).by(CLICK).db(6.0),
            ],
            &[
                &[n(0.0, 0.4, C(2)).with(&[L(0)]).by(PLOP)],
                &[n(0.0, 0.35, C(1)).with(&[L(0)]).by(PLOP)],
                &[n(0.0, 0.35, C(0)).with(&[L(0)]).by(PLOP)],
            ],
        )
        .act(&[
            n(1.75, 0.3, C(0)).by(DIGS_OUT).db(-3.0),
            n(2.5, 0.15, C(1)).by(STAC),
            n(2.7, 0.2, C(3)).by(STAC),
            n(3.0, 0.45, C(0)).by(SAND_TURNED).db(3.0),
            n(3.5, 0.45, C(2)).by(SAND).db(2.0),
        ])
        .alone(&[n(1.5, 0.12, T(0)).by(CLICK).db(6.0)])
        .band(&[(-1.5, -0.5, -20.0)]),
    ],
)
.again(&[
    // ... one summer: up it shoots, plop, a daisy; a petal; a petal, lower; it holds the last one, trembling; that one, too; and
    // the bald stalk bows. All of it off nothing, if need be
    own(
        YEARS,
        &[
            &[
                n(0.0, 0.14, C(-1)).with(&[L(0)]).by(STOP),
                n(0.15, 0.14, C(0)).by(STAC),
                n(0.3, 0.14, C(1)).by(STAC),
                n(0.5, 0.25, C(3)).by(PLOP),
            ],
            &[n(0.0, 0.5, C(0)).with(&[C(-1)]).by(FALLS)],
        ],
    )
    .stays(&[
        n(1.0, 0.35, C(3)).by(PETAL).db(-2.0),
        n(1.5, 0.35, C(2)).by(PETAL).db(-2.0),
        n(2.0, 0.42, C(1)).by(HELD_TIGHT).db(-2.0),
        n(3.0, 0.8, C(-1)).by(BOWS).db(-1.0),
    ]),
    // ... after the party: a squeak: it is blown up, and how it shines; the same squeak, lower, shorter; lower, shorter; it scrapes
    // along the page; pfff; and its ribbon looks for you: there? There? With you gone it gets up by itself, and looks
    own(
        YEARS,
        &[
            &[
                n(0.0, 0.12, C(0)).with(&[L(0)]).by(STOP),
                n(0.13, 0.5, C(1)).by(BLOWN_UP),
            ],
            &[n(0.0, 0.7, C(0)).by(PFFF)],
        ],
    )
    .act(&[
        n(1.0, 0.35, C(1)).by(SLACK).db(-1.0),
        n(1.5, 0.25, C(0)).by(SLACK).db(-2.0),
        n(2.0, 0.4, C(-1)).by(SCRAPES).db(-2.0),
        n(3.0, 0.3, C(2)).by(ASKS).db(-4.0),
        n(3.4, 0.3, C(1)).by(ASKS).db(-5.0),
    ])
    .alone(&[
        n(0.75, 0.4, C(1)).by(THIN_LINE).db(-3.0),
        n(1.5, 0.3, C(2)).by(ASKS).db(-3.0),
        n(2.35, 0.3, C(1)).by(ASKS).db(-4.0),
        n(3.0, 0.3, C(2)).by(ASKS).db(-5.0),
    ]),
])];
