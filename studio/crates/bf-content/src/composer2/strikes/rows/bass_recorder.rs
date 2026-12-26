//! BASS RECORDER's attacks as they are heard, as `bf-shows/src/fighters/bass_recorder.rs` draws them. It is a recorder, so
//! everything is said twice, the second time softer and a little flat.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, S, T};
use super::ways::*;
use super::{N, OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

/// Said once more, off a tape: a little flat, and it dies away.
const FLAT: &[Way] = &[Way::Slide(-70.0), Way::Hairpin(0.8, 0.2)];
/// A copy of that: the tape sways; and one more, the reel's battery is flat.
const SWAYS: &[Way] = &[Way::Wobble(60.0, 5.0)];
const RUNS_DOWN: &[Way] = &[Way::Wobble(60.0, 4.0), Way::Slide(-300.0)];
/// A ribbon that cracks like a whip.
const CRACKS: &[Way] = &[Way::Slide(400.0), Way::Stop];
/// A splash, played backwards; and the tape stopped in the middle of it.
const BACK: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(500.0), Way::Hairpin(0.1, 1.0)];
const HALF_WAY: &[Way] = &[Way::Slide(300.0), Way::Stop];
/// A balloon full of water: it wobbles, slowly.
const WOBBLES: &[Way] = &[Way::Wobble(120.0, 5.0)];
/// Something stiff is pushed, and gives a little.
const CREAKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.5, 1.0)];
/// It swells.
const SWELLS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.3, 1.0)];
/// Something crisp is bitten, and chewed.
const BITES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Stop];

/// The ribbon runs out; a brown lemon: splat, a pip, a pip; one careful step aside.
const LEMON_WIND: &[N] = &[
    n(-4.0, 0.7, C(-1)).by(RISES),
    n(-2.5, 0.22, C(1)).by(SPLAT),
    n(-2.25, 0.1, C(3)).by(STOP),
    n(-2.1, 0.1, C(2)).by(STOP),
    n(-1.5, 0.3, S(1)).by(SOFT).db(-3.0),
];

pub(super) const ROWS: [Row; 1] = [row(
    "BASS RECORDER",
    [
        // Playback, the echo: the ribbon runs out; you lean left: do; and it does: do; you lean right: sol; sol; bonk, and bonk
        // once more; you shake yourself, and half a beat later so does it; and off the ribbon yanks it. If you are gone: it
        // bursts too, late as ever
        own(
            &[
                n(-4.0, 0.7, C(-1)).by(RISES),
                n(-2.5, 0.35, C(0)).by(STAC),
                n(-2.0, 0.4, C(0)).by(FLAT).db(-3.0),
                n(-1.5, 0.35, C(2)).by(STAC),
                n(-1.0, 0.4, C(2)).by(FLAT).db(-3.0),
            ],
            &[
                &[
                    n(0.0, 0.15, C(1)).with(&[C(0)]).by(STOP),
                    n(0.2, 0.3, C(1)).by(FLAT).db(-5.0),
                ],
                &[n(0.0, 0.2, C(2)).by(CRACKS)],
            ],
        )
        .act(&[
            n(1.2, 0.3, C(1)).by(QUIVERS),
            n(1.7, 0.3, C(1)).by(QUIVERS).db(-4.0),
            n(3.5, 0.35, C(0)).by(RISES),
        ])
        .alone(&[
            n(1.5, 0.15, C(1)).with(&[C(0)]).by(STOP),
            n(1.7, 0.5, C(1)).by(FALLS).db(-3.0),
        ]),
        // PAUSE: hop; hop, higher; and the highest: it begins; clack, off, and the band as well; on tiptoe comes the tape's end,
        // step, step, step; and pushes: you creak. If you are gone: it takes a splinter out, tick; and puts it back, tick
        own(
            &[
                n(-3.0, 0.5, C(0)).by(BOING),
                n(-2.0, 0.5, C(1)).by(BOING),
                n(-1.0, 0.48, C(2)).by(RISES),
            ],
            &[&[n(0.0, 0.1, C(3)).with(&[C(0), C(2)]).by(STOP)]],
        )
        .act(&[
            n(1.0, 0.1, C(0)).by(STAC).db(-5.0),
            n(1.5, 0.1, C(0)).by(STAC).db(-4.0),
            n(2.0, 0.1, C(0)).by(STAC).db(-3.0),
            n(3.0, 0.4, C(1)).by(CREAKS),
        ])
        .alone(&[
            n(1.0, 0.1, C(0)).by(STAC).db(-4.0),
            n(1.5, 0.1, T(1)).by(STOP),
            n(2.9, 0.1, T(1)).by(STOP).db(-3.0),
        ])
        .band(&[(0.25, 1.75, OUT)]),
        // STUCK ON REPEAT: a water balloon wobbles up; splash; and the splash backwards; splash, the same note; and backwards; the
        // third time it stops half way; a look, tick; splash, deeper; plip. If you are gone: backwards all the same, and down it
        // sits, and wobbles
        own(
            &[
                n(-3.0, 0.45, C(-1)).by(WOBBLES),
                n(-2.0, 0.45, C(0)).by(WOBBLES),
                n(-1.0, 0.45, C(1)).by(WOBBLES),
            ],
            &[
                &[n(0.0, 0.4, C(0)).by(SPLAT)],
                &[n(0.0, 0.4, C(0)).by(SPLAT)],
                &[n(0.0, 0.6, C(-1)).by(SPLAT)],
            ],
        )
        .act(&[
            n(0.5, 0.3, C(0)).by(BACK),
            n(1.5, 0.3, C(0)).by(BACK),
            n(2.0, 0.18, C(0)).by(HALF_WAY),
            n(2.5, 0.08, C(3)).by(STOP).db(-4.0),
            n(3.55, 0.12, T(2)).by(STAC).db(-3.0),
        ])
        .alone(&[n(0.5, 0.3, C(0)).by(BACK), n(1.2, 0.8, L(0)).by(BOING)]),
        // HOT CROSS BUNS: mi, a tray; re, the dough; do, how it glows; it swells; mi, re, do: a cross on each (fewer of you, and it
        // plays the rest by itself); one a pen-ny: crunch; and it chews
        own(
            &[
                n(-4.0, 0.7, S(2)).by(SOFT),
                n(-3.0, 0.7, S(1)).by(SOFT),
                n(-2.0, 0.8, S(0)).by(SOFT),
                n(-1.0, 0.45, C(1)).by(SWELLS),
            ],
            &[
                &[n(0.0, 0.42, S(2)).with(&[C(0)])],
                &[n(0.0, 0.42, S(1)).with(&[C(-1)])],
                &[n(0.0, 0.45, S(0)).with(&[C(-1)])],
            ],
        )
        .stays(&[
            n(0.5, 0.42, S(1)),
            n(1.0, 0.45, S(0)),
            n(1.5, 0.12, S(0)).by(STOP),
            n(1.75, 0.12, S(0)).by(STOP),
            n(2.0, 0.12, S(0)).by(STOP),
            n(2.25, 0.12, S(0)).by(STOP),
            n(2.5, 0.3, C(-1)).by(BITES).db(2.0),
            n(3.0, 0.14, C(0)).by(BITES).db(-3.0),
            n(3.25, 0.14, C(-1)).by(BITES).db(-3.0),
            n(3.5, 0.14, C(0)).by(BITES).db(-4.0),
        ]),
    ],
)
.again(&[
    // the spoiler: splat, a pip, a pip, and then the very same with a real one; you look at each other, tick, tick; again? the mat
    // comes over your head. If you are gone: flop, it lies there; and the other one nods: that is how it goes
    own(
        LEMON_WIND,
        &[
            &[
                n(0.0, 0.22, C(1)).by(SPLAT),
                n(0.25, 0.1, C(3)).by(STOP),
                n(0.4, 0.1, C(2)).by(STOP),
            ],
            &[n(0.0, 0.2, C(2)).by(CRACKS)],
        ],
    )
    .act(&[
        n(2.0, 0.1, C(2)).by(STOP),
        n(2.2, 0.1, C(2)).by(STOP).db(-4.0),
        n(3.0, 0.35, C(1)).by(CREAKS),
        n(3.5, 0.3, C(0)).by(SAGS),
    ])
    .alone(&[
        n(0.5, 0.25, C(-1)).by(SPLAT),
        n(1.25, 0.2, C(1)).by(SAGS),
        n(1.75, 0.2, C(1)).by(SAGS).db(-3.0),
    ]),
    // a copy: neat; a copy of the copy: lower, and it sways; and one of that: it runs down; and what comes out is what hits, as low
    // as it goes; it sees you; it snuggles up; and all is wound in. If you are gone: it sits down, and puts itself straight, wrongly
    own(
        &[
            n(-4.0, 0.7, C(-1)).by(RISES),
            n(-3.0, 0.2, C(2)).by(STAC),
            n(-2.75, 0.2, C(3)).by(STAC),
            n(-2.0, 0.25, C(1)).by(SWAYS),
            n(-1.72, 0.3, C(2)).by(SWAYS),
            n(-1.0, 0.48, C(0)).by(RUNS_DOWN),
        ],
        &[&[n(0.0, 0.6, L(0)).by(FLUTTER)], &[n(0.0, 0.2, C(2)).by(CRACKS)]],
    )
    .act(&[
        n(2.0, 0.35, L(1)).by(CREAKS),
        n(3.0, 0.4, L(0)).by(SAGS),
        n(3.5, 0.35, C(0)).by(RISES),
    ])
    .alone(&[n(0.7, 0.4, L(0)).by(SAGS), n(1.7, 0.3, L(1)).by(CREAKS)]),
])];
