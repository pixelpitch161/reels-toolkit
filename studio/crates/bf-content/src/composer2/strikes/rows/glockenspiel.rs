//! GLOCKENSPIEL's attacks as they are heard, as `bf-shows/src/fighters/glockenspiel.rs` draws them: a ting, a rest, and
//! then far too much of it.

use bf_sound::voice::engine2::play::{Mallet, Mute, Technique};

use super::P::{C, L, S, T};
use super::ways::STOP;
use super::{N, Row, n, own, row};
use crate::composer2::idiom::Way;

/// Brass on steel: the brightest ting it has; and rubber on it, a round one.
const TING: &[Way] = &[Way::Mallet(Mallet::Brass)];
const ROUND: &[Way] = &[Way::Mallet(Mallet::Rubber)];
/// The mallet left lying on the bar: a splat, a clonk.
const DEAD: &[Way] = &[Way::Tech(Technique::DeadStroke)];
/// Its bare stick on the bar's edge, hardly a note in it: a tick, a crackle, a hoof.
const TICK: &[Way] = &[Way::Tech(Technique::Shaft)];
/// One bar rolled under a cloth: a phone on a table; and one that runs down.
const BUZZ: &[Way] = &[Way::Tech(Technique::Roll), Way::Mute(Mute::Muted)];
const BUZZ_AWAY: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mute(Mute::Muted),
    Way::Hairpin(1.0, 0.2),
];
/// A cloth on the bars: a music box.
const BOX: &[Way] = &[Way::Mute(Mute::Muted)];

/// It hops off its own glass; ting, on yours; and ting.
const TAPS: &[N] = &[
    n(-4.0, 0.3, C(1)).by(ROUND).db(-3.0),
    n(-3.0, 0.4, C(2)).by(TING),
    n(-2.0, 0.4, C(3)).by(TING),
];

pub(super) const ROWS: [Row; 1] = [row(
    "GLOCKENSPIEL",
    [
        // Just a tap. The ketchup: ting, nothing; ting, and plip, one drop; and ALL of it, down over every bar it has,
        // splat; splat, your neighbour; blink, blink: two eyes; ting, once more; plip, on your nose. And where nobody
        // is under it, it sinks in the middle, slower and slower
        own(
            &[
                n(-4.0, 0.3, C(1)).by(ROUND).db(-3.0),
                n(-3.0, 0.4, C(2)).by(TING),
                n(-2.0, 0.4, C(3)).by(TING),
                n(-1.5, 0.1, C(0)).by(STOP),
            ],
            &[
                &[
                    n(0.0, 0.07, T(0)),
                    n(0.07, 0.07, T(1)),
                    n(0.14, 0.07, T(2)),
                    n(0.21, 0.07, T(3)),
                    n(0.28, 0.07, T(4)),
                    n(0.35, 0.07, T(5)),
                    n(0.42, 0.07, T(6)),
                    n(0.5, 0.2, L(0)).with(&[L(1)]).by(DEAD),
                ],
                &[n(0.0, 0.2, C(0)).with(&[C(1)]).by(DEAD)],
            ],
        )
        .act(&[
            n(1.9, 0.08, C(3)).by(TICK),
            n(2.45, 0.08, C(3)).by(TICK).db(-2.0),
            n(3.0, 0.4, C(3)).by(TING),
            n(3.45, 0.1, C(0)).by(STOP),
        ])
        .alone(&[
            n(1.05, 0.1, T(2)).by(BOX),
            n(1.17, 0.1, T(3)).by(BOX),
            n(1.32, 0.12, T(4)).by(BOX),
            n(1.5, 0.15, T(5)).by(BOX),
            n(1.72, 0.2, T(6)).by(BOX).db(-2.0),
            n(3.0, 0.4, C(3)).by(TING),
            n(3.45, 0.1, C(0)).by(STOP),
        ]),
        // ONE MORE TAP: down comes the glass, thud; tap, tap, tap, and every one is better; how it shines; ting; and
        // all of it comes down; tick, it puts a splinter back; clink, clink, off that falls. And where the ball is
        // gone, four hoofs walk away: clip clop, clip clop
        own(
            &[
                n(-4.0, 0.3, C(1)).by(ROUND).db(-3.0),
                n(-3.4, 0.2, L(0)).by(DEAD).db(-2.0),
                n(-3.0, 0.3, S(2)).by(TING).db(-3.0),
                n(-2.5, 0.3, S(4)).by(TING).db(-2.0),
                n(-2.0, 0.4, S(7)).by(TING),
                n(-1.5, 0.3, T(0)).by(BOX).db(-7.0),
            ],
            &[
                &[n(0.0, 0.45, C(4)).by(TING)],
                &[n(0.0, 0.3, C(3)).with(&[C(1)]).by(TING)],
            ],
        )
        .act(&[
            n(0.5, 0.07, T(0)),
            n(0.57, 0.07, T(2)),
            n(0.64, 0.07, T(1)),
            n(0.71, 0.07, T(4)),
            n(0.78, 0.07, T(3)),
            n(0.86, 0.07, T(6)),
            n(0.94, 0.07, T(5)),
            n(1.95, 0.1, C(3)).by(STOP),
            n(3.3, 0.1, C(4)).by(STOP),
            n(3.45, 0.1, C(2)).by(STOP).db(-3.0),
        ])
        .alone(&[
            n(0.5, 0.07, T(0)),
            n(0.57, 0.07, T(2)),
            n(0.64, 0.07, T(1)),
            n(0.71, 0.07, T(4)),
            n(0.78, 0.07, T(3)),
            n(0.86, 0.07, T(6)),
            n(0.94, 0.07, T(5)),
            n(1.5, 0.08, C(0)).by(TICK).db(2.0),
            n(1.75, 0.08, C(2)).by(TICK).db(2.0),
            n(2.0, 0.08, C(0)).by(TICK).db(1.0),
            n(2.25, 0.08, C(2)).by(TICK),
            n(2.5, 0.08, C(0)).by(TICK).db(-2.0),
            n(2.75, 0.08, C(2)).by(TICK).db(-4.0),
            n(3.0, 0.08, C(0)).by(TICK).db(-7.0),
        ]),
        // TOWN HALL: tick, the doors; tick, out they turn; tick, up go the hammers; dong; dong; clack, that was a
        // colleague; dong, both of them at once; clack, clack, on their backs
        own(
            &[
                n(-3.0, 0.1, C(2)).by(TICK),
                n(-2.0, 0.1, C(0)).by(TICK),
                n(-1.0, 0.1, C(2)).by(TICK),
            ],
            &[
                &[n(0.0, 0.9, L(1)).with(&[L(4)])],
                &[n(0.0, 0.9, L(0)).with(&[L(3)])],
                &[n(0.0, 0.45, L(2)).with(&[L(0), L(4)])],
            ],
        )
        .stays(&[
            n(2.0, 0.15, C(2)).by(DEAD),
            n(3.5, 0.1, C(1)).by(DEAD),
            n(3.7, 0.1, C(0)).by(DEAD).db(-3.0),
        ]),
        // HAIRLINE: tok, on the page; it grows a little, crick, crack; it runs, and stops at your mat; TING, from
        // behind, and it crackles through your glass; back it runs, under you; crack, a piece of the page; and down
        // that slides; and out on tiptoe
        own(
            &[
                n(-4.0, 0.2, L(0)).by(DEAD),
                n(-3.0, 0.07, C(1)).by(TICK).db(-4.0),
                n(-2.8, 0.07, C(2)).by(TICK).db(-3.0),
                n(-2.45, 0.07, C(1)).by(TICK).db(-3.0),
                n(-2.0, 0.07, C(0)).by(TICK),
                n(-1.92, 0.07, C(1)).by(TICK),
                n(-1.84, 0.07, C(2)).by(TICK),
                n(-1.76, 0.07, C(3)).by(TICK),
                n(-1.68, 0.07, C(4)).by(TICK).db(1.0),
                n(-1.0, 0.07, C(3)).by(TICK).db(-4.0),
                n(-0.8, 0.07, C(4)).by(TICK).db(-3.0),
            ],
            &[
                &[
                    n(0.0, 0.12, T(0)).with(&[T(1), T(2)]).by(TING),
                    n(0.14, 0.07, C(4)).by(TICK),
                    n(0.22, 0.07, C(2)).by(TICK),
                    n(0.3, 0.07, C(3)).by(TICK),
                ],
                &[
                    n(0.0, 0.12, T(1)).with(&[T(2), T(3)]).by(TING),
                    n(0.14, 0.07, C(3)).by(TICK),
                    n(0.22, 0.07, C(1)).by(TICK),
                ],
            ],
        )
        .stays(&[
            n(1.8, 0.07, C(4)).by(TICK),
            n(1.88, 0.07, C(2)).by(TICK),
            n(1.96, 0.07, C(3)).by(TICK),
            n(2.04, 0.07, C(0)).by(TICK),
            n(3.0, 0.2, L(0)).with(&[L(1)]).by(DEAD).db(3.0),
            n(3.2, 0.07, S(4)).by(BOX),
            n(3.28, 0.07, S(3)).by(BOX),
            n(3.36, 0.07, S(1)).by(BOX),
            n(3.44, 0.07, S(0)).by(BOX),
            n(3.65, 0.07, C(3)).by(TICK).db(-5.0),
            n(3.85, 0.07, C(3)).by(TICK).db(-7.0),
        ]),
    ],
)
.again(&[
    // on vibrate: ting; ting; it lays its head on you: bzz, bzz; bzz, off you go; bzz, a step higher; you hang over the
    // edge, and it is quiet; bzz. And where you are gone the mallet has it itself, and goes over the edge
    own(
        TAPS,
        &[
            &[n(0.0, 0.32, C(0)).by(BUZZ), n(0.4, 0.38, C(0)).by(BUZZ)],
            &[n(0.0, 0.7, C(1)).by(BUZZ)],
        ],
    )
    .act(&[
        n(1.0, 0.75, S(1)).by(BUZZ),
        n(2.0, 0.75, S(2)).by(BUZZ),
        n(3.45, 0.27, S(2)).by(BUZZ),
    ])
    .alone(&[
        n(1.0, 0.75, C(1)).by(BUZZ_AWAY),
        n(1.8, 0.08, S(4)).by(ROUND),
        n(1.9, 0.08, S(2)).by(ROUND).db(-2.0),
        n(2.0, 0.08, S(0)).by(ROUND).db(-4.0),
    ]),
    // all apart: ting; ting; click, and the glass opens: a music box; which stops: it has seen us; clack, shut; and one
    // half opens again. And where nobody is in it: ting, says the picture in the lid
    own(
        TAPS,
        &[
            &[
                n(0.0, 0.1, C(3)).with(&[C(0)]).by(STOP),
                n(0.2, 0.1, C(0)).by(BOX),
                n(0.3, 0.1, C(1)).by(BOX),
                n(0.4, 0.1, C(2)).by(BOX),
            ],
            &[n(0.0, 0.1, C(2)).with(&[C(0)]).by(STOP)],
        ],
    )
    .act(&[
        n(1.0, 0.2, C(3)).by(BOX),
        n(1.25, 0.2, C(2)).by(BOX),
        n(1.5, 0.2, C(4)).by(BOX),
        n(1.75, 0.1, S(8)).by(BOX),
        n(3.0, 0.1, C(3)).with(&[C(0)]).by(DEAD).db(2.0),
        n(3.5, 0.2, C(2)).by(BOX),
    ])
    .alone(&[n(1.5, 0.6, C(3)).by(TING)]),
])];
