//! BASS RECORDER's attacks as they are heard, as `bf-shows/src/fighters/bass_recorder.rs` draws them. It is a recorder, so
//! everything is said twice, the second time softer and a little flat.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, S, T};
use super::ways::*;
use super::{OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

/// Said once more, off a tape: a little flat, and it dies away; and so said once more, what sags, what leaps and what stretches.
const FLAT: &[Way] = &[Way::Slide(-70.0), Way::Hairpin(0.8, 0.2)];
const SAGS_FLAT: &[Way] = &[Way::Slide(-270.0), Way::Hairpin(0.8, 0.2)];
const RISES_FLAT: &[Way] = &[Way::Slide(430.0), Way::Hairpin(0.8, 0.2)];
const STRETCHES_FLAT: &[Way] = &[Way::Slide(830.0), Way::Hairpin(0.4, 0.7)];
/// Somebody makes himself as tall as he can.
const STRETCHES: &[Way] = &[Way::Slide(900.0), Way::Hairpin(0.4, 1.0)];
/// A ribbon that cracks like a whip; somebody small is there already.
const CRACKS: &[Way] = &[Way::Slide(400.0), Way::Stop];
/// A cone comes down over a head: plop.
const PLOPS: &[Way] = &[Way::Slide(-300.0), Way::Stop];
/// Something small runs round, faster than one can look.
const WHIRRS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(300.0)];
/// A splash, played backwards; and the tape stopped in the middle of it.
const BACK: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(500.0), Way::Hairpin(0.1, 1.0)];
const HALF_WAY: &[Way] = &[Way::Slide(300.0), Way::Stop];
/// A balloon full of water, or a head after a whirl: it wobbles, slowly.
const WOBBLES: &[Way] = &[Way::Wobble(120.0, 5.0)];
/// Something stiff is pushed, and gives a little; a head is turned with care.
const CREAKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.5, 1.0)];
/// It swells.
const SWELLS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.3, 1.0)];
/// Something crisp is bitten, and chewed.
const BITES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Stop];

pub(super) const ROWS: [Row; 1] = [row(
    "BASS RECORDER",
    [
        // Playback, the echo: the ribbon runs out; you give a start: do; and it does: do; you duck, flat as a pancake: ooh; ooh;
        // bonk, and bonk once more; hup, on your head you stand, and half a beat later so does it; you stretch, and it stretches;
        // nose to nose; and off the ribbon yanks it. If you are gone: it looks round, tick; and bursts too, late as ever
        own(
            &[
                n(-4.0, 0.7, C(-1)).by(RISES),
                n(-2.5, 0.35, C(2)).by(STAC),
                n(-2.0, 0.4, C(2)).by(FLAT).db(-3.0),
                n(-1.5, 0.4, C(0)).by(SAGS),
                n(-1.0, 0.42, C(0)).by(SAGS_FLAT).db(-3.0),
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
            n(1.0, 0.3, C(1)).by(RISES),
            n(1.5, 0.3, C(1)).by(RISES_FLAT).db(-3.0),
            n(2.0, 0.35, C(2)).by(STRETCHES),
            n(2.5, 0.35, C(2)).by(STRETCHES_FLAT).db(-3.0),
            n(3.0, 0.4, C(-1)).by(CREAKS).db(-2.0),
            n(3.6, 0.3, C(0)).by(CRACKS),
        ])
        .alone(&[
            n(1.2, 0.1, C(3)).by(STOP).db(-4.0),
            n(1.5, 0.15, C(1)).with(&[C(0)]).by(STOP),
            n(1.7, 0.5, C(1)).by(FALLS).db(-3.0),
        ]),
        // PAUSE: hop; hop, higher; and the highest: it begins; clap, off, and the band as well; one drop, plip, and that stops too;
        // on tiptoe comes the tape's end, step, step; and pushes: you creak. If you are gone: it takes one splinter out, tick; and
        // everything comes down, clatter, clatter, and the bars after it
        own(
            &[
                n(-3.0, 0.5, C(0)).by(BOING),
                n(-2.0, 0.5, C(1)).by(BOING),
                n(-1.0, 0.48, C(2)).by(RISES),
            ],
            &[&[n(0.0, 0.1, C(3)).with(&[C(0), C(2)]).by(STOP)]],
        )
        .act(&[
            n(1.0, 0.12, T(2)).by(CRACKS).db(-4.0),
            n(1.5, 0.1, C(0)).by(STAC).db(-4.0),
            n(2.0, 0.1, C(0)).by(STAC).db(-3.0),
            n(3.0, 0.4, C(1)).by(CREAKS),
        ])
        .alone(&[
            n(0.75, 0.1, C(0)).by(STAC).db(-5.0),
            n(1.15, 0.1, C(0)).by(STAC).db(-4.0),
            n(1.5, 0.1, T(1)).by(STOP),
            n(1.75, 0.1, C(3)).by(STOP).db(-2.0),
            n(1.9, 0.1, C(1)).by(STOP).db(-2.0),
            n(2.3, 0.3, C(-1)).by(STAC),
        ])
        .band(&[(0.25, 1.75, OUT)]),
        // STUCK ON REPEAT: a water balloon wobbles up; splash; and the splash backwards; splash, the same note; and backwards; the
        // third time it stops half way; a look, tick; splash, deeper; plip. If you are gone: backwards all the same, down it sits,
        // and wobbles; and cannot wait: splash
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
        .alone(&[
            n(0.5, 0.3, C(0)).by(BACK),
            n(1.15, 0.3, L(0)).by(BOING),
            n(1.5, 0.6, C(-1)).by(SPLAT),
        ]),
        // HOT CROSS BUNS: mi, a tray; re, the dough; do, how it glows; it swells; mi, re, do: a cross on each (fewer of you, and it
        // plays the rest by itself); one, a, pen-ny; and up comes somebody and opens wide; crunch; and it chews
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
            n(2.0, 0.42, L(0)).by(STRETCHES),
            n(2.5, 0.3, C(-1)).by(BITES).db(2.0),
            n(3.0, 0.14, C(0)).by(BITES).db(-3.0),
            n(3.25, 0.14, C(-1)).by(BITES).db(-3.0),
            n(3.5, 0.14, C(0)).by(BITES).db(-4.0),
        ]),
    ],
)
.again(&[
    // the spoiler: somebody pushes in beside you, bump; and plop, a cone; one careful step aside; and plop, the very same, on you;
    // you look at each other, tick; it takes a careful step, its own; and a smaller one, plop; you look up; and a tiny one, plop. If
    // you are gone: the cone stands there by itself; it is lifted, a crack; and shut
    own(
        &[
            n(-4.0, 0.7, C(-1)).by(RISES),
            n(-2.5, 0.25, C(0)).by(STAC),
            n(-1.5, 0.2, C(2)).by(PLOPS),
            n(-1.0, 0.35, S(1)).by(SOFT).db(-3.0),
        ],
        &[
            &[n(0.0, 0.2, C(2)).with(&[C(0)]).by(PLOPS)],
            &[n(0.0, 0.2, C(2)).by(CRACKS)],
        ],
    )
    .act(&[
        n(1.0, 0.1, C(2)).by(STOP),
        n(1.3, 0.35, S(1)).by(SOFT).db(-3.0),
        n(2.0, 0.17, C(3)).by(PLOPS),
        n(2.5, 0.3, C(1)).by(CREAKS).db(-3.0),
        n(3.0, 0.14, T(1)).by(PLOPS),
    ])
    .alone(&[
        n(0.5, 0.2, C(-1)).by(PLOPS),
        n(1.5, 0.3, C(1)).by(CREAKS).db(-3.0),
        n(2.05, 0.2, C(-1)).by(PLOPS).db(-2.0),
    ]),
    // much too fast: the reel races; zip, zip, zip; it runs into your ankle, a small bonk; round you it whirrs, and round, and
    // round; and pants; and pulls: you are a top, and the tape whirls round you; plop, it lies on your head; and your eyes go
    // round. If you are gone: round nothing it whirrs; and that sinks together
    own(
        &[
            n(-4.0, 0.9, L(1)).by(WHIRRS),
            n(-2.0, 0.15, C(1)).by(CRACKS),
            n(-1.5, 0.15, C(2)).by(CRACKS),
            n(-1.0, 0.15, C(3)).by(CRACKS),
        ],
        &[
            &[
                n(0.0, 0.12, C(2)).with(&[C(1)]).by(STOP),
                n(0.2, 0.15, C(3)).by(CRACKS).db(-5.0),
            ],
            &[n(0.0, 0.2, C(2)).by(CRACKS)],
        ],
    )
    .act(&[
        n(0.5, 0.3, C(0)).by(WHIRRS),
        n(0.83, 0.3, C(1)).by(WHIRRS),
        n(1.17, 0.3, C(2)).by(WHIRRS),
        n(1.7, 0.12, C(0)).by(SOFT).db(-4.0),
        n(1.95, 0.12, C(0)).by(SOFT).db(-4.0),
        n(2.25, 0.2, C(-1)).by(BACK),
        n(2.5, 0.35, C(1)).by(WHIRRS),
        n(2.9, 0.3, C(2)).by(WHIRRS).db(-2.0),
        n(3.42, 0.12, C(0)).by(PLOPS),
        n(3.6, 0.3, C(1)).by(WOBBLES).db(-3.0),
    ])
    .alone(&[
        n(0.5, 0.22, C(0)).by(WHIRRS),
        n(0.75, 0.22, C(1)).by(WHIRRS),
        n(1.0, 0.22, C(2)).by(WHIRRS),
        n(1.5, 0.4, C(0)).by(FALLS),
    ]),
])];
