//! CIMBASSO's attacks as they are heard, as `bf-shows/src/fighters/cimbasso.rs` draws them. It was made for the opera's pit:
//! something creaks, and then all of it comes down.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, L, S, T};
use super::ways::*;
use super::{N, Row, n, own, row};
use crate::composer2::idiom::Way;

/// A castor that wants oil; a hinge; and one that takes its time.
const SQUEAKS: &[Way] = &[Way::Tech(Technique::HalfValve), Way::Slide(300.0), Way::Staccato];
const CREAKS: &[Way] = &[
    Way::Tech(Technique::HalfValve),
    Way::Tech(Technique::Growl),
    Way::Slide(200.0),
];
const CREAKS_OPEN: &[Way] = &[
    Way::Tech(Technique::HalfValve),
    Way::Slide(500.0),
    Way::Hairpin(0.4, 1.0),
];
/// A board on wheels over the page.
const ROLLS: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Hairpin(0.3, 0.8),
];
/// All the scenery at once: the low blast it was built for.
const BRAAAM: &[Way] = &[Way::Tech(Technique::Growl), Way::Hairpin(1.0, 0.4)];
/// It sings an aria, far too low; and a rose that sings on.
const ARIA: &[Way] = &[Way::Vibrato(16.0), Way::Staccato];
const ROSE: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Vibrato(22.0),
    Way::Hairpin(0.8, 0.2),
];
/// A pot on a head; a head on a wall; a brush on a head.
const CLONK: &[Way] = &[Way::Mute(Mute::Straight), Way::Stop];
const BONK: &[Way] = &[Way::Mute(Mute::Cup), Way::Stop];
const WHACK: &[Way] = &[Way::Tech(Technique::Flutter), Way::Fall(-700.0), Way::Staccato];
/// A fan of feathers comes down; a chicken says what it is.
const DROOPS: &[Way] = &[Way::Slide(-400.0), Way::Hairpin(0.9, 0.2)];
const CACKLES: &[Way] = &[Way::Tech(Technique::HalfValve), Way::Scoop(-500.0), Way::Fall(-300.0)];
/// Somebody who does not quite see where he is.
const ASKS: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(250.0), Way::Staccato];
/// Something fat and soft comes down.
const FLUMP: &[Way] = &[Way::Slide(-300.0), Way::Hairpin(1.0, 0.2)];
/// A dummy goes in and out; a lip shakes; and then it bawls.
const NUK: &[Way] = &[Way::Plunger(0.2, 0.9), Way::Staccato];
const WHIMPERS: &[Way] = &[Way::Mute(Mute::Cup), Way::Wobble(60.0, 9.0), Way::Hairpin(0.3, 0.8)];
const BAWLS: &[Way] = &[Way::Plunger(0.0, 1.0), Way::Wobble(70.0, 6.0)];
/// A cap is lifted: good day.
const GOOD_DAY: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(400.0), Way::Hairpin(0.6, 0.9)];
/// One last feather, that takes its time.
const SAILS: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Wobble(50.0, 3.0),
    Way::Slide(-700.0),
    Way::Hairpin(0.9, 0.15),
];
/// On tiptoe.
const TIPTOE: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Staccato];
/// Glass, the highest it has.
const GLASS: &[Way] = &[Way::Mute(Mute::Straight), Way::Fall(-200.0), Way::Stop];
/// The lamp finds you: a note that stands there and shines.
const SHINES: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Vibrato(18.0),
    Way::Hairpin(0.4, 0.8),
];
/// A page as big as a house: it is lifted; it is turned.
const LIFTS: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Slide(700.0),
    Way::Hairpin(0.2, 1.0),
];
const CLAPS: &[Way] = &[Way::Scoop(-500.0), Way::Hairpin(1.0, 0.3)];
/// Something tall that goes over.
const TIMBER: &[Way] = &[Way::Slide(-900.0), Way::Hairpin(0.6, 1.0)];

/// A board rolls up on two bad castors, and its prop is kicked away.
const BOARD_WIND: &[N] = &[
    n(-4.0, 0.22, C(2)).by(SQUEAKS),
    n(-3.5, 0.22, C(2)).by(SQUEAKS),
    n(-2.5, 1.2, L(1)).by(ROLLS).db(-4.0),
    n(-1.0, 0.1, C(1)).by(KA).hard(),
];

pub(super) const ROWS: [Row; 1] = [row(
    "CIMBASSO",
    [
        // Face in the hole, the diva: squeak, squeak; it rolls; tock, the prop; BRAAAM; and you sing, far too low, and bow; and sing,
        // and bow deeper; CLONK, the pot. With you gone a rose drops beside her; the next one sits; and it is the rose that sings
        own(BOARD_WIND, &[&[n(0.0, 0.95, L(0)).with(&[L(2), L(3)]).by(BRAAAM)]])
            .act(&[
                n(1.0, 0.2, S(2)).by(ARIA),
                n(1.25, 0.2, S(2)).by(ARIA),
                n(1.5, 0.2, S(2)).by(ARIA),
                n(1.75, 0.24, S(4)).by(ARIA),
                n(2.0, 0.2, S(1)).by(ARIA),
                n(2.25, 0.2, S(1)).by(ARIA),
                n(2.5, 0.2, S(1)).by(ARIA),
                n(2.75, 0.2, S(3)).by(ARIA),
                n(3.0, 0.14, L(1)).with(&[T(1)]).by(CLONK).db(2.0),
                n(3.4, 0.4, C(0)).by(SAGS).db(-4.0),
            ])
            .alone(&[
                n(1.0, 0.12, C(1)).by(STAC),
                n(1.5, 0.12, C(2)).by(POP),
                n(1.75, 0.8, S(4)).by(ROSE),
            ]),
        // MIND THE GLASS: do, ti, do, ti on tiptoe; good day, says the cap; and all the glass there is, from the top down; hm? they
        // look at each other, and at us; the cap goes on again, plop; and CLONK, the frame, round your neck; and do, ti, do on
        // tiptoe. With you gone the cap comes down, plop; two steps, and it is on again
        own(
            &[
                n(-3.0, 0.14, S(0)).by(TIPTOE),
                n(-2.5, 0.14, S(-1)).by(TIPTOE),
                n(-2.0, 0.14, S(0)).by(TIPTOE),
                n(-1.5, 0.14, S(-1)).by(TIPTOE),
                n(-1.0, 0.4, C(1)).by(GOOD_DAY),
            ],
            &[&[
                n(0.0, 0.1, T(0)).with(&[T(1), L(0)]).by(CLONK),
                n(0.15, 0.1, T(1)).by(GLASS),
                n(0.3, 0.1, T(2)).by(GLASS),
                n(0.45, 0.1, T(1)).by(GLASS).db(-2.0),
                n(0.6, 0.1, T(3)).by(GLASS).db(-3.0),
                n(0.8, 0.1, T(2)).by(GLASS).db(-6.0),
            ]],
        )
        .stays(&[
            n(1.2, 0.2, C(1)).by(ASKS),
            n(1.55, 0.18, C(0)).by(ASKS),
            n(1.78, 0.1, C(2)).by(POP),
            n(2.0, 0.16, L(1)).with(&[T(1)]).by(CLONK).db(2.0),
            n(3.0, 0.14, S(0)).by(TIPTOE),
            n(3.42, 0.14, S(-1)).by(TIPTOE),
            n(3.84, 0.14, S(0)).by(TIPTOE),
        ])
        .alone(&[
            n(0.6, 0.12, C(-1)).by(STAC),
            n(1.0, 0.14, S(0)).by(TIPTOE),
            n(1.2, 0.14, S(1)).by(TIPTOE),
            n(1.6, 0.12, C(2)).by(POP),
            n(2.4, 0.14, S(0)).by(TIPTOE),
            n(2.82, 0.14, S(-1)).by(TIPTOE),
            n(3.24, 0.14, S(0)).by(TIPTOE),
        ])
        .band(&[(-1.0, -0.5, -14.0)]),
        // WRONG DOOR: a door on castors; it rolls; you go back a few steps; BONK, a wall; the door shuts; the other one creaks open;
        // nobody says a word; whack; slam; and over it goes, clack: it was only a door. With you gone: hm? and it is shut so softly
        own(
            &[
                n(-4.0, 0.3, C(0)).by(CREAKS),
                n(-3.0, 1.2, L(2)).by(ROLLS).db(-3.0),
                n(-1.0, 0.1, S(0)).by(STAC),
                n(-0.85, 0.1, S(1)).by(STAC),
                n(-0.7, 0.1, S(2)).by(STAC),
            ],
            &[
                &[n(0.0, 0.18, C(-1)).with(&[L(0)]).by(BONK)],
                &[n(0.0, 0.2, C(2)).with(&[C(0)]).by(WHACK)],
            ],
        )
        .act(&[
            n(0.66, 0.1, C(-1)).by(KA),
            n(1.0, 0.45, C(1)).by(CREAKS_OPEN),
            n(2.5, 0.16, L(0)).with(&[L(2)]).by(STOP).db(2.0),
            n(3.0, 0.2, C(3)).by(TIMBER),
            n(3.24, 0.12, T(1)).by(TIN),
        ])
        .alone(&[
            n(1.0, 0.2, C(1)).by(CREAKS_OPEN),
            n(1.25, 0.2, C(0)).by(ASKS),
            n(1.72, 0.16, C(-1)).by(SOFT).db(-4.0),
        ]),
        // FULL HOUSE: the arch lifts its head, and stands up with its stage; the lamp finds you, a note that shines; half the book
        // is lifted; and over it comes, and claps shut, a step lower each; it creaks open; boing, you; and the arch comes down on
        // you, and stays there. With you gone it is a small boing: half of you; hm? hm? and it folds itself away, tick
        own(
            &[
                n(-4.0, 0.25, L(0)).by(RISES),
                n(-3.0, 0.45, L(1)).by(RISES).db(2.0),
                n(-2.0, 0.9, C(3)).with(&[C(2)]).by(SHINES),
                n(-1.0, 0.48, C(-1)).by(LIFTS),
            ],
            &[
                &[n(0.0, 0.42, L(3)).with(&[L(1)]).by(CLAPS)],
                &[n(0.0, 0.42, L(2)).with(&[L(0)]).by(CLAPS)],
                &[n(0.0, 0.9, L(1)).with(&[L(0)]).by(CLAPS)],
            ],
        )
        .stays(&[
            n(0.75, 0.4, C(0)).by(CREAKS_OPEN),
            n(1.25, 0.9, C(2)).by(BOING),
            n(2.75, 0.2, C(1)).by(CREAKS).db(-3.0),
            n(3.0, 0.22, C(3)).by(TIMBER),
            n(3.25, 0.3, L(0)).with(&[L(2)]).by(STOP).db(2.0),
        ])
        .alone(&[
            n(0.7, 0.28, C(0)).by(CREAKS_OPEN),
            n(1.0, 0.22, C(3)).by(BOING),
            n(1.25, 0.14, C(1)).by(ASKS),
            n(1.44, 0.14, C(2)).by(ASKS),
            n(1.62, 0.2, C(1)).by(FALLS),
            n(1.85, 0.08, C(3)).by(TIN),
            n(3.0, 0.22, C(3)).by(TIMBER),
            n(3.25, 0.3, L(0)).with(&[L(2)]).by(STOP),
        ]),
    ],
)
.again(&[
    // ... the peacock: it rolls past, and you hop after it, hop, hop, higher each time; BRAAAM, and six fans, up the chord; and down
    // they come, two by two; your coat after them; pok, pok; the last feather sails past your nose; and a chicken says what it is.
    // With you gone they all drop off at once, for nobody; pok
    own(
        &[
            n(-4.0, 0.22, C(2)).by(SQUEAKS),
            n(-3.5, 0.22, C(2)).by(SQUEAKS),
            n(-3.0, 0.45, L(1)).by(ROLLS).db(-4.0),
            n(-2.5, 0.14, C(0)).by(STAC),
            n(-2.0, 0.14, C(1)).by(STAC),
            n(-1.5, 0.14, C(2)).by(STAC),
            n(-1.2, 0.3, C(3)).by(SOFT),
        ],
        &[&[
            n(0.0, 0.12, L(0)).with(&[L(2), L(3)]).by(BRAAAM),
            n(0.13, 0.08, C(0)).by(TIN),
            n(0.21, 0.08, C(1)).by(TIN),
            n(0.29, 0.08, C(2)).by(TIN),
            n(0.37, 0.08, C(3)).by(TIN),
            n(0.45, 0.3, C(4)).by(SHAKE),
        ]],
    )
    .act(&[
        n(1.0, 0.3, C(4)).with(&[C(3)]).by(DROOPS),
        n(1.5, 0.3, C(3)).with(&[C(2)]).by(DROOPS),
        n(2.0, 0.18, C(2)).with(&[C(1)]).by(DROOPS),
        n(2.2, 0.22, C(0)).by(FALLS),
        n(2.5, 0.08, C(1)).by(POP),
        n(2.65, 0.08, C(1)).by(POP),
        n(2.85, 0.7, C(4)).by(SAILS),
        n(3.65, 0.25, C(3)).by(CACKLES).db(1.0),
    ])
    .alone(&[
        n(0.6, 0.2, C(4)).by(DROOPS),
        n(0.85, 0.2, C(3)).by(DROOPS),
        n(1.1, 0.2, C(2)).by(DROOPS),
        n(1.5, 0.08, C(1)).by(POP),
        n(1.65, 0.08, C(1)).by(POP),
    ]),
    // ... the big baby: the board on its castors; flump, so soft; plop, a dummy; nuk, nuk, nuk, nuk; plop, out with it; a lip shakes; and
    // it bawls. With you gone it goes on by itself, nuk ... nuk
    own(BOARD_WIND, &[&[n(0.0, 0.7, L(0)).with(&[L(2)]).by(FLUMP)]])
        .act(&[
            n(1.0, 0.12, C(2)).by(POP).db(2.0),
            n(1.5, 0.14, C(1)).by(NUK),
            n(1.75, 0.14, C(0)).by(NUK),
            n(2.0, 0.14, C(1)).by(NUK),
            n(2.25, 0.14, C(0)).by(NUK),
            n(2.5, 0.12, C(4)).by(POP).db(2.0),
            n(2.68, 0.26, C(2)).by(WHIMPERS).db(-3.0),
            n(3.0, 0.45, C(4)).by(BAWLS).db(2.0).hard(),
            n(3.5, 0.45, C(3)).by(BAWLS).db(1.0).hard(),
        ])
        .alone(&[
            n(1.0, 0.12, C(2)).by(POP).db(2.0),
            n(1.5, 0.14, C(1)).by(NUK),
            n(2.0, 0.14, C(0)).by(NUK),
            n(2.5, 0.14, C(1)).by(NUK),
            n(3.0, 0.14, C(0)).by(NUK),
        ]),
])];
