//! The woodwinds and the bagpipes.

use bf_sound::voice::engine2::play::{Register, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

/// A flute blown so hard that it whistles: something shoots through.
const JET: &[Way] = &[Way::Tech(Technique::JetWhistle)];
/// A charmer's note, bent up and back.
const CHARMS: &[Way] = &[Way::Wobble(90.0, 3.0)];
/// Two notes shaken quickly, softly.
const TRILL: &[Way] = &[Way::Wobble(110.0, 9.0)];
/// A long, wide slide up that never quite arrives.
const RHAPSODY: &[Way] = &[Way::Slide(900.0), Way::Hairpin(0.5, 1.0)];
const GLIDES: &[Way] = &[Way::Scoop(-350.0)];
/// A squeak of tin.
const SQUEAK: &[Way] = &[Way::Slide(260.0)];
/// A sonar: struck, and long in the water.
const PING: &[Way] = &[Way::Hairpin(1.0, 0.05)];
/// The pipes' drones, and the drones let go.
const DRONES: &[Way] = &[Way::Reg(Register::Bass)];
const DEFLATES: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(1.0, 0.15)];
const SAGGING: &[Way] = &[Way::Reg(Register::Bass), Way::Slide(-200.0), Way::Hairpin(1.0, 0.2)];
/// What is sneezed out.
const TCHOO: &[Way] = &[Way::Tech(Technique::Flutter), Way::Fall(-700.0)];
/// Held on and on, shaking a little more all the time.
const ENDLESS: &[Way] = &[Way::Vibrato(35.0)];
/// Water: it pours, and rises; a column of it that sinks; a whirl of it; a gurgle down; one up; what runs off; a splash.
const POURS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(700.0)];
const COLUMN: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(1.0, 0.15)];
const WHIRLS: &[Way] = &[Way::Wobble(180.0, 4.0), Way::Slide(-700.0)];
const GLUG: &[Way] = &[Way::Slide(-400.0), Way::Staccato];
const SLURP: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(1000.0),
    Way::Hairpin(0.4, 1.0),
];
const DRAINS: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-900.0),
    Way::Hairpin(1.0, 0.3),
];
const STANDS: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(700.0), Way::Hairpin(0.4, 1.0)];
const SPLASHES: &[Way] = &[Way::Tech(Technique::AirTone), Way::Fall(-900.0)];
/// A rusty nut; something long pulled out of a pipe; the double reed alone: a duck.
const RUST: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(250.0)];
const PULLED: &[Way] = &[Way::Slide(-700.0)];
const QUACK: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-350.0), Way::Staccato];
/// A tug: its engine, a stroke; a rope that comes out, and trembles; yanked home on it; iron on iron.
const TUFF: &[Way] = &[Way::Tongue(Technique::Breath), Way::Staccato];
const TWANGS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(200.0), Way::Hairpin(1.0, 0.3)];
const TREMBLES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.6, 0.2)];
const YANKED: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(1.0, 0.5)];
const IRON: &[Way] = &[Way::Tech(Technique::Growl), Way::Stop];
/// A toy aeroplane made of a spoon: round the table, up, and down.
const PROPELLER: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(-300.0)];
const CLIMBS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(900.0), Way::Hairpin(0.4, 1.0)];
const DIVES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(-1200.0)];
/// A rubber hammer on a head; whirled over it; a pin's prick; a cloth.
const RUBBER: &[Way] = &[Way::Slide(700.0), Way::Hairpin(1.0, 0.5)];
const WHIRLS_UP: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Wobble(200.0, 3.0),
    Way::Hairpin(0.3, 1.0),
];
const YELPS: &[Way] = &[Way::Slide(1200.0), Way::Hairpin(1.0, 0.3)];
const FLAP: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Stop];
/// It is not dry; a fly goes round it; a long breath in; and the scream.
const WOBBLES_DOWN: &[Way] = &[Way::Wobble(60.0, 6.0), Way::Slide(-150.0)];
const FLY: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Wobble(80.0, 2.0),
    Way::Hairpin(0.6, 0.2),
];
const BREATH_IN: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(500.0), Way::Hairpin(0.1, 1.0)];
const SCREAMS: &[Way] = &[Way::Wobble(45.0, 21.0)];

pub(super) const ROWS: [Row; 10] = [
    row(
        "FLUTE",
        [
            // Crystal cobra: the lid pops; it sways out to its own tune, hisses, and bites; it was only glass
            own(
                &[
                    n(-3.5, 0.15, C(-1)).by(SLAP),
                    n(-3.0, 0.5, S(0)).by(CHARMS),
                    n(-2.5, 0.5, S(1)).by(CHARMS).slur(),
                    n(-2.0, 0.5, S(2)).by(CHARMS).slur(),
                    n(-1.5, 0.45, S(1)).by(CHARMS).slur(),
                    n(-1.0, 0.45, C(2)).by(AIR).db(2.0),
                ],
                &[&[n(0.0, 0.12, C(3)).by(FLUTTER), n(0.13, 0.5, C(1)).by(SPLAT)]],
            )
            .act(&[
                n(0.75, 0.12, C(4)).by(STOP).pan(-0.5),
                n(1.25, 0.12, C(5)).by(STOP).pan(0.5).db(-2.0),
                n(1.5, 0.12, C(3)).by(STOP).pan(0.1).db(-3.0),
                n(2.25, 0.12, C(4)).by(STOP).pan(-0.2).db(-5.0),
            ]),
            // FLUTTER TONGUE: it looks out, gulps, phut: a dart; and then it bites as well
            own(
                &[
                    n(-3.5, 0.6, C(0)).by(COMES),
                    n(-2.0, 0.5, C(1)).by(SAGS),
                    n(-1.0, 0.3, C(0)).by(AIR).db(3.0),
                ],
                &[
                    &[n(0.0, 0.2, C(2)).by(STOP), n(0.25, 0.3, C(2)).by(FLUTTER)],
                    &[n(0.0, 0.8, C(3)).by(FLUTTER)],
                ],
            ),
            // SNAKE DANCE: snap, snap, a bow; two bites, and both of them trill
            own(
                &[
                    n(-4.0, 0.45, S(0)).by(CHARMS),
                    n(-3.5, 0.45, S(1)).by(CHARMS),
                    n(-3.0, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.5, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.0, 1.4, S(2)).by(SAGS),
                ],
                &[
                    &[n(0.0, 0.12, C(0)).by(STOP), n(0.13, 0.3, C(1))],
                    &[n(0.0, 0.12, C(1)).by(STOP), n(0.13, 0.3, C(2))],
                ],
            )
            .stays(&[n(1.5, 1.5, C(2)).with(&[C(1)]).by(TRILL)]),
            // PICCOLO: a tiny king; a giant one rises under the page, dives, and sews through them
            own(
                &[
                    n(-4.0, 0.2, C(4)).by(STAC),
                    n(-2.5, 0.5, L(0)).by(FLUTTER),
                    n(-2.0, 0.5, L(1)).by(FLUTTER),
                    n(-1.5, 0.95, L(2)).by(&[Way::Tech(Technique::Flutter), Way::Slide(400.0)]),
                ],
                &[
                    &[n(0.0, 0.45, C(2)).by(JET)],
                    &[n(0.0, 0.2, C(1)).by(STAC), n(0.22, 0.25, C(4)).by(STAC)],
                    &[n(0.0, 0.2, C(0)).by(STAC), n(0.22, 0.25, C(3)).by(STAC)],
                    &[n(0.0, 0.2, C(2)).by(STAC), n(0.22, 0.6, C(5)).by(STAC)],
                ],
            ),
        ],
    ),
    row(
        "PICCOLO",
        [
            // Here comes the plane: a spoon hums round; no, no; boink, off the dummy; it climbs, and dives; splat;
            // clink, clink, clink; and somebody small hops for joy
            own(
                &[
                    n(-4.0, 0.9, C(1)).by(PROPELLER),
                    n(-3.0, 0.2, C(1)).by(STAC),
                    n(-2.75, 0.2, C(0)).by(STAC),
                    n(-2.5, 0.4, C(-1)).by(BOING),
                    n(-2.0, 0.95, C(0)).by(CLIMBS),
                    n(-1.0, 0.45, T(0)).by(DIVES),
                ],
                &[&[
                    n(0.0, 0.2, L(0)).by(SPLAT),
                    n(0.33, 0.12, C(4)).by(STOP),
                    n(0.55, 0.12, C(3)).by(STOP),
                    n(0.8, 0.12, C(4)).by(STOP),
                ]],
            )
            .stays(&[
                n(1.0, 0.15, C(0)).by(FLAP),
                n(1.5, 0.2, C(0)).by(STAC),
                n(2.0, 0.2, C(3)).by(STAC),
                n(2.5, 0.3, T(0)).by(STAC),
            ]),
            // SHAPE NOTES: a box slides over the table; squeak, squeak: a rubber hammer on its own head; it whirls; and
            // squeak, tok: it is not in; it is not in; it is in; and out it comes again: pop
            own(
                &[
                    n(-4.0, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.83, 0.12, C(1)).by(CLICK).db(3.0),
                    n(-3.67, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.0, 0.25, C(0)).by(RUBBER),
                    n(-2.5, 0.25, C(0)).by(RUBBER),
                    n(-2.0, 1.1, C(0)).by(WHIRLS_UP),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(0)).by(RUBBER),
                        n(0.15, 0.12, C(-1)).by(STOP),
                        n(0.4, 0.4, C(1)).by(RISES),
                    ],
                    &[
                        n(0.0, 0.14, C(1)).by(RUBBER),
                        n(0.15, 0.12, C(-1)).by(STOP),
                        n(0.4, 0.4, C(2)).by(RISES),
                    ],
                    &[n(0.0, 0.14, C(3)).by(RUBBER), n(0.15, 0.4, L(0)).by(STOP)],
                ],
            )
            .stays(&[n(3.0, 0.35, C(1)).by(SQUEAK), n(3.4, 0.15, C(3)).by(STOP)]),
            // QUICK CHANGE: a cloth; puff, puff, puff; it is folded, a corner, a corner, a corner; and pinned: ow!; it
            // sits down; it is not dry; and a fly goes round
            own(
                &[
                    n(-4.0, 0.2, C(-1)).by(FLAP),
                    n(-3.0, 0.3, C(0)).by(AIR).db(-4.0),
                    n(-2.5, 0.3, C(0)).by(AIR).db(-1.0),
                    n(-2.0, 0.3, C(0)).by(AIR).db(2.0),
                    n(-1.5, 0.15, S(0)).by(FLAP),
                    n(-1.0, 0.15, S(1)).by(FLAP),
                    n(-0.7, 0.15, S(2)).by(FLAP),
                ],
                &[&[n(0.0, 0.1, T(0)).by(STOP), n(0.12, 0.35, C(0)).by(YELPS)]],
            )
            .act(&[
                n(1.5, 0.2, C(-1)).by(FLAP),
                n(2.0, 0.95, L(0)).by(WOBBLES_DOWN),
                n(3.0, 0.9, T(1)).by(FLY).db(-5.0),
            ]),
            // GLASS SHATTER: a glass for each of you, clink, clink, clink; plip, the dummy falls out, and everything
            // stops; a long breath in; and the scream; a glass for every blow; plop, it is back in; and a lullaby
            own(
                &[
                    n(-4.0, 0.45, C(2)).by(PING),
                    n(-3.5, 0.45, C(3)).by(PING),
                    n(-3.0, 0.8, C(4)).by(PING),
                    n(-2.0, 0.14, C(1)).by(STOP),
                    n(-1.8, 0.1, C(1)).by(STOP).db(-3.0),
                    n(-1.67, 0.1, C(1)).by(STOP).db(-6.0),
                    n(-1.5, 0.98, C(0)).by(BREATH_IN).db(3.0),
                ],
                &[
                    &[n(0.0, 0.45, T(0)).with(&[T(1)]).by(SCREAMS)],
                    &[n(0.0, 0.45, T(0)).with(&[T(2)]).by(SCREAMS)],
                    &[n(0.0, 0.45, T(0)).with(&[T(1)]).by(SCREAMS)],
                    &[n(0.0, 0.9, T(0)).with(&[T(1), T(2)]).by(SCREAMS)],
                ],
            )
            .stays(&[
                n(2.25, 0.2, C(-1)).by(GLUG),
                n(2.6, 0.2, C(1)).by(STAC),
                n(2.85, 0.2, C(2)).by(STAC),
                n(3.1, 0.35, C(3)).by(STAC),
                n(3.6, 0.12, T(0)).by(STOP).db(-3.0),
            ])
            .band(&[(-2.0, -0.5, OUT)]),
        ],
    ),
    row(
        "CLARINET",
        [
            // Twelfth jump: a cat on soft paws from step to step; the claws; and it licks its paw
            own(
                &[
                    n(-3.0, 0.17, C(0)).by(SOFT).db(-2.0),
                    n(-2.83, 0.2, C(2)).by(STAC).db(-2.0),
                    n(-2.0, 0.17, C(1)).by(SOFT).db(-1.0),
                    n(-1.83, 0.2, C(3)).by(STAC).db(-1.0),
                    n(-1.0, 0.17, C(2)).by(SOFT),
                    n(-0.83, 0.2, C(4)).by(STAC),
                ],
                &[&[
                    n(0.0, 0.13, C(4)).by(STOP),
                    n(0.14, 0.13, C(3)).by(STOP),
                    n(0.28, 0.6, C(2)).by(GROWL),
                ]],
            )
            .stays(&[
                n(1.5, 0.4, C(0)).by(&[Way::Tongue(Technique::SoftTongue), Way::Slide(200.0)]),
                n(2.25, 0.4, C(0)).by(&[Way::Tongue(Technique::SoftTongue), Way::Slide(200.0)]),
                n(3.0, 0.4, C(0))
                    .by(&[Way::Tongue(Technique::SoftTongue), Way::Slide(200.0)])
                    .db(-3.0),
            ]),
            // SQUEAK: a tin mouse is wound up; it whirrs off; one tiny squeak; and everybody's ears are full of wool
            own(
                &[
                    n(-4.0, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.5, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.0, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-2.5, 0.22, C(3)).by(FLUTTER).db(-3.0),
                    n(-2.25, 0.22, C(2)).by(FLUTTER).db(-3.0),
                    n(-2.0, 0.22, C(3)).by(FLUTTER).db(-3.0),
                    n(-1.75, 0.22, C(2)).by(FLUTTER).db(-2.0),
                    n(-1.5, 0.95, C(3)).by(FLUTTER).db(-2.0),
                ],
                &[&[n(0.0, 0.3, T(1)).by(SQUEAK).soft()]],
            )
            .under(-6.0)
            .band(&[(0.1, 3.0, -14.0), (3.0, 3.9, -7.0)]),
            // CLARION: a paw, softer each time; ever so soft a pat; and the swat
            own(
                &[
                    n(-3.0, 0.4, C(0)).by(SOFT),
                    n(-2.0, 0.4, C(0)).by(SOFT).db(-3.0),
                    n(-1.0, 0.4, C(0)).by(SOFT).db(-6.0),
                ],
                &[
                    &[n(0.0, 0.25, C(0)).by(SOFT).soft()],
                    &[n(0.0, 1.0, C(3)).with(&[C(0)]).by(GROWL)],
                ],
            )
            .under(-5.0),
            // RHAPSODY: a ball of yarn runs all the way up; and jumps from one to the next, gliding
            own(
                &[
                    n(-4.0, 0.45, L(0)).by(TRILL),
                    n(-3.5, 1.5, L(0)).by(RHAPSODY),
                    n(-2.0, 1.45, C(0)).by(RHAPSODY).slur(),
                ],
                &[
                    &[n(0.0, 0.45, C(3)).by(GLIDES)],
                    &[n(0.0, 0.45, C(2)).by(GLIDES)],
                    &[n(0.0, 0.45, C(1)).by(GLIDES)],
                    &[n(0.0, 0.45, C(4)).by(GLIDES)],
                    &[n(0.0, 0.9, C(0)).by(GLIDES)],
                ],
            ),
        ],
    ),
    row(
        "BASS CLARINET",
        [
            // Endpin anchor: down it goes; swung round, and let go; its chain pulls tight, louder a beat; and goes off
            own(
                &[
                    n(-4.0, 0.3, C(-1)).by(SLAP),
                    n(-3.0, 0.7, C(0)).by(ROARS),
                    n(-2.0, 0.7, C(1)).by(ROARS),
                    n(-1.0, 0.45, C(2)).by(RISES),
                ],
                &[&[n(0.0, 0.3, C(0)).by(SLAP), n(0.32, 0.6, C(-2)).by(GROWL)]],
            )
            .act(&[
                n(1.0, 0.3, C(1)).by(HAULS).db(-5.0),
                n(2.0, 0.3, C(2)).by(HAULS).db(-3.0),
                n(3.0, 0.4, C(3)).by(HAULS),
            ])
            .off(&[n(0.0, 0.17, C(0)).by(SLAP), n(0.2, 0.9, C(-1)).by(SPLAT)]),
            // SLAP TONGUE: a fish jumps, falls, flops; one wet slap; nothing; and it flops a little
            own(
                &[
                    n(-4.0, 0.6, C(0)).by(RISES),
                    n(-3.0, 0.6, C(2)).by(FALLS),
                    n(-2.0, 0.2, C(-1)).by(SLAP),
                    n(-1.0, 0.45, C(1)).by(RISES),
                ],
                &[&[n(0.0, 0.4, C(1)).by(SLAP)]],
            )
            .stays(&[
                n(1.5, 0.2, C(-1)).by(SLAP),
                n(2.0, 0.2, C(0)).by(SLAP).db(-3.0),
                n(2.75, 0.2, C(-1)).by(SLAP).db(-7.0),
            ])
            .band(&[(0.35, 1.4, -14.0)]),
            // MULTIPHONICS: a ping; something looks round over the water; a ping and a torpedo, and another
            own(
                &[
                    n(-4.0, 0.9, C(3)).by(PING),
                    n(-3.0, 0.8, C(0)).by(RISES),
                    n(-2.0, 0.9, C(3)).by(PING),
                    n(-1.0, 0.45, C(-1)).by(FLUTTER),
                ],
                &[
                    &[n(0.0, 0.8, C(2)).with(&[C(-1)]).by(FLUTTER)],
                    &[n(0.0, 1.2, C(1)).with(&[C(-2)]).by(FLUTTER)],
                ],
            )
            .stays(&[n(2.5, 1.2, C(3)).by(PING)]),
            // LIGHTS OUT: click. In the dark something low comes nearer; it bites; and loses a tooth
            own(
                &[
                    n(-4.0, 0.12, C(3)).by(CLICK).db(3.0),
                    n(-3.0, 0.9, L(0)).db(-6.0),
                    n(-2.0, 0.9, L(0)).by(GROWL).db(-3.0),
                    n(-1.0, 0.45, L(0)).by(ROARS),
                ],
                &[
                    &[n(0.0, 0.15, C(2)).by(SLAP), n(0.17, 0.8, L(0)).by(GROWL)],
                    &[n(0.0, 0.15, C(3)).by(SLAP), n(0.17, 0.3, L(1)).by(GROWL)],
                    &[n(0.0, 0.15, C(1)).by(SLAP), n(0.17, 0.3, L(0)).by(GROWL)],
                ],
            )
            .stays(&[n(2.25, 0.12, T(0)).by(STOP), n(2.5, 0.12, T(0)).by(STOP).db(-5.0)])
            .band(&[(-4.0, -0.5, OUT)]),
        ],
    ),
    row(
        "OBOE",
        [
            // Tuning A: a fork is knocked, and sings; whirled over; eek, eek, eek, ding; and it bends like jelly
            own(
                &[
                    n(-3.5, 0.12, C(3)).by(CLICK).db(3.0),
                    n(-3.35, 1.7, C(0)).by(PING),
                    n(-1.5, 0.95, C(0)).by(QUIVERS),
                ],
                &[&[n(0.0, 0.5, C(0)).by(&[Way::Wobble(45.0, 15.0)])]],
            )
            .act(&[
                n(0.75, 0.2, C(1)).by(SQUEAK).db(-3.0),
                n(1.0, 0.2, C(2)).by(SQUEAK).db(-3.0),
                n(1.5, 0.2, C(3)).by(SQUEAK).db(-3.0),
                n(1.75, 0.7, C(0)).by(PING),
                n(2.5, 1.2, C(0)).by(BOING),
            ]),
            // DOUBLE REED: a line to cut along; hop, hop, snip, snip; and it is cut in two
            own(
                &[
                    n(-4.0, 0.9, C(1)).db(-2.0),
                    n(-3.0, 0.2, C(1)).by(STAC),
                    n(-2.5, 0.2, C(2)).by(STAC),
                    n(-1.5, 0.15, C(2)).with(&[C(1)]).by(STOP),
                    n(-1.0, 0.15, C(1)).with(&[C(0)]).by(STOP),
                ],
                &[
                    &[
                        n(0.0, 0.17, C(2)).with(&[C(1)]).by(STOP),
                        n(0.2, 0.5, C(1)).with(&[C(0)]),
                    ],
                    &[
                        n(0.0, 0.17, C(1)).with(&[C(0)]).by(STOP),
                        n(0.2, 0.9, C(0)).with(&[C(-1)]),
                    ],
                ],
            ),
            // ENDLESS NOTE: one note, and it does not stop, whoever it goes round; till it breaks
            own(
                &[n(-4.0, 4.0, C(1)).by(COMES)],
                &[
                    &[n(0.0, 1.0, C(1)).by(ENDLESS).slur()],
                    &[n(0.0, 1.0, C(1)).by(ENDLESS).slur()],
                    &[n(0.0, 1.0, C(1)).by(ENDLESS).slur()],
                    &[n(0.0, 0.5, C(1)).by(ENDLESS).slur(), n(0.55, 0.3, C(3)).by(STOP)],
                ],
            ),
            // ILL WIND: aah; aaah; tchoo! And it sniffs
            own(
                &[
                    n(-2.5, 0.6, C(0)).by(&[Way::Slide(200.0), Way::Hairpin(0.3, 1.0)]),
                    n(-1.5, 0.95, C(1)).by(&[Way::Slide(400.0), Way::Hairpin(0.3, 1.0)]),
                ],
                &[&[n(0.0, 0.12, C(3)).by(STOP), n(0.13, 0.9, C(2)).by(TCHOO)]],
            )
            .stays(&[
                n(1.5, 0.3, C(0))
                    .by(&[Way::Tongue(Technique::Breath), Way::Slide(300.0)])
                    .db(-3.0),
                n(2.0, 0.3, C(0))
                    .by(&[Way::Tongue(Technique::Breath), Way::Slide(300.0)])
                    .db(-3.0),
                n(3.0, 0.4, C(-1)).by(SAGS),
            ]),
        ],
    ),
    row(
        "ENGLISH HORN",
        [
            // The swan: it glides up, so calm; opens its wings; and then pecks, and pecks
            own(
                &[
                    n(-4.0, 1.5, C(0)).by(SOFT),
                    n(-2.5, 1.45, C(1)).slur(),
                    n(-1.0, 0.45, C(2)).by(FLUTTER),
                ],
                &[&[n(0.0, 0.7, C(3)).by(GLIDES)]],
            )
            .act(&[
                n(1.5, 0.15, C(2)).by(STOP),
                n(2.0, 0.15, C(2)).by(STOP),
                n(2.5, 0.15, C(1)).by(STOP),
            ]),
            // RIVER OF TUONELA: something dark flows past; its bank bursts; lower at every one it takes
            own(
                &[n(-4.0, 2.9, C(-1)).by(COMES), n(-1.0, 0.45, C(-1)).by(FLUTTER)],
                &[
                    &[n(0.0, 0.8, S(1)).by(FLUTTER)],
                    &[n(0.0, 0.8, S(0)).by(FLUTTER)],
                    &[n(0.0, 0.8, S(-1)).by(FLUTTER)],
                    &[n(0.0, 0.8, S(-2)).by(FLUTTER)],
                ],
            ),
            // STILL WATER: a neck; it looks back; a drop, and nothing; till a beak comes out of it, three times
            own(
                &[
                    n(-3.5, 1.4, C(2)).by(SOFT).db(-3.0),
                    n(-2.0, 1.4, C(1)).by(SOFT).db(-3.0),
                ],
                &[&[n(0.0, 0.2, C(-1)).by(STAC)]],
            )
            .off(&[
                n(0.0, 0.2, C(2)).by(STOP),
                n(0.25, 0.2, C(2)).by(STOP),
                n(0.5, 0.6, C(3)).by(GLIDES),
            ]),
            // NEITHER ENGLISH NOR A HORN: a stamp, a stamp; nothing; and the biggest stamp
            own(
                &[n(-3.0, 0.4, L(1)).by(TCHOO), n(-2.0, 0.4, L(0)).by(TCHOO)],
                &[&[n(0.0, 1.0, L(0)).by(&[Way::Tech(Technique::Growl), Way::Fall(-400.0)])]],
            ),
        ],
    ),
    row(
        "BASSOON",
        [
            // Tiptoe: quick little steps where nobody expects them; and a kick, and a cheeky hop
            own(
                &[
                    n(-3.5, 0.14, C(1)).by(STOP),
                    n(-3.35, 0.2, C(0)).by(STAC),
                    n(-2.5, 0.14, C(2)).by(STOP),
                    n(-2.35, 0.2, C(1)).by(STAC),
                    n(-1.5, 0.14, C(3)).by(STOP),
                    n(-1.35, 0.2, C(2)).by(STAC),
                ],
                &[&[
                    n(0.0, 0.25, C(-1)).by(STAC),
                    n(0.5, 0.14, C(2)).by(STOP),
                    n(0.65, 0.2, C(3)).by(STAC),
                ]],
            ),
            // STACCATO: clack, clack, clack, clack; three punches, two notes each; and the sprinkler goes round
            own(
                &[
                    n(-4.0, 0.12, C(0)).by(CLICK).db(4.0),
                    n(-3.0, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-2.0, 0.12, C(2)).by(CLICK).db(4.0),
                    n(-1.0, 0.12, C(3)).by(CLICK).db(4.0),
                ],
                &[
                    &[n(0.0, 0.17, C(3)).by(STOP), n(0.2, 0.3, C(3)).by(STAC)],
                    &[n(0.0, 0.17, C(2)).by(STOP), n(0.2, 0.3, C(2)).by(STAC)],
                    &[n(0.0, 0.17, C(1)).by(STOP), n(0.2, 0.3, C(1)).by(STAC)],
                ],
            )
            .stays(&[
                n(2.5, 0.15, C(4)).by(STOP).pan(-0.8),
                n(2.75, 0.15, C(4)).by(STOP).pan(-0.3),
                n(3.0, 0.15, C(4)).by(STOP).pan(0.3),
                n(3.25, 0.15, C(4)).by(STOP).pan(0.8),
            ]),
            // BOCAL HOOK: a tap dance; a hook, and yank; and the curtain falls
            own(
                &[
                    n(-3.0, 0.15, C(0)).by(STOP),
                    n(-2.75, 0.15, C(2)).by(STOP),
                    n(-2.5, 0.15, C(0)).by(STOP),
                    n(-2.0, 0.15, C(1)).by(STOP),
                    n(-1.75, 0.15, C(3)).by(STOP),
                    n(-1.5, 0.15, C(1)).by(STOP),
                    n(-1.0, 0.15, C(0)).by(STOP),
                    n(-0.75, 0.15, C(3)).by(STOP),
                ],
                &[&[n(0.0, 0.7, C(0)).by(&[Way::Tech(Technique::Growl), Way::Slide(1000.0)])]],
            )
            .stays(&[n(2.0, 1.4, C(3)).by(DEFLATES)])
            .band(&[(0.75, 1.9, -16.0)]),
            // MOUNTAIN KING: he creeps up; the tune goes on on the blows; and then the King's own foot
            own(
                &[
                    n(-4.0, 0.3, S(0)).by(STAC).db(-6.0),
                    n(-3.5, 0.3, S(1)).by(STAC).db(-5.0),
                    n(-3.0, 0.3, S(2)).by(STAC).db(-4.0),
                    n(-2.5, 0.3, S(3)).by(STAC).db(-3.0),
                    n(-2.0, 0.3, S(4)).by(STAC).db(-2.0),
                    n(-1.5, 0.3, S(2)).by(STAC).db(-1.0),
                    n(-1.0, 0.4, S(4)).by(STAC),
                ],
                &[
                    &[
                        n(0.0, 0.2, H(6)).by(STAC),
                        n(0.25, 0.2, S(1)).by(STAC),
                        n(0.5, 0.4, H(6)).by(STAC),
                    ],
                    &[
                        n(0.0, 0.2, S(3)).by(STAC),
                        n(0.25, 0.2, H(1)).by(STAC),
                        n(0.5, 0.4, S(3)).by(STAC),
                    ],
                    &[n(0.0, 0.2, S(0)).by(STAC), n(0.25, 0.2, S(1)).by(STAC)],
                    &[n(0.0, 0.2, S(2)).by(STAC), n(0.25, 0.2, S(4)).by(STAC)],
                    &[n(0.0, 0.4, S(7)).by(STAC)],
                    &[n(0.0, 0.9, L(0)).by(GROWL)],
                ],
            ),
        ],
    ),
    row(
        "CONTRABASSOON",
        [
            // Lefty loosey: tick, tick on the pipe; a gurgle; stuck: it is turned, and turned, tink; POP, and up it
            // goes on a column of water; glug; and a duck
            own(
                &[
                    n(-3.5, 0.15, C(2)).by(CLICK).db(4.0),
                    n(-3.3, 0.15, C(2)).by(CLICK).db(4.0),
                    n(-3.0, 0.95, C(0)).by(FLUTTER),
                    n(-2.0, 0.2, C(-1)).by(STOP).hard(),
                    n(-1.5, 0.4, C(1)).by(RUST),
                    n(-1.0, 0.3, C(2)).by(RUST),
                    n(-0.65, 0.1, T(0)).by(STOP),
                ],
                &[&[n(0.0, 0.12, L(0)).by(STOP), n(0.14, 1.2, L(0)).by(COLUMN)]],
            )
            .stays(&[
                n(1.5, 0.3, C(-1)).by(GLUG),
                n(2.0, 0.5, T(0)).by(PING),
                n(3.0, 0.25, C(3)).by(QUACK),
            ]),
            // FISHBOWL: the pump, a stroke an eighth, and at every one the glass squeaks; filled up; SPLASH: it is in
            // your bowl; a tail knocks on the glass; quack; blub, blub
            own(
                &[
                    n(-4.0, 0.2, C(-2)).by(STOP),
                    n(-3.5, 0.2, C(-1)).by(STOP),
                    n(-2.5, 0.2, C(0)).by(STOP),
                    n(-2.0, 0.15, C(3)).by(SQUEAK),
                    n(-1.8, 0.15, T(0)).by(STOP),
                    n(-1.5, 0.15, C(3)).by(SQUEAK),
                    n(-1.3, 0.15, T(0)).by(STOP),
                    n(-1.0, 0.12, C(3)).by(SQUEAK),
                    n(-0.85, 0.34, C(-1)).by(SLURP),
                ],
                &[&[n(0.0, 0.95, L(0)).with(&[C(-1)]).by(POURS)]],
            )
            .act(&[
                n(1.0, 0.15, C(4)).by(STOP),
                n(1.5, 0.25, C(3)).by(QUACK),
                n(2.5, 0.25, C(-1)).by(GLUG),
                n(3.0, 0.25, C(0)).by(GLUG),
            ]),
            // THERE'S YOUR PROBLEM: three heavy boots; tick; it is pulled out of you, coil by coil; another; WHOOSH;
            // and what was stuck in there quacks
            own(
                &[
                    n(-3.5, 0.2, L(0)).by(STOP).hard(),
                    n(-3.0, 0.2, L(2)).by(STOP).hard(),
                    n(-2.5, 0.2, L(3)).by(STOP).hard(),
                    n(-1.0, 0.15, C(3)).by(CLICK).db(4.0),
                ],
                &[
                    &[
                        n(0.0, 0.12, C(3)).by(STOP),
                        n(0.15, 0.3, C(2)).by(PULLED),
                        n(0.5, 0.3, C(0)).by(BOING),
                        n(1.0, 0.3, C(-1)).by(BOING),
                    ],
                    &[n(0.0, 0.15, L(3)).by(STOP), n(0.16, 1.1, L(0)).by(COLUMN)],
                ],
            )
            .act(&[n(1.4, 0.15, C(3)).by(QUACK), n(1.6, 0.3, L(0)).by(ROARS)]),
            // ROYAL FLUSH: tick, tock; the chain, faster and faster; it turns, and turns, and gurgles down; then a wave
            // for everybody, the last one the deepest; it runs off; and one last slurp
            own(
                &[
                    n(-3.5, 0.15, C(1)).by(CLICK).db(3.0),
                    n(-3.0, 0.15, C(2)).by(CLICK).db(3.0),
                    n(-2.8, 0.12, C(1)).by(CLICK).db(3.0),
                    n(-2.65, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.52, 0.1, C(1)).by(CLICK).db(3.0),
                    n(-2.41, 0.08, C(2)).by(CLICK).db(3.0),
                    n(-2.1, 0.55, C(3)).by(WHIRLS),
                    n(-1.5, 0.3, C(0)).by(GLUG),
                    n(-1.0, 0.25, C(-1)).by(GLUG),
                    n(-0.7, 0.18, C(-2)).by(GLUG),
                ],
                &[
                    &[n(0.0, 0.45, C(0)).by(SPLAT)],
                    &[n(0.0, 0.45, C(-1)).by(SPLAT)],
                    &[n(0.0, 0.45, C(-2)).by(SPLAT)],
                    &[n(0.0, 0.6, L(0)).by(SPLAT)],
                ],
            )
            .stays(&[n(2.25, 0.8, C(1)).by(DRAINS), n(3.1, 0.3, C(2)).by(SLURP)]),
        ],
    ),
    row(
        "CONTRABASS CLARINET",
        [
            // Tug life: toot, toot; the engine: tuff, tuff, tuff, tuff, each a step up; BOMP, rubber; it grinds on; the
            // rope is out: twang; and it is yanked home, its smoke after it: pop, pop, pop
            own(
                &[
                    n(-4.0, 0.3, C(3)).by(STAC),
                    n(-3.0, 0.3, C(4)).by(STAC),
                    n(-2.0, 0.2, S(0)).by(TUFF).db(-4.0),
                    n(-1.5, 0.2, S(1)).by(TUFF).db(-2.0),
                    n(-1.0, 0.2, S(2)).by(TUFF),
                    n(-0.72, 0.18, S(3)).by(TUFF).db(1.0),
                ],
                &[
                    &[n(0.0, 0.15, L(0)).by(SLAP), n(0.16, 1.1, L(0)).by(FLUTTER)],
                    &[n(0.0, 0.3, C(0)).by(SLAP)],
                ],
            )
            .stays(&[
                n(1.5, 0.45, C(0)).by(TWANGS),
                n(2.0, 0.4, C(3)).by(YANKED),
                n(2.5, 0.1, C(3)).by(SLAP).db(-4.0),
                n(2.65, 0.1, C(4)).by(SLAP).db(-6.0),
                n(2.8, 0.1, C(3)).by(SLAP).db(-8.0),
            ]),
            // OH BUOY: a heave; ding, ding; boop; its horns come out: click, click, click; you bat it back, tok, and
            // again, TOK; BOOM, and a column of water; it comes down; bonk; and ding, ding, quite calm
            own(
                &[
                    n(-4.0, 0.45, L(0)).by(ROARS),
                    n(-3.5, 0.45, T(0)).by(PING),
                    n(-3.0, 0.4, T(0)).by(PING),
                    n(-2.5, 0.14, C(0)).by(STOP),
                    n(-2.35, 0.12, C(1)).by(CLICK).db(3.0),
                    n(-2.22, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.09, 0.12, C(3)).by(CLICK).db(3.0),
                    n(-1.5, 0.2, C(2)).by(SLAP),
                    n(-0.72, 0.18, C(3)).by(SLAP).hard(),
                ],
                &[&[n(0.0, 0.35, L(0)).with(&[L(2)]).hard(), n(0.36, 1.0, C(0)).by(STANDS)]],
            )
            .stays(&[
                n(1.7, 0.7, C(1)).by(SPLASHES),
                n(2.5, 0.15, C(-1)).by(SLAP),
                n(2.7, 0.3, T(0)).by(PING),
                n(3.05, 0.4, T(0)).by(PING).db(-1.0),
                n(3.5, 0.45, T(0)).by(PING).db(-2.0),
            ]),
            // SHIP AHOY: a heave, a heave; and something far lower heaves back; the engine races, and is pulled
            // backwards; two eyes open; whack, whack, whack, quite bored; and the tiny boat's horn: HOOONK; plop, gone
            own(
                &[
                    n(-4.0, 0.9, C(0)).by(ROARS),
                    n(-3.0, 0.45, C(1)).by(ROARS),
                    n(-2.5, 0.45, L(0)).by(GROWL).hard(),
                    n(-2.0, 0.11, S(2)).by(TUFF),
                    n(-1.88, 0.11, S(2)).by(TUFF),
                    n(-1.76, 0.11, S(2)).by(TUFF),
                    n(-1.64, 0.11, S(2)).by(TUFF),
                    n(-1.5, 0.4, C(2)).by(YANKED),
                    n(-1.0, 0.12, C(3)).by(CLICK).db(4.0),
                    n(-0.87, 0.12, C(3)).by(CLICK).db(4.0),
                ],
                &[
                    &[n(0.0, 0.3, C(0)).with(&[L(0)]).by(SLAP)],
                    &[n(0.0, 0.3, S(-1)).with(&[L(0)]).by(SLAP)],
                    &[n(0.0, 0.3, S(-2)).with(&[L(0)]).by(SLAP)],
                ],
            )
            .stays(&[
                n(2.65, 0.38, L(3)).with(&[L(0), L(4)]).by(GROWL),
                n(3.08, 0.25, C(1)).by(SPLASHES).db(-2.0),
                n(3.4, 0.1, C(3)).by(CLICK),
                n(3.52, 0.1, C(3)).by(CLICK),
                n(3.68, 0.12, T(0)).by(STOP),
                n(3.83, 0.15, C(-1)).by(GLUG),
            ]),
            // BIGGER BOAT: heave; heave; heave; and nothing, only the rope trembles; the ship: a wall, with iron in it;
            // peep, says the tug; and the ship answers
            own(
                &[
                    n(-4.0, 0.9, L(0)).by(HAULS).db(-5.0),
                    n(-3.0, 0.9, L(1)).by(HAULS).db(-2.0),
                    n(-2.0, 0.9, L(2)).by(HAULS).db(1.0),
                    n(-1.0, 0.45, C(2)).by(TREMBLES).db(-8.0),
                ],
                &[
                    &[n(0.0, 0.45, L(0)).with(&[L(2), L(3)]).by(GROWL)],
                    &[n(0.0, 0.45, L(3)).with(&[L(0)]).by(IRON)],
                    &[n(0.0, 0.45, L(2)).with(&[L(0)]).by(IRON)],
                    &[n(0.0, 0.7, L(1)).with(&[L(0)]).by(IRON)],
                ],
            )
            .stays(&[
                n(2.1, 0.15, T(0)).by(STOP),
                n(2.5, 0.95, L(0)).with(&[L(2)]),
                n(3.5, 0.45, C(2)).by(YANKED),
            ])
            .band(&[(-1.0, -0.5, -24.0)]),
        ],
    ),
    row(
        "BAGPIPES",
        [
            // Bag inflate: blown up, blown up, blown up, and let go: it squeals through the room, slaps down; pff
            own(
                &[
                    n(-4.0, 0.4, C(0)).by(DRONES),
                    n(-3.5, 0.4, S(1)).by(DRONES),
                    n(-3.0, 0.4, S(2)).by(DRONES),
                    n(-2.5, 0.5, C(0)).by(RISES),
                    n(-2.0, 0.5, C(2)).by(FALLS),
                    n(-1.5, 0.5, C(1)).by(RISES),
                    n(-1.0, 0.45, C(3)).by(FALLS),
                ],
                &[&[n(0.0, 0.13, S(4)), n(0.14, 0.13, S(2)), n(0.28, 0.5, C(0)).by(SAGS)]],
            )
            .stays(&[n(2.5, 1.0, C(0)).by(SAGGING)]),
            // WAR CRY: a skirl; a foot; a skirl and a foot; and in leaps down on them, drones and all
            own(
                &[
                    n(-4.0, 0.13, C(1)),
                    n(-3.87, 0.33, C(3)),
                    n(-3.5, 0.3, C(0)).by(DRONES),
                    n(-3.0, 0.45, C(3)),
                    n(-2.5, 0.3, C(1)),
                    n(-1.67, 0.3, C(2)),
                    n(-0.83, 0.3, C(3)),
                ],
                &[&[n(0.0, 1.6, C(2)).with(&[C(0)]).by(DRONES)]],
            ),
            // HIGHLAND FLING: a trunk is stood up and tossed; it lands on its end, thinks, and falls
            own(
                &[
                    n(-4.0, 0.22, S(0)),
                    n(-3.75, 0.22, S(2)),
                    n(-3.5, 0.22, S(4)),
                    n(-3.25, 0.22, S(2)),
                    n(-3.0, 0.22, S(0)),
                    n(-2.75, 0.22, S(4)),
                    n(-2.5, 1.9, C(1)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.3, C(0)).by(STOP)],
                    &[n(0.0, 0.13, C(1)), n(0.14, 1.0, C(0)).by(DRONES)],
                ],
            )
            .band(&[(0.4, 0.95, -14.0)]),
            // BAG BURST: the drones, a step higher with every breath; dead still; and a rag is left, sinking
            own(
                &[
                    n(-4.0, 0.95, S(0)).by(DRONES),
                    n(-3.0, 0.95, S(1)).by(DRONES).db(1.0),
                    n(-2.0, 0.95, S(2)).by(DRONES).db(2.0),
                    n(-1.0, 0.48, S(3)).by(DRONES).db(3.0),
                ],
                &[&[n(0.0, 0.13, C(1)).by(STOP), n(0.15, 1.8, C(3)).by(DEFLATES)]],
            )
            .stays(&[n(2.5, 0.8, C(0)).by(SAGGING).db(-3.0)]),
        ],
    ),
];
