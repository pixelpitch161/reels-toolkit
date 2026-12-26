//! BASS FLUTE's attacks as they are heard, as `bf-shows/src/fighters/bass_flute.rs` draws them. Two soft notes downwards
//! are a bow, whoever makes it; its tongue slapped is a canopy that pops open; and the rain is hardly a tone.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, S, T};
use super::ways::*;
use super::{N, Row, n, own, row};
use crate::composer2::idiom::Way;

/// He lifts his hat; a step of his, on the tips of his toes; a cloth laid down, or folded.
const BOWS: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Hairpin(1.0, 0.25)];
const TIPTOE: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Staccato];
const FLAPS: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Stop];
/// Rain, and rain that gets harder; a whole brim that empties; shaken dry.
const RAINS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.7, 0.2)];
const RAINS_HARDER: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.1, 1.0)];
const EMPTIES: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-1200.0),
    Way::Hairpin(1.0, 0.3),
];
const SHAKES_DRY: &[Way] = &[Way::Tech(Technique::Flutter), Way::Stop];
/// Up on top; tipped with care, a question; whipped away; a roll on a drum; over like a vase.
const FWUP: &[Way] = &[Way::Slide(700.0), Way::Hairpin(1.0, 0.4)];
const ASKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.4, 0.9)];
const WHIPS: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(900.0), Way::Hairpin(0.4, 1.0)];
const ROLLS: &[Way] = &[Way::Wobble(110.0, 9.0), Way::Hairpin(0.2, 0.9)];
const TOPPLES: &[Way] = &[Way::Slide(-700.0), Way::Hairpin(0.6, 1.0)];
/// The print, and it runs; the sun.
const MELTS: &[Way] = &[Way::Slide(-500.0), Way::Hairpin(1.0, 0.35)];
const SHINES: &[Way] = &[Way::Wobble(110.0, 9.0), Way::Hairpin(0.4, 0.7)];

/// One drop: what ONE DROP begins and ends with.
const fn plip(at: f64) -> N {
    n(at, 0.1, T(0)).by(STOP).db(-2.0)
}

pub(super) const ROWS: [Row; 1] = [row(
    "BASS FLUTE",
    [
        // Allow me. ROUND YOU GO: a tap with the tip; it opens; it slides in under you; and up; round you go, three notes, faster and
        // higher; and faster; and one is missing: it has stopped dead; and off the edge. If you are gone: only what is left of you goes round,
        // softly, and drops off
        own(
            &[
                n(-4.0, 0.3, S(2)).by(BOWS),
                n(-3.5, 0.12, L(1)).by(CLICK).db(3.0),
                n(-3.0, 0.16, L(2)).by(SLAP),
                n(-2.0, 0.8, C(0)).by(AIR).db(1.0),
                n(-1.0, 0.16, C(-1)).by(SLAP),
            ],
            &[&[n(0.0, 0.14, C(-1)).with(&[C(0)]).by(SLAP), n(0.15, 0.3, C(0)).by(FWUP)]],
        )
        .act(&[
            n(0.5, 0.22, S(0)).by(STAC),
            n(0.75, 0.2, S(2)).by(STAC),
            n(1.25, 0.22, S(1)).by(STAC),
            n(1.5, 0.22, S(3)).by(STAC),
            n(1.75, 0.22, S(5)).by(STAC),
            n(2.0, 0.22, S(2)).by(STAC).db(1.0),
            n(2.25, 0.14, S(4)).by(STOP).db(2.0),
            n(3.0, 0.5, S(6)).by(DROPS),
        ])
        .alone(&[
            n(0.5, 0.22, S(0)).by(TIPTOE).db(-3.0),
            n(0.75, 0.2, S(2)).by(TIPTOE).db(-3.0),
            n(1.25, 0.22, S(4)).by(TIPTOE).db(-3.0),
            n(1.5, 0.4, S(4)).by(DROPS).db(-4.0),
        ]),
        // AFTER YOU: both to the left; both to the right; both to the left; bump; his bow; yours, lower; his again. If you are gone: left,
        // right, left all the same, a bow, and no answer
        own(
            &[
                n(-3.0, 0.2, S(1)).by(TIPTOE),
                n(-2.75, 0.2, S(2)).by(TIPTOE),
                n(-2.0, 0.2, S(2)).by(TIPTOE),
                n(-1.75, 0.2, S(1)).by(TIPTOE),
                n(-1.0, 0.2, S(1)).by(TIPTOE),
                n(-0.75, 0.2, S(2)).by(TIPTOE),
            ],
            &[&[
                n(0.0, 0.2, L(0)).with(&[L(2)]).by(SLAP),
                n(0.2, 0.15, C(2)).by(STOP).db(-4.0),
            ]],
        )
        .act(&[
            n(1.2, 0.28, S(4)).by(BOWS),
            n(1.5, 0.45, S(2)).by(BOWS),
            n(2.2, 0.28, S(2)).by(BOWS).db(-1.0),
            n(2.5, 0.45, S(0)).by(BOWS).db(-1.0),
            n(3.2, 0.28, S(4)).by(BOWS).db(-2.0),
            n(3.5, 0.45, S(2)).by(BOWS).db(-2.0),
        ])
        .alone(&[
            n(0.75, 0.2, S(1)).by(TIPTOE),
            n(1.25, 0.2, S(2)).by(TIPTOE),
            n(1.75, 0.2, S(1)).by(TIPTOE),
            n(2.1, 0.28, S(4)).by(BOWS),
            n(2.4, 0.45, S(2)).by(BOWS),
        ]),
        // RUSH HOUR: rain, and everybody walks, a step a beat; from one cloth on to the next, and again, and again; something is put down
        // beside you; and the yellow one is back, lifts its hat, and is off. If you are gone: they walk on, round one step that is missing
        own(
            &[
                n(-4.0, 0.2, L(0)).by(STAC),
                n(-3.5, 0.35, S(4)).by(RAINS).db(-5.0),
                n(-3.0, 0.2, L(2)).by(STAC),
                n(-2.5, 0.35, S(5)).by(RAINS).db(-5.0),
                n(-2.0, 0.2, L(1)).by(STAC),
                n(-1.5, 0.35, S(4)).by(RAINS).db(-5.0),
                n(-1.0, 0.2, L(2)).by(STAC),
            ],
            &[
                &[
                    n(0.0, 0.16, C(1)).with(&[C(0)]).by(SLAP).pan(-0.4),
                    n(0.42, 0.14, C(2)).by(SLAP).db(-4.0).pan(0.4),
                ],
                &[
                    n(0.0, 0.16, C(0)).with(&[C(-1)]).by(SLAP).pan(0.4),
                    n(0.42, 0.14, C(1)).by(SLAP).db(-4.0).pan(-0.4),
                ],
                &[
                    n(0.0, 0.16, C(-1)).with(&[C(-2)]).by(SLAP).pan(-0.4),
                    n(0.42, 0.14, C(0)).by(SLAP).db(-4.0).pan(0.4),
                ],
            ],
        )
        .act(&[
            n(2.75, 0.14, L(0)).by(FLAPS),
            n(3.0, 0.14, C(1)).by(TIPTOE),
            n(3.25, 0.22, S(4)).by(BOWS),
            n(3.5, 0.35, S(2)).by(BOWS),
        ])
        .alone(&[
            n(2.5, 0.2, L(0)).by(STAC),
            n(2.75, 0.2, L(2)).by(STAC),
            n(3.25, 0.2, L(1)).by(STAC),
            n(3.5, 0.2, L(0)).by(STAC).db(-3.0),
        ]),
        // ONE DROP: plip; oh? something opens; and here it comes; a note runs down the page, and one, and one, deeper each; it drips off you;
        // the sun; plip. If you are gone: a drop on dry paper; the sun; plip
        own(
            &[
                plip(-4.0),
                n(-3.0, 0.5, C(1)).by(ASKS),
                n(-2.0, 0.16, L(1)).by(SLAP),
                n(-1.5, 0.95, S(3)).by(RAINS_HARDER).db(-2.0),
            ],
            &[
                &[n(0.0, 0.48, C(2)).by(MELTS)],
                &[n(0.0, 0.48, C(1)).by(MELTS)],
                &[n(0.0, 0.8, C(0)).by(MELTS)],
            ],
        )
        .act(&[
            n(1.9, 0.12, C(1)).by(STOP).db(-3.0),
            n(2.2, 0.12, C(0)).by(STOP).db(-4.0),
            n(2.6, 0.12, C(-1)).by(STOP).db(-5.0),
            n(3.0, 0.42, T(1)).by(SHINES).db(-3.0),
            plip(3.5),
        ])
        .alone(&[
            n(2.0, 0.12, C(0)).by(CLICK).db(3.0),
            n(3.0, 0.42, T(1)).by(SHINES).db(-3.0),
            plip(3.5),
        ])
        .band(&[(-4.0, -3.2, -12.0)]),
    ],
)
.again(&[
    // SHELTER: drops, here and there; it opens over you, and they stop; all of it at once; it shakes itself dry; it lifts its hat; and one
    // last drop. If you are gone: with care, this time; and all of it at once; and its hat
    own(
        &[
            n(-4.0, 0.12, C(1)).by(CLICK).db(3.0).pan(-0.5),
            n(-3.7, 0.12, C(2)).by(CLICK).db(1.0).pan(0.5),
            n(-3.0, 0.12, C(0)).by(CLICK).db(3.0),
            n(-2.75, 0.12, C(2)).by(CLICK).db(2.0).pan(-0.3),
            n(-2.1, 0.12, C(1)).by(CLICK).db(2.0).pan(0.6),
            n(-1.6, 0.12, C(0)).by(CLICK).db(3.0),
            n(-1.0, 0.16, L(1)).by(SLAP),
        ],
        &[&[n(0.0, 0.5, C(2)).by(EMPTIES), n(0.52, 0.3, C(0)).by(AIR).db(2.0)]],
    )
    .act(&[
        n(0.75, 0.12, S(4)).by(SHAKES_DRY),
        n(1.25, 0.12, S(5)).by(SHAKES_DRY),
        n(1.5, 0.12, S(4)).by(SHAKES_DRY).db(-2.0),
        n(2.0, 0.28, S(4)).by(BOWS),
        n(2.3, 0.4, S(2)).by(BOWS),
        plip(3.0),
    ])
    .alone(&[
        n(0.75, 0.45, S(1)).by(ASKS).db(-3.0),
        n(1.5, 0.5, C(2)).by(EMPTIES).db(-1.0),
        n(2.5, 0.32, S(4)).by(BOWS),
        n(2.85, 0.5, S(2)).by(BOWS),
    ]),
    // THE TABLECLOTH: he trots up; allow me; it is spread; hush, a roll on the drum; whipped away; and tok; you go over slowly;
    // clonk; round on your rim; a corner to a corner, and a corner to a corner. If you are gone: the cloth back over the spot; straight; and off
    own(
        &[
            n(-4.0, 0.12, L(1)).by(TIPTOE),
            n(-3.5, 0.12, L(2)).by(TIPTOE),
            n(-3.0, 0.3, S(4)).by(BOWS),
            n(-2.65, 0.4, S(2)).by(BOWS),
            n(-2.0, 0.9, L(0)).by(ROLLS),
            n(-1.0, 0.35, C(0)).by(WHIPS).db(3.0),
        ],
        &[&[n(0.0, 0.14, C(3)).by(FLAPS)]],
    )
    .act(&[
        n(0.55, 0.4, C(2)).by(TOPPLES),
        n(1.25, 0.2, L(0)).by(SLAP),
        n(1.6, 0.9, C(0)).by(COIN_FAST).db(-3.0),
        n(2.75, 0.14, S(1)).by(FLAPS),
        n(3.0, 0.14, S(3)).by(FLAPS),
    ])
    .alone(&[
        n(0.6, 0.35, S(4)).by(SOFT).db(-2.0),
        n(1.4, 0.14, S(2)).by(FLAPS),
        n(1.75, 0.4, C(0)).by(WHIPS).db(2.0),
    ])
    .under(-6.0),
])];
