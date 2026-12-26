//! CONTRA-ALTO CLARINET's attacks as they are heard, as `bf-shows/src/fighters/contra_alto_clarinet.rs` draws them. Its
//! lowest notes are heard on a phone by their slap alone: so what is heavy here starts with one.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, S, T};
use super::ways::*;
use super::{N, Row, n, own, row};
use crate::composer2::idiom::Way;

/// A wire that is bent, and springs a little; and one that is thrown.
const BENDS: &[Way] = &[Way::Tech(Technique::Slap), Way::Slide(300.0)];
const THROWN: &[Way] = &[Way::Slide(700.0), Way::Hairpin(1.0, 0.3)];
/// The shredder: it has the end of the tie; it pulls, and so does the ball; it is full.
const BUZZES: &[Way] = &[Way::Tech(Technique::Growl), Way::Hairpin(1.0, 0.5)];
const PULLS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(200.0), Way::Hairpin(0.5, 1.0)];
const BURPS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-200.0)];
const ROLLS_OFF: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.8, 0.1)];
/// Head over heels.
const OVER: &[Way] = &[Way::Slide(1200.0), Way::Hairpin(1.0, 0.4)];
/// It sees what hangs on its back.
const OH: &[Way] = &[Way::Slide(200.0), Way::Staccato];
/// The little shredder rolls up.
const ROLLS_UP: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.1, 0.8)];
/// A washing line that snaps taut, and hums; the wind in it, from one side and from the other; wet linen in the face.
const TWANGS: &[Way] = &[
    Way::Tech(Technique::Slap),
    Way::Slide(500.0),
    Way::Wobble(90.0, 11.0),
    Way::Hairpin(1.0, 0.12),
];
const SAGGING: &[Way] = &[Way::Wobble(60.0, 8.0), Way::Slide(-300.0), Way::Hairpin(0.4, 0.9)];
const WIND_UP: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(500.0), Way::Hairpin(0.2, 1.0)];
const WIND_DOWN: &[Way] = &[
    Way::Tech(Technique::AirTone),
    Way::Slide(-500.0),
    Way::Hairpin(1.0, 0.3),
];
const SLAPS_WET: &[Way] = &[Way::Tech(Technique::Slap), Way::Fall(-400.0)];
/// A line on a chart: a step up; and all the way down.
const STEP: &[Way] = &[Way::Scoop(-150.0), Way::Hairpin(0.6, 1.0)];
const PLUNGES: &[Way] = &[Way::Slide(-2400.0), Way::Hairpin(1.0, 0.7)];
/// A stapler asleep: in, and out.
const SNORES_IN: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(400.0), Way::Hairpin(0.1, 1.0)];
const SNORES_OUT: &[Way] = &[
    Way::Tech(Technique::AirTone),
    Way::Slide(-500.0),
    Way::Hairpin(1.0, 0.1),
];
/// Paper: it sails down, a little to the left, a little to the right; and it weighs a ton.
const SAILS: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(-300.0),
    Way::Hairpin(0.8, 0.2),
];
const FLATTENS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-150.0), Way::Hairpin(1.0, 0.15)];
const SLIPS_OFF: &[Way] = &[
    Way::Tech(Technique::AirTone),
    Way::Slide(-400.0),
    Way::Hairpin(0.8, 0.2),
];
/// A box on the floor; and leaves that tremble.
const SLIDES_IN: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(300.0), Way::Hairpin(0.3, 1.0)];
const TREMBLES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.6, 0.2)];
/// A steel ball is drawn back, and up; it swings; steel on steel.
const DRAWN: &[Way] = &[Way::Slide(500.0), Way::Hairpin(0.2, 1.0)];
const SWINGS: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(500.0), Way::Hairpin(1.0, 0.2)];
const STEEL: &[Way] = &[
    Way::Tech(Technique::Slap),
    Way::Wobble(40.0, 14.0),
    Way::Hairpin(1.0, 0.1),
];

/// The paperclip is bent, and bent, and off it goes; something rolls up; and click, a tie: how smart.
const TIE_WIND: &[N] = &[
    n(-4.0, 0.2, C(0)).by(BENDS),
    n(-3.5, 0.2, C(1)).by(BENDS),
    n(-3.0, 0.5, C(1)).by(THROWN),
    n(-1.9, 0.75, L(0)).by(ROLLS_UP).db(-6.0),
    n(-1.0, 0.12, C(2)).by(STOP),
    n(-0.8, 0.2, C(3)).by(STOP),
];
/// The same; and a target: how proud, do, sol.
const TARGET_WIND: &[N] = &[
    n(-4.0, 0.2, C(0)).by(BENDS),
    n(-3.5, 0.2, C(1)).by(BENDS),
    n(-3.0, 0.5, C(1)).by(THROWN),
    n(-1.0, 0.18, C(0)),
    n(-0.8, 0.28, C(2)),
];
/// The same; and click, it is pegged to the washing line, which sags.
const LINE_WIND: &[N] = &[
    n(-4.0, 0.2, C(0)).by(BENDS),
    n(-3.5, 0.2, C(1)).by(BENDS),
    n(-3.0, 0.5, C(1)).by(THROWN),
    n(-1.0, 0.12, C(3)).by(SLAP),
    n(-0.85, 0.33, C(1)).by(SAGGING).db(-2.0),
];

pub(super) const ROWS: [Row; 1] = [row(
    "CONTRA-ALTO CLARINET",
    [
        // THE TIE: the shredder has the end of it: snap; you pull, it pulls; you pull, it pulls; you pull with all you have: ping,
        // over you go; thud; and still so smart. With nobody on it: it chews, three bites, burps, and rolls off
        own(
            TIE_WIND,
            &[&[n(0.0, 0.15, L(0)).with(&[L(2)]).by(SLAP), n(0.16, 0.3, L(0)).by(BUZZES)]],
        )
        .act(&[
            n(0.5, 0.42, C(-1)).by(PULLS),
            n(1.0, 0.16, L(0)).by(SLAP),
            n(1.35, 0.42, C(0)).by(PULLS),
            n(1.85, 0.16, L(0)).by(SLAP),
            n(2.1, 0.65, C(1)).by(PULLS).db(1.0),
            n(2.8, 0.4, C(1)).by(OVER),
            n(3.3, 0.16, L(1)).by(SLAP),
            n(3.55, 0.12, C(2)).by(STOP).db(-2.0),
            n(3.75, 0.18, C(3)).by(STOP).db(-2.0),
        ])
        .alone(&[
            n(0.55, 0.2, L(0)).by(BUZZES),
            n(0.85, 0.2, L(0)).by(BUZZES),
            n(1.12, 0.2, L(1)).by(BUZZES),
            n(1.5, 0.5, C(-1)).by(BURPS).hard(),
            n(2.5, 0.7, L(0)).by(ROLLS_OFF).db(-6.0),
        ]),
        // IN A MEETING: the table: clack; a tie; and the line on the chart goes up, and up, and up, and up, and all look up with it;
        // all the way down, and it has you; tock, once more on your head. Somebody snores; its mouth falls shut: clack; and snores
        // on; and hop, tock: the mug has moved a seat away. With nobody in the tie: the mug leans over, creak; there is nobody in
        // it; and the tie falls down
        own(
            &[
                n(-4.0, 0.3, L(0)).with(&[C(0)]).by(SLAP),
                n(-3.0, 0.14, C(0)).by(STOP),
                n(-2.5, 0.35, S(1)).by(STEP),
                n(-2.0, 0.35, S(2)).by(STEP),
                n(-1.5, 0.35, S(3)).by(STEP).db(1.0),
                n(-1.0, 0.48, S(4)).by(STEP).db(2.0),
            ],
            &[&[n(0.0, 0.42, C(3)).with(&[C(0)]).by(PLUNGES)]],
        )
        .act(&[
            n(1.0, 0.14, C(3)).by(STOP),
            n(1.45, 0.45, C(0)).by(SNORES_IN).db(2.0),
            n(2.0, 0.16, C(2)).by(SLAP),
            n(2.2, 0.42, C(0)).by(SNORES_OUT).db(2.0),
            n(2.7, 0.24, C(1)).by(RISES),
            n(3.0, 0.14, C(0)).by(SLAP),
            n(3.45, 0.1, C(2)).by(CLICK).db(4.0),
        ])
        .alone(&[
            n(0.75, 0.4, C(-1)).by(PULLS),
            n(1.5, 0.2, S(6)).by(OH).db(-2.0),
            n(1.95, 0.12, C(3)).by(STOP),
            n(2.2, 0.2, L(1)).by(SLAP),
        ]),
        // PINK SLIP: a sheet of paper sails down, left, right, left, right; it lies on you, and weighs a ton; it slips off; a box
        // comes up round you: clonk; and you shuffle off in it, tap tap, tap tap; ting: somebody new; tap; and hop, home. With you
        // gone it sits there already: ting; and hop, clonk: it has your plant, too, and the leaves tremble
        own(
            &[
                n(-4.0, 0.85, C(3)).by(SAILS),
                n(-3.0, 0.85, C(2)).by(SAILS),
                n(-2.0, 0.85, C(1)).by(SAILS),
                n(-1.0, 0.48, C(0)).by(SAILS).db(-2.0),
            ],
            &[
                &[
                    n(0.0, 0.16, L(0)).with(&[C(-1), C(1)]).by(SLAP),
                    n(0.17, 0.65, L(0)).by(FLATTENS),
                ],
                &[
                    n(0.0, 0.16, L(1)).with(&[C(-1)]).by(SLAP),
                    n(0.17, 0.4, L(0)).by(FLATTENS),
                ],
            ],
        )
        .act(&[
            n(0.85, 0.35, C(1)).by(SLIPS_OFF).db(2.0),
            n(1.22, 0.25, C(0)).by(SLIDES_IN).db(2.0),
            n(1.5, 0.16, L(1)).by(SLAP),
            n(1.8, 0.1, L(2)).by(STAC),
            n(1.92, 0.1, L(1)).by(STAC),
            n(2.28, 0.1, L(2)).by(STAC),
            n(2.4, 0.09, L(1)).by(STAC),
            n(2.5, 0.12, T(1)).by(STOP),
            n(2.65, 0.14, T(0)).by(STOP),
            n(2.9, 0.1, L(2)).by(STAC).db(-1.0),
            n(3.7, 0.25, C(1)).by(RISES),
        ])
        .alone(&[
            n(0.7, 0.12, T(1)).by(STOP),
            n(0.85, 0.14, T(0)).by(STOP),
            n(1.15, 0.3, C(1)).by(RISES),
            n(1.5, 0.16, C(-1)).by(SLAP).hard(),
            n(1.7, 0.6, C(2)).by(TREMBLES).db(-4.0),
        ]),
        // DESK TOY: a wire as thick as you, bent into a stand; clink, clink, clink, on their strings; the last ball is drawn back, and
        // held. CLACK, CLACK, CLACK: out flies the last; CLACK, the other end; all of them at once; tick, tick, tick. Through a gap
        // it goes round, and round, and round the frame, and is stuck
        own(
            &[
                n(-4.0, 0.7, L(0)).by(HAULS),
                n(-3.0, 0.12, C(0)).by(STOP),
                n(-2.84, 0.12, C(1)).by(STOP),
                n(-2.68, 0.12, C(2)).by(STOP),
                n(-2.0, 0.9, C(0)).by(DRAWN),
            ],
            &[
                &[n(0.0, 0.3, T(0)).with(&[L(0)]).by(STEEL)],
                &[n(0.0, 0.3, T(1)).with(&[L(0)]).by(STEEL)],
                &[n(0.0, 0.3, T(2)).with(&[L(0)]).by(STEEL)],
            ],
        )
        .act(&[
            n(1.3, 0.5, C(1)).by(SWINGS),
            n(2.5, 0.2, T(1)).by(STEEL),
            n(3.0, 0.1, T(0)).by(STOP),
            n(3.11, 0.1, C(1)).by(STOP),
            n(3.22, 0.1, T(2)).by(STOP),
            n(3.5, 0.1, T(1)).by(STOP).db(-4.0),
            n(3.7, 0.1, T(1)).by(STOP).db(-7.0),
            n(3.88, 0.1, T(1)).by(STOP).db(-10.0),
        ])
        .alone(&[
            n(0.45, 0.3, C(0)).by(SWINGS).db(2.0),
            n(0.8, 0.25, C(1)).by(SWINGS).db(2.0),
            n(1.1, 0.2, C(2)).by(SWINGS).db(2.0),
            n(1.35, 0.14, T(0)).by(SLAP),
            n(1.6, 0.1, T(1)).by(STOP).db(-5.0),
        ]),
    ],
)
.again(&[
    // THE TARGET: thock, do; thock, mi; thock, sol: a chord, a pencil at a time, and nearer; oh; and the last one in the middle,
    // and it quivers. Where the first one is enough the target gets the last one all the same
    own(TARGET_WIND, &[&[n(0.0, 0.2, C(0)).with(&[L(0)]).by(SLAP)]])
        .act(&[
            n(1.0, 0.18, C(1)).by(SLAP),
            n(2.0, 0.18, C(2)).by(SLAP),
            n(2.5, 0.2, S(6)).by(OH).db(-2.0),
            n(3.0, 0.16, C(3)).with(&[C(0)]).by(SLAP).hard(),
            n(3.18, 0.5, C(3)).by(QUIVERS).db(-3.0),
        ])
        .alone(&[
            n(1.5, 0.16, C(3)).with(&[C(0)]).by(SLAP).hard(),
            n(1.68, 0.5, C(3)).by(QUIVERS).db(-3.0),
        ]),
    // THE WASHING LINE: twang, up it snaps, and you hang on it; the wind; the wind the other way, and wet drawers in the face;
    // ping, the clip lets go; down you come, the drawers on your head; the sock comes down, too: slap; and a drop. With nobody
    // on it: the drawers swing; the clip opens; and shuts, clack, on nothing
    own(LINE_WIND, &[&[n(0.0, 0.42, C(1)).with(&[L(0)]).by(TWANGS)]])
        .act(&[
            n(0.6, 0.4, C(1)).by(WIND_UP).db(2.0),
            n(1.15, 0.33, C(2)).by(WIND_DOWN).db(2.0),
            n(1.5, 0.22, L(2)).with(&[C(1)]).by(SLAPS_WET).hard(),
            n(2.25, 0.14, T(1)).by(STOP),
            n(2.5, 0.2, L(0)).by(SLAPS_WET),
            n(2.75, 0.23, C(2)).by(FALLS),
            n(3.0, 0.22, L(1)).with(&[C(0)]).by(SLAPS_WET).hard(),
            n(3.8, 0.08, C(3)).by(STOP).db(-4.0),
        ])
        .alone(&[
            n(0.65, 0.35, C(1)).by(WIND_UP).db(2.0),
            n(1.02, 0.12, C(2)).by(BENDS),
            n(1.5, 0.14, C(3)).with(&[L(1)]).by(SLAP).hard(),
            n(1.66, 0.45, C(3)).by(QUIVERS).db(-4.0),
        ]),
])];
