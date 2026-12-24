//! The saxophones.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{N, OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

/// A star, a ping: struck, and long in the dark.
const PING: &[Way] = &[Way::Hairpin(1.0, 0.05)];
/// A swarm: the tongue rolled, out of nothing.
const SWARMS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.3, 1.0)];
/// Rubber under too much weight, a creak.
const CREAKS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(150.0)];
const RUBBER: &[Way] = &[Way::Slide(600.0), Way::Hairpin(1.0, 0.4)];
/// A steel ruler let go over the edge of a table.
const RULER: &[Way] = &[Way::Wobble(160.0, 12.0), Way::Slide(-600.0), Way::Hairpin(1.0, 0.1)];
/// Two notes shaken: electric.
const TRILL: &[Way] = &[Way::Wobble(120.0, 11.0)];
const SCOOP: &[Way] = &[Way::Scoop(-300.0), Way::Vibrato(30.0)];
/// A growl cut dead.
const CUT: &[Way] = &[Way::Tech(Technique::Growl), Way::Stop];
/// Down an octave, running home.
const HOME: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(1.0, 0.6)];
/// A goose: the honk, the same out of a small one, a purr, a cork out of its neck, a gulp, a gasp.
const HONK: &[Way] = &[Way::Tech(Technique::Growl), Way::Scoop(-500.0)];
const PEEP: &[Way] = &[Way::Scoop(-400.0), Way::Staccato];
const PURRS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.3, 0.5)];
const CORK: &[Way] = &[Way::Tech(Technique::Slap), Way::Slide(700.0)];
const GULP: &[Way] = &[Way::Slide(-700.0), Way::Hairpin(1.0, 0.4)];
const GASP: &[Way] = &[Way::Tongue(Technique::Breath), Way::Slide(1200.0)];
/// It pulls, with all it has.
const PULLS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(500.0)];
/// Half of it air: they stand and stare; and something that comes up from below.
const SUBTONE: &[Way] = &[Way::Tech(Technique::Subtone)];
const SUB_COMES: &[Way] = &[Way::Tech(Technique::Subtone), Way::Hairpin(0.1, 1.0)];
/// Wood under a knife; a cork that will not come; a brush on wet fur; paper wings; one that does not know how yet.
const SCRAPE: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(200.0), Way::Stop];
const STRAINS: &[Way] = &[Way::Slide(260.0), Way::Hairpin(0.5, 1.0)];
const FURIOUS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Wobble(150.0, 4.0)];
const BRUSH: &[Way] = &[Way::Tech(Technique::Growl), Way::Fall(-500.0), Way::Hairpin(1.0, 0.3)];
const WINGS: &[Way] = &[Way::Tongue(Technique::Breath), Way::Staccato];
const UNSURE: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-200.0),
    Way::Hairpin(0.3, 0.8),
];
/// A lamp that goes round where it lies, slower and slower; a far answer.
const WHIRRS: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-200.0),
    Way::Hairpin(1.0, 0.5),
];
const FAR_PING: &[Way] = &[Way::Tech(Technique::Subtone), Way::Hairpin(1.0, 0.05)];
/// Air past an ear; teeth; a magnet that pulls; a winch; iron rings, one on the other; a door.
const PAST: &[Way] = &[
    Way::Tech(Technique::AirTone),
    Way::Slide(-500.0),
    Way::Hairpin(0.3, 0.6),
];
const PULLED: &[Way] = &[Way::Tech(Technique::Subtone), Way::Slide(200.0), Way::Hairpin(0.2, 1.0)];
const SHAKES: &[Way] = &[Way::Tech(Technique::Growl), Way::Hairpin(1.0, 0.3)];
const GROANS_DOWN: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-500.0)];
const GROANS_UP: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(500.0), Way::Hairpin(0.4, 1.0)];
const CLAPS: &[Way] = &[Way::Tech(Technique::Slap), Way::Fall(-200.0)];
/// A plunger that is pulled back; a table that tips.
const PULLS_BACK: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(300.0), Way::Hairpin(0.3, 0.9)];
const RUMBLES: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-900.0),
    Way::Hairpin(0.4, 1.0),
];
const GLUGS: &[Way] = &[Way::Slide(-300.0), Way::Staccato];
/// A washing machine: water that rises; one slosh; the spin; and it runs down.
const FILLS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(700.0), Way::Hairpin(0.4, 1.0)];
const SLOSH: &[Way] = &[Way::Tech(Technique::AirTone), Way::Wobble(200.0, 2.0)];
const SPINS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Wobble(60.0, 14.0)];
const RUNS_DOWN: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-1200.0),
    Way::Hairpin(1.0, 0.1),
];
/// A whale breathes in, all the way; and what is a cough for it.
const BREATHES_IN: &[Way] = &[
    Way::Tech(Technique::AirTone),
    Way::Slide(1200.0),
    Way::Hairpin(0.1, 1.0),
];
const RUMBLES_UP: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(500.0), Way::Hairpin(0.2, 1.0)];
const COUGHS: &[Way] = &[Way::Tech(Technique::Growl), Way::Fall(-300.0)];
const SOUR: &[Way] = &[Way::Wobble(100.0, 9.0), Way::Slide(-80.0)];
const SQUEEZED: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(200.0), Way::Hairpin(1.0, 0.6)];
const WHISTLES_DOWN: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(0.6, 0.4)];
/// A bump; a plaster on it.
const THROBS: &[Way] = &[Way::Tech(Technique::Subtone), Way::Hairpin(0.4, 1.0)];
const PAT: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Stop];
/// What the endings of the ordinary attack of the ALTO SAX share.
const ALTO_SAX_WIND: &[N] = &[
    n(-4.0, 0.15, C(0)).by(SLAP),
    n(-3.5, 0.12, C(2)).by(CLICK).db(3.0),
    n(-2.75, 0.24, S(2)),
    n(-2.5, 0.24, S(3)).slur(),
    n(-2.25, 0.24, S(4)).slur(),
    n(-2.0, 0.3, S(2)),
    n(-1.5, 0.95, C(2)).by(COMES),
];
/// A tape measure that quivers in the air; and nothing but breath.
const HUMS_OFF: &[Way] = &[Way::Tech(Technique::Slap), Way::Wobble(70.0, 12.0)];
const PFF: &[Way] = &[Way::Tech(Technique::AirTone), Way::Hairpin(1.0, 0.1)];
/// The coin that has come out of the machine.
const COIN_SPINS: &[Way] = &[Way::Wobble(90.0, 11.0), Way::Hairpin(1.0, 0.3)];
/// What the endings of the ordinary attack of the BASS SAX share.
const BASS_SAX_WIND: &[N] = &[
    n(-4.0, 1.8, C(0)).by(PULLS_BACK),
    n(-2.0, 0.3, C(2)).by(SLAP),
    n(-1.0, 0.3, C(3)).by(SLAP),
];
/// A light that shines right through somebody: proud, and it wobbles.
const PROUD: &[Way] = &[Way::Wobble(60.0, 4.0), Way::Hairpin(0.9, 0.7)];
/// It cries, a thin line and sorry for itself.
const CRIES: &[Way] = &[
    Way::Tech(Technique::Subtone),
    Way::Wobble(90.0, 5.0),
    Way::Slide(-200.0),
    Way::Hairpin(0.8, 0.4),
];
/// What the endings of the ordinary attack of the SOPRILLO SAX share.
const SOPRILLO_SAX_WIND: &[N] = &[
    n(-4.0, 0.9, C(0)).by(FLUTTER).db(-4.0),
    n(-3.0, 0.9, C(1)).by(FLUTTER).db(-3.0),
    n(-2.0, 0.45, C(0)).by(TRILL),
    n(-1.5, 0.45, C(1)).by(TRILL),
    n(-1.0, 0.45, C(2)).by(TRILL),
];

pub(super) const ROWS: [Row; 7] = [
    row(
        "SOPRANO SAX",
        [
            // Hornet swarm: a hornet: it buzzes along a stone, and is sharp: ting; it comes; the sting; and it swells, and swells, and you
            // are all one bump; pat, two plasters
            own(
                &[
                    n(-4.0, 0.22, C(1)).by(FLUTTER),
                    n(-3.5, 0.22, C(0)).by(FLUTTER),
                    n(-3.25, 0.22, C(1)).by(FLUTTER),
                    n(-3.0, 0.22, C(0)).by(FLUTTER),
                    n(-2.75, 0.22, C(1)).by(FLUTTER),
                    n(-2.0, 0.7, C(4)).by(PING).db(-2.0),
                    n(-1.0, 0.45, C(2)).by(SWARMS),
                ],
                &[&[n(0.0, 0.09, C(4)).by(STOP), n(0.1, 0.6, C(0)).by(THROBS)]],
            )
            .act(&[
                n(1.0, 0.42, C(0)).by(STRAINS).db(-1.0),
                n(1.5, 0.44, C(0)).by(GROANS_UP).db(1.0),
                n(2.0, 0.14, C(1)).by(PAT),
                n(2.12, 0.14, C(1)).by(PAT),
            ]),
            // KICK THE HIVE: thump, there it hangs; a boot; a kick; a crack, wet; slap; and they are all over you, and a bear's paw
            // brushes them off, honey and all, lower each time; nothing: how clever; the hive rolls; bzz, bzz, bzz, after it; a drop
            own(
                &[
                    n(-4.0, 0.15, C(-1)).by(SLAP).hard(),
                    n(-3.0, 0.12, C(0)).by(SLAP).hard(),
                    n(-2.85, 0.8, C(1)).by(RISES),
                    n(-1.0, 0.15, C(2)).by(SPLAT).hard(),
                    n(-0.65, 0.14, C(-1)).by(SLAP),
                ],
                &[
                    &[n(0.0, 0.4, C(4)).with(&[C(5)]).by(BRUSH).pan(-0.7)],
                    &[n(0.0, 0.4, C(3)).with(&[C(4)]).by(BRUSH).pan(0.7)],
                    &[n(0.0, 0.4, C(2)).with(&[C(3)]).by(BRUSH).pan(-0.3)],
                    &[n(0.0, 0.5, C(1)).with(&[C(2)]).by(BRUSH).pan(0.3)],
                ],
            )
            .stays(&[
                n(2.5, 0.3, C(-1)).by(WHIRRS),
                n(2.8, 0.2, C(2)).by(FLUTTER),
                n(3.0, 0.2, C(3)).by(FLUTTER),
                n(3.2, 0.2, C(4)).by(FLUTTER),
                n(3.45, 0.12, T(1)).by(STOP).db(-2.0),
            ])
            .band(&[(1.6, 2.5, -10.0)]),
            // BUZZ OFF: a frame is sawn, twice; it is nailed on; then a tap an eighth: they build; and it hatches
            own(
                &[
                    n(-3.0, 0.7, C(0)).by(FLUTTER),
                    n(-2.0, 0.7, C(1)).by(FLUTTER),
                    n(-1.0, 0.45, C(2)).by(FALLS),
                ],
                &[&[n(0.0, 0.3, C(-1)).by(SLAP), n(0.33, 0.4, C(0)).by(SWARMS)]],
            )
            .act(&[
                n(1.0, 0.12, C(0)).by(CLICK),
                n(1.5, 0.12, C(1)).by(CLICK),
                n(2.0, 0.12, C(0)).by(CLICK),
                n(2.5, 0.12, C(2)).by(CLICK),
                n(3.0, 0.12, C(0)).by(CLICK),
                n(3.5, 0.12, C(1)).by(CLICK),
            ])
            .off(&[
                n(0.0, 0.22, C(1)).by(FLUTTER),
                n(0.25, 0.22, C(2)).by(FLUTTER),
                n(0.5, 0.8, C(3)).by(FLUTTER),
            ]),
            // QUEEN: the guards, the salute; she comes down, and sits; and a present: a box; paper; a crown: clack; and paper wings,
            // away
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(STAC),
                    n(-3.75, 0.2, C(0)).by(STAC),
                    n(-3.5, 0.9, C(3)),
                    n(-2.5, 0.45, C(2)),
                    n(-2.0, 0.45, C(1)),
                    n(-1.5, 0.95, C(2)).by(SWARMS),
                ],
                &[&[n(0.0, 0.9, C(3)).by(SHAKE)]],
            )
            .stays(&[
                n(1.0, 0.15, C(-1)).by(SLAP),
                n(1.2, 0.25, C(1)).by(WINGS).db(-3.0),
                n(1.5, 0.14, T(1)).by(STOP),
                n(1.65, 0.4, C(4)).by(PING).db(-4.0),
                n(2.9, 0.15, C(2)).by(WINGS),
                n(3.1, 0.15, C(2)).by(WINGS).db(-2.0),
                n(3.3, 0.15, C(2)).by(WINGS).db(-4.0),
            ])
            .alone(&[
                n(2.05, 0.15, C(-1)).by(SLAP),
                n(2.25, 0.25, C(1)).by(WINGS).db(-3.0),
                n(2.5, 0.14, T(1)).by(STOP),
                n(2.9, 0.15, C(2)).by(WINGS),
                n(3.1, 0.15, C(2)).by(WINGS).db(-2.0),
                n(3.3, 0.15, C(2)).by(WINGS).db(-4.0),
            ]),
        ],
    )
    .again(&[
        // the second time it does not come out again: sting; a tug, like rubber; it hangs there and buzzes, to the left, to the
        // right, to the left; pling, off you fly; and bump
        own(
            &[
                n(-3.0, 0.4, C(0)).by(SCRAPE),
                n(-2.5, 0.4, C(1)).by(SCRAPE),
                n(-2.0, 0.4, C(2)).by(SCRAPE),
                n(-1.5, 0.95, C(2)).by(SWARMS),
            ],
            &[&[n(0.0, 0.18, C(-1)).with(&[C(3)]).by(SLAP)]],
        )
        .act(&[
            n(0.45, 0.4, C(2)).by(RUBBER),
            n(1.0, 0.42, C(2)).by(FURIOUS).pan(-0.7),
            n(1.5, 0.42, C(3)).by(FURIOUS).pan(0.7),
            n(2.0, 0.42, C(2)).by(FURIOUS).pan(-0.7),
            n(2.5, 0.3, C(4)).by(PING),
            n(2.9, 0.2, C(-1)).by(PAT),
        ]),
        // it drinks something first: gulp, gulp, gulp; the sting; and you have three stripes, pat, pat, pat; two wings; you?; and off
        // you go, a third too low; plop
        own(
            &[
                n(-3.0, 0.3, C(1)).by(GULP),
                n(-2.5, 0.3, C(1)).by(GULP),
                n(-2.0, 0.3, C(2)).by(GULP),
                n(-1.5, 0.95, C(2)).by(SWARMS),
            ],
            &[&[n(0.0, 0.14, C(4)).by(STOP), n(0.16, 0.3, C(3)).by(FLUTTER)]],
        )
        .act(&[
            n(0.5, 0.12, C(-1)).by(SLAP),
            n(0.75, 0.12, C(-1)).by(SLAP),
            n(1.0, 0.12, C(-1)).by(SLAP),
            n(1.2, 0.2, C(2)).by(WINGS),
            n(1.5, 0.25, C(4)).by(PEEP),
            n(1.8, 1.15, C(1)).by(UNSURE),
            n(3.0, 0.2, C(-1)).by(PAT),
        ]),
    ]),
    row(
        "TENOR SAX",
        [
            // Finders keepers: a cork, a goose; ting: it has found a knife; it waddles over, to and fro; ting, once more; CHOP; three
            // slices fan out: plip, plip, plip; one for each of the others; and you cry, until you pull yourself together: pop
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(CORK),
                    n(-3.5, 0.4, T(1)).by(PING),
                    n(-3.0, 0.2, C(0)).by(STAC),
                    n(-2.75, 0.2, C(1)).by(STAC),
                    n(-2.5, 0.2, C(0)).by(STAC),
                    n(-2.25, 0.2, C(1)).by(STAC),
                    n(-2.0, 0.2, C(0)).by(STAC),
                    n(-1.75, 0.2, C(1)).by(STAC),
                    n(-1.5, 0.2, C(0)).by(STAC),
                    n(-1.2, 0.5, T(2)).by(PING),
                ],
                &[&[
                    n(0.0, 0.12, C(2)).with(&[L(0)]).by(CUT),
                    n(0.15, 0.07, C(4)).by(STOP),
                    n(0.23, 0.07, C(3)).by(STOP),
                    n(0.31, 0.07, C(2)).by(STOP),
                ]],
            )
            .stays(&[
                n(0.5, 0.1, C(4)).by(STOP),
                n(0.8, 0.19, C(3)).by(CRIES).db(-4.0),
                n(1.0, 0.1, C(3)).by(STOP),
                n(1.12, 0.36, C(3)).by(CRIES).db(-4.0),
                n(1.5, 0.1, C(2)).by(STOP),
                n(1.95, 0.25, C(1)).by(CORK),
                n(2.3, 0.7, C(3)).by(CRIES).db(-6.0),
            ]),
            // MY KIDS!: peep, peep, peep: three small ones look out; they are off, purring; a breath is drawn; feet;
            // the mother's HONK, and the two that peep after her; and they are led home
            own(
                &[
                    n(-4.0, 0.2, T(2)).by(PEEP),
                    n(-3.5, 0.2, T(1)).by(PEEP),
                    n(-3.0, 0.2, T(0)).by(PEEP),
                    n(-2.0, 0.8, C(1)).by(PURRS).db(-4.0),
                    n(-1.1, 0.2, C(0)).by(GASP),
                    n(-0.87, 0.12, C(-1)).by(SLAP),
                    n(-0.75, 0.12, C(-1)).by(SLAP),
                    n(-0.63, 0.12, C(-1)).by(SLAP),
                ],
                &[
                    &[
                        n(0.0, 0.16, L(0)).by(GROWL),
                        n(0.17, 0.6, L(3)).with(&[L(4), L(5)]).by(HONK),
                    ],
                    &[n(0.0, 0.4, T(1)).by(PEEP)],
                    &[n(0.0, 0.4, T(0)).by(PEEP)],
                ],
            )
            .stays(&[
                n(3.0, 0.3, L(3)).by(HONK),
                n(3.4, 0.12, C(-1)).by(SLAP).db(-3.0),
                n(3.55, 0.12, C(-1)).by(SLAP).db(-5.0),
                n(3.7, 0.12, C(-1)).by(SLAP).db(-7.0),
                n(3.85, 0.12, C(-1)).by(SLAP).db(-9.0),
            ]),
            // DO NOT FEED: a crumb falls; tock; one looks up, and then all of them: hush; and they are on it, all at
            // once, across each other; one last peck; fed, they purr
            own(
                &[
                    n(-3.0, 0.8, T(0)).by(FALLS),
                    n(-2.0, 0.15, C(-1)).by(SLAP).hard(),
                    n(-1.5, 0.45, L(0)).by(SUBTONE).db(-5.0),
                    n(-1.0, 0.45, L(0))
                        .with(&[C(-1), S(0), S(1), S(2)])
                        .by(SUBTONE)
                        .db(-4.0),
                ],
                &[
                    &[
                        n(0.0, 0.2, C(3)).with(&[L(0), C(1)]).by(HONK),
                        n(0.25, 0.2, C(2)).by(HONK),
                        n(0.5, 0.2, L(1)).with(&[C(3)]).by(HONK),
                        n(1.0, 0.2, C(0)).with(&[C(2)]).by(HONK),
                        n(1.25, 0.3, C(3)).by(HONK),
                    ],
                    &[n(0.0, 0.15, C(3)).by(SLAP)],
                ],
            )
            .stays(&[n(2.25, 0.3, C(0)).by(SUBTONE), n(2.75, 0.9, T(1)).by(PURRS).db(-3.0)])
            .band(&[(-1.8, -0.5, -14.0)]),
            // MINE NOW: two far honks; something comes up from below; honk, honk; it is caught; gulp, gone; and gone,
            // and gone; it looks round, and out it comes again
            own(
                &[
                    n(-4.0, 0.2, C(3)).by(HONK).db(-5.0),
                    n(-3.5, 0.2, C(3)).by(HONK).db(-5.0),
                    n(-3.0, 0.95, L(0)).by(SUB_COMES),
                    n(-2.0, 0.45, L(0)).by(SUB_COMES).db(2.0),
                    n(-1.5, 0.2, C(3)).by(HONK).db(-3.0),
                    n(-1.25, 0.2, C(3)).by(HONK).db(-3.0),
                    n(-1.0, 0.4, C(0)).by(PULLS),
                ],
                &[&[n(0.0, 0.15, C(0)).with(&[L(0)]).by(SLAP), n(0.16, 0.3, L(0)).by(GROWL)]],
            )
            .stays(&[
                n(0.6, 0.3, C(1)).by(RISES),
                n(1.0, 0.3, C(0)).by(GULP),
                n(1.35, 0.6, C(2)).by(HOME),
                n(2.0, 0.2, L(0)).by(SLAP),
                n(2.25, 0.2, L(1)).by(SLAP),
                n(2.5, 0.24, C(2)).by(TRILL),
                n(2.75, 0.3, C(1)).by(CORK),
                n(3.25, 0.15, C(4)).by(CLICK),
                n(3.5, 0.45, C(3)),
            ]),
        ],
    )
    .again(&[
        // the second time it has found a bottle: a cork pops; the same waddle; SMASH, and it foams; a proud honk, and the neck of
        // the bottle clinks down in it; and you have the hiccups, higher every time
        own(
            &[
                n(-4.0, 0.3, C(0)).by(CORK).db(-3.0),
                n(-3.5, 0.25, C(2)).by(CORK),
                n(-3.0, 0.2, C(0)).by(STAC),
                n(-2.75, 0.2, C(1)).by(STAC),
                n(-2.5, 0.2, C(0)).by(STAC),
                n(-2.25, 0.2, C(1)).by(STAC),
                n(-2.0, 0.2, C(0)).by(STAC),
                n(-1.75, 0.2, C(1)).by(STAC),
                n(-1.5, 0.2, C(0)).by(STAC),
                n(-1.0, 0.4, C(2)).by(PULLS),
            ],
            &[&[
                n(0.0, 0.14, C(4)).with(&[C(2), L(0)]).by(SLAP),
                n(0.15, 0.5, T(0)).by(PFF),
            ]],
        )
        .stays(&[
            n(0.72, 0.5, L(0)).with(&[C(1)]).by(HONK),
            n(1.25, 0.12, C(2)).by(PEEP),
            n(1.45, 0.1, T(1)).by(STOP).db(-3.0),
            n(2.0, 0.12, C(3)).by(PEEP),
            n(2.75, 0.12, C(4)).by(PEEP),
        ]),
        // the third time it is a bar stool: a hollow knock; the same waddle; CRACK, wood, and its splinters; the honk, and a leg
        // knocks down in it; and the seat goes round and round on you, low; and drops
        own(
            &[
                n(-4.0, 0.3, C(0)).by(CORK).db(-3.0),
                n(-3.5, 0.2, C(-1)).by(SLAP).hard(),
                n(-3.0, 0.2, C(0)).by(STAC),
                n(-2.75, 0.2, C(1)).by(STAC),
                n(-2.5, 0.2, C(0)).by(STAC),
                n(-2.25, 0.2, C(1)).by(STAC),
                n(-2.0, 0.2, C(0)).by(STAC),
                n(-1.75, 0.2, C(1)).by(STAC),
                n(-1.5, 0.2, C(0)).by(STAC),
                n(-1.0, 0.4, C(1)).by(PULLS),
            ],
            &[&[
                n(0.0, 0.1, C(1)).with(&[C(3)]).by(CUT),
                n(0.12, 0.08, C(3)).by(SLAP),
                n(0.22, 0.08, C(4)).by(SLAP),
                n(0.33, 0.08, C(2)).by(SLAP),
            ]],
        )
        .stays(&[
            n(0.72, 0.5, L(0)).with(&[C(1)]).by(HONK),
            n(1.3, 0.12, C(0)).by(SLAP).db(-1.0),
            n(1.5, 0.47, C(-1)).by(FURIOUS).db(-3.0),
            n(2.0, 0.47, C(-1)).by(FURIOUS).db(-4.0),
            n(2.5, 0.47, C(-1)).by(FURIOUS).db(-5.0),
            n(3.0, 0.2, C(-1)).by(SLAP),
        ]),
    ]),
    row(
        "ALTO SAX",
        [
            // Spotlight solo: clack, click; a lick under the lamp; it finds you; clack, the lamp itself. It lies behind you, and its
            // light comes right through you: a chord much too big, that wobbles as you hop; a fly; a flicker; click
            own(
                ALTO_SAX_WIND,
                &[&[n(0.0, 0.16, C(1)).with(&[C(3)]).by(SLAP), n(0.18, 0.4, C(3)).by(SCOOP)]],
            )
            .stays(&[
                n(1.0, 1.35, C(1)).with(&[C(0), C(2), C(3)]).by(PROUD),
                n(2.62, 0.3, C(4)).by(TRILL).db(-5.0),
                n(2.95, 0.1, C(4)).by(CLICK).db(4.0),
            ]),
            // CONSTELLATION: a star, a star; a line runs from one to the next; and they land one by one
            own(
                &[
                    n(-3.0, 0.9, C(3)).by(PING),
                    n(-2.0, 0.7, C(4)).by(PING),
                    n(-1.25, 0.18, C(0)),
                    n(-1.06, 0.18, C(1)).slur(),
                    n(-0.87, 0.18, C(2)).slur(),
                    n(-0.68, 0.18, C(3)).slur(),
                ],
                &[
                    &[n(0.0, 0.45, C(2)).by(PING)],
                    &[n(0.0, 0.45, C(4)).by(PING)],
                    &[n(0.0, 0.45, C(1)).by(PING)],
                    &[n(0.0, 1.5, C(3)).with(&[C(2), C(1)])],
                ],
            ),
            // SATELLITE: ping; ping; dit, dit, dit, dit; it has you, and takes you along, a notch tighter at every ping; and you run
            // after it on tiptoe, and stop dead, and run
            own(
                &[
                    n(-3.0, 0.4, C(3)).by(PING),
                    n(-2.5, 0.4, C(3)).by(PING),
                    n(-0.95, 0.1, C(0)).by(AIR).db(3.0),
                    n(-0.83, 0.1, C(1)).by(AIR).db(3.0),
                    n(-0.71, 0.1, C(2)).by(AIR).db(3.0),
                    n(-0.6, 0.09, C(3)).by(AIR).db(3.0),
                ],
                &[&[n(0.0, 0.16, C(0)).with(&[C(-1), C(1), C(2)]).by(SLAP)]],
            )
            .act(&[
                n(1.0, 0.1, C(1)).by(CLICK).db(2.0),
                n(1.13, 0.6, H(12)).by(PING).db(-3.0),
                n(1.4, 0.06, S(0)).by(PAT).db(-6.0),
                n(1.52, 0.06, S(1)).by(PAT).db(-6.0),
                n(1.64, 0.06, S(0)).by(PAT).db(-6.0),
                n(1.76, 0.06, S(1)).by(PAT).db(-6.0),
                n(2.0, 0.1, C(1)).by(CLICK).db(2.0),
                n(2.13, 0.6, H(13)).by(PING).db(-2.0),
                n(2.4, 0.06, S(0)).by(PAT).db(-6.0),
                n(2.52, 0.06, S(1)).by(PAT).db(-6.0),
                n(2.64, 0.06, S(0)).by(PAT).db(-6.0),
                n(2.76, 0.06, S(1)).by(PAT).db(-6.0),
                n(3.0, 0.1, C(1)).by(CLICK).db(2.0),
                n(3.13, 0.6, H(14)).by(PING).db(-1.0),
                n(3.4, 0.06, S(0)).by(PAT).db(-7.0),
                n(3.52, 0.06, S(1)).by(PAT).db(-8.0),
                n(3.64, 0.06, S(0)).by(PAT).db(-9.0),
            ])
            .alone(&[
                n(0.5, 0.3, H(12)).by(PING).db(-3.0),
                n(2.05, 0.3, C(-1)).by(SPLAT).db(-3.0),
                n(2.6, 0.4, C(3)).by(FAR_PING).db(-3.0),
                n(3.2, 0.4, C(3)).by(FAR_PING).db(-6.0),
            ])
            .off(&[
                n(0.0, 0.7, C(3)).with(&[C(0), C(1), C(2)]),
                n(0.75, 0.12, C(2)).by(SLAP),
                n(0.87, 0.12, C(1)).by(SLAP),
                n(1.0, 0.12, C(0)).by(SLAP),
                n(1.12, 0.12, C(-1)).by(SLAP),
                n(1.5, 0.2, C(3)).by(FAR_PING).db(-6.0),
                n(1.75, 0.2, C(1)).by(FAR_PING).db(-9.0),
            ]),
            // LAST DANCE: the riff goes up and down its octave; everybody dances; and one after the other is thrown
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(STAC),
                    n(-3.75, 0.2, C(3)).by(STAC),
                    n(-3.5, 0.2, C(0)).by(STAC),
                    n(-3.25, 0.2, C(3)).by(STAC),
                    n(-3.0, 0.2, C(1)).by(STAC),
                    n(-2.75, 0.2, C(4)).by(STAC),
                    n(-2.5, 0.2, C(1)).by(STAC),
                    n(-2.25, 0.2, C(4)).by(STAC),
                    n(-2.0, 0.2, C(0)).by(STAC),
                    n(-1.75, 0.2, C(3)).by(STAC),
                    n(-1.5, 0.95, C(2)).by(SHAKE),
                ],
                &[
                    &[n(0.0, 0.2, C(1)).with(&[C(0)]).by(STAC), n(0.25, 0.2, C(4)).by(STAC)],
                    &[n(0.0, 0.2, C(0)).with(&[C(-1)]).by(STAC), n(0.25, 0.2, C(3)).by(STAC)],
                    &[n(0.0, 0.2, C(2)).with(&[C(1)]).by(STAC), n(0.25, 0.2, C(4)).by(STAC)],
                    &[n(0.0, 0.2, C(0)).with(&[C(-1)]).by(STAC), n(0.25, 0.7, C(3)).by(SHAKE)],
                ],
            ),
        ],
    )
    .again(&[
        // the second time they do not like it: clack, click; a lick; and a tomato comes flying: SPLAT; and another; and another;
        // and another, lower each; and you shake yourself
        own(
            &[
                n(-4.0, 0.15, C(0)).by(SLAP),
                n(-3.5, 0.12, C(2)).by(CLICK).db(3.0),
                n(-3.2, 0.6, C(1)).by(COMES),
                n(-2.5, 0.2, C(0)).by(GLUGS),
                n(-2.0, 0.45, C(1)).by(WHISTLES_DOWN).db(-4.0),
                n(-1.5, 0.95, C(2)).by(WHISTLES_DOWN).db(-2.0),
            ],
            &[&[n(0.0, 0.35, L(0)).with(&[C(0), C(2)]).by(SPLAT)]],
        )
        .stays(&[
            n(1.0, 0.25, C(1)).by(SPLAT),
            n(1.5, 0.25, C(0)).by(SPLAT).db(-1.0),
            n(2.0, 0.25, C(-1)).by(SPLAT).db(-2.0),
            n(2.6, 0.35, C(2)).by(SHAKES).db(-3.0),
        ]),
        // the third time it is a burning glass: clack, click; a lick; ting; the dot of light gets smaller, and hotter, like a
        // kettle; and you catch: whoosh, once round like a rocket; and tsss
        own(
            &[
                n(-4.0, 0.15, C(0)).by(SLAP),
                n(-3.5, 0.12, C(2)).by(CLICK).db(3.0),
                n(-3.2, 0.9, C(2)).by(COMES),
                n(-2.0, 0.9, C(3)).by(PING),
                n(-1.0, 0.48, C(4)).by(COMES),
            ],
            &[&[
                n(0.0, 0.12, C(2)).with(&[C(3), C(4)]).by(SLAP),
                n(0.14, 0.75, C(1)).by(FILLS),
            ]],
        )
        .stays(&[n(0.95, 0.7, C(4)).by(WHISTLES_DOWN), n(1.75, 0.6, C(2)).by(PFF)]),
    ]),
    row(
        "BARI SAX",
        [
            // Wrecking ball: past your ear; past the other one; BONG, iron; and down on the table beside you: thud, everything
            // rattles; past; and tok, on the forehead
            own(
                &[
                    n(-3.5, 0.9, C(0)).by(CREAKS),
                    n(-2.0, 0.8, L(3)).by(PAST).db(3.0),
                    n(-1.0, 0.48, L(2)).by(PAST).db(4.0),
                ],
                &[&[
                    n(0.0, 0.16, C(0)).with(&[C(-1)]).by(SLAP),
                    n(0.17, 0.7, C(-1)).by(GROWL),
                ]],
            )
            .act(&[
                n(1.0, 0.15, L(1)).by(SLAP).hard(),
                n(1.16, 0.4, L(1)).by(FLUTTER).db(-4.0),
                n(2.0, 0.5, C(0)).by(PAST).db(-1.0),
                n(3.0, 0.1, C(3)).by(CLICK).db(4.0),
            ]),
            // GROWL: a peg, a chain; it barks, and barks; it breaks loose, snaps, and does not let go: and shakes you, and shakes you,
            // and shakes you; and if you burst: crunch, crunch, crunch
            own(
                &[
                    n(-3.5, 0.15, C(2)).by(SLAP),
                    n(-2.5, 0.25, C(0)).by(HAULS),
                    n(-2.0, 0.35, C(0)).by(HAULS),
                    n(-1.0, 0.45, C(1)).by(HAULS),
                ],
                &[&[n(0.0, 0.14, C(3)).by(SLAP), n(0.16, 0.3, C(1)).by(GROWL)]],
            )
            .act(&[
                n(0.5, 0.4, C(0)).by(SHAKES),
                n(1.0, 0.4, C(1)).by(SHAKES),
                n(1.5, 0.45, C(0)).by(SHAKES),
                n(3.0, 0.2, C(1)).by(HAULS),
                n(3.33, 0.3, C(1)).by(HAULS),
            ])
            .alone(&[
                n(0.5, 0.15, C(1)).by(CUT),
                n(0.75, 0.15, C(0)).by(CUT),
                n(2.05, 0.15, C(-1)).by(CUT).db(-2.0),
            ]),
            // SKANK: clank; it is wound up: krr, krr, krr, a step higher each; tick; and behind the beat: BAM; and nothing; and behind
            // the beat: BAM; and nothing; pop, a hat falls off
            own(
                &[
                    n(-3.5, 0.15, C(-1)).by(SLAP).hard(),
                    n(-3.0, 0.14, C(0)).by(SCRAPE),
                    n(-2.0, 0.14, C(1)).by(SCRAPE),
                    n(-1.0, 0.14, C(2)).by(SCRAPE),
                ],
                &[
                    &[n(0.0, 0.1, C(3)).by(CLICK)],
                    &[n(0.0, 0.3, L(0)).with(&[L(2), L(3)]).by(STAC)],
                    &[n(0.0, 0.3, L(0)).with(&[L(1), L(3)]).by(STAC)],
                ],
            )
            .stays(&[n(3.0, 0.2, C(1)).by(CORK).db(-2.0)])
            .band(&[(0.9, 1.45, -18.0), (1.95, 2.95, -12.0)]),
            // CABLE SNAP: something passes, far up; a crunch; a house groans, and leans; CLAP; a squeak; ping, the last strand; and the
            // whole house; and a flower pot; and iron rings, one on the other; a door creaks; slams; and the house groans, and gets up
            own(
                &[
                    n(-3.5, 0.4, L(3)).by(PAST).db(2.0),
                    n(-3.0, 0.3, C(0)).by(SPLAT).db(-3.0),
                    n(-2.5, 0.95, C(1)).by(GROANS_DOWN),
                    n(-1.5, 0.2, L(2)).by(CLAPS).hard(),
                    n(-1.0, 0.2, C(3)).by(STRAINS),
                    n(-0.65, 0.14, T(1)).by(STOP),
                ],
                &[&[n(0.0, 0.7, L(0)).with(&[L(2)]).by(GROWL)]],
            )
            .stays(&[
                n(0.5, 0.14, C(2)).with(&[C(1)]).by(STOP),
                n(1.0, 0.12, C(3)).by(SLAP),
                n(1.25, 0.12, C(2)).by(SLAP),
                n(1.5, 0.12, C(1)).by(SLAP),
                n(1.75, 0.12, C(0)).by(SLAP),
                n(2.0, 0.6, C(1)).by(CREAKS),
                n(3.0, 0.2, L(0)).by(SLAP).hard(),
                n(3.25, 0.7, C(0)).by(GROANS_UP),
            ]),
        ],
    )
    .again(&[
        // a privy on the crane: it creaks; past your ear; past the other one; bonk, hollow, and its door flies open: a rustle of
        // newspaper; boom, it stands on the table, and the door bangs; it creaks; and click, shut from within
        own(
            &[
                n(-3.5, 0.9, C(0)).by(CREAKS),
                n(-2.0, 0.8, C(0)).by(PAST).db(3.0),
                n(-1.0, 0.48, C(-1)).by(PAST).db(4.0),
            ],
            &[&[
                n(0.0, 0.15, C(1)).with(&[L(1)]).by(SLAP),
                n(0.17, 0.3, C(0)).by(SUBTONE),
            ]],
        )
        .act(&[
            n(0.55, 0.3, C(2)).by(BRUSH).db(-4.0),
            n(1.0, 0.2, L(1)).by(SLAP),
            n(1.22, 0.12, C(2)).by(SLAP).db(-2.0),
            n(1.8, 0.6, C(0)).by(CREAKS).db(-4.0),
            n(2.6, 0.1, C(3)).by(CLICK).db(4.0),
        ]),
        // a magnet comes by, and pulls; and pulls; CLONK; you ride along, and it hums; thud; plop, switched off; and its last nut: tok
        own(
            &[
                n(-3.5, 0.9, C(0)).by(CREAKS),
                n(-2.0, 0.8, C(-1)).by(PULLED).db(-3.0),
                n(-1.0, 0.48, C(0)).by(PULLED),
            ],
            &[&[
                n(0.0, 0.14, C(3)).with(&[C(0)]).by(STOP),
                n(0.16, 0.8, C(0)).by(SUBTONE),
            ]],
        )
        .act(&[
            n(1.0, 0.15, L(1)).by(SLAP),
            n(1.2, 0.7, C(0)).by(SUBTONE),
            n(2.0, 0.2, C(-1)).by(GULP),
            n(3.0, 0.1, T(1)).by(STOP),
        ]),
    ]),
    row(
        "BASS SAX",
        [
            // Pad bumpers: a plunger is drawn back, creaking, all the way; let go; tock; tock; and into the bumper: DING, and all its bells;
            // ding; ding
            own(
                BASS_SAX_WIND,
                &[&[
                    n(0.0, 0.15, C(-1)).with(&[L(0)]).by(SLAP),
                    n(0.16, 0.12, C(2)).by(PING),
                    n(0.28, 0.12, C(3)).by(PING),
                    n(0.4, 0.12, C(4)).by(PING),
                    n(0.52, 0.4, T(0)).by(PING),
                ]],
            )
            .act(&[n(1.0, 0.24, C(4)).by(PING), n(1.25, 0.6, C(4)).by(PING)]),
            // FLIPPERS: clack; clack; the lamps go on; up you go; ding, left; ding, right; and both; and once more; missed: clack,
            // clack, clack
            own(
                &[
                    n(-3.0, 0.15, C(0)).by(SLAP),
                    n(-2.5, 0.35, C(3)).by(COMES).db(-4.0),
                    n(-2.0, 0.15, C(1)).by(SLAP),
                    n(-1.5, 0.95, C(1)).by(RISES),
                ],
                &[
                    &[
                        n(0.0, 0.12, C(-1)).with(&[C(1)]).by(CLICK),
                        n(0.13, 0.45, C(1)).by(PING).pan(-0.6),
                    ],
                    &[
                        n(0.0, 0.12, C(0)).with(&[C(2)]).by(CLICK),
                        n(0.13, 0.45, C(3)).by(PING).pan(0.6),
                    ],
                    &[
                        n(0.0, 0.12, C(1)).with(&[C(3)]).by(CLICK),
                        n(0.13, 0.6, C(5)).with(&[C(3)]).by(PING),
                    ],
                ],
            )
            .stays(&[
                n(3.0, 0.12, C(0)).by(SLAP).pan(-0.6),
                n(3.15, 0.12, C(1)).by(SLAP).pan(0.6),
                n(3.4, 0.1, C(0)).by(CLICK).db(2.0),
                n(3.6, 0.1, C(0)).by(CLICK).db(1.0),
            ]),
            // MULTIBALL: the triangle comes off, clap; chalk, tok tok tok tok tok; nothing; and CRACK, all of them at once, and they
            // go off to every side: clunk, into a pocket; clunk; the white one totters; and totters; clunk
            own(
                &[
                    n(-3.5, 0.15, C(0)).by(SLAP).hard(),
                    n(-3.0, 0.1, C(2)).by(CLICK).db(3.0),
                    n(-2.75, 0.1, C(2)).by(CLICK).db(3.0),
                    n(-2.5, 0.1, C(2)).by(CLICK).db(3.0),
                    n(-2.25, 0.1, C(2)).by(CLICK).db(3.0),
                    n(-2.0, 0.1, C(2)).by(CLICK).db(3.0),
                    n(-1.5, 0.1, C(3)).by(CLICK).db(3.0),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(3)).with(&[C(0), C(1), C(2)]).by(SLAP),
                        n(0.5, 0.12, C(-1)).by(SLAP),
                    ],
                    &[n(0.0, 0.12, C(2)).by(SLAP).pan(-0.7), n(0.5, 0.12, C(-1)).by(SLAP)],
                    &[n(0.0, 0.12, C(1)).by(SLAP).pan(0.7), n(0.5, 0.12, C(-1)).by(SLAP)],
                    &[n(0.0, 0.12, C(3)).by(SLAP).pan(-0.4), n(0.5, 0.12, C(-2)).by(SLAP)],
                    &[n(0.0, 0.12, C(2)).by(SLAP).pan(0.4), n(0.5, 0.12, C(-2)).by(SLAP)],
                ],
            )
            .stays(&[n(3.0, 0.25, L(0)).by(SLAP).hard()])
            .band(&[(-1.9, -0.5, OUT), (2.0, 3.0, -20.0)]),
            // TILT: a shove at the table; and one more; it tips: everything rolls; and rattles down on you, all of it; it rolls on, and on;
            // clunk: TILT; and the light goes out
            own(
                &[
                    n(-4.0, 0.2, L(1)).by(SLAP),
                    n(-3.8, 0.35, L(1)).by(FLUTTER).db(-5.0),
                    n(-3.0, 0.2, L(0)).by(SLAP),
                    n(-2.8, 0.35, L(0)).by(FLUTTER).db(-3.0),
                    n(-2.0, 1.45, L(1)).by(RUMBLES),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(0)).with(&[L(0)]).by(SLAP),
                        n(0.16, 0.1, C(1)).by(GLUGS),
                        n(0.28, 0.1, C(0)).by(GLUGS),
                    ],
                    &[
                        n(0.0, 0.16, C(-1)).with(&[L(1)]).by(PAT),
                        n(0.18, 0.1, C(1)).by(GLUGS),
                        n(0.3, 0.1, C(0)).by(GLUGS),
                    ],
                    &[
                        n(0.0, 0.14, C(2)).with(&[L(0)]).by(STOP),
                        n(0.16, 0.1, C(1)).by(GLUGS),
                        n(0.28, 0.1, C(0)).by(GLUGS),
                    ],
                    &[
                        n(0.0, 0.14, T(1)).with(&[L(0)]).by(STOP),
                        n(0.16, 0.1, C(1)).by(GLUGS),
                        n(0.28, 0.1, C(0)).by(GLUGS),
                    ],
                ],
            )
            .stays(&[
                n(2.0, 0.8, L(0)).by(FLUTTER).db(-4.0),
                n(3.0, 0.3, L(0)).by(SLAP),
                n(3.5, 0.45, T(0)).by(PING).db(-6.0),
            ]),
        ],
    )
    .again(&[
        // two bumpers, and you between them: ding; ding; ding, ding ding ding ding, faster and faster; and out. With you gone they
        // run into each other
        own(
            BASS_SAX_WIND,
            &[&[n(0.0, 0.15, C(-1)).by(SLAP), n(0.32, 0.3, C(5)).by(PING).pan(-0.7)]],
        )
        .act(&[
            n(0.68, 0.25, C(4)).by(PING).pan(0.7),
            n(0.98, 0.2, C(5)).by(PING).pan(-0.7),
            n(1.22, 0.18, C(4)).by(PING).pan(0.7),
            n(1.42, 0.14, C(5)).by(PING).pan(-0.7),
            n(1.58, 0.13, C(4)).by(PING).pan(0.7),
            n(1.72, 0.3, C(5)).by(PING).pan(-0.7),
        ])
        .alone(&[
            n(0.6, 0.14, C(0)).by(SLAP).hard(),
            n(0.85, 0.14, C(1)).by(SLAP).hard(),
            n(2.05, 0.14, C(-1)).by(SLAP).hard(),
        ]),
        // THUD: a ball far too big; it is pulled back: creak; and creak; bonk, a nose against it; it rumbles nearer; and SQUASH, flat; round
        // and round you go with it, squeak, squeak, like gum on a shoe; clack; slower; and slower; plop, you come off; a coin; and pop:
        // you are round again
        own(
            &[
                n(-4.0, 0.3, L(0)).by(SLAP).hard(),
                n(-3.5, 0.42, C(0)).by(CREAKS),
                n(-3.0, 0.42, C(1)).by(CREAKS),
                n(-2.5, 0.15, C(-1)).by(SLAP).hard(),
                n(-2.3, 1.75, L(0)).by(RUMBLES),
            ],
            &[&[n(0.0, 0.35, L(0)).with(&[L(1)]).by(GROANS_DOWN)]],
        )
        .act(&[
            n(0.5, 0.18, C(2)).by(RUBBER),
            n(0.74, 0.18, C(2)).by(RUBBER).db(-1.0),
            n(1.0, 0.12, C(3)).by(SLAP).hard(),
            n(1.3, 0.22, C(1)).by(RUBBER).db(-1.0),
            n(1.7, 0.28, C(1)).by(RUBBER).db(-2.0),
            n(2.1, 0.16, C(0)).by(CORK),
            n(2.35, 0.45, C(3)).by(COIN_SPINS),
            n(2.88, 0.16, C(4)).by(CORK),
        ])
        .alone(&[n(2.35, 0.6, C(3)).by(COIN_SPINS)]),
    ]),
    row(
        "SOPRILLO SAX",
        [
            // Live wire: it goes round and round you, closer; all the lamps; and the fuse: tink; and it is dark. With you gone one bulb
            // burns out: plink
            own(SOPRILLO_SAX_WIND, &[&[n(0.0, 0.9, C(0)).by(TRILL)]])
                .act(&[n(1.25, 0.12, C(3)).by(STOP), n(2.0, 0.8, C(-1)).by(SAGS).db(-3.0)])
                .alone(&[n(0.6, 0.2, T(2)).by(PING), n(0.85, 0.1, T(0)).by(STOP).db(-4.0)]),
            // YOUR OWN SIZE: a tin box, heavy; whoosh, you are in it; CLACK, the door; it fills up; one slow slosh; and it spins: BONK,
            // BONK, BONK, BONK, it hops; and runs down; ding, the door, and a slap of water; plop, how small you are; and off
            own(
                &[
                    n(-3.5, 0.2, L(0)).by(SLAP).hard(),
                    n(-3.0, 0.35, C(1)).by(GASP),
                    n(-2.0, 0.12, C(0)).by(SLAP).hard(),
                    n(-1.87, 0.85, C(-1)).by(FILLS),
                    n(-1.0, 0.48, C(0)).by(SLOSH).db(3.0),
                ],
                &[
                    &[n(0.0, 0.12, L(0)).with(&[C(1)]).by(SLAP), n(0.13, 0.36, C(3)).by(SPINS)],
                    &[n(0.0, 0.12, L(0)).with(&[C(1)]).by(SLAP), n(0.13, 0.36, C(3)).by(SPINS)],
                    &[n(0.0, 0.12, L(0)).with(&[C(1)]).by(SLAP), n(0.13, 0.36, C(3)).by(SPINS)],
                    &[
                        n(0.0, 0.12, L(0)).with(&[C(1)]).by(SLAP),
                        n(0.13, 0.36, C(2)).by(RUNS_DOWN),
                    ],
                ],
            )
            .act(&[
                n(2.0, 0.2, T(2)).by(PING),
                n(2.2, 0.2, C(-1)).by(SPLAT),
                n(2.55, 0.15, T(0)).by(PEEP),
                n(3.0, 0.4, C(1)).by(BOING).db(-3.0),
            ])
            .alone(&[
                n(2.05, 0.2, T(2)).by(PING),
                n(2.25, 0.2, C(-1)).by(SPLAT),
                n(2.7, 0.7, C(3)).by(SOUR).db(-4.0),
                n(3.5, 0.1, T(0)).by(STOP),
            ]),
            // SMALL WORLD: a globe is shaken, and shaken; everything in it rattles
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(FLUTTER),
                    n(-3.25, 0.2, C(2)).by(FLUTTER),
                    n(-3.0, 0.2, C(0)).by(FLUTTER),
                    n(-2.75, 0.2, C(2)).by(FLUTTER),
                    n(-2.5, 0.2, C(0)).by(FLUTTER),
                    n(-2.25, 0.2, C(2)).by(FLUTTER),
                    n(-1.0, 0.45, C(3)).by(FALLS),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(3)).by(STOP),
                        n(0.16, 0.14, C(1)).by(STOP),
                        n(0.32, 0.14, C(2)).by(STOP),
                    ],
                    &[
                        n(0.0, 0.14, C(1)).by(STOP),
                        n(0.16, 0.14, C(2)).by(STOP),
                        n(0.32, 0.14, C(0)).by(STOP),
                    ],
                    &[
                        n(0.0, 0.14, C(2)).by(STOP),
                        n(0.16, 0.14, C(0)).by(STOP),
                        n(0.32, 0.14, C(1)).by(STOP),
                    ],
                    &[
                        n(0.0, 0.14, C(0)).by(STOP),
                        n(0.16, 0.14, C(1)).by(STOP),
                        n(0.32, 0.5, C(-1)).by(SAGS),
                    ],
                ],
            )
            .stays(&[n(2.5, 1.2, C(4)).by(FALLS).db(-6.0)]),
            // 33 CENTIMETRES: a ruler is bent over the edge, further, further; and let go: brrrr; a paper aeroplane comes round, thin, and
            // lower; tock, on glass; and it quivers
            own(
                &[
                    n(-4.0, 0.4, C(0)).by(CREAKS),
                    n(-3.5, 0.9, C(1)).by(CREAKS),
                    n(-2.5, 0.45, C(2)).by(CREAKS),
                    n(-2.0, 1.45, C(3)).by(CREAKS),
                ],
                &[&[n(0.0, 1.2, C(2)).by(RULER)]],
            )
            .act(&[
                n(0.6, 1.35, C(4)).by(WHISTLES_DOWN).db(-7.0),
                n(2.0, 0.1, T(1)).by(STOP),
                n(2.13, 0.5, C(3)).by(TRILL).db(-6.0),
            ]),
        ],
    )
    .again(&[
        // ... and your hair stands on end: zap; it crackles; the fuse, tink; and your hair comes down, a long, long way
        own(
            SOPRILLO_SAX_WIND,
            &[&[n(0.0, 0.1, C(4)).with(&[C(2)]).by(CUT), n(0.12, 0.34, C(3)).by(PURRS)]],
        )
        .act(&[
            n(0.55, 0.7, C(2)).by(SWARMS).db(-7.0),
            n(1.3, 0.12, C(3)).by(STOP),
            n(1.6, 1.3, C(3)).by(FALLS).db(-2.0),
        ])
        .alone(&[n(0.6, 0.2, T(2)).by(PING), n(0.85, 0.1, T(0)).by(STOP).db(-4.0)]),
        // ... and you are a magnet: clink, clink; BONG, a copper pan; flop, the egg that was in it; the fuse; and it all clatters down
        own(
            SOPRILLO_SAX_WIND,
            &[&[n(0.0, 0.1, T(1)).with(&[C(2)]).by(PING), n(0.14, 0.12, T(2)).by(PING)]],
        )
        .act(&[
            n(0.5, 0.3, L(1)).with(&[C(-1)]).by(PING).db(2.0),
            n(0.85, 0.2, C(0)).by(SPLAT).db(-2.0),
            n(1.3, 0.1, T(2)).by(STOP),
            n(1.47, 0.1, T(0)).by(STOP).db(-2.0),
            n(1.66, 0.1, T(1)).by(STOP).db(-4.0),
            n(2.0, 0.4, T(0)).by(PING).db(-6.0),
        ])
        .alone(&[
            n(0.5, 0.3, L(1)).with(&[C(-1)]).by(PING).db(2.0),
            n(2.05, 0.1, T(2)).by(STOP),
            n(2.22, 0.1, T(0)).by(STOP).db(-2.0),
            n(2.41, 0.1, T(1)).by(STOP).db(-4.0),
        ]),
    ]),
    row(
        "SUB-CONTRABASS SAX",
        [
            // 26 Hertz: click; one long breath in, and you with it; it stops short; slap. And it hangs you over a line like a carpet:
            // whoosh, thud; whoosh, thud; whoosh, THUD, and the crumbs fly; and you shine: ting, ting, ting
            own(
                &[
                    n(-3.5, 0.1, T(0)).by(CLICK).db(2.0),
                    n(-3.0, 2.45, C(-1)).by(BREATHES_IN).db(5.0),
                    n(-0.6, 0.09, T(1)).by(CLICK).db(2.0),
                ],
                &[&[n(0.0, 0.3, L(0)).by(SLAP)]],
            )
            .act(&[
                n(0.72, 0.25, L(2)).by(FILLS).db(-5.0),
                n(1.0, 0.2, L(0)).by(SLAP),
                n(1.1, 0.1, T(0)).by(CLICK),
                n(1.72, 0.25, L(2)).by(FILLS).db(-5.0),
                n(2.0, 0.2, L(0)).by(SLAP),
                n(2.1, 0.1, T(1)).by(CLICK),
                n(2.72, 0.25, L(2)).by(FILLS).db(-4.0),
                n(2.99, 0.14, L(0)).with(&[L(1)]).by(SLAP).db(2.0),
                n(3.15, 0.08, T(2)).by(STOP),
                n(3.32, 0.08, T(4)).by(STOP),
                n(3.5, 0.08, T(6)).by(STOP),
            ])
            .alone(&[
                n(0.55, 0.1, T(0)).by(STOP),
                n(0.8, 0.1, T(1)).by(STOP),
                n(2.05, 0.8, L(0)).by(COUGHS),
            ])
            .off(&[
                n(0.0, 0.7, L(0)).with(&[L(2)]).by(COUGHS),
                n(0.72, 0.1, T(1)).by(CLICK),
                n(0.85, 0.1, T(0)).by(CLICK),
                n(0.98, 0.1, T(2)).by(CLICK),
            ]),
            // 13 METRES: a tape measure: clack; zip; zip; it droops; and once more, with a run; click; it shoots out, and hums; and runs
            // all the way home, faster and faster: thud; a squeeze; a tighter one; pop, a cork; it falls: pff
            own(
                &[
                    n(-4.0, 0.15, C(3)).by(SLAP),
                    n(-3.5, 0.4, C(1)).by(RISES),
                    n(-3.0, 0.4, C(2)).by(RISES),
                    n(-2.4, 0.7, C(2)).by(SAGS),
                    n(-1.5, 0.3, C(1)).by(RISES),
                    n(-1.0, 0.3, C(3)).by(RISES),
                    n(-0.65, 0.1, T(1)).by(CLICK).db(3.0),
                ],
                &[&[n(0.0, 0.9, L(0)).by(HUMS_OFF)]],
            )
            .stays(&[
                n(1.0, 0.12, S(7)).by(SLAP).db(-3.0),
                n(1.2, 0.12, S(6)).by(SLAP).db(-3.0),
                n(1.38, 0.12, S(5)).by(SLAP).db(-2.0),
                n(1.54, 0.12, S(4)).by(SLAP).db(-2.0),
                n(1.68, 0.12, S(3)).by(SLAP).db(-1.0),
                n(1.8, 0.12, S(2)).by(SLAP).db(-1.0),
                n(2.0, 0.2, L(0)).with(&[L(2)]).by(SLAP).hard(),
                n(2.25, 0.3, C(0)).by(SQUEEZED),
                n(2.6, 0.3, C(2)).by(SQUEEZED),
                n(3.0, 0.2, C(1)).by(CORK).db(1.0),
                n(3.2, 0.5, C(3)).by(WHISTLES_DOWN),
                n(3.72, 0.15, L(0)).by(PAT),
            ]),
            // WORLD RECORD: it is stood up, a sash, a rosette; it creaks, and creaks; and timber; ting: the rosette is yours; and you
            // hop, very proud
            own(
                &[
                    n(-4.0, 0.25, C(1)).by(STAC),
                    n(-3.5, 0.25, C(2)).by(STAC),
                    n(-3.0, 0.25, C(3)).by(STAC),
                    n(-2.5, 0.45, C(3)).by(CREAKS),
                    n(-2.0, 0.45, C(3)).by(CREAKS),
                    n(-1.5, 0.95, C(3)),
                ],
                &[&[
                    n(0.0, 0.4, C(0)).with(&[C(3)]).by(SLAP),
                    n(0.5, 1.6, L(0)).with(&[C(1)]).by(GROWL),
                ]],
            )
            .act(&[
                n(2.6, 0.1, T(2)).by(STOP),
                n(3.0, 0.16, C(2)).by(STAC),
                n(3.18, 0.2, C(3)).by(STAC),
            ]),
            // 164 YEARS: a plan falls open; clonk; clonk; clonk; clonk, iron on iron, and under it all the keys, faster and faster; the
            // biggest thing there is; click; and pff: only air; a spider moves out; and back in; it breathes in; and THEN, a bar late
            own(
                &[
                    n(-3.5, 0.4, C(2)).by(AIR).db(4.0),
                    n(-3.0, 0.2, C(3)).by(SLAP).hard(),
                    n(-2.6, 0.09, S(7)).by(CLICK),
                    n(-2.3, 0.09, S(6)).by(CLICK),
                    n(-2.0, 0.2, C(2)).by(SLAP).hard(),
                    n(-1.75, 0.09, S(5)).by(CLICK),
                    n(-1.5, 0.2, C(1)).by(SLAP).hard(),
                    n(-1.3, 0.08, S(4)).by(CLICK),
                    n(-1.15, 0.08, S(3)).by(CLICK),
                    n(-1.0, 0.2, C(0)).by(SLAP).hard(),
                    n(-0.86, 0.07, S(2)).by(CLICK),
                    n(-0.77, 0.07, S(1)).by(CLICK),
                    n(-0.68, 0.07, S(0)).by(CLICK),
                ],
                &[&[n(0.0, 0.5, C(-1)).by(PFF)]],
            )
            .act(&[
                n(1.2, 0.08, T(0)).by(CLICK).db(1.0),
                n(1.36, 0.08, T(1)).by(CLICK).db(1.0),
                n(1.52, 0.08, T(2)).by(CLICK).db(1.0),
                n(1.68, 0.08, T(3)).by(CLICK).db(1.0),
                n(1.84, 0.08, T(4)).by(CLICK).db(1.0),
                n(3.1, 0.08, T(3)).by(CLICK).db(1.0),
                n(3.25, 0.7, L(0)).by(BREATHES_IN).db(2.0),
            ])
            .off(&[n(0.0, 3.0, L(0)).with(&[L(1), L(3)]).by(GROWL)])
            .band(&[(-0.55, -0.05, OUT), (0.5, 1.15, -14.0)])
            .under(-6.0),
        ],
    )
    .again(&[
        // the second time you are a cocktail: a squirt of something sour; ting, a slice of it on the rim; plop, a straw; fwip, a
        // small umbrella; slurp; slurp; and one that rattles at the bottom of the glass
        own(
            &[
                n(-3.5, 0.1, T(0)).by(CLICK).db(2.0),
                n(-3.0, 2.45, C(-1)).by(BREATHES_IN).db(5.0),
                n(-0.6, 0.09, T(1)).by(CLICK).db(2.0),
            ],
            &[&[n(0.0, 0.3, L(1)).with(&[C(4)]).by(SLAP), n(0.31, 0.3, C(1)).by(SOUR)]],
        )
        .act(&[
            n(0.8, 0.1, T(2)).by(STOP),
            n(1.0, 0.15, C(0)).by(GLUGS),
            n(1.5, 0.16, C(1)).by(RUBBER),
            n(2.0, 0.4, C(0)).by(FILLS).db(-1.0),
            n(2.5, 0.4, C(1)).by(FILLS).db(-1.0),
            n(3.0, 0.6, L(1)).by(RUMBLES_UP),
        ])
        .alone(&[
            n(0.55, 0.1, T(0)).by(STOP),
            n(0.8, 0.1, T(1)).by(STOP),
            n(2.05, 0.8, L(0)).by(COUGHS),
        ])
        .off(&[
            n(0.0, 0.7, L(0)).with(&[L(2)]).by(COUGHS),
            n(0.72, 0.1, T(1)).by(CLICK),
            n(0.85, 0.1, T(0)).by(CLICK),
            n(0.98, 0.1, T(2)).by(CLICK),
        ]),
        // the third time it blows the other way: a push of air; and a pump, higher; higher; higher; higher; higher; a squeak, the
        // knot; and bang
        own(
            &[
                n(-3.5, 0.1, T(0)).by(CLICK).db(2.0),
                n(-3.0, 2.45, C(-1)).by(BREATHES_IN).db(5.0),
                n(-0.6, 0.09, T(1)).by(CLICK).db(2.0),
            ],
            &[&[n(0.0, 0.15, L(1)).with(&[L(0)]).by(SLAP), n(0.16, 0.4, L(1)).by(FILLS)]],
        )
        .act(&[
            n(1.0, 0.36, L(0)).by(FILLS),
            n(1.5, 0.36, L(1)).by(FILLS),
            n(2.0, 0.36, L(2)).by(FILLS),
            n(2.5, 0.36, L(3)).by(FILLS),
            n(2.99, 0.13, L(4)).by(FILLS),
            n(3.2, 0.2, C(3)).by(RUBBER),
        ])
        .alone(&[
            n(0.55, 0.1, T(0)).by(STOP),
            n(0.8, 0.1, T(1)).by(STOP),
            n(2.05, 0.8, L(0)).by(COUGHS),
        ])
        .off(&[
            n(0.0, 0.12, C(2)).with(&[L(0), C(0)]).by(SLAP).db(2.0),
            n(0.15, 0.5, L(0)).by(COUGHS),
            n(0.72, 0.1, T(1)).by(CLICK),
            n(0.85, 0.1, T(0)).by(CLICK),
        ]),
    ]),
];
