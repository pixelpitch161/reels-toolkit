//! VIBRAPHONE's attacks as they are heard, as `bf-shows/src/fighters/vibraphone.rs` draws them: wool on metal, the pedal
//! down, and the motor, so slow that a chord breathes in and out. Nothing here is sharp but what wakes you.

use bf_sound::voice::engine2::play::{Mallet, Technique};

use super::P::{C, H, L, S, T};
use super::{Row, n, own, row};
use crate::composer2::idiom::Way;

/// A step, a hoof, a stroke of the lullaby: wool, and the bar rings on.
const WOOL: &[Way] = &[Way::Mallet(Mallet::SoftYarn), Way::Pedal(1.0)];
/// Somebody asleep: the motor turns once in a breath.
const BREATHES: &[Way] = &[Way::Mallet(Mallet::SoftYarn), Way::Pedal(1.0), Way::Wobble(25.0, 1.3)];
/// The wool left lying on the bar: bonk, a pat, a paw.
const BONK: &[Way] = &[Way::Tech(Technique::DeadStroke), Way::Mallet(Mallet::SoftYarn)];
/// The same, hard: a knock from under the bed, a leg that goes.
const KNOCK: &[Way] = &[Way::Tech(Technique::DeadStroke), Way::Mallet(Mallet::HardYarn)];
/// Stopped at once: tucked in tight; two noses that meet.
const TUCKS: &[Way] = &[Way::Mallet(Mallet::SoftYarn), Way::Stop];
const FRIGHT: &[Way] = &[Way::Mallet(Mallet::HardYarn), Way::Wobble(25.0, 11.0)];
/// All four mallets, hard.
const FOUR: &[Way] = &[Way::Mallet(Mallet::HardYarn)];
/// A sheep on a fence: the motor at its fastest, and the bar gives under it; a round one; and one that is no sheep.
const BOING: &[Way] = &[
    Way::Mallet(Mallet::HardYarn),
    Way::Wobble(25.0, 8.0),
    Way::Slide(-100.0),
];
const ROUND_BOING: &[Way] = &[
    Way::Mallet(Mallet::SoftYarn),
    Way::Wobble(25.0, 6.0),
    Way::Slide(-100.0),
];
/// A yawn, a sag, a tune that runs down: a mallet dragged on the ringing bar.
const YAWNS: &[Way] = &[Way::Mallet(Mallet::SoftYarn), Way::Pedal(1.0), Way::Slide(-100.0)];
/// A long one: the bow at the bar's end; and one whose mouth stays open.
const LONG_YAWN: &[Way] = &[Way::Tech(Technique::Bowed), Way::Hairpin(0.6, 1.0), Way::Slide(-100.0)];
const STAYS_OPEN: &[Way] = &[Way::Tech(Technique::Bowed), Way::Hairpin(0.5, 1.0)];
/// Something comes, on wool; you hold your breath.
const COMES: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::SoftYarn),
    Way::Hairpin(0.25, 1.0),
];

pub(super) const ROWS: [Row; 1] = [row(
    "VIBRAPHONE",
    [
        // Bedtime. You walk in your sleep: it breathes; sand, a pinch of it; and a step, and a step, and a step; bonk; bonk, lower; a
        // few steps back, a run, and BONK; the gate opens; one step; and you lie there and breathe. And where nobody is left, a cap
        // walks on
        own(
            &[
                n(-4.0, 0.9, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
                n(-3.0, 0.08, T(0)).db(-6.0),
                n(-2.9, 0.08, T(1)).db(-7.0),
                n(-2.8, 0.08, T(2)).db(-8.0),
                n(-2.0, 0.4, C(0)).by(WOOL).db(-2.0),
                n(-1.5, 0.4, C(1)).by(WOOL).db(-3.0),
                n(-1.0, 0.4, C(0)).by(WOOL).db(-2.0),
            ],
            &[
                &[n(0.0, 0.3, C(0)).by(BONK)],
                &[n(0.0, 0.3, C(-1)).by(BONK)],
                &[n(0.0, 0.3, L(0)).with(&[L(2)]).by(BONK)],
            ],
        )
        .act(&[
            n(1.63, 0.12, C(0)).by(WOOL).db(-3.0),
            n(1.75, 0.12, C(1)).by(WOOL).db(-2.0),
            n(1.87, 0.12, C(2)).by(WOOL).db(-1.0),
            n(3.0, 0.2, C(2)).by(WOOL).db(-3.0),
            n(3.25, 0.2, C(0)).by(WOOL).db(-3.0),
            n(3.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
        ])
        .alone(&[
            n(2.5, 0.4, C(1)).by(WOOL).db(-3.0),
            n(3.0, 0.4, C(0)).by(WOOL).db(-4.0),
            n(3.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-5.0),
        ]),
        // COUNTING SHEEP: mi, mi, sol, a hop a note; boing; boing, a round one; the third has paws: one, and it stops; and it goes back
        // out, two, three; something comes; and BOING, all four mallets; and two sheep leave on the tips of their hooves. Where nobody
        // is left he takes one careful step over it
        own(
            &[
                n(-3.0, 0.9, C(1)).by(WOOL),
                n(-2.0, 0.9, C(1)).by(WOOL),
                n(-1.0, 0.48, C(2)).by(WOOL),
            ],
            &[
                &[n(0.0, 0.5, C(3)).by(BOING)],
                &[n(0.0, 0.5, C(0)).with(&[C(1)]).by(ROUND_BOING)],
                &[n(0.0, 0.6, C(2)).with(&[L(0), C(0), C(1)]).by(BOING)],
            ],
        )
        .act(&[
            n(1.5, 0.12, C(-1)).by(BONK).db(-3.0),
            n(2.0, 0.12, C(-1)).by(BONK).db(-3.0),
            n(2.25, 0.12, C(-2)).by(BONK).db(-5.0),
            n(2.5, 0.45, L(0)).by(COMES).db(-1.0),
            n(3.5, 0.1, C(3)).by(BONK).db(-4.0),
            n(3.75, 0.1, C(3)).by(BONK).db(-6.0),
        ])
        .alone(&[
            n(2.0, 0.12, C(-1)).by(BONK).db(-3.0),
            n(2.25, 0.12, C(-2)).by(BONK).db(-5.0),
            n(3.5, 0.4, C(3)).by(WOOL).db(-4.0),
        ]),
        // CONTAGIOUS: it yawns, long; and a note yawns, and the next, wider, and the next, wider still; you hold your breath; and you
        // yawn, and the next one, and the next; and the lamp, lowest of all; a smack of the lips; and everybody breathes. Where you are
        // gone your mouth is still open; and then it shuts
        own(
            &[
                n(-4.0, 0.95, C(-1)).by(LONG_YAWN),
                n(-3.0, 0.45, C(0)).with(&[C(1)]).by(YAWNS).db(-2.0),
                n(-2.5, 0.45, C(0)).with(&[C(2)]).by(YAWNS).db(-1.0),
                n(-2.0, 0.45, C(0)).with(&[C(3)]).by(YAWNS),
                n(-1.5, 0.95, C(2)).by(COMES),
            ],
            &[
                &[n(0.0, 0.9, C(0)).with(&[C(-2), C(2)]).by(YAWNS)],
                &[n(0.0, 0.9, C(-1)).with(&[C(-2), C(1)]).by(YAWNS)],
                &[n(0.0, 0.9, C(-2)).with(&[L(0), C(0)]).by(YAWNS)],
            ],
        )
        .act(&[
            n(2.0, 0.9, L(0)).by(LONG_YAWN),
            n(3.0, 0.08, C(2)).by(BONK).db(-3.0),
            n(3.12, 0.08, C(1)).by(BONK).db(-4.0),
            n(3.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
        ])
        .alone(&[
            n(1.5, 1.4, C(0)).by(STAYS_OPEN).db(-1.0),
            n(3.0, 0.08, C(2)).by(BONK).db(-3.0),
            n(3.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
        ]),
        // SWEET DREAMS: mi mi sol, over you go; mi mi sol; mi mi, and the last one sags; trip; and once more, slower, and slower still;
        // it sleeps; and it turns over: WHUMP. Where nobody is left to count, the tune stops a note early; and one eye opens
        own(
            &[
                n(-3.5, 0.22, C(1)).by(WOOL).db(-3.0),
                n(-3.25, 0.22, C(1)).by(WOOL).db(-3.0),
                n(-3.0, 0.45, C(2)).by(WOOL).db(-1.0),
                n(-2.5, 0.22, C(1)).by(WOOL).db(-3.0),
                n(-2.25, 0.22, C(1)).by(WOOL).db(-3.0),
                n(-2.0, 0.45, C(2)).by(WOOL).db(-1.0),
                n(-1.5, 0.22, C(1)).by(WOOL).db(-3.0),
                n(-1.25, 0.22, C(1)).by(WOOL).db(-3.0),
                n(-1.0, 0.48, C(2)).by(YAWNS).db(-1.0),
            ],
            &[
                &[n(0.0, 0.1, C(2)).by(KNOCK), n(0.14, 0.25, C(-1)).with(&[C(0)]).by(BONK)],
                &[n(0.0, 0.9, L(0)).with(&[L(1), L(2), L(3)]).by(WOOL)],
            ],
        )
        .act(&[
            n(1.5, 0.45, C(1)).by(WOOL).db(-3.0),
            n(2.0, 0.45, C(1)).by(BREATHES).db(-4.0),
            n(2.5, 0.45, C(2)).by(YAWNS).db(-5.0),
        ])
        .alone(&[
            n(1.5, 0.45, C(1)).by(WOOL).db(-3.0),
            n(2.0, 0.9, C(1)).by(BREATHES).db(-4.0),
            n(3.5, 0.1, T(0)).db(-4.0),
        ]),
    ],
)
.again(&[
    // it tucks you in: a wide chord, the blanket; a tuck on this side, closer; a tuck on that side; a bit more: four bars side by side,
    // too tight; and POP, up over all its bars; two steps back; and the first chord again: come. Where nobody is left it pats the
    // blanket: pat, pat; good
    own(
        &[
            n(-4.0, 0.9, L(0)).with(&[C(0), C(2)]).by(BREATHES).db(-2.0),
            n(-2.0, 0.9, L(2)).with(&[C(0), C(1)]).by(WOOL).db(-1.0),
        ],
        &[
            &[n(0.0, 0.3, C(0)).with(&[C(-2), C(1)]).by(TUCKS)],
            &[n(0.0, 0.3, C(0)).with(&[C(-1), S(1)]).by(TUCKS)],
            &[
                n(0.0, 0.1, L(0)).by(KNOCK),
                n(0.1, 0.06, S(0)),
                n(0.16, 0.06, S(1)),
                n(0.22, 0.06, S(2)),
                n(0.28, 0.06, S(3)),
                n(0.34, 0.06, S(4)),
                n(0.4, 0.06, S(5)),
                n(0.46, 0.06, S(6)),
                n(0.52, 0.3, C(3)).by(WOOL),
            ],
        ],
    )
    .act(&[
        n(1.5, 0.3, S(0)).with(&[S(1), S(2), S(3)]).by(TUCKS),
        n(2.75, 0.2, C(0)).by(WOOL).db(-3.0),
        n(3.0, 0.9, L(0)).with(&[C(0), C(2)]).by(BREATHES).db(-2.0),
    ])
    .alone(&[
        n(1.5, 0.15, C(0)).by(BONK).db(-2.0),
        n(1.8, 0.15, C(0)).by(BONK).db(-3.0),
        n(3.5, 0.45, L(0)).with(&[C(0), C(2)]).by(BREATHES).db(-3.0),
    ]),
    // and there is something under the bed: it breathes; the blanket goes up to your nose, a shiver; bump; BUMP; nose to nose, a half
    // step apart, high; crack, and four legs, one after the other; and it pulls the blanket over: the chord sags. Where nobody is left
    // it hops in, and breathes
    own(
        &[
            n(-4.0, 1.4, L(0)).with(&[L(2)]).by(BREATHES),
            n(-2.0, 0.9, C(2)).by(FRIGHT).db(-3.0),
        ],
        &[
            &[n(0.0, 0.3, L(0)).by(KNOCK)],
            &[n(0.0, 0.3, L(0)).with(&[L(1)]).by(KNOCK)],
            &[
                n(0.0, 0.14, L(0)).with(&[L(1), L(2), C(0)]).by(FOUR),
                n(0.16, 0.07, C(2)).by(KNOCK),
                n(0.25, 0.07, C(1)).by(KNOCK),
                n(0.34, 0.07, C(0)).by(KNOCK),
                n(0.43, 0.1, C(-1)).by(KNOCK),
            ],
        ],
    )
    .act(&[
        n(1.5, 0.4, H(12)).with(&[H(11)]).by(FRIGHT),
        n(3.0, 0.9, C(0)).with(&[C(-2), C(1)]).by(YAWNS).db(-1.0),
    ])
    .alone(&[
        n(1.5, 0.2, C(-1)).by(BONK).db(-3.0),
        n(2.5, 0.2, C(0)).by(BONK).db(-3.0),
        n(3.25, 0.7, L(0)).with(&[L(2)]).by(BREATHES).db(-2.0),
    ]),
])];
