//! ALTO CLARINET's attacks as they are heard, as `bf-shows/src/fighters/alto_clarinet.rs` draws them. Under all of them
//! lies one joke: a scale that goes up and stops on its last note but one. The last one comes when somebody has found a
//! seat, or when everything is broken.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, S, T};
use super::ways::*;
use super::{OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

/// A foot that scrapes the ground; a chair that is pushed over a floor.
const SCRAPES: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-150.0), Way::Staccato];
/// After you: a little question; and a bigger one.
const ASKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.4, 0.9)];
/// You lie down, on purpose, and stay there.
const LIES_DOWN: &[Way] = &[Way::Slide(-500.0), Way::Hairpin(0.9, 0.2)];
/// Two notes shaken: castors on a floor, a thread that turns; a screw that goes in; a whirl that comes round.
const TRILL: &[Way] = &[Way::Wobble(110.0, 9.0)];
const WINDS_UP: &[Way] = &[Way::Wobble(110.0, 9.0), Way::Slide(170.0), Way::Hairpin(0.6, 1.0)];
const SCREWED: &[Way] = &[Way::Wobble(90.0, 11.0), Way::Hairpin(1.0, 0.3)];
const SWINGS: &[Way] = &[Way::Wobble(180.0, 4.0), Way::Slide(400.0), Way::Hairpin(0.4, 1.0)];
const ROLLS_OFF: &[Way] = &[Way::Wobble(110.0, 7.0), Way::Slide(-300.0), Way::Hairpin(0.8, 0.1)];
/// The top note, too high for it; and all the way down.
const SQUEAKS: &[Way] = &[Way::Slide(150.0)];
const TIPS: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(1.0, 0.6)];
/// A sofa: its cushions open; it swallows; something in it is on the way up; and out with it.
const CREAKS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(150.0), Way::Hairpin(0.4, 1.0)];
const GULPS: &[Way] = &[Way::Slide(-900.0), Way::Hairpin(1.0, 0.3)];
const HEAVES: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(500.0), Way::Hairpin(0.3, 1.0)];
const PLOP: &[Way] = &[Way::Fall(-700.0), Way::Staccato];
/// A strip of tape off its roll; a heavy parcel on a head.
const TAPE: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(700.0), Way::Hairpin(0.5, 1.0)];
const THUD: &[Way] = &[Way::Tech(Technique::Growl), Way::Fall(-300.0)];
/// A wooden leg that slides away under somebody.
const GIVES: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-250.0), Way::Hairpin(1.0, 0.4)];
/// Somebody squeezes past somebody's knees.
const SQUELCH: &[Way] = &[Way::Tech(Technique::Flutter), Way::Scoop(-400.0), Way::Staccato];

pub(super) const ROWS: [Row; 1] = [row(
    "ALTO CLARINET",
    [
        // THE POLITE CHAIR: scrape, scrape; da-da-dum, da-da-dum; after you; and you sit, so softly. Gone: bump; it laughs,
        // three to a beat; you lie down, all the way; hup; and it sits on you, slap, and sighs. With you gone: hm? slap,
        // and sighs
        own(
            &[
                n(-4.0, 0.25, L(1)).by(SCRAPES),
                n(-3.5, 0.25, L(1)).by(SCRAPES),
                n(-2.5, 0.12, C(0)).by(STAC),
                n(-2.36, 0.12, C(0)).by(STAC),
                n(-2.22, 0.18, C(2)).by(STAC),
                n(-2.02, 0.12, C(0)).by(STAC),
                n(-1.88, 0.12, C(0)).by(STAC),
                n(-1.74, 0.18, C(2)).by(STAC),
                n(-1.45, 0.24, C(3)).by(ASKS),
                n(-1.0, 0.4, C(1)).by(SOFT),
            ],
            &[
                &[n(0.0, 0.2, C(-1)).by(SLAP)],
                &[n(0.0, 0.15, L(0)).with(&[L(2)]).by(SLAP), n(0.17, 0.75, L(1)).by(SIGH)],
            ],
        )
        .act(&[
            n(0.5, 0.1, T(1)).by(STAC).db(-1.0),
            n(0.67, 0.1, T(2)).by(STAC).db(-3.0),
            n(0.83, 0.1, T(2)).by(STAC).db(-3.0),
            n(1.0, 0.1, T(1)).by(STAC).db(-1.0),
            n(1.17, 0.1, T(2)).by(STAC).db(-3.0),
            n(1.33, 0.1, T(3)).by(STAC).db(-4.0),
            n(1.55, 0.6, C(1)).by(LIES_DOWN),
            n(2.58, 0.3, C(0)).by(RISES),
        ])
        .alone(&[
            n(0.5, 0.35, C(2)).by(ASKS).db(-2.0),
            n(1.5, 0.15, L(0)).with(&[L(2)]).by(SLAP),
            n(1.67, 0.75, L(1)).by(SIGH),
        ]),
        // FLAT PACK: a strip of tape, and one, and one; heave; and thud, a parcel; it slides off. Do, mi, sol, each
        // with its screw; you sit, and ting: one more; creak, a leg gives way; and where does that one go? CRASH; the screw
        // turns; do. With you gone it falls out by itself, and round rolls the screw: ting
        own(
            &[
                n(-4.0, 0.45, C(0)).by(TAPE),
                n(-3.0, 0.45, C(1)).by(TAPE),
                n(-2.0, 0.45, C(2)).by(TAPE),
                n(-1.3, 0.4, L(0)).by(HAULS),
                n(-0.8, 0.28, C(0)).by(RISES),
            ],
            &[&[n(0.0, 0.35, L(0)).with(&[L(1), L(2)]).by(THUD)]],
        )
        .act(&[
            n(0.5, 0.25, C(0)).by(AIR),
            n(1.0, 0.35, S(0)).by(SCREWED),
            n(1.5, 0.35, S(2)).by(SCREWED),
            n(2.0, 0.35, S(4)).by(SCREWED),
            n(2.5, 0.14, C(-1)).by(SLAP).db(-2.0),
            n(2.66, 0.14, T(0)).by(STOP),
            n(3.0, 0.3, L(1)).by(GIVES),
            n(3.4, 0.45, S(6)).by(ASKS),
        ])
        .alone(&[
            n(0.5, 0.14, L(2)).by(SLAP),
            n(0.68, 0.14, C(1)).by(SLAP).db(-2.0),
            n(0.88, 0.14, L(1)).by(SLAP).db(-1.0),
            n(1.1, 0.8, S(4)).by(ROLLS_OFF).db(-2.0),
            n(1.95, 0.14, T(0)).by(STOP),
        ])
        .off(&[
            n(0.0, 0.15, L(0)).with(&[L(2), C(0)]).by(SLAP),
            n(0.16, 0.14, C(1)).by(SLAP),
            n(0.32, 0.14, C(-1)).by(SLAP),
            n(0.5, 0.14, L(1)).by(SLAP),
            n(0.75, 0.9, S(6)).by(TRILL).db(-3.0),
            n(1.7, 0.25, S(7)).by(STOP),
        ]),
        // MUSICAL CHAIRS: a nursery rhyme trots round and round, and stops, with the band, one note before its end: POP, all
        // three on you. They sigh, so content. Plop, one has found a chair; plop, one, a step higher; plop, one. And there is
        // yours, free? Thud, taken; oh. With you gone one plops down; two look at each other, and both jump: crash
        own(
            &[
                n(-4.0, 0.3, S(0)).by(STAC),
                n(-3.67, 0.15, S(0)).by(STAC),
                n(-3.5, 0.3, S(1)).by(STAC),
                n(-3.17, 0.15, S(1)).by(STAC),
                n(-3.0, 0.15, S(2)).by(STAC),
                n(-2.83, 0.15, S(4)).by(STAC),
                n(-2.67, 0.15, S(2)).by(STAC),
                n(-2.5, 0.3, S(0)).by(STAC),
                n(-2.17, 0.15, S(-3)).by(STAC),
                n(-2.0, 0.3, S(0)).by(STAC),
                n(-1.67, 0.15, S(0)).by(STAC),
                n(-1.5, 0.3, S(1)).by(STAC),
                n(-1.17, 0.15, S(1)).by(STAC),
                n(-1.0, 0.15, S(2)).by(STAC),
                n(-0.83, 0.15, S(4)).by(STAC),
                n(-0.67, 0.14, S(2)).by(STOP),
            ],
            &[&[
                n(0.0, 0.2, T(0)).with(&[L(0), C(0)]).by(SLAP),
                n(0.22, 0.25, L(0)).by(FLUTTER),
            ]],
        )
        .act(&[
            n(0.5, 0.42, L(2)).by(SIGH),
            n(1.0, 0.2, C(0)).by(PLOP),
            n(1.5, 0.2, C(1)).by(PLOP),
            n(2.0, 0.18, C(2)).by(PLOP),
            n(2.2, 0.25, S(6)).by(ASKS),
            n(2.5, 0.16, L(0)).with(&[L(2)]).by(SLAP),
            n(2.75, 0.45, S(5)).by(SAGS),
        ])
        .alone(&[
            n(0.75, 0.2, L(1)).by(PLOP),
            n(1.0, 0.1, C(1)).by(ASKS),
            n(1.12, 0.1, C(2)).by(ASKS),
            n(1.24, 0.24, C(1)).by(RISES),
            n(1.5, 0.35, L(0)).with(&[C(0), C(1)]).by(SLAP),
        ])
        .band(&[(-0.5, -0.05, OUT)]),
        // WRONG ROW: seats creak; it sets out; so sorry; so sorry. Squelch, sor-ry; a step higher each; the end of the
        // row: no seat? And the same way back, lower each. With somebody gone: clack, a seat; no seat? and there it
        // sits: the last note
        own(
            &[
                n(-4.0, 0.4, C(-1)).by(CREAKS),
                n(-2.0, 0.15, C(0)).by(STAC),
                n(-1.8, 0.15, C(1)).by(STAC),
                n(-1.5, 0.15, S(3)).by(SOFT),
                n(-1.34, 0.25, S(2)).by(SOFT).slur(),
                n(-1.0, 0.15, S(3)).by(SOFT),
                n(-0.84, 0.25, S(2)).by(SOFT).slur(),
            ],
            &[
                &[
                    n(0.0, 0.16, C(-1)).by(SQUELCH),
                    n(0.18, 0.12, S(3)).by(SOFT).soft(),
                    n(0.32, 0.15, S(2)).by(SOFT).soft(),
                ],
                &[
                    n(0.0, 0.16, C(0)).by(SQUELCH),
                    n(0.18, 0.12, S(4)).by(SOFT).soft(),
                    n(0.32, 0.15, S(3)).by(SOFT).soft(),
                ],
                &[
                    n(0.0, 0.16, C(1)).by(SQUELCH),
                    n(0.18, 0.12, S(5)).by(SOFT).soft(),
                    n(0.32, 0.15, S(4)).by(SOFT).soft(),
                ],
                &[
                    n(0.0, 0.16, C(2)).by(SQUELCH),
                    n(0.18, 0.12, S(6)).by(SOFT).soft(),
                    n(0.32, 0.15, S(5)).by(SOFT).soft(),
                ],
            ],
        )
        .act(&[n(2.05, 0.4, S(6)).by(ASKS)])
        .alone(&[
            n(0.42, 0.14, C(0)).by(SLAP),
            n(2.05, 0.4, S(6)).by(ASKS),
            n(3.7, 0.28, S(7)).by(SOFT),
        ]),
    ],
)
.again(&[
    // THE OFFICE CHAIR: scrape, scrape; it rolls up on its castors, and swings round. Slap, you sit; and round, and a
    // step higher; round, and a step higher; round; the top, a squeak, and not the last note; tock, off the screw; and
    // all the way down: slap. A foot rolls off. With you gone the seat goes up alone, off it comes, slap; and the screw
    // turns on
    own(
        &[
            n(-4.0, 0.25, L(2)).by(SCRAPES),
            n(-3.5, 0.25, L(2)).by(SCRAPES),
            n(-2.5, 1.2, C(0)).by(TRILL).db(-3.0),
            n(-1.0, 0.48, C(1)).by(SWINGS),
        ],
        &[
            &[n(0.0, 0.2, C(0)).with(&[L(0)]).by(SLAP)],
            &[n(0.0, 0.25, L(0)).with(&[L(1)]).by(SLAP)],
        ],
    )
    .act(&[
        n(0.45, 0.6, S(0)).by(WINDS_UP),
        n(1.1, 0.6, S(2)).by(WINDS_UP),
        n(1.75, 0.6, S(4)).by(WINDS_UP),
        n(2.4, 0.16, S(6)).by(SQUEAKS),
        n(2.6, 0.1, T(0)).by(STOP),
        n(2.76, 0.22, S(6)).by(TIPS),
        n(3.3, 0.6, C(0)).by(ROLLS_OFF).db(-4.0),
    ])
    .alone(&[
        n(0.45, 0.3, S(2)).by(WINDS_UP),
        n(0.8, 0.3, S(4)).by(WINDS_UP),
        n(1.26, 0.22, S(6)).by(TIPS),
        n(1.5, 0.2, L(0)).with(&[L(1)]).by(SLAP),
        n(1.72, 0.5, S(4)).by(TRILL).db(-5.0),
    ]),
    // THE SOFA: scrape, scrape, but heavier; a fat dog comes running; its cushions creak open. A slap and a gulp; a
    // lump here; a lump there; plop, a stranger: oh; gulp, back in; it heaves, and coughs you up, splat. With you gone:
    // plop, the stranger; hm? and back in; a hiccup, and a coin that wobbles to rest
    own(
        &[
            n(-4.0, 0.3, L(0)).by(SCRAPES),
            n(-3.5, 0.3, L(0)).by(SCRAPES),
            n(-2.5, 0.2, L(1)).by(STAC),
            n(-2.24, 0.2, L(0)).by(STAC),
            n(-1.98, 0.2, L(1)).by(STAC),
            n(-1.72, 0.2, L(0)).by(STAC),
            n(-1.46, 0.2, L(1)).by(STAC),
            n(-1.0, 0.45, C(-1)).by(CREAKS),
        ],
        &[
            &[n(0.0, 0.14, L(2)).with(&[L(0)]).by(SLAP), n(0.15, 0.35, C(1)).by(GULPS)],
            &[n(0.0, 0.2, C(1)).with(&[L(0)]).by(GROWL), n(0.22, 0.5, L(2)).by(SPLAT)],
        ],
    )
    .act(&[
        n(1.0, 0.2, L(1)).by(PLOP),
        n(1.5, 0.2, L(2)).by(PLOP),
        n(2.0, 0.2, C(2)).by(PLOP),
        n(2.33, 0.18, C(3)).by(ASKS),
        n(2.55, 0.16, C(1)).by(GULPS),
        n(2.74, 0.24, L(1)).by(HEAVES),
    ])
    .alone(&[
        n(0.9, 0.18, C(2)).by(PLOP),
        n(1.1, 0.16, C(3)).by(ASKS).db(-2.0),
        n(1.3, 0.16, C(1)).by(GULPS),
        n(1.5, 0.24, L(1)).by(HEAVES),
        n(2.0, 0.6, T(0)).by(COIN_FAST).db(-2.0),
    ]),
])];
