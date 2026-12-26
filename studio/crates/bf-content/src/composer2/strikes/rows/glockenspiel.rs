//! GLOCKENSPIEL's attacks as they are heard, as `bf-shows/src/fighters/glockenspiel.rs` draws them: a ting, a rest, and
//! then far too much of it.

use bf_sound::voice::engine2::play::{Mallet, Mute, Technique};

use super::P::{C, L, S, T};
use super::ways::STOP;
use super::{Row, n, own, row};
use crate::composer2::idiom::Way;

/// Brass on steel: the brightest ting it has; and rubber on it, a round one.
const TING: &[Way] = &[Way::Mallet(Mallet::Brass)];
const ROUND: &[Way] = &[Way::Mallet(Mallet::Rubber)];
/// The mallet left lying on the bar: a splat, a clonk.
const DEAD: &[Way] = &[Way::Tech(Technique::DeadStroke)];
/// Its bare stick on the bar's edge, hardly a note in it: a tick, a crackle, a hoof.
const TICK: &[Way] = &[Way::Tech(Technique::Shaft)];
/// A cloth on the bars: a music box.
const BOX: &[Way] = &[Way::Mute(Mute::Muted)];

pub(super) const ROWS: [Row; 1] = [row(
    "GLOCKENSPIEL",
    [
        // Just a tap. The ketchup: ting, nothing; ting, and plip, one drop; and ALL of it, down over every bar it has,
        // splat; splat, your neighbour; tick, two eyes, which look about; ting, once more; plop, a nose, and splat. And
        // where nobody is under it, it sinks in the middle, slower and slower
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
            n(1.0, 0.08, C(3)).by(TICK),
            n(1.36, 0.08, C(4)).by(TICK).db(-2.0),
            n(2.0, 0.08, C(3)).by(TICK).db(-2.0),
            n(2.5, 0.35, C(3)).by(TING),
            n(3.0, 0.12, C(0)).with(&[L(0)]).by(STOP).db(2.0),
            n(3.32, 0.2, C(2)).with(&[C(1)]).by(DEAD),
        ])
        .alone(&[
            n(1.05, 0.1, T(2)).by(BOX),
            n(1.17, 0.1, T(3)).by(BOX),
            n(1.32, 0.12, T(4)).by(BOX),
            n(1.5, 0.15, T(5)).by(BOX),
            n(1.72, 0.2, T(6)).by(BOX).db(-2.0),
            n(2.5, 0.35, C(3)).by(TING),
            n(3.0, 0.1, C(0)).by(STOP),
        ]),
        // ONE MORE TAP: down comes the glass, thud; tap, tap, tap, and every one is better; how it shines; ting; and
        // all of it comes down; tick, it sets the giraffe's horns on you; clink, clink, they slip. And where the ball
        // is gone, four hoofs walk away: clip clop, clip clop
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
            n(3.0, 0.1, C(4)).by(STOP),
            n(3.15, 0.1, C(2)).by(STOP).db(-3.0),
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
        // colleague; dong, both of them at once; clack, clack, on their backs. And where the bell is gone: clack, his
        // colleague; clack, he himself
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
        .act(&[
            n(2.0, 0.15, C(2)).by(DEAD),
            n(3.5, 0.1, C(1)).by(DEAD),
            n(3.7, 0.1, C(0)).by(DEAD).db(-3.0),
        ])
        .alone(&[
            n(1.0, 0.15, C(2)).by(DEAD),
            n(2.0, 0.15, C(1)).with(&[C(0)]).by(DEAD),
            n(3.5, 0.1, C(0)).by(DEAD),
        ]),
        // HAIRLINE: tok, on the page; it grows a little, crick, crack; it runs, and stops at your mat; TING, from
        // behind, and it crackles at your glass; back it comes, round you, and ting, the circle is shut; crack, and
        // down you go on your bit of page; plop; pling, pling, two eyes over the edge. And where you are gone your mat
        // goes down by itself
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
        .act(&[
            n(1.5, 0.07, C(0)).by(TICK),
            n(1.58, 0.07, C(1)).by(TICK),
            n(1.66, 0.07, C(2)).by(TICK),
            n(1.74, 0.07, C(1)).by(TICK),
            n(1.82, 0.07, C(3)).by(TICK),
            n(1.97, 0.3, C(4)).by(TING).db(-3.0),
            n(2.5, 0.07, C(1)).with(&[C(0)]).by(DEAD),
            n(2.58, 0.07, S(6)).by(BOX),
            n(2.66, 0.07, S(4)).by(BOX),
            n(2.74, 0.07, S(1)).by(BOX),
            n(2.84, 0.15, L(0)).with(&[L(1)]).by(DEAD).db(3.0),
            n(3.0, 0.1, T(4)).by(BOX),
            n(3.12, 0.2, T(2)).by(BOX),
        ])
        .alone(&[
            n(1.25, 0.07, C(1)).with(&[C(0)]).by(DEAD),
            n(1.33, 0.07, S(6)).by(BOX),
            n(1.41, 0.07, S(4)).by(BOX),
            n(1.49, 0.07, S(1)).by(BOX),
            n(1.6, 0.2, L(0)).with(&[L(1)]).by(DEAD).db(3.0),
            n(2.7, 0.07, C(4)).by(TICK).db(-4.0),
        ]),
    ],
)
.again(&[
    // the reflex: ting, on the knee, nothing; ting, nothing; and bonk, a shoe in your face; bonk, and another; tick, it
    // twitches; tick; on tiptoe comes the mallet; bonk, and out of the picture that goes. And where you are gone your
    // leg kicks into the air, and falls over
    own(
        &[
            n(-4.0, 0.3, C(1)).by(ROUND).db(-3.0),
            n(-2.0, 0.4, C(3)).by(TING),
            n(-1.0, 0.35, C(3)).by(TING).db(-3.0),
        ],
        &[
            &[
                n(0.0, 0.25, C(3)).with(&[L(0), L(1)]).by(DEAD),
                n(0.3, 0.1, S(3)).by(BOX).db(-5.0),
            ],
            &[n(0.0, 0.2, C(2)).with(&[L(1)]).by(DEAD)],
        ],
    )
    .act(&[
        n(1.0, 0.25, C(3)).with(&[L(0), L(1)]).by(DEAD),
        n(1.55, 0.08, C(1)).by(TICK),
        n(2.05, 0.08, C(1)).by(TICK),
        n(2.4, 0.08, C(4)).by(TICK).db(-6.0),
        n(2.75, 0.08, C(4)).by(TICK).db(-5.0),
        n(3.0, 0.1, C(3)).with(&[L(0), L(1)]).by(DEAD).db(3.0),
        n(3.12, 0.07, S(2)).by(BOX),
        n(3.2, 0.07, S(4)).by(BOX),
        n(3.28, 0.07, S(6)).by(BOX).db(-2.0),
        n(3.36, 0.07, S(8)).by(BOX).db(-4.0),
    ])
    .alone(&[
        n(1.38, 0.07, S(2)).by(BOX),
        n(1.46, 0.12, S(5)).by(BOX),
        n(2.15, 0.2, L(0)).with(&[L(1)]).by(DEAD).db(2.0),
    ]),
    // smaller and smaller: ting; ting; plop, off comes your lid; plop, the next one's, higher; plop, higher; plop, as
    // high as it goes; plop, your neighbour; ting; and clack, clack, clack, they are all on again; clonk, the last one
    // upside down. And where nobody is in it: four empty halves; clink, one into the other, into the other, into the
    // other
    own(
        &[
            n(-4.0, 0.3, C(1)).by(ROUND).db(-3.0),
            n(-3.0, 0.4, C(2)).by(TING),
            n(-1.0, 0.35, C(2)).by(TING),
        ],
        &[
            &[n(0.0, 0.1, C(3)).with(&[C(0)]).by(STOP), n(0.12, 0.25, S(0)).by(BOX)],
            &[n(0.0, 0.1, C(2)).with(&[C(0)]).by(STOP)],
        ],
    )
    .act(&[
        n(0.75, 0.08, C(1)).by(STOP),
        n(0.85, 0.2, S(2)).by(BOX),
        n(1.25, 0.08, C(2)).by(STOP),
        n(1.35, 0.2, S(4)).by(BOX),
        n(1.75, 0.08, C(3)).by(STOP),
        n(1.85, 0.12, S(8)).by(BOX),
        n(2.0, 0.1, C(0)).by(STOP).db(-2.0),
        n(3.0, 0.1, C(4)).by(TING),
        n(3.12, 0.08, C(3)).by(DEAD),
        n(3.24, 0.08, C(2)).by(DEAD),
        n(3.36, 0.08, C(1)).by(DEAD),
        n(3.5, 0.2, C(0)).with(&[L(0)]).by(DEAD).db(2.0),
    ])
    .alone(&[
        n(0.55, 0.1, S(0)).by(ROUND),
        n(0.68, 0.1, S(2)).by(ROUND),
        n(0.81, 0.1, S(4)).by(ROUND),
        n(0.94, 0.1, S(7)).by(ROUND),
        n(1.5, 0.25, C(3)).by(TING),
        n(2.0, 0.25, C(2)).by(TING),
        n(2.5, 0.3, C(1)).by(TING),
    ]),
])];
