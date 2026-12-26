//! VIBRAPHONE's attacks as they are heard, as `bf-shows/src/fighters/vibraphone.rs` draws them: wool on metal, the pedal
//! down, and the motor, so slow that a chord breathes in and out. Nothing here is sharp but what wakes you.

use bf_sound::voice::engine2::play::{Mallet, Technique};

use super::P::{C, H, L, S};
use super::{Row, n, own, row};
use crate::composer2::idiom::Way;

/// A step, a hoof, an eye that opens, a stroke of the lullaby: wool, and the bar rings on.
const WOOL: &[Way] = &[Way::Mallet(Mallet::SoftYarn), Way::Pedal(1.0)];
/// Somebody asleep: the motor turns once in a breath.
const BREATHES: &[Way] = &[Way::Mallet(Mallet::SoftYarn), Way::Pedal(1.0), Way::Wobble(25.0, 1.3)];
/// The wool left lying on the bar: bonk, a pat, a paw, an eye that shuts.
const BONK: &[Way] = &[Way::Tech(Technique::DeadStroke), Way::Mallet(Mallet::SoftYarn)];
/// The same, hard: a knock from under the bed, a bed that comes down on its legs.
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
/// A long one: the bow at the bar's end.
const LONG_YAWN: &[Way] = &[Way::Tech(Technique::Bowed), Way::Hairpin(0.6, 1.0), Way::Slide(-100.0)];
/// Something comes, on wool, or is raised, or opens very slowly; you hold your breath.
const COMES: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::SoftYarn),
    Way::Hairpin(0.25, 1.0),
];

pub(super) const ROWS: [Row; 1] = [row(
    "VIBRAPHONE",
    [
        // Bedtime. It breathes; the mallet comes on tiptoe, four small steps, and stands there; it is raised; bonk. An eye opens,
        // ting; bonk. Both do, ting ting; and BONK, two bars low down. You breathe; one opens a slit, a shiver of a note, very
        // slowly; and shuts. And where nobody is left the tassel lifts its tip, ting; bonk
        own(
            &[
                n(-4.0, 0.9, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
                n(-2.75, 0.12, C(0)).by(BONK).db(-6.0),
                n(-2.5, 0.12, C(1)).by(BONK).db(-5.0),
                n(-2.25, 0.12, C(0)).by(BONK).db(-4.0),
                n(-2.0, 0.3, C(1)).by(WOOL).db(-3.0),
                n(-1.0, 0.45, C(2)).by(COMES).db(-2.0),
            ],
            &[
                &[n(0.0, 0.3, C(0)).by(BONK)],
                &[n(0.0, 0.3, C(-1)).by(BONK)],
                &[n(0.0, 0.3, L(0)).with(&[L(2)]).by(BONK)],
            ],
        )
        .act(&[
            n(0.5, 0.2, C(2)).by(WOOL).db(-3.0),
            n(1.5, 0.12, C(2)).by(WOOL).db(-2.0),
            n(1.65, 0.2, C(3)).by(WOOL).db(-1.0),
            n(2.5, 0.4, C(-2)).with(&[C(0)]).by(BREATHES).db(-3.0),
            n(3.0, 0.45, C(3)).by(COMES).db(-4.0),
            n(3.5, 0.12, C(-1)).by(BONK).db(-3.0),
        ])
        .alone(&[
            n(0.5, 0.2, C(2)).by(WOOL).db(-3.0),
            n(1.5, 0.12, C(2)).by(WOOL).db(-2.0),
            n(2.5, 0.2, C(0)).by(BONK).db(-1.0),
            n(3.0, 0.2, C(2)).by(WOOL).db(-3.0),
            n(3.5, 0.2, C(-1)).by(BONK).db(-1.0),
        ]),
        // COUNTING SHEEP: mi, mi, sol, a hop a note; boing; boing, a round one; the third has paws: one, and it stops; and it goes back
        // out, two, three; something comes; and BOING, all four mallets; and two sheep leave on the tips of their hooves. Where nobody
        // is left he comes all the same, and at the end there is one high note: well?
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
            n(1.5, 0.12, C(-1)).by(BONK).db(-3.0),
            n(2.0, 0.12, C(-1)).by(BONK).db(-3.0),
            n(2.25, 0.12, C(-2)).by(BONK).db(-5.0),
            n(2.5, 0.45, L(0)).by(COMES).db(-1.0),
            n(3.5, 0.4, C(3)).by(WOOL).db(-4.0),
        ]),
        // CONTAGIOUS: it yawns, long; and a note yawns, wide, and wider, and wider still; you hold your breath; and you yawn, and the
        // next one, and the next; and the lamp, lowest of all; it smacks its lips, twice; and everybody breathes. Where you are gone
        // the yawn goes on without you: whoever comes yawns in your place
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
            n(3.25, 0.08, C(1)).by(BONK).db(-4.0),
            n(3.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
        ])
        .alone(&[
            n(0.5, 0.9, C(0)).with(&[C(2)]).by(YAWNS).db(-2.0),
            n(2.0, 0.9, L(0)).by(LONG_YAWN),
            n(3.0, 0.08, C(2)).by(BONK).db(-3.0),
            n(3.25, 0.08, C(1)).by(BONK).db(-4.0),
            n(3.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-2.0),
        ]),
        // SWEET DREAMS: mi mi sol, over you go; mi mi sol; mi mi, and the last one sags; trip; and once more, slower, a lid sinks on
        // every note, and the last one sags again; it breathes; and it turns over: WHUMP. Where nobody is left to count it sighs;
        // and ting: both eyes are open again; it blinks at the empty place; and ting, softer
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
            n(1.0, 0.45, C(1)).by(WOOL).db(-3.0),
            n(1.5, 0.45, C(1)).by(WOOL).db(-3.0),
            n(2.0, 0.45, C(2)).by(YAWNS).db(-4.0),
            n(2.5, 0.45, C(-2)).with(&[C(0)]).by(BREATHES).db(-3.0),
        ])
        .alone(&[
            n(1.0, 0.45, C(1)).by(YAWNS).db(-2.0),
            n(1.5, 0.4, C(2)).with(&[C(3)]).by(WOOL).db(-1.0),
            n(2.5, 0.12, C(0)).by(BONK).db(-3.0),
            n(3.0, 0.4, C(2)).by(WOOL).db(-4.0),
        ]),
    ],
)
.again(&[
    // it tucks you in: a wide chord, the blanket; a tuck on this side, closer, and ting, your eyes are open; a tuck on that side; a
    // bit more: four bars side by side, too tight; and POP, up over all its bars; down beside the bed; and the first chord again:
    // come. Where nobody is left it pats the blanket: pat, pat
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
        n(0.5, 0.2, C(1)).with(&[C(3)]).by(WOOL).db(-4.0),
        n(1.5, 0.3, S(0)).with(&[S(1), S(2), S(3)]).by(TUCKS),
        n(2.75, 0.2, C(0)).by(WOOL).db(-3.0),
        n(3.0, 0.9, L(0)).with(&[C(0), C(2)]).by(BREATHES).db(-2.0),
    ])
    .alone(&[
        n(1.5, 0.3, S(0)).with(&[S(1), S(2), S(3)]).by(TUCKS),
        n(2.5, 0.15, C(0)).by(BONK).db(-2.0),
        n(2.8, 0.15, C(0)).by(BONK).db(-3.0),
        n(3.5, 0.15, C(0)).by(BONK).db(-2.0),
        n(3.8, 0.15, C(-1)).by(BONK).db(-3.0),
    ]),
    // and there is something under the bed: it breathes; the blanket goes up to your nose, a shiver; bump; BUMP; nose to nose, a half
    // step apart, high; crack, and down comes the bed, one leg after the other; and it pulls the blanket over: the chord sags; and it
    // breathes, low down, very content. Where nobody is left it hops in, and breathes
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
        n(3.0, 0.45, C(0)).with(&[C(-2), C(1)]).by(YAWNS).db(-1.0),
        n(3.5, 0.45, L(0)).with(&[L(2)]).by(BREATHES).db(-2.0),
    ])
    .alone(&[
        n(1.5, 0.4, H(12)).with(&[H(11)]).by(FRIGHT),
        n(2.25, 0.2, C(-1)).by(BONK).db(-3.0),
        n(3.25, 0.7, L(0)).with(&[L(2)]).by(BREATHES).db(-2.0),
    ]),
])];
