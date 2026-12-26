//! SARRUSOPHONE's attacks as they are heard, as `bf-shows/src/fighters/sarrusophone.rs` draws them: bones, dry slaps down
//! the chord, on the lowest and loudest reed there is.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, L, T};
use super::ways::{AIR, CLICK, FALLS, GROWL, RISES, ROARS, SIGH, SLAP, SOFT, STAC, STOP};
use super::{N, Row, n, own, row};
use crate::composer2::idiom::Way;

/// It draws breath, as long as it can, and sneezes itself to pieces.
const INHALES: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(500.0), Way::Hairpin(0.1, 1.0)];
const TCHOO: &[Way] = &[Way::Tech(Technique::Flutter), Way::Fall(-700.0)];
/// Down it goes; it chews; it wonders.
const GULPS: &[Way] = &[Way::Slide(-400.0), Way::Staccato];
const CHEWS: &[Way] = &[Way::Tech(Technique::Growl), Way::Staccato];
const ASKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.4, 0.9)];
/// A burning rock from the top of the sky.
const WHISTLES: &[Way] = &[Way::Slide(-900.0), Way::Hairpin(0.3, 1.0)];
/// Old joints that turn; a great mouth that opens.
const CREAKS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(150.0), Way::Hairpin(0.3, 1.0)];
/// Ha: from the belly, and it drops.
const LAUGHS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-200.0), Way::Staccato];
/// Bread crumbs in hot fat.
const CRACKLES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Stop];
/// Something of steel that comes round and round.
const WHIRLS: &[Way] = &[Way::Wobble(180.0, 4.0), Way::Hairpin(0.4, 1.0)];

/// Two feet, low; its jaw claps; and it runs.
const STAMPS: &[N] = &[
    n(-4.0, 0.25, L(1)).by(SLAP),
    n(-3.0, 0.25, L(0)).by(SLAP).hard(),
    n(-2.0, 0.25, L(1)).by(SLAP).hard(),
    n(-1.5, 0.15, C(-1)).by(STOP),
    n(-1.0, 0.15, C(0)).by(STOP),
    n(-0.7, 0.15, C(1)).by(STOP),
];

pub(super) const ROWS: [Row; 1] = [row(
    "SARRUSOPHONE",
    [
        // Chomp: two feet; its jaw claps; CHOMP; gulp; and down you go inside, rib, rib, rib; plop, out at the bottom; what was
        // that? With you gone it chews on nothing, and the crumbs fall through
        own(
            STAMPS,
            &[
                &[n(0.0, 0.14, C(0)).with(&[L(0)]).by(SLAP), n(0.16, 0.3, L(0)).by(GROWL)],
                &[n(0.0, 0.2, L(0)).by(STAC)],
            ],
        )
        .act(&[
            n(0.62, 0.2, C(1)).by(GULPS),
            n(1.0, 0.15, C(3)).by(SLAP),
            n(1.5, 0.15, C(2)).by(SLAP),
            n(2.0, 0.15, C(1)).by(SLAP),
            n(3.4, 0.35, C(2)).by(ASKS),
        ])
        .alone(&[
            n(0.75, 0.18, C(-1)).by(CHEWS),
            n(1.25, 0.18, C(0)).by(CHEWS),
            n(1.75, 0.18, C(-1)).by(CHEWS),
            n(2.2, 0.1, T(0)).by(STOP).db(-5.0),
            n(2.45, 0.1, T(1)).by(STOP).db(-6.0),
            n(2.7, 0.1, T(2)).by(STOP).db(-7.0),
            n(3.3, 0.35, C(2)).by(ASKS),
        ]),
        // TINY ARMS: a giant comes, each step deeper; pit, pat, pit, pat, the smallest sounds it has; it looks at them; and
        // WHAM, the biggest. With you gone the little arm goes on
        own(
            &[
                n(-4.0, 0.4, L(2)).by(SLAP).hard(),
                n(-3.0, 0.4, L(1)).by(SLAP).hard(),
                n(-2.0, 0.4, L(0)).by(SLAP).hard(),
                n(-1.4, 0.7, L(0)).by(CREAKS),
            ],
            &[
                &[n(0.0, 0.1, T(0)).by(STOP).db(-10.0)],
                &[n(0.0, 0.1, T(1)).by(STOP).db(-10.0)],
                &[n(0.0, 0.1, T(0)).by(STOP).db(-10.0)],
                &[n(0.0, 0.1, T(1)).by(STOP).db(-10.0)],
                &[n(0.0, 0.14, L(1)).with(&[L(0)]).by(SLAP), n(0.16, 0.6, L(0)).by(GROWL)],
            ],
        )
        .act(&[n(2.25, 0.35, C(2)).by(ASKS)])
        .alone(&[
            n(3.5, 0.1, T(0)).by(STOP).db(-3.0),
            n(3.85, 0.1, T(1)).by(STOP).db(-4.0),
        ]),
        // DINO NUGGET: something of steel comes round, and hangs over you; stamped out, and it crackles; glug, head first into the
        // dip; a great mouth opens; and shuts, clack, nose to nose; one nudge, there, there. With you gone it is ashamed
        own(
            &[
                n(-3.0, 0.3, C(3)).by(STAC),
                n(-2.0, 0.5, C(1)).by(WHIRLS),
                n(-1.0, 0.4, C(3)).by(RISES),
            ],
            &[
                &[
                    n(0.0, 0.14, C(3)).with(&[C(-1)]).by(SLAP),
                    n(0.2, 0.12, C(2)).by(CRACKLES).db(-3.0),
                    n(0.38, 0.12, C(1)).by(CRACKLES).db(-5.0),
                    n(0.56, 0.12, C(2)).by(CRACKLES).db(-7.0),
                ],
                &[n(0.0, 0.35, C(0)).by(GULPS)],
            ],
        )
        .act(&[
            n(1.9, 0.6, L(0)).by(CREAKS),
            n(3.0, 0.1, C(3)).by(CLICK).db(4.0),
            n(3.5, 0.35, C(2)).by(SOFT).db(-2.0),
        ])
        .alone(&[n(2.4, 0.1, C(3)).by(CLICK).db(4.0), n(2.9, 0.6, C(1)).by(SIGH)]),
        // NOT THIS TIME: a rock out of the sky; its knees knock; it turns its back, old joints; CRACK, a home run; down it comes;
        // the dust goes; two steps; and it laughs, ha, ha, ha, ha. With you gone the slab falls on its face
        own(
            &[
                n(-4.0, 0.9, T(0)).by(WHISTLES),
                n(-3.0, 0.1, C(2)).by(CLICK).db(4.0),
                n(-2.8, 0.1, C(1)).by(CLICK).db(4.0),
                n(-2.6, 0.1, C(2)).by(CLICK).db(4.0),
                n(-2.4, 0.1, C(1)).by(CLICK).db(4.0),
                n(-2.0, 0.7, L(1)).by(CREAKS),
                n(-1.0, 0.12, C(1)).with(&[L(0)]).by(SLAP).hard(),
                n(-0.86, 0.34, C(2)).by(RISES),
            ],
            &[&[n(0.0, 0.9, L(0)).with(&[L(2)]).by(GROWL)]],
        )
        .act(&[
            n(1.5, 0.45, C(0)).by(AIR),
            n(2.35, 0.2, L(1)).by(SLAP).db(-3.0),
            n(2.7, 0.2, L(0)).by(SLAP).db(-2.0),
            n(3.0, 0.14, T(1)).by(LAUGHS),
            n(3.25, 0.14, T(0)).by(LAUGHS),
            n(3.5, 0.14, T(1)).by(LAUGHS).db(-2.0),
            n(3.75, 0.14, T(0)).by(LAUGHS).db(-4.0),
        ])
        .alone(&[
            n(1.5, 0.25, L(0)).with(&[L(1)]).by(SLAP),
            n(1.85, 0.2, L(1)).by(SLAP).db(-3.0),
            n(2.2, 0.2, L(0)).by(SLAP).db(-2.0),
            n(2.5, 0.14, T(1)).by(LAUGHS),
            n(2.75, 0.14, T(0)).by(LAUGHS),
            n(3.0, 0.14, T(1)).by(LAUGHS).db(-1.0),
            n(3.25, 0.14, T(0)).by(LAUGHS).db(-2.0),
            n(3.5, 0.14, T(1)).by(LAUGHS).db(-4.0),
        ]),
    ],
)
.again(&[
    // ... put together wrong: ah, aaah; TCHOO, and all its bones clatter down in a ring; clack, clack, clack, they jump back; it
    // stands, and looks at what it has got for a head; its own skull bites that; and grins. With you gone it takes your mat for one
    own(
        &[
            n(-4.0, 0.25, L(1)).by(SLAP),
            n(-3.0, 0.25, L(0)).by(SLAP).hard(),
            n(-1.9, 0.3, C(1)).by(INHALES).db(-3.0),
            n(-1.0, 0.45, C(2)).by(INHALES),
        ],
        &[
            &[
                n(0.0, 0.35, C(2)).with(&[L(0)]).by(TCHOO).hard(),
                n(0.42, 0.1, C(3)).by(SLAP),
                n(0.54, 0.1, C(1)).by(SLAP).db(-2.0),
                n(0.66, 0.1, C(2)).by(SLAP).db(-4.0),
            ],
            &[n(0.0, 0.2, C(-1)).with(&[L(0)]).by(CHEWS)],
        ],
    )
    .act(&[
        n(1.0, 0.15, C(0)).by(SLAP),
        n(1.5, 0.15, C(1)).by(SLAP),
        n(2.0, 0.15, C(2)).by(SLAP),
        n(2.5, 0.35, C(3)).by(ASKS),
        n(3.5, 0.3, C(1)).by(ASKS),
    ])
    .alone(&[
        n(0.7, 0.15, C(0)).by(SLAP),
        n(1.0, 0.15, C(1)).by(SLAP),
        n(1.5, 0.35, C(3)).by(STAC),
        n(2.5, 0.35, C(2)).by(ASKS),
    ]),
    // ... the dog: a mighty roar; tip-tip-tip-tip, somebody small; POP, out comes the shin bone; TIMBER, on to you; and after it on
    // one leg, hop, hop, and one hop on you. With you gone the dog comes back, and drags off all the rest, tug by tug
    own(
        &[
            n(-3.0, 0.9, L(0)).by(ROARS).hard(),
            n(-2.0, 0.1, T(1)).by(STOP),
            n(-1.8, 0.1, T(0)).by(STOP),
            n(-1.6, 0.1, T(1)).by(STOP),
            n(-1.4, 0.1, T(0)).by(STOP),
            n(-1.0, 0.15, C(3)).by(SLAP).hard(),
        ],
        &[
            &[
                n(0.0, 0.14, L(0)).with(&[L(1)]).by(SLAP),
                n(0.16, 0.5, C(1)).by(FALLS),
                n(0.68, 0.14, L(1)).by(SLAP),
            ],
            &[n(0.0, 0.2, L(1)).by(STAC)],
        ],
    )
    .act(&[
        n(2.0, 0.2, C(0)).by(STAC),
        n(2.5, 0.2, C(1)).by(STAC),
        n(3.4, 0.1, T(1)).by(STOP).db(-3.0),
        n(3.6, 0.1, T(0)).by(STOP).db(-4.0),
    ])
    .alone(&[
        n(0.85, 0.1, T(1)).by(STOP),
        n(1.05, 0.1, T(0)).by(STOP),
        n(1.25, 0.1, T(1)).by(STOP),
        n(1.5, 0.35, L(1)).by(CREAKS),
        n(2.2, 0.35, L(1)).by(CREAKS).db(-2.0),
        n(2.9, 0.35, L(1)).by(CREAKS).db(-4.0),
    ]),
])];
